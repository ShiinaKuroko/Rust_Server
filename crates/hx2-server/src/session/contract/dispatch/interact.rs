//! interact 命令处理。

use hx2_world::ThingId;

use crate::session::contract::interact::{parse_client_reply, INTERACT_SUBTYPE_HTML};
use crate::session::domain::actor::runtime::now_ms;
use crate::session::domain::notice::{push_system_message, NOTICE_TYPE_FLOAT};
use crate::session::domain::world::scene_enter::{leave_world, resend_hero_context};
use crate::session::session_state::OpenInteraction;
use crate::session::domain::world::world_loop::{Delayed, DelayedAction, CHANGE_MAP_DELAY_MS};
use crate::session::infra::payload_to_command;
use crate::session::{POINTS, WorldLoop};

impl WorldLoop {
    pub(super) fn cmd_interact_reply(&mut self, connection_id: u64, body: Vec<u8>) {
        // 灵兽识途的传送要改地图归属、还要重走 change-map，牵动 sessions 与延迟队列，
        // 所以在进通用分派之前先拦一层。
        if self.try_mount_waypoint_goto(connection_id, &body) {
            return;
        }
        // 仓库首次开通需要更新 session.open_interaction 并在扣 20 金后重发 329 刷新金钱。
        if self.try_depot_open_reply(connection_id, &body) {
            return;
        }
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get(&connection_id) else {
            return;
        };
        let Some(actor_id) = session.my_actor_id else {
            return;
        };
        let peer = session.peer.clone();
        let writer = session.writer.clone();
        let thing_id = session.my_thing;
        if let Err(error) = crate::session::contract::interact_reply(
            state,
            world_state,
            &peer,
            actor_id as i32,
            thing_id,
            &body,
            &writer,
        ) {
            println!("[{peer}]   交互窗口上行处理失败: {error}");
        }
    }

    pub(super) fn cmd_npc_meet(&mut self, connection_id: u64, payload: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        let Some(actor_id) = session.my_actor_id else {
            return;
        };
        let peer = session.peer.clone();
        let writer = session.writer.clone();
        // 仓库窗口右下角的金额是 cmd 0 里唯一那个数，客户端不会自己去查库。
        // 读失败就退化成 0（窗口照样能开，只是金额显示 0），不阻塞交互。
        let (actor_level, ware_money, depot_level) = {
            let database = match state.database.lock() {
                Ok(database) => database,
                Err(_) => {
                    println!("[{peer}]   读仓库金额：数据库锁被毒化");
                    return;
                }
            };
            let (actor_level, ware_money) = match hx2_db::actor::load(&database, actor_id as i32) {
                Ok(Some(record)) => (
                    hx2_actor::ActorData::from_record(record).level(),
                    record.lWareMoney.max(0) as u32,
                ),
                Ok(None) => (1, 0),
                Err(error) => {
                    println!("[{peer}]   读仓库金额失败: {error}");
                    (1, 0)
                }
            };
            // 已持锁，必须用不自己加锁的那个版本（load_depot_level 会再 lock 死锁）。
            let depot_level =
                crate::session::domain::item::depot::depot_level_opt_from(&database, actor_id as i32);
            (actor_level, ware_money, depot_level)
        };
        match crate::session::contract::npc_meet(
            state,
            &world_state.world,
            &state.config,
            &peer,
            actor_id as i32,
            actor_level,
            ware_money,
            depot_level,
            &payload,
            &writer,
        ) {
            Ok((opened, shop)) => {
                session.open_interaction = opened;
                session.open_shop = shop;
            }
            Err(error) => println!("[{peer}]   点 NPC 处理失败: {error}"),
        }
    }

    /// 仓库掌柜对话窗「给他20金开开眼！」：校验 20 级与 20 金，通过则扣费开通并打开个人仓库。
    fn try_depot_open_reply(&mut self, connection_id: u64, body: &[u8]) -> bool {
        let Some(reply) = parse_client_reply(body) else {
            return false;
        };
        if reply.subtype != INTERACT_SUBTYPE_HTML {
            return false;
        }
        let command = payload_to_command(reply.payload);
        let Some(rest) = command.trim().strip_prefix("depot:open") else {
            return false;
        };
        let mut parts = rest.split_whitespace();
        let uid_low = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        let uid_high = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);

        let Self { state, world_state, sessions, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return true;
        };
        let Some(actor_id) = session.my_actor_id else {
            return true;
        };
        let actor = actor_id as i32;
        let peer = session.peer.clone();
        let writer = session.writer.clone();

        let (opened, money_changed) = match crate::session::domain::item::depot::unlock_depot(
            state, &peer, actor, uid_low, uid_high, &writer,
        ) {
            Ok(result) => result,
            Err(error) => {
                println!("[{peer}]   开通仓库处理失败: {error}");
                (false, false)
            }
        };
        if opened {
            session.open_interaction = Some(OpenInteraction::Depot);
            session.open_shop = None;
        }
        if money_changed {
            if let Err(error) = resend_hero_context(state, world_state, sessions, actor, false) {
                println!("[{peer}]   开通仓库扣费后重发主角上下文失败: {error}");
            }
        }
        true
    }

    /// 灵兽识途「前往」：同图直接传送，跨图改存档并重走 change-map。
    ///
    /// 返回 true 表示这条上行已经被消费（无论成功与否），调用方不要再走通用分派。
    fn try_mount_waypoint_goto(&mut self, connection_id: u64, body: &[u8]) -> bool {
        let Some(reply) = parse_client_reply(body) else {
            return false;
        };
        if reply.subtype != INTERACT_SUBTYPE_HTML {
            return false;
        }
        let command = payload_to_command(reply.payload);
        let Some(rest) = command.trim().strip_prefix("mount:goto") else {
            return false;
        };
        let rest = rest.trim();
        let Ok(slot) = rest.parse::<u32>() else {
            println!("[灵兽识途] 传送槽位解析失败: {rest:?}");
            return true;
        };

        let Self { state, world_state, sessions, delayed, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return true;
        };
        let Some(actor_id) = session.my_actor_id else {
            return true;
        };
        let actor = actor_id as i32;
        let peer = session.peer.clone();
        let writer = session.writer.clone();
        let thing = session.my_thing;

        let Some(waypoint) = crate::session::domain::mount::load_slot(state, actor, slot) else {
            let _ = push_system_message(&writer, actor, NOTICE_TYPE_FLOAT, "这一处还没有记录。");
            return true;
        };
        let map_name = crate::session::domain::mount::map_name_of(state, waypoint.map_id);

        // 同图：直接挪过去，和 GM 传送同一条路径。
        if world_state.world.map_of(ThingId(i64::from(actor_id))) == Some(waypoint.map_id) {
            let target = POINTS::new(waypoint.x as i16, waypoint.y as i16);
            match crate::session::domain::mount::teleport_with_broadcast(
                state, world_state, &peer, actor, target,
            ) {
                Ok(()) => {
                    let _ = push_system_message(
                        &writer,
                        actor,
                        NOTICE_TYPE_FLOAT,
                        &format!(
                            "灵兽识途：已返回{map_name} ({}, {})",
                            waypoint.x, waypoint.y
                        ),
                    );
                }
                Err(error) => {
                    println!("[{peer}]   灵兽识途同图传送失败: {error}");
                    let _ = push_system_message(
                        &writer,
                        actor,
                        NOTICE_TYPE_FLOAT,
                        "传送没有完成，请找管理员处理。",
                    );
                }
            }
            return true;
        }

        // 跨图：先把人从当前图摘掉，再改存档里的落地图与坐标 ——
        // 客户端读图后发的 0x1047 会走 cmd_map_loaded，从库里读到的就是目的地。
        leave_world(&*state, world_state, &peer, thing);
        {
            let database = match state.database.lock() {
                Ok(database) => database,
                Err(_) => {
                    let _ = push_system_message(
                        &writer,
                        actor,
                        NOTICE_TYPE_FLOAT,
                        "传送没有完成，请找管理员处理。",
                    );
                    return true;
                }
            };
            let Some(mut record) = hx2_db::actor::load(&database, actor).ok().flatten() else {
                let _ = push_system_message(
                    &writer,
                    actor,
                    NOTICE_TYPE_FLOAT,
                    "传送没有完成，请找管理员处理。",
                );
                return true;
            };
            record.lCurMapID = waypoint.map_id as i16;
            record.lCurMapLocX = waypoint.x as i16;
            record.lCurMapLocY = waypoint.y as i16;
            if let Err(error) = hx2_db::actor::save(&database, &record) {
                println!("[{peer}]   灵兽识途跨图落点写库失败: {error}");
                let _ = push_system_message(
                    &writer,
                    actor,
                    NOTICE_TYPE_FLOAT,
                    "传送没有完成，请找管理员处理。",
                );
                return true;
            }
        }
        session.my_thing = None;
        session.pending_actor_id = Some(actor_id);
        delayed.push(Delayed {
            due_ms: now_ms() + CHANGE_MAP_DELAY_MS,
            connection_id,
            action: DelayedAction::SendChangeMap { actor_id },
        });
        println!(
            "[{peer}]   灵兽识途 → 跨图传送到{map_name} ({}, {})",
            waypoint.x, waypoint.y
        );
        let _ = push_system_message(
            &writer,
            actor,
            NOTICE_TYPE_FLOAT,
            &format!("灵兽识途：前往{map_name}"),
        );
        true
    }

}
