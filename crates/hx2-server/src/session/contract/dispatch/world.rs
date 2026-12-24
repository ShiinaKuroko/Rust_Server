//! world 命令处理：进图、移动、动作、UI 设置、技能。

use hx2_world::thing::ThingId;

use crate::session::domain::combat::handle_client_skill;
use crate::session::domain::world::movement::{handle_client_move, handle_move_mode, pk_mode_name, save_ui_settings};
use crate::session::domain::world::scene::handle_scene_mac;
use crate::session::domain::world::scene_enter::{enter_world, leave_world};
use crate::session::domain::world::world_loop::{Delayed, DelayedAction, CHANGE_MAP_DELAY_MS};
use crate::session::{domain, UI_SETTINGS_BODY_LEN, WorldLoop};

impl WorldLoop {
    pub(super) fn cmd_mac(&mut self, connection_id: u64, packet: Vec<u8>, now_ms: u64) {
        let Self { state: _, world_state: _, sessions, delayed, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        let actor_id = match handle_scene_mac(
            &session.writer,
            &session.peer,
            &packet,
            session.enter_code,
        ) {
            Ok(actor_id) => actor_id,
            Err(error) => {
                println!("[{}]   MAC 处理失败: {error}", session.peer);
                return;
            }
        };
        session.pending_actor_id = actor_id;
        if let Some(actor_id) = actor_id {
            delayed.push(Delayed {
                due_ms: now_ms + CHANGE_MAP_DELAY_MS,
                connection_id,
                action: DelayedAction::SendChangeMap { actor_id },
            });
        }
    }

    pub(super) fn cmd_map_loaded(&mut self, connection_id: u64) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        let Some(actor_id) = session.pending_actor_id.take() else {
            // 同一个 0x1047 cmd=6 也是客户端关闭仓库/交易窗口的通知。
            // 进世界前 pending 为空仍是异常顺序，保持原日志。
            if session.my_actor_id.is_some() {
                if session.open_interaction.is_some() || session.open_shop.is_some() {
                    session.open_interaction = None;
                    session.open_shop = None;
                    println!("[{}]   关闭仓库/交易窗口：已清除交互状态", session.peer);
                }
            } else {
                println!("[{}]   MAP_LOADED 早于 MAC，忽略", session.peer);
            }
            return;
        };
        session.my_actor_id = Some(actor_id);
        match enter_world(
            state,
            world_state,
            &session.peer,
            actor_id,
            &session.writer,
            &mut session.published,
        ) {
            Ok(thing) => {
                session.my_thing = thing;
                // 进世界立刻挂一张常驻 GM 图标（右侧卷轴栏）。点它 → 客户端发 (5,9) "gm"
                // → interact 侧回 GM 面板，替代「专门去找个 NPC 点」。
                if let Err(error) = domain::notice::send_persistent_icons(
                    &session.peer,
                    &session.writer,
                    actor_id,
                ) {
                    println!("[{}]   下发常驻图标失败: {error}", session.peer);
                }
            }
            Err(error) => {
                println!("[{}]   进世界失败: {error}", session.peer);
                // enter_world 在实体已经进世界之后还要连发 (5,1)/容器/CLEAN_SHOW，
                // 任何一步发包失败都会从那里 `?` 返回 Err；不清掉就是别人屏幕上
                // 永不消失的影子（审查 S2）。对没进过世界的 actor，leave_world
                // 是幂等 no-op（world.leave 只会回 NotFound）。
                leave_world(
                    &*state,
                    world_state,
                    &session.peer,
                    Some(ThingId(actor_id as i64)),
                );
            }
        }
    }

    pub(super) fn cmd_move(&mut self, connection_id: u64, packet: Vec<u8>) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        if let Err(error) = handle_client_move(
            state,
            world_state,
            &session.peer,
            session.my_thing,
            session.my_actor_id,
            &packet,
            &session.writer,
            &mut session.published,
        ) {
            println!("[{}]   移动处理失败: {error}", session.peer);
        }
    }

    pub(super) fn cmd_move_mode(&mut self, connection_id: u64) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        if let Err(error) = handle_move_mode(
            state,
            world_state,
            &session.peer,
            session.my_thing,
            session.my_actor_id,
            &session.writer,
        ) {
            println!("[{}]   切移动模式失败: {error}", session.peer);
        }
    }

    pub(super) fn cmd_pk_mode(&mut self, connection_id: u64, subtype: u16, mode: u8) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        if subtype == hx2_proto::action::PK_SUBCMD_SET_MODE {
            println!(
                "[{}]   PK 模式 → {}（客户端本地切换，不落库）",
                session.peer,
                pk_mode_name(mode)
            );
        } else if subtype == hx2_proto::action::PK_SUBCMD_REQ_CAMP_RELATIONS {
            let uid = session.my_thing.map(|id| id.0).unwrap_or(0);
            let peer = session.peer.clone();
            let writer = session.writer.clone();
            if let Err(error) = crate::session::domain::world::scene_enter::send_camp_relations(&peer, &writer, uid) {
                println!("[{peer}]   {error}");
            }
        } else if subtype == hx2_proto::action::PK_SUBCMD_REQ_MODE {
            let uid = session.my_thing.map(|id| id.0).unwrap_or(0);
            let peer = session.peer.clone();
            let writer = session.writer.clone();
            if let Err(error) = crate::session::domain::world::scene_enter::send_pk_mode_sync(&peer, &writer, uid, 0) {
                println!("[{peer}]   {error}");
            }
        }
    }

    pub(super) fn cmd_ui_settings(&mut self, connection_id: u64, body: Vec<u8>) {
        let Self { state, world_state: _, sessions, delayed: _, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        if body.len() != UI_SETTINGS_BODY_LEN {
            println!(
                "[{}]   UI 设置上报长度异常：期望 {UI_SETTINGS_BODY_LEN} 实际 {}",
                session.peer,
                body.len()
            );
            return;
        }
        if let Some(actor_id) = session.my_actor_id {
            save_ui_settings(state, actor_id, &body);
            println!(
                "[{}]   UI 设置上报 80 字节已保存：显示开关=0x{:02X} 锁定开火=0x{:02X} 自动复活={:02X?}",
                session.peer,
                body[70],
                body[71],
                &body[72..80]
            );
        }
    }

    pub(super) fn cmd_skill_cast(&mut self, connection_id: u64, packet: Vec<u8>) {
        let Self { state, world_state, sessions, delayed, .. } = self;
        let Some(session) = sessions.get_mut(&connection_id) else {
            return;
        };
        if let Err(error) = handle_client_skill(
            state,
            world_state,
            delayed,
            connection_id,
            &session.peer,
            session.my_thing,
            &packet,
            &session.writer,
            &mut session.published,
        ) {
            println!("[{}]   施法处理失败: {error}", session.peer);
        }
    }

    pub(super) fn cmd_chat(&mut self, connection_id: u64, body: Vec<u8>, now_ms: u64) {
        let Self { state, world_state, sessions, .. } = self;
        if let Err(error) = crate::session::domain::chat::handle_chat_packet(
            state,
            world_state,
            sessions,
            connection_id,
            &body,
            now_ms,
        ) {
            println!("[chat] 处理聊天包失败: {error}");
        }
    }

    pub(super) fn cmd_skill_v2_study(&mut self, connection_id: u64, skill_v2_id: u16) {
        let Self { state, world_state, sessions, .. } = self;
        let Some(session) = sessions.get(&connection_id) else {
            return;
        };
        let Some(actor_id) = session.my_actor_id else {
            return;
        };
        let uid = session.my_thing.map(|t| t.0).unwrap_or(i64::from(actor_id));
        if let Err(error) = crate::session::domain::shenmo::handle_skill_v2_study(
            state,
            world_state,
            &session.peer,
            actor_id as i32,
            uid,
            skill_v2_id,
            &session.writer,
        ) {
            println!("[{}]   神魔天赋加点失败: {error}", session.peer);
        }
    }

}
