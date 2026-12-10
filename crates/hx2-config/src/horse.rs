//! 职业坐骑表（`Horse.cse`）。
//!
//! 官方这张表只有 12 条 = 4 职业 × 3 个等级档，**不是**「同一只坐骑的四种配色」：
//! 战士 262 / 法师 9961 / 幻师 10232 / 暗巫 10231 是四个完全不同的模型。
//!
//! 客户端 `CActorPart_Ride` 的上骑协议（`0x105f`）第二个 dword 是
//! **外观组索引**，不是资源 ID —— 它去客户端的坐骑外观表里查键，
//! 查不到就静默返回（人物只剩骑乘姿态、脚下空无一物）。
//! version.1 客户端**没有** `horseavatar.cse`，唯一能查的就是本表，
//! 所以组索引只能是 1..12。
//!
//! 组号换算（与旧服务端 `equipment_ride.py` 一致）：
//!
//! ```text
//! 档 0（0~38 级）  → 组 5..8   （本表 19 级档）
//! 档 1（39~59 级） → 组 1..4   （本表 39 级档）
//! 档 2（60+ 级）   → 组 9..12  （本表 69 级档）
//! 组号 = RIDE_TIER_BASE_GROUP[档位] + (职业 - 1)
//! ```
//!
//! 档位门槛取道具侧的真实分界（20 级神灵珠 / 40-50 级骑灵珠 / 60-70 级骑灵珠），
//! 所以 60 级就进档 2，与本表「需要等级 69」并不矛盾 —— 那一列是坐骑的解锁等级，
//! 不是玩家的分档门槛。

use crate::table::Table;

/// 坐骑的一个部件槽（槽号, 资源 ID, 调色板）。
///
/// 槽 30 = 坐骑本体、槽 31 = 坐骑纹路/鞍具；调色板是运行时调色，
/// 静态 PNG 上看不出来（所以档 2 与档 3 纹路 ID 相同、只有调色板不同）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RidePart {
    pub slot: i32,
    pub resource_id: i64,
    pub palette: i32,
}

/// `Horse.cse` 的一行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RideVisual {
    /// 表里的 ID，1..12。**同时也是 `0x105f` 要下发的外观组索引**。
    pub id: i64,
    pub name: String,
    /// 坐骑自身的解锁等级（19 / 39 / 69）。玩家分档不看它，见模块文档。
    pub need_level: i32,
    /// 移动速度档次，本表 12 行全是 -2（真正的速度在 `EffectClient.res` TypeID 52）。
    pub speed_tier: i32,
    pub parts: [RidePart; 2],
    pub description: String,
}

/// 整张职业坐骑表。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HorseTable {
    entries: Vec<RideVisual>,
}

impl HorseTable {
    /// 从已解析的 `Horse.cse` 建表。缺表时返回空表（服务端照常起）。
    pub fn from_table(table: &Table) -> Self {
        let mut entries = Vec::with_capacity(table.row_count());
        for row in 0..table.row_count() {
            let Some(id) = table.numeric(row, "ID") else {
                continue;
            };
            let part = |slot_column: &str, res_column: &str, palette_column: &str| RidePart {
                slot: table
                    .numeric(row, slot_column)
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0),
                resource_id: table.numeric(row, res_column).unwrap_or(0),
                palette: table
                    .numeric(row, palette_column)
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0),
            };
            entries.push(RideVisual {
                id,
                name: table.cell(row, "名字").unwrap_or_default().trim().to_owned(),
                need_level: table
                    .numeric(row, "需要等级")
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0),
                speed_tier: table
                    .numeric(row, "移动速度档次")
                    .and_then(|value| i32::try_from(value).ok())
                    .unwrap_or(0),
                parts: [
                    part("部件号1", "部件1_资源ID", "部件1_调色板"),
                    part("部件号2", "部件2_资源ID", "部件2_调色板"),
                ],
                description: table.cell(row, "描述").unwrap_or_default().trim().to_owned(),
            });
        }
        entries.sort_by_key(|entry| entry.id);
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn all(&self) -> &[RideVisual] {
        &self.entries
    }

    pub fn entry(&self, id: i64) -> Option<&RideVisual> {
        self.entries.iter().find(|entry| entry.id == id)
    }
}

/// 每个档位的「战士（职业 1）」所在外观组。其余职业依次 +1。
pub const RIDE_TIER_BASE_GROUP: [u32; 3] = [5, 1, 9];
/// 进入各档位所需的最低等级。
pub const RIDE_TIER_MIN_LEVEL: [u32; 3] = [0, 39, 60];
/// 职业号取值范围（`ECRT_PROP` 里 6 = 职业：1 战士 / 2 法师 / 3 幻师 / 4 暗巫）。
pub const RIDE_OCCUPATION_MIN: u32 = 1;
pub const RIDE_OCCUPATION_MAX: u32 = 4;
/// version.1 客户端唯一坐骑表的条目上限 —— 组索引越界客户端静默丢包。
pub const RIDE_GROUP_MAX: u32 = 12;

/// 角色等级 → 坐骑档位（0 = 19 级档 / 1 = 39 级档 / 2 = 69 级档）。
pub fn ride_tier_for_level(level: u32) -> usize {
    let mut tier = 0;
    for (index, min_level) in RIDE_TIER_MIN_LEVEL.iter().enumerate() {
        if level >= *min_level {
            tier = index;
        }
    }
    tier
}

/// 「职业 + 等级」→ 应当骑的坐骑外观组（1..12）。
///
/// 这是整套职业坐骑的核心换算，客户端不自己算，全靠服务端下发这个数。
pub fn ride_group_for_character(occupation: u32, level: u32) -> u32 {
    let occupation = occupation.clamp(RIDE_OCCUPATION_MIN, RIDE_OCCUPATION_MAX);
    RIDE_TIER_BASE_GROUP[ride_tier_for_level(level)] + occupation - RIDE_OCCUPATION_MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_boundaries_follow_item_side_split() {
        assert_eq!(ride_tier_for_level(0), 0);
        assert_eq!(ride_tier_for_level(38), 0);
        assert_eq!(ride_tier_for_level(39), 1);
        assert_eq!(ride_tier_for_level(59), 1);
        assert_eq!(ride_tier_for_level(60), 2);
        assert_eq!(ride_tier_for_level(120), 2);
    }

    #[test]
    fn group_matches_horse_table_rows() {
        // Horse.cse 第 11 行是「幻师坐骑 69 级」，组号必须是 11。
        assert_eq!(ride_group_for_character(3, 69), 11);
        // 第 1 行「战士坐骑 39 级」→ 组 1。
        assert_eq!(ride_group_for_character(1, 39), 1);
        // 第 5 行「战士坐骑 19 级」→ 组 5。
        assert_eq!(ride_group_for_character(1, 19), 5);
        // 第 12 行「暗巫坐骑 69 级」→ 组 12。
        assert_eq!(ride_group_for_character(4, 69), 12);
    }

    #[test]
    fn group_stays_inside_client_range() {
        for occupation in RIDE_OCCUPATION_MIN..=RIDE_OCCUPATION_MAX {
            for level in [0u32, 19, 39, 60, 120] {
                let group = ride_group_for_character(occupation, level);
                assert!((1..=RIDE_GROUP_MAX).contains(&group), "组 {group} 越界");
            }
        }
        // 职业号越界时夹紧，不产生表外组号。
        assert_eq!(ride_group_for_character(0, 0), 5);
        assert_eq!(ride_group_for_character(99, 0), 8);
    }
}
