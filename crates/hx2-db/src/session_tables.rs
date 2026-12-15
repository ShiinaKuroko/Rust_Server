//! 服务端自建表：原厂没有这三张，单机版为了「跨重启保留」自己加的。
//!
//! 为什么不塞进 actors：actors 的 49 列与 SActorUpdate_Set 契约一一对齐，
//! 加列会让「整行覆盖写」的存档语义对不上原厂。

use rusqlite::Connection;

use crate::DbResult;

/// 建齐三张自建表。幂等，启动时调一次。
pub fn ensure_tables(connection: &Connection) {
    let _ = connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS actor_move_mode (
             actor_id INTEGER PRIMARY KEY,
             mode     INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS actor_ui_settings (
             actor_id INTEGER PRIMARY KEY,
             payload  BLOB NOT NULL
         );
         CREATE TABLE IF NOT EXISTS actor_depot_settings (
             actor_id    INTEGER PRIMARY KEY,
             depot_level INTEGER NOT NULL DEFAULT 1
         );",
    );
}

/// 移动模式（0 走 / 1 跑 / 2 坐）。没记录过返回 None。
pub fn load_move_mode(connection: &Connection, actor_id: i64) -> Option<i64> {
    connection
        .query_row(
            "SELECT mode FROM actor_move_mode WHERE actor_id = ?1",
            [actor_id],
            |row| row.get(0),
        )
        .ok()
}

pub fn save_move_mode(connection: &Connection, actor_id: i64, mode: i64) -> DbResult<()> {
    connection.execute(
        "INSERT INTO actor_move_mode (actor_id, mode) VALUES (?1, ?2)
         ON CONFLICT(actor_id) DO UPDATE SET mode = excluded.mode",
        [actor_id, mode],
    )?;
    Ok(())
}

/// 80 字节角色级 UI 设置。服务端不解析内容，只当黑盒搬运。
pub fn load_ui_settings(connection: &Connection, actor_id: i64) -> Option<Vec<u8>> {
    connection
        .query_row(
            "SELECT payload FROM actor_ui_settings WHERE actor_id = ?1",
            [actor_id],
            |row| row.get(0),
        )
        .ok()
}

pub fn save_ui_settings(connection: &Connection, actor_id: i64, payload: &[u8]) -> DbResult<()> {
    connection.execute(
        "INSERT INTO actor_ui_settings (actor_id, payload) VALUES (?1, ?2)
         ON CONFLICT(actor_id) DO UPDATE SET payload = excluded.payload",
        (actor_id, payload),
    )?;
    Ok(())
}

/// 仓库等级（1..=5，第 N 级 = 开窗时下发 N 页）。
pub fn load_depot_level(connection: &Connection, actor_id: i64) -> Option<i64> {
    connection
        .query_row(
            "SELECT depot_level FROM actor_depot_settings WHERE actor_id = ?1",
            [actor_id],
            |row| row.get(0),
        )
        .ok()
}

pub fn save_depot_level(connection: &Connection, actor_id: i64, level: i64) -> DbResult<()> {
    connection.execute(
        "INSERT INTO actor_depot_settings (actor_id, depot_level) VALUES (?1, ?2)
         ON CONFLICT(actor_id) DO UPDATE SET depot_level = excluded.depot_level",
        (actor_id, level),
    )?;
    Ok(())
}
