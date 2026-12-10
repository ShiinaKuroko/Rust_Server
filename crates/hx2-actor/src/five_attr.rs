//! 五维（力 / 体 / 敏 / 智 / 精）到二级属性的换算，以及 1 到 120 级的成长。
//!
//! 依据 `docs/HX2/数值体系-V1.md` 第 2 节（2026-11-21 定稿）。
//!
//! 原厂 `CActor::RecalculateProp`（`SrcServer/ThingServer/Actor.cpp:1412-1796`）**完全不用五维**：
//! 五维加成在原厂是另算之后塞进 `_Add` 层的。这里把它显式建模。
//!
//! 每点换算（四职业通用）：
//!
//! | 五维 | 效果 |
//! |---|---|
//! | 力量 1 点 | 物理攻击 +0.5，生命 +2 |
//! | 体质 1 点 | 生命 +10，物理防御 +0.5 |
//! | 智力 1 点 | 法术攻击 +0.5，法术暴击 +0.1% |
//! | 精神 1 点 | 法术值 +12，法术防御 +3.8 |
//! | 敏捷 1 点 | 物理暴击 +0.1% |

use crate::level_curve::{MAX_LEVEL, JOB_MAGE, JOB_PRIEST, JOB_WARLOCK, JOB_WARRIOR};

pub const ATTACK_PER_STRENGTH: f64 = 0.5;  // 一点力量提供的物理攻击。
pub const HP_PER_STRENGTH: f64 = 2.0;  // 一点力量提供的生命值。
pub const HP_PER_CONSTITUTION: f64 = 10.0;  // 一点体质提供的生命值。
pub const MAGIC_ATTACK_PER_WISDOM: f64 = 0.5;  // 一点智力提供的法术攻击。
pub const MP_PER_SPIRIT: f64 = 12.0;  // 一点精神提供的法术值。
pub const PHYSICAL_DEFENSE_PER_CONSTITUTION: f64 = 0.5;  // 一点体质提供的物理防御。
pub const MAGIC_DEFENSE_PER_SPIRIT: f64 = 3.8;  // 一点精神提供的法术防御。
pub const CRIT_PER_DEXTERITY: f64 = 0.001;  // 一点敏捷提供的物理暴击率（0.1%）。
pub const MAGIC_CRIT_PER_WISDOM: f64 = 0.001;  // 一点智力提供的法术暴击率（0.1%）。
pub const CRIT_CAP: f64 = 0.40;  // 暴击率上限。
pub const DODGE_BASE: f64 = 0.05;  // 基础闪避率（全职业固定）。
pub const SHAPESHIFT_ATTACK_PER_DEXTERITY: f64 = 1.0;  // 幻师幻化形态下，一点敏捷额外提供的物理攻击。
pub const GROWTH_TOTAL_POINTS: f64 = 650.0;  // 1 级到 120 级一共涨多少点五维。

/// 一个角色的五维（服务端权威值，客户端面板 24 个属性槽里的前 5 个）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FiveAttr {
    pub strength: i32,  // 力量：加物理攻击，并少量加生命值。
    pub constitution: i32,  // 体质：加生命值与物理防御。
    pub dexterity: i32,  // 敏捷：加物理暴击。
    pub wisdom: i32,  // 智力：加法术攻击与法术暴击。
    pub spirit: i32,  // 精神：加法术值与法术防御。
}

/// 五维换算出来的二级属性增量（浮点，面板层直接用）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FiveAttrBonus {
    pub close_a: f64,  // 物理攻击附加。
    pub magic_a: f64,  // 法术攻击附加。
    pub hp_max: f64,  // 生命值上限附加。
    pub mp_max: f64,  // 法术值上限附加。
    pub close_d: f64,  // 物理防御附加。
    pub magic_d: f64,  // 法术防御附加。
    pub close_crit: f64,  // 物理暴击率附加（0~1）。
    pub magic_crit: f64,  // 法术暴击率附加（0~1）。
}

impl FiveAttr {
    pub fn derive(&self) -> FiveAttrBonus {  // 按定稿系数把五维换算成二级属性增量。
        FiveAttrBonus {
            close_a: f64::from(self.strength) * ATTACK_PER_STRENGTH,
            magic_a: f64::from(self.wisdom) * MAGIC_ATTACK_PER_WISDOM,
            hp_max: f64::from(self.strength) * HP_PER_STRENGTH
                + f64::from(self.constitution) * HP_PER_CONSTITUTION,
            mp_max: f64::from(self.spirit) * MP_PER_SPIRIT,
            close_d: f64::from(self.constitution) * PHYSICAL_DEFENSE_PER_CONSTITUTION,
            magic_d: f64::from(self.spirit) * MAGIC_DEFENSE_PER_SPIRIT,
            close_crit: (f64::from(self.dexterity) * CRIT_PER_DEXTERITY).min(CRIT_CAP),
            magic_crit: (f64::from(self.wisdom) * MAGIC_CRIT_PER_WISDOM).min(CRIT_CAP),
        }
    }
}

/// 一个职业的五维成长权重（百分比，五项和为 100）。
///
pub fn growth_weight(job: u32) -> [f64; 5] {  // 顺序：力量 / 体质 / 敏捷 / 智力 / 精神。
    match job {
        JOB_MAGE => [4.0, 12.0, 16.0, 40.0, 28.0],
        JOB_PRIEST => [15.0, 15.0, 33.0, 22.0, 15.0],
        JOB_WARLOCK => [6.0, 22.0, 16.0, 22.0, 34.0],
        JOB_WARRIOR => [42.0, 32.0, 15.0, 0.0, 11.0],
        _ => [42.0, 32.0, 15.0, 0.0, 11.0],
    }
}

pub fn base_five_attr(job: u32) -> FiveAttr {  // 1 级五维（官方四点）。
    match job {
        JOB_MAGE => FiveAttr { strength: 6, constitution: 8, dexterity: 8, wisdom: 18, spirit: 4 },
        JOB_PRIEST => FiveAttr { strength: 10, constitution: 10, dexterity: 12, wisdom: 8, spirit: 6 },
        JOB_WARLOCK => FiveAttr { strength: 6, constitution: 10, dexterity: 8, wisdom: 16, spirit: 8 },
        JOB_WARRIOR => FiveAttr { strength: 15, constitution: 12, dexterity: 8, wisdom: 5, spirit: 2 },
        _ => FiveAttr { strength: 15, constitution: 12, dexterity: 8, wisdom: 5, spirit: 2 },
    }
}

pub fn five_attr_at(job: u32, level: u32) -> FiveAttr {  // 某职业某等级的五维：1 级四点 + 650 点按权重线性摊到 120 级。
    let base = base_five_attr(job);
    let weight = growth_weight(job);
    let level = level.clamp(1, MAX_LEVEL);
    let step = GROWTH_TOTAL_POINTS * f64::from(level.saturating_sub(1)) / f64::from(MAX_LEVEL - 1);
    let add = |index: usize, start: i32| {
        (f64::from(start) + step * weight[index] / 100.0).round() as i32
    };
    FiveAttr {
        strength: add(0, base.strength),
        constitution: add(1, base.constitution),
        dexterity: add(2, base.dexterity),
        wisdom: add(3, base.wisdom),
        spirit: add(4, base.spirit),
    }
}

pub fn dodge_rate() -> f64 {  // 闪避率（基础 5%，等级压制部分由 `combat::level_dodge_bonus` 另加）。
    DODGE_BASE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 一点力量给半攻两点血() {
        let five = FiveAttr { strength: 10, ..FiveAttr::default() };
        let bonus = five.derive();
        assert!((bonus.close_a - 5.0).abs() < 1e-9);
        assert!((bonus.hp_max - 20.0).abs() < 1e-9);
    }

    #[test]
    fn 一级四个职业的面板与官方四点吻合() {
        // 战士 15/12/8/5/2 -> HP 533 / MP 205 / 物攻 10 / 物防 7 / 法防 8
        let cases: [(u32, f64, f64, f64, f64, f64); 4] = [
            (JOB_WARRIOR, 533.0, 205.0, 10.0, 7.0, 8.0),
            (JOB_MAGE, 419.0, 277.0, 5.0, 5.0, 16.0),
            (JOB_PRIEST, 476.0, 253.0, 11.0, 6.0, 23.0),
            (JOB_WARLOCK, 438.0, 265.0, 5.0, 6.0, 31.0),
        ];
        for (job, hp, mp, attack, physical_defense, magic_defense) in cases {
            let base = crate::level_curve::level_base(job, 1);
            let five = five_attr_at(job, 1).derive();
            assert!((base.hp + five.hp_max - hp).abs() < 0.6, "job {job} hp");
            assert!((base.mana + five.mp_max - mp).abs() < 0.6, "job {job} mp");
            assert!((base.attack + five.close_a - attack).abs() < 0.6, "job {job} attack");
            assert!(
                (base.physical_defense + five.close_d - physical_defense).abs() < 0.6,
                "job {job} pdef"
            );
            assert!(
                (base.magic_defense + five.magic_d - magic_defense).abs() < 0.6,
                "job {job} mdef"
            );
        }
    }

    #[test]
    fn 一百二十级五维命中定稿权重() {
        let warrior = five_attr_at(JOB_WARRIOR, 120);
        assert_eq!(warrior.strength, 288);
        assert_eq!(warrior.constitution, 220);
        assert_eq!(warrior.dexterity, 106);
        assert_eq!(warrior.wisdom, 5);
        assert_eq!(warrior.spirit, 74);

        let mage = five_attr_at(JOB_MAGE, 120);
        assert_eq!(mage.strength, 32);
        assert_eq!(mage.wisdom, 278);
        assert_eq!(mage.spirit, 186);

        let priest = five_attr_at(JOB_PRIEST, 120);
        assert_eq!(priest.dexterity, 227);
        assert_eq!(priest.wisdom, 151);

        let warlock = five_attr_at(JOB_WARLOCK, 120);
        assert_eq!(warlock.spirit, 229);
        assert_eq!(warlock.constitution, 153);
    }

    #[test]
    fn 暴击率按敏捷与智力千分之一算且封顶() {
        let five = FiveAttr { dexterity: 300, wisdom: 500, ..FiveAttr::default() };
        let bonus = five.derive();
        assert!((bonus.close_crit - 0.30).abs() < 1e-9);
        assert!((bonus.magic_crit - CRIT_CAP).abs() < 1e-9);
    }

    #[test]
    fn 零五维不产生加成() {
        assert_eq!(FiveAttr::default().derive(), FiveAttrBonus::default());
    }
}
