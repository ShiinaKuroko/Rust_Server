//! 世界节拍：刷怪、怪物游荡、定时存盘。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use super::*;

use hx2_world::Behavior;

/// 怪物实体 ID 的起点 = **0x0201_0000**。
///
/// 这个段号是客户端硬约定，有两条实证：
/// 1. 伪服 `hx2stub/.../hx2server/world.py:223` 里 `next_uid = 0x02010000`，怪物 uid 从这里分配；
/// 2. 伪服运行日志里客户端打怪回传的攻击目标 `target=33558529` = `0x0201_0001`
///    （`hx2stub/run/hx2_protocol_probe.log`），说明客户端认 0x0201 段是「可攻击的怪」。
///
/// 之前这里写成 `0x0202_0000`（伪服日志里 `unknown world spawn uid=33685504` 那个段），
/// 客户端能靠公共上下文 class 2 工厂把东西画出来，但**不把它当怪**，
/// 于是右键点上去连攻击包都不发 —— 这就是「怪物看得见却打不着」的根因。
const MONSTER_THING_ID_BASE: i64 = 0x0201_0000;

/// NPC 实体 ID 的起点。跟怪物一样用 high 段，避免和玩家 actor_id 撞；
/// 另起一段是为了以后怪物死亡/重生时不会把 NPC 的 uid 也搅进去。
const NPC_THING_ID_BASE: i64 = 0x0203_0000;

/// NPC 默认发包间隔（走路）：**900 毫秒一格**。
///
/// 2026-12-01 用户逐档实测定下来的基准：900 连续不断，905 还有点抖，906 更明显。
///
/// 动画快慢由 `speed_level`（客户端属性 40，公共上下文 `+0x34`）决定，
/// 服务端控的是「隔多久发下一格」：间隔短于动画时长会瞬移，长于动画时长会走一格停一下。
/// 两个参数必须配对，走路模式（+0x30 = 0）配 LV3 + 900。
const NPC_WALK_STEP_MS: u32 = 900;

/// 怪物默认发包间隔（跑步）：**306 毫秒一格**，配 `speed_level = 4`。
///
/// 2026-12-01 用 NPC 跑步的实测值先套进来试：LV4 的动画在 300~312ms 之间最顺，
/// 取中点 306。怪物和 NPC 走同一套客户端动画代码，先按同一组数值验证。
const MONSTER_RUN_STEP_MS: u32 = 306;

/// 怪物默认移速等级（客户端属性 40）：4 = 正常跑步速度。
///
/// 实测 0 像乌龟爬、2 更快、4 正常、8 快到像脱离战斗复原的动作。
const MONSTER_RUN_SPEED_LEVEL: u8 = 4;

/// NPC 速度快照值，只用于 nMoveSpeed 快照和 100000/speed 的回退口径。
///
/// 公共上下文 +0x30 现在写移动模式（属性 39），不再是速度数值。
const NPC_RUN_SPEED: i16 = 350;

/// 按刷怪表 + NPC 表把某张图上的东西放进世界，返回 (怪物数, NPC 数)。
///
/// 必须在玩家 `world.enter` **之前**调用：这样它们已经在九宫格里，
/// 会作为 visible 随进图一起下发，不用额外的补发逻辑。
pub(super) fn spawn_map_things(world: &mut World, config: &Config, map_id: i32) -> (usize, usize) {
    let mut sequence = 0i64;
    let monsters = spawn_from_table(
        world,
        config,
        map_id,
        &config.spawn,
        MONSTER_THING_ID_BASE,
        false,
        &mut sequence,
    ) + spawn_birthplace_guard(world, config, map_id, &mut sequence);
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

pub(super) fn spawn_from_table(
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
            None => (template.move_speed.clamp(1, 10) * 100) as i16,
        };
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
                hx2_config::SpawnBehavior::Patrol => Behavior::Patrol,
            });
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
        match world.enter(thing) {
            Ok(_) => spawned += 1,
            Err(error) => println!("   放实体失败 template_id={}: {error:?}", spawn.template_id),
        }
    }
    spawned
}

/// 出生点周围补的保底怪相对出生点的偏移（8 个方向，距离 12~20 格）。
///
/// 九宫格视野是中心格 ±1 个 16x16 格 = 48x48 tile，这些偏移一定落在屏幕内。
const BIRTHPLACE_GUARD_OFFSETS: [(i16, i16); 8] = [
    (-14, -8),
    (0, -16),
    (14, -8),
    (18, 6),
    (12, 16),
    (0, 20),
    (-12, 16),
    (-18, 6),
];

/// 出生点保底刷怪：保证玩家一进图，视野里就有能打的怪。
///
/// 北郡一就是反例：刷怪表里蜘蛛在左上角 `(45,65)~(95,115)`、蝎子在 `(20,30)~(65,75)`，
/// 而 mapinfor 的 `staticrelivepoint = 8, 175, 337` 在地图下方 —— 玩家落地后九宫格
/// 48 格内一只怪都没有，表现就是「进游戏没怪可打」。
///
/// 这里不编数据：模板 ID、GBK 名字、朝向全部照抄该图刷怪表里**等级最低**的那一条，
/// 只把「第一只怪」摆到玩家脸上。出生点 32 格内已经有怪的图一动不动。
pub(super) fn spawn_birthplace_guard(
    world: &mut World,
    config: &Config,
    map_id: i32,
    sequence: &mut i64,
) -> usize {
    let Some(entry) = config.map_infor.get(map_id) else {
        return 0;
    };
    let (relive_x, relive_y) = entry.relive;
    let occupied = config
        .spawn
        .for_map(map_id)
        .any(|spawn| {
            (spawn.x as i32 - relive_x).abs() <= 32 && (spawn.y as i32 - relive_y).abs() <= 32
        });
    if occupied {
        return 0;
    }
    let weakest = config
        .spawn
        .for_map(map_id)
        .filter(|spawn| config.monster.get(spawn.template_id as i32).is_some())
        .min_by_key(|spawn| {
            config
                .monster
                .get(spawn.template_id as i32)
                .map(|template| template.level)
                .unwrap_or(i32::MAX)
        });
    let Some(seed_spawn) = weakest else {
        return 0;
    };
    let template_id = seed_spawn.template_id;
    let name_gbk = seed_spawn.name_gbk.clone();
    let direction = seed_spawn.direction;
    let Some(template) = config.monster.get(template_id as i32) else {
        return 0;
    };
    let hp = template.hp.max(1) as u32;
    let mp = template.mp.max(0) as u32;
    let camp = template.camp.clamp(0, 255) as u8;
    // 地形格域不是 mapsizetile（那是等轴测矩阵的列数/行数），而是它旋转后的外接框：
    // 客户端 MapCoordinate.h 的 TileToPixel 把 (x,y) 投到 ((x+y-yOff)*32, (x-y+yOff)*16)，
    // 所以 x+y 的上限 = (cols-1)+(rows-1)，坐标可达 cols+rows-1。钳到 mapsizetile
    // 会把所有 y > rows 的怪压到地图边缘上。
    let (width, height) = entry.size_tiles;
    let thing_span = width.saturating_add(height).saturating_sub(1);

    let mut spawned = 0usize;
    for (dx, dy) in BIRTHPLACE_GUARD_OFFSETS {
        let x = (relive_x + dx as i32).clamp(0, thing_span) as i16;
        let y = (relive_y + dy as i32).clamp(0, thing_span) as i16;
        let thing_id = ThingId(MONSTER_THING_ID_BASE + *sequence);
        *sequence += 1;
        let thing = Thing::monster(
            thing_id,
            template_id,
            map_id,
            POINTS::new(x, y),
            &name_gbk,
            hp,
            mp,
            direction,
            camp,
        );
        let mut thing = thing;
        thing.set_move_speed((template.move_speed.clamp(1, 10) * 100) as i16);
        match world.enter(thing) {
            Ok(_) => spawned += 1,
            Err(error) => println!("   放保底怪失败 template_id={template_id}: {error:?}"),
        }
    }
    if spawned > 0 {
        println!("   出生点保底刷怪 {spawned} 只 template_id={template_id}");
    }
    spawned
}

/// 一个 64ms 定时器轮（对齐原版 GameServer 的 tick 间隔 15.625 Hz）。
///
/// 一轮做四件事：结算生效中的状态（喝药 / 卷轴）、每 AUTO_SAVE_INTERVAL_MS 把在线
/// 玩家的位置写回库、同一节拍结算装备耐久、让怪物在出生点附近踱步。
/// 击杀后的尸体清理、真正追人的怪物 AI 还没接。
pub fn tick(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    // 状态排在最前：药品每秒回复要尽量贴着自己的 cadence 结算，
    // 不能被存盘 / 耐久这些「每隔几十秒才一次」的活挡在后面。
    tick_statuses(state, world_state, now_ms);
    let save_due = if now_ms.saturating_sub(world_state.last_save_ms)
        >= hx2_net::session::AUTO_SAVE_INTERVAL_MS as u64
    {
        world_state.last_save_ms = now_ms;
        true
    } else {
        false
    };
    if save_due {
        save_online_players(state, world_state, now_ms);
        // 耐久与存盘同节拍：磨损结果本来就要落盘，合成一次 IO。
        crate::endure_flow::settle_endure(state, world_state);
    }
    tick_drop_chests(state, world_state);
    tick_monsters(state, world_state, now_ms);
    tick_gap_panels(state, world_state, now_ms);
}

/// 「移动 gap 面板」的推送间隔（毫秒）。
///
/// 200ms 是折中：更密（64ms 一拍）会把系统消息通道刷爆，客户端提示窗
/// 每帧重排一次会闪；更稀（500ms）则跑起来看不出数字连续变化。
const GAP_PANEL_INTERVAL_MS: u64 = 200;

/// 把「跑了多久 / 应该走过几格 / 服务端插值位置 / 目的地」推到屏幕上方固定公告位。
///
/// 为什么需要它：服务端只有按 `per_tile_ms` 推出来的插值位置，客户端画面上
/// 人物实际在哪，服务端看不见。把两个数同时摆到屏幕上，用户一边跑一边比，
/// 就能量出「客户端动画」和「服务端插值」差多少格 —— 这是验证移速对齐的
/// 唯一不需要抓包的办法。
///
/// 停稳后 `expected_tiles` 变成整程总格数、`elapsed_ms` 变成整程总时长，
/// 所以用户停下时面板上留的是最后一程的汇总，不会瞬间清零。
fn tick_gap_panels(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    if world_state.gap_panels.is_empty() {
        return;
    }
    let mut due: Vec<i64> = Vec::new();
    for (actor_id, last_push_ms) in &world_state.gap_panels {
        if now_ms.saturating_sub(*last_push_ms) >= GAP_PANEL_INTERVAL_MS {
            due.push(*actor_id);
        }
    }
    if due.is_empty() {
        return;
    }
    let mut offline: Vec<i64> = Vec::new();
    for actor_id in due {
        let Some(snapshot) = world_state.world.gap_snapshot(hx2_world::ThingId(actor_id)) else {
            offline.push(actor_id);
            continue;
        };
        let Some(writer) = state.registry.sender_of(actor_id) else {
            offline.push(actor_id);
            continue;
        };
        // `GapSnapshot` 里的 `POINTS` 是 `#[repr(C, packed)]`，直接对字段取引用
        // 会触发 E0793（misaligned reference 是 UB）。先搬到局部变量再格式化。
        let current_x = snapshot.current.x;
        let current_y = snapshot.current.y;
        let destination_x = snapshot.destination.x;
        let destination_y = snapshot.destination.y;
        let total_tiles = snapshot.total_tiles;
        let seconds = snapshot.elapsed_ms as f64 / 1000.0;
        // 四行按用户指定的字段顺序：计时（移动开始 → 服务端停稳）→ 格数 →
        // 服务端位置 → 目的地。停下时前两行定格，后两行相等，一眼能看出偏差。
        let text = format!(
            "用时：{seconds:.1}s\n行走格数：{total_tiles}\n服务器位置：{current_x}，{current_y}\n服务器目的地：{destination_x}，{destination_y}",
        );
        let _ = super::item_effect::push_help_notice(&writer, actor_id as i32, &text);
        world_state.gap_panels.insert(actor_id, now_ms);
    }
    for actor_id in offline {
        world_state.gap_panels.remove(&actor_id);
    }
}

/// 怪物行为轮询间隔。
///
/// 只决定「服务端多久看一次谁该动了」，不再等于「走一格的间隔」——
/// 每格耗时由实体自己的 `MonsterState::next_move_ms` 控制，按移速算：
/// `100000 / nMoveSpeed` 毫秒（`SPEED_DIVIDEND / nMoveSpeed`，与原厂一致）。
/// 之前这里固定 3 秒一步，客户端走完一格就站着等下一条包，所以「一步一停」。
///
/// **2026-11-27 改成 0（每拍都查）**：主循环一拍 64ms，这里再压一个 100ms 门限
/// 会让怪物实际每 128ms 才被看一次，而 `next_move_ms` 又是按拍对齐算的，
/// 于是 333ms 那一档被顶成 384ms（慢 15%）、250ms 那档成 256ms（+2.4%）——
/// 不同速度档误差不一样，走起来就是「忽快忽慢」。去掉门限后粒度等于主循环
/// 的 64ms，任何档位的误差都不超过一拍。
const MONSTER_TICK_INTERVAL_MS: u64 = 0;

/// 怪物离出生点最远能走多少格。超出就往回走，避免漂出玩家视野。
const MONSTER_WANDER_RADIUS: i16 = 4;

/// 巡逻到角落后停多久（毫秒）。
///
/// 原厂 `PATROLTYPE_FIXED` 每到一个巡逻点等 `pStayTime`（由巡逻点表给），
/// 我们还没有巡逻点表，用一个固定值顶着 —— 站着东张西望一下再走，
/// 比一刻不停地绕圈自然。怪物停久一点（2 秒），NPC 守卫停短一点（1 秒）。
const MONSTER_PATROL_STAY_MS: u64 = 2_000;
const NPC_PATROL_STAY_MS: u64 = 1_000;

/// 守卫（对角线往返模式）到点后的停留时长：2.0~3.0 秒随机。
/// 用户 2026-12-01 要求「守卫到某个点，就会随机停留 2-3 秒，然后继续巡逻」。
/// 没有引 rand crate，用线性同余按 uid+时钟打散，肉眼看不出规律就够了。
fn guard_stay_ms(uid: i64, now_ms: u64) -> u64 {
    let seed = now_ms.wrapping_add(uid as u64).wrapping_mul(6364136223846793005);
    let jitter = (seed >> 33) % 1_001;
    2_000 + jitter
}

/// 一个怪物的行为快照。
///
/// 为什么要抄出来：`world.all_things()` 借的是 `&self`，而改行为进度要
/// `world.map_mut(...).thing_mut(...)` 的可变借用。先抄、再改，借用不打架。
struct MonsterActor {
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
pub(super) fn tick_monsters(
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
                stay_until_ms: monster.stay_until_ms,
                is_npc: monster.is_npc,
                move_speed: monster.move_speed,
                next_move_ms: monster.next_move_ms,
                wander_dir: monster.wander_dir,
                path: monster.path.clone(),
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
            Behavior::Wander => tick_wander(state, world_state, now_ms, &actor),
            Behavior::Patrol => tick_patrol(state, world_state, now_ms, &actor),
        }
    }
}

/// 随机踱步：每 tick 在出生点 ±`MONSTER_WANDER_RADIUS` 内随机挪一格。
/// 游荡可走的四个方向：东 / 南 / 西 / 北。
///
/// 只走正交的理由见 `MonsterState::wander_dir` 的注释：斜向一步客户端会用
/// `FindPath` 自己补路线（`CreatureActionCSC.cpp:88`），补出来的路和服务端
/// 以为的那一格可能不一样，两边位置一分叉用户就看到「瞬移」。
const WANDER_DIRECTIONS: [(i16, i16); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// 随机踱步：朝当前方向走一格，撞墙/越界就轮转到下一个方向。
///
/// 之前每拍都用 `now_ms` 重新摇一个随机方向、还允许斜走，结果撞墙时每拍都
/// 换一次方向（64ms 一次），一动起来就等于在抽搐。现在方向是**状态**，
/// 只有走不过去才换，换向的那一拍也算一步耗时。
fn tick_wander(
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
fn turn_wander(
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
fn step_ms_of(world_state: &WorldState, map_id: i32, uid: i64, fallback_speed: i16) -> u64 {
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
fn tick_patrol(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
    actor: &MonsterActor,
) {
    // 还在「到角后休息」的窗口里，这一个 tick 不动。
    if now_ms < actor.stay_until_ms {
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

    // 用 A* 规划到目标角的路径，沿路径逐格走。
    // 之前是「先走 x 再走 y」的直角硬走，撞墙只能跳过整个角；
    // 现在有地形位图，直接绕开障碍，路径上每一步都保证可走。
    let mut path = actor.path.clone();
    if path.is_empty() || path.last() != Some(&target) {
        let planned = world_state
            .world
            .map(actor.map_id)
            .and_then(|map| map.find_path(POINTS::new(actor.tile_x, actor.tile_y), target));
        match planned {
            Some(found) if !found.is_empty() => path = found,
            _ => {
                // 真的到不了（被围死）：跳过这个角，休息一拍再试下一个。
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
                return;
            }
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
    } else if let Some(monster) = monster_mut(world_state, actor.map_id, actor.uid) {
        // 走不动就丢掉缓存路径，下一拍重新规划，别抱着同一格反复撞。
        monster.path.clear();
    }
}

/// 让一个实体走到相邻格并广播。移动包与玩家移动同构。
fn move_one(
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
        Err(_) => (false, Vec::new()),
    };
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
fn monster_mut(
    world_state: &mut WorldState,
    map_id: i32,
    uid: i64,
) -> Option<&mut hx2_world::MonsterState> {
    let map = world_state.world.map_mut(map_id)?;
    let thing = map.thing_mut(ThingId(uid))?;
    thing.monster.as_mut()
}

/// 把在线玩家的当前坐标整行写回库（原厂是 CRunStateSink::UnLockActor 前的存档）。
///
/// 存档语义照 actor::save 是整行覆盖，所以先 load 再改三个字段；
/// 别拿默认记录拼，否则离线角色的技能/背包会被清空。
pub(super) fn save_online_players(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    // 先把坐标抄出来，别占着世界状态去等数据库锁。
    let positions: Vec<(i32, i16, i16, i16)> = world_state
        .world
        .all_things()
        .filter(|thing| thing.class_id == hx2_world::THING_CLASS_ACTOR)
        .map(|thing| {
            // packed 字段不能取引用，逐字段复制。
            let tile_x = thing.tile.x;
            let tile_y = thing.tile.y;
            (thing.actor_dbid, thing.map_id as i16, tile_x, tile_y)
        })
        .collect();
    if positions.is_empty() {
        return;
    }

    let Ok(database) = state.database.lock() else {
        return;
    };
    let mut saved = 0;
    for (actor_dbid, map_id, tile_x, tile_y) in positions {
        let Ok(Some(mut record)) = actor::load(&database, actor_dbid) else {
            continue;
        };
        record.lCurMapID = map_id;
        record.lCurMapLocX = tile_x;
        record.lCurMapLocY = tile_y;
        if actor::save(&database, &record).is_ok() {
            saved += 1;
        }
    }
    println!("[tick {now_ms}ms] 定时存盘：{saved} 个在线角色");
}

/// 下线前把当前坐标写回数据库。
///
/// 物品是拖动时即时落库的（`persist_goods_book`），这里只补坐标 —— 不然客户端
/// 走到新位置再小退，重进会被拉回上一次存盘的位置。
pub(super) fn save_actor_position(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    actor_id: u32,
) {
    let mut position: Option<(i16, i16, i16)> = None;
    for thing in world_state.world.all_things() {
        if thing.actor_dbid == actor_id as i32 {
            position = Some((thing.map_id as i16, thing.tile.x, thing.tile.y));
            break;
        }
    }
    let Some((map_id, tile_x, tile_y)) = position else {
        return;
    };
    let Ok(database) = state.database.lock() else {
        return;
    };
    let Ok(Some(mut record)) = actor::load(&database, actor_id as i32) else {
        return;
    };
    record.lCurMapID = map_id;
    record.lCurMapLocX = tile_x;
    record.lCurMapLocY = tile_y;
    match actor::save(&database, &record) {
        Ok(()) => println!("[下线存盘] actor_id={actor_id} map={map_id} 位置=({tile_x},{tile_y})"),
        Err(error) => println!("[下线存盘] actor_id={actor_id} 失败: {error}"),
    }
}

