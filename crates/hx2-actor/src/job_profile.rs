//! 职业画像与形态系数。
//!
//! **这不是原厂数据。** 原厂没有职业系数：`IConfigDataCenter.h` 的
//! `GetActorBaseProp(int nLevel)` 只有等级一个参数，职业差异全在技能
//! （`SkillV2.res` 的 8 组 Occupation）与武器（斧攻击高、刀配盾防御高）上。
//! 用 `skill.res` 反推的四职业攻击曲线重合度也在 5% 以内。
//!
//! 这张表是为了让四种玩法手感不同而显式化的**设计参数**，也是这套系数的唯一实现
//! （原 Python 计算器 `tools/numcalc/numcalc.py` 已于 2026-11-25 整目录删除）。

pub const JOB_WARRIOR: u32 = 1;  // 职业编号（与 `hx2_proto::selection` 的 job 一致）。
pub const JOB_MAGE: u32 = 2;
pub const JOB_PRIEST: u32 = 3;
pub const JOB_WARLOCK: u32 = 4;

/// 一套比例系数：攻击、生命上限、暴击率。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobProfile {
    pub attack: f64,
    pub hp: f64,
    pub crit: f64,
    pub physical_defense: Option<f64>,  // 物防系数；`None` 表示不额外调整（由装备与 `JOB_PDEF_MULT` 的拉平补偿决定）。
    pub shield: Option<bool>,  // 是否配置盾牌。
}

impl JobProfile {
    const fn new(attack: f64, hp: f64, crit: f64) -> Self {
        Self { attack, hp, crit, physical_defense: None, shield: None }
    }

    const fn with(
        mut self,
        physical_defense: f64,
        shield: bool,
    ) -> Self {
        self.physical_defense = Some(physical_defense);
        self.shield = Some(shield);
        self
    }
}

pub fn job_profile(job: u32) -> JobProfile {  // 职业基础画像（不带形态）。
    match job {
        // 战士：斧 / 刀盾见 `stance_profile`。
        JOB_WARRIOR => JobProfile::new(1.00, 1.00, 1.00),
        // 法师：高法伤、低生命。低物防由「不带盾」自然体现，不再单独压系数。
        JOB_MAGE => JobProfile::new(1.12, 0.86, 1.00),
        // 幻师：属性综合，形态见 `stance_profile`。
        JOB_PRIEST => JobProfile::new(1.00, 1.00, 1.00),
        // 暗巫：本体偏弱，输出由宝宝补足（宝宝未建模）。
        JOB_WARLOCK => JobProfile::new(0.95, 1.00, 1.00),
        _ => JobProfile::new(1.00, 1.00, 1.00),
    }
}

/// 形态编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    Axe,  // 战士：斧，玻璃大炮。
    SwordShield,  // 战士：刀 + 盾，防御输出均衡。
    Attack,  // 幻师：攻击形态，高暴击。
    Physical,  // 幻师：物理形态，高物理输出。
    Heal,  // 幻师：治疗形态，低输出高治疗（治疗量未建模）。
}

impl Stance {
    pub fn as_str(self) -> &'static str {
        match self {
            Stance::Axe => "axe",
            Stance::SwordShield => "shield",
            Stance::Attack => "attack",
            Stance::Physical => "physical",
            Stance::Heal => "heal",
        }
    }

    pub fn parse(job: u32, name: &str) -> Option<Self> {  // 只认属于该职业的形态；职业不匹配返回 `None`。
        let stance = match name {
            "axe" => Stance::Axe,
            "shield" => Stance::SwordShield,
            "attack" => Stance::Attack,
            "physical" => Stance::Physical,
            "heal" => Stance::Heal,
            _ => return None,
        };
        let allowed = match job {
            JOB_WARRIOR => matches!(stance, Stance::Axe | Stance::SwordShield),
            JOB_PRIEST => matches!(stance, Stance::Attack | Stance::Physical | Stance::Heal),
            _ => false,
        };
        allowed.then_some(stance)
    }
}

/// 形态系数。
///
/// `attack` / `hp` / `crit` 是**乘数**，`physical_defense` 与 `shield` 只在战士形态里有意义
/// （斧不带盾、刀盾带盾）。
pub fn stance_profile(stance: Stance) -> JobProfile {
    match stance {
        // 斧：攻击高、物防低、不带盾
        Stance::Axe => JobProfile::new(1.10, 0.95, 1.05).with(0.90, false),
        // 刀 + 盾：攻击略低、血厚、物防高
        Stance::SwordShield => JobProfile::new(0.92, 1.08, 1.00).with(1.18, true),
        // 幻师三形态
        Stance::Attack => JobProfile::new(1.00, 1.00, 1.50),
        Stance::Physical => JobProfile::new(1.15, 1.00, 1.00),
        Stance::Heal => JobProfile::new(0.85, 1.05, 1.00),
    }
}

/// 把职业画像与形态叠起来。
///
/// 形态只在显式选择时生效：官方 1 级锚点（战士 HP 533 / 法师 419 / 幻师 476 / 暗巫 438）
/// 是裸装无形态，默认套形态会破坏锚点。
pub fn combine(job: u32, stance: Option<Stance>) -> JobProfile {
    let base = job_profile(job);
    let Some(stance) = stance else {
        return base;
    };
    let extra = stance_profile(stance);
    JobProfile {
        attack: base.attack * extra.attack,
        hp: base.hp * extra.hp,
        crit: base.crit * extra.crit,
        physical_defense: extra.physical_defense,
        shield: extra.shield,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 默认形态不改变职业系数() {
        let warrior = combine(JOB_WARRIOR, None);
        assert_eq!(warrior.attack, 1.0);
        assert_eq!(warrior.hp, 1.0);
        assert!(warrior.shield.is_none());

        let mage = combine(JOB_MAGE, None);
        assert!((mage.attack - 1.12).abs() < 1e-9);
        assert!((mage.hp - 0.86).abs() < 1e-9);
    }

    #[test]
    fn 斧比刀盾攻高防低() {
        let axe = combine(JOB_WARRIOR, Some(Stance::Axe));
        let shield = combine(JOB_WARRIOR, Some(Stance::SwordShield));
        assert!(axe.attack > shield.attack);
        assert!(axe.hp < shield.hp);
        assert_eq!(axe.shield, Some(false));
        assert_eq!(shield.shield, Some(true));
        assert!(axe.physical_defense.expect("斧有物防系数") < 1.0);
        assert!(shield.physical_defense.expect("刀盾有物防系数") > 1.0);
    }

    #[test]
    fn 幻师攻击形态高暴击() {
        let attack = combine(JOB_PRIEST, Some(Stance::Attack));
        let physical = combine(JOB_PRIEST, Some(Stance::Physical));
        assert!(attack.crit > physical.crit);
        assert!(physical.attack > attack.attack);
    }

    #[test]
    fn 形态必须属于该职业() {
        assert_eq!(Stance::parse(JOB_WARRIOR, "axe"), Some(Stance::Axe));
        assert_eq!(Stance::parse(JOB_PRIEST, "heal"), Some(Stance::Heal));
        // 法师没有斧形态
        assert!(Stance::parse(JOB_MAGE, "axe").is_none());
        // 战士没有治疗形态
        assert!(Stance::parse(JOB_WARRIOR, "heal").is_none());
        assert!(Stance::parse(JOB_WARRIOR, "不存在的形态").is_none());
    }

    #[test]
    fn 未知职业退化成中性() {
        let unknown = combine(99, None);
        assert_eq!(unknown.attack, 1.0);
        assert_eq!(unknown.hp, 1.0);
        assert_eq!(unknown.crit, 1.0);
    }
}
