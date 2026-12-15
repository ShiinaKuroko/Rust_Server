//! 灵兽识途记录的传送点 DAO。
//!
//! 一个角色最多 2 个槽：普通坐骑 1 个，学会「强化识途」后 2 个。
//! 槽位从 0 起，`(actor_id, slot)` 是主键，所以「记录到第 N 格」就是一次 upsert。
//!
//! 地图名用 GBK 字节串存（面板原样显示「天圣原」），和服务端其它 GBK 文本一个做法。

use rusqlite::{params, OptionalExtension};

use crate::{DbResult, Database};

/// 一个记录点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaypointRecord {
    /// 槽位，从 0 起。
    pub slot: u32,
    pub map_id: i32,
    /// 地图名，GBK 字节串（空 = 没有名字，面板显示地图号）。
    pub map_name: Vec<u8>,
    pub x: i32,
    pub y: i32,
}

/// 读一个角色的全部记录点，按槽位升序。
pub fn load_all(database: &Database, actor_id: i32) -> DbResult<Vec<WaypointRecord>> {
    let mut statement = database.connection().prepare(
        "SELECT slot, map_id, map_name, x, y FROM actor_mount_waypoints
         WHERE actor_id = ?1 ORDER BY slot",
    )?;
    let rows = statement.query_map(params![actor_id], |row| {
        Ok(WaypointRecord {
            slot: row.get::<_, i64>(0)? as u32,
            map_id: row.get::<_, i64>(1)? as i32,
            map_name: row.get::<_, Vec<u8>>(2)?,
            x: row.get::<_, i64>(3)? as i32,
            y: row.get::<_, i64>(4)? as i32,
        })
    })?;
    let mut records = Vec::new();
    for row in rows {
        records.push(row?);
    }
    Ok(records)
}

/// 写一个槽（覆盖）。
pub fn upsert(database: &Database, actor_id: i32, waypoint: &WaypointRecord) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_mount_waypoints (actor_id, slot, map_id, map_name, x, y)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(actor_id, slot) DO UPDATE SET
            map_id = excluded.map_id, map_name = excluded.map_name,
            x = excluded.x, y = excluded.y",
        params![
            actor_id,
            i64::from(waypoint.slot),
            i64::from(waypoint.map_id),
            waypoint.map_name,
            i64::from(waypoint.x),
            i64::from(waypoint.y),
        ],
    )?;
    Ok(())
}

/// 删一个槽，返回是否真的删到了。
pub fn remove(database: &Database, actor_id: i32, slot: u32) -> DbResult<bool> {
    let changed = database.connection().execute(
        "DELETE FROM actor_mount_waypoints WHERE actor_id = ?1 AND slot = ?2",
        params![actor_id, i64::from(slot)],
    )?;
    Ok(changed > 0)
}

/// 读一个槽（面板判断「这一格空着」用）。
pub fn load(database: &Database, actor_id: i32, slot: u32) -> DbResult<Option<WaypointRecord>> {
    database
        .connection()
        .query_row(
            "SELECT slot, map_id, map_name, x, y FROM actor_mount_waypoints
             WHERE actor_id = ?1 AND slot = ?2",
            params![actor_id, i64::from(slot)],
            |row| {
                Ok(WaypointRecord {
                    slot: row.get::<_, i64>(0)? as u32,
                    map_id: row.get::<_, i64>(1)? as i32,
                    map_name: row.get::<_, Vec<u8>>(2)?,
                    x: row.get::<_, i64>(3)? as i32,
                    y: row.get::<_, i64>(4)? as i32,
                })
            },
        )
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database_with_actor() -> Database {
        let database = Database::open_in_memory().unwrap();
        database
            .connection()
            .execute(
                "INSERT INTO actors (actor_id, user_id, name) VALUES (7, 1, x'41')",
                [],
            )
            .unwrap();
        database
    }

    #[test]
    fn upsert_overwrites_one_slot_and_keeps_the_other() {
        let database = database_with_actor();
        let first = WaypointRecord {
            slot: 0,
            map_id: 10,
            map_name: vec![0xCC, 0xEC, 0xCA, 0xA5, 0xD4, 0xAD],
            x: 123,
            y: 55,
        };
        upsert(&database, 7, &first).unwrap();
        let second = WaypointRecord { slot: 1, map_id: 3, map_name: Vec::new(), x: 77, y: 442 };
        upsert(&database, 7, &second).unwrap();
        assert_eq!(load_all(&database, 7).unwrap(), vec![first.clone(), second]);

        // 覆盖 slot 0：不能多出一行。
        let moved = WaypointRecord { x: 200, ..first };
        upsert(&database, 7, &moved).unwrap();
        let all = load_all(&database, 7).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0], moved);
    }

    #[test]
    fn remove_reports_whether_the_slot_existed() {
        let database = database_with_actor();
        let record = WaypointRecord { slot: 0, map_id: 10, map_name: Vec::new(), x: 1, y: 2 };
        upsert(&database, 7, &record).unwrap();
        assert_eq!(load(&database, 7, 0).unwrap(), Some(record));
        assert!(remove(&database, 7, 0).unwrap());
        assert!(!remove(&database, 7, 0).unwrap());
        assert_eq!(load(&database, 7, 0).unwrap(), None);
    }
}
