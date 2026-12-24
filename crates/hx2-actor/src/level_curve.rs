//! 等级基础曲线（`docs/HX2/数值体系-V1.md` 第 1 节）。
//!
//! 1 级与 120 级两个端点定死，中间线性插值，四职业各自一套：
//!
//! ```text
//! 基础(lv) = 基础(1) + (基础(120) - 基础(1)) * (lv - 1) / 119
//! ```
//!
//! 法术值基础随等级线性插值（1 级保持官方四点 181/229/181/169；120 级 3600/9800/7800/7200）。
//! 战士法术攻击的等级基础恒为 0，那 2.5 点是初始 5 点智力换来的，算在五维贡献里。

/// 最高等级。
pub const MAX_LEVEL: u32 = 120;

/// 职业编号：战士。
pub const JOB_WARRIOR: u32 = 1;
/// 职业编号：法师。
pub const JOB_MAGE: u32 = 2;
/// 职业编号：幻师。
pub const JOB_PRIEST: u32 = 3;
/// 职业编号：暗巫。
pub const JOB_WARLOCK: u32 = 4;

/// 一点五维在 1 级与 120 级之间的插值端点。
#[derive(Clone, Copy, Debug, PartialEq)]
struct Endpoints {
    at_1: f64,
    at_120: f64,
}

impl Endpoints {
    const fn new(at_1: f64, at_120: f64) -> Self {
        Self { at_1, at_120 }
    }

    fn at(&self, level: u32) -> f64 {
        let level = level.clamp(1, MAX_LEVEL);
        if level <= 1 {
            return self.at_1;
        }
        self.at_1 + (self.at_120 - self.at_1) * f64::from(level - 1) / f64::from(MAX_LEVEL - 1)
    }
}

/// 一个职业的五条等级基础曲线。
#[derive(Clone, Copy, Debug)]
struct JobCurve {
    hp: Endpoints,
    attack: Endpoints,
    magic_attack: Endpoints,
    physical_defense: Endpoints,
    magic_defense: Endpoints,
    mana: Endpoints,
}

const WARRIOR: JobCurve = JobCurve {
    hp: Endpoints::new(383.0, 16_387.0),
    attack: Endpoints::new(2.5, 2_187.0),
    magic_attack: Endpoints::new(0.0, 0.0),
    physical_defense: Endpoints::new(1.0, 1_903.0),
    magic_defense: Endpoints::new(0.5, 958.0),
    mana: Endpoints::new(181.0, 3_600.0),
};

const MAGE: JobCurve = JobCurve {
    hp: Endpoints::new(327.0, 12_143.0),
    attack: Endpoints::new(2.0, 1_643.0),
    magic_attack: Endpoints::new(0.0, 2_194.0),
    physical_defense: Endpoints::new(1.0, 961.0),
    magic_defense: Endpoints::new(0.5, 1_659.0),
    mana: Endpoints::new(229.0, 9_800.0),
};

const PRIEST: JobCurve = JobCurve {
    hp: Endpoints::new(356.0, 14_758.0),
    attack: Endpoints::new(6.0, 1_476.0),
    magic_attack: Endpoints::new(0.0, 1_747.0),
    physical_defense: Endpoints::new(1.0, 962.0),
    magic_defense: Endpoints::new(0.5, 648.0),
    mana: Endpoints::new(181.0, 7_800.0),
};

const WARLOCK: JobCurve = JobCurve {
    hp: Endpoints::new(326.0, 14_467.0),
    attack: Endpoints::new(2.0, 1_597.0),
    magic_attack: Endpoints::new(0.0, 1_996.0),
    physical_defense: Endpoints::new(1.0, 967.0),
    magic_defense: Endpoints::new(0.5, 971.0),
    mana: Endpoints::new(169.0, 7_200.0),
};

fn curve_of(job: u32) -> &'static JobCurve {
    match job {
        JOB_MAGE => &MAGE,
        JOB_PRIEST => &PRIEST,
        JOB_WARLOCK => &WARLOCK,
        _ => &WARRIOR,
    }
}

/// 一个等级的基础属性（不含五维、不含装备）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LevelBase {
    /// 生命上限基础。
    pub hp: f64,
    /// 法术值上限基础（随等级线性成长）。
    pub mana: f64,
    /// 物理攻击基础。
    pub attack: f64,
    /// 法术攻击基础（战士恒 0）。
    pub magic_attack: f64,
    /// 物理防御基础。
    pub physical_defense: f64,
    /// 法术防御基础。
    pub magic_defense: f64,
}

/// 取某职业某等级的基础属性。
pub fn level_base(job: u32, level: u32) -> LevelBase {
    let curve = curve_of(job);
    LevelBase {
        hp: curve.hp.at(level),
        mana: curve.mana.at(level),
        attack: curve.attack.at(level),
        magic_attack: curve.magic_attack.at(level),
        physical_defense: curve.physical_defense.at(level),
        magic_defense: curve.magic_defense.at(level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.01, "{a} != {b}");
    }

    #[test]
    fn 一级四个职业的等级基础与官方四点一致() {
        near(level_base(JOB_WARRIOR, 1).hp, 383.0);
        near(level_base(JOB_MAGE, 1).hp, 327.0);
        near(level_base(JOB_PRIEST, 1).hp, 356.0);
        near(level_base(JOB_WARLOCK, 1).hp, 326.0);
        near(level_base(JOB_WARRIOR, 1).attack, 2.5);
        near(level_base(JOB_WARRIOR, 1).physical_defense, 1.0);
        near(level_base(JOB_WARRIOR, 1).magic_defense, 0.5);
    }

    #[test]
    fn 一百二十级命中定稿端点() {
        near(level_base(JOB_WARRIOR, 120).hp, 16_387.0);
        near(level_base(JOB_WARRIOR, 120).attack, 2_187.0);
        near(level_base(JOB_MAGE, 120).magic_attack, 2_194.0);
        near(level_base(JOB_PRIEST, 120).magic_defense, 648.0);
        near(level_base(JOB_WARLOCK, 120).hp, 14_467.0);
    }

    #[test]
    fn 法术值基础随等级线性成长() {
        near(level_base(JOB_WARRIOR, 1).mana, 181.0);
        near(level_base(JOB_MAGE, 1).mana, 229.0);
        near(level_base(JOB_PRIEST, 1).mana, 181.0);
        near(level_base(JOB_WARLOCK, 1).mana, 169.0);
        near(level_base(JOB_WARRIOR, 120).mana, 3_600.0);
        near(level_base(JOB_MAGE, 120).mana, 9_800.0);
        near(level_base(JOB_PRIEST, 120).mana, 7_800.0);
        near(level_base(JOB_WARLOCK, 120).mana, 7_200.0);
        let mage_60 = 229.0 + (9_800.0 - 229.0) * 59.0 / 119.0;
        near(level_base(JOB_MAGE, 60).mana, mage_60);
    }

    #[test]
    fn 战士法术攻击等级基础恒为零() {
        near(level_base(JOB_WARRIOR, 1).magic_attack, 0.0);
        near(level_base(JOB_WARRIOR, 120).magic_attack, 0.0);
    }

    #[test]
    fn 中间等级线性插值() {
        // 战士生命 383 -> 16224，60 级 = 383 + (16224-383)*59/119
        let expect = 383.0 + (16_387.0 - 383.0) * 59.0 / 119.0;
        near(level_base(JOB_WARRIOR, 60).hp, expect);
    }

    #[test]
    fn 越界等级被钳制() {
        near(level_base(JOB_WARRIOR, 0).hp, level_base(JOB_WARRIOR, 1).hp);
        near(level_base(JOB_WARRIOR, 999).hp, level_base(JOB_WARRIOR, 120).hp);
    }
}
