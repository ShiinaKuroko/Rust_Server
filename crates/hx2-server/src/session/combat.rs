//! 战斗：技能施法（职业/射程/冷却/法力校验 + 伤害/治疗）。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use super::*;

/// 客户端点了怪物：算伤害 → 扣血 → 下发 0x1010 伤害反馈；打死了再发 0x1026 死亡。
///
/// 上行帧：`(5,5)` 动作头 14 字节 + 24 字节 `SUseSkillContext`（见
/// `hx2_proto::wire::decode_client_skill_cast`）。
///
/// ponytail: 现在是「一炮一个伤害数字」的最小闭环，没有命中判定、没有暴击、
/// 没有冷却校验、怪物也不还手。这些等 AI 接进来一起做，先让玩家能把怪打死。
pub(super) fn handle_client_skill(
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
    // 箱子 uid 从 `DROP_CHEST_THING_ID_BASE` 起分配（见 session/ground.rs）。
    let chest_uid = cast.target_uid as i64;
    let is_drop_chest = state
        .drop_chests
        .lock()
        .map(|chests| chests.contains_key(&chest_uid))
        .unwrap_or(false);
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
            .statuses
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
    let now = crate::actor_runtime::now_ms();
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
    let mut dice = crate::actor_runtime::Dice::new(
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
    crate::endure_flow::note_attack(world_state, attacker.0);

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
            .statuses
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

/// 重发 `(5,2)` 主角现场：全量刷新面板 + 五维 + 属性槽。
///
/// 走 `(5,2)` 而不是 `(5,1)`：两者 body 完全相同（329 字节），客户端也走同一个
/// 处理器 `ThingClient!sub_10012F60`，但 `(5,2)` 不会让客户端重建主角 ——
/// 切行走模式就是这么刷的，实测不闪不重建。
pub(crate) fn replay_hero_context(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let tile = world_state
        .world
        .all_things()
        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
        .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
    let walk_style = world_state
        .move_modes
        .get(&i64::from(actor_id))
        .copied()
        .unwrap_or(WALK_STYLE_WALK);
    send_hero_context(
        writer,
        peer,
        actor_id as u32,
        state,
        world_state,
        Some(walk_style),
        tile,
        false,
    )
}

/// 装备白字按升级 +N 放大。
///
/// `V = 白板 + N x (白板 / 7 + 1.5 + 0.5 x 档)`，到 +7 即 `白板 x 2 + (10.5 + 3.5 x 档)`。
/// 实测 6 件 +7（含 1 档护甲与 7 档戒指）误差 <= 3，见 `docs/HX2/数值体系-V1.md` 第 3 节。
pub(super) fn upgraded_value(white: i32, tier: i32, plus: u32) -> f64 {
    let base = white.max(0) as f64;
    if plus == 0 {
        return base;
    }
    base + f64::from(plus) * (base / 7.0 + 1.5 + 0.5 * tier as f64)
}

/// 从装备容器汇总面板白字加成（四攻防的 min/max）。
///
/// 两条必须遵守的规则：
/// 1. **耐久 0 的件跳过** —— 原厂 `CEquipment::OnEquip` 在 `nWareCur <= 0` 时直接
///    return（`SrcServer/ThingServer/Equipment.cpp:1039`），装备还在身上但属性全失效。
/// 2. 白字按升级次数放大，档位取配置表的「基础物品档次」。
pub(super) fn gear_panel_bonus(state: &Arc<AppState>, actor_id: i32) -> hx2_actor::GearBonus {
    let mut gear = hx2_actor::GearBonus::default();
    let book = load_goods_book(state, actor_id);
    let Some(container) = book.container(CONTAINER_EQUIPMENT) else {
        return gear;
    };
    for (place, goods) in container.iter() {
        if goods.goods_id <= 0 {
            continue;
        }
        if hx2_world::is_slot_broken(container, place as u8) {
            continue;
        }
        let Some(prop) = state.config.goods.get(goods.goods_id) else {
            continue;
        };
        let Some(equip) = prop.equip.as_ref() else {
            continue;
        };
        let plus = goods
            .equip
            .as_ref()
            .map(|block| u32::from(block.update_count()))
            .unwrap_or(0);
        let tier = prop.grade;
        let scale = |min_value: i32, max_value: i32| -> (f64, f64) {
            (
                upgraded_value(min_value, tier, plus),
                upgraded_value(max_value, tier, plus),
            )
        };
        let (min_value, max_value) = scale(equip.damage_min, equip.damage_max);
        gear.attack.0 += min_value;
        gear.attack.1 += max_value;
        let (min_value, max_value) = scale(equip.magic_attack_min, equip.magic_attack_max);
        gear.magic_attack.0 += min_value;
        gear.magic_attack.1 += max_value;
        let (min_value, max_value) = scale(equip.defense_min, equip.defense_max);
        gear.physical_defense.0 += min_value;
        gear.physical_defense.1 += max_value;
        let (min_value, max_value) = scale(equip.magic_defense_min, equip.magic_defense_max);
        gear.magic_defense.0 += min_value;
        gear.magic_defense.1 += max_value;
    }
    gear
}

/// 从装备容器汇总词条（13 个效果槽 → 效果表 `TypeID` → 词条类型）。
///
/// 槽位顺序与原厂 `SrcServer/ThingServer/Equipment.cpp:253-257` 一致：
/// 制造 0~2、升级 3~4、精炼隐藏 5~6、宝石 7~9、卡片 10~12。
/// 装备槽 0~9 全部计入（含精炼槽 5/6）。客户端第 14 段（`WndMgr!0x1002D3E0`）对这两槽
/// 没有任何前置门会照画，所以服务端也必须算；卡片槽 10~12 才跳过（`GetEffect` 硬边界 `n < 0xA`）。
/// 效果槽按组打印：`制造[2523,123,4323] 升级[2723,523] 精炼[4745] 宝石[4210,4210,4210]`。
fn format_effect_slots(equip: &hx2_proto::goods::OssEquip) -> String {
    use hx2_proto::goods::{
        EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_CARD, EFFECT_SLOT_CARD_COUNT,
        EFFECT_SLOT_GEM, EFFECT_SLOT_GEM_COUNT, EFFECT_SLOT_MAKE, EFFECT_SLOT_MAKE_COUNT,
        EFFECT_SLOT_REFINE, EFFECT_SLOT_REFINE_COUNT, EFFECT_SLOT_UPDATE, EFFECT_SLOT_UPDATE_COUNT,
    };
    let groups = [
        ("制造", EFFECT_SLOT_MAKE, EFFECT_SLOT_MAKE_COUNT),
        ("升级", EFFECT_SLOT_UPDATE, EFFECT_SLOT_UPDATE_COUNT),
        ("精炼", EFFECT_SLOT_REFINE, EFFECT_SLOT_REFINE_COUNT),
        ("宝石", EFFECT_SLOT_GEM, EFFECT_SLOT_GEM_COUNT),
        ("卡片", EFFECT_SLOT_CARD, EFFECT_SLOT_CARD_COUNT),
    ];
    let mut parts = Vec::new();
    for (label, start, count) in groups {
        let ids: Vec<String> = (start..start + count)
            .map(|slot| equip.effect(slot))
            .filter(|id| *id != EFFECT_ID_NONE && *id != EFFECT_ID_UNPUNCHED)
            .map(|id| id.to_string())
            .collect();
        if !ids.is_empty() {
            parts.push(format!("{label}[{}]", ids.join(",")));
        }
    }
    if parts.is_empty() {
        "（无效果槽）".to_string()
    } else {
        parts.join(" ")
    }
}

/// 词条报表的「变了才打」缓存，键是角色 id。
///
/// 不打缓存的话每次施法 `player_panel` 都会把整张表刷一遍，日志就没法看了。
static AFFIX_REPORT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, String>>> =
    std::sync::OnceLock::new();

fn log_affix_report(actor_id: i32, report: &str) {
    let cache = AFFIX_REPORT.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let Ok(mut cache) = cache.lock() else {
        return;
    };
    if cache.get(&actor_id).map(String::as_str) == Some(report) {
        return;
    }
    println!("{report}");
    cache.insert(actor_id, report.to_string());
}

/// 从装备容器汇总词条（13 个效果槽 → 效果表 `TypeID` → 词条类型）。
///
/// 槽位顺序与原厂 `SrcServer/ThingServer/Equipment.cpp:253-257` 一致：
/// 制造 0~2、升级 3~4、精炼隐藏 5~6、宝石 7~9、卡片 10~12。
/// 槽 0~9 全部计入（含精炼槽 5/6）：客户端第 14 段对这两槽没有前置门，会照画，服务端必须算；
/// 卡片槽 10~12 跳过（`GetEffect` 硬边界 `n < 0xA`）。
///
/// 每次调用都会重拼一份报表，但只在**内容变化时**才打印（见 [`log_affix_report`]）。
pub(crate) fn gear_affix_sum(state: &Arc<AppState>, actor_id: i32) -> hx2_actor::AffixSum {
    let mut sum = hx2_actor::AffixSum::new();
    let book = load_goods_book(state, actor_id);
    let Some(container) = book.container(CONTAINER_EQUIPMENT) else {
        return sum;
    };
    let mut lines: Vec<String> = Vec::new();
    for (place, goods) in container.iter() {
        if goods.goods_id <= 0 || hx2_world::is_slot_broken(container, place as u8) {
            continue;
        }
        let Some(equip) = goods.equip.as_ref() else {
            continue;
        };
        let mut counted = 0usize;
        for (slot, effect_id) in equip.effects() {
            // 客户端 `CEquipment::GetEffect`（ThingClient!0x100124B0）有硬边界
            // `if (n < 0xA)`：槽 10~12 是卡片槽，客户端永远读不到，算了也不会显示。
            // 按「客户端显示什么服务端就算什么」反向对齐：这三格不参与面板。
            if slot >= hx2_proto::goods::EFFECT_SLOT_CARD {
                continue;
            }
            let Some(entry) = state.config.effects.get(i32::from(effect_id)) else {
                lines.push(format!("     格{place} 效果 ID {effect_id} 不在效果表里，跳过"));
                continue;
            };
            let Ok(type_id) = u16::try_from(entry.type_id) else {
                continue;
            };
            let Some(kind) = hx2_actor::AffixKind::from_type_id(type_id) else {
                lines.push(format!(
                    "     格{place} 效果 {effect_id}（TypeID {type_id} 名字「{}」）不映射到任何词条，跳过",
                    entry.name
                ));
                continue;
            };
            sum.add(kind, f64::from(entry.params));
            counted += 1;
        }
        if counted == 0 {
            continue;
        }
        let name = state
            .config
            .goods
            .get(goods.goods_id)
            .map(|prop| prop.name.as_str())
            .unwrap_or("?");
        let plus = equip.update_count();
        lines.push(format!(
            "     格{place} {name}({}) +{plus} {}",
            goods.goods_id,
            format_effect_slots(equip)
        ));
    }
    if !lines.is_empty() {
        let mut report = format!("[词条] 角色 {actor_id}：{} 件装备带词条", lines.len());
        for line in &lines {
            report.push('\n');
            report.push_str(line);
        }
        report.push_str("\n     合计 ");
        report.push_str(&sum.describe());
        log_affix_report(actor_id, &report);
    }
    sum
}

/// 施法者的面板快照：物攻 / 法攻 / 双暴击 / 双防御都在里面，等级单独带出来。
pub(super) struct PlayerPanel {
    pub(super) panel: hx2_actor::Panel,
    level: u32,
    /// 职业（lCampID，1~4）。施法时要拿它校验技能归属。
    job: u32,
    /// 结算期词条（精炼 +7 的致命 / 减伤），伤害公式里叠加到面板暴击率上。
    combat: hx2_actor::CombatBonus,
}

/// 按库里的职业 × 等级现算一份面板（数值体系 V1，含装备白字）。
///
/// 职业存在 `lCampID`（建角色时写 1~4），等级是 `lExploitLevel`（1~120）。
pub(super) fn player_panel(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
) -> Option<PlayerPanel> {
    let record = {
        let database = state.database.lock().ok()?;
        actor::load(&database, actor_id as i32).ok().flatten()?
    };
    let job = (record.lCampID as u32).max(1);
    let level = (record.lExploitLevel as u32).max(1);
    let five = hx2_actor::five_attr_at(job, level);
    let gear = gear_panel_bonus(state, actor_id as i32);
    let affix = gear_affix_sum(state, actor_id as i32);
    let input = hx2_actor::PanelInput {
        job,
        level,
        five,
        gear,
        buff,
        ..hx2_actor::PanelInput::default()
    };
    // 一条词条都没有时走轻路径，省掉三段合并。
    let panel = if affix.is_empty() {
        hx2_actor::build_panel(&input)
    } else {
        hx2_actor::build_panel_with_affix(&input, &affix)
    };
    Some(PlayerPanel {
        panel,
        level,
        job,
        combat: affix.combat_bonus(),
    })
}

/// 一行面板快照，`affixshow` 用。术语与游戏内面板一致。
/// 面板的血蓝上限（建角时按最终面板写满血用）。
///
/// lCurHP / lCurPW 是 u16（0..65535），120 级带满词条约 4 万，仍在范围内；
/// 只有极端叠加（神魔 + 幻化 + 全词条）才可能触顶，那时告警并由写库处钳制。
pub(super) fn panel_hp_mp_max(state: &Arc<AppState>, actor_id: i64) -> Option<(i32, i32)> {
    let snapshot = player_panel(state, actor_id, hx2_actor::StatusBonuses::default())?;
    let hp = snapshot.panel.hp_max.round().max(1.0) as i32;
    let mp = snapshot.panel.mp_max.round().max(1.0) as i32;
    if hp > i32::from(u16::MAX) || mp > i32::from(u16::MAX) {
        println!(
            "[面板] 角色 {actor_id} 的血蓝上限 {hp}/{mp} 超过 u16 存档上限 65535，写入时会被钳制"
        );
    }
    Some((hp, mp))
}

pub(crate) fn describe_panel(state: &Arc<AppState>, actor_id: i64) -> Option<String> {
    let snapshot = player_panel(state, actor_id, hx2_actor::StatusBonuses::default())?;
    let panel = &snapshot.panel;
    let bonus = &snapshot.combat;
    let mut text = format!(
        "职业{} 等级{} | 生命 {:.0} 法术 {:.0} | 物攻 {:.0}-{:.0} 法攻 {:.0}-{:.0} | 物防 {:.0}-{:.0} 法防 {:.0}-{:.0} | 火冰电暗 {:.0}/{:.0}/{:.0}/{:.0}",
        snapshot.job,
        snapshot.level,
        panel.hp_max,
        panel.mp_max,
        panel.attack.0,
        panel.attack.1,
        panel.magic_attack.0,
        panel.magic_attack.1,
        panel.physical_defense.0,
        panel.physical_defense.1,
        panel.magic_defense.0,
        panel.magic_defense.1,
        panel.fire_defense.0,
        panel.ice_defense.0,
        panel.lightning_defense.0,
        panel.dark_defense.0,
    );
    text.push_str(&format!(
        " | 暴击 {:.1}%/法 {:.1}%",
        (panel.crit_rate + bonus.crit_rate) * 100.0,
        (panel.magic_crit_rate + bonus.magic_crit_rate) * 100.0
    ));
    if bonus.damage_reduce != 0.0 {
        text.push_str(&format!(" | 受伤 {:.1}%", -bonus.damage_reduce * 100.0));
    }
    Some(text)
}