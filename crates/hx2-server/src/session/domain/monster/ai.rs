//! 怪物与 NPC 行为驱动：Idle / Wander（随机或区域）/ Patrol（方形、对角线、多点）。

use std::sync::Arc;

use hx2_world::Behavior;

use crate::session::{AppState, POINTS, ThingId, WorldState};

/// 行为轮询间隔（0 = 跟随主循环 64ms 拍点，实际步频由 `next_move_ms` 控制）。
const MONSTER_TICK_INTERVAL_MS: u64 = 0;

/// 随机踱步离出生点的最大格数半径。
const MONSTER_WANDER_RADIUS: i16 = 4;

/// 巡逻到点停留时长（ms）。
const MONSTER_PATROL_STAY_MS: u64 = 2_000;
const NPC_PATROL_STAY_MS: u64 = 1_000;

/// 随机踱步仅走正交四向，避免客户端 `FindPath` 补斜向路径导致位置分叉。
const WANDER_DIRECTIONS: [(i16, i16); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// 游荡范围模式到边停留时长（ms）。
const WANDER_AREA_STAY_MS: u64 = 3_000;

/// 对角线往返守卫到点停留 2.0~3.0 秒随机。
pub(crate) fn guard_stay_ms(uid: i64, now_ms: u64) -> u64 {
    let seed = now_ms.wrapping_add(uid as u64).wrapping_mul(6364136223846793005);
    let jitter = (seed >> 33) % 1_001;
    2_000 + jitter
}

/// 怪物行为快照，避免持有 `world` 不可变借用时修改实体状态。
pub(crate) struct MonsterActor {
    uid: i64,
    map_id: i32,
    tile_x: i16,
    tile_y: i16,
    home_x: i16,
    home_y: i16,
    behavior: Behavior,
    patrol_radius: i16,
    patrol_step: u8,
    patrol_corner: Option<POINTS>,
    patrol_forward: bool,
    patrol_points: Vec<POINTS>,
    stay_until_ms: u64,
    is_npc: bool,
    move_speed: i16,
    next_move_ms: u64,
    wander_dir: u8,
    path: Vec<POINTS>,
    wander_target: Option<POINTS>,
}

/// 驱动所有在线地图的怪物和 NPC 移动。
pub(crate) fn tick_monsters(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    if now_ms.saturating_sub(world_state.last_monster_tick_ms) < MONSTER_TICK_INTERVAL_MS {
        return;
    }
    world_state.last_monster_tick_ms = now_ms;

    let actors: Vec<MonsterActor> = world_state
        .world
        .all_things()
        .filter_map(|thing| {
            let monster = thing.monster.clone()?;
            Some(MonsterActor {
                uid: thing.id.0,
                map_id: thing.map_id,
                tile_x: thing.tile.x,
                tile_y: thing.tile.y,
                home_x: monster.home_x,
                home_y: monster.home_y,
                behavior: monster.behavior,
                patrol_radius: monster.patrol_radius,
                patrol_step: monster.patrol_step,
                patrol_corner: monster.patrol_corner,
                patrol_forward: monster.patrol_forward,
                patrol_points: monster.patrol_points.clone(),
                stay_until_ms: monster.stay_until_ms,
                is_npc: monster.is_npc,
                move_speed: monster.move_speed,
                next_move_ms: monster.next_move_ms,
                wander_dir: monster.wander_dir,
                path: monster.path.clone(),
                wander_target: monster.wander_target,
            })
        })
        .collect();

    for actor in actors {
        if actor.behavior == Behavior::Idle {
            continue;
        }
        if world_state.status.is_monster_immobile(actor.uid, now_ms) {
            continue;
        }
        if now_ms < actor.next_move_ms {
            continue;
        }
        match actor.behavior {
            Behavior::Idle => unreachable!("Idle 上面已经 continue"),
            Behavior::Wander => match state
                .config
                .wander
                .get(actor.map_id, actor.home_x, actor.home_y)
            {
                Some(area) => tick_wander_area(state, world_state, now_ms, &actor, area),
                None => tick_wander(state, world_state, now_ms, &actor),
            },
            Behavior::Patrol => tick_patrol(state, world_state, now_ms, &actor),
        }
    }
}

/// 随机踱步：朝当前方向走一格，撞墙/越界时轮转方向并消耗一步时长。
pub(crate) fn tick_wander(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    let (step_x, step_y) = WANDER_DIRECTIONS[(actor.wander_dir as usize) % 4];
    let next_x = actor.tile_x + step_x;
    let next_y = actor.tile_y + step_y;

    if (next_x - actor.home_x).abs() > MONSTER_WANDER_RADIUS
        || (next_y - actor.home_y).abs() > MONSTER_WANDER_RADIUS
    {
        turn_wander(state, world_state, now_ms, actor);
        return;
    }

    if !move_one(state, world_state, actor.map_id, now_ms, actor.uid, next_x, next_y) {
        turn_wander(state, world_state, now_ms, actor);
    }
}

/// 轮转游荡方向并按当前移速推进 `next_move_ms`。
pub(crate) fn turn_wander(
    _state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    let base_step_ms = step_ms_of(world_state, actor.map_id, actor.uid, actor.move_speed);
    let step_ms = match world_state.status.monster_slow_delta(actor.uid, now_ms) {
        d if d <= -3 => base_step_ms.saturating_mul(5) / 2,
        d if d < 0 => base_step_ms.saturating_mul(5) / 3,
        _ => base_step_ms,
    };
    if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
        monster.wander_dir = (actor.wander_dir + 1) % 4;
        monster.next_move_ms = now_ms.saturating_add(step_ms);
    }
}

/// 实体每格耗时；查不到实体时按传入速度兜底。
pub(crate) fn step_ms_of(
    world_state: &WorldState,
    map_id: i32,
    uid: i64,
    fallback_speed: i16,
) -> u64 {
    world_state
        .world
        .map(map_id)
        .and_then(|map| map.thing(ThingId(uid)))
        .map(|thing| thing.step_interval_ms())
        .unwrap_or_else(|| (100_000 / u64::from(fallback_speed.max(1) as u16)).clamp(50, 2_000))
}

/// 巡逻驱动：支持多点循环、对角线往返与正方形四角模式。
pub(crate) fn tick_patrol(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    if now_ms < actor.stay_until_ms {
        return;
    }
    if actor.patrol_points.len() >= 2 {
        let count = actor.patrol_points.len();
        let raw = actor.patrol_points[(actor.patrol_step as usize) % count];
        let target = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.nearest_walkable(raw, 4))
            .unwrap_or(raw);
        let stay_ms = if actor.is_npc {
            NPC_PATROL_STAY_MS
        } else {
            MONSTER_PATROL_STAY_MS
        };
        if actor.tile_x == target.x && actor.tile_y == target.y {
            if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                monster.patrol_step = ((actor.patrol_step as usize + 1) % count) as u8;
                monster.path.clear();
                monster.stay_until_ms = now_ms.saturating_add(stay_ms);
            }
            return;
        }
        match walk_path(state, world_state, now_ms, actor, target) {
            StepOutcome::Moved | StepOutcome::Blocked => {}
            StepOutcome::Unreachable => {
                if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                    monster.patrol_step = ((actor.patrol_step as usize + 1) % count) as u8;
                    monster.path.clear();
                    monster.stay_until_ms = now_ms.saturating_add(stay_ms);
                }
            }
        }
        return;
    }
    let radius = if actor.patrol_radius > 0 {
        actor.patrol_radius
    } else {
        hx2_world::DEFAULT_PATROL_RADIUS
    };
    let (target, corner_count) = if let Some(other) = actor.patrol_corner {
        let raw = if actor.patrol_forward {
            other
        } else {
            POINTS::new(actor.home_x, actor.home_y)
        };
        let target = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.nearest_walkable(raw, 8))
            .unwrap_or(raw);
        (target, 2u8)
    } else {
        let corners = [
            (actor.home_x - radius, actor.home_y - radius),
            (actor.home_x + radius, actor.home_y - radius),
            (actor.home_x + radius, actor.home_y + radius),
            (actor.home_x - radius, actor.home_y + radius),
        ];
        let (raw_x, raw_y) = corners[(actor.patrol_step as usize) % corners.len()];
        let target = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.nearest_walkable(POINTS::new(raw_x, raw_y), radius as i16 + 4))
            .unwrap_or(POINTS::new(raw_x, raw_y));
        (target, 4u8)
    };

    if actor.tile_x == target.x && actor.tile_y == target.y {
        if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
            if actor.patrol_corner.is_some() {
                monster.patrol_forward = !actor.patrol_forward;
            } else {
                monster.patrol_step = (actor.patrol_step + 1) % corner_count;
            }
            monster.path.clear();
            let stay_ms = if actor.patrol_corner.is_some() {
                guard_stay_ms(actor.uid, now_ms)
            } else if actor.is_npc {
                NPC_PATROL_STAY_MS
            } else {
                MONSTER_PATROL_STAY_MS
            };
            monster.stay_until_ms = now_ms.saturating_add(stay_ms);
        }
        return;
    }

    match walk_path(state, world_state, now_ms, actor, target) {
        StepOutcome::Moved | StepOutcome::Blocked => {}
        StepOutcome::Unreachable => {
            if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                monster.patrol_step = (actor.patrol_step + 1) % corner_count;
                monster.path.clear();
                let stay_ms = if actor.is_npc {
                    NPC_PATROL_STAY_MS
                } else {
                    MONSTER_PATROL_STAY_MS
                };
                monster.stay_until_ms = now_ms.saturating_add(stay_ms);
            }
        }
    }
}

/// 移动实体至相邻格并广播；失败也推进 `next_move_ms` 以避免每拍抖动重试。
pub(crate) fn move_one(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    map_id: i32,
    now_ms: u64,
    uid: i64,
    next_x: i16,
    next_y: i16,
) -> bool {
    let path = [POINTS::new(next_x, next_y)];
    let (moved, broadcasts) = match world_state.world.move_along(ThingId(uid), &path) {
        Ok(outcome) => (true, outcome.broadcasts),
        Err(_) => (false, Vec::new()),
    };
    let base_step_ms = step_ms_of(world_state, map_id, uid, 0);
    let step_ms = match world_state.status.monster_slow_delta(uid, now_ms) {
        d if d <= -3 => base_step_ms.saturating_mul(5) / 2,
        d if d < 0 => base_step_ms.saturating_mul(5) / 3,
        _ => base_step_ms,
    };
    if let Some(monster) = monster_mut(world_state, map_id, uid) {
        let behind = now_ms.saturating_sub(monster.next_move_ms);
        monster.next_move_ms = if monster.next_move_ms == 0 || behind > step_ms {
            now_ms.saturating_add(step_ms)
        } else {
            monster.next_move_ms.saturating_add(step_ms)
        };
    }
    for broadcast in broadcasts {
        let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
        state.registry.send_many(&recipients, &broadcast.packet);
    }
    moved
}

/// 取怪物状态可变引用。
pub(crate) fn monster_mut(
    world_state: &mut WorldState,
    map_id: i32,
    uid: i64,
) -> Option<&mut hx2_world::MonsterState> {
    let map = world_state.world.map_mut(map_id)?;
    let thing = map.thing_mut(ThingId(uid))?;
    thing.monster.as_mut()
}

/// 沿 A* 路径走一格的结果。
pub(crate) enum StepOutcome {
    Moved,
    Blocked,
    Unreachable,
}

/// 沿缓存 A* 路径走一格；下一格被占用时将该格作临时障碍重算。
pub(crate) fn walk_path(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
    target: POINTS,
) -> StepOutcome {
    let mut path = actor.path.clone();
    if path.is_empty() || path.last() != Some(&target) {
        let planned = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.find_path(POINTS::new(actor.tile_x, actor.tile_y), target));
        match planned {
            Some(found) if !found.is_empty() => path = found,
            _ => return StepOutcome::Unreachable,
        }
    }

    let mut next = path[0];
    let occupied: Vec<(i16, i16)> = world_state
        .world
        .map(actor.map_id)
        .map(|map| {
            map.things_at(next)
                .into_iter()
                .filter(|id| id.0 != actor.uid)
                .map(|_| (next.x, next.y))
                .collect()
        })
        .unwrap_or_default();
    if !occupied.is_empty() {
        if let Some(found) = world_state.world.map(actor.map_id).and_then(|map| {
            map.find_path_avoiding(POINTS::new(actor.tile_x, actor.tile_y), target, &occupied)
        }) {
            if !found.is_empty() {
                path = found;
                next = path[0];
            }
        }
    }

    if move_one(state, world_state, actor.map_id, now_ms, actor.uid, next.x, next.y) {
        if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
            monster.path = path[1..].to_vec();
        }
        StepOutcome::Moved
    } else {
        if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
            monster.path.clear();
        }
        StepOutcome::Blocked
    }
}

/// 区域游荡：选取区域内 BFS 最远可达格走过去，停留 3 秒后重选。
pub(crate) fn tick_wander_area(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
    area: &hx2_config::WanderArea,
) {
    if now_ms < actor.stay_until_ms {
        return;
    }

    let here = POINTS::new(actor.tile_x, actor.tile_y);

    if let Some(target) = actor.wander_target {
        if actor.tile_x == target.x && actor.tile_y == target.y {
            if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                monster.wander_target = None;
                monster.path.clear();
                monster.stay_until_ms = now_ms.saturating_add(WANDER_AREA_STAY_MS);
            }
            return;
        }
        match walk_area_path(state, world_state, now_ms, actor, area, target) {
            StepOutcome::Moved | StepOutcome::Blocked => {}
            StepOutcome::Unreachable => {
                if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                    monster.wander_target = None;
                    monster.path.clear();
                    monster.stay_until_ms = now_ms.saturating_add(WANDER_AREA_STAY_MS);
                }
            }
        }
        return;
    }

    let planned = world_state
        .world
        .map(actor.map_id)
        .and_then(|map| map.farthest_in_area(here, &area.cells));
    match planned {
        Some((target, path)) => {
            if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                monster.wander_target = Some(target);
                monster.path = path;
            }
        }
        None => {
            if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
                monster.stay_until_ms = now_ms.saturating_add(WANDER_AREA_STAY_MS / 3);
            }
        }
    }
}

fn walk_area_path(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
    area: &hx2_config::WanderArea,
    target: POINTS,
) -> StepOutcome {
    let mut path = actor.path.clone();
    if path.is_empty() || path.last() != Some(&target) {
        let planned = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| {
                map.find_path_in_area(
                    POINTS::new(actor.tile_x, actor.tile_y),
                    target,
                    &area.cells,
                )
            })
            .or_else(|| {
                world_state
                    .world
                    .map(actor.map_id)
                    .and_then(|map| {
                        map.find_path_avoiding(
                            POINTS::new(actor.tile_x, actor.tile_y),
                            target,
                            &[],
                        )
                    })
            });
        match planned {
            Some(found) if !found.is_empty() => path = found,
            _ => return StepOutcome::Unreachable,
        }
    }

    let next = path[0];
    if move_one(state, world_state, actor.map_id, now_ms, actor.uid, next.x, next.y) {
        if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
            monster.path = path[1..].to_vec();
        }
        StepOutcome::Moved
    } else {
        if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
            monster.path.clear();
        }
        StepOutcome::Blocked
    }
}
