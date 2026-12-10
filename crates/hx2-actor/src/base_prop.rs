//! 属性基准表（原厂 scp\ActorBaseProp.cse）：按【角色等级】取一行基准值。
//!
//! 结构照 `SrcServer/Include/IConfigDataCenter.h:164-210` 的 SACTOR_BASE_PROP：29 个 int。
//! `EXPLOIT_L_MAX = 85`（同文件 :34），`GetActorBaseProp(nLevel)` 返回 `ActorBaseProp[nLevel - 1]`。
//! nExploitLevel 就是角色等级（ActorPartPeerage.cpp:217-218 写进 enPROP_Base_Level）。
//!
//! **没有职业维度**：1 级战士和 1 级法师基准相同，职业差异走 _Add 层（装备 / 技能 / 初始加点）。
//!
//! 数据不是官方的：发行包 Scp/ 86 个表里没有 actorbaseprop.cse，version.1 客户端也不读 .cse。
//! `server/data/Scp/actorbaseprop.csv` 是前人拟合表（488 行 = 4 职业 × 122 级），
//! 低等级几行官方、高等级系数靠怪表幂律拟合 —— 数值不对时优先怀疑这张表。
//! 未覆盖的原厂列取什么默认值见 from_table 的逐列注释。

use hx2_config::Table;

/// 原厂 EXPLOIT_L_MAX：基表行数上限，即角色等级 1..=85。
pub const BASE_PROP_MAX_LEVEL: u32 = 85;

/// 暴击修正基准值。
///
/// 原厂 nDaed_Fix 的注释是「暴击修正值，与生物的等级有关，所有生物都要使用」，
/// 公式是 暴击率 = 暴击等级 * 1000 / nDaed_Fix + 基准暴击率（Actor.cpp:1632）。
/// 拟合表里没有这一列，取 1000 表示「暴击等级直接就是千分比暴击率」——这是唯一能让
/// 公式退化成恒等映射的取值，数值待客户端实测后校准。
pub const DEFAULT_DEAD_FIX: i32 = 1000;

/// 原厂 SACTOR_BASE_PROP 的一行：某个角色等级对应的全部基准值。
///
/// 字段名后缀 _b 对应原厂的 _B（base，基准值）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActorBaseProp {
    pub level: i32,

    pub hp_max_b: i32,
    pub mp_max_b: i32,
    pub hunger_max_b: i32,

    pub close_a_b: i32,
    pub powder_a_b: i32,
    pub magic_a_b: i32,
    pub builder_a_b: i32,

    pub close_d_b: i32,
    pub powder_d_b: i32,
    pub magic_d_b: i32,
    pub builder_d_b: i32,
    pub all_d_b: i32,

    pub close_dead_b: i32,
    pub powder_dead_b: i32,
    pub magic_dead_b: i32,
    pub builder_dead_b: i32,

    pub close_dead_l_b: i32,
    pub powder_dead_l_b: i32,
    pub magic_dead_l_b: i32,
    pub builder_dead_l_b: i32,

    pub dead_def_b: i32,
    pub dead_add_b: i32,
    pub daed_fix: i32,

    pub hit_b: i32,
    pub miss_b: i32,
    pub speed_b: i32,
    pub a_speed_b: i32,

    pub lucky_count: i32,
}

impl Default for ActorBaseProp {
    fn default() -> Self {
        Self {
            level: 0,
            hp_max_b: 0,
            mp_max_b: 0,
            hunger_max_b: 0,
            close_a_b: 0,
            powder_a_b: 0,
            magic_a_b: 0,
            builder_a_b: 0,
            close_d_b: 0,
            powder_d_b: 0,
            magic_d_b: 0,
            builder_d_b: 0,
            all_d_b: 0,
            close_dead_b: 0,
            powder_dead_b: 0,
            magic_dead_b: 0,
            builder_dead_b: 0,
            close_dead_l_b: 0,
            powder_dead_l_b: 0,
            magic_dead_l_b: 0,
            builder_dead_l_b: 0,
            dead_def_b: 0,
            dead_add_b: 0,
            daed_fix: DEFAULT_DEAD_FIX,
            hit_b: 0,
            miss_b: 0,
            speed_b: 0,
            a_speed_b: 0,
            lucky_count: 0,
        }
    }
}

/// 属性基准表：下标 = 等级 − 1，共 BASE_PROP_MAX_LEVEL 行。
#[derive(Clone, Debug, Default)]
pub struct BasePropTable {
    rows: Vec<ActorBaseProp>,
}

impl BasePropTable {
    /// 从 actorbaseprop.csv 解析结果构造。
    ///
    /// ## 逐列映射（原厂 29 列 ← 拟合表 24 列）
    ///
    /// | 原厂字段 | 拟合表列 | 说明 |
    /// |---|---|---|
    /// | nLevel | Level | 只取 1..=85 |
    /// | nHPMax_B | HPMax_B | |
    /// | nMPMax_B | MPMax_B | |
    /// | nHungerMax_B | HungerMax_B | |
    /// | nClose_A_B | PhysAtk_B | |
    /// | nPowder_A_B | PhysAtk_B | 拟合表没有远程物理列，与近战共用 |
    /// | nMagic_A_B | MagAtk_B | |
    /// | nBuilder_A_B | — | 填 0，攻城伤害由装备/技能给 |
    /// | nClose_D_B | PhysDef_B | |
    /// | nPowder_D_B | PhysDef_B | 同上，与近战共用 |
    /// | nMagic_D_B | MagDef_B | |
    /// | nBuilder_D_B | — | 填 0 |
    /// | nAll_D_B | — | 填 0 |
    /// | 四系 _Dead_B | — | 填 0（暴击率由暴击等级换算出来） |
    /// | 四系 _Dead_L_B | — | 填 0（暴击等级靠装备） |
    /// | nDead_Def_B | — | 填 0 |
    /// | nDead_Add_B | — | 填 0（暴击基础倍率 2.0，公式 (2000+Dead_Hurt)/1000） |
    /// | nDaed_Fix | — | 填 DEFAULT_DEAD_FIX |
    /// | nHit_B | Hit_B | |
    /// | nMiss_B | Miss_B | |
    /// | nSpeed_B | Speed_B | |
    /// | nASpeed_B | ASpeed_B | |
    /// | nLuckyCount | — | 填 0 |
    ///
    /// 拟合表里的六系元素防御（火 / 冰 / 电 / 暗）和五维（力 / 体 / 敏 / 智 / 精）
    /// 在原厂 SACTOR_BASE_PROP 里不存在，直接丢弃。
    pub fn from_table(table: &Table) -> Self {
        // 原厂基表没有职业维度；现有数据是 4 职业，取 OccID 最小的那一个（战士）当基准。
        let mut min_occ = i64::MAX;
        for row in 0..table.row_count() {
            if let Some(occ) = table.numeric(row, "OccID") {
                min_occ = min_occ.min(occ);
            }
        }

        let capacity = BASE_PROP_MAX_LEVEL as usize;
        let mut rows = vec![ActorBaseProp::default(); capacity];
        let mut filled = vec![false; capacity];

        for row in 0..table.row_count() {
            if table.numeric(row, "OccID") != Some(min_occ) {
                continue;
            }
            let Some(level) = table.numeric(row, "Level") else {
                continue;
            };
            if level < 1 || level > BASE_PROP_MAX_LEVEL as i64 {
                continue;
            }
            let index = (level - 1) as usize;
            let phys_atk = table.numeric(row, "PhysAtk_B").unwrap_or(0) as i32;
            let phys_def = table.numeric(row, "PhysDef_B").unwrap_or(0) as i32;
            rows[index] = ActorBaseProp {
                level: level as i32,
                hp_max_b: table.numeric(row, "HPMax_B").unwrap_or(0) as i32,
                mp_max_b: table.numeric(row, "MPMax_B").unwrap_or(0) as i32,
                hunger_max_b: table.numeric(row, "HungerMax_B").unwrap_or(0) as i32,
                close_a_b: phys_atk,
                powder_a_b: phys_atk,
                magic_a_b: table.numeric(row, "MagAtk_B").unwrap_or(0) as i32,
                builder_a_b: 0,
                close_d_b: phys_def,
                powder_d_b: phys_def,
                magic_d_b: table.numeric(row, "MagDef_B").unwrap_or(0) as i32,
                builder_d_b: 0,
                all_d_b: 0,
                close_dead_b: 0,
                powder_dead_b: 0,
                magic_dead_b: 0,
                builder_dead_b: 0,
                close_dead_l_b: 0,
                powder_dead_l_b: 0,
                magic_dead_l_b: 0,
                builder_dead_l_b: 0,
                dead_def_b: 0,
                dead_add_b: 0,
                daed_fix: DEFAULT_DEAD_FIX,
                hit_b: table.numeric(row, "Hit_B").unwrap_or(0) as i32,
                miss_b: table.numeric(row, "Miss_B").unwrap_or(0) as i32,
                speed_b: table.numeric(row, "Speed_B").unwrap_or(0) as i32,
                a_speed_b: table.numeric(row, "ASpeed_B").unwrap_or(0) as i32,
                lucky_count: 0,
            };
            filled[index] = true;
        }

        // 一行有效数据都没有（表缺失 / 列名不匹配）时返回空表，
        // 让上层知道「没有基准值」，而不是拿 85 行全 0 算出 1 点血上限。
        if !filled.iter().any(|value| *value) {
            return Self { rows: Vec::new() };
        }

        // 中间断档时沿用上一行 —— 断成 0 会让角色瞬间 0 血上限，比数值不准危险得多。
        for index in 1..capacity {
            if !filled[index] {
                rows[index] = rows[index - 1];
                rows[index].level = (index + 1) as i32;
            }
        }

        Self { rows }
    }

    /// 直接用现成的行构造（单元测试与「表暂时为空」的场景用）。
    pub fn from_rows(rows: Vec<ActorBaseProp>) -> Self {
        Self { rows }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 该表能覆盖的最高等级（空表返回 0）。
    pub fn max_level(&self) -> i32 {
        self.rows.len() as i32
    }

    /// 取某个等级的基准值。
    ///
    /// 越界时钳到 [1, max_level]：原厂 GetActorBaseProp 是裸下标（C++ 里越界即 UB），
    /// Rust 这里必须安全，而且「低于 1 级按 1 级算、高于上限按满级算」比返回全 0 更符合预期。
    /// 空表返回 ActorBaseProp::default。
    pub fn get(&self, level: i32) -> ActorBaseProp {
        if self.rows.is_empty() {
            return ActorBaseProp::default();
        }
        let index = (level.clamp(1, self.rows.len() as i32) - 1) as usize;
        self.rows[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> BasePropTable {
        let text = [
            "OccID,OccName,Level,Force,Constit,Celerity,Wisdom,Mental,HPMax_B,MPMax_B,HungerMax_B,PhysAtk_B,MagAtk_B,PhysDef_B,MagDef_B,FireDef_B,IceDef_B,ElecDef_B,DarkDef_B,Hit_B,Miss_B,Speed_B,ASpeed_B,Note",
            "职业ID,职业名,等级,力量,体质,敏捷,智力,精神,HP上限基准,MP上限基准,饥饿上限基准,物攻基准,法攻基准,物防基准,法防基准,火防基准,冰防基准,电防基准,暗防基准,命中基准,闪避基准,移速基准,攻速基准,备注",
            "1,战士,1,15,12,8,5,2,533,205,900,10,0,7,8,0,0,0,0,1000,1000,400,1000,",
            "1,战士,2,15,12,8,5,2,606,218,930,10,0,12,12,0,0,0,0,1000,1000,400,1000,",
            "2,法师,1,5,8,9,15,12,300,400,900,0,12,5,9,0,0,0,0,1000,1000,400,1000,",
        ]
        .join("\n");
        let table = hx2_config::table::parse(&text).expect("解析失败");
        BasePropTable::from_table(&table)
    }

    #[test]
    fn table_is_one_dimensional_by_level() {
        let table = sample();
        assert_eq!(table.len(), BASE_PROP_MAX_LEVEL as usize);
        assert_eq!(table.max_level(), 85);
    }

    #[test]
    fn reads_only_the_lowest_occ_id() {
        let table = sample();
        let one = table.get(1);
        assert_eq!(one.hp_max_b, 533, "取战士（OccID 1）的行");
        assert_eq!(one.mp_max_b, 205);
        assert_eq!(one.speed_b, 400);
        assert_eq!(one.a_speed_b, 1000);
        assert_eq!(table.get(2).hp_max_b, 606);
    }

    #[test]
    fn missing_levels_carry_the_previous_row_forward() {
        let table = sample();
        // 样本只有 1、2 级，3 级往后应沿用 2 级而不是变成 0。
        let three = table.get(3);
        assert_eq!(three.hp_max_b, 606);
        assert_eq!(three.level, 3);
    }

    #[test]
    fn out_of_range_level_is_clamped() {
        let table = sample();
        assert_eq!(table.get(0).level, 1);
        assert_eq!(table.get(999).level, BASE_PROP_MAX_LEVEL as i32);
    }

    #[test]
    fn unmapped_columns_get_documented_defaults() {
        let row = sample().get(1);
        assert_eq!(row.builder_a_b, 0, "攻城攻击无数据");
        assert_eq!(row.all_d_b, 0, "全防无数据");
        assert_eq!(row.close_dead_l_b, 0, "暴击等级无数据");
        assert_eq!(row.dead_add_b, 0, "暴伤加成无数据");
        assert_eq!(row.daed_fix, DEFAULT_DEAD_FIX, "暴击修正取默认 1000");
        // 拟合表里没有远程物理列，远程与近战共用 PhysAtk_B。
        assert_eq!(row.powder_a_b, row.close_a_b);
        assert_eq!(row.powder_d_b, row.close_d_b);
    }
}
