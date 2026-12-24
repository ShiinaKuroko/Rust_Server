//! 角色已学技能表（`actor_skills`）DAO。

use rusqlite::{params, OptionalExtension};

use crate::{Database, DbResult};

/// 一条已学技能记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorSkillRecord {
    pub skill_id: u16,
    pub level: u16,
    pub use_count: u16,
}

/// 读取角色全部已学技能，按 `skill_id` 升序排列（便于稳定填充 `0x1007` 的 65 个槽位）。
pub fn load_all(database: &Database, actor_id: i32) -> DbResult<Vec<ActorSkillRecord>> {
    let mut statement = database.connection().prepare(
        "SELECT skill_id, level, use_count
         FROM actor_skills
         WHERE actor_id = ?1 AND level > 0
         ORDER BY skill_id ASC",
    )?;
    let rows = statement.query_map(params![actor_id], |row| {
        Ok(ActorSkillRecord {
            skill_id: row.get::<_, i64>(0)? as u16,
            level: row.get::<_, i64>(1)? as u16,
            use_count: row.get::<_, i64>(2)? as u16,
        })
    })?;
    rows.collect()
}

/// 查询角色某个技能的当前已学等级；未学返回 0。
pub fn get_level(database: &Database, actor_id: i32, skill_id: u16) -> DbResult<u16> {
    let level: Option<i64> = database
        .connection()
        .query_row(
            "SELECT level FROM actor_skills WHERE actor_id = ?1 AND skill_id = ?2",
            params![actor_id, i64::from(skill_id)],
            |row| row.get(0),
        )
        .optional()?;
    Ok(level.unwrap_or(0).max(0) as u16)
}

/// 写入或更新角色某个技能的等级与使用次数。
pub fn upsert(
    database: &Database,
    actor_id: i32,
    skill_id: u16,
    level: u16,
    use_count: u16,
) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_skills (actor_id, skill_id, level, use_count)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(actor_id, skill_id) DO UPDATE SET
            level = excluded.level,
            use_count = excluded.use_count",
        params![
            actor_id,
            i64::from(skill_id),
            i64::from(level),
            i64::from(use_count),
        ],
    )?;
    Ok(())
}

/// 查询角色是否已解锁指定终极技能的卷轴学习权限。
pub fn is_unlocked(database: &Database, actor_id: i32, skill_id: u16) -> DbResult<bool> {
    let found: Option<i64> = database
        .connection()
        .query_row(
            "SELECT 1 FROM actor_skill_unlocks WHERE actor_id = ?1 AND skill_id = ?2",
            params![actor_id, i64::from(skill_id)],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

/// 解锁指定终极技能的学习权限（幂等）。
pub fn unlock(database: &Database, actor_id: i32, skill_id: u16) -> DbResult<()> {
    database.connection().execute(
        "INSERT OR IGNORE INTO actor_skill_unlocks (actor_id, skill_id)
         VALUES (?1, ?2)",
        params![actor_id, i64::from(skill_id)],
    )?;
    Ok(())
}

/// 列出角色已解锁学习权限的全部终极技能 ID（升序）。
pub fn list_unlocked(database: &Database, actor_id: i32) -> DbResult<Vec<u16>> {
    let mut statement = database.connection().prepare(
        "SELECT skill_id FROM actor_skill_unlocks WHERE actor_id = ?1 ORDER BY skill_id ASC",
    )?;
    let rows = statement.query_map(params![actor_id], |row| Ok(row.get::<_, i64>(0)? as u16))?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::memory_database;
    use hx2_proto::contracts_db::{SActorUpdate_Set, SAreaUserAdd_Set};

    fn seed_actor(database: &Database, actor_id: i32) {
        let mut user = SAreaUserAdd_Set::default();
        user.lUserID = 1;
        crate::text_to_fixed_bytes("skill_tester", &mut user.UserName);
        crate::text_to_fixed_bytes("pwd", &mut user.szPermitPwd);
        crate::user::create(database, &user).unwrap();

        let mut actor = SActorUpdate_Set::default();
        actor.lUserID = 1;
        actor.lActorID = actor_id;
        crate::text_to_fixed_bytes("技能测试", &mut actor.szName);
        crate::actor::save(database, &actor).unwrap();
    }

    #[test]
    fn upsert_load_all_and_get_level_roundtrip() {
        let database = memory_database();
        seed_actor(&database, 101);

        assert_eq!(get_level(&database, 101, 41).unwrap(), 0);
        assert!(load_all(&database, 101).unwrap().is_empty());

        upsert(&database, 101, 41, 1, 0).unwrap();
        upsert(&database, 101, 14, 2, 5).unwrap();
        upsert(&database, 101, 41, 3, 12).unwrap();

        assert_eq!(get_level(&database, 101, 41).unwrap(), 3);
        assert_eq!(
            load_all(&database, 101).unwrap(),
            vec![
                ActorSkillRecord {
                    skill_id: 14,
                    level: 2,
                    use_count: 5,
                },
                ActorSkillRecord {
                    skill_id: 41,
                    level: 3,
                    use_count: 12,
                },
            ]
        );
    }

    #[test]
    fn unlock_is_idempotent_and_lists_sorted() {
        let database = memory_database();
        seed_actor(&database, 102);

        assert!(!is_unlocked(&database, 102, 93).unwrap());
        assert!(list_unlocked(&database, 102).unwrap().is_empty());

        unlock(&database, 102, 94).unwrap();
        unlock(&database, 102, 93).unwrap();
        unlock(&database, 102, 93).unwrap();

        assert!(is_unlocked(&database, 102, 93).unwrap());
        assert!(is_unlocked(&database, 102, 94).unwrap());
        assert!(!is_unlocked(&database, 102, 91).unwrap());
        assert_eq!(list_unlocked(&database, 102).unwrap(), vec![93, 94]);
    }
}
