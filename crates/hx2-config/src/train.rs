//! 神魔修验常驻成长表（`client/5ec38845_train_add_prop.cse`）。
//!
//! 8 条分支：`1=魔战 2=神战 | 3=魔法 4=神法 | 5=魔幻 6=神幻 | 7=魔暗 8=神暗`。
//! 换算公式：`side == 0 => 0`，否则 `side + 2 * (job - 1)`。

use std::path::Path;

/// 职业 + 神魔道向（0 无 / 1 魔 / 2 神）→ 8 分支 `Occupation`（1..=8）。
pub fn shenmo_occupation(job: u32, side: u32) -> u32 {
    if side == 0 {
        0
    } else {
        side + 2 * job.saturating_sub(1)
    }
}

/// 单个修验分支在某一等级的常驻属性。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrainBranchProp {
    pub strength: i32,
    pub constitution: i32,
    pub intelligence: i32,
    pub spirit: i32,
    pub dexterity: i32,
    pub hp: i32,
    pub mp: i32,
    pub physical_attack: i32,
    pub magic_attack: i32,
    pub physical_defense: i32,
    pub fire_defense: i32,
    pub ice_defense: i32,
    pub lightning_defense: i32,
    pub dark_defense: i32,
    pub title: String,
}

/// 某一修验等级的完整行（升级经验、基础变身时长 + 8 个分支）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrainLevelRow {
    pub level: u32,
    pub need_exp: u32,
    pub duration_minutes: u32,
    pub branches: [TrainBranchProp; 8],
}

/// 1~100 级神魔修验成长表。
#[derive(Debug, Clone, Default)]
pub struct TrainTable {
    rows: Vec<TrainLevelRow>,
}

impl TrainTable {
    pub fn load_file(path: impl AsRef<Path>) -> Option<Self> {
        let content = std::fs::read_to_string(path).ok()?;
        let table = Self::parse_csv(&content);
        if table.is_empty() {
            None
        } else {
            Some(table)
        }
    }

    pub fn parse_csv(text: &str) -> Self {
        let mut rows = Vec::new();
        for line in text.lines().skip(2) {
            let trimmed = line.trim_end_matches('\r');
            if trimmed.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = trimmed.split(',').collect();
            let level = parse_u32(cols.first().copied().unwrap_or(""));
            if level == 0 {
                continue;
            }
            let need_exp = parse_u32(cols.get(1).copied().unwrap_or(""));
            let duration_minutes = parse_u32(cols.get(2).copied().unwrap_or(""));
            let mut branches: [TrainBranchProp; 8] = Default::default();
            for (idx, branch) in branches.iter_mut().enumerate() {
                let start = 3 + idx * 15;
                let get_i = |off: usize| parse_i32(cols.get(start + off).copied().unwrap_or(""));
                *branch = TrainBranchProp {
                    strength: get_i(0),
                    constitution: get_i(1),
                    intelligence: get_i(2),
                    spirit: get_i(3),
                    dexterity: get_i(4),
                    hp: get_i(5),
                    mp: get_i(6),
                    physical_attack: get_i(7),
                    magic_attack: get_i(8),
                    physical_defense: get_i(9),
                    fire_defense: get_i(10),
                    ice_defense: get_i(11),
                    lightning_defense: get_i(12),
                    dark_defense: get_i(13),
                    title: cols.get(start + 14).copied().unwrap_or("").trim().to_string(),
                };
            }
            rows.push(TrainLevelRow {
                level,
                need_exp,
                duration_minutes,
                branches,
            });
        }
        rows.sort_by_key(|row| row.level);
        Self { rows }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn row(&self, level: u32) -> Option<&TrainLevelRow> {
        self.rows
            .binary_search_by_key(&level, |row| row.level)
            .ok()
            .map(|idx| &self.rows[idx])
    }

    pub fn need_exp(&self, level: u32) -> Option<u32> {
        self.row(level).map(|row| row.need_exp)
    }

    pub fn duration_minutes(&self, level: u32) -> Option<u32> {
        self.row(level).map(|row| row.duration_minutes)
    }

    pub fn prop(&self, occ: u32, level: u32) -> Option<&TrainBranchProp> {
        if !(1..=8).contains(&occ) || level == 0 {
            return None;
        }
        self.row(level).map(|row| &row.branches[(occ - 1) as usize])
    }
}

fn parse_u32(raw: &str) -> u32 {
    raw.trim().parse::<u32>().unwrap_or(0)
}

fn parse_i32(raw: &str) -> i32 {
    raw.trim().parse::<i32>().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shenmo_occupation_matches_client_mapping() {
        assert_eq!(shenmo_occupation(1, 0), 0);
        assert_eq!(shenmo_occupation(1, 1), 1);
        assert_eq!(shenmo_occupation(1, 2), 2);
        assert_eq!(shenmo_occupation(2, 1), 3);
        assert_eq!(shenmo_occupation(2, 2), 4);
        assert_eq!(shenmo_occupation(3, 1), 5);
        assert_eq!(shenmo_occupation(3, 2), 6);
        assert_eq!(shenmo_occupation(4, 1), 7);
        assert_eq!(shenmo_occupation(4, 2), 8);
    }

    #[test]
    fn parses_real_train_add_prop_table() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/Scp/client/5ec38845_train_add_prop.cse");
        let table = TrainTable::load_file(&path).expect("应能加载真实 5ec38845_train_add_prop.cse");
        assert_eq!(table.len(), 100);
        assert_eq!(table.need_exp(1), Some(2_000));
        assert_eq!(table.duration_minutes(1), Some(300));
        assert_eq!(table.duration_minutes(40), Some(480));
        let god_warrior_100 = table.prop(2, 100).expect("100 级神道战士");
        assert_eq!(god_warrior_100.constitution, 100);
        assert_eq!(god_warrior_100.hp, 3_560);
    }
}
