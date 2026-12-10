//! 等级与经验规则：数据源 `server/data/Scp/actorexp.cse`。
//!
//! ## 表结构（实测 124 行 = 2 行表头 + 122 行数据）
//!
//! ```text
//! 序号,等级,经验值,等级经验上限,身上等级金钱上限,仓库等级金钱上限
//! NO,Level,Exp,ExpLimit,HoldMoneyLimit,WareMoneyLimit
//! 1,0,0,630,99999999,99999999
//! 2,1,80,1190,99999999,99999999
//! 3,2,190,2030,99999999,99999999
//! ```
//!
//! 等级范围 0..=122，字段对应 `SActorUpdate_Set`：
//! - `Level`  → `lExploitLevel`（u8；原厂把「经验等级」叫 Exploit，历史上是功勋体系，HX2 沿用字段名）
//! - 累计经验 → `lExploitAll`（i32；`nExploitCur` 在内存对象里）
//!
//! ## 语义未实测确认（重要）
//!
//! `Exp` 与 `ExpLimit` 哪一列是「升级门槛」，**没有实现可以对照**：
//! - 参考服务端源码（另一款游戏）里没有读 `actorexp.cse` 的代码（`ConfigExploit.cpp` 读的是 `scp\\Exploit.cse`，那是功勋/爵位表）；
//! - 客户端伪 C 里搜不到 `actorexp` 字符串；
//! - 前人伪服也没用这张表。
//!
//! 两种候选都与数据自洽，默认用候选 A：
//! - **候选 A（默认，`Exp`）**：升到该等级所需的**累计经验**。依据：1 级怪给 12 经验，
//!   0→1 级门槛 80 = 约 7 只怪，符合新手节奏。
//! - **候选 B（`ExpLimit`）**：0→1 级要 630 = 约 52 只 1 级怪，偏慢。客户端原表从 100 级起
//!   `ExpLimit` 全写成 999,999,999（客户端发行方直接放开了上限），所以这一列在 100 级以后
//!   不再是有效门槛。2026-11-23 起 `actorexp.cse` 直接采用客户端包 652464a6，不再手工补值。
//!
//! 切换候选调 [`LevelTable::with_column`]；实测判据：让客户端升一级，看升级提示与
//! 经验条的满格点是否与所选列吻合。

use hx2_config::Table;

/// 一条等级配置。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelRow {
    pub level: u32,
    pub exp: i64,  // `Exp` 列：候选语义 A（累计升级门槛）。
    pub exp_limit: i64,  // `ExpLimit` 列：候选语义 B（累计升级门槛）。
    pub hold_money_limit: i64,  // `HoldMoneyLimit` 列：该等级身上最多能带的钱（官方 1~120 级都是 99,999,999）。
    pub ware_money_limit: i64,  // `WareMoneyLimit` 列：仓库最多能存的钱。
}

/// 升级门槛取哪一列。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LevelCurve {
    /// 候选 A：`Exp` 列。默认。
    #[default]
    Exp,
    ExpLimit,  // 候选 B：`ExpLimit` 列。
}

impl LevelCurve {
    fn pick(self, row: &LevelRow) -> i64 {
        match self {
            LevelCurve::Exp => row.exp,
            LevelCurve::ExpLimit => row.exp_limit,
        }
    }
}

/// 一次加经验的结算结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelUpOutcome {
    pub from_level: u32,
    pub to_level: u32,
    pub gained_levels: u32,  // 这一次加经验跨过了几级（0 表示没升级）。
    pub experience: i64,  // 结算后的累计经验。
    pub next_threshold: i64,  // 升到下一级还需要的累计经验（已满级时等于当前经验）。
}

impl LevelUpOutcome {
    pub fn leveled_up(&self) -> bool {
        self.gained_levels > 0
    }

    pub fn remaining_to_next(&self) -> i64 {  // 距离下一级还差多少经验（已满级返回 0）。
        (self.next_threshold - self.experience).max(0)
    }
}

/// 等级表：按等级升序的配置，加上「用哪一列当门槛」的选择。
#[derive(Clone, Debug, Default)]
pub struct LevelTable {
    rows: Vec<LevelRow>,
    curve: LevelCurve,
}

impl LevelTable {
    pub fn from_table(table: &Table) -> Self {  // 从 `actorexp.cse` 解析结果构造。缺 `Level` / `Exp` 列时返回空表。
        let mut rows = Vec::with_capacity(table.row_count());
        for row in 0..table.row_count() {
            let Some(level) = table.numeric(row, "Level") else {
                continue;
            };
            let Some(exp) = table.numeric(row, "Exp") else {
                continue;
            };
            let exp_limit = table.numeric(row, "ExpLimit").unwrap_or(exp);
            let hold_money_limit = table
                .numeric(row, "HoldMoneyLimit")
                .unwrap_or(i64::MAX);
            let ware_money_limit = table
                .numeric(row, "WareMoneyLimit")
                .unwrap_or(i64::MAX);
            rows.push(LevelRow {
                level: level.max(0) as u32,
                exp,
                exp_limit,
                hold_money_limit,
                ware_money_limit,
            });
        }
        rows.sort_by_key(|row| row.level);
        Self {
            rows,
            curve: LevelCurve::Exp,
        }
    }

    pub fn with_column(mut self, curve: LevelCurve) -> Self {  // 换一种门槛语义（见模块注释的两个候选）。
        self.curve = curve;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn max_level(&self) -> u32 {  // 最高等级（表里最大的一行；官方是 122）。
        self.rows.last().map(|row| row.level).unwrap_or(0)
    }

    pub fn row(&self, level: u32) -> Option<&LevelRow> {
        self.rows.iter().find(|row| row.level == level)
    }

    pub fn threshold(&self, level: u32) -> Option<i64> {  // 升到 `level` 所需的累计经验。0 级是 0。
        self.row(level).map(|row| self.curve.pick(row))
    }

    pub fn money_limits(&self, level: u32) -> (i64, i64) {  // 该等级身上 / 仓库的金钱上限。等级超出表范围时按最高级算。
        let row = self.row(level).or_else(|| self.rows.last());
        match row {
            Some(row) => (row.hold_money_limit, row.ware_money_limit),
            None => (i64::MAX, i64::MAX),
        }
    }

    /// 结算一次加经验：处理跨级、封顶、负经验（掉经验）三种情况。
    ///
    pub fn apply(&self, from_level: u32, from_experience: i64, amount: i64) -> LevelUpOutcome {  // `from_experience` 是累计经验（对应 `SActorUpdate_Set::lExploitAll`）。
        let max_level = self.max_level();
        let mut level = from_level.min(max_level);
        let mut experience = from_experience.saturating_add(amount).max(0);

        // 经验够了就一直升，直到下一级门槛不够或满级。
        while level < max_level {
            let Some(next) = self.threshold(level + 1) else {
                break;
            };
            if experience < next {
                break;
            }
            level += 1;
        }

        // 掉经验时等级不掉（官方负经验通常只扣经验不降级），这里只把经验截到本级门槛以上。
        if level > 0 {
            if let Some(current) = self.threshold(level) {
                if experience < current {
                    experience = current;
                }
            }
        }

        let next_threshold = if level < max_level {
            self.threshold(level + 1).unwrap_or(experience)
        } else {
            experience
        };

        LevelUpOutcome {
            from_level,
            to_level: level,
            gained_levels: level.saturating_sub(from_level),
            experience,
            next_threshold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_table() -> LevelTable {
        let text = [
            "序号,等级,经验值,等级经验上限,身上等级金钱上限,仓库等级金钱上限",
            "NO,Level,Exp,ExpLimit,HoldMoneyLimit,WareMoneyLimit",
            "1,0,0,630,99999999,99999999",
            "2,1,80,1190,99999999,99999999",
            "3,2,190,2030,99999999,99999999",
        ]
        .join("\n");
        let table = hx2_config::table::parse(&text).expect("解析失败");
        LevelTable::from_table(&table)
    }

    #[test]
    fn reads_level_rows_in_order() {
        let table = sample_table();
        assert_eq!(table.len(), 3);
        assert_eq!(table.max_level(), 2);
        assert_eq!(table.threshold(0), Some(0));
        assert_eq!(table.threshold(1), Some(80));
        assert_eq!(table.threshold(2), Some(190));
    }

    #[test]
    fn gaining_experience_levels_up_once() {
        let table = sample_table();
        let outcome = table.apply(0, 0, 80);
        assert!(outcome.leveled_up());
        assert_eq!(outcome.to_level, 1);
        assert_eq!(outcome.experience, 80);
        assert_eq!(outcome.remaining_to_next(), 110);
    }

    #[test]
    fn one_hit_can_cross_two_levels() {
        let table = sample_table();
        let outcome = table.apply(0, 0, 200);
        assert_eq!(outcome.to_level, 2);
        assert_eq!(outcome.gained_levels, 2);
        assert_eq!(outcome.remaining_to_next(), 0, "已到最高级，不再有下一级");
    }

    #[test]
    fn experience_is_clamped_to_current_level_when_lost() {
        let table = sample_table();
        // 1 级玩家（门槛 80）掉 500 经验，等级不掉，经验截到门槛。
        let outcome = table.apply(1, 500, -500);
        assert_eq!(outcome.to_level, 1);
        assert_eq!(outcome.experience, 80);
    }

    #[test]
    fn switching_curve_uses_exp_limit() {
        let table = sample_table().with_column(LevelCurve::ExpLimit);
        assert_eq!(table.threshold(1), Some(1190));
        let outcome = table.apply(0, 0, 630);
        assert_eq!(outcome.to_level, 0, "按 ExpLimit 列，630 还不够升 1 级");
    }
}