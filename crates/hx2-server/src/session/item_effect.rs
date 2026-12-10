//! 物品效果：右键使用消耗品 → 查作用表 → 挂状态 → 每秒结算 → 下发。
//!
//! 全链路（每一步都有实证，见 `.planning/2026-11-26-item-effect/task_plan.md`）：
//!
//! ```text
//! 物品 2000 续命丹
//!  → Medicament.cse 第 29 列「作用id」= 2
//!  → 作用表 reactstate = 800,1
//!  → 状态表 800 组第 1 级：Time = 10000、Effect = 3450
//!  → 效果表 3450：TypeID = 34（生命回复）、Params = 40
//! ```
//!
//! 客户端拿到状态 ID **只画图标**（`SrcClient/StatusClient/StatusControl.cpp:217-238`
//! 的 `OnAdd` 建对象、显示，不回血不结算）。所以血量必须服务端算、服务端推
//! selector 7 / 9 —— 这是「客户端能看到的，服务端就必须算」的直接落地。
//!
//! 已做：血蓝回复（效果 TypeID 34/35）与临时加减益（6 加攻击 / 16 加法术攻击 /
//! 24 加物防 / 26 加法防 / 42 加生命上限，即龙象丸、归元露、护龙丸、御魔露、紫府丹
//! 五条线，各 5 档）。经验加倍、烟花、Lua 类卷轴、配方各自是独立系统，见任务书范围表。
//!
//! 攻防药的加成**不进存档**，只挂在 ActiveStatus::bonuses 上，到期自动扣回；
//! 面板那边由 PanelInput::buff 在乘算词条之前加点数（百分比词条会一起放大）。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{status_impact, ActiveStatus, StatusBonuses, LOW_TIME_WARN_MS};
use hx2_actor::sync::{encode_single_prop, PROP_HP, PROP_MP, SYNC_CTRL_TYPE_ACTOR};
use hx2_config::react::REACT_TYPE_STATUS;
use hx2_proto::msgid::msgid::{CSC_STATUS, CSC_SYSTEMMESSAGE};
use hx2_proto::wire::encode_thing_action;

use super::*;

/// 状态包 body 的子类型。客户端只认 0 = ADD、1 = REMOVE，
/// 原厂的 2 = UPDATE 在 StatusClient!0x10007330 里没有分支，发了会被丢掉。
pub(crate) const STATUS_ADD: u16 = 0;
pub(crate) const STATUS_REMOVE: u16 = 1;

/// 状态上下文长度。客户端 StatusClient!0x100011F0（OnAdd 里建 CStatus）与
/// 0x10007680（OnRemove）都 cmp nLen, 0x18 要求**正好 24 字节**，不是原厂
/// SStatusContext 的 8 字节、也不是 SStatusRemoveContext 的 9 字节。
const STATUS_CONTEXT_LEN: usize = 24;

/// 状态包缓冲：14 字节动作头 + 2 字节子类型 + 24 字节上下文，留余量。
const STATUS_PACKET_MAX: usize = 64;

/// 系统消息的类型：屏幕下方居中的黄色纯文本。原厂 Common/SysMessageDef.h 的 SMT_UNDER = 3。
///
/// 客户端 ChatClient 的 CSysMsgReceiver::ShowMessage 里 case SMT_UNDER: OnUnderMessage(pszText)，
/// 就是「无法使用 XXX」那种一行黄字，没有窗口、不进聊天频道。
/// 对比：SMT_FLOAT = 0 是屏幕中上部飘一下，SMT_SYSTEM = 7 才进聊天频道。
/// SMT_FLOAT：从画面下方往上飘的提示，用户 2026-11-28 明确要的就是这个。
///
/// 客户端 sub_1001C9D0(ShowMessage) 只认 0/1/2/3/4 五种，7 和 12 走 default:return。
pub(crate) const NOTICE_TYPE_FLOAT: i32 = 0;

/// 屏幕上方固定公告位（原厂 `SMT_HELP = 4`）。
///
/// 客户端 `sub_1001C9D0` 的 case 4 → `CPromptWnd::AddPrompt`（`ChatClient!0x1001AF60`），
/// 绑定 UI 资源 455「帮助提示栏」，rect `400,25,250,30` —— 就在屏幕上方正中。
/// 它把文本**按行切开逐行画**，所以可以发多行（用 `\n` 分隔）。
/// 这条通道专给「移动 gap 面板」用：要一块不飘走、能持续更新的固定区域。
pub(crate) const NOTICE_TYPE_HELP: i32 = 4;

/// 瞬回类药品的共享冷却（毫秒）。
///
/// 表里**没有**这一列，只有物品描述文字写着「冷却时间：25秒」（2005~2009、
/// 2015~2019 共 10 件）。所以按描述硬编码。用户 2026-11-28 定：共享，不是每瓶独立。
const INSTANT_POTION_COOLDOWN_MS: u64 = 25_000;

/// 持续回复药挂上后，剩余跌破这个值才允许再喝刷新。
///
/// 用户 2026-11-28 定「buff 应该是最小 5 秒后可以刷新」，且**不分等级** ——
/// 血蓝回复这类「补多少都不亏」的药换档不需要等，只要过了 5 秒。
const RESTORE_REFRESH_MS: i32 = 5_000;

/// 血蓝回复的状态组：800 生命持续 / 801 生命瞬间 / 802 法术持续 / 803 法术瞬间。
///
/// 这几组归「回复药规则」管（不分档、5 秒窗口、拦下不报剩余），
/// 804~808 那几组攻防增益归「BUFF 规则」管（保留升降档判定、5 分钟窗口）。
fn is_restore_group(group_id: i32) -> bool {
    (800..=803).contains(&group_id)
}

/// 系统消息 body 的固定头长度：[类型][文本字节数] 各 4 字节。
///
/// .1 客户端 CSysMsgReceiver::OnAction（ChatClient!0x1001CB10）只读两段：
/// `nLen == [body+4] + 8` 且 `nLen >= 8`，然后从 body+8 拷 [body+4] 字节文本。
/// 原厂 SSysMessage 里的 nSoundID 这一版已被删掉 —— 多发 4 字节，整包静默丢弃。
const NOTICE_HEAD_LEN: usize = 8;

/// 右键使用一件消耗品。
///
/// 返回 `true` 表示「已经按作用表处理完」，调用方据此决定扣不扣数量。
///
/// 返回 `false` 的几种情况都**不扣数量**：不是药品、作用类型一期没做（Lua / 配方 /
/// 临时增减益）、效果表里有还没实现的效果类型。宁可点了没反应，也不让玩家的药白喝。
pub(crate) fn use_consumable(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    goods_id: i32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(prop) = state.config.goods.get(goods_id) else {
        return Ok(false);
    };
    let Some(medica) = prop.medica.as_ref() else {
        return Ok(false);
    };
    let react_id = medica.react_id;
    if react_id <= 0 {
        return Ok(false);
    }
    let Some(react) = state.config.reacts.get(react_id) else {
        println!("[{peer}]   物品 {goods_id} 的作用 {react_id} 不在作用表里，按无效果处理");
        return Ok(false);
    };
    if react.react_type != REACT_TYPE_STATUS {
        println!(
            "[{peer}]   物品 {goods_id} 的作用「{}」是 reacttype={}，一期没做（Lua / 配方各有独立系统）",
            react.name, react.react_type
        );
        return Ok(false);
    }

    // 先把整条作用算完再落地：只要有一条不支持就整包放弃。
    // 加一半会让玩家看到「图标亮了但血量没动」，比什么都不做更难查。
    let mut plans = Vec::new();
    for (group_id, level_no) in &react.states {
        let Some((group, level)) = state.config.statuses.level_of(*group_id, *level_no) else {
            println!(
                "[{peer}]   作用「{}」引用的状态 {group_id}#{level_no} 不在状态表里，整条跳过",
                react.name
            );
            return Ok(false);
        };
        match status_impact(level, &state.config.effects) {
            Ok(impact) => plans.push((group, level, impact)),
            Err(unsupported) => {
                println!(
                    "[{peer}]   作用「{}」的效果 {} 是 TypeID {}，一期没做（临时加减益等）",
                    react.name, unsupported.effect_id, unsupported.type_id
                );
                return Ok(false);
            }
        }
    }
    if plans.is_empty() {
        return Ok(false);
    }

    let key = actor_id as i64;

    // 血 / 蓝满时喝药没有任何效果，客户端也不拦：MedicineClient!sub_10002EF0
    // 发包前只判「物品在不在、数量够不够、模板有没有使用效果」，连血量都不读。
    // 所以「提示用户并且不让他用」必须服务端做 —— 拒掉并且**不扣数量**。
    //
    // 只回血 / 只回蓝的药各自判各的满；双补药（801 组的 6~8 级、2000 系列）都满才拒。
    let wants_hp = plans
        .iter()
        .any(|(_, _, impact)| impact.hp_instant > 0 || impact.hp_per_pulse > 0);
    let wants_mp = plans
        .iter()
        .any(|(_, _, impact)| impact.mp_instant > 0 || impact.mp_per_pulse > 0);
    let only_restore = plans
        .iter()
        .all(|(_, _, impact)| impact.bonuses.is_empty());
    if only_restore {
        if let Some(runtime) = world_state.actors.get(&key) {
            if let Some(text) = restore_block_reason(
                wants_hp,
                wants_mp,
                runtime.hp,
                runtime.hp_max,
                runtime.mp,
                runtime.mp_max,
            ) {
                println!(
                    "[{peer}]   使用物品 {goods_id}（作用「{}」）：{text}（血 {}/{} 蓝 {}/{}），拒绝使用且不扣数量",
                    react.name, runtime.hp, runtime.hp_max, runtime.mp, runtime.mp_max
                );
                push_notice(writer, actor_id, text)?;
                return Ok(false);
            }
        }
    }

    // 瞬回药的共享冷却。放在满血检查之后：血满时说「已满」比说「暂时无法使用」更准确。
    let instant_hp = plans.iter().any(|(_, _, impact)| impact.hp_instant > 0);
    let instant_mp = plans.iter().any(|(_, _, impact)| impact.mp_instant > 0);
    if instant_hp || instant_mp {
        if let Some(runtime) = world_state.actors.get(&key) {
            if !runtime.instant_potion_ready(instant_hp, instant_mp, now_ms) {
                println!(
                    "[{peer}]   使用物品 {goods_id}（作用「{}」）：瞬回药共享冷却中，拒绝使用且不扣数量",
                    react.name
                );
                push_notice(writer, actor_id, "暂时无法使用该物品")?;
                return Ok(false);
            }
        }
    }

    // BUFF 药（攻防 / 生命上限）挂上前后，面板上的数值会变，下面要拿差值决定要不要重发。
    let bonus_before = StatusBonuses::sum_of(
        world_state
            .statuses
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );

    let mut hp_gain = 0i32;
    let mut mp_gain = 0i32;
    let mut pending: Vec<ActiveStatus> = Vec::new();
    for (group, level, impact) in &plans {
        hp_gain = hp_gain.saturating_add(impact.hp_instant);
        mp_gain = mp_gain.saturating_add(impact.mp_instant);
        if impact.needs_status() {
            pending.push(ActiveStatus::new(
                group,
                level,
                *impact,
                now_ms,
                group.should_send_to_client(level),
            ));
        }
    }

    // 同组只保留一个等级：高等级覆盖低等级，低等级直接拒绝（不扣数量）。
    //
    // 客户端的 CStatus 表是 32 个槽，AddStatus（StatusClient!0x100074D0）只在
    // 「同组 + vtable[3] 的两个 dword 都相同」时复用槽位，不同等级会各占一格 ——
    // 所以替换必须服务端先发 REMOVE 再发 ADD，光发 ADD 会看到两个图标叠着，
    // 面板也会按两份加成算（2026-11-27 实测：3 档和 4 档一起喝，法防 +144+210）。
    if !pending.is_empty() {
        // 同组已有的状态连剩余时间一起取：5 分钟阈值要看它。
        let existing: Vec<(i32, i32, String, i32)> = world_state
            .statuses
            .get(&key)
            .map(|list| {
                list.iter()
                    .map(|status| {
                        (
                            status.group_id,
                            status.level,
                            status.name.clone(),
                            status.remaining_ms(now_ms),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        // 血蓝回复药不分档：同组任意等级挂着、剩余还超过 5 秒就拦。
        // 用户 2026-11-28 定「这里没有等级限制，只要过了 5 秒就可以续」，
        // 且拦下时**不报剩余秒数**，只说暂时无法使用。
        if let Some((name, remaining)) = restore_refresh_blocked(&existing, &pending) {
            println!(
                "[{peer}]   使用物品 {goods_id}（作用「{}」）：回复状态「{name}」还剩 {remaining}ms，拒绝使用且不扣数量",
                react.name
            );
            push_notice(writer, actor_id, "暂时无法使用该物品")?;
            return Ok(false);
        }
        if let Some((group_id, level, _, _)) = higher_level_conflict(&existing, &pending) {
            let text = "已有更高级的效果";
            println!(
                "[{peer}]   使用物品 {goods_id}（作用「{}」）：组 {group_id} 已挂着 {level} 档，拒绝使用且不扣数量",
                react.name
            );
            push_notice(writer, actor_id, text)?;
            return Ok(false);
        }
        // 同档且剩余还多：这次用下去只是白扣一瓶药，告知剩余时间并拒掉。
        if let Some((name, remaining)) = same_level_refresh_blocked(&existing, &pending) {
            let text = format!("当前效果还剩 {} 分钟", minutes_ceil(remaining));
            println!(
                "[{peer}]   使用物品 {goods_id}（作用「{}」）：同档「{name}」还剩 {remaining}ms，拒绝使用且不扣数量",
                react.name
            );
            push_notice(writer, actor_id, &text)?;
            return Ok(false);
        }
    }

    // 同组替换：等级相同就是刷新时长，等级更高就顶掉旧的。
    // 被顶掉的旧状态如果给客户端发过，必须先发 REMOVE，否则它的图标会一直留着
    // （客户端不会因为收到同组的 ADD 就自动清掉另一个槽）。
    let mut newly: Vec<ActiveStatus> = Vec::new();
    let mut replaced: Vec<ActiveStatus> = Vec::new();
    if !pending.is_empty() {
        let list = world_state.statuses.entry(key).or_default();
        for status in pending {
            let mut keep = Vec::with_capacity(list.len());
            for existing in list.drain(..) {
                if existing.group_id != status.group_id {
                    keep.push(existing);
                } else if existing.status_id != status.status_id {
                    replaced.push(existing);
                }
                // 同 status_id 的旧状态直接丢掉：等价于刷新，不用发 REMOVE。
            }
            *list = keep;
            list.push(status.clone());
            newly.push(status);
        }
    }

    let bonus_after = StatusBonuses::sum_of(
        world_state
            .statuses
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );

    // 瞬时结算（瞬补药就是这条路径：Time = 25，PicID = 0，连状态包都不发）。
    let (hp_after, mp_after, hp_changed, mp_changed) = {
        let Some(runtime) = world_state.actors.get_mut(&key) else {
            println!("[{peer}]   物品 {goods_id} → actor {actor_id} 不在线，忽略本次使用");
            return Ok(false);
        };
        let before_hp = runtime.hp;
        let before_mp = runtime.mp;
        if hp_gain > 0 {
            runtime.heal(hp_gain);
        }
        if mp_gain > 0 {
            runtime.mp = runtime.mp.saturating_add(mp_gain).min(runtime.mp_max);
        }
        // 瞬回药记共享冷却；持续回复药不记 —— 它的 5 秒窗口看状态剩余时间。
        if instant_hp || instant_mp {
            runtime.mark_instant_potion(
                instant_hp,
                instant_mp,
                now_ms,
                INSTANT_POTION_COOLDOWN_MS,
            );
        }
        (
            runtime.hp,
            runtime.mp,
            runtime.hp != before_hp,
            runtime.mp != before_mp,
        )
    };
    if hp_changed {
        push_sync_prop(writer, actor_id, PROP_HP, hp_after)?;
    }
    if mp_changed {
        push_sync_prop(writer, actor_id, PROP_MP, mp_after)?;
    }

    println!(
        "[{peer}]   使用物品 {goods_id}（作用「{}」）：瞬回 血{hp_gain} 蓝{mp_gain}，挂 {} 个状态、顶掉 {} 个旧档",
        react.name,
        newly.len(),
        replaced.len()
    );
    // 攻防 / 生命上限变了就必须重发整包：上限走 sync_caps，物攻法攻物防法防
    // 只在私有上下文里下发，单属性同步包覆盖不到（客户端面板会停在旧值）。
    if bonus_after != bonus_before {
        resync_panel_after_buff(state, world_state, peer, actor_id, writer);
    }

    // 先撤旧的再上新的，否则客户端会短暂看到同一组两个图标。
    for status in &replaced {
        if status.sent_to_client {
            send_status(writer, actor_id, status, now_ms, STATUS_REMOVE)?;
            println!(
                "[{peer}]     顶掉旧状态 {}({}) 组{} 等级{}",
                status.name, status.status_id, status.group_id, status.level
            );
        }
    }
    for status in &newly {
        println!(
            "[{peer}]     状态 {}({}) 组{} 等级{} 到期 {}ms",
            status.name, status.status_id, status.group_id, status.level, status.expires_at_ms
        );
        if status.sent_to_client {
            send_status(writer, actor_id, status, now_ms, STATUS_ADD)?;
        }
    }
    // 只给带加成的限时状态报「获得」：续命丹这类 10 秒的持续回复药每喝一口都
    // 弹一条太吵，用户要的是攻防 / 生命上限药水的确认感。
    for status in &newly {
        if status.bonuses.is_empty() {
            continue;
        }
        let text = format!(
            "获得「{}」{}分钟",
            status.name,
            status.remaining_ms(now_ms).max(0) / 60_000
        );
        push_notice(writer, actor_id, &text)?;
    }
    Ok(true)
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
    if world_state.statuses.is_empty() {
        return;
    }
    let actor_ids: Vec<i64> = world_state.statuses.keys().copied().collect();
    for actor_id in actor_ids {
        let mut expired: Vec<ActiveStatus> = Vec::new();
        let mut low_time_notices: Vec<String> = Vec::new();
        let (hp_after, mp_after, hp_changed, mp_changed) = {
            let Some(list) = world_state.statuses.get_mut(&actor_id) else {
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
            .statuses
            .get(&actor_id)
            .is_some_and(|list| list.is_empty())
        {
            world_state.statuses.remove(&actor_id);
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
fn higher_level_conflict<'a>(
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
fn restore_refresh_blocked<'a>(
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
fn same_level_refresh_blocked<'a>(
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
fn minutes_ceil(ms: i32) -> i32 {
    (ms.max(0) + 59_999) / 60_000
}

/// 回复药在血 / 蓝已满时的拒绝理由；返回 None = 可以喝。
///
/// 四种组合都在这一个地方判，所以单独抽出来测：
/// - 只回血（续命丹 800 组）：血满就拒
/// - 只回蓝（凝神液 802 组）：蓝满就拒
/// - 双补（801 组 6~8 级、2000 系列）：两个都满才拒
/// - 都不回（纯攻防药水）：调用点有 is_empty 门，根本不会进来
fn restore_block_reason(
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
fn resync_panel_after_buff(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) {
    let key = i64::from(actor_id);
    let bonuses = StatusBonuses::sum_of(
        world_state
            .statuses
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    if let Some(snapshot) = super::player_panel(state, key, bonuses) {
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
    if let Err(error) = super::replay_hero_context(state, world_state, peer, actor_id, writer) {
        println!("[{peer}]   重发主角上下文失败: {error}");
    }
}

/// 屏幕下方黄字提示：THING 动作包 (5,5)，sub_msgid = CSC_SYSTEMMESSAGE (0x103E)。
///
/// 客户端 ChatClient!0x100046F0（CChatClient::Create）里向消息中心注册了
/// AddListener(&this+0x8C, 4158, 3, 0, "CChatClient::Create")，4158 = 0x103E，
/// 接收器就是 CSysMsgReceiver（ChatClient!0x1001C540 的构造函数写这个 vtable）。
///
/// body = [i32 类型][i32 文本字节数][GBK 文本，不带 NUL]，与 .1 客户端
/// ChatClient!0x1001CB10（CSysMsgReceiver::OnAction）的读法一致，**前面没有任何子类型前缀**。
///
/// 不再走 root = 6：[2026-11-27 02:01 实测] 那条通道是断线错误框（回调
/// CConnectCloseBox），文本确实弹出来了，但玩家一点确认客户端就退出
/// （trace 里 3 秒后 "释放容器 = 1" / "释放容器 = 2"）。业务提示一律走这里。
pub(crate) fn push_notice(writer: &Sender<Vec<u8>>, actor_id: i32, text: &str) -> io::Result<()> {
    push_system_message(writer, actor_id, NOTICE_TYPE_FLOAT, text)
}

/// 屏幕上方固定公告位（通道 4）。多行用 `\n` 分隔，`CPromptWnd` 会逐行画。
pub(crate) fn push_help_notice(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    text: &str,
) -> io::Result<()> {
    push_system_message(writer, actor_id, NOTICE_TYPE_HELP, text)
}

/// 把铜板数排成「X金X银X铜」。
///
/// 1 金 = 10000 铜，1 银 = 100 铜（用户 2026-12-01 定）。前导的 0 段省掉：
/// 45 铜只显示「45铜」，10000 铜显示「1金」，全 0 显示「0铜」。
///
/// 用户 2026-12-01 二次纠正：数字和单位之间**不要空格**，浮动提示本身
/// 就占一行宽，再塞空格会撑出可视区。
pub(crate) fn format_money(copper: u32) -> String {
    let gold = copper / 10_000;
    let silver = copper % 10_000 / 100;
    let rest = copper % 100;
    let mut parts: Vec<String> = Vec::with_capacity(3);
    if gold > 0 {
        parts.push(format!("{gold}金"));
    }
    if silver > 0 {
        parts.push(format!("{silver}银"));
    }
    if rest > 0 || parts.is_empty() {
        parts.push(format!("{rest}铜"));
    }
    parts.join("")
}

/// 金钱变动的一句话文案。
///
/// 用户 2026-12-01 要的两种句式：
/// - 进账：`{动作}获得1金23银45铜`（动作可以是掉落 / 出售 / 交易 / GM …）
/// - 出账：`{动作}消耗：1金23银45铜`（买入、修理）
pub(crate) fn money_message(action: &str, copper: u32, gained: bool) -> String {
    let amount = format_money(copper);
    if gained {
        format!("{action}获得{amount}")
    } else {
        format!("{action}消耗：{amount}")
    }
}

/// 金钱变动的浮动提示（与 BUFF 提示同一条 SMT_FLOAT 通道）。
pub(crate) fn notify_money(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    action: &str,
    copper: u32,
    gained: bool,
) -> io::Result<()> {
    push_notice(writer, actor_id, &money_message(action, copper, gained))
}

/// 组系统消息 body：[i32 类型][i32 文本字节数][GBK 文本]。
///
/// 抽成纯函数是为了让测试直接盯住「8 字节头」这条硬约束 —— 客户端
/// ChatClient!0x1001CB10 的判据是 `nLen == [body+4] + 8`，多一个字节都不行。
fn system_message_body(message_type: i32, text: &str) -> Vec<u8> {
    let gbk = super::encode_gbk(text);
    let mut body = Vec::with_capacity(NOTICE_HEAD_LEN + gbk.len());
    body.extend_from_slice(&message_type.to_le_bytes());
    body.extend_from_slice(&(gbk.len() as i32).to_le_bytes());
    body.extend_from_slice(&gbk);
    body
}

/// 发一条系统消息（SMT_*），客户端按 nType 决定投到哪个提示通道。
pub(crate) fn push_system_message(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    message_type: i32,
    text: &str,
) -> io::Result<()> {
    // .1 客户端 ChatClient!0x1001CB10 的判据是 `nLen == [body+4] + 8` 且 `nLen >= 8`，
    // 再从 body+8 拷 [body+4] 字节文本（上限 510）。原厂 SSysMessage 的 nSoundID 这一版
    // 已经被删掉，只剩 [类型][长度] 两段 —— 多发 4 字节就是整包静默丢弃。
    // [2026-11-28] 用户点了四次 GM 面板一次都没显示，就是因为这里还在按原厂 12 字节发。
    let body = system_message_body(message_type, text);
    let mut packet = vec![0u8; 32 + body.len()];
    let len = encode_thing_action(actor_id as i64, CSC_SYSTEMMESSAGE, &body, &mut packet).map_err(
        |error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("提示包组包失败: {error:?}"),
            )
        },
    )?;
    send_via(writer, &packet[..len])
}

/// 单属性同步（`root = 0x0F`，13 字节）。血蓝可能超过 65535，必须走单属性包。
fn push_sync_prop(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    prop_id: u8,
    value: i32,
) -> io::Result<()> {
    let packet = encode_single_prop(SYNC_CTRL_TYPE_ACTOR, actor_id as u32, prop_id, value);
    send_via(writer, &packet)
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
    fn format_money_drops_leading_zero_segments() {
        assert_eq!(format_money(1_009_999), "100金99银99铜");
        assert_eq!(format_money(10_000), "1金");
        assert_eq!(format_money(12_345), "1金23银45铜");
        assert_eq!(format_money(45), "45铜");
        assert_eq!(format_money(0), "0铜");
    }

    #[test]
    fn money_message_uses_gain_and_spend_phrasings() {
        assert_eq!(
            money_message("掉落", 12_345, true),
            "掉落获得1金23银45铜"
        );
        assert_eq!(
            money_message("购买", 12_345, false),
            "购买消耗：1金23银45铜"
        );
    }

    #[test]
    fn system_message_body_is_eight_byte_head_plus_text() {
        let body = system_message_body(3, "满血");
        assert_eq!(body.len(), 12, "两个 DWORD 头 + GBK 文本（满血 = 4 字节）");
        let dword =
            |at: usize| i32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]]);
        assert_eq!(dword(0), 3, "SMT_UNDER 在 +0x00");
        assert_eq!(dword(4), 4, "文本字节数在 +0x04");
        assert_eq!(&body[8..], &[0xC2, 0xFA, 0xD1, 0xAA], "文本从 +0x08 起，GBK 编码");
        assert_eq!(
            body.len() as i32,
            dword(4) + 8,
            "客户端判据 nLen == [body+4] + 8 必须成立"
        );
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
