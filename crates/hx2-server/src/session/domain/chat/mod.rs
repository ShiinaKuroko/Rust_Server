//! 频道聊天系统（`root = 3`）：附近 / 私聊 / 队伍 / 氏族 / 世界 / 喇叭 / 系统频道与离线留言。

mod slash;

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use hx2_proto::chat::{
    decode_chat_body, encode_chat_frame, ChatPacket, CHANNEL_CLAN, CHANNEL_HORN, CHANNEL_LOCAL,
    CHANNEL_PRIVATE, CHANNEL_TEAM, CHANNEL_WORLD,
};
use hx2_world::ThingId;

use crate::session::domain::notice::push_notice;
use crate::session::infra::codec::payload_to_command;
use crate::session::infra::{encode_gbk, send_via};
use crate::session::session_state::SessionState;
use crate::session::world_state::WorldState;
use crate::session::AppState;

const LOCAL_COOLDOWN_MS: u64 = 1_000;
const WORLD_COOLDOWN_MS: u64 = 10_000;
const HORN_COOLDOWN_MS: u64 = 3_000;
const MAX_DUPLICATE_STREAK: u32 = 3;

/// 聊天域运行时状态（仅内存防刷与冷却）。
pub(crate) struct ChatState {
    last_send_ms: HashMap<(i64, u8), u64>,
    last_text: HashMap<i64, (String, u32)>,
}

impl ChatState {
    pub(crate) fn new() -> Self {
        Self {
            last_send_ms: HashMap::new(),
            last_text: HashMap::new(),
        }
    }

    fn check_cooldown(&mut self, actor_id: i64, channel: u8, now_ms: u64) -> Option<u64> {
        let cd = match channel {
            CHANNEL_LOCAL => LOCAL_COOLDOWN_MS,
            CHANNEL_WORLD => WORLD_COOLDOWN_MS,
            CHANNEL_HORN => HORN_COOLDOWN_MS,
            _ => 0,
        };
        if cd == 0 {
            return None;
        }
        let key = (actor_id, channel);
        if let Some(&prev) = self.last_send_ms.get(&key) {
            let elapsed = now_ms.saturating_sub(prev);
            if elapsed < cd {
                return Some((cd - elapsed + 999) / 1000);
            }
        }
        self.last_send_ms.insert(key, now_ms);
        None
    }

    fn check_duplicate(&mut self, actor_id: i64, text: &str) -> bool {
        let entry = self.last_text.entry(actor_id).or_insert_with(|| (String::new(), 0));
        if entry.0 == text {
            entry.1 = entry.1.saturating_add(1);
            entry.1 > MAX_DUPLICATE_STREAK
        } else {
            entry.0 = text.to_string();
            entry.1 = 1;
            false
        }
    }
}

pub(crate) fn unix_now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 处理 `root = 3` 上行聊天包（强制覆写发送者权威 UID 与名字）。
pub(crate) fn handle_chat_packet(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    sessions: &HashMap<u64, SessionState>,
    connection_id: u64,
    body: &[u8],
    now_ms: u64,
) -> io::Result<()> {
    let Some(session) = sessions.get(&connection_id) else {
        return Ok(());
    };
    let Some(actor_id_u32) = session.my_actor_id else {
        return Ok(());
    };
    let actor_id = actor_id_u32 as i32;
    let peer = session.peer.clone();
    let writer = session.writer.clone();

    let Some(mut packet) = decode_chat_body(body) else {
        println!("[{peer}]   聊天包解析失败 len={}", body.len());
        return Ok(());
    };

    let (sender_name_gbk, sender_level, mute_until, gm_purview) = {
        let Ok(db) = state.database.lock() else {
            return Ok(());
        };
        let Some(record) = hx2_db::actor::load(&db, actor_id).ok().flatten() else {
            return Ok(());
        };
        let name_end = record
            .szName
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(record.szName.len());
        let mute_until = hx2_db::chat::get_mute_until(&db, actor_id).unwrap_or(0);
        (
            record.szName[..name_end].to_vec(),
            u32::from(record.lExploitLevel).max(1),
            mute_until,
            record.lGMPurview,
        )
    };
    let sender_name_text = payload_to_command(&sender_name_gbk);
    let text = payload_to_command(&packet.text).trim().to_string();
    if text.is_empty() {
        return Ok(());
    }

    // `/` 前缀命令直通斜杠处理器（含 `/m`、`/公告`、`/goto` 等）。
    if text.starts_with('/') {
        slash::handle_slash_command(
            state,
            world_state,
            sessions,
            &peer,
            actor_id,
            &sender_name_gbk,
            &sender_name_text,
            gm_purview,
            &text,
            &writer,
        )?;
        return Ok(());
    }

    let now_secs = unix_now_secs();
    if mute_until > now_secs {
        let remain = mute_until - now_secs;
        push_notice(&writer, actor_id, &format!("您已被禁言，剩余 {remain} 秒"))?;
        return Ok(());
    }
    if let Some(wait_secs) = world_state.chat.check_cooldown(i64::from(actor_id), packet.channel, now_ms) {
        push_notice(
            &writer,
            actor_id,
            &format!("发言过快，请等待 {wait_secs} 秒后再试"),
        )?;
        return Ok(());
    }
    if (packet.channel == CHANNEL_WORLD || packet.channel == CHANNEL_HORN)
        && world_state.chat.check_duplicate(i64::from(actor_id), &text)
    {
        push_notice(&writer, actor_id, "请不要频繁发送重复内容")?;
        return Ok(());
    }

    // 权威覆写发送者身份，绝不采信客户端上报的 uid/name。
    packet.sender_uid = actor_id as u64;
    packet.sender_name = sender_name_gbk.clone();

    match packet.channel {
        CHANNEL_LOCAL => {
            let Some(frame) = encode_chat_frame(&packet) else {
                return Ok(());
            };
            let recipients = local_recipients(world_state, actor_id);
            state.registry.send_many(&recipients, &frame);
            println!("[{peer}]   [附近] {sender_name_text}: {text}");
        }
        CHANNEL_PRIVATE => {
            let target_name = payload_to_command(&packet.receiver_name).trim().to_string();
            send_private_message(
                state,
                sessions,
                &peer,
                actor_id,
                &sender_name_gbk,
                &sender_name_text,
                &target_name,
                &text,
                &writer,
            )?;
        }
        CHANNEL_TEAM => {
            if let Some(frame) = encode_chat_frame(&packet) {
                let _ = send_via(&writer, &frame);
            }
            push_notice(&writer, actor_id, "当前未加入队伍")?;
        }
        CHANNEL_CLAN => {
            if let Some(frame) = encode_chat_frame(&packet) {
                let _ = send_via(&writer, &frame);
            }
            push_notice(&writer, actor_id, "当前未加入氏族")?;
        }
        CHANNEL_WORLD => {
            if sender_level < 1 {
                push_notice(&writer, actor_id, "等级不足，无法在世界频道发言")?;
                return Ok(());
            }
            let Some(frame) = encode_chat_frame(&packet) else {
                return Ok(());
            };
            let all: Vec<i64> = sessions.values().filter_map(|s| s.my_actor_id.map(i64::from)).collect();
            state.registry.send_many(&all, &frame);
            println!("[{peer}]   [世界] {sender_name_text}: {text}");
        }
        CHANNEL_HORN => {
            let Some(frame) = encode_chat_frame(&packet) else {
                return Ok(());
            };
            let all: Vec<i64> = sessions.values().filter_map(|s| s.my_actor_id.map(i64::from)).collect();
            state.registry.send_many(&all, &frame);
            println!("[{peer}]   [喇叭] {sender_name_text}: {text}");
        }
        _ => {}
    }
    Ok(())
}

/// 私聊路由：在线直发双方，离线写入 `chat_offline_inbox`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn send_private_message(
    state: &Arc<AppState>,
    sessions: &HashMap<u64, SessionState>,
    peer: &str,
    sender_id: i32,
    sender_name_gbk: &[u8],
    sender_name_text: &str,
    target_name: &str,
    text: &str,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if target_name.is_empty() {
        push_notice(writer, sender_id, "请输入私聊对象角色名")?;
        return Ok(());
    }
    if target_name.eq_ignore_ascii_case(sender_name_text) {
        push_notice(writer, sender_id, "不能对自己私聊")?;
        return Ok(());
    }
    let target_name_gbk = encode_gbk(target_name);
    let target_db_id = find_actor_id_by_name(state, target_name);
    let Some(receiver_id) = target_db_id else {
        push_notice(writer, sender_id, &format!("找不到角色「{target_name}」"))?;
        return Ok(());
    };
    let blocked = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::chat::is_blacklisted(&db, receiver_id, sender_name_text).ok())
        .unwrap_or(false);
    if blocked {
        push_notice(writer, sender_id, "对方已将您加入黑名单")?;
        return Ok(());
    }

    let packet = ChatPacket::private(
        sender_id as u64,
        sender_name_gbk.to_vec(),
        target_name_gbk,
        encode_gbk(text),
    );
    let online_target = sessions
        .values()
        .find(|s| s.my_actor_id == Some(receiver_id as u32));
    if let Some(target_session) = online_target {
        if let Some(frame) = encode_chat_frame(&packet) {
            let _ = send_via(&writer, &frame);
            let _ = send_via(&target_session.writer, &frame);
        }
        println!("[{peer}]   [私聊] {sender_name_text} -> {target_name}: {text}");
    } else {
        if let Ok(db) = state.database.lock() {
            let _ = hx2_db::chat::push_offline(
                &db,
                receiver_id,
                sender_id,
                sender_name_text,
                CHANNEL_PRIVATE,
                text,
                unix_now_secs(),
            );
        }
        if let Some(frame) = encode_chat_frame(&packet) {
            let _ = send_via(writer, &frame);
        }
        push_notice(writer, sender_id, "对方不在线，已转为离线留言")?;
        println!("[{peer}]   [离线留言] {sender_name_text} -> {target_name}: {text}");
    }
    Ok(())
}

/// 向全服广播系统频道文本（`root = 3, channel = 0`）。
pub(crate) fn broadcast_system_channel(state: &Arc<AppState>, sessions: &HashMap<u64, SessionState>, text: &str) {
    let packet = ChatPacket::system(encode_gbk(text));
    let Some(frame) = encode_chat_frame(&packet) else {
        return;
    };
    let all: Vec<i64> = sessions
        .values()
        .filter_map(|s| s.my_actor_id.map(i64::from))
        .collect();
    state.registry.send_many(&all, &frame);
}

/// 进图时回放并清理该角色的离线私聊留言。
pub(crate) fn replay_offline_inbox(
    state: &Arc<AppState>,
    actor_id: i32,
    receiver_name_gbk: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let messages = {
        let Ok(db) = state.database.lock() else {
            return Ok(());
        };
        hx2_db::chat::take_offline(&db, actor_id).unwrap_or_default()
    };
    if messages.is_empty() {
        return Ok(());
    }
    for msg in &messages {
        let packet = ChatPacket::private(
            msg.sender_id as u64,
            encode_gbk(&msg.sender_name),
            receiver_name_gbk.to_vec(),
            encode_gbk(&msg.message),
        );
        if let Some(frame) = encode_chat_frame(&packet) {
            let _ = send_via(writer, &frame);
        }
    }
    push_notice(
        writer,
        actor_id,
        &format!("收到 {} 条离线私聊留言", messages.len()),
    )?;
    Ok(())
}

fn local_recipients(world_state: &WorldState, actor_id: i32) -> Vec<i64> {
    let self_uid = ThingId(i64::from(actor_id));
    let Some(thing) = world_state
        .world
        .all_things()
        .find(|t| t.id == self_uid)
    else {
        return vec![i64::from(actor_id)];
    };
    let mut ids: Vec<i64> = world_state
        .world
        .map(thing.map_id)
        .map(|map| map.visible_ids(thing.tile).into_iter().map(|id| id.0).collect())
        .unwrap_or_default();
    if !ids.contains(&self_uid.0) {
        ids.push(self_uid.0);
    }
    ids
}

pub(crate) fn find_actor_id_by_name(state: &Arc<AppState>, name: &str) -> Option<i32> {
    let target_gbk = encode_gbk(name);
    let db = state.database.lock().ok()?;
    let mut stmt = db
        .connection()
        .prepare("SELECT actor_id, name FROM actors")
        .ok()?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)? as i32, row.get::<_, Vec<u8>>(1)?))
        })
        .ok()?;
    for row in rows.flatten() {
        let (id, raw) = row;
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        if raw[..end].eq_ignore_ascii_case(&target_gbk) {
            return Some(id);
        }
    }
    None
}
