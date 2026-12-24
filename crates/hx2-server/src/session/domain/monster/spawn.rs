//! 地图怪物与 NPC 的刷怪入世界逻辑（含北郡一训练木桩）。

use hx2_world::Behavior;

use crate::session::{Config, POINTS, Thing, ThingId, World};

/// 客户端硬约定的可攻击怪物 uid 起点（`0x0201` 段）。
const MONSTER_THING_ID_BASE: i64 = 0x0201_0000;

/// NPC uid 起点，与怪物段隔离。
const NPC_THING_ID_BASE: i64 = 0x0203_0000;

/// NPC 默认走路发包间隔（ms），配 `speed_level = 3`。
const NPC_WALK_STEP_MS: u32 = 900;

/// 怪物默认跑步发包间隔（ms），配 `speed_level = 4`。
const MONSTER_RUN_STEP_MS: u32 = 306;

/// 怪物默认移速等级（客户端属性 40）。
const MONSTER_RUN_SPEED_LEVEL: u8 = 4;

/// NPC 速度快照兜底值（用于 `100000 / speed` 回退口径）。
const NPC_RUN_SPEED: i16 = 350;

/// 按刷怪表和 NPC 表把实体放入世界，返回 `(怪物数, NPC数)`；须在玩家 `world.enter` 前调用。
pub(crate) fn spawn_map_things(world: &mut World, config: &Config, map_id: i32) -> (usize, usize) {
    let mut sequence = 0i64;
    let mut monsters = spawn_from_table(
        world,
        config,
        map_id,
        &config.spawn,
        MONSTER_THING_ID_BASE,
        false,
        &mut sequence,
    );
    if map_id == 8 {
        monsters += spawn_training_dummy(world, config, map_id, &mut sequence);
    }
    let mut npc_sequence = 0i64;
    let npcs = spawn_from_table(
        world,
        config,
        map_id,
        &config.npc,
        NPC_THING_ID_BASE,
        true,
        &mut npc_sequence,
    );
    (monsters, npcs)
}

pub(crate) fn spawn_from_table(
    world: &mut World,
    config: &Config,
    map_id: i32,
    table: &hx2_config::SpawnTable,
    id_base: i64,
    is_npc: bool,
    sequence: &mut i64,
) -> usize {
    let mut spawned = 0usize;
    for spawn in table.for_map(map_id) {
        let Some(template) = config.monster.get(spawn.template_id as i32) else {
            println!("   排布点 template_id={} 在怪物表里不存在，跳过", spawn.template_id);
            continue;
        };
        let thing_id = ThingId(id_base + *sequence);
        *sequence += 1;
        // 出生点落在禁区时吸附到最近可走格。
        let spawn_tile = world
            .map(map_id)
            .and_then(|map| map.nearest_walkable(POINTS::new(spawn.x, spawn.y), 12))
            .unwrap_or(POINTS::new(spawn.x, spawn.y));
        let mut thing = Thing::monster(
            thing_id,
            spawn.template_id,
            map_id,
            spawn_tile,
            &spawn.name_gbk,
            template.hp.max(1) as u32,
            template.mp.max(0) as u32,
            spawn.direction,
            template.camp.clamp(0, 255) as u8,
        );
        let move_speed = match spawn.move_speed {
            Some(value) => value,
            None if is_npc => NPC_RUN_SPEED,
            None => (template.move_speed.clamp(1, 10) * 100) as i16,
        };
        thing.set_move_speed(move_speed);
        let move_mode = spawn.move_mode.unwrap_or(if is_npc { 0 } else { 1 });
        let speed_level = spawn
            .speed_level
            .unwrap_or(if is_npc { 3 } else { MONSTER_RUN_SPEED_LEVEL });
        thing.set_move_mode(move_mode);
        thing.set_speed_level(speed_level);
        thing.set_step_ms(
            spawn
                .step_ms
                .unwrap_or(if is_npc { NPC_WALK_STEP_MS } else { MONSTER_RUN_STEP_MS }),
        );
        if let (Some(offset), Some(monster)) = (spawn.nms_offset, thing.monster.as_mut()) {
            monster.nms_offset = offset;
        }
        if is_npc {
            thing.mark_as_npc();
        }
        if let Some(behavior) = spawn.behavior {
            thing.set_behavior(match behavior {
                hx2_config::SpawnBehavior::Idle => Behavior::Idle,
                hx2_config::SpawnBehavior::Wander => Behavior::Wander,
                hx2_config::SpawnBehavior::Patrol => Behavior::Patrol,
            });
            if spawn.patrol_radius > 0 {
                thing.set_patrol_radius(spawn.patrol_radius);
            }
            if let (Some(x2), Some(y2)) = (spawn.patrol_x2, spawn.patrol_y2) {
                if let Some(monster) = thing.monster.as_mut() {
                    monster.patrol_corner = Some(POINTS::new(x2, y2));
                    monster.patrol_forward = true;
                }
            }
            if let Some(level) = spawn.level {
                if let Some(monster) = thing.monster.as_mut() {
                    monster.level = level;
                }
            }
            // 同坐标巡逻实体分散到不同起始角出发，避免首帧重叠。
            if spawn.behavior == Some(hx2_config::SpawnBehavior::Patrol)
                && spawn.patrol_x2.is_none()
                && spawn.patrol_points.len() < 2
            {
                let radius = if spawn.patrol_radius > 0 {
                    spawn.patrol_radius
                } else {
                    hx2_world::DEFAULT_PATROL_RADIUS
                };
                let corners = [
                    (-radius, -radius),
                    (radius, -radius),
                    (radius, radius),
                    (-radius, radius),
                ];
                let phase = (*sequence as usize) % corners.len();
                let (dx, dy) = corners[phase];
                let raw_start = POINTS::new(spawn.x + dx, spawn.y + dy);
                let start = world
                    .map(map_id)
                    .and_then(|map| map.nearest_walkable(raw_start, radius as i16 + 2))
                    .unwrap_or(raw_start);
                thing.tile = start;
                thing.snapshot.ptLoc = start;
                if let Some(monster) = thing.monster.as_mut() {
                    monster.patrol_step = ((phase + 1) % corners.len()) as u8;
                }
            }
        }
        // 多点巡逻优先覆盖 behavior。
        if spawn.patrol_points.len() >= 2 {
            thing.set_behavior(Behavior::Patrol);
            thing.set_patrol_points(
                spawn
                    .patrol_points
                    .iter()
                    .map(|(x, y)| POINTS::new(*x, *y))
                    .collect(),
            );
            if let Some(monster) = thing.monster.as_mut() {
                monster.patrol_corner = None;
            }
        }
        match world.enter(thing) {
            Ok(_) => spawned += 1,
            Err(error) => println!("   放实体失败 template_id={}: {error:?}", spawn.template_id),
        }
    }
    spawned
}

/// 在北郡一技能导师旁放置 115 级 BOSS 防御数值、500 万血量的敌对训练木桩。
fn spawn_training_dummy(
    world: &mut World,
    config: &Config,
    map_id: i32,
    sequence: &mut i64,
) -> usize {
    const DUMMY_TEMPLATE_ID: u32 = 99999;
    const DUMMY_NAME_GBK: &[u8] = &[0xD1, 0xB5, 0xC1, 0xB7, 0xC4, 0xBE, 0xD7, 0xAE]; // 训练木桩
    if config.monster.get(DUMMY_TEMPLATE_ID as i32).is_none() {
        return 0;
    }
    let thing_id = ThingId(MONSTER_THING_ID_BASE + *sequence);
    *sequence += 1;
    let raw_tile = POINTS::new(170, 350);
    let spawn_tile = world
        .map(map_id)
        .and_then(|map| map.nearest_walkable(raw_tile, 12))
        .unwrap_or(raw_tile);
    let mut thing = Thing::monster(
        thing_id,
        DUMMY_TEMPLATE_ID,
        map_id,
        spawn_tile,
        DUMMY_NAME_GBK,
        5_000_000,
        1_000_000,
        4,
        0,
    );
    thing.set_behavior(Behavior::Idle);
    thing.set_move_speed(200);
    thing.set_move_mode(1);
    thing.set_speed_level(MONSTER_RUN_SPEED_LEVEL);
    if let Some(monster) = thing.monster.as_mut() {
        monster.level = 115;
    }
    match world.enter(thing) {
        Ok(_) => 1,
        Err(error) => {
            println!("   放训练木桩失败: {error:?}");
            0
        }
    }
}
