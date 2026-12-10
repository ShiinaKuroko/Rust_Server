//! 装备词条（`docs/HX2/数值体系-V1.md` 第 3 节）。
//!
//! 计算顺序：五维词条并进五维，加算词条并进裸装面板，面板算完再整体乘百分比；
//! 结算类（暴击率、减伤）不进面板。乘法词条全额累加，不做边际递减（2026-11-21 定）。
//!
//! 效果表里效果 ID = `TypeID * 100 + 序号`，这里按 TypeID 归并成 32 类；
//! 枚举注释括号里的数字就是 TypeID。

use crate::five_attr::FiveAttr;
use crate::panel::GearBonus;

pub const MAX_TIER: u8 = 8;  // 装备档次 1..=8。

/// 词条在计算链上的位置。同一类词条走同一段代码，不混在一起算。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AffixClass {
    Attribute,  // 五维：先并进五维，再按五维系数派生二级属性。
    Additive,  // 加算：直接并进裸装面板。
    Multiplicative,  // 乘算：面板算完之后整体乘。
    Combat,  // 结算：伤害公式里用，不进面板。
}

/// 词条类型。枚举顺序即 [`AffixSum`] 内部的数组下标。
///
/// 注释里括号是效果表的 TypeID，方便与 `temp/pke_dec` 里的原始数据对照。
#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AffixKind {
    Strength = 0,  // 力量（TypeID 1）
    Constitution,  // 体质（TypeID 2）
    Dexterity,  // 敏捷（TypeID 5）
    Wisdom,  // 智力（TypeID 3）
    Spirit,  // 精神（TypeID 4）

    Attack,  // 物理攻击点数（TypeID 6）
    MagicAttack,  // 法术攻击点数（TypeID 16）
    MinAttack,  // 最小物理攻击（TypeID 7）
    MaxAttack,  // 最大物理攻击（TypeID 8）
    MagicMinAttack,  // 最小法术攻击
    MagicMaxAttack,  // 最大法术攻击
    FireAttack,  // 火系法术攻击（TypeID 12）
    IceAttack,  // 冰系法术攻击（TypeID 13）
    LightningAttack,  // 电系法术攻击（TypeID 14）
    DarkAttack,  // 暗系法术攻击（TypeID 15）

    PhysicalDefense,  // 物理防御点数（TypeID 24）
    MagicDefense,  // 法术防御点数（TypeID 26）
    FireDefense,  // 火系法术防御（TypeID 20）
    IceDefense,  // 冰系法术防御（TypeID 21）
    LightningDefense,  // 电系法术防御（TypeID 22）
    DarkDefense,  // 暗系法术防御（TypeID 23）

    Hp,  // 最大生命值点数（TypeID 42）
    Mp,  // 最大法术值点数（TypeID 44）

    AttackPercent,  // 物理攻击百分比（TypeID 9）
    MagicAttackPercent,  // 法术攻击百分比（TypeID 17）
    PhysicalDefensePercent,  // 物理防御百分比（TypeID 25）
    MagicDefensePercent,  // 法术防御百分比（TypeID 27）
    HpPercent,  // 最大生命值百分比（TypeID 43）
    MpPercent,  // 最大法术值百分比（TypeID 45）

    CriticalRate,  // 物理致命一击概率（TypeID 49）：值是百分点
    MagicCriticalRate,  // 法术致命一击概率（TypeID 11）：值是百分点
    DamageReduce,  // 受到伤害降低（TypeID 47）：值是百分点
}

impl AffixKind {
    pub const COUNT: usize = 32;  // 词条总数。

    /// 各词条在效果表里的 `TypeID`（下标 = `AffixKind::index`）。
    ///
    /// 最小/最大法术攻击在效果表里没有独立类别（表里只有 TypeID 16 法术攻击），写 0。
    const TYPE_IDS: [u16; 32] = [
        1, 2, 5, 3, 4,  // 力 体 敏 智 精
        6, 16, 7, 8, 0, 0,  // 物攻 法攻 最小攻 最大攻 最小法攻 最大法攻
        12, 13, 14, 15,  // 火 冰 电 暗 攻击
        24, 26, 20, 21, 22, 23,  // 物防 法防 火 冰 电 暗 防御
        42, 44,  // 生命 法力
        9, 17, 25, 27, 43, 45,  // 物攻% 法攻% 物防% 法防% 生命% 法力%
        49, 11, 47,  // 物暴 法暴 受伤降
    ];

    pub const ALL: [AffixKind; 32] = [  // 全部词条，按枚举顺序。
        AffixKind::Strength,
        AffixKind::Constitution,
        AffixKind::Dexterity,
        AffixKind::Wisdom,
        AffixKind::Spirit,
        AffixKind::Attack,
        AffixKind::MagicAttack,
        AffixKind::MinAttack,
        AffixKind::MaxAttack,
        AffixKind::MagicMinAttack,
        AffixKind::MagicMaxAttack,
        AffixKind::FireAttack,
        AffixKind::IceAttack,
        AffixKind::LightningAttack,
        AffixKind::DarkAttack,
        AffixKind::PhysicalDefense,
        AffixKind::MagicDefense,
        AffixKind::FireDefense,
        AffixKind::IceDefense,
        AffixKind::LightningDefense,
        AffixKind::DarkDefense,
        AffixKind::Hp,
        AffixKind::Mp,
        AffixKind::AttackPercent,
        AffixKind::MagicAttackPercent,
        AffixKind::PhysicalDefensePercent,
        AffixKind::MagicDefensePercent,
        AffixKind::HpPercent,
        AffixKind::MpPercent,
        AffixKind::CriticalRate,
        AffixKind::MagicCriticalRate,
        AffixKind::DamageReduce,
    ];

    pub const fn index(self) -> usize {  // 数组下标。
        self as usize
    }

    /// 词条类型 → 效果表 `TypeID`（`from_type_id` 的反方向）。0 表示效果表里没有对应类别。
    ///
    /// 生成词条时要拿它去效果表反查 ID，所以必须和 `from_type_id` 保持一致；
    /// 改这张表等于改「这类词条长什么样」，改完记得对一遍 `from_type_id`。
    pub const fn type_id(self) -> u16 {
        Self::TYPE_IDS[self.index()]
    }

    pub const fn class(self) -> AffixClass {  // 属于哪一类。
        match self {
            AffixKind::Strength
            | AffixKind::Constitution
            | AffixKind::Dexterity
            | AffixKind::Wisdom
            | AffixKind::Spirit => AffixClass::Attribute,

            AffixKind::Attack
            | AffixKind::MagicAttack
            | AffixKind::MinAttack
            | AffixKind::MaxAttack
            | AffixKind::MagicMinAttack
            | AffixKind::MagicMaxAttack
            | AffixKind::FireAttack
            | AffixKind::IceAttack
            | AffixKind::LightningAttack
            | AffixKind::DarkAttack
            | AffixKind::PhysicalDefense
            | AffixKind::MagicDefense
            | AffixKind::FireDefense
            | AffixKind::IceDefense
            | AffixKind::LightningDefense
            | AffixKind::DarkDefense
            | AffixKind::Hp
            | AffixKind::Mp => AffixClass::Additive,

            AffixKind::AttackPercent
            | AffixKind::MagicAttackPercent
            | AffixKind::PhysicalDefensePercent
            | AffixKind::MagicDefensePercent
            | AffixKind::HpPercent
            | AffixKind::MpPercent => AffixClass::Multiplicative,

            AffixKind::CriticalRate
            | AffixKind::MagicCriticalRate
            | AffixKind::DamageReduce => AffixClass::Combat,
        }
    }

    pub const fn is_percent(self) -> bool {  // 值是不是百分比（存的是百分点，5 表示 5%）。
        matches!(self.class(), AffixClass::Multiplicative)
            || matches!(
                self,
                AffixKind::CriticalRate | AffixKind::MagicCriticalRate | AffixKind::DamageReduce
            )
    }

    /// 中文名，日志和 GM 输出用。
    pub const fn label(self) -> &'static str {
        match self {
            AffixKind::Strength => "力量",
            AffixKind::Constitution => "体质",
            AffixKind::Dexterity => "敏捷",
            AffixKind::Wisdom => "智力",
            AffixKind::Spirit => "精神",
            AffixKind::Attack => "物理攻击",
            AffixKind::MagicAttack => "法术攻击",
            AffixKind::MinAttack => "最小物理攻击",
            AffixKind::MaxAttack => "最大物理攻击",
            AffixKind::MagicMinAttack => "最小法术攻击",
            AffixKind::MagicMaxAttack => "最大法术攻击",
            AffixKind::FireAttack => "火系攻击",
            AffixKind::IceAttack => "冰系攻击",
            AffixKind::LightningAttack => "电系攻击",
            AffixKind::DarkAttack => "暗系攻击",
            AffixKind::PhysicalDefense => "物理防御",
            AffixKind::MagicDefense => "法术防御",
            AffixKind::FireDefense => "火系防御",
            AffixKind::IceDefense => "冰系防御",
            AffixKind::LightningDefense => "电系防御",
            AffixKind::DarkDefense => "暗系防御",
            AffixKind::Hp => "生命值上限",
            AffixKind::Mp => "法术值上限",
            AffixKind::AttackPercent => "物理攻击%",
            AffixKind::MagicAttackPercent => "法术攻击%",
            AffixKind::PhysicalDefensePercent => "物理防御%",
            AffixKind::MagicDefensePercent => "法术防御%",
            AffixKind::HpPercent => "生命值上限%",
            AffixKind::MpPercent => "法术值上限%",
            AffixKind::CriticalRate => "物理致命",
            AffixKind::MagicCriticalRate => "法术致命",
            AffixKind::DamageReduce => "受到伤害",
        }
    }

    /// 效果表 `TypeID` → 词条类型。
    ///
    /// 只收「数值无条件生效」的 30 个 TypeID（2026-11-21 定稿口径）。
    /// 治疗效果（18/19）、伤害吸收点数（28/29/30）、反弹（31）、每秒回复（34~41）、
    /// 伤害转法力（46）、持续伤害与控制（100~155）、五维百分比（235~239）不进词条体系，
    /// 返回 `None` 由调用方跳过。
    pub fn from_type_id(type_id: u16) -> Option<AffixKind> {
        Some(match type_id {
            1 => AffixKind::Strength,
            2 => AffixKind::Constitution,
            3 => AffixKind::Wisdom,
            4 => AffixKind::Spirit,
            5 => AffixKind::Dexterity,
            6 => AffixKind::Attack,
            7 => AffixKind::MinAttack,
            8 => AffixKind::MaxAttack,
            9 => AffixKind::AttackPercent,
            11 => AffixKind::MagicCriticalRate,
            12 => AffixKind::FireAttack,
            13 => AffixKind::IceAttack,
            14 => AffixKind::LightningAttack,
            15 => AffixKind::DarkAttack,
            16 => AffixKind::MagicAttack,
            17 => AffixKind::MagicAttackPercent,
            20 => AffixKind::FireDefense,
            21 => AffixKind::IceDefense,
            22 => AffixKind::LightningDefense,
            23 => AffixKind::DarkDefense,
            24 => AffixKind::PhysicalDefense,
            25 => AffixKind::PhysicalDefensePercent,
            26 => AffixKind::MagicDefense,
            27 => AffixKind::MagicDefensePercent,
            42 => AffixKind::Hp,
            43 => AffixKind::HpPercent,
            44 => AffixKind::Mp,
            45 => AffixKind::MpPercent,
            47 => AffixKind::DamageReduce,
            49 => AffixKind::CriticalRate,
            _ => return None,
        })
    }
}


/// 五维上限：1 档 +1~2、2 档 +2~3、3 档 +4~5、4 档 +5~6、
/// 5 档 +7~8、6 档 +8~10、7~8 档 +11~12。表里存上限。
const ATTRIBUTE_CAP: [f64; 8] = [2.0, 3.0, 5.0, 6.0, 8.0, 10.0, 12.0, 12.0];
const ATTACK_CAP: [f64; 8] = [4.0, 6.0, 9.0, 12.0, 16.0, 20.0, 26.0, 32.0];  // 攻击 / 四系攻击 / 最小攻击上限，满档 32。
const MAX_ATTACK_CAP: [f64; 8] = [8.0, 12.0, 18.0, 24.0, 32.0, 40.0, 52.0, 64.0];  // 最大攻击上限，满档 64（与最小攻击是两条独立词条）。
const DEFENSE_CAP: [f64; 8] = [16.0, 24.0, 36.0, 48.0, 64.0, 80.0, 104.0, 128.0];  // 防御 / 四系防御上限，满档 128。
const RESOURCE_CAP: [f64; 8] = [32.0, 48.0, 72.0, 96.0, 128.0, 160.0, 208.0, 256.0];  // 生命 / 法力上限，满档 256。
const ATTACK_PERCENT_CAP: [f64; 8] = [1.0, 1.0, 1.0, 3.0, 3.0, 3.0, 5.0, 5.0];  // 攻击类乘算上限：1~3 档 1%、4~6 档 3%、7~8 档 5%。
const DEFENSE_PERCENT_CAP: [f64; 8] = [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];  // 防御类乘算上限：按档次逐档 +1%，1 档 3% → 8 档 10%（用户 2026-11-25 定义）。
const COMBAT_CAP: f64 = 1.0;  // 精炼 +7 两条词条固定 1%，不分档。

/// 某类词条在某档装备上的数值上限。
///
pub fn affix_cap(kind: AffixKind, tier: u8) -> f64 {  // `tier` 会钳到 1..=8。
    let index = usize::from(tier.clamp(1, MAX_TIER)) - 1;
    match kind {
        AffixKind::Strength
        | AffixKind::Constitution
        | AffixKind::Dexterity
        | AffixKind::Wisdom
        | AffixKind::Spirit => ATTRIBUTE_CAP[index],

        AffixKind::MaxAttack | AffixKind::MagicMaxAttack => MAX_ATTACK_CAP[index],

        AffixKind::Attack
        | AffixKind::MagicAttack
        | AffixKind::MinAttack
        | AffixKind::MagicMinAttack
        | AffixKind::FireAttack
        | AffixKind::IceAttack
        | AffixKind::LightningAttack
        | AffixKind::DarkAttack => ATTACK_CAP[index],

        AffixKind::PhysicalDefense
        | AffixKind::MagicDefense
        | AffixKind::FireDefense
        | AffixKind::IceDefense
        | AffixKind::LightningDefense
        | AffixKind::DarkDefense => DEFENSE_CAP[index],

        AffixKind::Hp | AffixKind::Mp => RESOURCE_CAP[index],

        AffixKind::PhysicalDefensePercent | AffixKind::MagicDefensePercent => DEFENSE_PERCENT_CAP[index],

        AffixKind::AttackPercent
        | AffixKind::MagicAttackPercent
        | AffixKind::HpPercent
        | AffixKind::MpPercent => ATTACK_PERCENT_CAP[index],

        AffixKind::CriticalRate
        | AffixKind::MagicCriticalRate
        | AffixKind::DamageReduce => COMBAT_CAP,
    }
}

/// 装备档次分界（使用等级上限）：≤19 一档、≤34 二档、≤49 三档、≤64 四档、
/// ≤79 五档、≤94 六档、≤99 七档，其余八档（见《数值体系-V1》3.4.1）。
const TIER_LEVEL_CAP: [i32; 7] = [19, 34, 49, 64, 79, 94, 99];

/// 装备的「使用等级」→ 装备档次（1..=8）。
///
/// 注意这不是「耐久档次」（每 128 点耐久一档，见 `hx2-world` 的 endure），
/// 两套「档次」同名不同义，混用会算出完全错误的上限。
pub fn tier_of_level(use_level: i32) -> u8 {
    for (index, cap) in TIER_LEVEL_CAP.iter().enumerate() {
        if use_level <= *cap {
            return (index + 1) as u8;
        }
    }
    MAX_TIER
}

/// 把一条词条的数值压进该装备档次允许的上限。
///
/// 生成装备（掉落 / 合成）都必须过这一道：调用方可以「想要多大」，
/// 但最终值由装备档次说了算。
pub fn clamp_value(kind: AffixKind, tier: u8, value: f64) -> f64 {
    let cap = affix_cap(kind, tier);
    if value > cap { cap } else { value }
}

/// 一条词条。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affix {
    pub kind: AffixKind,  // 类型。
    pub value: f64,  // 值（百分比类存百分点）。
}

impl Affix {
    pub const fn new(kind: AffixKind, value: f64) -> Self {  // 造一条词条。
        Self { kind, value }
    }
}

/// 一身装备的词条合计。逐类投影到面板计算链上。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AffixSum {
    values: [f64; AffixKind::COUNT],
}

impl Default for AffixSum {
    fn default() -> Self {
        Self { values: [0.0; AffixKind::COUNT] }
    }
}

impl AffixSum {
    pub fn new() -> Self {  // 空合计。
        Self::default()
    }

    pub fn add(&mut self, kind: AffixKind, value: f64) {  // 累加一条词条。同件幂等由装备生成侧保证，这里只做加法。
        self.values[kind.index()] += value;
    }

    pub fn extend(&mut self, affixes: &[Affix]) {  // 批量累加。
        for affix in affixes {
            self.add(affix.kind, affix.value);
        }
    }

    pub fn get(&self, kind: AffixKind) -> f64 {  // 取某一类的合计。
        self.values[kind.index()]
    }

    pub fn is_empty(&self) -> bool {  // 是不是一条词条都没有。
        self.values.iter().all(|value| *value == 0.0)
    }

    pub fn five_bonus(&self) -> FiveAttr {  // 第一段：五维增量（整数点数，直接加到 [`FiveAttr`] 上）。
        FiveAttr {
            strength: self.get(AffixKind::Strength).round() as i32,
            constitution: self.get(AffixKind::Constitution).round() as i32,
            dexterity: self.get(AffixKind::Dexterity).round() as i32,
            wisdom: self.get(AffixKind::Wisdom).round() as i32,
            spirit: self.get(AffixKind::Spirit).round() as i32,
        }
    }

    /// 第二段：加算词条折成装备贡献。
    ///
    /// 只有 [`AffixKind::MinAttack`] / [`AffixKind::MaxAttack`] 会拉开区间，
    /// 其余单值同时加到 min 与 max。
    pub fn additive_gear(&self) -> GearBonus {
        let attack = self.get(AffixKind::Attack);
        let magic_attack = self.get(AffixKind::MagicAttack);
        let physical_defense = self.get(AffixKind::PhysicalDefense);
        let magic_defense = self.get(AffixKind::MagicDefense);
        GearBonus {
            attack: (
                attack + self.get(AffixKind::MinAttack),
                attack + self.get(AffixKind::MaxAttack),
            ),
            magic_attack: (
                magic_attack + self.get(AffixKind::MagicMinAttack),
                magic_attack + self.get(AffixKind::MagicMaxAttack),
            ),
            physical_defense: (physical_defense, physical_defense),
            magic_defense: (magic_defense, magic_defense),
            hp: self.get(AffixKind::Hp),
            mp: self.get(AffixKind::Mp),
        }
    }

    pub fn multiplier(&self) -> PanelMultiplier {  // 第三段：乘算倍率（1.0 起）。
        PanelMultiplier {
            hp: 1.0 + self.get(AffixKind::HpPercent) / 100.0,
            mp: 1.0 + self.get(AffixKind::MpPercent) / 100.0,
            attack: 1.0 + self.get(AffixKind::AttackPercent) / 100.0,
            magic_attack: 1.0 + self.get(AffixKind::MagicAttackPercent) / 100.0,
            physical_defense: 1.0 + self.get(AffixKind::PhysicalDefensePercent) / 100.0,
            magic_defense: 1.0 + self.get(AffixKind::MagicDefensePercent) / 100.0,
        }
    }

    pub fn combat_bonus(&self) -> CombatBonus {  // 第四段：结算期词条（精炼 +7 的两条，小数形式）。
        CombatBonus {
            crit_rate: self.get(AffixKind::CriticalRate) / 100.0,
            magic_crit_rate: self.get(AffixKind::MagicCriticalRate) / 100.0,
            damage_reduce: self.get(AffixKind::DamageReduce) / 100.0,
        }
    }

    /// 一行汇总，跳过零值。日志和 GM 输出用。
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        for kind in AffixKind::ALL {
            let value = self.get(kind);
            if value == 0.0 {
                continue;
            }
            let suffix = if kind.is_percent() { "%" } else { "" };
            // 「受到伤害」存的是减免量（+1 表示 -1%），显示时翻符号才对得上客户端文案。
            let shown = if kind == AffixKind::DamageReduce { -value } else { value };
            parts.push(format!("{}{:+}{suffix}", kind.label(), shown));
        }
        if parts.is_empty() {
            "（无词条）".to_string()
        } else {
            parts.join(" ")
        }
    }

    pub fn elemental_attack(&self) -> [f64; 4] {  // 四系攻击合计（火 / 冰 / 电 / 暗）。面板暂未接入，等四系基础曲线定稿。
        [
            self.get(AffixKind::FireAttack),
            self.get(AffixKind::IceAttack),
            self.get(AffixKind::LightningAttack),
            self.get(AffixKind::DarkAttack),
        ]
    }

    pub fn elemental_defense(&self) -> [f64; 4] {  // 四系防御合计（火 / 冰 / 电 / 暗）。面板暂未接入，等四系基础曲线定稿。
        [
            self.get(AffixKind::FireDefense),
            self.get(AffixKind::IceDefense),
            self.get(AffixKind::LightningDefense),
            self.get(AffixKind::DarkDefense),
        ]
    }
}

/// 词条在面板层产生的乘算倍率。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelMultiplier {
    pub hp: f64,  // 生命倍率。
    pub mp: f64,  // 法术值倍率。
    pub attack: f64,  // 物理攻击倍率。
    pub magic_attack: f64,  // 法术攻击倍率。
    pub physical_defense: f64,  // 物理防御倍率。
    pub magic_defense: f64,  // 法术防御倍率。
}

impl Default for PanelMultiplier {
    fn default() -> Self {
        Self {
            hp: 1.0,
            mp: 1.0,
            attack: 1.0,
            magic_attack: 1.0,
            physical_defense: 1.0,
            magic_defense: 1.0,
        }
    }
}

impl PanelMultiplier {
    pub fn is_identity(&self) -> bool {  // 是不是全 1（没有乘算词条）。
        *self == Self::default()
    }
}

/// 结算期词条（精炼 +7）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CombatBonus {
    pub crit_rate: f64,  // 物理致命一击概率（0~1 小数）。
    pub magic_crit_rate: f64,  // 法术致命一击概率（0~1 小数）。
    pub damage_reduce: f64,  // 受到伤害降低（0~1 小数）。
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::five_attr::five_attr_at;
    use crate::level_curve::{JOB_MAGE, JOB_WARRIOR};
    use crate::panel::{build_panel_with_affix, PanelInput};

    #[test]
    fn type_id_table_mirrors_from_type_id() {
        // `TYPE_IDS` 是手写表，`from_type_id` 是手写 match：两边一旦漂移，
        // 生成的词条就会被解析成另一类属性（而且不报错），所以必须互相对得上。
        for kind in AffixKind::ALL {
            let type_id = kind.type_id();
            if type_id == 0 {
                continue;  // 效果表里没有独立类别
            }
            assert_eq!(
                AffixKind::from_type_id(type_id),
                Some(kind),
                "{kind:?} 的 TypeID {type_id} 反查不回来"
            );
        }
    }

    #[test]
    fn tier_of_level_follows_the_eight_bands() {
        assert_eq!(tier_of_level(1), 1);
        assert_eq!(tier_of_level(19), 1);
        assert_eq!(tier_of_level(20), 2);
        assert_eq!(tier_of_level(34), 2);
        assert_eq!(tier_of_level(49), 3);
        assert_eq!(tier_of_level(64), 4);
        assert_eq!(tier_of_level(79), 5);
        assert_eq!(tier_of_level(94), 6);
        assert_eq!(tier_of_level(99), 7);
        assert_eq!(tier_of_level(100), 8);
        assert_eq!(tier_of_level(119), 8);
        assert_eq!(tier_of_level(200), 8, "超过八档上限仍是八档");
    }

    #[test]
    fn clamp_value_respects_the_defense_percent_ladder() {
        // 用户口径：3 4 5 6 7 8 9 10，逐档 +1。
        let expected = [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        for (index, cap) in expected.iter().enumerate() {
            let tier = (index + 1) as u8;
            assert_eq!(
                clamp_value(AffixKind::PhysicalDefensePercent, tier, 99.0),
                *cap,
                "第 {tier} 档物防% 上限"
            );
            assert_eq!(clamp_value(AffixKind::MagicDefensePercent, tier, 99.0), *cap);
        }
    }

    #[test]
    fn clamp_value_leaves_values_below_the_cap_alone() {
        assert_eq!(clamp_value(AffixKind::Attack, 8, 5.0), 5.0);
        assert_eq!(clamp_value(AffixKind::Attack, 8, 5.4), 5.4, "不四舍五入，交给调用方决定");
    }

    #[test]
    fn 档位上限表分档对齐用户口径() {
        // 攻击：4 / 6 / 9 / 12 / 16 / 20 / 26 / 32
        assert_eq!(affix_cap(AffixKind::Attack, 1), 4.0);
        assert_eq!(affix_cap(AffixKind::Attack, 8), 32.0);
        // 最大攻击单独一条，满档 64
        assert_eq!(affix_cap(AffixKind::MaxAttack, 8), 64.0);
        // 防御满档 128
        assert_eq!(affix_cap(AffixKind::PhysicalDefense, 8), 128.0);
        assert_eq!(affix_cap(AffixKind::FireDefense, 3), 36.0);
        // 生命法力满档 256
        assert_eq!(affix_cap(AffixKind::Hp, 8), 256.0);
        // 五维 7~8 档才到 11~12
        assert_eq!(affix_cap(AffixKind::Strength, 6), 10.0);
        assert_eq!(affix_cap(AffixKind::Strength, 7), 12.0);
        assert_eq!(affix_cap(AffixKind::Dexterity, 1), 2.0);
        // 乘算 1~3 档 1%、4~6 档 3%、7~8 档 5%
        assert_eq!(affix_cap(AffixKind::AttackPercent, 2), 1.0);
        assert_eq!(affix_cap(AffixKind::AttackPercent, 5), 3.0);
        assert_eq!(affix_cap(AffixKind::AttackPercent, 8), 5.0);
        // 精炼两条固定 1%
        assert_eq!(affix_cap(AffixKind::CriticalRate, 1), 1.0);
        assert_eq!(affix_cap(AffixKind::DamageReduce, 8), 1.0);
        // 越界钳制
        assert_eq!(affix_cap(AffixKind::Attack, 0), 4.0);
        assert_eq!(affix_cap(AffixKind::Attack, 99), 32.0);
    }

    #[test]
    fn 每类词条归到正确的计算阶段() {
        assert_eq!(AffixKind::Strength.class(), AffixClass::Attribute);
        assert_eq!(AffixKind::Attack.class(), AffixClass::Additive);
        assert_eq!(AffixKind::MagicDefense.class(), AffixClass::Additive);
        assert_eq!(AffixKind::HpPercent.class(), AffixClass::Multiplicative);
        assert_eq!(AffixKind::CriticalRate.class(), AffixClass::Combat);
        assert!(AffixKind::AttackPercent.is_percent());
        assert!(!AffixKind::Attack.is_percent());
        // 枚举顺序与能排列一致
        for (index, kind) in AffixKind::ALL.iter().enumerate() {
            assert_eq!(kind.index(), index);
        }
    }

    #[test]
    fn 效果表_typeid_映射到词条类型() {
        assert_eq!(AffixKind::from_type_id(1), Some(AffixKind::Strength));
        assert_eq!(AffixKind::from_type_id(4), Some(AffixKind::Spirit));
        assert_eq!(AffixKind::from_type_id(5), Some(AffixKind::Dexterity));
        assert_eq!(AffixKind::from_type_id(11), Some(AffixKind::MagicCriticalRate));
        assert_eq!(AffixKind::from_type_id(47), Some(AffixKind::DamageReduce));
        assert_eq!(AffixKind::from_type_id(49), Some(AffixKind::CriticalRate));
        // 不进词条体系的 TypeID 一律不认
        for skipped in [10u16, 18, 19, 28, 29, 30, 31, 34, 46, 100, 150, 235] {
            assert_eq!(AffixKind::from_type_id(skipped), None, "TypeID {skipped} 不该进词条体系");
        }
        // 除表里无法术最小/最大攻击分组的两个，每一类都必须能反查到 TypeID
        for kind in AffixKind::ALL {
            if matches!(kind, AffixKind::MagicMinAttack | AffixKind::MagicMaxAttack) {
                continue;
            }
            assert!(
                (1u16..=300).any(|type_id| AffixKind::from_type_id(type_id) == Some(kind)),
                "{kind:?} 没有对应 TypeID"
            );
        }
    }

    #[test]
    fn 五维词条走二次派生而非直接加面板() {
        let mut affix = AffixSum::new();
        affix.add(AffixKind::Strength, 12.0);
        let bonus = affix.five_bonus();
        assert_eq!(bonus.strength, 12);
        // 力量 12 点 = 物攻 +6、生命 +24，都应该由五维派生出来
        let mut input = PanelInput::default();
        input.job = JOB_WARRIOR;
        input.level = 1;
        input.five = five_attr_at(JOB_WARRIOR, 1);
        let plain = crate::panel::build_panel(&input);
        let buffed = build_panel_with_affix(&input, &affix);
        assert!((buffed.attack.0 - plain.attack.0 - 6.0).abs() < 1e-9);
        assert!((buffed.attack.1 - plain.attack.1 - 6.0).abs() < 1e-9);
        assert!((buffed.hp_max - plain.hp_max - 24.0).abs() < 1e-9);
        // 弹到五维词条本身，只有五维与派生属性变，物防没动
        assert!((buffed.physical_defense.0 - plain.physical_defense.0).abs() < 1e-9);
    }

    #[test]
    fn 只有最小最大攻击两条能拉开区间() {
        let mut affix = AffixSum::new();
        affix.add(AffixKind::Attack, 32.0);
        let gear = affix.additive_gear();
        assert_eq!(gear.attack, (32.0, 32.0));

        let mut affix = AffixSum::new();
        affix.add(AffixKind::MinAttack, 32.0);
        assert_eq!(affix.additive_gear().attack, (32.0, 0.0));

        let mut affix = AffixSum::new();
        affix.add(AffixKind::MaxAttack, 64.0);
        assert_eq!(affix.additive_gear().attack, (0.0, 64.0));
    }

    #[test]
    fn 乘算词条的百分点换成倍率且全额累加() {
        let mut affix = AffixSum::new();
        affix.add(AffixKind::AttackPercent, 5.0);
        affix.add(AffixKind::AttackPercent, 5.0);
        affix.add(AffixKind::HpPercent, 5.0);
        let multiplier = affix.multiplier();
        assert!((multiplier.attack - 1.10).abs() < 1e-9);
        assert!((multiplier.hp - 1.05).abs() < 1e-9);
        assert!((multiplier.magic_attack - 1.0).abs() < 1e-9);
        assert!(!multiplier.is_identity());
    }

    #[test]
    fn 精炼七的两条词条折成小数() {
        let mut affix = AffixSum::new();
        affix.add(AffixKind::CriticalRate, 1.0);
        affix.add(AffixKind::DamageReduce, 1.0);
        let combat = affix.combat_bonus();
        assert!((combat.crit_rate - 0.01).abs() < 1e-9);
        assert!((combat.damage_reduce - 0.01).abs() < 1e-9);
    }

    #[test]
    fn 空合计不改面板() {
        let mut input = PanelInput::default();
        input.job = JOB_MAGE;
        input.level = 1;
        input.five = five_attr_at(JOB_MAGE, 1);
        let plain = crate::panel::build_panel(&input);
        let same = build_panel_with_affix(&input, &AffixSum::new());
        assert_eq!(plain, same);
    }

    #[test]
    fn 十二件五条攻击词条堆满给到一三一倍() {
        // 用户口径：每件 物理攻击 +32、最小 +32、最大 +64、力量 +12、物理攻击 +5%
        let mut affix = AffixSum::new();
        for _ in 0..12 {
            affix.add(AffixKind::Attack, 32.0);
            affix.add(AffixKind::MinAttack, 32.0);
            affix.add(AffixKind::MaxAttack, 64.0);
            affix.add(AffixKind::Strength, 12.0);
            affix.add(AffixKind::AttackPercent, 5.0);
        }
        let mut input = PanelInput::default();
        input.job = JOB_WARRIOR;
        input.level = 120;
        input.five = five_attr_at(JOB_WARRIOR, 120);
        let plain = crate::panel::build_panel(&input);
        let buffed = build_panel_with_affix(&input, &affix);
        // 裸装中值 2331 -> 带词条中值约 5381（+131%）
        assert!((buffed.attack_mid() - 5_380.8).abs() < 1.0, "实际 {}", buffed.attack_mid());
        let ratio = buffed.attack_mid() / plain.attack_mid();
        assert!((ratio - 2.31).abs() < 0.02, "实际 {ratio}");
        // 区间：min +384+384+72，max +384+768+72，再乘 1.6
        assert!((buffed.attack.0 - 5_073.6).abs() < 1.0, "实际 {}", buffed.attack.0);
        assert!((buffed.attack.1 - 5_688.0).abs() < 1.0, "实际 {}", buffed.attack.1);
    }
}