//! 坐骑表 DAO：解封后的坐骑存档。
//!
//! 一个角色最多一只坐骑（PRIMARY KEY actor_id），这是按 2009 版客户端的
//! 实际行为定的：灵笛/骑灵珠每次右键都查「当前职业 + 等级」这一只，
//! 没有多坐骑切换的入口。
//!
//! 数据来源全部是玩家可见的玩法数值，没有契约结构体可照：
//! 原厂 2009 版没有坐骑系统（`ZCM_qicheng` 在 `hx2_Server_Source_code` 里 0 命中），
//! 所以这一层是我们自己定义的，字段尽量少、够用就行。

use rusqlite::{params, OptionalExtension};

use crate::{DbResult, Database};

/// 一只已解封的坐骑。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountRecord {
    /// 职业：1=逐日（战士）、2=水云（法师）、3=灵犀（幻师）、4=遁血（暗巫）。
    pub occupation: u32,
    /// 骑灵等级 1..5。
    pub ride_level: u32,
    /// 寿命：用一次少一次？当前只记录初始值，扣减规则未定。
    pub lifespan: u32,
    /// 饥饿度 0..100，100 = 饱。
    pub hunger: u32,
    /// 坐骑经验。
    pub exp: u32,
    /// 亲密度。
    pub intimacy: u32,
    /// 已领悟的坐骑技能，GBK 字节串，空 = 还没有。
    pub skills: Vec<u8>,
    /// 解封时间（毫秒）。
    pub unsealed_at: i64,
    /// 解封用的灵珠模板 ID，便于反查是哪一档。
    pub orb_template: i64,
}

impl Default for MountRecord {
    fn default() -> Self {
        Self {
            occupation: 1,
            ride_level: 1,
            lifespan: 50,
            // 刚解封是饱的：饿着肚子不会跟你走。
            hunger: 100,
            exp: 0,
            intimacy: 0,
            skills: Vec::new(),
            unsealed_at: 0,
            orb_template: 0,
        }
    }
}

/// 读一个角色的坐骑，没有就返回 None。
pub fn load(database: &Database, actor_id: i32) -> DbResult<Option<MountRecord>> {
    database
        .connection()
        .query_row(
            "SELECT occupation, ride_level, lifespan, hunger, exp, intimacy, skills,
                    unsealed_at, orb_template
             FROM actor_mounts WHERE actor_id = ?1",
            params![actor_id],
            |row| {
                Ok(MountRecord {
                    occupation: row.get::<_, i64>(0)? as u32,
                    ride_level: row.get::<_, i64>(1)? as u32,
                    lifespan: row.get::<_, i64>(2)? as u32,
                    hunger: row.get::<_, i64>(3)? as u32,
                    exp: row.get::<_, i64>(4)? as u32,
                    intimacy: row.get::<_, i64>(5)? as u32,
                    skills: row.get::<_, Vec<u8>>(6)?,
                    unsealed_at: row.get(7)?,
                    orb_template: row.get(8)?,
                })
            },
        )
        .optional()
}

/// 整行覆盖写。
pub fn save(database: &Database, actor_id: i32, record: &MountRecord) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_mounts (actor_id, occupation, ride_level, lifespan, hunger, exp,
                                   intimacy, skills, unsealed_at, orb_template)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(actor_id) DO UPDATE SET
            occupation = excluded.occupation, ride_level = excluded.ride_level,
            lifespan = excluded.lifespan, hunger = excluded.hunger,
            exp = excluded.exp, intimacy = excluded.intimacy, skills = excluded.skills,
            unsealed_at = excluded.unsealed_at, orb_template = excluded.orb_template",
        params![
            actor_id,
            i64::from(record.occupation),
            i64::from(record.ride_level),
            i64::from(record.lifespan),
            i64::from(record.hunger),
            i64::from(record.exp),
            i64::from(record.intimacy),
            record.skills,
            record.unsealed_at,
            record.orb_template,
        ],
    )?;
    Ok(())
}

/// 删掉一个角色的坐骑（GM 重置用）。
pub fn remove(database: &Database, actor_id: i32) -> DbResult<usize> {
    let changed = database
        .connection()
        .execute("DELETE FROM actor_mounts WHERE actor_id = ?1", params![actor_id])?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_round_trip() {
        let database = Database::open_in_memory().unwrap();
        database
            .connection()
            .execute(
                "INSERT INTO actors (actor_id, user_id, name) VALUES (7, 1, x'41')",
                [],
            )
            .unwrap();
        let record = MountRecord {
            occupation: 4,
            ride_level: 5,
            lifespan: 10,
            orb_template: 14150,
            ..MountRecord::default()
        };
        save(&database, 7, &record).unwrap();
        assert_eq!(load(&database, 7).unwrap(), Some(record));
        assert_eq!(load(&database, 8).unwrap(), None);
        assert_eq!(remove(&database, 7).unwrap(), 1);
        assert_eq!(load(&database, 7).unwrap(), None);
    }
}
