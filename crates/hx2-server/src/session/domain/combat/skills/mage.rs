//! 法师技能组特殊规则（瞬移、寒冰冻、玄冰破溅射、地火焦熔、雾隐迷踪）。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::types::POINTS;
use hx2_proto::wire::DAMAGE_FLAG_NORMAL;

use crate::session::domain::actor::encode_brush_prop;
use crate::session::domain::actor::panel::PlayerPanel;
use crate::session::domain::combat::death::handle_monster_death;
use crate::session::domain::combat::skills::common::{
    TRAINING_DUMMY_MAX_HP, TRAINING_DUMMY_REFILL_THRESHOLD, TRAINING_DUMMY_TEMPLATE_ID,
};
use crate::session::domain::status::break_monster_damage_debuffs;
use crate::session::domain::world::world_loop::Delayed;
use crate::session::{AppState, ThingId, WorldState};

pub(crate) const SKILL_XUANBINGPO: u16 = 31;
pub(crate) const SKILL_DIHUO: u16 = 32;
pub(crate) const BLINK_CLEANSE_SLOW_GROUPS: [i32; 2] = [3, 20];

/// 地火焦熔（skill 32）原表写 20×500ms，规整为文案对应的 10×1000ms。
pub(crate) fn normalize_wave_timing(skill_id: u16, attack_num: i32, time_space: i32) -> (i32, i32) {
    if skill_id == SKILL_DIHUO && attack_num >= 20 && time_space == 500 {
        (10, 1000)
    } else {
        (attack_num.max(1), time_space.max(0))
    }
}

/// 玄冰破（skill 31）爆裂溅射：副目标改用 `Ex_SpCoeffient`。
pub(crate) fn is_splash_hit(
    skill_id: u16,
    target_uid: i64,
    primary_target_uid: i64,
    skill_level: Option<&hx2_config::SkillLevel>,
) -> bool {
    skill_id == SKILL_XUANBINGPO
        && target_uid != primary_target_uid
        && skill_level.is_some_and(|l| l.sp_coeffient > 0)
}

/// 提取地火焦熔（skill 32）状态里的火系灼烧参数 `(pct, flat)`。
pub(crate) fn ground_fire_params(
    state: &Arc<AppState>,
    skill_id: u16,
    status_id: i32,
    status_lv: i32,
) -> Option<(i32, i32)> {
    (skill_id == SKILL_DIHUO).then(|| {
        state
            .config
            .statuses
            .level_of(status_id, status_lv)
            .and_then(|(_, lvl)| {
                lvl.effects.iter().find_map(|eid| {
                    let entry = state.config.effects.get(*eid)?;
                    if entry.type_id == 151 {
                        let pct = entry.param_list.first().copied().unwrap_or(entry.params);
                        let flat = entry.param_list.get(1).copied().unwrap_or(0);
                        Some((pct, flat))
                    } else {
                        None
                    }
                })
            })
    })?
}

/// 结算地火焦熔（skill 32）单目标单波灼烧伤害（死亡统一走 `handle_monster_death`）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_ground_fire_wave(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    delayed: &mut Vec<Delayed>,
    connection_id: u64,
    peer: &str,
    attacker: ThingId,
    player: &PlayerPanel,
    skill_id: u16,
    skill_name: &str,
    t_uid: i64,
    t_map: i32,
    t_tile: POINTS,
    t_tpl: u32,
    t_lvl: i32,
    pct: i32,
    flat: i32,
    recipients: &[i64],
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if world_state.status.is_monster_invincible(t_uid, now) {
        println!(
            "[{peer}] [公式DEBUG][免疫] {skill_name}({skill_id}) uid=0x{t_uid:08X} 处于禁锢/无敌状态，免疫地火伤害"
        );
        return Ok(());
    }
    let template = state.config.monster.get(t_tpl as i32);
    let eff_level = if t_lvl > 0 {
        t_lvl as u32
    } else {
        template
            .map(|t| u32::try_from(t.level + 1).unwrap_or(1).max(1))
            .unwrap_or(1)
    };
    let raw_fire_def = template
        .map(|t| f64::from(t.defense_against(2).max(0)))
        .unwrap_or(0.0);
    let def_delta = world_state.status.monster_defense_delta(t_uid, 2, now);
    let def_pct = world_state.status.monster_defense_pct(t_uid, 2, now);
    let fire_def = ((raw_fire_def + f64::from(def_delta)) * (1.0 + f64::from(def_pct) / 100.0)).max(0.0);
    let dr = hx2_actor::defense_reduction(fire_def, eff_level);
    let magic_atk = player.panel.magic_attack_mid() + player.elemental_attack[0];
    let raw = (magic_atk + f64::from(flat)) * (f64::from(pct) / 100.0);
    let vuln_pct = world_state.status.monster_vuln_pct(t_uid, now).max(0);
    let dmg = (raw * (1.0 - dr) * (1.0 + f64::from(vuln_pct) / 100.0)).round().max(1.0) as u32;
    let max_hp = template
        .map(|t| t.hp.max(1) as u32)
        .unwrap_or(TRAINING_DUMMY_MAX_HP);
    let Some((hp_before, hp_after, died, refilled)) = world_state
        .world
        .map_mut(t_map)
        .and_then(|m| m.thing_mut(ThingId(t_uid)))
        .and_then(|t| t.monster.as_mut())
        .map(|m| {
            let before = m.hp;
            m.hp = m.hp.saturating_sub(dmg);
            let mut refilled = false;
            if t_tpl == TRAINING_DUMMY_TEMPLATE_ID && m.hp < TRAINING_DUMMY_REFILL_THRESHOLD {
                m.hp = TRAINING_DUMMY_MAX_HP;
                refilled = true;
            }
            (before, m.hp, m.hp == 0, refilled)
        })
    else {
        return Ok(());
    };
    let mut buf = [0u8; 64];
    if let Ok(len) = hx2_proto::wire::encode_damage_action(
        t_uid,
        attacker.0,
        skill_id,
        DAMAGE_FLAG_NORMAL,
        dmg as i32,
        &mut buf,
    ) {
        state.registry.send_many(recipients, &buf[..len]);
    }
    if let Some(hp_pkt) = encode_brush_prop(t_uid, 7, hp_after) {
        state.registry.send_many(recipients, &hp_pkt);
    }
    println!(
        "[{peer}] [公式DEBUG][地火灼烧] {skill_name}({skill_id}) uid=0x{t_uid:08X} ({magic_atk:.0}+{flat})×{pct}%={raw:.2} * (1-{dr:.4}) => 终伤={dmg} 怪血={hp_before}->{hp_after}/{max_hp}{}",
        if refilled { "[木桩回满]" } else { "" },
    );
    if died {
        handle_monster_death(
            state,
            world_state,
            delayed,
            connection_id,
            peer,
            attacker,
            t_uid,
            t_tpl,
            template,
            eff_level,
            recipients,
            now,
            writer,
        )?;
    } else {
        break_monster_damage_debuffs(state, world_state, peer, t_uid, t_map, t_tile);
    }
    Ok(())
}
