//! 战斗：技能施法（职业/射程/冷却/法力校验 + 伤害/治疗）。

use crate::session::domain::world::scene_enter::replay_hero_context;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, CLIENT_THING_ACTION_OFFSET, ThingId, WorldState, actor};
use crate::session::domain::item::dropchest::pick_up_drop_chest;
use crate::session::domain::actor::panel::player_panel;

/// 客户端点了怪物：算伤害 → 扣血 → 下发 0x1010 伤害反馈；打死了再发 0x1026 死亡。
///
/// 上行帧：`(5,5)` 动作头 14 字节 + 24 字节 `SUseSkillContext`（见
/// `hx2_proto::wire::decode_client_skill_cast`）。
///
/// ponytail: 现在是「一炮一个伤害数字」的最小闭环，没有命中判定、没有暴击、
/// 没有冷却校验、怪物也不还手。这些等 AI 接进来一起做，先让玩家能把怪打死。
pub(crate) fn handle_client_skill(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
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
    let body = &packet[CLIENT_THING_ACTION_OFFSET + 2..];
    let cast = match hx2_proto::wire::decode_client_skill_cast(body) {
        Ok(cast) => cast,
        Err(error) => {
            println!("[{peer}]   施法包解析失败: {error:?}（body {} 字节）", body.len());
            return Ok(());
        }
    };
    if cast.target_uid == 0 {
        println!("[{peer}]   施法 skill={} 目标为空（对地面放），暂不处理", cast.skill_id);
        return Ok(());
    }

    // 掉落箱：客户端点地上那只「龟甲箱」发的是普通攻击（skill_id=1），
    // 这里先按 uid 查一下我们的掉落箱表，命中就走拾取，不进战斗。
    // 箱子 uid 从 `DROP_CHEST_THING_ID_BASE` 起分配（见 domain/item/ground.rs）。
    let chest_uid = cast.target_uid as i64;
    let is_drop_chest = world_state.items.drop_chests.contains_key(&chest_uid);
    if is_drop_chest {
        return pick_up_drop_chest(
            state,
            world_state,
            peer,
            attacker.0 as i32,
            chest_uid,
            writer,
        );
    }

    // 施法者自己所在格（射程校验用）。
    //
    // 目标校验挪到「技能选出来之后」：治疗技能的目标是自己/宠物，不该被
    // 「目标必须是怪」这条挡掉。
    let my_tile = {
        let tile = world_state
            .world
            .all_things()
            .find(|thing| thing.id == attacker)
            .map(|thing| thing.tile);
        tile
    };

    // 玩家侧没有把属性快照存进 Thing，每次施法按库里的职业 × 等级现算一遍面板。
    // ponytail: 一次查库 + 一次算表，6 个客户端的量级完全够；等属性快照挂到
    // Thing 上就改成读内存。
    let buff = hx2_actor::StatusBonuses::sum_of(
        world_state
            .status.lists
            .get(&attacker.0)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    let Some(player) = player_panel(state, attacker.0, buff) else {
        println!("[{peer}]   施法者 uid={} 读不到角色记录，丢弃", attacker.0);
        return Ok(());
    };

    // 技能属性（`Base_DamType`）决定走物攻通道还是法攻通道：
    // 1 物理走物攻 / 物防，2 火 / 3 冰 / 4 电 / 5 暗全部走法攻 / 法防。
    // 取该等级能用的最高一级；查不到技能就退化成「不带技能固定伤害」的普通攻击。
    let skill_level = state
        .config
        .skill
        .skill(i32::from(cast.skill_id))
        .and_then(|skill| {
            skill
                .levels
                .iter()
                .filter(|level| level.need_level <= player.level)
                .last()
        })
        .copied();

    // —— 施法前置校验：职业归属 / 射程 / 法力 / 冷却 / 治疗 ——
    let now = crate::session::domain::actor::runtime::now_ms();
    if let Some(level_info) = skill_level {
        // 技能必须属于本职业（四职业各 24 个，见 skill.res 的 ZhanShiSkillList 等）。
        if !state
            .config
            .skill
            .job_skill_ids(player.job)
            .contains(&i32::from(cast.skill_id))
        {
            println!(
                "[{peer}]   技能 {} 不属于职业 {}，丢弃",
                cast.skill_id, player.job
            );
            return Ok(());
        }
        // 射程：`Base_GunShot` 是格数，近战 1 表示只打相邻格。治疗技能不判射程。
        if !level_info.is_heal() {
            if let Some(my_tile) = my_tile {
                if cast.x != 0 || cast.y != 0 {
                    let distance = (i32::from(cast.x) - i32::from(my_tile.x))
                        .abs()
                        .max((i32::from(cast.y) - i32::from(my_tile.y)).abs());
                    if level_info.gun_shot > 0 && distance > level_info.gun_shot {
                        println!(
                            "[{peer}]   技能 {} 距离 {distance} 超出射程 {}，丢弃",
                            cast.skill_id, level_info.gun_shot
                        );
                        return Ok(());
                    }
                }
            }
        }
        // 法力 + 冷却一起过锁，避免分两次锁表。
        let cooldown_ms = if level_info.cold_time_ms > 0 {
            level_info.cold_time_ms
        } else {
            level_info.public_cd_ms
        };
        {
            let Some(runtime) = world_state.actors.get_mut(&attacker.0) else {
                println!("[{peer}]   施法者 uid={} 没有运行时状态，丢弃", attacker.0);
                return Ok(());
            };
            let remaining = runtime.cooldown_remaining(i32::from(cast.skill_id), now);
            if remaining > 0 {
                println!(
                    "[{peer}]   技能 {} 冷却中，还要 {remaining} 毫秒",
                    cast.skill_id
                );
                return Ok(());
            }
            if !runtime.pay_mana(level_info.consume_mp) {
                println!(
                    "[{peer}]   法力不足：技能 {} 要 {}，现有 {}",
                    cast.skill_id, level_info.consume_mp, runtime.mp
                );
                return Ok(());
            }
            runtime.mark_cast(i32::from(cast.skill_id), now, cooldown_ms);
        }
        // 治疗技能：目标是自己/宠物，直接回血后结束，不进伤害流程。
        if level_info.is_heal() {
            let amount = level_info.average_cure().round() as i32;
            let healed = {
                world_state
                    .actors
                    .get_mut(&attacker.0)
                    .map(|runtime| runtime.heal(amount))
                    .unwrap_or(0)
            };
            println!(
                "[{peer}]   治疗 技能={} 治疗量={amount} 实际回复={healed}",
                cast.skill_id
            );
            // 客户端血条靠属性同步刷新；治疗专用下行包还没确认，先只改服务端血。
            return Ok(());
        }
    }

    // 目标必须还在世界里，并拿到地图 / 模板 ID / 位置。
    let (target_map, template_id, target_tile, spawn_level) = {
        let Some(thing) = world_state
            .world
            .all_things()
            .find(|thing| thing.id == ThingId(cast.target_uid))
        else {
            println!("[{peer}]   施法目标 uid={} 不在世界里，丢弃", cast.target_uid);
            return Ok(());
        };
        let Some(monster) = thing.monster.clone() else {
            println!("[{peer}]   施法目标是玩家 uid={}，暂不处理", cast.target_uid);
            return Ok(());
        };
        (thing.map_id, monster.template_id, thing.tile, monster.level)
    };

    // 怪物等级在 monster.cse 里是 0 基（1 级怪存 0），面板等级是 1 基。
    // 刷怪点表填了 `level` 就覆盖模板值（用户 2026-12-01 要求守卫 120 级）。
    let monster_template = state.config.monster.get(template_id as i32).cloned();
    let monster_level = if spawn_level > 0 {
        spawn_level as u32
    } else {
        monster_template
            .as_ref()
            .map(|template| u32::try_from(template.level + 1).unwrap_or(1).max(1))
            .unwrap_or(1)
    };

    let element = skill_level.and_then(|level| hx2_actor::DamageElement::from_dam_type(level.dam_type));
    let magical = element.is_some_and(|element| element.is_magical());
    let attack = if magical {
        player.panel.magic_attack_mid()
    } else {
        player.panel.attack_mid()
    };
    // 面板暴击（五维派生）+ 词条暴击（精炼 +7 的致命 +1%），钳到合法概率区间。
    let crit_rate = (if magical {
        player.panel.magic_crit_rate + player.combat.magic_crit_rate
    } else {
        player.panel.crit_rate + player.combat.crit_rate
    })
    .clamp(0.0, 1.0);
    // 守方防御按技能属性取：1 物理走物防，2 火 / 3 冰 / 4 电 / 5 暗各走自己那一列，
    // 该系没配（=0，全表 4,125 只怪里 3,989 只如此）时回落法术防御。
    let dam_type = skill_level.map(|level| level.dam_type).unwrap_or(1);
    let defense = monster_template
        .as_ref()
        .map(|template| f64::from(template.defense_against(dam_type).max(0)))
        .unwrap_or(0.0);

    // 伤害随机：技能固定伤害在 `Base_MinDam~MaxDam` 之间摇一次，
    // 暴击也走同一个随机源（`damage_v1_roll` 把摇号器注入进来，测试可复现）。
    let mut dice = crate::session::domain::actor::runtime::Dice::new(
        now ^ (attacker.0 as u64).rotate_left(17) ^ (cast.target_uid as u64).rotate_left(31),
    );
    let skill_damage = skill_level
        .map(|level| f64::from(dice.range(level.min_damage, level.max_damage)))
        .unwrap_or(0.0);
    let damage = hx2_actor::damage_v1_roll(
        &hx2_actor::DamageInput {
            skill_damage,
            attack,
            skill_coeff_percent: skill_level
                .map(|level| f64::from(level.coefficient_percent))
                .unwrap_or(100.0),
            defender_defense: defense,
            defender_level: monster_level,
            attacker_level: player.level,
            crit_rate,
            crit_multiplier: 2.0,
            // 这里打的是怪，守方没有装备词条 —— 受伤降低传 0。
            // 玩家自己的 `player.combat.damage_reduce` 等「怪打玩家」链路做出来时再喂进去。
            damage_reduce: 0.0,
        },
        &mut |bound| dice.below(bound),
    )
    .round()
    .max(1.0) as u32;
    // 攻击磨损：先只记数，存盘节拍里统一结算（见 crate::endure_flow）。
    crate::session::domain::item::endure::note_attack(world_state, attacker.0);

    let (hp_after, died) = {
        let Some(thing) = world_state
            .world
            .map_mut(target_map)
            .and_then(|map| map.thing_mut(ThingId(cast.target_uid)))
        else {
            return Ok(());
        };
        let Some(monster) = thing.monster.as_mut() else {
            return Ok(());
        };
        monster.hp = monster.hp.saturating_sub(damage);
        (monster.hp, monster.hp == 0)
    };

    // 收件人：目标所在九宫格里能看到它的人（含施法者自己）。
    let recipients: Vec<i64> = {
        world_state
            .world
            .map(target_map)
            .map(|map| map.visible_ids(target_tile))
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.0)
            .collect()
    };

    let mut buffer = [0u8; 64];
    match hx2_proto::wire::encode_damage_action(
        cast.target_uid,
        attacker.0,
        cast.skill_id,
        damage as i32,
        &mut buffer,
    ) {
        Ok(length) => {
            let delivered = state.registry.send_many(&recipients, &buffer[..length]);
            println!(
                "[{peer}]   命中 uid={} 模板={} 技能={} 属性={} 攻击={:.0} 防御={:.0} 伤害={} 剩余血={}（发给 {delivered} 人）",
                cast.target_uid,
                template_id,
                cast.skill_id,
                element.map(|element| element.name()).unwrap_or("无"),
                attack,
                defense,
                damage,
                hp_after
            );
        }
        Err(error) => println!("[{peer}]   组伤害包失败: {error:?}"),
    }

    if died {
        let mut die_buffer = [0u8; 32];
        match hx2_proto::wire::encode_thing_action(
            cast.target_uid,
            hx2_proto::wire::ACTION_DIE,
            &[],
            &mut die_buffer,
        ) {
            Ok(length) => {
                state
                    .registry
                    .send_many(&recipients, &die_buffer[..length]);
            }
            Err(error) => println!("[{peer}]   组死亡包失败: {error:?}"),
        }
        // 摘掉实体（内部会算 0x1002 销毁广播）。
        let broadcasts = {
            world_state
                .world
                .leave(ThingId(cast.target_uid))
                .unwrap_or_default()
        };
        for broadcast in &broadcasts {
            let ids: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
            state.registry.send_many(&ids, &broadcast.packet);
        }
        println!("[{peer}]   击杀 uid={} 模板={}", cast.target_uid, template_id);

        // 经验结算放在摘实体之后：怪已经没了，之后的升级重发不会把它带回来。
        grant_kill_experience(
            state,
            world_state,
            peer,
            attacker.0 as i32,
            monster_template.as_ref(),
            monster_level,
            writer,
        )?;
    }
    Ok(())
}

/// 杀怪结算：加经验 → 升级 → 重算面板 → 重发主角上下文。
///
/// 公式（用户 2026-11-23 拍板：「看源码，用 B 也可以」）：
/// **实得经验 = `monster.cse` 的 `exp` 列 x `ExpDegression` 千分比 / 1000，最少 1**。
/// 倍率按「怪等级 - 玩家等级」查表，见 `hx2_config::ExpDegressionTable::apply`。
///
/// 升级之后必须重发 `(5,2)`：客户端面板上的 HP/MP 上限、五维、24 个属性槽
/// 全是主角私有上下文里的**静态值**，不重发就永远停在升级前的数字。
fn grant_kill_experience(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    monster: Option<&hx2_config::MonsterTemplate>,
    monster_level: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(monster) = monster else {
        return Ok(());
    };
    if monster.exp <= 0 {
        return Ok(());
    }

    // 一次锁里做完「读记录 → 算经验 → 写等级与累计经验」，不加第二把锁。
    let (outcome, gained) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(mut record) = actor::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        else {
            return Ok(());
        };
        let actor_level = u32::from(record.lExploitLevel).max(1);
        let gained = state
            .config
            .exp_degression
            .apply(monster.exp, actor_level, monster_level);
        let outcome = state
            .levels
            .apply(actor_level, i64::from(record.lExploitAll), gained);
        record.lExploitLevel = outcome.to_level.min(u32::from(u8::MAX)) as u8;
        record.lExploitAll = outcome.experience.min(i64::from(i32::MAX)) as i32;
        if let Err(error) = actor::save(&database, &record) {
            println!("[{peer}]   写经验失败: {error:?}");
        }
        (outcome, gained)
    };

    println!(
        "[{peer}]   获得经验 {gained}（怪 {} 级 x {}‰），累计 {} / 下一级 {}",
        monster_level,
        state
            .config
            .exp_degression
            .percent(u32::from(outcome.from_level.max(1)), monster_level),
        outcome.experience,
        outcome.next_threshold
    );

    if outcome.gained_levels == 0 {
        return Ok(());
    }
    println!(
        "[{peer}]   升级 {} -> {}（跨 {} 级），重算面板并重发主角上下文",
        outcome.from_level, outcome.to_level, outcome.gained_levels
    );

    // 升级回满血蓝：绝大多数网游都是这个行为，而且不这么做的话客户端血条会停在
    // 旧的数值上（新上限更大，旧血显得空着一截），玩家会以为掉血了。
    let buff = hx2_actor::StatusBonuses::sum_of(
        world_state
            .status.lists
            .get(&i64::from(actor_id))
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    if let Some(fresh) = player_panel(state, i64::from(actor_id), buff) {
        let hp_max = fresh.panel.hp_max.round().max(1.0) as i32;
        let mp_max = fresh.panel.mp_max.round().max(1.0) as i32;
        if let Ok(database) = state.database.lock() {
            if let Ok(Some(mut record)) = actor::load(&database, actor_id) {
                // 这两列在 SActorUpdate_Set 里是 u16（0..65535）。
                record.lCurHP = hp_max.min(i32::from(u16::MAX)) as u16;
                record.lCurPW = mp_max.min(i32::from(u16::MAX)) as u16;
                let _ = actor::save(&database, &record);
            }
        }
        if let Some(runtime) = world_state.actors.get_mut(&i64::from(actor_id)) {
            runtime.hp = hp_max;
            runtime.mp = mp_max;
        }
    }
    replay_hero_context(state, world_state, peer, actor_id, writer)
}
