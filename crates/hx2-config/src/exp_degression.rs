//! 经验递减表（`ExpDegression.cse`）。
//!
//! 表结构：19 列 = `Index` / `Actor Level` / 17 个「级差」列（-15 … 0, 1），
//! 数据 120 行，玩家等级是 **0 基**（表里 0 对应服务端的 1 级）。
//!
//! 语义（用户 2026-11-23 拍板）：**实得经验 = 怪经验 x 倍率 / 1000，最少 1**。
//!
//! 级差越小给得越少，这一条能自证：怪低 7 级以上给 1‰，低 6 级 250‰，
//! 低 3 级到同级都是 1000‰ —— 低等级玩家越级打高级怪不受惩罚，反方向才衰减。
//!
//! ⚠ 最后一列（级差 +1）的实际值是 30~821，**不是千分比**：高等级怪只给 3% 经验
//! 在数值上说不通，怀疑这一列粘的是别的字段（表头第二行只有 18 列，数据行 19 列，
//! 本身就不齐）。所以怪比玩家高时一律按 1000‰ 处理，等联调有实测再改。
//! 只用到负级差与同级的部分是可信的，而刷怪表里绝大多数情况正是这两类。

use crate::table::Table;

/// 级差的下界（表里最左那一列）。
pub const DEGRESSION_MIN: i32 = -15;

/// 每个玩家等级一行、级差 -15..=0 共 16 个倍率。
const DEGRESSION_COLUMNS: usize = 16;

/// 满经验倍率（千分比）。
pub const FULL_PERCENT: i32 = 1000;

/// 一张经验递减表。
#[derive(Debug, Default, Clone)]
pub struct ExpDegressionTable {
    /// `rows[actor_level - 1][diff - DEGRESSION_MIN]` 是千分比。
    rows: Vec<[i32; DEGRESSION_COLUMNS]>,
}

impl ExpDegressionTable {
    /// 从 `ExpDegression.cse` 的解析结果构造。列数不对的行跳过，缺表时是空表。
    pub fn from_table(table: &Table) -> Self {
        let mut rows = Vec::with_capacity(table.rows.len());
        for row in &table.rows {
            // 2 个标签列 + 17 个倍率列。
            if row.cells.len() < 2 + DEGRESSION_COLUMNS {
                continue;
            }
            let mut values = [FULL_PERCENT; DEGRESSION_COLUMNS];
            for (index, value) in values.iter_mut().enumerate() {
                *value = row.cells[2 + index]
                    .trim()
                    .parse::<i32>()
                    .unwrap_or(FULL_PERCENT)
                    .max(1);
            }
            rows.push(values);
        }
        Self { rows }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 某个玩家等级打某等级的怪，经验倍率是多少（千分比，最少 1）。
    ///
    /// 表里没有的等级（超过 120）沿用最后一行；怪比玩家高按 1000。
    pub fn percent(&self, actor_level: u32, monster_level: u32) -> i32 {
        if self.rows.is_empty() {
            return FULL_PERCENT;
        }
        let diff = monster_level as i32 - actor_level as i32;
        if diff > 0 {
            return FULL_PERCENT;
        }
        let column = (diff - DEGRESSION_MIN).clamp(0, DEGRESSION_COLUMNS as i32 - 1) as usize;
        let row = (actor_level as usize)
            .saturating_sub(1)
            .min(self.rows.len() - 1);
        self.rows[row][column]
    }

    /// 按倍率结算一次经验，最少 1。
    pub fn apply(&self, base_exp: i32, actor_level: u32, monster_level: u32) -> i64 {
        if base_exp <= 0 {
            return 0;
        }
        let percent = i64::from(self.percent(actor_level, monster_level));
        (i64::from(base_exp) * percent / 1000).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;

    fn sample() -> ExpDegressionTable {
        // 按真表的形状造 120 行：所有等级用第一行那套倍率（低 6 级 250‰ … 同级 1000‰），
        // 只有最后一行换成真表 120 级的低等级衰减值，用来验证「等级越高、低级怪越不给经验」。
        let header = "索引,玩家等级,,,,,,,,,,,,,,,,\n\
Index,Actor Level,-15,-14,-13,-12,-11,-10,-9,-8,-7,-6,-5,-4,-3,-2,-1,0,1\n";
        let mut text = String::from(header);
        for level in 0..120u32 {
            if level == 119 {
                text.push_str(&format!(
                    "120,119,1,154,231,308,385,462,538,615,692,769,846,923,1000,1000,1000,1000,821\n"
                ));
            } else {
                text.push_str(&format!(
                    "{},{},1,1,1,1,1,1,1,1,1,250,500,750,1000,1000,1000,1000,30\n",
                    level + 1,
                    level
                ));
            }
        }
        ExpDegressionTable::from_table(&table::parse(&text).expect("样本要能解析"))
    }

    #[test]
    fn same_level_is_full_experience() {
        let table = sample();
        assert_eq!(table.percent(1, 1), 1000);
        assert_eq!(table.percent(120, 120), 1000);
    }

    #[test]
    fn lower_monster_is_decayed() {
        let table = sample();
        // 按真表第一行的模式：低 6 级 250‰、低 5 级 500‰、低 4 级 750‰、低 3 级以内 1000‰。
        assert_eq!(table.percent(7, 1), 250);
        assert_eq!(table.percent(6, 1), 500);
        assert_eq!(table.percent(5, 1), 750);
        // 低 1 级不衰减。
        assert_eq!(table.percent(4, 3), 1000);
        // 低于 7 级以上只给 1‰。
        assert_eq!(table.percent(120, 100), 1);
    }

    #[test]
    fn higher_monster_is_not_penalized() {
        // 表里 +1 列是 30，但那一列不可信，代码按 1000 处理。
        let table = sample();
        assert_eq!(table.percent(1, 2), 1000);
        assert_eq!(table.apply(100, 1, 2), 100);
    }

    #[test]
    fn applied_experience_is_never_zero_when_base_is_positive() {
        let table = sample();
        assert_eq!(table.apply(0, 1, 1), 0);
        assert_eq!(table.apply(1, 120, 100), 1);
        assert_eq!(table.apply(333, 1, 1), 333);
    }
}
