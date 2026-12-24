//! 神魔（仙魔道）修验等级变身加成与常驻属性。
//!
//! 变身 11 阶数值来自 `.1` 客户端 `c1cc1110_status.res` / `06af63ab_effect.res`
//! （`#1473~1500`）：
//! - 生命：`[800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800]`
//! - 物攻：`[62, 62, 67, 67, 72, 72, 77, 77, 82, 82, 87]`
//! - 法攻：`[62, 62, 66, 66, 72, 72, 77, 77, 82, 82, 87]`（3~4 阶为 +66，非 +67）
//! - 防御：`[13, 16, 20, 23, 26, 29, 33, 38, 42, 47, 50]`
//! - 减伤：`[1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3]`

use crate::five_attr::FiveAttr;

/// 修验等级上限。
pub const SHENMO_MAX_LEVEL: u32 = 100;

const SHENMO_TIER_HP: [i32; 11] = [800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800];
const SHENMO_TIER_PATK: [i32; 11] = [62, 62, 67, 67, 72, 72, 77, 77, 82, 82, 87];
const SHENMO_TIER_MATK: [i32; 11] = [62, 62, 66, 66, 72, 72, 77, 77, 82, 82, 87];
const SHENMO_TIER_DEF: [i32; 11] = [13, 16, 20, 23, 26, 29, 33, 38, 42, 47, 50];
const SHENMO_TIER_DR: [i32; 11] = [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3];

/// 神魔变身带来的加成（激活变身状态 `#1473~1500` 时生效）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShenmoBonus {
    pub hp: i32,
    pub attack: i32,
    pub magic_attack: i32,
    pub defense: i32,
    pub damage_reduce_percent: i32,
}

/// 神魔修验常驻加成（来自 `5ec38845_train_add_prop.cse`，未变身也生效）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrainPermanentBonus {
    pub five: FiveAttr,
    pub hp: i32,
    pub mp: i32,
}

/// 计算修验等级对应的变身阶位下标（`0..=10`）。
pub fn shenmo_tier_index(level: u32) -> usize {
    (level.min(SHENMO_MAX_LEVEL) / 10) as usize
}

/// 按修验等级查 `.1` 精确 11 阶变身加成；`0` 表示未变身，全部为 0。
pub fn shenmo_bonus(level: u32) -> ShenmoBonus {
    if level == 0 {
        return ShenmoBonus::default();
    }
    let idx = shenmo_tier_index(level);
    ShenmoBonus {
        hp: SHENMO_TIER_HP[idx],
        attack: SHENMO_TIER_PATK[idx],
        magic_attack: SHENMO_TIER_MATK[idx],
        defense: SHENMO_TIER_DEF[idx],
        damage_reduce_percent: SHENMO_TIER_DR[idx],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 一级神魔是八百血六十二双攻十三防百分之一减伤() {
        let bonus = shenmo_bonus(1);
        assert_eq!(bonus.hp, 800);
        assert_eq!(bonus.attack, 62);
        assert_eq!(bonus.magic_attack, 62);
        assert_eq!(bonus.defense, 13);
        assert_eq!(bonus.damage_reduce_percent, 1);
    }

    #[test]
    fn 三阶神魔精确区分物攻六十七与法攻六十六() {
        let bonus = shenmo_bonus(20);
        assert_eq!(bonus.hp, 1_000);
        assert_eq!(bonus.attack, 67);
        assert_eq!(bonus.magic_attack, 66);
        assert_eq!(bonus.defense, 20);
        assert_eq!(bonus.damage_reduce_percent, 1);
        assert_eq!(shenmo_bonus(39).magic_attack, 66);
    }

    #[test]
    fn 满级神魔是一千八百血八十七双攻五十防百分之三减伤() {
        let bonus = shenmo_bonus(100);
        assert_eq!(bonus.hp, 1_800);
        assert_eq!(bonus.attack, 87);
        assert_eq!(bonus.magic_attack, 87);
        assert_eq!(bonus.defense, 50);
        assert_eq!(bonus.damage_reduce_percent, 3);
    }

    #[test]
    fn 每十级一档生命且超上限安全钳制() {
        assert_eq!(shenmo_bonus(9).hp, 800);
        assert_eq!(shenmo_bonus(10).hp, 900);
        assert_eq!(shenmo_bonus(0), ShenmoBonus::default());
        assert_eq!(shenmo_bonus(200), shenmo_bonus(100));
    }
}
