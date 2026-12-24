//! 完整面板（`docs/HX2/数值体系-V1.md` 第 2.3 节）。
//!
//! ```text
//! 生命     = 等级基础生命 + 体质*10 + 力量*2 + 装备 + 神魔
//! 法术值   = 职业基础(181/229/181/169) + 精神*12 + 装备
//! 物理攻击 = 等级基础物攻 + 力量*0.5 + 装备 + 神魔
//! 法术攻击 = 等级基础法攻 + 智力*0.5 + 装备
//! 物理防御 = 等级基础物防 + 体质*0.5 + 装备 + 神魔
//! 法术防御 = 等级基础法防 + 精神*3.8 + 装备 + 神魔
//! 火/冰/电/暗防御 = 法术防御 + 该系词条（面板上法术防御被拆成这四项显示）
//! 物理暴击 = 敏捷*0.1%（上限 40%）
//! 法术暴击 = 智力*0.1%（上限 40%）
//! ```
//!
//! 面板按 min / max 给区间：五维只产生单值，区间全来自装备的 min/max 两列。

use crate::five_attr::{FiveAttr, FiveAttrBonus, SHAPESHIFT_ATTACK_PER_DEXTERITY};
use crate::level_curve::{level_base, JOB_PRIEST};
use crate::shenmo::{ShenmoBonus, TrainPermanentBonus};
use crate::status::StatusBonuses;

/// 幻师幻化形态下物理防御基础值的倍率。
pub const SHAPESHIFT_PHYSICAL_DEFENSE_MULTIPLIER: f64 = 1.4;

/// 装备贡献（白板 + 升级 + 词条 + 宝石，全部折成 min/max 两列）。
///
/// 装备表只给四攻防，**不给生命、不给法术值、不给五维**（8 档 87 件逐件确认）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GearBonus {
    /// 物理攻击 (min, max)。
    pub attack: (f64, f64),
    /// 法术攻击 (min, max)。
    pub magic_attack: (f64, f64),
    /// 物理防御 (min, max)。
    pub physical_defense: (f64, f64),
    /// 法术防御 (min, max)。
    pub magic_defense: (f64, f64),
    /// 生命上限（只来自词条 / 宝石，可正可负，单值）。
    pub hp: f64,
    /// 法术值上限（只来自词条，单值）。
    pub mp: f64,
}

impl GearBonus {
    /// 按件累加另一件装备。
    pub fn add(&mut self, other: &GearBonus) {
        self.attack.0 += other.attack.0;
        self.attack.1 += other.attack.1;
        self.magic_attack.0 += other.magic_attack.0;
        self.magic_attack.1 += other.magic_attack.1;
        self.physical_defense.0 += other.physical_defense.0;
        self.physical_defense.1 += other.physical_defense.1;
        self.magic_defense.0 += other.magic_defense.0;
        self.magic_defense.1 += other.magic_defense.1;
        self.hp += other.hp;
        self.mp += other.mp;
    }
}

/// 算面板需要的全部输入。
#[derive(Clone, Copy, Debug)]
pub struct PanelInput {
    /// 职业 1~4。
    pub job: u32,
    /// 等级 1~120。
    pub level: u32,
    /// 五维（服务端权威值）。
    pub five: FiveAttr,
    /// 装备贡献。
    pub gear: GearBonus,
    /// 神魔加成（没变身传默认值）。
    pub shenmo: ShenmoBonus,
    /// 神魔修验常驻成长（`5ec38845_train_add_prop.cse`，未变身也生效）。
    pub train_permanent: TrainPermanentBonus,
    /// 幻师是否处于幻化形态（只对职业 3 有意义）。
    pub shapeshift: bool,
    /// 临时加减益（攻防药水的状态加成）。没喝药就是默认值。
    pub buff: StatusBonuses,
}

impl Default for PanelInput {
    fn default() -> Self {
        Self {
            job: 1,
            level: 1,
            five: FiveAttr::default(),
            gear: GearBonus::default(),
            shenmo: ShenmoBonus::default(),
            train_permanent: TrainPermanentBonus::default(),
            shapeshift: false,
            buff: StatusBonuses::default(),
        }
    }
}

/// 算好的面板。攻击与防御带区间，其余是单值。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Panel {
    /// 生命上限。
    pub hp_max: f64,
    /// 法术值上限。
    pub mp_max: f64,
    /// 物理攻击 (min, max)。
    pub attack: (f64, f64),
    /// 法术攻击 (min, max)。
    pub magic_attack: (f64, f64),
    /// 物理防御 (min, max)。
    pub physical_defense: (f64, f64),
    /// 法术防御 (min, max)。
    pub magic_defense: (f64, f64),
    /// 火防御 (min, max)。默认等于法术防御，只吃火系词条。
    pub fire_defense: (f64, f64),
    /// 冰防御 (min, max)。
    pub ice_defense: (f64, f64),
    /// 电防御 (min, max)。
    pub lightning_defense: (f64, f64),
    /// 暗防御 (min, max)。
    pub dark_defense: (f64, f64),
    /// 物理暴击率（0~1）。
    pub crit_rate: f64,
    /// 法术暴击率（0~1）。
    pub magic_crit_rate: f64,
}

impl Panel {
    /// 物理攻击中值。
    pub fn attack_mid(&self) -> f64 {
        (self.attack.0 + self.attack.1) / 2.0
    }

    /// 法术攻击中值。
    pub fn magic_attack_mid(&self) -> f64 {
        (self.magic_attack.0 + self.magic_attack.1) / 2.0
    }

    /// 物理防御中值。
    pub fn physical_defense_mid(&self) -> f64 {
        (self.physical_defense.0 + self.physical_defense.1) / 2.0
    }

    /// 法术防御中值。
    pub fn magic_defense_mid(&self) -> f64 {
        (self.magic_defense.0 + self.magic_defense.1) / 2.0
    }

    /// 按技能属性取该用哪一条防御的中值。
    ///
    /// 物理走物理防御，火 / 冰 / 电 / 暗各走自己那一项（面板上本来就是分开显示的四条）。
    pub fn defense_against(&self, element: crate::combat::DamageElement) -> f64 {
        use crate::combat::DamageElement;
        let pair = match element {
            DamageElement::Physical => self.physical_defense,
            DamageElement::Fire => self.fire_defense,
            DamageElement::Ice => self.ice_defense,
            DamageElement::Lightning => self.lightning_defense,
            DamageElement::Dark => self.dark_defense,
        };
        (pair.0 + pair.1) / 2.0
    }

    /// 四系防御中值，按「火 / 冰 / 电 / 暗」顺序。
    pub fn elemental_defense_mid(&self) -> [f64; 4] {
        [
            (self.fire_defense.0 + self.fire_defense.1) / 2.0,
            (self.ice_defense.0 + self.ice_defense.1) / 2.0,
            (self.lightning_defense.0 + self.lightning_defense.1) / 2.0,
            (self.dark_defense.0 + self.dark_defense.1) / 2.0,
        ]
    }
}

/// 按 V1 公式算一份面板（不含状态百分比倍率，供 `build_panel` 和 `build_panel_with_affix` 复用）。
fn build_panel_core(input: &PanelInput) -> Panel {
    let base = level_base(input.job, input.level);
    let effective_five = FiveAttr {
        strength: input.five.strength + input.train_permanent.five.strength,
        constitution: input.five.constitution + input.train_permanent.five.constitution,
        wisdom: input.five.wisdom + input.train_permanent.five.wisdom,
        spirit: input.five.spirit + input.train_permanent.five.spirit,
        dexterity: input.five.dexterity + input.train_permanent.five.dexterity,
    };
    let five: FiveAttrBonus = effective_five.derive();
    let shenmo = input.shenmo;

    let shapeshift = input.shapeshift && input.job == JOB_PRIEST;
    let physical_defense_base = if shapeshift {
        base.physical_defense * SHAPESHIFT_PHYSICAL_DEFENSE_MULTIPLIER
    } else {
        base.physical_defense
    };
    let shapeshift_attack = if shapeshift {
        f64::from(effective_five.dexterity) * SHAPESHIFT_ATTACK_PER_DEXTERITY
    } else {
        0.0
    };

    // 临时加减益（攻防药水）加在「等级基础 + 五维」之后、乘算词条之前。
    let buff = input.buff;
    let attack_single = base.attack
        + five.close_a
        + shapeshift_attack
        + f64::from(shenmo.attack)
        + f64::from(buff.attack);
    let magic_attack_single = base.magic_attack
        + five.magic_a
        + f64::from(shenmo.magic_attack)
        + f64::from(buff.magic_attack);
    let physical_defense_single = physical_defense_base
        + five.close_d
        + f64::from(shenmo.defense)
        + f64::from(buff.physical_defense);
    let magic_defense_single = base.magic_defense
        + five.magic_d
        + f64::from(shenmo.defense)
        + f64::from(buff.magic_defense);
    let magic_defense_pair = (
        magic_defense_single + input.gear.magic_defense.0,
        magic_defense_single + input.gear.magic_defense.1,
    );

    Panel {
        hp_max: base.hp
            + five.hp_max
            + f64::from(input.train_permanent.hp)
            + input.gear.hp
            + f64::from(shenmo.hp)
            + f64::from(buff.hp_max),
        mp_max: base.mana + five.mp_max + f64::from(input.train_permanent.mp) + input.gear.mp,
        attack: (attack_single + input.gear.attack.0, attack_single + input.gear.attack.1),
        magic_attack: (
            magic_attack_single + input.gear.magic_attack.0,
            magic_attack_single + input.gear.magic_attack.1,
        ),
        physical_defense: (
            physical_defense_single + input.gear.physical_defense.0,
            physical_defense_single + input.gear.physical_defense.1,
        ),
        magic_defense: magic_defense_pair,
        fire_defense: magic_defense_pair,
        ice_defense: magic_defense_pair,
        lightning_defense: magic_defense_pair,
        dark_defense: magic_defense_pair,
        crit_rate: five.close_crit,
        magic_crit_rate: five.magic_crit,
    }
}

/// 将状态的百分比加减益（如磐石形态、雷霆之怒、真元、通用被动）应用到最终面板。
fn apply_status_percent(panel: &mut Panel, buff: StatusBonuses) {
    if buff.hp_max_pct != 0 {
        let factor = (1.0 + f64::from(buff.hp_max_pct) / 100.0).max(0.05);
        panel.hp_max *= factor;
    }
    if buff.attack_pct != 0 {
        let factor = (1.0 + f64::from(buff.attack_pct) / 100.0).max(0.05);
        panel.attack = (panel.attack.0 * factor, panel.attack.1 * factor);
    }
    if buff.magic_attack_pct != 0 {
        let factor = (1.0 + f64::from(buff.magic_attack_pct) / 100.0).max(0.05);
        panel.magic_attack = (
            panel.magic_attack.0 * factor,
            panel.magic_attack.1 * factor,
        );
    }
    if buff.physical_defense_pct != 0 {
        let factor = (1.0 + f64::from(buff.physical_defense_pct) / 100.0).max(0.05);
        panel.physical_defense = (
            panel.physical_defense.0 * factor,
            panel.physical_defense.1 * factor,
        );
    }
    if buff.magic_defense_pct != 0 {
        let factor = (1.0 + f64::from(buff.magic_defense_pct) / 100.0).max(0.05);
        panel.magic_defense = (panel.magic_defense.0 * factor, panel.magic_defense.1 * factor);
        panel.fire_defense = (panel.fire_defense.0 * factor, panel.fire_defense.1 * factor);
        panel.ice_defense = (panel.ice_defense.0 * factor, panel.ice_defense.1 * factor);
        panel.lightning_defense =
            (panel.lightning_defense.0 * factor, panel.lightning_defense.1 * factor);
        panel.dark_defense = (panel.dark_defense.0 * factor, panel.dark_defense.1 * factor);
    }
}

/// 按 V1 公式算一份面板。
pub fn build_panel(input: &PanelInput) -> Panel {
    let mut panel = build_panel_core(input);
    apply_status_percent(&mut panel, input.buff);
    panel
}

// ---------------------------------------------------------------------------
// 词条接入（同一类型的代码放在一起：全部词条逻辑都在这一段 + `affix` 模块里）
// ---------------------------------------------------------------------------

/// 带装备词条算一份面板。
///
/// 三段顺序（用户 2026-11-21 定稿）：
/// 1. **五维词条**先并进五维，再走 `FiveAttr::derive` 派生二级属性；
/// 2. **加算词条**并进装备贡献，与装备白字一起进 `build_panel`；
/// 3. **乘算词条**在面板算完之后整体乘。
///
/// 结算期词条（精炼 +7 的致命一击 / 受到伤害降低）不进面板，
/// 由调用方取 `AffixSum::combat_bonus` 在伤害公式里用。
pub fn build_panel_with_affix(input: &PanelInput, affix: &crate::affix::AffixSum) -> Panel {
    if affix.is_empty() {
        return build_panel(input);
    }

    // 1. 五维词条：并进五维，让它走五维系数二次派生
    let bonus = affix.five_bonus();
    let five = FiveAttr {
        strength: input.five.strength + bonus.strength,
        constitution: input.five.constitution + bonus.constitution,
        dexterity: input.five.dexterity + bonus.dexterity,
        wisdom: input.five.wisdom + bonus.wisdom,
        spirit: input.five.spirit + bonus.spirit,
    };

    // 2. 加算词条：并进装备贡献
    let mut gear = input.gear;
    gear.add(&affix.additive_gear());

    let merged = PanelInput { five, gear, ..*input };
    let mut panel = build_panel_core(&merged);

    // 2.5 元素防御词条（火 / 冰 / 电 / 暗）只加自己那一系，其余三系不受影响
    let elemental = affix.elemental_defense();
    panel.fire_defense = (
        panel.fire_defense.0 + elemental[0],
        panel.fire_defense.1 + elemental[0],
    );
    panel.ice_defense = (
        panel.ice_defense.0 + elemental[1],
        panel.ice_defense.1 + elemental[1],
    );
    panel.lightning_defense = (
        panel.lightning_defense.0 + elemental[2],
        panel.lightning_defense.1 + elemental[2],
    );
    panel.dark_defense = (
        panel.dark_defense.0 + elemental[3],
        panel.dark_defense.1 + elemental[3],
    );

    // 3. 乘算词条：面板整体乘
    let multiplier = affix.multiplier();
    if !multiplier.is_identity() {
        panel.hp_max *= multiplier.hp;
        panel.mp_max *= multiplier.mp;
        panel.attack = (
            panel.attack.0 * multiplier.attack,
            panel.attack.1 * multiplier.attack,
        );
        panel.magic_attack = (
            panel.magic_attack.0 * multiplier.magic_attack,
            panel.magic_attack.1 * multiplier.magic_attack,
        );
        panel.physical_defense = (
            panel.physical_defense.0 * multiplier.physical_defense,
            panel.physical_defense.1 * multiplier.physical_defense,
        );
        panel.magic_defense = (
            panel.magic_defense.0 * multiplier.magic_defense,
            panel.magic_defense.1 * multiplier.magic_defense,
        );
        // 四系防御跟法术防御一起吃同一个倍率
        let factor = multiplier.magic_defense;
        panel.fire_defense = (panel.fire_defense.0 * factor, panel.fire_defense.1 * factor);
        panel.ice_defense = (panel.ice_defense.0 * factor, panel.ice_defense.1 * factor);
        panel.lightning_defense =
            (panel.lightning_defense.0 * factor, panel.lightning_defense.1 * factor);
        panel.dark_defense = (panel.dark_defense.0 * factor, panel.dark_defense.1 * factor);
    }

    // 4. 状态百分比加减益（如磐石形态），只应用一次。
    apply_status_percent(&mut panel, input.buff);

    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::five_attr::five_attr_at;
    use crate::level_curve::{JOB_MAGE, JOB_WARRIOR};

    fn input(job: u32, level: u32) -> PanelInput {
        PanelInput { job, level, five: five_attr_at(job, level), ..PanelInput::default() }
    }

    #[test]
    fn 一级战士裸装面板等于官方四点() {
        let panel = build_panel(&input(JOB_WARRIOR, 1));
        assert!((panel.hp_max - 533.0).abs() < 0.6);
        assert!((panel.mp_max - 205.0).abs() < 0.6);
        assert!((panel.attack.0 - 10.0).abs() < 0.6);
        assert!((panel.attack.1 - 10.0).abs() < 0.6);
        assert!((panel.physical_defense.0 - 7.0).abs() < 0.6);
        assert!((panel.magic_defense.0 - 8.0).abs() < 0.6);
        assert!((panel.magic_attack.0 - 2.5).abs() < 0.6);
    }

    #[test]
    fn 一级法师裸装面板等于官方四点() {
        let panel = build_panel(&input(JOB_MAGE, 1));
        assert!((panel.hp_max - 419.0).abs() < 0.6);
        assert!((panel.mp_max - 277.0).abs() < 0.6);
        assert!((panel.attack.0 - 5.0).abs() < 0.6);
        assert!((panel.magic_attack.0 - 9.0).abs() < 0.6);
        assert!((panel.physical_defense.0 - 5.0).abs() < 0.6);
        assert!((panel.magic_defense.0 - 16.0).abs() < 0.6);
    }

    #[test]
    fn 装备只撑区间不改变五维单值() {
        let mut gear = GearBonus::default();
        gear.attack = (100.0, 300.0);
        let mut base_input = input(JOB_WARRIOR, 60);
        let before = build_panel(&base_input);
        base_input.gear = gear;
        let after = build_panel(&base_input);
        assert!((after.attack.0 - before.attack.0 - 100.0).abs() < 1e-9);
        assert!((after.attack.1 - before.attack.1 - 300.0).abs() < 1e-9);
        assert!((after.attack_mid() - (before.attack_mid() + 200.0)).abs() < 1e-9);
    }

    #[test]
    fn 幻师幻化形态加四成物防基础与敏捷攻击() {
        let mut plain = input(3, 120);
        plain.shapeshift = false;
        let mut shifted = input(3, 120);
        shifted.shapeshift = true;
        let a = build_panel(&plain);
        let b = build_panel(&shifted);
        let base = level_base(3, 120).physical_defense;
        assert!((b.physical_defense.0 - a.physical_defense.0 - base * 0.4).abs() < 0.01);
        let dexterity = f64::from(shifted.five.dexterity);
        assert!((b.attack.0 - a.attack.0 - dexterity).abs() < 0.01);
    }

    #[test]
    fn 神魔加成进生命双攻物防法防() {
        let plain = build_panel(&input(JOB_WARRIOR, 60));
        let mut with = input(JOB_WARRIOR, 60);
        with.shenmo = crate::shenmo::shenmo_bonus(50);
        let buffed = build_panel(&with);
        assert!((buffed.hp_max - plain.hp_max - 1_300.0).abs() < 1e-9);
        assert!((buffed.attack.0 - plain.attack.0 - 72.0).abs() < 1e-9);
        assert!((buffed.magic_attack.0 - plain.magic_attack.0 - 72.0).abs() < 1e-9);
        assert!(buffed.mp_max - plain.mp_max < 1e-9);
    }

    #[test]
    fn 一百二十级战士面板落在定稿区间() {
        let panel = build_panel(&input(JOB_WARRIOR, 120));
        // 裸装：16387 + 220*10 + 288*2 = 19163
        assert!((panel.hp_max - 19_163.0).abs() < 1.0);
        // 物攻：2187 + 288*0.5 = 2331
        assert!((panel.attack.0 - 2_331.0).abs() < 1.0);
    }

    #[test]
    fn 四系防御默认等于法术防御() {
        let panel = build_panel(&input(JOB_WARRIOR, 120));
        assert_eq!(panel.fire_defense, panel.magic_defense);
        assert_eq!(panel.ice_defense, panel.magic_defense);
        assert_eq!(panel.lightning_defense, panel.magic_defense);
        assert_eq!(panel.dark_defense, panel.magic_defense);
    }

    #[test]
    fn 按技能属性取对应防御() {
        use crate::combat::DamageElement;
        let mut panel = build_panel(&input(JOB_WARRIOR, 120));
        panel.fire_defense = (1_000.0, 1_400.0);
        panel.ice_defense = (2_000.0, 2_400.0);
        assert!((panel.defense_against(DamageElement::Fire) - 1_200.0).abs() < 1e-9);
        assert!((panel.defense_against(DamageElement::Ice) - 2_200.0).abs() < 1e-9);
        assert!(
            (panel.defense_against(DamageElement::Physical) - panel.physical_defense_mid())
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn 火系词条只加火防御() {
        use crate::affix::{AffixKind, AffixSum};
        let base = build_panel(&input(JOB_WARRIOR, 120));
        let mut affix = AffixSum::new();
        affix.add(AffixKind::FireDefense, 128.0);
        let with = build_panel_with_affix(&input(JOB_WARRIOR, 120), &affix);
        assert!((with.fire_defense.0 - base.fire_defense.0 - 128.0).abs() < 1e-9);
        assert_eq!(with.ice_defense, base.ice_defense);
        assert_eq!(with.lightning_defense, base.lightning_defense);
        assert_eq!(with.dark_defense, base.dark_defense);
    }

    #[test]
    fn 状态百分比加成缩放物攻与双防() {
        let plain = input(JOB_WARRIOR, 120);
        let base = build_panel(&plain);
        let mut with_pct = plain;
        with_pct.buff = StatusBonuses {
            attack_pct: -10,
            physical_defense_pct: 20,
            magic_defense_pct: 20,
            ..StatusBonuses::default()
        };
        let buffed = build_panel(&with_pct);
        assert!((buffed.attack.0 - base.attack.0 * 0.9).abs() < 1e-6);
        assert!((buffed.physical_defense.0 - base.physical_defense.0 * 1.2).abs() < 1e-6);
        assert!((buffed.magic_defense.0 - base.magic_defense.0 * 1.2).abs() < 1e-6);
        assert!((buffed.fire_defense.0 - base.fire_defense.0 * 1.2).abs() < 1e-6);
    }

    #[test]
    fn 状态百分比加成缩放法攻与生命上限含词条() {
        use crate::affix::{AffixKind, AffixSum};
        let mut with_pct = input(JOB_MAGE, 120);
        let mut affix = AffixSum::new();
        affix.add(AffixKind::Hp, 2_000.0);
        affix.add(AffixKind::MagicMaxAttack, 500.0);
        let base = build_panel_with_affix(&with_pct, &affix);
        with_pct.buff = StatusBonuses {
            magic_attack_pct: 40,
            hp_max_pct: 25,
            ..StatusBonuses::default()
        };
        let buffed = build_panel_with_affix(&with_pct, &affix);
        assert!((buffed.hp_max - base.hp_max * 1.25).abs() < 1e-6);
        assert!((buffed.magic_attack.0 - base.magic_attack.0 * 1.4).abs() < 1e-6);
        assert!((buffed.magic_attack.1 - base.magic_attack.1 * 1.4).abs() < 1e-6);
    }

    #[test]
    fn 神魔变身双攻同加且常驻修验五维与血蓝生效() {
        let plain = input(JOB_WARRIOR, 120);
        let base = build_panel(&plain);
        let mut with_shenmo = plain;
        with_shenmo.shenmo = crate::shenmo::shenmo_bonus(20);
        with_shenmo.train_permanent = TrainPermanentBonus {
            five: FiveAttr {
                strength: 10,
                constitution: 20,
                wisdom: 10,
                spirit: 5,
                dexterity: 10,
            },
            hp: 1_000,
            mp: 500,
        };
        let boosted = build_panel(&with_shenmo);
        assert!((boosted.attack.0 - base.attack.0 - 67.0 - 5.0).abs() < 1e-6);
        assert!((boosted.magic_attack.0 - base.magic_attack.0 - 66.0 - 5.0).abs() < 1e-6);
        assert!((boosted.hp_max - base.hp_max - 1_000.0 - 1_000.0 - 220.0).abs() < 1e-6);
        assert!((boosted.mp_max - base.mp_max - 500.0 - 60.0).abs() < 1e-6);
    }
}
