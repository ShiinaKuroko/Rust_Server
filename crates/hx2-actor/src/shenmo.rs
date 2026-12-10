//! 神魔（仙魔道）修验等级加成。
//!
//! 数据来源是 QQ华夏「仙魔道」官方逐级表（11 个散点 + 100 级称号），
//! 拟合出的闭式在 11 个点上全部命中：
//!
//! - 生命：`800 + 100 * (lv / 10)`
//! - 攻击：`62 + 5 * (lv / 20)`
//! - 防御：`13 + 0.37 * lv`（官方只给散点，这里四舍五入）
//! - 减伤：`1% + 1% * (lv / 40)`
//!
//! 原 Python 计算器 `tools/numcalc/numcalc.py` 的同名函数已于 2026-11-25 随该目录删除，
//! 现在这里就是唯一实现。

/// 修验等级上限。
pub const SHENMO_MAX_LEVEL: u32 = 100;
/// 1 级神魔的生命加成。
pub const SHENMO_HP_BASE: i32 = 800;
/// 1 级神魔的攻击加成。
pub const SHENMO_ATTACK_BASE: i32 = 62;
/// 防御加成的基础值。
pub const SHENMO_DEFENSE_BASE: f64 = 13.0;
/// 每级防御加成。
pub const SHENMO_DEFENSE_PER_LEVEL: f64 = 0.37;

/// 神魔变身带来的四类加成。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShenmoBonus {
    pub hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub damage_reduce_percent: i32,
}

/// 按修验等级算加成；`0` 表示没变身，全部为 0。
pub fn shenmo_bonus(level: u32) -> ShenmoBonus {
    if level == 0 {
        return ShenmoBonus::default();
    }
    let level = level.min(SHENMO_MAX_LEVEL) as i32;
    ShenmoBonus {
        hp: SHENMO_HP_BASE + 100 * (level / 10),
        attack: SHENMO_ATTACK_BASE + 5 * (level / 20),
        defense: (SHENMO_DEFENSE_BASE + SHENMO_DEFENSE_PER_LEVEL * f64::from(level)).round() as i32,
        damage_reduce_percent: 1 + level / 40,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 一级神魔是八百血六十二攻十三防百分之一减伤() {
        let bonus = shenmo_bonus(1);
        assert_eq!(bonus.hp, 800);
        assert_eq!(bonus.attack, 62);
        assert_eq!(bonus.defense, 13);
        assert_eq!(bonus.damage_reduce_percent, 1);
    }

    #[test]
    fn 满级神魔是一千八百血八十七攻五十防百分之三减伤() {
        let bonus = shenmo_bonus(100);
        assert_eq!(bonus.hp, 1_800);
        assert_eq!(bonus.attack, 87);
        assert_eq!(bonus.defense, 50);
        assert_eq!(bonus.damage_reduce_percent, 3);
    }

    #[test]
    fn 每十级一档生命每二十级一档攻击() {
        assert_eq!(shenmo_bonus(9).hp, 800);
        assert_eq!(shenmo_bonus(10).hp, 900);
        assert_eq!(shenmo_bonus(19).attack, 62);
        assert_eq!(shenmo_bonus(20).attack, 67);
    }

    #[test]
    fn 没变身与超上限都安全() {
        assert_eq!(shenmo_bonus(0), ShenmoBonus::default());
        assert_eq!(shenmo_bonus(200), shenmo_bonus(100));
    }
}
