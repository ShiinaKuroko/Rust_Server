//! 神魔修验持久化：`actor_shenmo` 与按阵营独立保存的 `actor_skill_v2`。

use rusqlite::{params, OptionalExtension};

use crate::{Database, DbResult};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShenmoRecord {
    pub side: u8,
    pub train_level: u8,
    pub train_exp: u32,
    pub transform_until: i64,
    pub weekly_quota_secs: i64,
    pub weekly_bonus_secs: i64,
    pub weekly_reset_key: i64,
}

pub fn load(database: &Database, actor_id: i32) -> DbResult<ShenmoRecord> {
    let row = database
        .connection()
        .query_row(
            "SELECT side, train_level, train_exp, transform_until, weekly_quota_secs, weekly_bonus_secs, weekly_reset_key
             FROM actor_shenmo WHERE actor_id = ?1",
            params![actor_id],
            |row| {
                Ok(ShenmoRecord {
                    side: row.get::<_, i64>(0)? as u8,
                    train_level: row.get::<_, i64>(1)? as u8,
                    train_exp: row.get::<_, i64>(2)?.max(0) as u32,
                    transform_until: row.get(3)?,
                    weekly_quota_secs: row.get(4)?,
                    weekly_bonus_secs: row.get(5)?,
                    weekly_reset_key: row.get(6)?,
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or_default())
}

pub fn save(database: &Database, actor_id: i32, record: &ShenmoRecord) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_shenmo (actor_id, side, train_level, train_exp, transform_until, weekly_quota_secs, weekly_bonus_secs, weekly_reset_key)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(actor_id) DO UPDATE SET
           side = excluded.side,
           train_level = excluded.train_level,
           train_exp = excluded.train_exp,
           transform_until = excluded.transform_until,
           weekly_quota_secs = excluded.weekly_quota_secs,
           weekly_bonus_secs = excluded.weekly_bonus_secs,
           weekly_reset_key = excluded.weekly_reset_key",
        params![
            actor_id,
            i64::from(record.side),
            i64::from(record.train_level),
            i64::from(record.train_exp),
            record.transform_until,
            record.weekly_quota_secs,
            record.weekly_bonus_secs,
            record.weekly_reset_key,
        ],
    )?;
    Ok(())
}

pub fn load_v2_skills(database: &Database, actor_id: i32, side: u8) -> DbResult<Vec<(u16, u16)>> {
    let mut stmt = database.connection().prepare(
        "SELECT skill_id, level FROM actor_skill_v2 WHERE actor_id = ?1 AND side = ?2 ORDER BY skill_id ASC",
    )?;
    let rows = stmt.query_map(params![actor_id, i64::from(side)], |row| {
        Ok((row.get::<_, i64>(0)? as u16, row.get::<_, i64>(1)? as u16))
    })?;
    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    Ok(list)
}

pub fn upsert_v2_skill(
    database: &Database,
    actor_id: i32,
    side: u8,
    skill_id: u16,
    level: u16,
) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_skill_v2 (actor_id, side, skill_id, level)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(actor_id, side, skill_id) DO UPDATE SET level = excluded.level",
        params![actor_id, i64::from(side), i64::from(skill_id), i64::from(level)],
    )?;
    Ok(())
}

pub fn clear_v2_skills(database: &Database, actor_id: i32, side: u8) -> DbResult<()> {
    database.connection().execute(
        "DELETE FROM actor_skill_v2 WHERE actor_id = ?1 AND side = ?2",
        params![actor_id, i64::from(side)],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::memory_database;
    use hx2_proto::contracts_db::SActorUpdate_Set;

    #[test]
    fn shenmo_record_and_per_side_skills_roundtrip() {
        let db = memory_database();
        let mut a = SActorUpdate_Set::default();
        a.lActorID = 10;
        a.lUserID = 1;
        crate::text_to_fixed_bytes("Shen", &mut a.szName);
        crate::actor::save(&db, &a).unwrap();

        let rec = ShenmoRecord {
            side: 2,
            train_level: 12,
            train_exp: 500,
            transform_until: 1234,
            weekly_quota_secs: 18000,
            weekly_bonus_secs: 3600,
            weekly_reset_key: 1,
        };
        save(&db, 10, &rec).unwrap();
        assert_eq!(load(&db, 10).unwrap(), rec);

        upsert_v2_skill(&db, 10, 1, 0, 2).unwrap();
        upsert_v2_skill(&db, 10, 2, 155, 3).unwrap();
        assert_eq!(load_v2_skills(&db, 10, 1).unwrap(), vec![(0, 2)]);
        assert_eq!(load_v2_skills(&db, 10, 2).unwrap(), vec![(155, 3)]);
        clear_v2_skills(&db, 10, 2).unwrap();
        assert!(load_v2_skills(&db, 10, 2).unwrap().is_empty());
        assert_eq!(load_v2_skills(&db, 10, 1).unwrap(), vec![(0, 2)]);
    }
}
