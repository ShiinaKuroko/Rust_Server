use super::*;

/// 按刷怪表 + NPC 表把某张图上的东西放进世界，返回 (怪物数, NPC 数)。
///
/// 必须在玩家 `world.enter` **之前**调用：这样它们已经在九宫格里，
/// 会作为 visible 随进图一起下发，不用额外的补发逻辑。
pub(crate) fn spawn_map_things(world: &mut World, config: &Config, map_id: i32) -> (usize, usize) {
    let mut sequence = 0i64;
    let monsters = spawn_from_table(
        world,
        config,
        map_id,
        &config.spawn,
        MONSTER_THING_ID_BASE,
        false,
        &mut sequence,
    );
    // NPC 走的是同一套 CMonster 上下文（伪服 build_nearby_test_npc_body 就是这么发的），
    // 客户端按 template_id 去本地表取名字和模型，**协议层确实不用区分**；
    // 但行为层要区分：最后一个 `true` 会把实体标成 NPC，让它不参与游荡。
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
        // 出生点若落在禁区里，先吸附到最近可走格：用户 2026-12-01 明确要求
        // 「NPC 和怪物不可能一开始就刷新在禁区内」。数据表里的坐标是人工整理的，
        // 难免有落进建筑/水里的，宁可挪一格也不要不刷或者一出生就卡墙。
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
        // 移速分成两套语义，不能混用：
        // - NPC：优先用 `npc_spawns.csv` 的 `move_speed` 列；没填 = `NPC_RUN_SPEED`(350)。
        //   借用模板 `movespeed` 会让守卫用 400 跑起来（用户 2026-11-28 实测报过）。
        //   要慢走就在 CSV 里显式填 100（一格 1000ms）。
        // - 怪物：用 `monster.cse` 的 `movespeed` 列（0 基第 13 列）档位 1~4 × 100。
        //   玩家 Speed_B 基准 400（走一格 250ms），3 档 ≈ 玩家的 0.75 倍、4 档等于玩家。
        // 不填的话快照里是 0，客户端算不出每格耗时，走起来像乌龟。
        let move_speed = match spawn.move_speed {
            Some(value) => value,
            None if is_npc => NPC_RUN_SPEED,
            None => (template.move_speed.clamp(1, 10) * 100) as i16};
        thing.set_move_speed(move_speed);
        // 客户端只认属性 39（移动模式）和 40（移速等级），速度数值不进公共上下文。
        // NPC 默认走（0 / 3），怪物默认跑（1 / 6）；CSV 有值就覆盖。
        let move_mode = spawn.move_mode.unwrap_or(if is_npc { 0 } else { 1 });
        let speed_level = spawn
            .speed_level
            .unwrap_or(if is_npc { 3 } else { MONSTER_RUN_SPEED_LEVEL });
        thing.set_move_mode(move_mode);
        thing.set_speed_level(speed_level);
        // 发包间隔独立于移动模式：客户端动画帧时长写死，服务端只能控「隔多久
        // 发下一格」。CSV 填了 step_ms 就用它，否则回退到 100000/move_speed。
        thing.set_step_ms(
            spawn
                .step_ms
                .unwrap_or(if is_npc { NPC_WALK_STEP_MS } else { MONSTER_RUN_STEP_MS }),
        );
        // 诊断：把 move_speed 写到 68 字节上下文的指定偏移，反查客户端真正读的速度字段。
        if let (Some(offset), Some(monster)) = (spawn.nms_offset, thing.monster.as_mut()) {
            monster.nms_offset = offset;
        }
        if is_npc {
            thing.mark_as_npc();
        }
        // 配置里显式写了 behavior 就覆盖默认值（NPC 默认 Idle、怪默认 Wander）。
        if let Some(behavior) = spawn.behavior {
            thing.set_behavior(match behavior {
                hx2_config::SpawnBehavior::Idle => Behavior::Idle,
                hx2_config::SpawnBehavior::Wander => Behavior::Wander,
                hx2_config::SpawnBehavior::Patrol => Behavior::Patrol});
            if spawn.patrol_radius > 0 {
                thing.set_patrol_radius(spawn.patrol_radius);
            }
            // 对角线巡逻：CSV 填了 patrol_x2/patrol_y2 就在「出生点 ↔ 对角点」
            // 之间来回走。起点保持出生点，所以下面那段「从不同角出发」要跳过。
            if let (Some(x2), Some(y2)) = (spawn.patrol_x2, spawn.patrol_y2) {
                if let Some(monster) = thing.monster.as_mut() {
                    monster.patrol_corner = Some(POINTS::new(x2, y2));
                    monster.patrol_forward = true;
                }
            }
            // 面板等级覆盖（客户端不显示，只进战斗数值）。
            if let Some(level) = spawn.level {
                if let Some(monster) = thing.monster.as_mut() {
                    monster.level = level;
                }
            }
            // 巡逻实体从方框的**不同角**出发。
            //
            // 2026-11-28 用户报「只有 1 个测速 NPC 在走」：4 个测速 NPC 刷在同一个
            // 坐标 (216,396)，`tick_patrol` 又都从同一个角开始走，前几格路径完全重合，
            // 客户端同一格只画得出来一个，看起来就是一个在「走走停停」——
            // 其实是 4 个速度不同的实体叠在一起，快的到角上停下、慢的还在走。
            // 让它们各自从方框的一个角出发，一进图就散开成 4 个可见的圈。
            if spawn.behavior == Some(hx2_config::SpawnBehavior::Patrol)
                && spawn.patrol_x2.is_none()
                && spawn.patrol_points.len() < 2
            {
                let radius = if spawn.patrol_radius > 0 {
                    spawn.patrol_radius
                } else {
                    hx2_world::DEFAULT_PATROL_RADIUS
                };
                // 与 `tick_patrol` 的 corners 顺序一致：左上 → 右上 → 右下 → 左下。
                let corners = [
                    (-radius, -radius),
                    (radius, -radius),
                    (radius, radius),
                    (-radius, radius),
                ];
                let phase = (*sequence as usize) % corners.len();
                let (dx, dy) = corners[phase];
                let raw_start = POINTS::new(spawn.x + dx, spawn.y + dy);
                // 起始角同样可能压在建筑上，吸附到最近可走格再落地。
                let start = world
                    .map(map_id)
                    .and_then(|map| map.nearest_walkable(raw_start, radius as i16 + 2))
                    .unwrap_or(raw_start);
                thing.tile = start;
                thing.snapshot.ptLoc = start;
                // 站在这条实体的「当前位置角」，下一个目标是顺时针的下一个角。
                if let Some(monster) = thing.monster.as_mut() {
                    monster.patrol_step = ((phase + 1) % corners.len()) as u8;
                }
            }
        }
        // 多点巡逻优先：巡逻点 >= 2 个时按列表顺序循环，覆盖 behavior。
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
            Err(error) => println!("   放实体失败 template_id={}: {error:?}", spawn.template_id)}
    }
    spawned
}
