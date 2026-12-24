//! 状态世界节拍：先结算持续回复，再判定到期与衔接状态，最后驱动怪物 Debuff tick。

use std::sync::Arc;

use hx2_actor::status::ActiveStatus;
use hx2_actor::sync::{PROP_HP, PROP_MP};

use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::monster::debuff::tick_monster_debuffs;
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::policy::minutes_ceil;
use crate::session::domain::status::{
    apply_skill_status, resync_panel_after_buff, send_cure_flow, send_status, STATUS_REMOVE,
};
use crate::session::world_state::WorldState;
use crate::session::AppState;

/// 结算所有在线角色状态与怪物 Debuff；顺序必须先脉冲后到期，避免少给最后一口。
pub(crate) fn tick_statuses(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    if !world_state.status.lists.is_empty() {
        let actor_ids: Vec<i64> = world_state.status.lists.keys().copied().collect();
        for actor_id in actor_ids {
            let mut expired: Vec<ActiveStatus> = Vec::new();
            let mut low_time_notices: Vec<String> = Vec::new();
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
                let Some(list) = world_state.status.lists.get_mut(&actor_id) else {
                    continue;
                };
                let Some(runtime) = world_state.actors.get_mut(&actor_id) else {
                    list.clear();
                    continue;
                };
                let before_hp = runtime.hp;
                let before_mp = runtime.mp;
                for status in list.iter_mut() {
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

            let bonus_expired = expired.iter().any(|status| {
                !status.bonuses.is_empty()
                    || status.is_shape_toggle
                    || crate::session::domain::actor::panel::PRIEST_SHAPESHIFT_GROUPS
                        .contains(&status.group_id)
            });
            let chain_statuses: Vec<(i32, i32)> = expired
                .iter()
                .filter_map(|status| status.end_start)
                .collect();
            let sender = state.registry.sender_of(actor_id);
            if let Some(sender) = sender.as_ref() {
                for text in &low_time_notices {
                    let _ = push_notice(sender, actor_id as i32, text);
                }
            }
            if hp_changed || mp_changed || !expired.is_empty() {
                if hp_changed || mp_changed {
                    println!(
                        "  [公式DEBUG][药品跳跳] actor={actor_id} HP={before_hp}->{hp_after}/{hp_max} MP={before_mp}->{mp_after}/{mp_max}"
                    );
                }
                if let Some(sender) = sender.as_ref() {
                    if hp_changed {
                        let _ = push_sync_prop(sender, actor_id as i32, PROP_HP, hp_after);
                        if hp_after > before_hp {
                            let _ = send_cure_flow(sender, actor_id as i32, hp_after - before_hp);
                        }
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
                            if status.end_start.is_none() {
                                let _ = push_notice(
                                    sender,
                                    actor_id as i32,
                                    &format!("「{}」效果已结束", status.name),
                                );
                            }
                        }
                        println!(
                            "  [tick {now_ms}ms] 状态 {}({}) 到期移除{}",
                            status.name,
                            status.status_id,
                            if let Some((ng, nl)) = status.end_start {
                                format!(" -> 衔接 {ng}#{nl}")
                            } else {
                                String::new()
                            },
                        );
                    }
                    for (next_gid, next_lv) in chain_statuses {
                        let _ = apply_skill_status(
                            state,
                            world_state,
                            "场景服",
                            actor_id as i32,
                            next_gid,
                            next_lv,
                            now_ms,
                            sender,
                        );
                    }
                    if bonus_expired {
                        resync_panel_after_buff(
                            state,
                            world_state,
                            "场景服",
                            actor_id as i32,
                            sender,
                        );
                    }
                }
            }
            if world_state
                .status
                .lists
                .get(&actor_id)
                .is_some_and(|list| list.is_empty())
            {
                world_state.status.lists.remove(&actor_id);
            }
        }
    }
    tick_monster_debuffs(state, world_state, now_ms);
}
