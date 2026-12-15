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
    /// 饥饿度 0..=100：**0 = 饱腹，100 = 饿昏**（用户 2026-12-12 定稿）。
    ///
    /// 方向容易搞反：数值越大越饿。召唤 +5、骑乘中每满 5 分钟 +1、
    /// 喂大豆 -1、晖明丹清零；到 90 无法再召唤。
    ///
    /// 骑乘中的 +1 **只按本次骑乘时长算**，下马后这次的计时作废（用户 2026-12-13 定），
    /// 但饥饿度数值本身是持久属性，不会因为下马变回 0。
    pub hunger: u32,
    /// 坐骑经验。
    pub exp: u32,
    /// 亲密度。
    pub intimacy: u32,
    /// 亲密度**已结算到的档位**（0..=6）。
    ///
    /// 6 个门槛 1000 / 2000 / 4000 / 8000 / 16000 / 32000 各对应一个技能，
    /// 跨过一个门槛鉴定一次；tier 就是「跨过了几个」。
    ///
    /// 必须独立存，不能拿 intimacy 反推：丹顶红会把 intimacy 降回上一档的上界，
    /// 反推会让已经鉴定过的档位被重新鉴定一遍（实际变成了刷技能）。
    pub intimacy_tier: u32,
    /// 已领悟的坐骑技能，GBK 字节串，空 = 还没有。
    pub skills: Vec<u8>,
    /// 解封时间（毫秒）。
    pub unsealed_at: i64,
    /// 解封用的灵珠模板 ID，便于反查是哪一档。
    pub orb_template: i64,
    /// 亲密度结算的「零头」毫秒数（0 <= riding_ms < 5 分钟）。
    ///
    /// 亲密度要**跨上下马累计**（用户 2026-12-13 定），所以每次下马都得把
    /// 没凑满一个 5 分钟的余数存在这里，下次上马接着攒。
    /// 饥饿度不需要这个：它只算单次骑乘，下马即作废。
    pub riding_ms: u32,
}

impl Default for MountRecord {
    fn default() -> Self {
        Self {
            occupation: 1,
            ride_level: 1,
            lifespan: 50,
            // 刚解封是饱的（0 = 饱腹）。
            hunger: 0,
            exp: 0,
            intimacy: 0,
            intimacy_tier: 0,
            skills: Vec::new(),
            unsealed_at: 0,
            orb_template: 0,
            riding_ms: 0,
        }
    }
}

/// 读一个角色的坐骑，没有就返回 None。
pub fn load(database: &Database, actor_id: i32) -> DbResult<Option<MountRecord>> {
    database
        .connection()
        .query_row(
            "SELECT occupation, ride_level, lifespan, hunger, exp, intimacy, skills,
                    unsealed_at, orb_template, riding_ms, intimacy_tier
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
                    riding_ms: row.get::<_, i64>(9)? as u32,
                    intimacy_tier: row.get::<_, i64>(10)? as u32,
                })
            },
        )
        .optional()
}

/// 整行覆盖写。
pub fn save(database: &Database, actor_id: i32, record: &MountRecord) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_mounts (actor_id, occupation, ride_level, lifespan, hunger, exp,
                                   intimacy, skills, unsealed_at, orb_template, riding_ms,
                                   intimacy_tier)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(actor_id) DO UPDATE SET
            occupation = excluded.occupation, ride_level = excluded.ride_level,
            lifespan = excluded.lifespan, hunger = excluded.hunger,
            exp = excluded.exp, intimacy = excluded.intimacy, skills = excluded.skills,
            unsealed_at = excluded.unsealed_at, orb_template = excluded.orb_template,
            riding_ms = excluded.riding_ms, intimacy_tier = excluded.intimacy_tier",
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
            i64::from(record.riding_ms),
            i64::from(record.intimacy_tier),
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

/// 读取角色级骑术经验（跟人物走，更换/封印/坐骑死亡均不清空）。
pub fn load_ride_skill_exp(database: &Database, actor_id: i32) -> DbResult<u32> {
    let value = database
        .connection()
        .query_row(
            "SELECT ride_skill_exp FROM actors WHERE actor_id = ?1",
            params![actor_id],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .unwrap_or(0);
    Ok(value.max(0) as u32)
}

/// 写入角色级骑术经验。
pub fn save_ride_skill_exp(database: &Database, actor_id: i32, exp: u32) -> DbResult<()> {
    database.connection().execute(
        "UPDATE actors SET ride_skill_exp = ?2 WHERE actor_id = ?1",
        params![actor_id, i64::from(exp)],
    )?;
    Ok(())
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
