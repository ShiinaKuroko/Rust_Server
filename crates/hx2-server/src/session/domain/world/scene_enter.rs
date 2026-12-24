//! 进图与离图：把角色放进世界、清场、下发主角私有上下文（含 329 字节 UI 设置）。

use crate::session::session_endpoint;
use hx2_proto::thing::HeroPrivateContext;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, DebugOverride, POINTS, SessionState, Thing, ThingId, WorldState, actor};
use crate::session::infra::send_via;
use crate::session::domain::actor::panel::{compute_hero_panel_ex, status_panel_state};
use crate::session::domain::world::movement::WALK_STYLE_RUN;
use crate::session::domain::world::movement::WALK_STYLE_SIT;
use crate::session::domain::world::movement::WALK_STYLE_WALK;
use crate::session::domain::world::movement::load_ui_settings;
use crate::session::domain::world::movement::send_move_mode;
use crate::session::domain::world::movement::walk_style_speed_level;
use crate::session::domain::world::scene::{maybe_send_mounted_monster_stand, public_packet_uid};
use crate::session::domain::monster::spawn_map_things;
use crate::session::domain::item::{send_container_contents, send_clean_show, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};

/// 把角色放进世界：地图不存在就先按 mapinfor 的尺寸建一张。
///
/// 客户端断线时再 leave —— 这样九宫格索引里不会留下幽灵实体。
pub(crate) fn enter_world(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
    published: &mut std::collections::HashSet<i64>,
) -> io::Result<Option<ThingId>> {
    let record = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        actor::load(&database, actor_id as i32)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
    };
    let Some(record) = record else {
        println!("[{peer}]   进世界失败：库里没有 actor_id={actor_id}");
        return Ok(None);
    };

    let map_id = record.lCurMapID as i32;
    let tile = POINTS::new(record.lCurMapLocX, record.lCurMapLocY);
    let name_end = record
        .szName
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(record.szName.len());
    let name = record.szName[..name_end].to_vec();

    // 地图第一次被打开时按刷怪表放怪。必须在玩家进世界之前，
    // 这样怪已经在九宫格里，会作为 visible 随进图一起下发。
    //
    // 「建图 → 记 spawned_maps → 刷怪 → 进世界」必须在同一个临界区里做完：
    // 拆成两次加锁会出现「A 已登记要刷、B 抢先建成并进图、怪还没放」的窗口，
    // B 的 visible 里就是空的（2026-11-22 审查 P1-1）。
    let needs_spawn = world_state.spawned_maps.insert(map_id);
    if world_state.world.map(map_id).is_none() {
        // mapsizetile 是等轴测矩阵的「列数 x 行数」，不是地形格域的上限：
        // 客户端把地形格 (x,y) 画到 ((x+y-yOff)*32, (x-y+yOff)*16)，因此地形格可以
        // 走到 cols+rows-1（北郡一：251+380-1=630）。以前直接拿 251x380 建图，
        // 结果北郡一 Thing x>250 的怪和刷怪点全被九宫格判越界丢掉。
        let (cols, rows) = state
            .config
            .map_infor
            .get(map_id)
            .map(|entry| entry.size_tiles)
            .unwrap_or((256, 256));
        let span = cols.saturating_add(rows).saturating_sub(1).max(256);
        let _ = world_state.world.create_map(map_id, span, span);
        // 地形阻挡位图：server/data/Map/<map_id>.bin，由 tools/gm/mapdec.py 从客户端
        // Data/map/*.map 解出 CTile 标志后预生成（头 8 字节是 span,span，后面每格 1 字节）。
        // 没有这个文件时地图照旧建，is_walkable 一律返回 true（旧行为）。
        if let Some(map) = world_state.world.map_mut(map_id) {
            let map_path = state.map_dir.join(format!("{map_id}.bin"));
            match std::fs::read(&map_path) {
                Ok(bytes) if bytes.len() >= 8 => {
                    let width = i32::from_le_bytes(bytes[0..4].try_into().unwrap());
                    let height = i32::from_le_bytes(bytes[4..8].try_into().unwrap());
                    let loaded = map.set_blocks(width, height, bytes[8..].to_vec());
                    println!("[{peer}]   地形阻挡 map_id={map_id} {width}x{height} 载入={loaded}");
                }
                Ok(bytes) => println!("[{peer}]   地形阻挡 map_id={map_id} 文件太短 {}", bytes.len()),
                Err(_) => println!("[{peer}]   地形阻挡 map_id={map_id} 无文件，按全图可走"),
            }
        }
        println!("[{peer}]   建地图 map_id={map_id} 矩阵={cols}x{rows} 地形格域=0..{span}");
    }

    if needs_spawn {
        let (monsters, npcs) = spawn_map_things(&mut world_state.world, &state.config, map_id);
        println!("[{peer}]   刷图 map_id={map_id} 放了 {monsters} 只怪、{npcs} 个 NPC");
    }

    let thing_id = ThingId(actor_id as i64);
    let thing = Thing::actor(thing_id, actor_id as i32, map_id, tile, &name);
    let thing_dir = thing.snapshot.nDir;
    let outcome = match world_state.world.enter(thing) {
        Ok(outcome) => outcome,
        Err(error) => {
            println!("[{peer}]   进世界失败: {error:?}");
            return Ok(None);
        }
    };
    // 世界状态由世界循环线程独占持有，这里没有锁要放：
    // 以前 send_move_mode 会自己再抢一次世界锁，std::sync::Mutex 不可重入，
    // 进图就自锁、客户端卡在 0x1047 之后（2026-11-22 去锁后该隐患消失）。

    // 注册必须在「广播自己出现」之前：否则同一瞬间进来的另一个人收不到我。
    state.registry.register(thing_id.0, writer.clone());

    // 0) 先把自己的 (5,1) 主角私有上下文发下去。
    //    客户端拿到它才建出主角；在这之前收到任何 Thing 包都会崩在 ThingClient。
    send_hero_context(writer, peer, actor_id, state, world_state, None, None, true)?;

    // 1.5) 容器内容。必须排在这里：客户端读图（0x1047）之前还没建 CContainer 系统，
    //      那时发 (5,7,4) 会被整包丢弃，表现就是打开装备栏/背包全是空格子。
    //      伪服 send_container_sync_response 的注释也写明要「post-world-ready」。
    send_container_contents(state, peer, actor_id as i32, CONTAINER_EQUIPMENT, writer)?;
    send_container_contents(state, peer, actor_id as i32, CONTAINER_INVENTORY, writer)?;

    // 1.6) (5,1) 会把客户端的移动模式重置成「走」，紧接着补一条 (5,2) + 0x102C 把它设回玩家上次选的模式。
    //      伪服 hx2_movement_mode_hotfix.py 的注释就是这么说的：模式必须在主角刷新之后应用。
    //      模式存在 actor_move_mode 表里，所以重启客户端 / 重启服务端都还在。
    let saved_move_mode = {
        let database = state.database.lock().ok();
        database
            .and_then(|database| {
                hx2_db::session_tables::load_move_mode(database.connection(), actor_id as i64)
            })
            // 三态：0 走 / 1 跑 / 2 坐，库里的值原样恢复；越界值回落到「走」。
            .map(|mode| match mode {
                1 => WALK_STYLE_RUN,
                2 => WALK_STYLE_SIT,
                _ => WALK_STYLE_WALK,
            })
            .unwrap_or(WALK_STYLE_WALK)
    };
    send_move_mode(
        world_state,
        state,
        writer,
        peer,
        thing_id,
        Some(actor_id as i32),
        saved_move_mode,
        tile.x,
        tile.y,
        thing_dir,
    )?;

    // 1.65) 装备外观快照（CLEAN_SHOW 0x1067）。
    //       顺序铁律：槽确认 → 属性/现场刷新（含 send_move_mode 的 (5,2)）→ CLEAN_SHOW。
    //       排在 send_move_mode 之后，避免 (5,2) 里的发型/UI 设置把刚挂上的头部装备顶回默认头发。
    //       空装备也要发 16 个零行，否则客户端保留上一帧的外观槽。
    send_clean_show(state, peer, actor_id as i32, thing_id.0, writer)?;

    // 1.68) 已学技能全表（0x1007，520 字节）：点亮客户端 K 键技能栏并恢复已学技能等级。
    crate::session::domain::skill::send_skill_table(state, peer, actor_id as i32, thing_id.0, writer)?;

    // 1.69) 20 格阵营好感度表（0x103F sub=2）：填充客户端 PKClient Part[13]+0x0C，
    //       否则怪物阵营 0 好感度停在默认值 0（>= -50），全部被判定为不可攻击黄圈。
    send_camp_relations(peer, writer, thing_id.0)?;

    // 1.70) 神魔修验同步（已入道时补推 0x106F 点亮独立修验经验条与第三快捷栏）。
    let (shenmo_rec, actor_name_gbk) = state
        .database
        .lock()
        .ok()
        .map(|db| {
            let sm = hx2_db::shenmo::load(&db, actor_id as i32).unwrap_or_default();
            let name = hx2_db::actor::load(&db, actor_id as i32)
                .ok()
                .flatten()
                .map(|r| {
                    let end = r.szName.iter().position(|&b| b == 0).unwrap_or(r.szName.len());
                    r.szName[..end].to_vec()
                })
                .unwrap_or_default();
            (sm, name)
        })
        .unwrap_or_default();
    if shenmo_rec.side > 0 {
        let _ = crate::session::domain::shenmo::send_train_sync(actor_id as i32, &shenmo_rec, writer);
    }

    // 1.71) 进图回放离线私聊留言与进行中任务大地图标点。
    let _ = crate::session::domain::chat::replay_offline_inbox(
        state,
        actor_id as i32,
        &actor_name_gbk,
        writer,
    );
    crate::session::domain::task::sync_active_waypoints(state, actor_id as i32, writer);

    // 1) 周围已有的人发给我 —— 他们出现在我屏幕上
    for packet in &outcome.visible {
        let uid = public_packet_uid(packet);
        if let Some(uid) = uid {
            published.insert(uid);
        }
        send_via(writer, packet)?;
        if let Some(uid) = uid {
            maybe_send_mounted_monster_stand(world_state, Some(map_id), uid, writer)?;
        }
    }
    // 2) 我出现发给周围的人
    let mut announced = 0;
    for broadcast in &outcome.announce {
        let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
        announced += state.registry.send_many(&recipients, &broadcast.packet);
    }

    // packed 结构体的字段不能取引用（E0793），先复制出来再打印。
    let (tile_x, tile_y) = (tile.x, tile.y);
    println!(
        "[{peer}]   进世界 map_id={map_id} 坐标=({tile_x},{tile_y}) 周围可见={} 个实体，通知了 {} 人",
        outcome.visible.len(),
        announced
    );
    Ok(Some(thing_id))
}

/// 离开世界。断线路径必须走到这里，否则九宫格里会留一个看不见的实体。
pub(crate) fn leave_world(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    my_thing: Option<ThingId>,
) {
    let Some(thing_id) = my_thing else {
        return;
    };
    // 先摘通道：接下来这条连接不会再收任何广播。
    state.registry.unregister(thing_id.0);

    // 世界锁只罩「从九宫格摘掉 + 算收件人」，投递在锁外做。
    let broadcasts = {
        match world_state.world.leave(thing_id) {
            Ok(broadcasts) => {
                world_state.actors.remove(&thing_id.0);
                crate::session::domain::actor::panel::clear_panel_debug_cache(thing_id.0 as i32);
                broadcasts
            }
            Err(error) => {
                println!("[{peer}]   离开世界失败: {error:?}");
                return;
            }
        }
    };

    // 0x1002 销毁包：不发的话别人屏幕上会留一个不动的影子。
    let mut delivered = 0;
    for broadcast in &broadcasts {
        let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
        delivered += state.registry.send_many(&recipients, &broadcast.packet);
    }
    println!(
        "[{peer}]   离开世界，通知了 {delivered} 人，在线剩 {} 人",
        state.registry.online_count()
    );
}

/// 重发主角私有上下文（(5,1)）：GM 改等级/装备/移速后，让客户端重画面板与模型。
///
/// 四处 GM 入口（改血量上限、刷新英雄、改移速、重建模型）原本各抄一遍
/// 「找连接 → 取实时坐标 → 取行走模式 → send_hero_context」，收敛到这里。
///
/// **只重发 (5,1) 私有上下文，绝不发 0x1002 销毁包**：主角不是 ThingTable 里的
/// 普通实体，销毁会触发「释放容器 → CActor::OnSetPrivateContext Failed →
/// CreateThing Failed」，客户端把主角拆掉后重建不回来（2026-12-02 实测人物直接消失）。
pub(crate) fn resend_hero_context(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    sessions: &HashMap<u64, SessionState>,
    actor_id: i32,
    reset_runtime: bool,
) -> io::Result<()> {
    let Some((peer, writer)) = session_endpoint(sessions, actor_id)
    else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "actor 不在线"));
    };
    let tile = world_state
        .world
        .all_things()
        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
        .map(|thing| (thing.tile.x.max(0) as u16, thing.tile.y.max(0) as u16));
    let walk_style = world_state
        .runtime.move_modes
        .get(&i64::from(actor_id))
        .copied()
        .unwrap_or(WALK_STYLE_WALK);
    send_hero_context(
        &writer,
        &peer,
        actor_id as u32,
        state,
        world_state,
        Some(walk_style),
        tile,
        reset_runtime,
    )
}

/// 发 (5,1) 主角私有信息。客户端读完地图后靠这个包把主角建出来
/// （trace.txt：载入地图耗时 156 → 开始创建主角!）。
pub(crate) fn send_hero_context(
    writer: &Sender<Vec<u8>>,
    peer: &str,
    actor_id: u32,
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    walk_style: Option<u8>,
    // 世界里的实时坐标。切行走模式时必须是它，不能用库里的 —— 库里是上次存盘的旧位置，
    // 用了会把站着别处的玩家一把拽回老地方。
    position: Option<(u16, u16)>,
    // 是否按面板满值重建运行时状态：进图为 true，切行走模式的重发为 false。
    reset_runtime: bool,
) -> io::Result<()> {
    let active_statuses = world_state
        .status
        .lists
        .get(&i64::from(actor_id))
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let (buff, shapeshift) = status_panel_state(active_statuses);
    let shenmo_transformed = crate::session::domain::shenmo::is_transformed(active_statuses);
    let log_tag = if walk_style.is_none() { "进图" } else { "刷新" };
    let Some(computed) = compute_hero_panel_ex(
        state,
        i64::from(actor_id),
        buff,
        shapeshift,
        shenmo_transformed,
        log_tag,
    ) else {
        println!("[{peer}]   MAC 里的 actor_id={actor_id} 在库里没有，跳过主角下发");
        return Ok(());
    };
    let record = computed.record;
    let panel = computed.player.panel;
    let level = computed.player.level;
    let five_slots = computed.five_slots;
    let shenmo = computed.shenmo;

    let name_end = record
        .szName
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(record.szName.len());

    let hp_max = panel.hp_max.round().max(1.0) as u32;
    let mp_max = panel.mp_max.round().max(1.0) as u32;
    // 常驻 HUD 只画 24 槽中的 14 格：0~3 物攻/法攻，12~13 物防，16~23 火/冰/电/暗防（WndMgr!sub_1002AE20）。
    let to_u32 = |value: f64| value.round().max(0.0) as u32;
    let mut slots = [hx2_proto::thing::HERO_BASE_STAT; hx2_proto::thing::ATTRIBUTE_SLOT_COUNT];
    slots[0] = to_u32(panel.attack.0);
    slots[1] = to_u32(panel.attack.1);
    slots[2] = to_u32(panel.magic_attack.0);
    slots[3] = to_u32(panel.magic_attack.1);
    slots[12] = to_u32(panel.physical_defense.0);
    slots[13] = to_u32(panel.physical_defense.1);
    slots[16] = to_u32(panel.fire_defense.0);
    slots[17] = to_u32(panel.fire_defense.1);
    slots[18] = to_u32(panel.ice_defense.0);
    slots[19] = to_u32(panel.ice_defense.1);
    slots[20] = to_u32(panel.lightning_defense.0);
    slots[21] = to_u32(panel.lightning_defense.1);
    slots[22] = to_u32(panel.dark_defense.0);
    slots[23] = to_u32(panel.dark_defense.1);
    // 血量读存档，**不自动回满**（用户 2026-11-23：「创建角色满血，读取角色的时候就读取角色
    // 最后一次的数据，下线 1 血上线还是 1 血」）。
    //
    // 新建角色走 `select.rs`，建库时写的本来就是面板满值，所以新角天然满血。
    // 这里只在两种异常下纠正：存档是 0（早期写库没写血）、存档超过当前上限（降级 / 脱装备）。
    let saved_hp = u32::from(record.lCurHP);
    let saved_mp = u32::from(record.lCurPW);
    // 重发上下文（切行走模式、穿脱装备、GM 改血）时，当前血蓝与上限**以内存运行时为准**。
    //
    // 用存档会把这期间喝药 / 挨打 / GM 扣血的结果全部冲掉 —— 2026-11-26 实测：
    // hurt 把血扣到 10051，玩家右键穿一件装备触发重发，面板立刻又按存档发成满血。
    // 上限也走运行时，GM 想把上限临时拉大做观察时才有地方落。
    let live = if reset_runtime {
        None
    } else {
        world_state
            .actors
            .get_mut(&i64::from(actor_id))
            .map(|runtime| {
                // 换装 / 学被动技能 / Buff 变更重发上下文时，同步最新血蓝上限，
                // 当前血蓝保留不变（仅在上限降低时被钳制）。
                runtime.sync_caps(hp_max as i32, mp_max as i32);
                (runtime.hp, runtime.hp_max, runtime.mp, runtime.mp_max)
            })
    };
    let (hp, hp_max, mp, mp_max) = match live {
        Some((live_hp, live_hp_max, live_mp, live_mp_max)) => (
            live_hp.max(0) as u32,
            live_hp_max.max(1) as u32,
            live_mp.max(0) as u32,
            live_mp_max.max(0) as u32,
        ),
        None => (
            if saved_hp == 0 { hp_max } else { saved_hp.min(hp_max) },
            hp_max,
            if saved_mp == 0 {
                mp_max
            } else {
                saved_mp.min(mp_max)
            },
            mp_max,
        ),
    };
    // 瞬时状态（当前血蓝、技能冷却）在内存里维护。
    //
    // `reset_runtime` 只有进图时为真。切行走模式会重发同一个私有上下文，
    // 那时**绝不能**重建：否则按一下走/跑/坐就冷却清空、血蓝回满
    // （2026-11-22 审查 P0-1，改前每次调用都无条件 insert）。
    {
        if reset_runtime {
            world_state.actors.insert(
                i64::from(actor_id),
                crate::session::domain::actor::runtime::ActorRuntime::with_current(
                    hp as i32,
                    hp_max as i32,
                    mp as i32,
                    mp_max as i32,
                ),
            );
        } else {
            world_state
                .actors
                .entry(i64::from(actor_id))
                .or_insert_with(|| {
                    crate::session::domain::actor::runtime::ActorRuntime::with_current(
                        hp as i32,
                        hp_max as i32,
                        mp as i32,
                        mp_max as i32,
                    )
                });
        }
    }
    // 只在纠正过存档值（0 血兜底 / 超上限钳制）时写回，避免每次进图都白写一次库。
    if reset_runtime && (saved_hp != hp || saved_mp != mp) {
        if let Ok(database) = state.database.lock() {
            let mut updated = record.clone();
            // 这两列在 SActorUpdate_Set 里是 u16（0..65535），钳一下再转。
            updated.lCurHP = hp.min(u32::from(u16::MAX)) as u16;
            updated.lCurPW = mp.min(u32::from(u16::MAX)) as u16;
            if let Err(error) = actor::save(&database, &updated) {
                println!("[{peer}]   满血写库失败: {error:?}");
            }
        }
    }

    // ── GM 调试覆盖 ───────────────────────────────────────────────────────
    // 面板数值本来是 `hx2_actor` 按「职业 + 等级」算的纯函数结果，改不了单个人。
    // 调试要验「某个 selector 落在面板哪一格」时，GM 命令把值写进 `AppState` 的
    // 覆盖表（内存、不写库、不参与战斗判定），这里在算完真实值之后逐项盖上。
    //
    // 2026-11-23 起不再按名字里的 "GM" 自动铺一整组探针值：GM001 这种正常试玩号
    // 也被顶成 42 级 / 1201 血，登录页 120 级进游戏变 42 级就是这么来的。
    // 要探针就显式用 gm.py 的 attr / level 打点，覆盖表里没有条目就按真实值下发。
    let mut level = level;
    let mut slots = slots;
    let mut five_slots = five_slots;
    let mut hp = hp;
    let mut hp_max = hp_max;
    let mut mp = mp;
    let mut mp_max = mp_max;
    let mut held_gold = record.lHoldMoney.max(0) as u32;
    let mut depot_money = 0u32;
    let mut experience = record.lExploitAll.max(0) as u32;

    let stored = state
        .debug_overrides
        .lock()
        .ok()
        .and_then(|table| table.get(actor_id as i32));
    let mut applied = DebugOverride::default();
    let mut has_override = false;
    if let Some(stored) = stored {
        applied.overlay(&stored);
        has_override = true;
    }
    // 移速覆盖要先取出来：下面 `let over = applied` 会把整份结构体 move 走。
    let speed_override = applied.speed_level;
    if has_override {
        println!("[{peer}]   ★ GM 调试覆盖生效：只改下发值，不写库");
        let over = applied;
        if let Some(value) = over.level {
            level = value;
        }
        if let Some(value) = over.hp {
            hp = value;
        }
        if let Some(value) = over.hp_max {
            hp_max = value;
        }
        if let Some(value) = over.mp {
            mp = value;
        }
        if let Some(value) = over.mp_max {
            mp_max = value;
        }
        if let Some(value) = over.gold {
            held_gold = value;
        }
        if let Some(value) = over.depot_money {
            depot_money = value;
        }
        if let Some(value) = over.experience {
            experience = value;
        }
        if let Some(five) = over.five {
            five_slots = [
                five[0].max(0) as u32,
                five[1].max(0) as u32,
                five[2].max(0) as u32,
                five[3].max(0) as u32,
                five[4].max(0) as u32,
            ];
        }
        for (slot, value) in over.slots {
            if let Some(entry) = slots.get_mut(usize::from(slot)) {
                *entry = value;
            }
        }
    }

    // 移速等级：行走模式决定真实值（走 3 / 跑 4 / 进图 5），GM 覆盖表可以单独盖。
    //
    // 2026-12-02：客户端 CHero::SetPropNum（ThingClient!0x10013270）case 40 写
    // this+69 = 数据区 +0x35，并 clamp 0..8；CHero::OnSetPrivateContext
    // 收完 329 字节也 clamp 同一格。所以这一格就是玩家移动动画的开关，
    // 调它等于调玩家「走一格的节奏」。
    // 移速等级优先取实体上的真实值（`Thing.speed_level`）：坐骑、药水、技能
    // 改的都是它，重发上下文时必须带出去，否则面板/动画会回退到行走模式默认值。
    let mut movement_speed_level = world_state
        .world
        .all_things()
        .find(|thing| thing.id == hx2_world::ThingId(i64::from(actor_id)))
        .map(|thing| thing.speed_level as u32)
        .unwrap_or_else(|| {
            walk_style
                .map(|style| walk_style_speed_level(style) as u32)
                .unwrap_or(3)
        });
    if let Some(level) = speed_override {
        movement_speed_level = level.min(8);
    }

    let context = HeroPrivateContext {
        name: record.szName[..name_end].to_vec(),
        x: position
            .map(|tile| tile.0)
            .unwrap_or_else(|| record.lCurMapLocX.max(0) as u16),
        y: position
            .map(|tile| tile.1)
            .unwrap_or_else(|| record.lCurMapLocY.max(0) as u16),
        sex: record.lSex as u32,
        level,
        profession: record.lCampID as u32,
        hp,
        hp_max,
        mp,
        mp_max,
        // 数据区 +0x31 → `this+0x41`，正是 `CHero::SetPropNum` case 39 写的那一格；
        // +0x35 → `this+0x45` 是属性 40（移速等级，客户端 clamp 0..8）。
        movement_mode: walk_style.unwrap_or(WALK_STYLE_WALK) as u32,
        movement_speed_level,
        user_id: record.lUserID as u32,
        actor_id: record.lActorID as u32,
        face: record.lFaceID as u32,
        hair_style: record.lHairStyle as u32,
        held_gold,
        depot_money,
        experience,
        slots,
        five: five_slots,
        // selector 1060 / 1061 = 装备栏 / 背包容器的 dwID。客户端
        // CHeroPart_Equip::Create 用 GetCrtPropNum(1060) 建 CContainer，点开窗口时
        // CContainer::Open() 把这个值原样发回来当句柄，服务端必须按同一个值回应
        // (5,7,4)。发成 100/400 客户端就会请求 container_id=100/400。
        equip_container_id: hx2_proto::thing::EQUIPMENT_CONTAINER_ID,
        bag_container_id: hx2_proto::thing::INVENTORY_CONTAINER_ID,
        // 数据区 +0xF5 起 80 字节：客户端 `sub_10050F90` 收到私有上下文后会
        // `sub_1007BBC0(v6 + 245, 80)` 解析它来恢复显示开关。我们不填它就永远是默认值，
        // 这是「设置重登就丢」的根因。
        ui_settings: load_ui_settings(state, actor_id),
        shenmo_side: u32::from(shenmo.side),
        shenmo_level: u32::from(shenmo.train_level),
        shenmo_exp: shenmo.train_exp,
    };

    // UID 用 (actor_id, 0)：客户端只拿它当实体标识，服务端说多少就是多少。
    //
    // main 的选择：
    // - 首次建主角走 (5,1) 私有上下文；
    // - 改行走模式走 (5,2) 公共上下文 —— 二者 body **完全相同**（329 字节），
    //   走的也是同一个处理器 `ThingClient!sub_10012F60`
    //   （`if (a2 != 0 && n329 == 329)`），差别只在 m_wKeyMain。
    let (main, tag) = match walk_style {
        Some(_) => (
            hx2_proto::thing::THING_MAIN_PUBLIC_CONTEXT,
            "(5,2) 主角现场（刷行走模式）",
        ),
        None => (
            hx2_proto::thing::THING_MAIN_PRIVATE_CONTEXT,
            "(5,1) 主角私有信息",
        ),
    };
    // 实体上的走跑三态必须和下发的一致：`actor_step_ms()` 按它选走表还是跑表。
    // 以前只下发不落实体 —— 进场景时 `(5,2)` 发的是 `Some(1)`（跑），客户端立刻切到
    // 跑动作组按 209ms/格播，而服务端实体还是构造时的 0（走）按 572ms/格插值，
    // 登录那一刻两边就分裂了，跟后面所有移速实验都对不上。
    if let Some(style) = walk_style {
        if let Err(error) = world_state
            .world
            .set_walk_style(hx2_world::ThingId(i64::from(actor_id)), style)
        {
            println!("[{peer}]   进场景时同步走跑模式失败: {error:?}");
        }
    }

    let body = context.encode_with_main(actor_id, 0, main);
    send_via(writer, &body)?;
    // 每次重发都打一行面板快照：穿脱装备算不准时，这行就是服务端发出去的铁证
    // （对照客户端截图能直接判「服务端算错」还是「客户端没接住」）。
    println!(
        "[{peer}]   面板下发 生命={hp}/{hp_max} 法术={mp}/{mp_max} 五维={:?} 物攻={}-{} 法攻={}-{} 物防={}-{} 四系={}/{}/{}/{}",
        five_slots,
        slots[0],
        slots[1],
        slots[2],
        slots[3],
        slots[12],
        slots[13],
        slots[16],
        slots[18],
        slots[20],
        slots[22]
    );
    println!(
        "[{peer}] 场景服 → {tag} actor_id={actor_id} 坐标=({},{}) 等级={} 移动模式={} 包长={}",
        context.x,
        context.y,
        context.level,
        context.movement_mode,
        body.len()
    );
    Ok(())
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
        .runtime.move_modes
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

/// 下发 20 格阵营好感度表（S→C `0x103F` 子命令 2，共 100 字节）。
pub(crate) fn send_camp_relations(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: i64,
) -> io::Result<()> {
    let body = hx2_proto::action::encode_pk_camp_relations_body(
        &hx2_proto::action::DEFAULT_PLAYER_CAMP_RELATIONS,
    );
    let mut packet = [0u8; 128];
    let length = hx2_proto::wire::encode_thing_action(
        uid,
        hx2_proto::action::ACTION_PK_MODE,
        &body,
        &mut packet,
    )
    .map_err(|error| io::Error::other(format!("0x103F sub=2 编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;
    println!("[{peer}]   下发阵营好感度表 (0x103F sub=2, 20 槽, camp0=-100)");
    Ok(())
}

/// 下发 PK 模式同步（S→C `0x103F` 子命令 6，共 17 字节）。
pub(crate) fn send_pk_mode_sync(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: i64,
    mode: u8,
) -> io::Result<()> {
    let body = hx2_proto::action::encode_pk_mode_sync_body(mode);
    let mut packet = [0u8; 32];
    let length = hx2_proto::wire::encode_thing_action(
        uid,
        hx2_proto::action::ACTION_PK_MODE,
        &body,
        &mut packet,
    )
    .map_err(|error| io::Error::other(format!("0x103F sub=6 编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;
    println!("[{peer}]   下发 PK 模式同步 (0x103F sub=6, mode={mode})");
    Ok(())
}
