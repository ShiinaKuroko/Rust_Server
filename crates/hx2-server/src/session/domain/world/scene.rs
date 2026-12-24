//! 场景服：接入、九宫格同步、进图/离图、切图、主角上下文下发。

use std::io::Write;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{ACTION_OPEN_BOX, ACTION_PK_MODE, ACTION_PLAYER_LOGOUT, ACTION_RIGHT_CLICK_SCENE, ACTION_UI_SETTINGS, ACTION_USE_ITEM, AppState, CLIENT_THING_ACTION_OFFSET, CMD_ROOT_SELECTACTOR, CMD_ROOT_THING, ClientCommand, Connection, LOGIN_MAC_XOR_ADD, LOGIN_MAC_XOR_START, SELECTACTOR_CS_MAC, SELECTACTOR_CS_TURNRUN, SELECTACTOR_SC_ENTERCODE, SELECTACTOR_SC_JUMP_START, THING_MAIN_ACTION, THING_MAIN_INTERACT, THING_SC_MAIN_CHANGEMAP, TcpStream, ThingId, WorldState, actor};
use crate::session::infra::ascii_preview;
use hx2_proto::simple_crypt::decrypt_single_xor;
use hx2_proto::thing::THING_ACTION_MAP_LOADED;
use crate::session::infra::conn::frame_packet;
use crate::session::infra::hex_preview;
use crate::session::infra::read_u32;
use crate::session::infra::send_via;
use crate::session::infra::split_head;
use crate::session::domain::item::{THING_SC_CONTAINER};
use std::sync::atomic::{AtomicBool, Ordering};


const MAC_PACKET_LEN: usize = 849;  // CS_SELECTACTOR_MAC_HEAD 整包长度（含 4 字节 root/main 头）。
const MAC_USER_ID_OFFSET: usize = 228;  // MAC 包体（333 字节）里 m_dwUserID 的偏移，见 hx2_net::session::LoginMac。
const MAC_ACTOR_ID_OFFSET: usize = 296;  // 同上 m_dwActorID 的偏移。

/// 场景服的读线程：只拆包、翻译成 `ClientCommand`，不做任何判断。
///
/// 以前这条线程同时管 IO、每连接状态机、业务逻辑和 250ms 时序，四层糊在一个
/// 循环里。现在状态机在 `SessionState`、业务在世界循环，这里只剩「读 → 翻译 → 投递」，
/// 排查时看 `dispatch.rs` 就能知道哪个上行包动了谁。
pub fn handle_scene(
    stream: TcpStream,
    connection_id: u64,
    commands: &Sender<ClientCommand>,
) -> io::Result<()> {
    let mut connection = Connection::new(stream)?;
    let peer = connection.peer();
    let enter_code: u32 = 0;

    // 这条连接唯一的写者：世界循环的应答和广播都往这条通道投包，
    // 免得两个线程同时 write_all 把包撕开（conn.rs 里有说明）。
    let (writer, writer_events) = std::sync::mpsc::channel::<Vec<u8>>();
    // 多留一份连接克隆给世界循环：下线请求下来时，只有真的 shutdown 这条 socket
    // 才能叫醒本线程这把无超时的 read（置标志叫不醒它，审查 P1-1）。
    let session_stream = connection.try_clone_stream()?;
    let mut write_stream = connection.try_clone_stream()?;
    let writer_peer = peer.clone();
    std::thread::spawn(move || {
        while let Ok(packet) = writer_events.recv() {
            match frame_packet(&packet) {
                Ok(frame) if write_stream.write_all(&frame).is_ok() => {}
                Ok(_) => break,
                Err(error) => {
                    println!("[{writer_peer}] 发包失败: {error}");
                    break;
                }
            }
        }
    });

    // 状态全归世界循环，这里只留一个退出标志的句柄。
    let shutdown = Arc::new(AtomicBool::new(false));
    let _ = commands.send(ClientCommand::Attach {
        connection_id,
        peer: peer.clone(),
        stream: session_stream,
        writer: writer.clone(),
        enter_code,
        shutdown: Arc::clone(&shutdown),
    });

    let result = (|| -> io::Result<()> {
        // ENTERCODE 必须在这个收尾闭包内发：原来写在闭包外，一旦 send_via 失败
        // 就直接错返回，跳过末尾的 Detach，世界循环里留一条永不释放的会话（审查 P2-7）。
        let mut body = Vec::with_capacity(8);
        body.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        body.extend_from_slice(&SELECTACTOR_SC_ENTERCODE.to_le_bytes());
        body.extend_from_slice(&enter_code.to_le_bytes());
        send_via(&writer, &body)?;
        println!("[{peer}] 场景服 → (2,5) ENTERCODE enter_code={enter_code}");

        loop {
            if shutdown.load(Ordering::Relaxed) {
                println!("[{peer}] 场景服收尾（客户端已请求下线）");
                return Ok(());
            }
            let Some(packets) = connection.recv()? else {
                println!("[{peer}] 场景服对端关闭");
                return Ok(());
            };
            for packet in packets {
                translate_packet(&peer, connection_id, &packet, &writer, commands);
            }
        }
    })();

    // 不管正常收尾还是出错，都要让世界循环把实体摘掉；
    // 否则九宫格里会留一个别人屏幕上删不掉的幽灵玩家。
    let _ = commands.send(ClientCommand::Detach { connection_id });
    result
}

/// 把一个上行包翻译成命令。
///
/// 认不出来的包把包体打出来——未知包是唯一的协议证据，
/// 用户右键点怪 / 点 NPC 时客户端发的就是这类。
fn translate_packet(
    peer: &str,
    connection_id: u64,
    packet: &[u8],
    writer: &Sender<Vec<u8>>,
    commands: &Sender<ClientCommand>,
) {
    // 频道聊天 root = 3 没有 main/uid/action 头，先单独分流。
    if packet.len() >= 2
        && u16::from_le_bytes([packet[0], packet[1]]) == hx2_proto::chat::CMD_ROOT_CHAT
    {
        let _ = commands.send(ClientCommand::Chat {
            connection_id,
            body: packet[2..].to_vec(),
        });
        return;
    }

    let Some((root, main_action, body)) = split_head(packet) else {
        println!("[{peer}] 场景服 ← 短包 {} 字节，丢弃", packet.len());
        return;
    };

    if root == CMD_ROOT_SELECTACTOR && main_action == SELECTACTOR_CS_MAC {
        // 只记下 actor_id，进世界要等客户端发 MAP_LOADED（0x1047）。
        // 之前在这里直接进世界，客户端还在读地图就收到 Thing 包，
        // 崩在 ThingClient（Errorlog.txt 栈：0x10014F1A <- 0x1000E010 <- 0x1000C048）。
        let _ = commands.send(ClientCommand::Mac {
            connection_id,
            packet: packet.to_vec(),
        });
        return;
    }

    if root == CMD_ROOT_THING && main_action == THING_MAIN_INTERACT {
        // (5,9) 上行：客户端在交互窗口里点了 <a href>。
        // body = [u16 子类型][GBK 字符串 + NUL]，整包 6 字节头 + body。
        // 实测一次点击的服务端日志：`场景服 ← root=5 main=9 body=8 字节 00 00 63 6D 64 5F 61 00`
        // （子类型 0 + "cmd_a" + NUL）。解析放 interact 层，这里只转发。
        let _ = commands.send(ClientCommand::InteractReply {
            connection_id,
            body: body.to_vec(),
        });
        return;
    }

    if root == CMD_ROOT_THING && main_action == THING_SC_CONTAINER {
        // (5,7) 上行：u16 子消息号 + payload。子消息 0 移动 / 2 移除 / 5 打开 / 6 关闭。
        let _ = commands.send(ClientCommand::Container {
            connection_id,
            body: body.to_vec(),
        });
        return;
    }

    if root == CMD_ROOT_SELECTACTOR && main_action == SELECTACTOR_SC_JUMP_START {
        // (2,7) 是世界登录请求——伪服 login.py 的 is_world_login_request() 认
        // (2,1) 和 (2,7) 两种，version.1 用 (2,7)。回 (2,2) TURNRUN。
        // 纯回包、不碰世界状态，留在读线程直接发，省一次往返。
        let mut reply = Vec::with_capacity(4);
        reply.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
        reply.extend_from_slice(&SELECTACTOR_CS_TURNRUN.to_le_bytes());
        if let Err(error) = send_via(writer, &reply) {
            println!("[{peer}] 回 TURNRUN 失败: {error}");
        }
        println!(
            "[{peer}] 场景服 → (2,2) TURNRUN（响应 (2,7) 世界登录，包体 {} 字节）",
            body.len()
        );
        return;
    }

    if root == CMD_ROOT_THING
        && main_action == THING_MAIN_ACTION
        && packet.len() >= CLIENT_THING_ACTION_OFFSET + 2
    {
        let action = u16::from_le_bytes([
            packet[CLIENT_THING_ACTION_OFFSET],
            packet[CLIENT_THING_ACTION_OFFSET + 1],
        ]);
        println!(
            "[{peer}]   客户端 THING 动作 0x{action:04X} 包长={}",
            packet.len()
        );
        let payload = &packet[CLIENT_THING_ACTION_OFFSET + 2..];
        match action {
            THING_ACTION_MAP_LOADED => {
                // 0x1047 一号两用：进图时是「地图加载完成」（cmd 6，body 4 字节），
                // 进世界后是**仓库命令**（cmd 1 存钱 / 2 取钱 / 3 升级 / 5 设目标 / 7 翻页）。
                //
                // 分流依据是客户端实测 payload（`.planning/2026-12-02-depot-money/findings.md`）：
                // 进图那一条永远是 `[06,00,00,00]`，仓库命令首 u32 是 0/1/2/3/5/7。
                // 之前不看内容一律当 MAP_LOADED，导致用户点仓库按钮的每一包都被
                // `dispatch.rs` 的 `pending_actor_id.take()` 吞掉（那时已经进过世界）。
                let command = if payload.len() >= 4 {
                    u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]])
                } else {
                    u32::MAX
                };
                println!(
                    "[{peer}]     0x1047 payload {} 字节 cmd={command}: {:02X?}",
                    payload.len(),
                    payload
                );
                if command == crate::session::domain::item::depot::DEPOT_CMD_MAP_LOADED {
                    // 客户端确认地图读完了，这时才进世界 + 发主角。
                    let _ = commands.send(ClientCommand::MapLoaded { connection_id });
                } else {
                    let _ = commands.send(ClientCommand::Depot {
                        connection_id,
                        body: payload.to_vec(),
                    });
                }
            }
            hx2_proto::wire::ACTION_MOVE => {
                let _ = commands.send(ClientCommand::Move {
                    connection_id,
                    packet: packet.to_vec(),
                });
            }
            hx2_proto::wire::ACTION_SKILL_CAST
            | hx2_proto::skill::ACTION_SKILL_PREPARE
            | hx2_proto::skill::ACTION_ATTACK_PREPARE
            | hx2_proto::skill::ACTION_ATTACK_IMMEDIATE => {
                let _ = commands.send(ClientCommand::SkillCast {
                    connection_id,
                    packet: packet.to_vec(),
                });
            }
            hx2_proto::skill::ACTION_SELECT_TARGET | 0x1033 => {
                // 0x1055 目标选择/取消、0x1033 攻击前停步同步：静默忽略以保持战斗日志清晰。
            }
            hx2_proto::skill::ACTION_SKILL_V2 => {
                if payload.len() >= 2 {
                    let skill_v2_id = u16::from_le_bytes([payload[0], payload[1]]);
                    let _ = commands.send(ClientCommand::SkillV2Study {
                        connection_id,
                        skill_v2_id,
                    });
                }
            }
            hx2_proto::wire::ACTION_MOVE_MODE => {
                let _ = commands.send(ClientCommand::MoveMode { connection_id });
            }
            ACTION_PK_MODE => {
                // 上行 body 是 [u16 子类型][u8 模式值]，不是 [u16 模式值]。
                // 证据：PKClient!0x1000C7E0（点 PK 按钮后构造上行）里
                //   sub_1000CB90(4159) 写 6 字节动作头 -> v9[0] = 5（u16 子类型 5）
                //   -> 追加 (v9, 2) 和 (&v10, 1)，共 3 字节 body；v10 = CPlayerPKManager+21。
                // 实测 0x103F 包长 9 = 6 头 + 3 body，与 3 字节吻合。
                let subtype = if payload.len() >= 2 {
                    u16::from_le_bytes([payload[0], payload[1]])
                } else {
                    0
                };
                let mode = if payload.len() >= 3 { payload[2].min(5) } else { 0 };
                let _ = commands.send(ClientCommand::PkMode {
                    connection_id,
                    subtype,
                    mode,
                });
            }
            ACTION_UI_SETTINGS => {
                // 上行 body = 80 字节 UI 设置（快捷栏 + 九个显示开关 + 自动复活）。
                // 触发时机：点「返回人物选择 / 离开游戏」确认框的「是」时，
                // 客户端先发这一条再发 0x102A（WndMgr!sub_10070360 / sub_10074EE0）。
                let _ = commands.send(ClientCommand::UiSettings {
                    connection_id,
                    body: payload.to_vec(),
                });
            }
            ACTION_USE_ITEM => {
                // 右键背包物品。参考源码里这条路径是 `CMainActionDataReceiver` 收完
                // 转给背包窗口，物品效果原本由 `IMedicineControl` 处理；我们这边
                // 先只把「消耗一个 + 刷格子」做出来，效果走统一框架。
                let _ = commands.send(ClientCommand::UseItem {
                    connection_id,
                    body: payload.to_vec(),
                });
            }
            ACTION_OPEN_BOX => {
                // 上行 body = [8 字节盒子 uid][u32 子类型]。先只打出来，
                // 等看到真实包体再定下行格式（下行是 slot26 的 switch 1/2/3/4）。
                let box_uid = if payload.len() >= 8 {
                    i64::from_le_bytes([
                        payload[0], payload[1], payload[2], payload[3],
                        payload[4], payload[5], payload[6], payload[7],
                    ])
                } else {
                    0
                };
                let subtype = if payload.len() >= 12 {
                    u32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]])
                } else {
                    0
                };
                println!(
                    "[{peer}]   点掉落盒 uid={box_uid:016X} 子类型={subtype} body={:02X?}",
                    payload
                );
                let _ = commands.send(ClientCommand::OpenBox {
                    connection_id,
                    box_uid,
                    subtype,
                });
            }
            hx2_proto::shop::ACTION_MEET_MONSTER => {
                // 右键点 NPC（伪服叫 MeetMonster）。payload 8 字节 = [uid_low][uid_high]。
                // 证据：伪服 interaction.py:20-31 `struct.pack("<HHHII", 5, 5, NPC_MEET_ACTION, UID, 0)`
                // → 整包 14 字节；上行解析在 npc 层，这一层只转发。
                let uid_low = if payload.len() >= 4 {
                    u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]])
                } else {
                    0
                };
                let uid_high = if payload.len() >= 8 {
                    u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]])
                } else {
                    0
                };
                println!(
                    "[{peer}]   点 NPC uid={uid_high:08X}{uid_low:08X}（{}）body={:02X?}",
                    describe_uid(uid_low, uid_high),
                    payload
                );
                let _ = commands.send(ClientCommand::NpcMeet {
                    connection_id,
                    payload: payload.to_vec(),
                });
            }
            hx2_proto::shop::ACTION_NPC_TRADE => {
                let _ = commands.send(ClientCommand::ShopTrade {
                    connection_id,
                    packet: packet.to_vec(),
                });
            }
            ACTION_RIGHT_CLICK_SCENE => {
                // 日志先打，把 uid 翻成人话（物品 容器x 格y / 怪物#n / NPC#n）。
                log_right_click_scene(peer, payload);
                // 真正落地交给世界循环：要读账本、要生成 CBox、要刷背包格。
                let _ = commands.send(ClientCommand::DropGoods {
                    connection_id,
                    body: payload.to_vec(),
                });
            }
            ACTION_PLAYER_LOGOUT => {
                // 上行：6 字节动作头 + u32 flag（1 小退 / 2 离开游戏）。
                let flag = if payload.len() >= 4 {
                    u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]])
                } else {
                    0
                };
                let _ = commands.send(ClientCommand::Logout {
                    connection_id,
                    flag,
                });
            }
            _ => {
                // 未知动作：整包打出来。用户右键点怪/点 NPC/点物品时客户端发的
                // 就是这类没接的动作，包体是唯一的协议证据。
                println!("[{peer}]     未知动作完整包体 {}", hex_preview(packet, 64));
            }
        }
        return;
    }

    println!(
        "[{peer}] 场景服 ← root={root} main={main_action} body={} 字节 {}",
        body.len(),
        hex_preview(body, 96)
    );
}

/// 把客户端回传的 8 字节 uid 翻译成人话，只用于日志。
///
/// 服务端自己编的 uid 分三段：玩家 = actor_id（小整数）、怪物 = 0x0201_0000 + n、
/// NPC = 0x0203_0000 + n（见 world_tick.rs 的 MONSTER_THING_ID_BASE / NPC_THING_ID_BASE）；
/// 物品 = high 16 位地图 ID + class 4、low 16 位 0x10000 + 容器*64 + 格位（见 container.rs）。
///
/// 怪物段是 0x0201 不是 0x0202：伪服 `world.py:223` 的 `next_uid = 0x02010000`，
/// 且客户端打怪回传的 `target=0x0201_0001` 就是这个段。
fn describe_uid(uid_low: u32, uid_high: u32) -> String {
    let full = ((uid_high as u64) << 32) | uid_low as u64;
    if (0x0203_0000..0x0204_0000).contains(&full) {
        return format!("NPC#{}", full - 0x0203_0000);
    }
    if (0x0201_0000..0x0202_0000).contains(&full) {
        return format!("怪物#{}", full - 0x0201_0000);
    }
    if (0x1_0000..0x1_0000 + 32 * 64).contains(&uid_low) {
        let offset = uid_low - 0x1_0000;
        return format!("物品 容器{} 格{}", offset / 64, offset % 64);
    }
    if uid_low < 0x1_0000 {
        return format!("玩家/角色 actor_id={uid_low}");
    }
    format!("未知 0x{full:016X}")
}

/// 右键点场景目标。
/// 客户端 WndMgr!sub_1005E8D0 在 a3==1 时发 4164(0x1044)，body 16 字节：
/// [8 字节 uid][u16 x][u16 y][u32 2]。实测 uid 指向背包格里的物品，
/// 函数末尾还会打开窗口 130（背包），所以这条更像「把光标上的物品投到场景」。
/// 真正要实现要分三条路：目标是怪 → 普通攻击；是 NPC → 对话/开店；是地面物品 → 拾取。
fn log_right_click_scene(peer: &str, body: &[u8]) {
    if body.len() < 16 {
        println!(
            "[{peer}]   右键点场景长度异常：期望 16 实际 {} body={:02X?}",
            body.len(),
            body
        );
        return;
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let uid_high = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
    let tile_x = u16::from_le_bytes([body[8], body[9]]);
    let tile_y = u16::from_le_bytes([body[10], body[11]]);
    let field_12 = u32::from_le_bytes([body[12], body[13], body[14], body[15]]);
    println!(
        "[{peer}]   右键点场景 → 目标 {} (uid={uid_low:08X}/{uid_high:08X}) 坐标=({tile_x},{tile_y}) 字段+12={field_12}",
        describe_uid(uid_low, uid_high)
    );
}

pub(crate) fn public_packet_uid(packet: &[u8]) -> Option<i64> {  // 从公有上下文包头里取完整 uid（root 2 字节 + main 2 字节 + uid_low 4 + uid_high 4）。
    if packet.len() < 12 {
        return None;
    }
    let low = u32::from_le_bytes(packet[4..8].try_into().ok()?);
    let high = u32::from_le_bytes(packet[8..12].try_into().ok()?);
    Some(((high as i64) << 32) | low as i64)
}

/// 骑乘态 CMonster（move_mode == 3）在收到 (5,2) 公共上下文后，
/// 客户端仅调用 SetMoveStyle(2) 而不会自动触发 SetState(0)，
/// 导致实体停留在普通站立态（state = 0）而不渲染坐骑部件（slot 30/31 仅在 state = 17/18 启用）。
/// 补发一条 0x1004 站立包即可触发 CMonsterView::SetState(0) -> 自动切到 state = 17（骑乘站立）。
pub(crate) fn maybe_send_mounted_monster_stand(
    world_state: &WorldState,
    map_id: Option<i32>,
    uid: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(map_id) = map_id.or_else(|| world_state.world.map_of(ThingId(uid))) else {
        return Ok(());
    };
    let Some(thing) = world_state
        .world
        .map(map_id)
        .and_then(|map| map.thing(ThingId(uid)))
    else {
        return Ok(());
    };
    if !thing
        .monster
        .as_ref()
        .is_some_and(|monster| monster.move_mode == 3)
    {
        return Ok(());
    }
    let mut body = [0u8; 4];
    body[0..2].copy_from_slice(&thing.tile.x.to_le_bytes());
    body[2..4].copy_from_slice(&thing.tile.y.to_le_bytes());
    let mut packet = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN + body.len()];
    if let Ok(len) = hx2_proto::wire::encode_thing_action(uid, 0x1004, &body, &mut packet) {
        packet.truncate(len);
        send_via(writer, &packet)?;
    }
    Ok(())
}

/// 按当前九宫格刷新「我屏幕上该有什么」。
///
/// 顺序是先销毁再创建：客户端收到 0x1002 就把 uid 摘掉，之后同 uid 的公有
/// 上下文会重新建一个，反方向（先建后删）会把刚建好的又删掉。
pub(crate) fn sync_view(
    world_state: &mut WorldState,
    peer: &str,
    my_thing: ThingId,
    published: &mut std::collections::HashSet<i64>,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let snapshot = world_state.world.visible_snapshot(my_thing);
    let now: std::collections::HashSet<i64> =
        snapshot.iter().map(|(uid, _packet)| *uid).collect();
    let map_id = world_state.world.map_of(my_thing);

    let mut destroyed = 0;
    for uid in published.iter().filter(|uid| !now.contains(uid)) {
        let mut packet = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN];
        let Ok(len) = hx2_proto::wire::encode_thing_destroy(*uid, &mut packet) else {
            continue;
        };
        packet.truncate(len);
        send_via(writer, &packet)?;
        destroyed += 1;
    }

    let mut created = 0;
    for (uid, packet) in &snapshot {
        if published.contains(uid) {
            continue;
        }
        send_via(writer, packet)?;
        maybe_send_mounted_monster_stand(world_state, map_id, *uid, writer)?;
        created += 1;
    }

    *published = now;
    if created > 0 || destroyed > 0 {
        println!("[{peer}]   视野同步：新增 {created} 个，消失 {destroyed} 个");
    }
    Ok(())
}

pub(crate) fn handle_scene_mac(  // 解客户端回传的 MAC 包，通过就回 (2,2) TURNRUN 放它进图。
    writer: &Sender<Vec<u8>>,
    peer: &str,
    packet: &[u8],
    enter_code: u32,
) -> io::Result<Option<u32>> {
    if packet.len() != MAC_PACKET_LEN {
        // 客户端 sub_10034190 的 ENTERCODE 分支已经限定了 n2==8；
        // MAC 包长度对不上就说明两边协议版本不同，别硬解。
        // version.1 的 MAC 包布局还没定：实测 849 字节，与 337 的旧假设不符。
        // 长度对不上时把全文摊开，先看清哪里是 ASCII、哪里像 ID。
        println!(
            "[{peer}]   MAC 包长度 {} 与期望 {MAC_PACKET_LEN} 不符，hex={}",
            packet.len(),
            hex_preview(packet, 200)
        );
        println!("[{peer}]   ASCII: {}", ascii_preview(packet, 240));
        return Ok(None);
    }

    let mut plain = packet[4..].to_vec();
    decrypt_single_xor(
        &mut plain,
        enter_code as u8,
        LOGIN_MAC_XOR_START,
        LOGIN_MAC_XOR_ADD,
    );
    let user_id = read_u32(&plain, MAC_USER_ID_OFFSET).unwrap_or(0);
    let actor_id = read_u32(&plain, MAC_ACTOR_ID_OFFSET).unwrap_or(0);
    // 布局来自 Controller.dll 的 0x10033BF0（组包）：buf 偏移 -4 即 plain 偏移。
    //   +0xD4 -> plain 0xD0  (sub_1001B2C0 结果)
    //   +0xE8 -> plain 0xE4  (sink+0x274)
    //   +0x12C-> plain 0x128 (sink+0x26C)
    //   +0x150-> plain 0x14C (1 字节登录标志)
    println!(
        "[{peer}]   MAC 解密关键字段 +0xD0={:#010x} +0xE4={:#010x} +0x128={:#010x} flag[0x14C]={:#04x}",
        read_u32(&plain, 0xD0).unwrap_or(0xFFFFFFFF),
        read_u32(&plain, 0xE4).unwrap_or(0xFFFFFFFF),
        read_u32(&plain, 0x128).unwrap_or(0xFFFFFFFF),
        plain.get(0x14C).copied().unwrap_or(0xFFu8)
    );
    println!("[{peer}]   MAC 解密前 96 字节={}", hex_preview(&plain, 96));
    println!("[{peer}]   MAC 解密后段 [0xC0..0x160]={}", hex_preview(plain.get(0xC0..0x160).unwrap_or(&[]), 160));
    println!("[{peer}]   MAC 包通过校验 user_id={user_id} actor_id={actor_id}");

    // (2,2) TURNRUN：客户端不读 body，只要长度 >= 4。
    let mut body = Vec::with_capacity(4);
    body.extend_from_slice(&CMD_ROOT_SELECTACTOR.to_le_bytes());
    body.extend_from_slice(&SELECTACTOR_CS_TURNRUN.to_le_bytes());
    send_via(writer, &body)?;
    println!("[{peer}] 场景服 → (2,2) TURNRUN，等客户端读完地图发 0x1047");
    Ok(if actor_id == 0 { None } else { Some(actor_id) })
}

/// 主动下发 `(5,4)` 切图包 —— 客户端读地图的唯一触发源。
///
/// 客户端 `CChangeMapDataReceiver::OnReceived`（core_rebuilt.exe 0x4543D0，vtable
/// slot 6 of `0x4DFA64`）的确切契约：
/// ```text
/// if (pData == NULL || nLen < 0x10) return;              // 0x4543E9 / 0x4543EF
/// dwChangeMode = *(u32*)pData;                           // 0x45441C
/// if (dwChangeMode != 1) return;                         // 0x454436  只认「完整切换」
/// nMapID = *(i32*)(pData + 4);                           // 0x454446
/// pt     = *(POINT*)(pData + 8);                         // 0x454460
/// CGameWorld::LoadMap(0x50B978, nMapID, pt.x, pt.y);     // 0x45449D -> 0x46D3E0
/// ```
/// 即 body 16 字节 `[u32 1][u32 map_id][i32 x][i32 y]`，整包 20 字节。
///
/// 参考源码的 `SCreateWorld` 在后面还有 nDynamMapID / nServerID / dwVersion 三个
/// 字段，但 version.1 的机器码只读前 16 字节，多发无意义。
pub(crate) fn send_change_map(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let record = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        actor::load(&database, actor_id as i32)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
    };
    let Some(record) = record else {
        println!("[{peer}]   切图包发不出：库里没有 actor_id={actor_id}");
        return Ok(());
    };

    let map_id = record.lCurMapID as i32;
    let loc_x = record.lCurMapLocX as i32;
    let loc_y = record.lCurMapLocY as i32;

    let mut packet = Vec::with_capacity(20);
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_SC_MAIN_CHANGEMAP.to_le_bytes());
    packet.extend_from_slice(&1u32.to_le_bytes()); // dwChangeMode = 1 完整切换
    packet.extend_from_slice(&(map_id as u32).to_le_bytes());
    packet.extend_from_slice(&(loc_x as u32).to_le_bytes());
    packet.extend_from_slice(&(loc_y as u32).to_le_bytes());
    send_via(writer, &packet)?;
    println!(
        "[{peer}] 场景服 → (5,4) change-map map={map_id} 坐标=({loc_x},{loc_y})，等客户端读图后发 0x1047"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{POINTS, Thing};
    use std::sync::mpsc;

    #[test]
    fn mounted_monster_sends_0x1004_stand_packet_with_full_uid_and_tile() {
        let mut world_state = WorldState::new();
        world_state.world.create_map(1, 200, 200).unwrap();
        let uid = 0x0000_0001_0203_0007i64;
        let tile = POINTS { x: 42, y: 88 };
        let mut npc = Thing::monster(ThingId(uid), 10051, 1, tile, b"test", 100, 100, 0, 0);
        npc.mark_as_npc();
        npc.monster.as_mut().unwrap().move_mode = 3;
        world_state.world.enter(npc).unwrap();

        let (tx, rx) = mpsc::channel();
        maybe_send_mounted_monster_stand(&world_state, Some(1), uid, &tx).unwrap();

        let packet = rx.try_recv().expect("骑乘 NPC 应补发 0x1004 站立包");
        assert_eq!(packet.len(), 18);
        assert_eq!(&packet[4..12], &uid.to_le_bytes());
        assert_eq!(&packet[12..14], &0x1004u16.to_le_bytes());
        assert_eq!(&packet[14..16], &42i16.to_le_bytes());
        assert_eq!(&packet[16..18], &88i16.to_le_bytes());
        assert!(rx.try_recv().is_err(), "只应补发 1 条站立包");
    }

    #[test]
    fn normal_monster_does_not_send_stand_packet() {
        let mut world_state = WorldState::new();
        world_state.world.create_map(1, 200, 200).unwrap();
        let uid = 0x0203_0008i64;
        let tile = POINTS { x: 10, y: 20 };
        let mut npc = Thing::monster(ThingId(uid), 10001, 1, tile, b"walk", 100, 100, 0, 0);
        npc.mark_as_npc();
        npc.monster.as_mut().unwrap().move_mode = 0;
        world_state.world.enter(npc).unwrap();

        let (tx, rx) = mpsc::channel();
        maybe_send_mounted_monster_stand(&world_state, Some(1), uid, &tx).unwrap();

        assert!(rx.try_recv().is_err(), "普通 NPC 不应补发 0x1004 站立包");
    }
}
