//! `/` 斜杠聊天命令（`/m`、`/ping`、`/公告`、`/goto`、`/home`、`/shutup`）。

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::types::POINTS;

use crate::session::domain::chat::{
    broadcast_system_channel, find_actor_id_by_name, send_private_message, unix_now_secs,
};
use crate::session::domain::mount::teleport_with_broadcast;
use crate::session::domain::notice::push_notice;
use crate::session::session_state::SessionState;
use crate::session::world_state::WorldState;
use crate::session::AppState;

#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_slash_command(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    sessions: &HashMap<u64, SessionState>,
    peer: &str,
    actor_id: i32,
    sender_name_gbk: &[u8],
    sender_name_text: &str,
    gm_purview: i32,
    text: &str,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut parts = text.splitn(3, ' ');
    let cmd = parts.next().unwrap_or("");
    let arg1 = parts.next().unwrap_or("").trim();
    let arg2 = parts.next().unwrap_or("").trim();

    let is_gm = gm_purview > 0
        || sender_name_text.to_ascii_uppercase().starts_with("GM");

    match cmd {
        "/ping" => {
            push_notice(writer, actor_id, "pong")?;
        }
        "/m" => {
            send_private_message(
                state,
                sessions,
                peer,
                actor_id,
                sender_name_gbk,
                sender_name_text,
                arg1,
                arg2,
                writer,
            )?;
        }
        "/home" => {
            let map_id = crate::session::domain::item::current_map_id(state, actor_id);
            if map_id == 8 {
                let _ = teleport_with_broadcast(
                    state,
                    world_state,
                    peer,
                    actor_id,
                    POINTS::new(175, 337),
                );
                push_notice(writer, actor_id, "已返回北郡（一）出生点")?;
            } else {
                push_notice(writer, actor_id, "当前地图暂不支持 /home 回城")?;
            }
        }
        "/公告" | "/system" => {
            if !is_gm {
                push_notice(writer, actor_id, "没有权限执行该命令")?;
                return Ok(());
            }
            let content = if arg2.is_empty() {
                arg1.to_string()
            } else {
                format!("{arg1} {arg2}")
            };
            if !content.is_empty() {
                broadcast_system_channel(state, sessions, &format!("[公告] {content}"));
            }
        }
        "/goto" => {
            if !is_gm {
                push_notice(writer, actor_id, "没有权限执行该命令")?;
                return Ok(());
            }
            let coords = if arg2.is_empty() {
                arg1.replace(',', " ")
            } else {
                format!("{arg1} {arg2}")
            };
            let nums: Vec<i16> = coords
                .split_whitespace()
                .filter_map(|p| p.parse::<i16>().ok())
                .collect();
            if nums.len() >= 2 {
                let _ = teleport_with_broadcast(
                    state,
                    world_state,
                    peer,
                    actor_id,
                    POINTS::new(nums[0], nums[1]),
                );
                push_notice(writer, actor_id, &format!("已传送至 ({}, {})", nums[0], nums[1]))?;
            } else {
                push_notice(writer, actor_id, "用法：/goto x y")?;
            }
        }
        "/shutup" => {
            if !is_gm {
                push_notice(writer, actor_id, "没有权限执行该命令")?;
                return Ok(());
            }
            let secs = arg2.parse::<i64>().unwrap_or(60).max(0);
            let Some(target_id) = find_actor_id_by_name(state, arg1) else {
                push_notice(writer, actor_id, &format!("找不到角色「{arg1}」"))?;
                return Ok(());
            };
            let mute_until = if secs == 0 { 0 } else { unix_now_secs() + secs };
            if let Ok(db) = state.database.lock() {
                let _ = hx2_db::chat::set_mute(&db, target_id, mute_until, "GM禁言");
            }
            let msg = if secs == 0 {
                format!("已解除「{arg1}」禁言")
            } else {
                format!("已禁言「{arg1}」{secs} 秒")
            };
            push_notice(writer, actor_id, &msg)?;
        }
        _ => {
            push_notice(writer, actor_id, &format!("未知指令：{cmd}"))?;
        }
    }
    Ok(())
}
