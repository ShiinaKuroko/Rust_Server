//! 物品效果：右键使用消耗品 → 查作用表 → 挂状态。
//!
//! 状态本身的结算在 \`status\` 域；这里只负责把作用表的一条 \`React\` 翻译成
//! 「挂哪些状态、回多少血蓝」，再交给状态域落地。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{status_impact, ActiveStatus, StatusBonuses};
use hx2_actor::sync::{PROP_HP, PROP_MP};
use hx2_config::react::REACT_TYPE_STATUS;

use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::{
    higher_level_conflict, minutes_ceil, resync_panel_after_buff, restore_block_reason,
    restore_refresh_blocked, same_level_refresh_blocked, send_cure_flow, send_status, STATUS_ADD,
    STATUS_REMOVE,
};
use crate::session::world_state::WorldState;
use crate::session::AppState;

const INSTANT_POTION_COOLDOWN_MS: u64 = 25_000;

/// 持续回复药挂上后，剩余跌破这个值才允许再喝刷新。
///
/// 右键使用一件消耗品。
///
/// 返回 `true` 表示「已经按作用表处理完」，调用方据此决定扣不扣数量；返回 `false`
/// 的几种情况（不是药品、作用类型一期没做、效果表里有未实现的类型）都**不扣数量**。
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
            .status.lists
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

    if hp_gain == 0 && mp_gain == 0 && pending.is_empty() {
        println!(
            "[{peer}]   使用物品 {goods_id}（作用「{}」）：结算结果为 0 且无状态可挂，拒绝消耗",
            react.name
        );
        return Ok(false);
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
            .status.lists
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
        let list = world_state.status.lists.entry(key).or_default();
        for status in pending {
            let mut keep = Vec::with_capacity(list.len());
            for existing in list.drain(..) {
                if existing.group_id != status.group_id {
                    keep.push(existing);
                } else {
                    // 客户端 StatusClient!sub_100074D0 对同 (group_id, level) 的二次
                    // STATUS_ADD 会直接丢弃新对象，不会重置计时也不会重播光效，
                    // 所以无论同档刷新还是换档覆盖都必须先发 REMOVE 再发 ADD。
                    replaced.push(existing);
                }
            }
            *list = keep;
            list.push(status.clone());
            newly.push(status);
        }
    }

    let bonus_after = StatusBonuses::sum_of(
        world_state
            .status.lists
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );

    // 瞬时结算（瞬补药就是这条路径：Time = 25，PicID = 0，连状态包都不发）。
    let (
        before_hp,
        hp_after,
        hp_max,
        before_mp,
        mp_after,
        mp_max,
        hp_changed,
        mp_changed,
    ) = {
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
            before_hp,
            runtime.hp,
            runtime.hp_max,
            before_mp,
            runtime.mp,
            runtime.mp_max,
            runtime.hp != before_hp,
            runtime.mp != before_mp,
        )
    };
    let actual_hp_healed = hp_after.saturating_sub(before_hp);
    let actual_mp_restored = mp_after.saturating_sub(before_mp);
    if hp_changed {
        push_sync_prop(writer, actor_id, PROP_HP, hp_after)?;
        if actual_hp_healed > 0 {
            send_cure_flow(writer, actor_id, actual_hp_healed)?;
        }
    }
    if mp_changed {
        push_sync_prop(writer, actor_id, PROP_MP, mp_after)?;
    }

    println!(
        "[{peer}] [公式DEBUG][药品] 物品={goods_id} 作用「{}」 瞬回HP={hp_gain}(实回+{actual_hp_healed}, {before_hp}->{hp_after}/{hp_max}) 瞬回MP={mp_gain}(实回+{actual_mp_restored}, {before_mp}->{mp_after}/{mp_max}) 挂{}个状态 顶掉{}个旧状态",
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
        let (pic_id, light_effect) = state
            .config
            .statuses
            .get(status.group_id)
            .map(|group| (group.pic_id, group.light_effect))
            .unwrap_or((0, -1));
        println!(
            "[{peer}] [公式DEBUG][药品]   状态 {}({}) {}#{} hp/跳={} mp/跳={} 间隔={}ms LightEffect={light_effect} PicID={pic_id} 下发={} 剩余={}ms",
            status.name,
            status.status_id,
            status.group_id,
            status.level,
            status.hp_per_pulse,
            status.mp_per_pulse,
            status.pulse_interval_ms,
            status.sent_to_client,
            status.remaining_ms(now_ms)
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

