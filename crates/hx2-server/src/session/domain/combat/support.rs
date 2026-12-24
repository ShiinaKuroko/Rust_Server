//! 非伤害技能结算：治疗/群疗、驱散、复活、形态切换、友方增益与敌对减益。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::sync::PROP_HP;
use hx2_proto::skill::{encode_cure_effect, hit_reach, ACTION_CURE};
use hx2_proto::types::POINTS;

use crate::session::domain::actor::panel::PlayerPanel;
use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::combat::packets::visible_recipients;
use crate::session::domain::combat::skills::common::is_hostile_monster;
use crate::session::domain::combat::skills::mage::{ground_fire_params, resolve_ground_fire_wave};
use crate::session::domain::combat::skills::priest::{
    resolve_dispel, resolve_revive, resolve_shapeshift_status_id, SHAPESHIFT_GROUPS, SKILL_GANLU,
    SKILL_HUANHUN,
};
use crate::session::domain::combat::skills::warrior::STATUS_PANSHI;
use crate::session::domain::combat::spatial::find_hostile_monsters_in_radius;
use crate::session::domain::status::{
    apply_monster_debuff, apply_skill_status_with_cure, toggle_skill_status,
};
use crate::session::domain::world::world_loop::Delayed;
use crate::session::{AppState, ThingId, WorldState};

const AOE_SEARCH_RADIUS: i16 = 4;

/// 结算治疗技能（支持自身/友方单体/自身周围群疗，及附带 HOT/瞬回蓝状态）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_heal_skill(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    attacker: ThingId,
    player: &PlayerPanel,
    my_map: Option<i32>,
    my_tile: Option<POINTS>,
    skill_cfg: Option<&hx2_config::Skill>,
    skill_id: u16,
    skill_name: &str,
    effective_level: u16,
    level_info: &hx2_config::SkillLevel,
    primary_target_uid: i64,
    dice: &mut crate::session::domain::actor::runtime::Dice,
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let base_cure = dice.range(level_info.min_cure, level_info.max_cure);
    let spirit_bonus = if level_info.cure_mental_pro > 0 {
        player.five.spirit.max(0) * level_info.cure_mental_pro / 1000
    } else {
        0
    };
    let amount = (base_cure + spirit_bonus).max(1);
    let is_group_heal = skill_cfg.is_some_and(|s| s.attack_type == 6) && level_info.max_targets > 1;
    let mut heal_targets: Vec<i64> = Vec::new();
    if is_group_heal {
        heal_targets.push(attacker.0);
        if let (Some(map_id), Some(mt)) = (my_map, my_tile) {
            let radius = if level_info.width > 0 {
                (level_info.width / 2).max(1) as i16
            } else {
                AOE_SEARCH_RADIUS
            };
            let cap = level_info.max_targets as usize;
            let allies: Vec<i64> = world_state
                .world
                .all_things()
                .filter(|t| {
                    t.map_id == map_id
                        && t.id != attacker
                        && t.monster.is_none()
                        && world_state
                            .actors
                            .get(&t.id.0)
                            .is_some_and(|rt| rt.hp > 0)
                        && (t.tile.x - mt.x).abs().max((t.tile.y - mt.y).abs()) <= radius
                })
                .map(|t| t.id.0)
                .take(cap.saturating_sub(1))
                .collect();
            heal_targets.extend(allies);
        }
    } else if primary_target_uid > 0 && primary_target_uid != attacker.0 {
        let valid_ally = world_state
            .world
            .all_things()
            .find(|t| t.id == ThingId(primary_target_uid) && t.monster.is_none())
            .filter(|t| {
                my_map == Some(t.map_id)
                    && world_state
                        .actors
                        .get(&t.id.0)
                        .is_some_and(|rt| rt.hp > 0)
                    && match my_tile {
                        Some(mt) if level_info.gun_shot > 0 => {
                            (i32::from(t.tile.x) - i32::from(mt.x))
                                .abs()
                                .max((i32::from(t.tile.y) - i32::from(mt.y)).abs())
                                <= hit_reach(level_info.gun_shot)
                        }
                        _ => true,
                    }
            })
            .map(|t| t.id.0);
        heal_targets.push(valid_ally.unwrap_or(attacker.0));
    } else {
        heal_targets.push(attacker.0);
    }

    let mut recipients = visible_recipients(world_state, my_map, my_tile);
    if !recipients.contains(&attacker.0) {
        recipients.push(attacker.0);
    }
    for target_uid in heal_targets {
        let (hp_before, hp_after, hp_max, healed) = world_state
            .actors
            .get_mut(&target_uid)
            .map(|runtime| {
                let before = runtime.hp;
                let h = runtime.heal(amount);
                (before, runtime.hp, runtime.hp_max, h)
            })
            .unwrap_or((0, 0, 0, 0));
        let cure_body = encode_cure_effect(Some(target_uid as u64), skill_id, amount);
        let mut cure_packet = [0u8; 64];
        if let Ok(len) = hx2_proto::wire::encode_thing_action(
            target_uid,
            ACTION_CURE,
            &cure_body,
            &mut cure_packet,
        ) {
            let delivered = state.registry.send_many(&recipients, &cure_packet[..len]);
            if delivered == 0 && target_uid == attacker.0 {
                let _ = writer.send(cure_packet[..len].to_vec());
            }
        }
        let target_sender = state.registry.sender_of(target_uid);
        let prop_writer = target_sender.as_ref().unwrap_or(writer);
        let _ = push_sync_prop(prop_writer, target_uid as i32, PROP_HP, hp_after);
        if level_info.has_status() {
            let status_lv = if level_info.status_level > 0 {
                level_info.status_level
            } else {
                i32::from(effective_level)
            };
            let _ = apply_skill_status_with_cure(
                state,
                world_state,
                peer,
                target_uid as i32,
                level_info.status_id,
                status_lv,
                now,
                amount,
                prop_writer,
            );
        }
        println!(
            "[{peer}] [公式DEBUG][治疗] {skill_name}({skill_id}) Lv.{effective_level} target={target_uid} 区间=[{},{}] 掷出={base_cure} + 精神{}*{}‰={spirit_bonus} => 总={amount} 实回={healed} 血量={hp_before}->{hp_after}/{hp_max}",
            level_info.min_cure,
            level_info.max_cure,
            player.five.spirit,
            level_info.cure_mental_pro,
        );
    }
    Ok(())
}

/// 结算非伤害非治疗技能（驱散、复活、形态切换、友方增益、敌对减益及地火焦熔）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_non_damage_skill(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    delayed: &mut Vec<Delayed>,
    connection_id: u64,
    peer: &str,
    attacker: ThingId,
    player: &PlayerPanel,
    my_map: Option<i32>,
    my_tile: Option<POINTS>,
    skill_cfg: Option<&hx2_config::Skill>,
    skill_id: u16,
    skill_name: &str,
    effective_level: u16,
    level_info: &hx2_config::SkillLevel,
    primary_target_uid: i64,
    cast_x: i16,
    cast_y: i16,
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if skill_id == SKILL_GANLU {
        resolve_dispel(state, world_state, peer, attacker, primary_target_uid, writer);
        return Ok(());
    }
    if skill_id == SKILL_HUANHUN {
        resolve_revive(
            state,
            world_state,
            peer,
            attacker,
            my_map,
            my_tile,
            skill_id,
            effective_level,
            level_info,
            primary_target_uid,
            writer,
        );
        return Ok(());
    }
    if !level_info.has_status() {
        return Ok(());
    }
    let status_lv = if level_info.status_level > 0 {
        level_info.status_level
    } else {
        i32::from(effective_level)
    };
    if level_info.have_status == 2 {
        let target_status_id = resolve_shapeshift_status_id(skill_id, player.sex, level_info);
        let is_toggle = target_status_id == STATUS_PANSHI
            || SHAPESHIFT_GROUPS.contains(&target_status_id)
            || state
                .config
                .statuses
                .level_of(target_status_id, status_lv)
                .and_then(|(_, lvl)| {
                    hx2_actor::status::status_impact(lvl, &state.config.effects).ok()
                })
                .is_some_and(|imp| imp.is_shape_toggle);
        if is_toggle {
            let _ = toggle_skill_status(
                state,
                world_state,
                peer,
                attacker.0 as i32,
                target_status_id,
                status_lv,
                now,
                writer,
            );
        } else {
            let target_uid = if skill_cfg.is_some_and(|s| s.attack_type == 1)
                && primary_target_uid > 0
                && primary_target_uid != attacker.0
            {
                world_state
                    .world
                    .all_things()
                    .find(|t| t.id == ThingId(primary_target_uid) && t.monster.is_none())
                    .filter(|t| {
                        my_map == Some(t.map_id)
                            && world_state
                                .actors
                                .get(&t.id.0)
                                .is_some_and(|rt| rt.hp > 0)
                            && match my_tile {
                                Some(mt) if level_info.gun_shot > 0 => {
                                    (i32::from(t.tile.x) - i32::from(mt.x))
                                        .abs()
                                        .max((i32::from(t.tile.y) - i32::from(mt.y)).abs())
                                        <= hit_reach(level_info.gun_shot)
                                }
                                _ => true,
                            }
                    })
                    .map(|t| t.id.0)
                    .unwrap_or(attacker.0)
            } else {
                attacker.0
            };
            let target_sender = state.registry.sender_of(target_uid);
            let prop_writer = target_sender.as_ref().unwrap_or(writer);
            let base_cure = player.panel.magic_attack_mid().round().max(0.0) as i32;
            let _ = apply_skill_status_with_cure(
                state,
                world_state,
                peer,
                target_uid as i32,
                target_status_id,
                status_lv,
                now,
                base_cure,
                prop_writer,
            );
        }
        return Ok(());
    }

    if level_info.have_status == 1 {
        let is_ground_hazard = skill_cfg.is_some_and(|s| s.attack_type == 5);
        let is_self_aoe = skill_cfg.is_some_and(|s| s.attack_type == 6)
            || is_ground_hazard
            || level_info.width > 0
            || level_info.max_targets > 1;
        if is_self_aoe {
            let radius = if level_info.width > 0 {
                (level_info.width / 2).max(1) as i16
            } else {
                AOE_SEARCH_RADIUS
            };
            let cap = if level_info.max_targets > 1 {
                level_info.max_targets as usize
            } else {
                12
            };
            let center_opt = if is_ground_hazard {
                my_map.map(|m| {
                    let x = if cast_x != 0 {
                        cast_x
                    } else {
                        my_tile.map(|t| t.x).unwrap_or(0)
                    };
                    let y = if cast_y != 0 {
                        cast_y
                    } else {
                        my_tile.map(|t| t.y).unwrap_or(0)
                    };
                    (m, POINTS::new(x, y))
                })
            } else {
                my_map.zip(my_tile)
            };
            let debuff_targets = match center_opt {
                Some((map_id, ct)) => {
                    find_hostile_monsters_in_radius(state, world_state, map_id, ct, radius, 0, cap)
                }
                None => Vec::new(),
            };
            if debuff_targets.is_empty() {
                println!("[{peer}]   {skill_name}({skill_id}) 周围 {radius} 格内无敌对目标");
            }
            let fire_params = ground_fire_params(state, skill_id, level_info.status_id, status_lv);
            for (t_uid, t_map, t_tpl, t_tile, t_lvl, _hp) in debuff_targets {
                let recipients = visible_recipients(world_state, Some(t_map), Some(t_tile));
                if let Some((pct, flat)) = fire_params {
                    resolve_ground_fire_wave(
                        state,
                        world_state,
                        delayed,
                        connection_id,
                        peer,
                        attacker,
                        player,
                        skill_id,
                        skill_name,
                        t_uid,
                        t_map,
                        t_tile,
                        t_tpl,
                        t_lvl,
                        pct,
                        flat,
                        &recipients,
                        now,
                        writer,
                    )?;
                } else {
                    apply_monster_debuff(
                        state,
                        world_state,
                        peer,
                        t_uid,
                        t_map,
                        level_info.status_id,
                        status_lv,
                        attacker.0,
                        player.panel.attack_mid(),
                        player.panel.magic_attack_mid(),
                        player.level,
                        skill_id,
                        now,
                        &recipients,
                    );
                }
            }
        } else if primary_target_uid > 0 && primary_target_uid != attacker.0 {
            let target_monster = world_state
                .world
                .all_things()
                .find(|t| {
                    t.id == ThingId(primary_target_uid)
                        && t.monster.as_ref().is_some_and(|m| {
                            m.hp > 0 && is_hostile_monster(state, m.template_id, m.is_npc)
                        })
                })
                .map(|t| (t.map_id, t.tile));
            if let Some((target_map, target_tile)) = target_monster {
                let recipients =
                    visible_recipients(world_state, Some(target_map), Some(target_tile));
                apply_monster_debuff(
                    state,
                    world_state,
                    peer,
                    primary_target_uid,
                    target_map,
                    level_info.status_id,
                    status_lv,
                    attacker.0,
                    player.panel.attack_mid(),
                    player.panel.magic_attack_mid(),
                    player.level,
                    skill_id,
                    now,
                    &recipients,
                );
            }
        }
    }
    Ok(())
}
