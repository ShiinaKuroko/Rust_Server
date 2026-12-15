use super::*;

/// 守卫（对角线往返模式）到点后的停留时长：2.0~3.0 秒随机。
/// 用户 2026-12-01 要求「守卫到某个点，就会随机停留 2-3 秒，然后继续巡逻」。
/// 没有引 rand crate，用线性同余按 uid+时钟打散，肉眼看不出规律就够了。
pub(crate) fn guard_stay_ms(uid: i64, now_ms: u64) -> u64 {
    let seed = now_ms.wrapping_add(uid as u64).wrapping_mul(6364136223846793005);
    let jitter = (seed >> 33) % 1_001;
    2_000 + jitter
}

/// 一个怪物的行为快照。
///
/// 为什么要抄出来：`world.all_things()` 借的是 `&self`，而改行为进度要
/// `world.map_mut(...).thing_mut(...)` 的可变借用。先抄、再改，借用不打架。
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
    /// 对角线巡逻的另一个端点；None = 半径正方形模式。
    patrol_corner: Option<POINTS>,
    /// 对角线巡逻走向：true 去端点，false 回出生点。
    patrol_forward: bool,
    /// 多点巡逻目标序列（按顺序循环）。
    patrol_points: Vec<POINTS>,
    stay_until_ms: u64,
    /// 是不是功能 NPC。巡逻停下来时 NPC 停 1 秒、怪物停 2 秒。
    is_npc: bool,
    /// 移动速度（100~1000），决定走一格的间隔。
    move_speed: i16,
    /// 下一次允许挪步的时间戳；按移速推进，实现连续行走。
    next_move_ms: u64,
    /// 游荡朝向（0..=3，正交四向）。撞墙或越界时轮转到下一个方向。
    wander_dir: u8,
    /// 当前巡逻路径（A* 结果）。走空或目标角变了就重算。
    path: Vec<POINTS>,
    /// 游荡范围模式：当前要走的边缘格。
    wander_target: Option<POINTS>
}

/// 按行为模式驱动所有怪物/NPC。
///
/// 三种模式对应原厂 `AI_State_MstNor_Patrol.cpp` 的三种巡逻类型：
/// - `Idle`   → `PATROLTYPE_UNKNOWN`：原地不动，功能 NPC 全是这种；
/// - `Wander` → `PATROLTYPE_RANDOM`：出生点附近随机踱步，普通怪；
/// - `Patrol` → `PATROLTYPE_FIXED`：按固定点走（我们先用绕正方形 4 个角的简化版）。
///
/// 没有 AI 逻辑（不追人、不主动攻击），只是「活着」的表现：客户端按 0x1003
/// 播放走路的动作。移动包格式与玩家移动完全一致，已验证。
pub(crate) fn tick_monsters(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    if now_ms.saturating_sub(world_state.last_monster_tick_ms) < MONSTER_TICK_INTERVAL_MS {
        return;
    }
    world_state.last_monster_tick_ms = now_ms;

    // 抄快照，别在遍历世界时拿可变借用。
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
        // 每格耗时按移速算，没到点就跳过。轮询本身 100ms 一次，
        // 所以这里不会漏掉「该动了」的时刻，也不会一秒钟走好几格。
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
            Behavior::Patrol => tick_patrol(state, world_state, now_ms, &actor)}
    }
}

/// 随机踱步：朝当前方向走一格，撞墙/越界就轮转到下一个方向。
///
/// 之前每拍都用 `now_ms` 重新摇一个随机方向、还允许斜走，结果撞墙时每拍都
/// 换一次方向（64ms 一次），一动起来就等于在抽搐。现在方向是**状态**，
/// 只有走不过去才换，换向的那一拍也算一步耗时。
pub(crate) fn tick_wander(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    let (step_x, step_y) = WANDER_DIRECTIONS[(actor.wander_dir as usize) % 4];
    let next_x = actor.tile_x + step_x;
    let next_y = actor.tile_y + step_y;

    // 越出出生点周围的活动半径：先转向，这一拍不走。
    if (next_x - actor.home_x).abs() > MONSTER_WANDER_RADIUS
        || (next_y - actor.home_y).abs() > MONSTER_WANDER_RADIUS
    {
        turn_wander(state, world_state, now_ms, actor);
        return;
    }

    if !move_one(state, world_state, actor.map_id, now_ms, actor.uid, next_x, next_y) {
        // 目标格被挡（地表阻挡 / 已经有东西站着）：换方向，下一拍再试。
        turn_wander(state, world_state, now_ms, actor);
    }
}

/// 把游荡方向轮转一格，并让这一拍空过去。
///
/// 不排这一拍的话，64ms 一拍的轮询会在一次阻塞里把四个方向全试一遍，
/// 看起来像在原地发抖。
pub(crate) fn turn_wander(
    _state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    let step_ms = step_ms_of(world_state, actor.map_id, actor.uid, actor.move_speed);
    if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
        monster.wander_dir = (actor.wander_dir + 1) % 4;
        monster.next_move_ms = now_ms.saturating_add(step_ms);
    }
}

/// 实体每格耗时；查不到实体时按传入速度兜底。
pub(crate) fn step_ms_of(world_state: &WorldState, map_id: i32, uid: i64, fallback_speed: i16) -> u64 {
    world_state
        .world
        .map(map_id)
        .and_then(|map| map.thing(ThingId(uid)))
        .map(|thing| thing.step_interval_ms())
        .unwrap_or_else(|| (100_000 / u64::from(fallback_speed.max(1) as u16)).clamp(50, 2_000))
}

/// 巡逻：绕出生点的正方形走，每 tick 朝当前角走一格，到角停一会儿再换下一个角。
///
/// 正方形四个角（顺时针）：左上 → 右上 → 右下 → 左下。边长 = 2 × 半径。
pub(crate) fn tick_patrol(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    // 还在「到角后休息」的窗口里，这一个 tick 不动。
    if now_ms < actor.stay_until_ms {
        return;
    }
    // 多点巡逻：按列表顺序循环（点 1→点 2→…→回点 1），到点停留后推进。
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
    // 两种巡逻：CSV 给了对角点就是「出生点 ↔ 对角点」沿对角线来回走，
    // 否则还是原来的半径正方形。`corner_count` 供到点后推进进度用。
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
        // 目标角可能压在建筑上：吸附到最近的可走格，而不是跳过整个角。
        // 跳角会让巡逻路线塌成三角形，看着像 NPC 只会走两三个方向。
        let target = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.nearest_walkable(POINTS::new(raw_x, raw_y), radius as i16 + 4))
            .unwrap_or(POINTS::new(raw_x, raw_y));
        (target, 4u8)
    };

    // 已经站在目标上：停下来休息，并把进度推到下一个目标。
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

    // 沿 A* 路径逐格走；到不了就跳过这个角，休息一拍再试下一个。
    // 路径规划与避障的细节在 walk_path 里，和游荡范围共用同一套。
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

/// 让一个实体走到相邻格并广播。移动包与玩家移动同构。
pub(crate) fn move_one(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    map_id: i32,
    now_ms: u64,
    uid: i64,
    next_x: i16,
    next_y: i16,
) -> bool {
    // 临时诊断（2026-11-28）：抓一只会动的实体，把它连续 200 步的
    // 「服务端认为的起点 → 终点 → 时间」打出来。用来判断客户端「瞬移」
    // 是不是因为服务端两次广播的起点对不上（丢包 / 节拍分叉）。
    // 只跟踪第一只非 Idle 实体，跑满 200 条自动停，不影响长期运行。
    {
        use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
        static TRACE_UID: AtomicI64 = AtomicI64::new(-1);
        static TRACE_COUNT: AtomicUsize = AtomicUsize::new(0);
        let tracked = TRACE_UID.load(Ordering::Relaxed);
        if tracked == uid || tracked == -1 {
            let probe = world_state
                .world
                .map(map_id)
                .and_then(|map| map.thing(ThingId(uid)));
            let is_mover = probe
                .and_then(|thing| thing.monster.as_ref())
                .map(|monster| monster.behavior != Behavior::Idle)
                .unwrap_or(false);
            if tracked == -1 && is_mover {
                TRACE_UID.store(uid, Ordering::Relaxed);
            }
            if tracked == uid || (tracked == -1 && is_mover) {
                if TRACE_COUNT.load(Ordering::Relaxed) < 200 {
                    if let Some(thing) = probe {
                        // packed 结构体字段不能取引用，先拷成局部值。
                        let speed = thing.snapshot.nMoveSpeed;
                        let from_x = thing.tile.x;
                        let from_y = thing.tile.y;
                        if TRACE_COUNT.fetch_add(1, Ordering::Relaxed) < 200 {
                            println!(
                                "[mv] uid={} speed={} ({},{}) -> ({},{}) at={}",
                                uid, speed, from_x, from_y, next_x, next_y, now_ms
                            );
                        }
                    }
                }
            }
        }
    }
    let path = [POINTS::new(next_x, next_y)];
    let (moved, broadcasts) = match world_state.world.move_along(ThingId(uid), &path) {
        Ok(outcome) => (true, outcome.broadcasts),
        Err(_) => (false, Vec::new())};
    // 排下一步：按移速算每格耗时，客户端走完这一格时下一条包正好到，
    // 走起来就是连续的；固定 3 秒一步会「走一格停两秒」。
    //
    // 两点改动（2026-11-27）：
    // 1. **失败也排时间**。之前撞墙直接 return，`next_move_ms` 一动不动，
    //    于是每一拍（64ms）都重试一次，「卡住 → 突然通 → 连着走几格」就是瞬移感的来源。
    // 2. **按上次的计划时间累加**，不是从 `now_ms` 重算。从 now 重算会把每次
    //    拍点对齐的余数（0~64ms）丢掉，长期看就是稳定偏慢。
    let step_ms = step_ms_of(world_state, map_id, uid, 0);
    if let Some(monster) = monster_mut(world_state, map_id, uid) {
        let behind = now_ms.saturating_sub(monster.next_move_ms);
        // 落后超过一整格说明这一轮被卡住了（存档、GC、连接抖动），
        // 从当前拍重新起算，别让它连续补走好几格。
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

/// 按 (地图, 实体) 取怪物状态的可变引用，用来推进巡逻进度。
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
    /// 走了一格（广播已发出）。
    Moved,
    /// 下一格被占或走不动：路径已清，下一拍重算。
    Blocked,
    /// A* 到不了目标（被围死）。
    Unreachable,
}

/// 沿 A* 路径朝目标走一格，巡逻和游荡范围共用。
///
/// 抽出来的原因：两处逻辑一字不差 —— 缓存路径、发现下一格站了别的实体就把
/// 那一格当临时障碍重算、走不动就清路径重来。分开写迟早会改歪一边。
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

    // 下一格站着别的实体（玩家 / 另一个 NPC）：把那一格当临时障碍重算一次。
    // 地形位图里没有活体，不查这一下就会直接踩上去，客户端画成两个模型重叠。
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

/// 涂过游荡范围的怪的游荡：在范围内选最远的可达格走过去 → 停 3 秒 → 再选下一个。
///
/// 用户 2026-12-14 拍板（长条/凹形卡住、撞墙问题的修复方案）：
/// 1. 目标只从「游荡区 cells ∩ 地形可走」且与当前位置连通的空闲格里选（BFS 步数最远）；
/// 2. 路径也只在游荡区内求（八方向，斜向不贴墙角），不抄近道穿出绘制的范围；
/// 3. 到达后停 3 秒，下一段自然走回另一端（长条往返、凹形沿连通区域绕行）。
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
            // 到了：清目标、开始停留。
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
                // 去不了就换一个：清目标、停一拍。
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

/// 沿「只在游荡区内」的路径走一格；路径失效就按当前占位重新在区域内规划。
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
            .and_then(|map| map.find_path_in_area(POINTS::new(actor.tile_x, actor.tile_y), target, &area.cells))
            .or_else(|| {
                // 被挤到区域外时允许先回到区域里（farthest_in_area 用普通 A* 领回最近的区域格）。
                world_state
                    .world
                    .map(actor.map_id)
                    .and_then(|map| map.find_path_avoiding(POINTS::new(actor.tile_x, actor.tile_y), target, &[]))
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
