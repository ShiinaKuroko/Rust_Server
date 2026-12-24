//! 暗巫技能组特殊规则（召唤兽拦截、化血吸血、催魂摄魄禁锢）。

use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::sync::PROP_HP;
use hx2_proto::skill::{encode_cure_effect, ACTION_CURE};

use crate::session::domain::actor::push_sync_prop;
use crate::session::{AppState, ThingId, WorldState};

pub(crate) const SKILL_HUAXUE: u16 = 55;
pub(crate) const SUMMON_BLOCKED_SKILLS: [u16; 5] = [52, 58, 59, 61, 62];

/// 召唤兽系技能暂待 AI 阶段开放。
pub(crate) fn is_blocked_summon_skill(skill_id: u16) -> bool {
    SUMMON_BLOCKED_SKILLS.contains(&skill_id)
}

/// 化血（55）：将本次实际伤害等额转化为施法者生命值并广播绿字飘字。
pub(crate) fn apply_life_drain(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    attacker: ThingId,
    skill_id: u16,
    final_damage: u32,
    recipients: &[i64],
    writer: &Sender<Vec<u8>>,
) {
    let drain = final_damage.min(i32::MAX as u32) as i32;
    let (hp_b, hp_a, hp_m, healed) = world_state
        .actors
        .get_mut(&attacker.0)
        .map(|runtime| {
            let before = runtime.hp;
            let h = runtime.heal(drain);
            (before, runtime.hp, runtime.hp_max, h)
        })
        .unwrap_or((0, 0, 0, 0));
    let _ = push_sync_prop(writer, attacker.0 as i32, PROP_HP, hp_a);
    let cure_body = encode_cure_effect(Some(attacker.0 as u64), skill_id, drain);
    let mut cure_packet = [0u8; 64];
    if let Ok(len) = hx2_proto::wire::encode_thing_action(
        attacker.0,
        ACTION_CURE,
        &cure_body,
        &mut cure_packet,
    ) {
        let mut self_recips = recipients.to_vec();
        if !self_recips.contains(&attacker.0) {
            self_recips.push(attacker.0);
        }
        state.registry.send_many(&self_recips, &cure_packet[..len]);
    }
    println!(
        "[{peer}] [公式DEBUG][吸血] 化血(55) 吸取={drain} 实回={healed} 血量={hp_b}->{hp_a}/{hp_m}"
    );
}
