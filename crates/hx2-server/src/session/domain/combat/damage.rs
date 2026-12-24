//! 伤害技能结算：目标检索、V1 伤害公式、调试日志、碎冰、吸血、附带状态与死亡处理。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::skill::hit_reach;
use hx2_proto::types::POINTS;
use hx2_proto::wire::{DAMAGE_FLAG_CRIT, DAMAGE_FLAG_DODGE, DAMAGE_FLAG_NORMAL};

use crate::session::domain::actor::encode_brush_prop;
use crate::session::domain::actor::panel::PlayerPanel;
use crate::session::domain::combat::death::handle_monster_death;
use crate::session::domain::combat::packets::visible_recipients;
use crate::session::domain::combat::skills::common::{
    is_hostile_monster, TRAINING_DUMMY_MAX_HP, TRAINING_DUMMY_REFILL_THRESHOLD,
    TRAINING_DUMMY_TEMPLATE_ID,
};
use crate::session::domain::combat::skills::mage::is_splash_hit;
use crate::session::domain::combat::skills::priest::{SKILL_HEZHANG, SKILL_HUANZHAO};
use crate::session::domain::combat::skills::warlock::{apply_life_drain, SKILL_HUAXUE};
use crate::session::domain::combat::skills::warrior::should_trigger_execute;
use crate::session::domain::combat::spatial::find_hostile_monsters_in_radius;
use crate::session::domain::status::{apply_monster_debuff, break_monster_damage_debuffs};
use crate::session::domain::world::world_loop::Delayed;
use crate::session::{AppState, ThingId, WorldState};

const AOE_SEARCH_RADIUS: i16 = 4;

/// 取出当前属性对应的面板攻击区间与元素附加词条（供公式与日志共用）。
fn attack_band_for(
    player: &PlayerPanel,
    element: Option<hx2_actor::DamageElement>,
) -> (f64, f64, f64) {
    use hx2_actor::DamageElement;
    match element {
        Some(DamageElement::Fire) => (
            player.panel.magic_attack.0,
            player.panel.magic_attack.1,
            player.elemental_attack[0],
        ),
        Some(DamageElement::Ice) => (
            player.panel.magic_attack.0,
            player.panel.magic_attack.1,
            player.elemental_attack[1],
        ),
        Some(DamageElement::Lightning) => (
            player.panel.magic_attack.0,
            player.panel.magic_attack.1,
            player.elemental_attack[2],
        ),
        Some(DamageElement::Dark) => (
            player.panel.magic_attack.0,
            player.panel.magic_attack.1,
            player.elemental_attack[3],
        ),
        Some(DamageElement::Physical) | None => (player.panel.attack.0, player.panel.attack.1, 0.0),
    }
}

/// 结算单体/AOE 伤害技能命中。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_damage_hits(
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
    skill_level: Option<hx2_config::SkillLevel>,
    primary_target_uid: i64,
    cast_x: i16,
    cast_y: i16,
    dice: &mut crate::session::domain::actor::runtime::Dice,
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut targets: Vec<(i64, i32, u32, POINTS, i32, u32)> = Vec::new();
    let max_targets = skill_level
        .map(|lvl| lvl.max_targets.max(1) as usize)
        .unwrap_or(1);
    let is_ground_aoe = skill_cfg.is_some_and(|s| s.attack_type == 5);
    let mut aoe_center: Option<(i32, POINTS)> = None;

    if primary_target_uid > 0 {
        if let Some(thing) = world_state
            .world
            .all_things()
            .find(|thing| thing.id == ThingId(primary_target_uid))
        {
            if let Some(monster) = thing.monster.as_ref() {
                if monster.hp > 0 && is_hostile_monster(state, monster.template_id, monster.is_npc) {
                    // 命中结算二道距离闸：gun_shot * 3 / 2 + 2
                    let in_reach = match (skill_level, my_tile) {
                        (Some(lvl), Some(mt)) if lvl.gun_shot > 0 => {
                            let dist = (i32::from(thing.tile.x) - i32::from(mt.x))
                                .abs()
                                .max((i32::from(thing.tile.y) - i32::from(mt.y)).abs());
                            dist <= hit_reach(lvl.gun_shot)
                        }
                        _ => true,
                    };
                    if in_reach {
                        targets.push((
                            primary_target_uid,
                            thing.map_id,
                            monster.template_id,
                            thing.tile,
                            monster.level,
                            monster.hp,
                        ));
                        aoe_center = Some((thing.map_id, thing.tile));
                    } else {
                        println!(
                            "[{peer}]   技能 {skill_name}({skill_id}) 命中时目标已跑出命中距离，空挥"
                        );
                    }
                }
            }
        }
    }

    if max_targets > 1 || is_ground_aoe {
        let aoe_cap = if max_targets > 1 { max_targets } else { 8 };
        let aoe_radius = skill_level
            .and_then(|l| (l.width > 0).then_some((l.width / 2).max(1) as i16))
            .unwrap_or(AOE_SEARCH_RADIUS);
        let center = aoe_center.or_else(|| {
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
        });
        if let Some((map_id, center_tile)) = center {
            let extra = find_hostile_monsters_in_radius(
                state,
                world_state,
                map_id,
                center_tile,
                aoe_radius,
                primary_target_uid,
                aoe_cap.saturating_sub(targets.len()),
            );
            targets.extend(extra);
        }
    }

    if targets.is_empty() {
        return Ok(());
    }

    let element =
        skill_level.and_then(|level| hx2_actor::DamageElement::from_dam_type(level.dam_type));
    let magical = element.is_some_and(|element| element.is_magical());
    let crit_rate = (if magical {
        player.panel.magic_crit_rate + player.combat.magic_crit_rate
    } else {
        player.panel.crit_rate + player.combat.crit_rate
    })
    .clamp(0.0, 1.0);
    let dam_type = skill_level.map(|level| level.dam_type).unwrap_or(1);
    let base_coeff_percent = skill_level
        .map(|level| f64::from(level.coefficient_percent))
        .unwrap_or(100.0);
    let ignore_defend_percent = skill_level
        .map(|level| f64::from(level.ignore_defend))
        .unwrap_or(0.0);
    let cannot_dodge =
        skill_id == SKILL_HUANZHAO || skill_level.is_some_and(|level| level.not_judge_hedge);
    let (atk_lo, atk_hi, elem_bonus) = attack_band_for(player, element);

    for (target_uid, target_map, template_id, target_tile, spawn_level, target_cur_hp) in targets {
        if world_state.status.is_monster_invincible(target_uid, now) {
            println!(
                "[{peer}] [公式DEBUG][免疫] {skill_name}({skill_id}) 目标 uid=0x{target_uid:08X} 处于禁锢/无敌状态，免疫伤害"
            );
            continue;
        }
        let monster_template = state.config.monster.get(template_id as i32).cloned();
        let monster_max_hp = monster_template
            .as_ref()
            .map(|t| t.hp.max(1) as u32)
            .unwrap_or(TRAINING_DUMMY_MAX_HP);
        let monster_level = if spawn_level > 0 {
            spawn_level as u32
        } else {
            monster_template
                .as_ref()
                .map(|template| u32::try_from(template.level + 1).unwrap_or(1).max(1))
                .unwrap_or(1)
        };
        let raw_defense = monster_template
            .as_ref()
            .map(|template| f64::from(template.defense_against(dam_type).max(0)))
            .unwrap_or(0.0);
        let def_delta = world_state.status.monster_defense_delta(target_uid, dam_type, now);
        let def_pct = world_state.status.monster_defense_pct(target_uid, dam_type, now);
        let defense = ((raw_defense + f64::from(def_delta)) * (1.0 + f64::from(def_pct) / 100.0)).max(0.0);
        let eff_defense =
            (defense * (1.0 - (ignore_defend_percent / 100.0).clamp(0.0, 1.0))).max(0.0);
        let dr = hx2_actor::defense_reduction(eff_defense, monster_level);

        let execute_triggered = should_trigger_execute(
            skill_id,
            skill_level.as_ref(),
            target_cur_hp,
            monster_max_hp,
        );
        let splash_triggered = is_splash_hit(
            skill_id,
            target_uid,
            primary_target_uid,
            skill_level.as_ref(),
        );
        let coeff_percent = if execute_triggered || splash_triggered {
            f64::from(skill_level.map(|l| l.sp_coeffient).unwrap_or(100))
        } else {
            base_coeff_percent
        };

        let rolled_attack = player.roll_attack(element, |lo, hi| dice.range(lo, hi));
        let skill_damage = skill_level
            .map(|level| f64::from(dice.range(level.min_damage, level.max_damage)))
            .unwrap_or(0.0);
        let outcome = hx2_actor::damage_v1_roll_detailed(
            &hx2_actor::DamageInput {
                skill_damage,
                attack: rolled_attack,
                skill_coeff_percent: coeff_percent,
                defender_defense: defense,
                defender_level: monster_level,
                attacker_level: player.level,
                crit_rate,
                crit_multiplier: 2.0,
                damage_reduce: 0.0,
                ignore_defend_percent,
                cannot_dodge,
            },
            &mut |bound| dice.below(bound),
        );
        let vuln_extra = if outcome.is_dodge {
            0
        } else {
            world_state.status.monster_extra_damage(target_uid, now).max(0) as u32
        };
        let vuln_pct = if outcome.is_dodge {
            0
        } else {
            world_state.status.monster_vuln_pct(target_uid, now).max(0)
        };
        let scaled_damage = if vuln_pct > 0 && outcome.damage > 0 {
            (f64::from(outcome.damage) * (1.0 + f64::from(vuln_pct) / 100.0))
                .round()
                .max(1.0) as u32
        } else {
            outcome.damage
        };
        let final_damage = scaled_damage.saturating_add(vuln_extra);
        let (hit_flag, tag) = if outcome.is_dodge {
            (DAMAGE_FLAG_DODGE, "闪避")
        } else if outcome.is_crit {
            (DAMAGE_FLAG_CRIT, "暴击")
        } else {
            (DAMAGE_FLAG_NORMAL, "普通")
        };

        let Some((hp_before, hp_after, died, refilled)) = world_state
            .world
            .map_mut(target_map)
            .and_then(|map| map.thing_mut(ThingId(target_uid)))
            .and_then(|thing| thing.monster.as_mut())
            .map(|monster| {
                let before = monster.hp;
                monster.hp = monster.hp.saturating_sub(final_damage);
                let mut refilled = false;
                if template_id == TRAINING_DUMMY_TEMPLATE_ID
                    && monster.hp < TRAINING_DUMMY_REFILL_THRESHOLD
                {
                    monster.hp = TRAINING_DUMMY_MAX_HP;
                    refilled = true;
                }
                (before, monster.hp, monster.hp == 0, refilled)
            })
        else {
            continue;
        };

        let recipients = visible_recipients(world_state, Some(target_map), Some(target_tile));
        let mut buffer = [0u8; 64];
        match hx2_proto::wire::encode_damage_action(
            target_uid,
            attacker.0,
            skill_id,
            hit_flag,
            final_damage as i32,
            &mut buffer,
        ) {
            Ok(length) => {
                let delivered = state.registry.send_many(&recipients, &buffer[..length]);
                let base_dmg = (skill_damage + rolled_attack) * coeff_percent / 100.0;
                let k = hx2_actor::DEFENSE_K_BASE
                    + hx2_actor::DEFENSE_K_PER_LEVEL * f64::from(monster_level);
                let suppressed = hx2_actor::level_suppress_damage(player.level, monster_level);
                let dodge_rate = if cannot_dodge {
                    0.0
                } else {
                    (hx2_actor::DODGE_BASE
                        + hx2_actor::level_dodge_bonus(player.level, monster_level))
                    .min(0.35)
                };
                let crit_mul = if outcome.is_crit { 2.0 } else { 1.0 };
                let (sk_lo, sk_hi) = skill_level
                    .map(|l| (l.min_damage, l.max_damage))
                    .unwrap_or((0, 0));
                let mut raw_check = base_dmg * (1.0 - dr) * (1.0 - suppressed) * crit_mul;
                if vuln_pct > 0 {
                    raw_check *= 1.0 + f64::from(vuln_pct) / 100.0;
                }
                let extra_flags = format!(
                    "{}{}{}{}",
                    if ignore_defend_percent > 0.0 {
                        format!(" 无视防{ignore_defend_percent:.0}%")
                    } else {
                        String::new()
                    },
                    if cannot_dodge { " 必中" } else { "" },
                    if execute_triggered { " 斩杀!" } else { "" },
                    if splash_triggered { " 爆裂!" } else { "" },
                );
                let vuln_text = match (vuln_pct > 0, vuln_extra > 0) {
                    (true, true) => format!(" * (1+{vuln_pct}%易伤)+易伤{vuln_extra}"),
                    (true, false) => format!(" * (1+{vuln_pct}%易伤)"),
                    (false, true) => format!("+易伤{vuln_extra}"),
                    (false, false) => String::new(),
                };
                let def_delta_text = match (def_delta != 0, def_pct != 0) {
                    (true, true) => format!("{def_delta:+}({def_pct:+}%)"),
                    (true, false) => format!("{def_delta:+}"),
                    (false, true) => format!("({def_pct:+}%)"),
                    (false, false) => String::new(),
                };
                println!(
                    "[{peer}] [公式DEBUG][伤害] {skill_name}({skill_id}) Lv.{effective_level} [{tag}]{extra_flags} 属性={} 攻Lv.{}->守Lv.{monster_level}\n\
                     \x20 攻=[{atk_lo:.0}~{atk_hi:.0}]掷出={:.0}+元素词条{elem_bonus:.0}={rolled_attack:.0} | 技伤=[{sk_lo}~{sk_hi}]掷出={skill_damage:.0} | 系数={coeff_percent:.0}% => base={base_dmg:.2}\n\
                     \x20 防={raw_defense:.0}{def_delta_text}(有效{eff_defense:.0}) K={k:.0} dr={:.2}% | 压制减伤={:.2}% | 闪避率={:.1}% | 暴击率={:.1}%(×{crit_mul:.1})\n\
                     \x20 算式: {base_dmg:.2} * (1-{dr:.4}) * (1-{suppressed:.4}) * {crit_mul:.1}{vuln_text} = {raw_check:.2} => 终伤={final_damage} | 怪血={hp_before}->{hp_after}/{monster_max_hp}{} (发{delivered}人)",
                    element.map(|e| e.name()).unwrap_or("无"),
                    player.level,
                    rolled_attack - elem_bonus,
                    dr * 100.0,
                    suppressed * 100.0,
                    dodge_rate * 100.0,
                    crit_rate * 100.0,
                    if refilled { "[木桩回满]" } else { "" },
                );
            }
            Err(error) => println!("[{peer}]   组 0x1012 伤害包失败: {error:?}"),
        }

        if let Some(hp_packet) = encode_brush_prop(target_uid, 7, hp_after) {
            state.registry.send_many(&recipients, &hp_packet);
        }

        if !died && !outcome.is_dodge && final_damage > 0 {
            break_monster_damage_debuffs(
                state,
                world_state,
                peer,
                target_uid,
                target_map,
                target_tile,
            );
            if skill_id == SKILL_HUAXUE {
                apply_life_drain(
                    state,
                    world_state,
                    peer,
                    attacker,
                    skill_id,
                    final_damage,
                    &recipients,
                    writer,
                );
            }
        }

        if !died && !outcome.is_dodge {
            if let Some(level_info) = skill_level {
                if level_info.has_status() && level_info.have_status != 2 {
                    if level_info.status_id == SKILL_HEZHANG as i32 {
                        println!(
                            "[{peer}] [公式DEBUG][吸蓝] 合掌断魂(50) uid=0x{target_uid:08X} 目标法力削减(AI阶段接入)"
                        );
                    } else {
                        let status_lv = if level_info.status_level > 0 {
                            level_info.status_level
                        } else {
                            i32::from(effective_level)
                        };
                        apply_monster_debuff(
                            state,
                            world_state,
                            peer,
                            target_uid,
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
        }

        if died {
            handle_monster_death(
                state,
                world_state,
                delayed,
                connection_id,
                peer,
                attacker,
                target_uid,
                template_id,
                monster_template.as_ref(),
                monster_level,
                &recipients,
                now,
                writer,
            )?;
        }
    }
    Ok(())
}
