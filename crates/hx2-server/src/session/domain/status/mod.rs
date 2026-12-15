//! 状态系统：人物 BUFF 的挂载、每秒结算、冲突判定与下发。
//!
//! 状态由物品效果挂上（\`item::effect\`），结算在本模块，属性变化通过 \`actor::sync_prop\` 下发。

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{ActiveStatus, StatusBonuses, LOW_TIME_WARN_MS};
use hx2_actor::sync::{PROP_HP, PROP_MP};
use hx2_proto::msgid::msgid::CSC_STATUS;
use hx2_proto::wire::encode_thing_action;

use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::notice::push_notice;
use crate::session::infra::send_via;
use crate::session::world_state::WorldState;
use crate::session::AppState;

/// 状态域运行时状态：每个在线角色生效中的状态（喝药 / 卷轴挂上的），按到期时刻结算。
///
/// 不落库：下线即失效，key 是角色实体 id（`ThingId.0`）。
pub(crate) struct StatusState {
    pub(crate) lists: HashMap<i64, Vec<ActiveStatus>>,
}

impl StatusState {
    pub(crate) fn new() -> Self {
        Self { lists: HashMap::new() }
    }
}

/// 状态包 body 的子类型。客户端只认 0 = ADD、1 = REMOVE，
/// 原厂的 2 = UPDATE 在 StatusClient!0x10007330 里没有分支，发了会被丢掉。
pub(crate) const STATUS_ADD: u16 = 0;
pub(crate) const STATUS_REMOVE: u16 = 1;

/// 状态上下文长度。客户端 StatusClient!0x100011F0（OnAdd 里建 CStatus）与
/// 0x10007680（OnRemove）都 cmp nLen, 0x18 要求**正好 24 字节**，不是原厂
/// SStatusContext 的 8 字节、也不是 SStatusRemoveContext 的 9 字节。
pub(crate) const STATUS_CONTEXT_LEN: usize = 24;

/// 状态包缓冲：14 字节动作头 + 2 字节子类型 + 24 字节上下文，留余量。
pub(crate) const STATUS_PACKET_MAX: usize = 64;


/// 持续回复药挂上后，剩余跌破这个值才允许再喝刷新。
///
/// 用户 2026-11-28 定「buff 应该是最小 5 秒后可以刷新」，且**不分等级** ——
/// 血蓝回复这类「补多少都不亏」的药换档不需要等，只要过了 5 秒。
const RESTORE_REFRESH_MS: i32 = 5_000;


/// 血蓝回复的状态组：800 生命持续 / 801 生命瞬间 / 802 法术持续 / 803 法术瞬间。
///
/// 这几组归「回复药规则」管（不分档、5 秒窗口、拦下不报剩余），
/// 804~808 那几组攻防增益归「BUFF 规则」管（保留升降档判定、5 分钟窗口）。
pub(crate) fn is_restore_group(group_id: i32) -> bool {
    (800..=803).contains(&group_id)
}

/// 世界节拍里结算所有生效状态：**先结算持续回复，再判到期**。
///
/// 顺序不能反：10 秒的药第 10 口正好落在到期那一刻（`expires_at_ms` 等于第 10 次
/// `next_pulse_ms`），先判到期会少给一口。
pub(crate) fn tick_statuses(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    if world_state.status.lists.is_empty() {
        return;
    }
    let actor_ids: Vec<i64> = world_state.status.lists.keys().copied().collect();
    for actor_id in actor_ids {
        let mut expired: Vec<ActiveStatus> = Vec::new();
        let mut low_time_notices: Vec<String> = Vec::new();
        let (hp_after, mp_after, hp_changed, mp_changed) = {
            let Some(list) = world_state.status.lists.get_mut(&actor_id) else {
                continue;
            };
            let Some(runtime) = world_state.actors.get_mut(&actor_id) else {
                // 角色已经下线，状态跟着丢（原厂也是这样：状态不落库）。
                list.clear();
                continue;
            };
            let before_hp = runtime.hp;
            let before_mp = runtime.mp;
            for status in list.iter_mut() {
                // 剩余跌破 5 分钟主动说一声。客户端不会自己弹，必须服务端推。
                if status.take_low_time_warning(now_ms) {
                    low_time_notices.push(format!(
                        "「{}」还剩 {} 分钟",
                        status.name,
                        minutes_ceil(status.remaining_ms(now_ms))
                    ));
                }
                if !status.should_pulse(now_ms) {
                    continue;
                }
                if status.hp_per_pulse > 0 {
                    runtime.heal(status.hp_per_pulse);
                }
                if status.mp_per_pulse > 0 {
                    runtime.mp = runtime
                        .mp
                        .saturating_add(status.mp_per_pulse)
                        .min(runtime.mp_max);
                }
                status.mark_pulsed();
            }
            // 结算完再判到期，保证最后一口能拿到。
            let mut keep = Vec::with_capacity(list.len());
            for status in list.drain(..) {
                if status.is_expired(now_ms) {
                    expired.push(status);
                } else {
                    keep.push(status);
                }
            }
            *list = keep;
            (
                runtime.hp,
                runtime.mp,
                runtime.hp != before_hp,
                runtime.mp != before_mp,
            )
        };

        // 到期里只要有带加成的状态（攻防 / 生命上限），面板就算错了，
        // 必须在移除之后按剩下的状态重算一次并重发上下文。
        let bonus_expired = expired.iter().any(|status| !status.bonuses.is_empty());
        let sender = state.registry.sender_of(actor_id);
        // 5 分钟预警跟血蓝变化无关：纯加成药水不结算血量，不能塞进下面那个 if。
        if let Some(sender) = sender.as_ref() {
            for text in &low_time_notices {
                let _ = push_notice(sender, actor_id as i32, text);
            }
        }
        if hp_changed || mp_changed || !expired.is_empty() {
            if let Some(sender) = sender.as_ref() {
                if hp_changed {
                    let _ = push_sync_prop(sender, actor_id as i32, PROP_HP, hp_after);
                }
                if mp_changed {
                    let _ = push_sync_prop(sender, actor_id as i32, PROP_MP, mp_after);
                }
                for status in &expired {
                    if status.sent_to_client {
                        let _ = send_status(
                            sender,
                            actor_id as i32,
                            status,
                            now_ms,
                            STATUS_REMOVE,
                        );
                    }
                    println!(
                        "  [tick {now_ms}ms] 状态 {}({}) 到期移除",
                        status.name, status.status_id
                    );
                }
                if bonus_expired {
                    resync_panel_after_buff(state, world_state, "场景服", actor_id as i32, sender);
                }
            }
        }
        if world_state
            .status.lists
            .get(&actor_id)
            .is_some_and(|list| list.is_empty())
        {
            world_state.status.lists.remove(&actor_id);
        }
    }
}

/// 同组已经有更高档时，返回那条旧状态的（组 ID, 等级, 名字）。
///
/// 规则：**高等级覆盖低等级，低等级不许用**。等级相同视为刷新时长（不拦），
/// 等级更高就顶掉旧的。不同组互不影响（物攻和法攻可以同时挂）。
///
/// 血蓝回复组（800~803）不走这条：用户 2026-11-28 定「这里没有等级限制」——
/// 喝了低级回血药还能立刻换高级的，反之降级也不亏（回的血少一点而已）。
pub(crate) fn higher_level_conflict<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<&'a (i32, i32, String, i32)> {
    incoming.iter().find_map(|status| {
        if is_restore_group(status.group_id) {
            return None;
        }
        existing.iter().find(|(group_id, level, _, _)| {
            *group_id == status.group_id && status.level < *level
        })
    })
}

/// 血蓝回复药：同组**任意等级**挂着、剩余还超过 5 秒时返回（名字, 剩余毫秒）。
///
/// 不分档是用户 2026-11-28 定的规则；5 秒窗口是因为 800/802 组只挂 10 秒，
/// 按属性 BUFF 那套 5 分钟阈值会变成「十分钟内只能喝一次」，太难受。
pub(crate) fn restore_refresh_blocked<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<(&'a str, i32)> {
    incoming.iter().find_map(|status| {
        if !is_restore_group(status.group_id) {
            return None;
        }
        existing
            .iter()
            .find(|(group_id, _, _, remaining)| {
                *group_id == status.group_id && *remaining > RESTORE_REFRESH_MS
            })
            .map(|(_, _, name, remaining)| (name.as_str(), *remaining))
    })
}

/// 同组同档、剩余还超过 5 分钟时返回（状态名, 剩余毫秒）。
///
/// 用户 2026-11-28 拍的规则：剩余 > 5 分钟不许重复喝（白白扣一瓶药），
/// ≤ 5 分钟可以刷新到满时长。升级 / 降级不看这条。
pub(crate) fn same_level_refresh_blocked<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<(&'a str, i32)> {
    incoming.iter().find_map(|status| {
        existing
            .iter()
            .find(|(group_id, level, _, remaining)| {
                *group_id == status.group_id
                    && *level == status.level
                    && *remaining > LOW_TIME_WARN_MS as i32
            })
            .map(|(_, _, name, remaining)| (name.as_str(), *remaining))
    })
}

/// 毫秒转「还剩几分钟」，向上取整：剩 30 秒也显示 1 分钟，不显示 0。
pub(crate) fn minutes_ceil(ms: i32) -> i32 {
    (ms.max(0) + 59_999) / 60_000
}

/// 回复药在血 / 蓝已满时的拒绝理由；返回 None = 可以喝。
///
/// 四种组合都在这一个地方判，所以单独抽出来测：
/// - 只回血（续命丹 800 组）：血满就拒
/// - 只回蓝（凝神液 802 组）：蓝满就拒
/// - 双补（801 组 6~8 级、2000 系列）：两个都满才拒
/// - 都不回（纯攻防药水）：调用点有 is_empty 门，根本不会进来
pub(crate) fn restore_block_reason(
    wants_hp: bool,
    wants_mp: bool,
    hp: i32,
    hp_max: i32,
    mp: i32,
    mp_max: i32,
) -> Option<&'static str> {
    if !wants_hp && !wants_mp {
        return None;
    }
    let hp_full = !wants_hp || hp >= hp_max;
    let mp_full = !wants_mp || mp >= mp_max;
    if !(hp_full && mp_full) {
        return None;
    }
    Some(if wants_hp && !wants_mp {
        "生命值已满，无需使用"
    } else if wants_mp && !wants_hp {
        "法力值已满，无需使用"
    } else {
        "生命与法力都已满，无需使用"
    })
}

/// 把当前状态的加成并进面板，改掉血蓝上限，再重发主角上下文。
///
/// 只发 sync_caps 不够：物攻 / 法攻 / 物防 / 法防 / 四系防御都只在私有上下文里下发，
/// 单属性同步包（root = 0x0F）覆盖不到，客户端面板会停在旧值。
pub(crate) fn resync_panel_after_buff(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) {
    let key = i64::from(actor_id);
    let bonuses = StatusBonuses::sum_of(
        world_state
            .status.lists
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    if let Some(snapshot) = crate::session::domain::actor::panel::player_panel(state, key, bonuses) {
        let hp_max = snapshot.panel.hp_max.round().max(1.0) as i32;
        let mp_max = snapshot.panel.mp_max.round().max(1.0) as i32;
        if let Some(runtime) = world_state.actors.get_mut(&key) {
            // 上限涨了不补血（只放宽天花板），上限跌了由 sync_caps 自己钳当前值。
            runtime.sync_caps(hp_max, mp_max);
        }
        println!(
            "[{peer}]   面板重算：actor {actor_id} 上限 血{hp_max} 蓝{mp_max}，重发主角上下文"
        );
    }
    if let Err(error) = crate::session::domain::world::scene_enter::replay_hero_context(state, world_state, peer, actor_id, writer) {
        println!("[{peer}]   重发主角上下文失败: {error}");
    }
}


/// 状态包：(5,5) 的 THING 动作，sub_msgid = CSC_STATUS (0x103D)。
///
/// body = [WORD 子类型][24 字节上下文]，上下文按客户端 CStatus::Create 的读法排：
/// +0x00 组ID / +0x04 等级 / +0x08 保留 / +0x0C 保留 / +0x10 剩余毫秒 / +0x14 保留。
/// 客户端**不拆** 组ID*1000+等级（那是原厂的做法），组和等级是两个独立字段：
/// 0x100011F0 直接把 [buf] 存 this+8、[buf+4] 存 this+0xc，再拿两者去查
/// StatusDataCenter 拿图标与效果列表；OnRemove 也是分别比 [buf] 和 [buf+4]。
pub(crate) fn send_status(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    status: &ActiveStatus,
    now_ms: u64,
    kind: u16,
) -> io::Result<()> {
    let mut body = Vec::with_capacity(2 + STATUS_CONTEXT_LEN);
    body.extend_from_slice(&kind.to_le_bytes());
    body.extend_from_slice(&status.group_id.to_le_bytes());
    // 等级发 0 基：客户端 CStatus::Create（StatusClient!0x100011F0）把 [+0x04] 直接当
    // 数组下标（sub_10005880 = *this + 148 * 等级），`等级 >= 条目数` 就 return 0
    // 把整条状态丢掉。804~808 每组 5 档、合法下标 0~4，发 1 基时最高档必然越界，
    // 表现就是「药喝了、服务端数值生效、客户端不画图标」。
    body.extend_from_slice(&(status.level - 1).to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    // 原厂永久状态用 -1 表示（StatusControl.cpp:1052-1053）。remaining_ms 对永久状态
    // 返回 i32::MAX，直接发出去客户端会显示「35791 分钟」；发 -1 才会走「剩余时间不限」
    // 那条文案（WndMgr.dll .rdata 0x100bc218 / 0x100bdee0 两个偏移）。
    let remaining_ms = status.remaining_ms(now_ms);
    let wire_remaining_ms: i32 = if remaining_ms >= i32::MAX {
        -1
    } else {
        remaining_ms
    };
    body.extend_from_slice(&wire_remaining_ms.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    let mut packet = [0u8; STATUS_PACKET_MAX];
    let len = encode_thing_action(actor_id as i64, CSC_STATUS, &body, &mut packet).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("状态包组包失败: {error:?}"),
        )
    })?;
    send_via(writer, &packet[..len])
}



#[cfg(test)]
mod tests {
    use super::*;

    fn sample_status() -> ActiveStatus {
        ActiveStatus {
            status_id: 800_001,
            group_id: 800,
            level: 1,
            name: "生命持续回复".to_string(),
            expires_at_ms: 10_000,
            next_pulse_ms: 1_000,
            hp_per_pulse: 40,
            mp_per_pulse: 0,
            bonuses: StatusBonuses::default(),
            sent_to_client: true,
            low_time_warned: false,
        }
    }

    #[test]
    fn add_body_is_word_plus_24_byte_context() {
        let status = sample_status();
        let mut body = Vec::new();
        body.extend_from_slice(&STATUS_ADD.to_le_bytes());
        body.extend_from_slice(&status.group_id.to_le_bytes());
        body.extend_from_slice(&(status.level - 1).to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&5_000i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        assert_eq!(body.len(), 2 + STATUS_CONTEXT_LEN, "WORD + 6 DWORD");
        assert_eq!(&body[0..2], &[0, 0]);
        let word = |at: usize| i32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]]);
        assert_eq!(word(2), 800, "组 ID 单独一个字段，不乘 1000");
        assert_eq!(word(6), 0, "等级按客户端 0 基下标发（1 档 -> 0）");
        assert_eq!(word(18), 5_000, "剩余毫秒在 +0x10");
    }


    #[test]
    fn restore_potion_is_refused_only_when_the_matching_bar_is_full() {
        // 只回血：血满拒、血不满给。
        assert_eq!(
            restore_block_reason(true, false, 100, 100, 0, 50),
            Some("生命值已满，无需使用")
        );
        assert_eq!(restore_block_reason(true, false, 99, 100, 0, 50), None);
        // 只回蓝：蓝满拒、蓝不满给。
        assert_eq!(
            restore_block_reason(false, true, 0, 100, 50, 50),
            Some("法力值已满，无需使用")
        );
        assert_eq!(restore_block_reason(false, true, 0, 100, 49, 50), None);
        // 双补：两个都满才拒。
        assert_eq!(
            restore_block_reason(true, true, 100, 100, 50, 50),
            Some("生命与法力都已满，无需使用")
        );
        assert_eq!(restore_block_reason(true, true, 100, 100, 49, 50), None);
        assert_eq!(restore_block_reason(true, true, 99, 100, 50, 50), None);
        // 一个都不回（攻防药水走这条）：永远可以喝。
        assert_eq!(restore_block_reason(false, false, 100, 100, 50, 50), None);
    }

    #[test]
    fn higher_level_buff_blocks_the_lower_one() {
        let mut low = sample_status();
        low.group_id = 807;
        low.level = 3;
        let existing = vec![(807, 4, "法术防御增加".to_string(), 1_800_000)];

        assert!(
            higher_level_conflict(&existing, &[low.clone()]).is_some(),
            "3 档撞上已挂的 4 档要被拒"
        );
        low.level = 4;
        assert!(
            higher_level_conflict(&existing, &[low.clone()]).is_none(),
            "同档是刷新时长，不拦"
        );
        low.level = 5;
        assert!(
            higher_level_conflict(&existing, &[low]).is_none(),
            "5 档顶掉 4 档"
        );

        // 不同组互不影响：800 生命回复不该被 807 法防拦住。
        assert!(higher_level_conflict(&existing, &[sample_status()]).is_none());
        // 同一组有两条时，只要有一条不低就放行（药水一般只有一条，防御性判断）。
        let two = vec![
            (807, 4, "法防".to_string(), 1_800_000),
            (807, 2, "法防".to_string(), 1_800_000),
        ];
        let mut level5 = sample_status();
        level5.group_id = 807;
        level5.level = 5;
        assert!(higher_level_conflict(&two, &[level5]).is_none());
    }

    #[test]
    fn same_level_refresh_is_blocked_while_more_than_five_minutes_left() {
        let mut incoming = sample_status();
        incoming.group_id = 807;
        incoming.level = 4;
        incoming.name = "法术防御增加".to_string();

        // 还剩 6 分钟：拦下，报出剩余时长给调用方拼文案。
        let six_minutes = vec![(807, 4, "法术防御增加".to_string(), 360_000)];
        let blocked =
            same_level_refresh_blocked(&six_minutes, &[incoming.clone()]).expect("还剩 6 分钟要拦");
        assert_eq!(blocked.0, "法术防御增加");
        assert_eq!(blocked.1, 360_000);

        // 只剩 4 分钟：允许刷新到满时长。
        let four_minutes = vec![(807, 4, "法术防御增加".to_string(), 240_000)];
        assert!(same_level_refresh_blocked(&four_minutes, &[incoming.clone()]).is_none());

        // 不同档不归这条管：升级由 higher_level_conflict + 替换逻辑处理。
        let other_level = vec![(807, 5, "法术防御增加".to_string(), 1_800_000)];
        assert!(same_level_refresh_blocked(&other_level, &[incoming]).is_none());
    }

    #[test]
    fn restore_potion_has_five_second_window_and_ignores_level() {
        let mut incoming = sample_status();
        incoming.group_id = 800;
        incoming.level = 3;
        incoming.name = "生命持续回复".to_string();

        // 同组还剩 6 秒：拦下来。
        let six = vec![(800, 3, "生命持续回复".to_string(), 6_000)];
        let blocked = restore_refresh_blocked(&six, &[incoming.clone()]).expect("剩 6 秒要拦");
        assert_eq!(blocked.0, "生命持续回复");
        assert_eq!(blocked.1, 6_000);
        // 只剩 4 秒：放行，可以刷新。
        let four = vec![(800, 3, "生命持续回复".to_string(), 4_000)];
        assert!(restore_refresh_blocked(&four, &[incoming.clone()]).is_none());

        // 不分档：挂的是 5 档、想喝 1 档，一样只看剩余时间。
        let higher = vec![(800, 5, "生命持续回复".to_string(), 9_000)];
        assert!(
            restore_refresh_blocked(&higher, &[incoming.clone()]).is_some(),
            "回复组任意档都按 5 秒窗口判"
        );
        assert!(
            higher_level_conflict(&higher, &[incoming.clone()]).is_none(),
            "回复组没有升降档限制"
        );

        // 属性 BUFF 组不归这条管（它按同档 + 5 分钟）。
        let buff = vec![(807, 4, "法术防御增加".to_string(), 6_000)];
        let mut buff_incoming = incoming;
        buff_incoming.group_id = 807;
        buff_incoming.level = 4;
        assert!(restore_refresh_blocked(&buff, &[buff_incoming]).is_none());
    }

    #[test]
    fn minutes_ceil_rounds_up() {
        assert_eq!(minutes_ceil(1_800_000), 30);
        assert_eq!(minutes_ceil(300_000), 5);
        assert_eq!(minutes_ceil(299_999), 5, "剩 4分59秒也报 5 分钟，不报 4");
        assert_eq!(minutes_ceil(240_000), 4);
        assert_eq!(minutes_ceil(1), 1, "剩 1 毫秒也报 1 分钟，不报 0");
        assert_eq!(minutes_ceil(0), 0);
    }

    #[test]
    fn remaining_time_counts_down() {
        let status = sample_status();
        assert_eq!(status.remaining_ms(0), 10_000);
        assert_eq!(status.remaining_ms(4_000), 6_000);
        assert_eq!(status.remaining_ms(20_000), 0, "过期后不下溢");
    }
}
