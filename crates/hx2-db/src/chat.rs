//! 聊天持久化：离线私聊留言箱、禁言与黑名单。

use rusqlite::{params, OptionalExtension};

use crate::{Database, DbResult};

const OFFLINE_INBOX_CAP: i64 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineChatMessage {
    pub id: i64,
    pub receiver_id: i32,
    pub sender_id: i32,
    pub sender_name: String,
    pub chat_type: u8,
    pub message: String,
    pub created_at: i64,
}

/// 写入一条离线留言，并自动裁剪超出 50 条的最旧记录。
pub fn push_offline(
    database: &Database,
    receiver_id: i32,
    sender_id: i32,
    sender_name: &str,
    chat_type: u8,
    message: &str,
    created_at: i64,
) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO chat_offline_inbox (receiver_id, sender_id, sender_name, chat_type, message, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![receiver_id, sender_id, sender_name, i64::from(chat_type), message, created_at],
    )?;
    database.connection().execute(
        "DELETE FROM chat_offline_inbox
         WHERE receiver_id = ?1 AND id NOT IN (
             SELECT id FROM chat_offline_inbox WHERE receiver_id = ?1 ORDER BY id DESC LIMIT ?2
         )",
        params![receiver_id, OFFLINE_INBOX_CAP],
    )?;
    Ok(())
}

/// 取出并删除指定角色的全部离线留言（按时间顺序）。
pub fn take_offline(database: &Database, receiver_id: i32) -> DbResult<Vec<OfflineChatMessage>> {
    let mut stmt = database.connection().prepare(
        "SELECT id, receiver_id, sender_id, sender_name, chat_type, message, created_at
         FROM chat_offline_inbox WHERE receiver_id = ?1 ORDER BY id ASC",
    )?;
    let rows = stmt.query_map(params![receiver_id], |row| {
        Ok(OfflineChatMessage {
            id: row.get(0)?,
            receiver_id: row.get(1)?,
            sender_id: row.get(2)?,
            sender_name: row.get(3)?,
            chat_type: row.get::<_, i64>(4)? as u8,
            message: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;
    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    if !list.is_empty() {
        database.connection().execute(
            "DELETE FROM chat_offline_inbox WHERE receiver_id = ?1",
            params![receiver_id],
        )?;
    }
    Ok(list)
}

pub fn get_mute_until(database: &Database, actor_id: i32) -> DbResult<i64> {
    let val = database
        .connection()
        .query_row(
            "SELECT mute_until FROM actor_chat_mute WHERE actor_id = ?1",
            params![actor_id],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    Ok(val.unwrap_or(0))
}

pub fn set_mute(database: &Database, actor_id: i32, mute_until: i64, reason: &str) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_chat_mute (actor_id, mute_until, reason)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(actor_id) DO UPDATE SET mute_until = excluded.mute_until, reason = excluded.reason",
        params![actor_id, mute_until, reason],
    )?;
    Ok(())
}

pub fn is_blacklisted(database: &Database, actor_id: i32, blocked_name: &str) -> DbResult<bool> {
    let found = database
        .connection()
        .query_row(
            "SELECT 1 FROM actor_chat_blacklist WHERE actor_id = ?1 AND blocked_name = ?2",
            params![actor_id, blocked_name],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    Ok(found.is_some())
}

pub fn add_blacklist(
    database: &Database,
    actor_id: i32,
    blocked_name: &str,
    created_at: i64,
) -> DbResult<()> {
    database.connection().execute(
        "INSERT OR REPLACE INTO actor_chat_blacklist (actor_id, blocked_name, created_at)
         VALUES (?1, ?2, ?3)",
        params![actor_id, blocked_name, created_at],
    )?;
    Ok(())
}

pub fn remove_blacklist(database: &Database, actor_id: i32, blocked_name: &str) -> DbResult<()> {
    database.connection().execute(
        "DELETE FROM actor_chat_blacklist WHERE actor_id = ?1 AND blocked_name = ?2",
        params![actor_id, blocked_name],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::memory_database;
    use hx2_proto::contracts_db::SActorUpdate_Set;

    #[test]
    fn offline_inbox_mute_and_blacklist_roundtrip() {
        let db = memory_database();
        let mut a = SActorUpdate_Set::default();
        a.lActorID = 1;
        a.lUserID = 1;
        crate::text_to_fixed_bytes("A", &mut a.szName);
        crate::actor::save(&db, &a).unwrap();

        for i in 0..55 {
            push_offline(&db, 1, 2, "B", 2, &format!("msg-{i}"), i).unwrap();
        }
        let msgs = take_offline(&db, 1).unwrap();
        assert_eq!(msgs.len(), 50);
        assert_eq!(msgs[0].message, "msg-5");
        assert!(take_offline(&db, 1).unwrap().is_empty());

        assert_eq!(get_mute_until(&db, 1).unwrap(), 0);
        set_mute(&db, 1, 9999, "spam").unwrap();
        assert_eq!(get_mute_until(&db, 1).unwrap(), 9999);

        assert!(!is_blacklisted(&db, 1, "B").unwrap());
        add_blacklist(&db, 1, "B", 100).unwrap();
        assert!(is_blacklisted(&db, 1, "B").unwrap());
        remove_blacklist(&db, 1, "B").unwrap();
        assert!(!is_blacklisted(&db, 1, "B").unwrap());
    }
}
