//! 战斗系统主入口：蓄气校验（`0x100A -> 0x1008`）、释放（`0x100B/0x100C`）与命中结算。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::sync::PROP_MP;
use hx2_proto::skill::{
    cast_reach, encode_skill_cast_effect, ACTION_SKILL_CAST_EFFECT, ACTION_SKILL_PREPARE,
    ACTION_SKILL_PREPARE_CAST, ACTION_SKILL_PRE_OVER,
};

use crate::session::domain::actor::panel::{player_panel_with_shape, status_panel_state};
use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::item::dropchest::pick_up_drop_chest;
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::cancel_actor_status_group;
use crate::session::domain::world::world_loop::{Delayed, DelayedAction};
use crate::session::{AppState, CLIENT_THING_ACTION_OFFSET, POINTS, ThingId, WorldState};

pub(crate) mod damage;
pub(crate) mod death;
pub(crate) mod packets;
pub(crate) mod skills;
pub(crate) mod spatial;
pub(crate) mod support;

pub(crate) use skills::common::{
    TRAINING_DUMMY_MAX_HP, TRAINING_DUMMY_REFILL_THRESHOLD, TRAINING_DUMMY_TEMPLATE_ID,
};

use damage::resolve_damage_hits;
use packets::{broadcast_change_loc_for_skill, broadcast_skill_effect, send_skill_fail};
use skills::common::{is_hostile_monster, lookup_skill_level};
use skills::mage::{self, BLINK_CLEANSE_SLOW_GROUPS};
use skills::priest::{self, break_stealth_on_offensive_cast, SKILL_STEALTH, SKILL_XUANLONGSUO};
use skills::warlock::is_blocked_summon_skill;
use skills::warrior::is_charge_skill;
use spatial::{clamp_distance, pick_blink_destination, pick_charge_destination};
use support::{resolve_heal_skill, resolve_non_damage_skill};

const COOLDOWN_JITTER_TOLERANCE_MS: i32 = 50;

/// 蓄气完成：若序列号仍有效，下发 32B `0x1008`（`SkillClient!sub_10007350 -> sub_1000D030`）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_skill_prepare(
    world_state: &mut WorldState,
    peer: &str,
    attacker: ThingId,
    seq: u64,
    skill_id: u16,
    level: u16,
    target_uid: Option<u64>,
    target_x: i16,
    target_y: i16,
    check_id: u16,
    writer: &Sender<Vec<u8>>,
) {
    let still_active = world_state
        .actors
        .get_mut(&attacker.0)
        .is_some_and(|rt| rt.finish_prepare(seq));
    if !still_active {
        return;
    }
    let body = encode_skill_cast_effect(skill_id, level, target_uid, target_x, target_y, check_id);
    let mut packet = [0u8; 64];
    if let Ok(len) =
        hx2_proto::wire::encode_thing_action(attacker.0, ACTION_SKILL_PRE_OVER, &body, &mut packet)
    {
        let _ = writer.send(packet[..len].to_vec());
        println!("[{peer}]   蓄气完成 -> 下发 0x1008 skill={skill_id} lv={level} check={check_id}");
    }
}

/// Phase A：处理客户端 `0x100A`（蓄气）与 `0x1008 / 0x100B / 0x100C`（释放）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_client_skill(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    delayed: &mut Vec<Delayed>,
    connection_id: u64,
    peer: &str,
    my_thing: Option<ThingId>,
    packet: &[u8],
    writer: &Sender<Vec<u8>>,
    _published: &mut std::collections::HashSet<i64>,
) -> io::Result<()> {
    let Some(attacker) = my_thing else {
        println!("[{peer}]   施法包在进图之前到达，丢弃");
        return Ok(());
    };
    if packet.len() < CLIENT_THING_ACTION_OFFSET + 2 {
        return Ok(());
    }
    let action_id = u16::from_le_bytes([
        packet[CLIENT_THING_ACTION_OFFSET],
        packet[CLIENT_THING_ACTION_OFFSET + 1],
    ]);
    let body = &packet[CLIENT_THING_ACTION_OFFSET + 2..];
    let cast = match hx2_proto::wire::decode_client_skill_cast(body) {
        Ok(cast) => cast,
        Err(error) => {
            println!(
                "[{peer}]   施法包解析失败: {error:?}（body {} 字节）",
                body.len()
            );
            return Ok(());
        }
    };
    println!(
        "[{peer}]   施法上行 action=0x{action_id:04X} skill={} lv={} target=0x{:08X} pos=({},{}) check={}",
        cast.skill_id, cast.level, cast.target_uid, cast.x, cast.y, cast.check_id
    );

    let my_loc = world_state
        .world
        .all_things()
        .find(|thing| thing.id == attacker)
        .map(|thing| (thing.map_id, thing.tile));
    let (my_map, my_tile) = match my_loc {
        Some((map_id, tile)) => (Some(map_id), Some(tile)),
        None => (None, None),
    };
    let has_entity_target = cast.target_uid > 0;
    let target_snapshot = if has_entity_target {
        world_state
            .world
            .all_things()
            .find(|thing| thing.id == ThingId(cast.target_uid))
            .map(|thing| {
                (
                    thing.map_id,
                    thing.tile,
                    thing.monster.as_ref().map(|m| (m.hp, m.template_id, m.is_npc)),
                )
            })
    } else {
        None
    };
    let mut eff_x = if cast.x != 0 {
        cast.x
    } else {
        target_snapshot
            .map(|(_, t, _)| t.x)
            .or_else(|| my_tile.map(|t| t.x))
            .unwrap_or(0)
    };
    let mut eff_y = if cast.y != 0 {
        cast.y
    } else {
        target_snapshot
            .map(|(_, t, _)| t.y)
            .or_else(|| my_tile.map(|t| t.y))
            .unwrap_or(0)
    };
    let target_opt = has_entity_target.then_some(cast.target_uid as u64);
    let is_prepare_phase = action_id == ACTION_SKILL_PREPARE;

    if !is_prepare_phase && has_entity_target {
        let chest_uid = cast.target_uid;
        if world_state.items.drop_chests.contains_key(&chest_uid) {
            return pick_up_drop_chest(
                state,
                world_state,
                peer,
                attacker.0 as i32,
                chest_uid,
                writer,
            );
        }
    }

    let (buff, shapeshift) = status_panel_state(
        world_state
            .status
            .lists
            .get(&attacker.0)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    let Some(player) = player_panel_with_shape(state, attacker.0, buff, shapeshift) else {
        println!("[{peer}]   施法者 uid={} 读不到角色记录，丢弃", attacker.0);
        return Ok(());
    };

    let (learned_level, effective_level, skill_cfg, skill_level) =
        lookup_skill_level(state, attacker.0, cast.skill_id, player.level);
    let need_server_answer = skill_cfg.is_some_and(|s| s.need_server_answer);
    let is_ground_cast = skill_cfg.is_some_and(|s| s.attack_type == 5);
    let reject = |fail_code: i32| {
        if need_server_answer || is_prepare_phase {
            send_skill_fail(writer, attacker, cast.check_id, fail_code);
        }
    };
    let is_job_skill = state
        .config
        .skill
        .job_skill_ids(player.job)
        .contains(&i32::from(cast.skill_id));
    if is_job_skill && learned_level == 0 {
        println!(
            "[{peer}]   技能 {} 尚未学习，拒绝施放（actor={}）",
            cast.skill_id, attacker.0
        );
        reject(1);
        push_notice(writer, attacker.0 as i32, "尚未学习该技能")?;
        return Ok(());
    }
    if is_blocked_summon_skill(cast.skill_id) {
        reject(1);
        push_notice(writer, attacker.0 as i32, "召唤兽系统将在下一阶段（AI 交互）开放")?;
        return Ok(());
    }
    if crate::session::domain::shenmo::is_transform_skill(cast.skill_id) {
        if need_server_answer {
            send_skill_fail(writer, attacker, cast.check_id, 0);
        }
        return crate::session::domain::shenmo::cast_shenmo_transform(
            state,
            world_state,
            peer,
            attacker.0 as i32,
            crate::session::domain::actor::runtime::now_ms(),
            writer,
        );
    }

    let now = crate::session::domain::actor::runtime::now_ms();
    if world_state.status.has_attack_block(attacker.0, now) {
        reject(1);
        push_notice(writer, attacker.0 as i32, "雾隐状态下无法施放技能")?;
        return Ok(());
    }

    let is_self_centered = skill_cfg.is_some_and(|s| s.attack_type == 6);
    let mut is_blink_skill = false;
    let mut consumed_mp_info: Option<(i32, i32, i32, i32)> = None;
    let mut time_hit_ms = 0i32;
    let mut fly_delay_ms = 0i32;
    let mut attack_num = 1i32;
    let mut time_space_ms = 0i32;
    let mut charge_dest: Option<(i32, POINTS)> = None;
    let mut break_stealth_on_cast = false;

    if let Some(level_info) = skill_level {
        if !is_job_skill && skill_cfg.is_some() {
            println!(
                "[{peer}]   技能 {} 不属于职业 {}，丢弃",
                cast.skill_id, player.job
            );
            reject(1);
            return Ok(());
        }
        time_hit_ms = level_info.time_hit;
        let (n, sp) = mage::normalize_wave_timing(
            cast.skill_id,
            level_info.attack_num,
            level_info.time_space,
        );
        let (n, sp) = priest::normalize_wave_timing(cast.skill_id, n, sp);
        attack_num = n;
        time_space_ms = sp;

        let is_self_or_buff = level_info.is_heal() || !level_info.has_damage();
        let is_single_hostile_debuff = !level_info.is_heal()
            && !level_info.has_damage()
            && level_info.have_status == 1
            && !is_ground_cast
            && !is_self_centered
            && level_info.max_targets <= 1
            && level_info.width == 0;
        break_stealth_on_cast = cast.skill_id != SKILL_STEALTH
            && (level_info.has_damage() || level_info.have_status == 1);
        let mut target_distance = 0i32;
        if is_ground_cast && level_info.sp_distance > 0 {
            is_blink_skill = true;
            if let (Some(map_id), Some(mt)) = (my_map, my_tile) {
                if let Some(dest) = pick_blink_destination(
                    world_state,
                    map_id,
                    mt,
                    POINTS::new(eff_x, eff_y),
                    level_info.sp_distance,
                ) {
                    if dest != mt {
                        charge_dest = Some((map_id, dest));
                    }
                }
            }
        } else if cast.skill_id == SKILL_XUANLONGSUO {
            if let Some(mt) = my_tile {
                (eff_x, eff_y) = clamp_distance(mt, eff_x, eff_y, 3);
            }
        } else if is_ground_cast {
            if let Some(mt) = my_tile {
                target_distance = (i32::from(eff_x) - i32::from(mt.x))
                    .abs()
                    .max((i32::from(eff_y) - i32::from(mt.y)).abs());
                let max_reach = cast_reach(level_info.gun_shot);
                if level_info.gun_shot > 0 && target_distance > max_reach {
                    println!(
                        "[{peer}]   地面技能 {} 距离 {target_distance} 超出射程 {max_reach}（坐标 {eff_x},{eff_y}），丢弃",
                        cast.skill_id
                    );
                    reject(1);
                    push_notice(writer, attacker.0 as i32, "目标超出施法距离")?;
                    return Ok(());
                }
            }
        } else if (!is_self_or_buff || is_single_hostile_debuff)
            && !is_self_centered
            && has_entity_target
        {
            match target_snapshot {
                Some((t_map, target_tile, Some((target_hp, template_id, is_npc)))) => {
                    if target_hp == 0 {
                        println!(
                            "[{peer}]   目标 uid=0x{:08X} 已死亡，丢弃施法",
                            cast.target_uid
                        );
                        reject(1);
                        return Ok(());
                    }
                    if !is_hostile_monster(state, template_id, is_npc) {
                        println!(
                            "[{peer}]   目标 uid=0x{:08X} 模板={template_id} 非敌对阵营，拒绝攻击",
                            cast.target_uid
                        );
                        reject(1);
                        return Ok(());
                    }
                    if let Some(mt) = my_tile {
                        target_distance = (i32::from(target_tile.x) - i32::from(mt.x))
                            .abs()
                            .max((i32::from(target_tile.y) - i32::from(mt.y)).abs());
                        let max_reach = cast_reach(level_info.gun_shot);
                        if level_info.gun_shot > 0 && target_distance > max_reach {
                            let (tx, ty) = (target_tile.x, target_tile.y);
                            println!(
                                "[{peer}]   技能 {} 距离 {target_distance} 超出射程 {max_reach}（目标坐标 {tx},{ty}），丢弃",
                                cast.skill_id
                            );
                            reject(1);
                            push_notice(writer, attacker.0 as i32, "目标超出施法距离")?;
                            return Ok(());
                        }
                        if need_server_answer && is_charge_skill(cast.skill_id, level_info.gun_shot)
                        {
                            if let Some(dest) =
                                pick_charge_destination(world_state, t_map, mt, target_tile)
                            {
                                if dest != mt {
                                    charge_dest = Some((t_map, dest));
                                }
                            }
                        }
                    }
                }
                Some((_, _, None)) => {
                    println!("[{peer}]   施法目标是玩家 uid={}，暂不处理", cast.target_uid);
                    reject(1);
                    return Ok(());
                }
                None => {
                    println!(
                        "[{peer}]   施法目标 uid=0x{:08X} 不存在或已离场",
                        cast.target_uid
                    );
                    reject(1);
                    return Ok(());
                }
            }
        }

        if skill_cfg.is_some_and(|s| s.be_fly) && level_info.time_tile > 0 && target_distance > 0 {
            fly_delay_ms = target_distance * level_info.time_tile;
        }

        let cooldown_ms = if level_info.cold_time_ms > 0 {
            level_info.cold_time_ms
        } else {
            level_info.public_cd_ms
        };
        let Some(runtime) = world_state.actors.get_mut(&attacker.0) else {
            println!("[{peer}]   施法者 uid={} 没有运行时状态，丢弃", attacker.0);
            reject(1);
            return Ok(());
        };
        let remaining = runtime.cooldown_remaining(i32::from(cast.skill_id), now);
        if remaining > u64::from(COOLDOWN_JITTER_TOLERANCE_MS.max(0) as u32) {
            println!(
                "[{peer}]   技能 {} 冷却中，还要 {remaining} 毫秒",
                cast.skill_id
            );
            reject(1);
            return Ok(());
        }
        if is_prepare_phase {
            if !runtime.has_mana(level_info.consume_mp) {
                println!(
                    "[{peer}]   蓄气法力不足：技能 {} 要 {}，现有 {}/{}",
                    cast.skill_id, level_info.consume_mp, runtime.mp, runtime.mp_max
                );
                reject(1);
                push_notice(writer, attacker.0 as i32, "法力不足")?;
                return Ok(());
            }
            let seq = runtime.begin_prepare();
            let prep_ms = level_info.time_prep.max(0) as u64;
            broadcast_skill_effect(
                state,
                world_state,
                attacker,
                my_map,
                my_tile,
                ACTION_SKILL_PREPARE_CAST,
                cast.skill_id,
                effective_level,
                target_opt,
                eff_x,
                eff_y,
                cast.check_id,
            );
            if prep_ms == 0 {
                finish_skill_prepare(
                    world_state,
                    peer,
                    attacker,
                    seq,
                    cast.skill_id,
                    effective_level,
                    target_opt,
                    eff_x,
                    eff_y,
                    cast.check_id,
                    writer,
                );
            } else {
                delayed.push(Delayed {
                    due_ms: now.saturating_add(prep_ms),
                    connection_id,
                    action: DelayedAction::SkillPrepareOver {
                        attacker,
                        seq,
                        skill_id: cast.skill_id,
                        level: effective_level,
                        target_uid: target_opt,
                        target_x: eff_x,
                        target_y: eff_y,
                        check_id: cast.check_id,
                    },
                });
            }
            return Ok(());
        }
        runtime.cancel_prepare();
        let mp_before = runtime.mp;
        if !runtime.pay_mana(level_info.consume_mp) {
            println!(
                "[{peer}]   法力不足：技能 {} 要 {}，现有 {}/{}",
                cast.skill_id, level_info.consume_mp, runtime.mp, runtime.mp_max
            );
            reject(1);
            push_notice(writer, attacker.0 as i32, "法力不足")?;
            return Ok(());
        }
        if level_info.consume_mp > 0 {
            consumed_mp_info = Some((level_info.consume_mp, mp_before, runtime.mp, runtime.mp_max));
        }
        let effective_cd = cooldown_ms.saturating_sub(COOLDOWN_JITTER_TOLERANCE_MS).max(0);
        runtime.mark_cast(i32::from(cast.skill_id), now, effective_cd);
    } else if is_prepare_phase {
        let seq = match world_state.actors.get_mut(&attacker.0) {
            Some(rt) => rt.begin_prepare(),
            None => return Ok(()),
        };
        finish_skill_prepare(
            world_state,
            peer,
            attacker,
            seq,
            cast.skill_id,
            effective_level,
            target_opt,
            eff_x,
            eff_y,
            cast.check_id,
            writer,
        );
        return Ok(());
    }

    if let Some((cost, mp_before, mp_after, mp_max)) = consumed_mp_info {
        let skill_name = skill_cfg.map(|s| s.name.as_str()).unwrap_or("?");
        let _ = push_sync_prop(writer, attacker.0 as i32, PROP_MP, mp_after);
        println!(
            "[{peer}] [公式DEBUG][耗蓝] {skill_name}({}) Lv.{effective_level} 消耗={cost} 蓝量={mp_before}->{mp_after}/{mp_max} (下发0x1035 prop=9)",
            cast.skill_id
        );
    }

    if break_stealth_on_cast {
        break_stealth_on_offensive_cast(state, world_state, peer, attacker, now, writer);
    }

    crate::session::domain::item::endure::note_attack(world_state, attacker.0);

    if need_server_answer {
        if let Some((_map_id, dest)) = charge_dest {
            if let Ok(recipients) = world_state.world.relocate_for_skill(attacker, dest) {
                let ids: Vec<i64> = recipients.into_iter().map(|id| id.0).collect();
                broadcast_change_loc_for_skill(state, &ids, attacker, dest, writer);
                let (dx, dy) = (dest.x, dest.y);
                println!(
                    "[{peer}]   技能 {} 冲锋位移 -> ({dx},{dy})（广播0x1018，发{}人）",
                    cast.skill_id,
                    ids.len()
                );
            }
        }
        send_skill_fail(writer, attacker, cast.check_id, 0);
        println!(
            "[{peer}]   技能 {} 确认解锁（0x1017 check={} fail=0）",
            cast.skill_id, cast.check_id
        );
        if is_blink_skill {
            for slow_group in BLINK_CLEANSE_SLOW_GROUPS {
                cancel_actor_status_group(
                    state,
                    world_state,
                    peer,
                    attacker.0 as i32,
                    slow_group,
                    now,
                    writer,
                );
            }
        }
    }

    broadcast_skill_effect(
        state,
        world_state,
        attacker,
        my_map,
        charge_dest.map(|(_, d)| d).or(my_tile),
        ACTION_SKILL_CAST_EFFECT,
        cast.skill_id,
        effective_level,
        target_opt,
        eff_x,
        eff_y,
        cast.check_id,
    );

    if is_blink_skill {
        return Ok(());
    }

    let hit_target_uid = if is_ground_cast || is_self_centered {
        0
    } else if has_entity_target {
        cast.target_uid
    } else {
        0
    };
    let mut fire_immediately = false;
    for wave in 0..attack_num {
        let delay_ms = time_hit_ms
            .saturating_add(fly_delay_ms)
            .saturating_add(wave.saturating_mul(time_space_ms));
        if delay_ms > 0 {
            delayed.push(Delayed {
                due_ms: now.saturating_add(delay_ms as u64),
                connection_id,
                action: DelayedAction::SkillHit {
                    attacker,
                    skill_id: cast.skill_id,
                    effective_level,
                    target_uid: hit_target_uid,
                    cast_x: eff_x,
                    cast_y: eff_y,
                },
            });
        } else {
            fire_immediately = true;
        }
    }
    if fire_immediately {
        return resolve_skill_hit(
            state,
            world_state,
            delayed,
            connection_id,
            peer,
            attacker,
            cast.skill_id,
            effective_level,
            hit_target_uid,
            eff_x,
            eff_y,
            now,
            writer,
        );
    }
    Ok(())
}

/// Phase B：在 `Base_TimeHit` 命中帧分派治疗、非伤害技能或伤害结算。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_skill_hit(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    delayed: &mut Vec<Delayed>,
    connection_id: u64,
    peer: &str,
    attacker: ThingId,
    skill_id: u16,
    effective_level: u16,
    primary_target_uid: i64,
    cast_x: i16,
    cast_y: i16,
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let (buff, shapeshift) = status_panel_state(
        world_state
            .status
            .lists
            .get(&attacker.0)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    let Some(player) = player_panel_with_shape(state, attacker.0, buff, shapeshift) else {
        return Ok(());
    };
    let my_loc = world_state
        .world
        .all_things()
        .find(|thing| thing.id == attacker)
        .map(|thing| (thing.map_id, thing.tile));
    let (my_map, my_tile) = match my_loc {
        Some((map_id, tile)) => (Some(map_id), Some(tile)),
        None => (None, None),
    };

    let skill_cfg = state.config.skill.skill(i32::from(skill_id));
    let skill_name = skill_cfg.map(|s| s.name.as_str()).unwrap_or("?");
    let skill_level = skill_cfg.and_then(|skill| {
        if effective_level > 0 {
            let idx = usize::from(effective_level - 1);
            skill.levels.get(idx).or_else(|| skill.levels.last()).copied()
        } else {
            skill.levels.first().copied()
        }
    });

    let mut dice = crate::session::domain::actor::runtime::Dice::new(
        now ^ (attacker.0 as u64).rotate_left(17)
            ^ (primary_target_uid as u64).rotate_left(31)
            ^ u64::from(skill_id),
    );

    if let Some(level_info) = skill_level.as_ref() {
        if level_info.is_heal() {
            return resolve_heal_skill(
                state,
                world_state,
                peer,
                attacker,
                &player,
                my_map,
                my_tile,
                skill_cfg,
                skill_id,
                skill_name,
                effective_level,
                level_info,
                primary_target_uid,
                &mut dice,
                now,
                writer,
            );
        }
        if !level_info.has_damage() {
            return resolve_non_damage_skill(
                state,
                world_state,
                delayed,
                connection_id,
                peer,
                attacker,
                &player,
                my_map,
                my_tile,
                skill_cfg,
                skill_id,
                skill_name,
                effective_level,
                level_info,
                primary_target_uid,
                cast_x,
                cast_y,
                now,
                writer,
            );
        }
    }

    resolve_damage_hits(
        state,
        world_state,
        delayed,
        connection_id,
        peer,
        attacker,
        &player,
        my_map,
        my_tile,
        skill_cfg,
        skill_id,
        skill_name,
        effective_level,
        skill_level,
        primary_target_uid,
        cast_x,
        cast_y,
        &mut dice,
        now,
        writer,
    )
}
