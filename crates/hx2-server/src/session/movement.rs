//! 移动与动作：走路/跑步/坐、移动模式、属性同步下发。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use super::*;

/// 行走模式三态（客户端按钮图标 + tooltip 的取值）。
///
/// 证据链（ThingClient.dll / WndMgr.dll，IDA 9.4 伪 C）：
/// - `sub_10051430`：`*(u32*)(obj + 0x13C) + 0xA8 = (vtable+100)(hero, 39)`，
///   然后 `sub_10050330(按钮, 那个值)`；
/// - `sub_10050330` 按值选图：0 → `Main\Buttons\Act_Walk.bmp`、
///   1 → `Act_Run.bmp`、2 → `Act_Sit.bmp`；
/// - `sub_100507F0` 按同一个值选 tooltip：0「行走模式(ctrl+z)」、
///   1「奔跑模式(ctrl+z)」、2「休息模式(ctrl+z)」。
///
/// 所以这是**三态**：走 → 跑 → 坐。不是两态，也不是参考源码
/// `Common/DThingGlobal.h` 里那个 `CREATURE_MOVESTYLE`（只有 RUN/SIT/RACE，
pub const WALK_STYLE_WALK: u8 = 0;  // 那是动作层编号，不是 UI 属性编号）。
pub const WALK_STYLE_RUN: u8 = 1;
pub const WALK_STYLE_SIT: u8 = 2;
pub(super) fn next_walk_style(current: u8) -> u8 {  // 按下 ctrl+z 后的下一档：走 → 跑 → 坐 → 走。
    match current {
        WALK_STYLE_WALK => WALK_STYLE_RUN,
        WALK_STYLE_RUN => WALK_STYLE_SIT,
        _ => WALK_STYLE_WALK,
    }
}

/// 属性 40（移速等级）的取值，客户端 clamp 0..8。
///
/// 走 3 / 跑 6 来自伪服 `movement.py` 的 `MOVEMENT_WALK_SPEED_LEVEL` /
/// `MOVEMENT_RUN_SPEED_LEVEL`，注释写的是「recovered，比旧的 2/4 快 1.5 倍」；
/// 2026-12-02 用户实测改口：跑 = 4（正常奔跑速度），走保持 3 不变。
///
/// 之前跑是 6（伪服 `movement.py` 抄来的），用户试下来太快；4 对应 306ms/格，
/// 和怪物跑步同一档，看起来最自然。走 3 对应 890ms/格。
/// 具体毫秒数见 `hx2_world::thing::SPEED_LEVEL_STEP_MS`。
pub(super) fn walk_style_speed_level(style: u8) -> i32 {  // 坐下没有移动，给 0。
    match style {
        WALK_STYLE_WALK => 3,
        WALK_STYLE_RUN => 4,
        _ => 0,
    }
}


/// 客户端点了地面：解出路径 → 移动 → 按九宫格广播。
///
/// 上行帧结构见 `hx2_proto::wire::decode_client_move`：action 之后先是 u32 附加字段，
/// 再是 u32 点数与点阵列。附加字段语义未定（疑似 tick 差值），原样回填到广播包里。
pub(super) fn handle_client_move(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    my_thing: Option<ThingId>,
    actor_id: Option<u32>,
    packet: &[u8],
    writer: &Sender<Vec<u8>>,
    published: &mut std::collections::HashSet<i64>,
) -> io::Result<()> {
    let Some(thing_id) = my_thing else {
        println!("[{peer}]   移动包在进图之前到达，丢弃");
        return Ok(());
    };
    let (field, path) = match hx2_proto::wire::decode_client_move(
        &packet[CLIENT_THING_ACTION_OFFSET + 2..],
    ) {
        Ok(decoded) => decoded,
        Err(error) => {
            println!("[{peer}]   移动包解析失败: {error:?}");
            return Ok(());
        }
    };

    // 临时诊断：把前 80 个移动包的原始字节打出来，用来确认客户端上报的坐标域。
    // 服务端会跑到 (374,255)，但北郡一 mapinfor 只声明 251x380 —— 要么客户端用
    // 另一套坐标单位（半格 / 等轴测域），要么解析偏移不对，只有原始字节能定性。
    {
        static MOVE_LOG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let seen = MOVE_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if seen < 80 {
            let first = path.first().map(|point| {
                let (x, y) = (point.x, point.y);
                (x, y)
            });
            let last = path.last().map(|point| {
                let (x, y) = (point.x, point.y);
                (x, y)
            });
            println!(
                "[{peer}]   移动原始 {} 字节 field={field} 点数={} 首={first:?} 末={last:?} : {}",
                packet.len(),
                path.len(),
                hex_preview(&packet, 40)
            );
        }
    }

    // 世界循环独占世界状态，算路径与算收件人都在这里做；
    // 广播投递走每连接的写队列，慢连接不会卡住世界。
    let outcome = {
        match world_state.world.move_along(thing_id, &path) {
            Ok(outcome) => outcome,
            Err(error) => {
                println!("[{peer}]   移动失败: {error:?}");
                return Ok(());
            }
        }
    };

    let (to_x, to_y) = (outcome.moved_to.x, outcome.moved_to.y);
    let mut delivered = 0;
    for broadcast in &outcome.broadcasts {
        let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
        delivered += state.registry.send_many(&recipients, &broadcast.packet);
    }
    println!(
        "[{peer}]   移动 field={field} 点数={} 到=({to_x},{to_y}) 广播给 {delivered} 人",
        path.len()
    );

    // 坐下时点地图：客户端自己站起来跑了，但它只发移动包、不发上行 0x102C，
    // 所以服务端得自己把状态改回「跑」并重发 39/0x102C，否则 UI 停在休息图标上。
    if stand_up_if_sitting(state, world_state, actor_id, thing_id) {
        send_move_mode(
            world_state,
            state,
            writer,
            peer,
            thing_id,
            actor_id.map(|value| value as i32),
            WALK_STYLE_RUN,
            to_x,
            to_y,
            0,
        )?;
        println!("[{peer}]   坐下时移动 → 自动切成跑（属性 39=1、0x102C=1）");
    }

    // 自动拾取已关掉（2026-11-24 用户要求）：掉落物要**走过去点它**才捡，
    // 不然玩家还没看清地上有什么就被服吞了。
    // 拾取改由客户端右键/左键点盒子时发的 0x103B 触发（见 scene.rs 的
    // ACTION_OPEN_BOX 分支），`pick_up_nearby_drop_chests` 留着给别的路径复用。

    // 走完再同步一次视野：九宫格变了，进来的人要出现、出去的人要消失。
    sync_view(world_state, peer, thing_id, published, writer)
}

/// 坐下时移动就站起来跑：把内存态和 `actor_move_mode` 都改回「跑」。
///
/// 客户端坐下后点地图会自己在本地切动作，但**不发上行 0x102C**（服务端日志里
/// 只有一个移动包），所以这个状态只能由服务端推断。返回 true 表示刚站起来，
/// 调用方负责重发属性 39 与 0x102C 让 UI 跟上。
pub(super) fn stand_up_if_sitting(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    actor_id: Option<u32>,
    thing_id: ThingId,
) -> bool {
    let stood_up = {
        match world_state.move_modes.get(&thing_id.0).copied() {
            Some(WALK_STYLE_SIT) => {
                world_state.move_modes.insert(thing_id.0, WALK_STYLE_RUN);
                true
            }
            _ => false,
        }
    };
    if !stood_up {
        return false;
    }
    if let Some(actor_id) = actor_id {
        if let Ok(database) = state.database.lock() {
            let _ = database.connection().execute(
                "INSERT INTO actor_move_mode (actor_id, mode) VALUES (?1, ?2)
                 ON CONFLICT(actor_id) DO UPDATE SET mode = excluded.mode",
                [actor_id as i64, WALK_STYLE_RUN as i64],
            );
        }
    }
    true
}

pub(super) fn pk_mode_name(mode: u8) -> &'static str {  // PK 模式的六个档位名（客户端 `WndMgr!sub_100506E0` 的 tooltip 原文）。
    match mode {
        0 => "练级",
        1 => "善恶PK",
        2 => "氏族PK",
        3 => "团队PK",
        4 => "普通PK",
        5 => "阵营PK",
        _ => "未知",
    }
}

/// 把客户端上报的 80 字节 UI 设置原样落库。
///
/// 服务端不解析内容（前 70 字节是快捷栏，后 10 字节是九个显示开关 + 自动复活），
/// 只保证下次进图时把这 80 字节填回私有上下文 +0xF5。
pub(super) fn save_ui_settings(state: &Arc<AppState>, actor_id: u32, payload: &[u8]) {
    if payload.len() != UI_SETTINGS_BODY_LEN {
        return;
    }
    if let Ok(database) = state.database.lock() {
        let _ = database.connection().execute(
            "INSERT INTO actor_ui_settings (actor_id, payload) VALUES (?1, ?2)
             ON CONFLICT(actor_id) DO UPDATE SET payload = excluded.payload",
            (actor_id as i64, payload),
        );
    }
}

/// 读上次存的 UI 设置。没存过（或长度不对）时返回全 0 —— 客户端
/// `sub_1007BBC0` 见到第 0 字节为 0 就直接跳过，等价于「保持默认」，是安全的。
pub(super) fn load_ui_settings(state: &Arc<AppState>, actor_id: u32) -> [u8; UI_SETTINGS_BODY_LEN] {
    let mut settings = [0u8; UI_SETTINGS_BODY_LEN];
    let Ok(database) = state.database.lock() else {
        return settings;
    };
    let stored: Option<Vec<u8>> = database
        .connection()
        .query_row(
            "SELECT payload FROM actor_ui_settings WHERE actor_id = ?1",
            [actor_id as i64],
            |row| row.get(0),
        )
        .ok();
    if let Some(bytes) = stored {
        if bytes.len() == UI_SETTINGS_BODY_LEN {
            settings.copy_from_slice(&bytes);
        }
    }
    settings
}

/// 下发一次移动模式：`(5,5)` 动作头（**14 字节，带 8 字节 uid**）+ `u32 mode`，
/// 再补 selector 39（模式）与 40（移速等级）。
///
/// 之前这里直接拼 `[root][main][0x102C][u32]` 一共 10 字节，漏了 8 字节 uid，
/// 客户端按 `SC_THING_ACTION_HEAD` 解析时会把 `0x102C` 当成 uid 低半、把 mode 当成
/// uid 高半，`m_wKeySub` 读到越界字节 —— 动作被丢掉，所以「点了很多次没反应」，
/// 偶尔撞上别的动作号还会在角色身上放一次升级特效。上行只有 6 字节是因为客户端
/// 发「自己按了切换键」时省略 uid（`CLIENT_THING_ACTION_OFFSET = 4`），下行不能省。
///
/// selector 39/40 走 `0x0F` 单属性同步（13 字节），移速等级沿用伪服
/// `movement.py` 的 run=6 / walk=3（客户端 clamp 0..8）。
/// 位置与朝向由调用方传入；世界状态也由调用方借进来往下转交，函数自己不取。
///
/// 2026-11-20 教训：以前它内部会再抢一次世界锁，进图路径持锁调用时直接自锁死，
/// 客户端卡在 0x1047 之后再也收不到主角包（表现为「人物动不了」）。
/// 下发一条退出倒计时消息（0x102A 下行，body 8 字节 `[u32 动作][u32 毫秒]`）。
///
/// 客户端 `WndMgr!sub_10074D80` 开头就是 `if (n8 != 8) return;`，长度不对整包丢弃；
/// 动作码语义见 [`LOGOUT_COUNTDOWN_ACTION`] 的注释。动作 3 发下去客户端会自己退出进程，
/// 所以服务端发完这条之后只需要兜底关 socket，不能提前关。
pub(super) fn send_logout_countdown(
    writer: &Sender<Vec<u8>>,
    thing_id: ThingId,
    action: u32,
    milliseconds: u32,
) -> io::Result<()> {
    // 2026-11-23 第二轮定案：回 (5, 5) 动作包，动作号 0x102A（=4138）。
    //
    // 为什么撤掉 (5,12)：主表的实机读取（ReadProcessMemory 读客户端
    // CSceneClientLinkSink 的 main 表）显示 main=12 上挂的唯一接收器是
    // CLogoutCountDownWnd 的**广播消息**基类 vtable 0x100BA02C，槽 0 =
    // sub_1004E5D0，它只认 body 前 2 字节 == 1，然后转 CWeatherManager::Start
    // —— 那是天气/环境广播通道，拿它发倒计时会把动作码喂给天气管理器。
    //
    // 真正管倒计时的是 CReSelectActorProcess::OnReceived（sub_10070230）：
    // 它开头 `if (n8 != 8) return;`，正文 `[u32 动作][u32 毫秒]`，
    // 动作 1 = 刷「您将在 %d 秒后退出游戏」、2 = 「正在保存人物数据」、3 = 退出。
    // 它注册在消息总线 (4138, 3) 上（sub_1006FFA0 / sub_10075270，在用户点
    // 确认框「是」之后才注册），而总线消息由 (5,5) 动作包 4138 派发而来 ——
    // 4138 既是上行 0x102A 的动作号，也是下行这条 8 字节正文的动作号。
    //
    // 所以整包 = encode_thing_action(uid, 0x102A, [动作 u32][毫秒 u32])。
    let mut payload = [0u8; 8];
    payload[0..4].copy_from_slice(&action.to_le_bytes());
    payload[4..8].copy_from_slice(&milliseconds.to_le_bytes());
    let mut packet = vec![0u8; 16 + payload.len()];
    let written = hx2_proto::wire::encode_thing_action(thing_id.0, ACTION_PLAYER_LOGOUT, &payload, &mut packet)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
    packet.truncate(written);
    send_via(writer, &packet)
}


pub(super) fn send_move_mode(
    world_state: &mut WorldState,
    state: &Arc<AppState>,
    writer: &Sender<Vec<u8>>,
    peer: &str,
    thing_id: ThingId,
    actor_id: Option<i32>,
    mode: u8,
    tile_x: i16,
    tile_y: i16,
    direction: u8,
) -> io::Result<()> {
    // ① 先把属性 39 改掉。
    //
    // 为什么必须重发整包（实际走 (5,2) 主角现场，body 与 (5,1) 私有上下文完全一样，
    // 只差 m_wKeyMain），而不是一条小的属性同步：
    // 客户端 `CHero::OnSetPrivateContext`（`ThingClient!sub_10012F60`）只认
    // `n329 == 329`，长度不对就打
    // `CHero::OnSetPrivateContext Failed! [nLen != sizeof(SACTOR_PROPERTY_PRIVATE)]`
    // 然后整包丢掉 —— 这就是以前「发 73 字节公共现场也没反应」的原因。
    // 数据区 +0x31 落在 `this+0x41`，正是属性 39 的存储。
    let _ = direction;
    send_hero_context(
        writer,
        peer,
        thing_id.0 as u32,
        state,
        world_state,
        Some(mode),
        Some((tile_x.max(0) as u16, tile_y.max(0) as u16)),
        false,
    )?;

    // 下行 0x102C 必须走完整 14 字节动作头：
    //   `[u16 5][u16 5][u32 uid_low][u32 uid_high][u16 0x102C] + [u32 mode]`。
    // 实测（客户端 Log/trace.txt）：只发 10 字节 `[u16 5][u16 5][u16 0x102C][u32 mode]`
    // 会让客户端打 `Error : CMainActionDataReceiver::OnReceived() : buffer size error!`
    // 并整包丢弃 —— 动作头是定长 14 字节，uid 不能省。
    // （此前「多出的 8 字节 uid 被当成 payload」的推断是错的，已用 trace 推翻。）
    // 0x102C 的 nMoveStyle 是动作层编号，走/跑同档，只有坐换动作。
    // payload 必须精确 4 字节（一个 int 动作码）。
    // 开头就是 `if (a2 == 0 || a3 == 0 || n4 != 4) return 0;` —— 长度不是 4 直接丢弃。
    // 之前照抄参考源码 `SrcClient/ThingClient/CreatureActionCSC.cpp:294` 的
    // `sizeof(int) + sizeof(POINTS) + sizeof(char)` = 9 字节，是 2009 年的格式，
    // 被客户端整包丢掉，表现就是「点了没反应」。
    //
    // 这 4 字节的值就是属性 39 的同一套编号（0 走 / 1 跑 / 2 坐），不是参考源码那套
    // `CREATURE_MOVESTYLE`（RUN=0 / SIT=1 / RACE=2）。实测（2026-11-21，用户 m07357）：
    // 发 1 人物跑起来、发 0 人物走 —— 两套编号混用就会错位。
    let payload = (mode as i32).to_le_bytes();
    let mut packet = [0u8; 32];
    let written = hx2_proto::wire::encode_thing_action(
        thing_id.0,
        hx2_proto::wire::ACTION_MOVE_MODE,
        &payload,
        &mut packet,
    )
    .map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("移动模式包编码失败: {error:?}"),
        )
    })?;
    send_via(writer, &packet[..written])?;

    // UI 图标与 tooltip 都读客户端属性 39，必须走 root=0x0F 的 SC_SyncProp。
    //
    // 实证（ThingClient.dll / WndMgr.dll，IDA 9.4）：
    // - `sub_10051430`：`*(u32*)(obj+0x13C) + 0xA8 = (vtable+100)(hero, 39)`，
    //   紧接着 `sub_10050330(按钮, 该值)`；
    // - `sub_10050330` 0/1/2 → Act_Walk / Act_Run / Act_Sit 三张图；
    // - `sub_100507F0` 同一个值 0/1/2 → 行走/奔跑/休息 三种 tooltip；
    // - 39 在 `CHero::SetPropNum` 的 switch 里写 `this+0x41`，40 写 `this+0x45`。
    //
    // 历史教训（2026-11-20 两次实测都没反应）：
    // ① 一度按参考源码 `Common/DCreatureProp.h` 的 `enPROP_Walk_Style = 6` 改发 6，
    //    那是原厂 2009 的枚举；version.1 的 6 是职业字段（写 this+0x2D），发 6 等于改职业。
    // ② 也试过 0x1030 —— 那会在角色身上放一次升级特效，不是行走模式。
    // ③ 这里原来还有两条 `SC_SyncProp(39/40)`，已删除：
    //    root 0x0F 在 version.1 客户端没有接收器（见 send_walk_style_public 的注释），
    //    发了也进不了属性表。属性 39 已经在 ① 里通过 nWalkStyle 写进去了。
    //
    //    40（移速等级）没有公共现场的对应字段，客户端读它只为算内部时钟；
    //    真正决定「一格走多久」的是 nMoveSpeed，已随 ① 一起下发。
    // 服务端实体的走跑模式也要跟着改：`actor_step_ms()` 按它选走表还是跑表。
    // 以前这行是 `let _ = walk_style_speed_level(mode);` —— 算完就扔，
    // 服务端插值一直按旧档走（890ms/格），客户端已经切到跑动作组（209ms/格），
    // 两边节奏对不上，表现就是「客户端到了、服务端还在走」。
    let _ = walk_style_speed_level(mode);
    if let Err(error) = world_state.world.set_walk_style(thing_id, mode) {
        println!("[{peer}]   切走跑模式时更新实体失败: {error:?}");
    }
    // 移速档位也要跟着走/跑同步：实体初始化是 speed_level=3（走档），
    // 切到跑时如果只改 walk_style，查表会走 HERO_RUN_STEP_MS[3] = 312ms，
    // 而客户端收到属性 40=4、按 4 播动画（234ms）—— 服务端每格慢 78ms，
    // 19 格累积成用户看到的 1.2s gap（2026-12-09 实测）。
    // 默认档位就是走 3 / 跑 4，和 walk_style_speed_level 一致；
    // GM 面板手动设的其他档位会在下次切走跑时被重置，这是调试期的取舍。
    let level = walk_style_speed_level(mode).clamp(0, 8) as u8;
    if let Err(error) = world_state.world.set_speed_level(thing_id, level) {
        println!("[{peer}]   切走跑模式时同步移速档位失败: {error:?}");
    }
    // 内存态也要跟着改：`handle_move_mode` 用 `move_modes` 判断「当前档位」，
    // 但登录恢复走的是本函数（只更新实体、不写这张表），于是第一次点按钮时
    // `move_modes` 还是缺省的「走」，算出来的下一档正好等于客户端已经在的档位 ——
    // 表现就是「第一次点没反应，第二次才切」。2026-12-08 用户实测复现。
    world_state.move_modes.insert(thing_id.0, mode);

    // ★ 移速等级（属性 40）必须随档位一起下发，而且必须走 0x1035。
    //
    // 2026-12-04 实测（运行时读 CCreatureView+0x853C）：切到「跑」之后客户端这一格
    // 仍然是 3（走路档），因为以前这条函数只发属性 39 / 0x102C，40 一次都没发过。
    // 结果客户端播跑的动作组、却用走路的每帧时长。
    //
    // 通道选 0x1035 而不是 root 0x0F 的 SC_SyncProp：后者只写属性值，
    // 客户端不重算动画帧（2026-12-03 实测连发 40=8 / 40=4 走动速度不变）；
    // 前者伪 C 里明写 `v4 = GetPropNum(40); sub_10019F20(&v4);`，会重建动画节奏。
    if let Some(actor_id) = actor_id {
        let level = walk_style_speed_level(mode).max(0) as u32;
        if let Err(error) = send_brush_prop(writer, actor_id, 40, level) {
            println!("[{peer}]   下发移速等级(40={level})失败: {error:?}");
        } else {
            println!("[{peer}]   移速等级 → 40={level}");
        }
    }
    Ok(())
}

/// 下发一个 `SC_SyncProp`（root=0x0F，整包 13 字节）。
///
/// `Common/DMsgFormat.h:975`：`chType`(1) + `nCtrID`(4) + `byNum`(1) + `byPropID`(1) + `nValue`(4)，
/// `#pragma pack(1)` 所以没有对齐填充。`chType` 0 = 玩家、1 = 怪物/NPC。
pub fn send_sync_prop(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    prop_id: u8,
    value: i32,
) -> io::Result<()> {
    let mut packet = Vec::with_capacity(13);
    packet.extend_from_slice(&CMD_ROOT_SYNC_PROP.to_le_bytes());
    packet.push(0u8);
    packet.extend_from_slice(&actor_id.to_le_bytes());
    packet.push(1u8);
    packet.push(prop_id);
    packet.extend_from_slice(&value.to_le_bytes());
    send_via(writer, &packet)
}

/// 动作号：属性刷新（下行 THING 动作 0x1035）。
///
/// 客户端 `CreatureActionCSCManager::Create`（`ThingClient!0x10017C80`）注册的第 12 项，
/// 动作号 4149 = 0x1035，执行函数 `ThingClient!0x10017720`，RTTI 名
/// `.?AVCCreatureAction_Creature_OpenBox_CSC@@`（类名叫 OpenBox，但实参语义是属性刷新）。
///
/// body 解析（伪 C 实证）：
/// ```c
/// n3 = *v19++;                              // body[0..4] = 类型
/// if (n3 == 1) { propId = *v19++; value = *v19;
///                SetPropNum(propId, value); }   // 单属性 → 12 字节
/// …
/// v4 = GetPropNum(40);  sub_10019F20(&v4);  // ★ 按当前移速等级重算动画帧
/// ```
///
/// **这条是动态改移速表现唯一验证过的候选**：root 0x0F 的 `SC_SyncProp` 只写属性值、
/// 不重算动画（2026-12-03 实测连发 40=8 / 40=4，客户端走动速度不变）。
pub const ACTION_BRUSH_PROP: u16 = 0x1035;

/// 下发「属性刷新」动作：`[u32 1][u32 propId][u32 value]`。
///
/// 动作头的 uid 是**要刷新的那个实体**（玩家自己 = actor_id）。
pub fn send_brush_prop(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    prop_id: u32,
    value: u32,
) -> io::Result<()> {
    let mut body = Vec::with_capacity(12);
    body.extend_from_slice(&1u32.to_le_bytes());
    body.extend_from_slice(&prop_id.to_le_bytes());
    body.extend_from_slice(&value.to_le_bytes());
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let len = hx2_proto::wire::encode_thing_action(
        i64::from(actor_id),
        ACTION_BRUSH_PROP,
        &body,
        &mut packet,
    )
    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?;
    packet.truncate(len);
    send_via(writer, &packet)
}

/// 客户端按了移动模式切换键：在跑/走之间轮换，回下行 0x102C + u32 mode。
///
/// 上行是空体（6 字节），新状态必须由服务端回包才生效 —— 这就是「点了很多次都没反应」
/// 的原因：之前服务端压根没处理这个动作，客户端发完就一直等。
///
/// 顺带按模式刷新 selector 39（移动模式）与 40（移速等级）：伪服
/// `movement.py` 的 run=6 / walk=3（客户端 clamp 0..8），坐姿沿用走路档。
pub(super) fn handle_move_mode(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    my_thing: Option<ThingId>,
    actor_id: Option<u32>,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(thing_id) = my_thing else {
        println!("[{peer}]   切换移动模式在进图之前到达，丢弃");
        return Ok(());
    };
    let mode = {
        // 三态轮换：走(0) → 跑(1) → 坐(2) → 走。
        //
        // 依据 ThingClient.dll / WndMgr.dll 实证（见 WALK_STYLE_* 的注释）：
        // 按钮图标和 tooltip 都按属性 39 的值 0/1/2 分别对应 Act_Walk/Act_Run/Act_Sit。
        // 没记录过就按「走」起步 —— 客户端收到 (5,1) 后默认就是走。
        let current = world_state
            .move_modes
            .get(&thing_id.0)
            .copied()
            .unwrap_or(WALK_STYLE_WALK);
        let next = next_walk_style(current);
        world_state.move_modes.insert(thing_id.0, next);
        next
    };

    // 落库：换客户端/重启服务端后 enter_world 会把它读回来。
    if let Some(actor_id) = actor_id {
        if let Ok(database) = state.database.lock() {
            let _ = database.connection().execute(
                "INSERT INTO actor_move_mode (actor_id, mode) VALUES (?1, ?2)
                 ON CONFLICT(actor_id) DO UPDATE SET mode = excluded.mode",
                [actor_id as i64, mode as i64],
            );
        }
    }

    // 取一次实时位置再下发；send_move_mode 自己不碰世界状态。
    let (tile_x, tile_y, direction) = {
        // 先把迭代器结果落成值：块尾表达式里的临时迭代器比 guard 活得久，
        // 直接当返回值会报 E0597（borrowed value does not live long enough）。
        let found = match world_state.world.all_things().find(|thing| thing.id == thing_id) {
            Some(thing) => (thing.tile.x, thing.tile.y, thing.snapshot.nDir),
            None => (0i16, 0i16, 0u8),
        };
        found
    };
    send_move_mode(
        world_state,
        state,
        writer,
        peer,
        thing_id,
        actor_id.map(|value| value as i32),
        mode,
        tile_x,
        tile_y,
        direction,
    )?;
    println!(
        "[{peer}]   切换移动模式 → {}（属性 39={mode}、0x102C nMoveStyle={}）",
        match mode {
            WALK_STYLE_WALK => "走",
            WALK_STYLE_RUN => "跑",
            _ => "坐",
        },
        if mode == WALK_STYLE_SIT { 1 } else { 0 }
    );
    Ok(())
}

