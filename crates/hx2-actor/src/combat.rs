//! 战斗伤害结算（服务端权威）。
//!
//! 原厂出处与顺序照 `SrcServer/AttackServer/Attack.cpp`：
//! - `CalPhyDamage:41-79` / `CalGunDamage:80-118` / `CalMagicDamage:119-157` / `CalCityDamage:158-196`
//! - `CalDamage:198-228` 的技能系数 `nDamHP * nCoeffient / 1000`
//! - `CheckDamage:256-282` 的保底与伤害浮动
//!
//! 三处**原厂没有、这里自设计**的机制，都标了 `【自设计】`：
//! 等级压制、等级差命中惩罚、元素抗性减伤。原厂 `Attack.cpp` 四个伤害函数里
//! 四系抗性属性 0 处使用，等级项只是伤害抖动的宽度（数学期望恒为 1.0）。

pub const PER_BASE: i32 = 1000;  // 千分比基准。

pub const MIN_HIT_RATE: i32 = 500;  // 命中率下限（`Skill.cpp:578-605` 的 500）。

pub const LEVEL_SUPPRESS_FREE: i32 = 5;  // 等级差在这个范围内不触发压制。
pub const LEVEL_SUPPRESS_STEP: i32 = 20;  // 超出免罚等级差后，每级压制千分比。
pub const LEVEL_SUPPRESS_CAP: i32 = 300;  // 等级压制封顶千分比。

pub const LEVEL_HIT_STEP: i32 = 15;  // 等级差每级降低的命中千分比。
pub const LEVEL_HIT_CAP: i32 = 200;  // 等级差命中惩罚封顶。

pub const RESIST_K: i32 = 10000;  // 元素抗性饱和常数：减伤率 = resist / (resist + RESIST_K)。

/// 【自设计】等级压制倍率（千分比）。
///
/// 等级差 5 以内无影响；超出后每级 2%，单侧封顶 30%。
/// 返回 1000 表示没有压制，小于 1000 表示攻击方吃亏。
pub fn level_suppress(attacker_level: i32, defender_level: i32) -> i32 {
    let delta = attacker_level - defender_level;
    if delta.abs() <= LEVEL_SUPPRESS_FREE {
        return PER_BASE;
    }
    let effect = ((delta.abs() - LEVEL_SUPPRESS_FREE) * LEVEL_SUPPRESS_STEP).min(LEVEL_SUPPRESS_CAP);
    if delta > 0 {
        PER_BASE + effect
    } else {
        PER_BASE - effect
    }
}

/// 【自设计】等级差对攻击方命中率的惩罚（千分比）。
///
pub fn level_hit_penalty(attacker_level: i32, defender_level: i32) -> i32 {  // 只惩罚等级低的一方：防御方每高 1 级 -1.5%，封顶 -20%。
    let delta = defender_level - attacker_level;
    if delta <= 0 {
        return 0;
    }
    (delta * LEVEL_HIT_STEP).min(LEVEL_HIT_CAP)
}

/// 命中率（千分比）。原厂 `Skill.cpp:578-605`：技能命中率 + Hit - Miss，最低 500。
///
pub fn hit_rate(skill_veracity: i32, attacker_hit: i32, defender_dodge: i32, level_penalty: i32) -> i32 {  // 第 4 个参数是【自设计】的等级差惩罚，传 0 即退化成原厂公式。
    let rate = skill_veracity + attacker_hit - defender_dodge - level_penalty.max(0);
    rate.clamp(MIN_HIT_RATE, PER_BASE)
}

/// 【自设计】元素抗性减伤（千分比）。原厂四个伤害函数完全不用抗性属性。
///
pub fn resist_reduction(resist: i32) -> i32 {  // 饱和曲线：1377 抗性 -> 121‰，2336 -> 189‰。
    let resist = resist.max(0);
    if resist == 0 {
        return 0;
    }
    (resist as i64 * PER_BASE as i64 / (resist as i64 + RESIST_K as i64)) as i32
}

/// 一次攻击的全部输入。字段名跟原厂 `CAttackContext` / `ECRT_PROP` 对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttackInput {
    pub skill_damage: i32,  // 技能固定伤害（`Skill.cpp:607` 的 `enSKILL_INFO_DAM`）。
    pub attack: i32,  // 攻击方对应系攻击（近战 Close_A / 火药 Powder_A / 魔法 Magic_A / 攻城 Builder_A）。
    pub defense: i32,  // 防御方对应系防御。
    pub ignore_defend: i32,  // 忽视防御千分比。
    pub skill_coeff: i32,  // 技能系数千分比（缺省 1000）。
    pub crit_rate: i32,  // 攻击方对应系暴击率千分比。
    pub crit_hurt: i32,  // 攻击方暴击伤害加成千分比。
    pub crit_defense: i32,  // 防御方抗暴击率千分比。
    pub block_rate: i32,  // 防御方格挡率千分比。
    pub block_points: i32,  // 防御方格挡点数。
    pub resist: i32,  // 目标元素抗性（无元素攻击填 0）。
    pub attacker_level: i32,  // 攻击方等级（等级压制用，填 0 表示不启用）。
    pub defender_level: i32,  // 防御方等级。
}

/// 按原厂顺序结算一次攻击，随机源由调用方注入（`roll(1000)` 返回 `0..1000`）。
///
pub fn damage_with_roll<F>(input: &AttackInput, roll: &mut F) -> i32  // 随机源注入而不是内置 `rand`，是为了让战斗结算在测试里完全可复现。
where
    F: FnMut(i32) -> i32,
{
    let mut damage = input.skill_damage + input.attack
        - input.defense * (PER_BASE - input.ignore_defend) / PER_BASE;
    if damage <= 1 {
        return 1;
    }
    if input.block_rate > 0 && roll(PER_BASE) < input.block_rate {
        damage -= input.block_points;
        if damage <= 1 {
            return 1;
        }
    }
    let crit = input.crit_rate - input.crit_defense;
    if crit > 0 && roll(PER_BASE) < crit {
        damage = damage * (2000 + input.crit_hurt) / PER_BASE;
    }
    if input.skill_coeff != PER_BASE {
        damage = damage * input.skill_coeff / PER_BASE;
        if damage <= 1 {
            return 1;
        }
    }
    if input.resist > 0 {
        damage = damage * (PER_BASE - resist_reduction(input.resist)) / PER_BASE;
    }
    if input.attacker_level > 0 && input.defender_level > 0 {
        damage = damage * level_suppress(input.attacker_level, input.defender_level) / PER_BASE;
    }
    damage.max(1)
}

pub fn damage_expected(input: &AttackInput) -> i32 {  // 期望伤害（暴击按概率折算，格挡按概率折算），用于数值校准与 UI 预估。
    let mut damage = input.skill_damage + input.attack
        - input.defense * (PER_BASE - input.ignore_defend) / PER_BASE;
    if damage <= 1 {
        return 1;
    }
    if input.block_rate > 0 {
        damage -= input.block_points * input.block_rate.min(PER_BASE) / PER_BASE;
        if damage <= 1 {
            return 1;
        }
    }
    let crit = (input.crit_rate - input.crit_defense).clamp(0, PER_BASE);
    if crit > 0 {
        let multiplier: i64 =
            PER_BASE as i64 + crit as i64 * (input.crit_hurt as i64 + PER_BASE as i64) / PER_BASE as i64;
        damage = ((damage as i64 * multiplier) / PER_BASE as i64) as i32;
    }
    if input.skill_coeff != PER_BASE {
        damage = damage * input.skill_coeff / PER_BASE;
    }
    if input.resist > 0 {
        damage = damage * (PER_BASE - resist_reduction(input.resist)) / PER_BASE;
    }
    if input.attacker_level > 0 && input.defender_level > 0 {
        damage = damage * level_suppress(input.attacker_level, input.defender_level) / PER_BASE;
    }
    damage.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(attack: i32, defense: i32) -> AttackInput {
        AttackInput { attack, defense, skill_coeff: PER_BASE, ..AttackInput::default() }
    }

    #[test]
    fn subtraction_defense_and_floor() {
        assert_eq!(damage_expected(&input(500, 200)), 300);
        assert_eq!(damage_expected(&input(100, 200)), 1);
    }

    #[test]
    fn level_suppress_ignores_within_five_levels() {
        assert_eq!(level_suppress(50, 45), PER_BASE);
        assert_eq!(level_suppress(50, 50), PER_BASE);
        assert_eq!(level_suppress(45, 50), PER_BASE);
    }

    #[test]
    fn level_suppress_scales_and_caps() {
        assert_eq!(level_suppress(56, 50), 1020);   // 差 6 级 -> 1 级超出 x 2%
        assert_eq!(level_suppress(50, 56), 980);
        assert_eq!(level_suppress(120, 1), 1300);   // 封顶 +30%
        assert_eq!(level_suppress(1, 120), 700);    // 封顶 -30%
    }

    #[test]
    fn hit_penalty_only_punishes_lower_level() {
        assert_eq!(level_hit_penalty(50, 50), 0);
        assert_eq!(level_hit_penalty(50, 53), 45);
        assert_eq!(level_hit_penalty(50, 55), 75);
        assert_eq!(level_hit_penalty(50, 120), LEVEL_HIT_CAP);
        // 调用约定：第 1 个参数是技能自带命中率（普通技能填 0），Hit 才是角色的命中属性
        assert_eq!(hit_rate(0, PER_BASE, 0, 75), 925);
        assert_eq!(hit_rate(0, PER_BASE, 0, 900), MIN_HIT_RATE);
    }

    #[test]
    fn resist_uses_saturation_curve() {
        assert_eq!(resist_reduction(0), 0);
        assert_eq!(resist_reduction(RESIST_K), 500);
        assert_eq!(resist_reduction(2336), 189);
    }

    #[test]
    fn skill_coeff_applies_after_crit() {
        let mut ctx = input(1000, 400);
        ctx.skill_coeff = 1500;
        assert_eq!(damage_expected(&ctx), 900);
    }

    #[test]
    fn crit_expectation_matches_probability() {
        let mut ctx = input(1000, 0);
        ctx.crit_rate = 500;      // 50%
        ctx.crit_hurt = 0;        // 暴击 2 倍
        // 期望 = 1000 x (1 + 0.5 x 1) = 1500
        assert_eq!(damage_expected(&ctx), 1500);
    }

    #[test]
    fn roll_variant_is_bounded_by_expected() {
        let mut ctx = input(1000, 400);
        ctx.crit_rate = 500;
        ctx.crit_hurt = 500;
        let mut always_crit = |_n: i32| 0;
        let crit = damage_with_roll(&ctx, &mut always_crit);
        let mut never_crit = |_n: i32| 999;
        let plain = damage_with_roll(&ctx, &mut never_crit);
        assert_eq!(plain, 600);
        assert_eq!(crit, 1500);   // 600 x (2000+500)/1000
    }
}

/// 怪物技能的建模参数（原厂 monster.cse 只有 useskill1~4 + 概率 + 施法时间，
/// 全代码树没有任何地方读它 —— 技能伤害表不在发布包里，所以只能参数化）。
pub const MOB_SKILL_INTERVAL_MS: i32 = 8_000;
pub const MOB_SKILL_MULTIPLIER: f64 = 2.0;  // 一次怪物技能相当于几次普攻。

/// 把「8 秒一次的 2 倍伤害技能」摊平成普攻 DPS 的倍率。
///
/// attack_interval_ms 是怪物普攻间隔（monster.cse 的 attackspeed，实测 3000ms）。
/// 3000ms 时返回 1.75 = 1 + 2.0 × 3000 / 8000。
pub fn mob_skill_factor(attack_interval_ms: i32) -> f64 {
    if attack_interval_ms <= 0 {
        return 1.0;
    }
    1.0 + MOB_SKILL_MULTIPLIER * f64::from(attack_interval_ms) / f64::from(MOB_SKILL_INTERVAL_MS)
}

#[cfg(test)]
mod mob_skill_tests {
    use super::*;

    #[test]
    fn 三秒普攻间隔摊平成一点七五倍() {
        assert!((mob_skill_factor(3000) - 1.75).abs() < 1e-9);
    }

    #[test]
    fn 非法间隔退化成不放大() {
        assert_eq!(mob_skill_factor(0), 1.0);
        assert_eq!(mob_skill_factor(-1), 1.0);
    }
}

// ======================= V1 乘法模型（数值体系 V1 第 5 节）=======================
//
// 上面那一套是**原厂减法模型**（`Attack.cpp` 逐行对照），保留作对照用。
// 实际结算走下面这套乘法模型：减法在「攻 ≈ 防」时会被保底 1 吃掉，
// 实测算出过幻师 1594 秒打不死怪（见 `docs/HX2/数值体系-V1.md` 5.2）。

pub const DEFENSE_K_BASE: f64 = 800.0;  // V1 防御减伤的饱和常数基数。
pub const DEFENSE_K_PER_LEVEL: f64 = 12.0;  // V1 防御减伤：守方每高一级，K 加这么多。
pub const DEFENSE_REDUCTION_CAP: f64 = 0.80;  // V1 防御减伤上限（再高的防御也只挡 80%）。

pub const V1_LEVEL_SUPPRESS_FREE: u32 = 3;  // V1 等级压制：等级差在这个范围内不生效。
pub const V1_LEVEL_SUPPRESS_COEFFICIENT: f64 = 0.10;  // V1 等级压制系数。
pub const V1_LEVEL_SUPPRESS_EXPONENT: f64 = 1.2;  // V1 等级压制指数。
pub const V1_LEVEL_SUPPRESS_CAP: f64 = 0.75;  // V1 等级压制减伤封顶。
pub const V1_LEVEL_DODGE_PER_LEVEL: f64 = 0.03;  // V1 等级压制：每级额外闪避。
pub const V1_LEVEL_DODGE_CAP: f64 = 0.30;  // V1 等级压制闪避封顶。
pub const V1_LEVEL_RESIST_PER_LEVEL: f64 = 0.5;  // V1 等级压制：每级抗性倍率增量。

pub fn defense_reduction(defense: f64, defender_level: u32) -> f64 {  // V1 防御减伤率：`dr = D / (D + K)`，K = 800 + 12 × 守方等级，上限 80%。
    let defense = defense.max(0.0);
    if defense <= 0.0 {
        return 0.0;
    }
    let k = DEFENSE_K_BASE + DEFENSE_K_PER_LEVEL * f64::from(defender_level);
    (defense / (defense + k)).min(DEFENSE_REDUCTION_CAP)
}

pub fn level_gap(attacker_level: u32, defender_level: u32) -> f64 {  // V1 等级压制：守方高出攻方多少级（不足 3 级算 0）。
    let delta = i64::from(defender_level) - i64::from(attacker_level);
    let over = delta - i64::from(V1_LEVEL_SUPPRESS_FREE);
    if over <= 0 {
        0.0
    } else {
        over as f64
    }
}

pub fn level_suppress_damage(attacker_level: u32, defender_level: u32) -> f64 {  // V1 等级压制额外减伤：`min(0.75, 0.10 × x^1.2)`。
    let x = level_gap(attacker_level, defender_level);
    if x <= 0.0 {
        return 0.0;
    }
    (V1_LEVEL_SUPPRESS_COEFFICIENT * x.powf(V1_LEVEL_SUPPRESS_EXPONENT)).min(V1_LEVEL_SUPPRESS_CAP)
}

pub fn level_dodge_bonus(attacker_level: u32, defender_level: u32) -> f64 {  // V1 等级压制额外闪避：`min(0.30, 0.03 × x)`。
    (V1_LEVEL_DODGE_PER_LEVEL * level_gap(attacker_level, defender_level)).min(V1_LEVEL_DODGE_CAP)
}

pub fn level_resist_multiplier(attacker_level: u32, defender_level: u32) -> f64 {  // V1 等级压制抗性倍率：`1 + 0.5 × x`（作用于四系抗性）。
    1.0 + V1_LEVEL_RESIST_PER_LEVEL * level_gap(attacker_level, defender_level)
}

/// 攻击用物理还是法术——谁的攻击高就用谁，打对方相应的防御。
///
/// 玩家和怪物同一套规则（用户 2026-11-20 口径）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    Physical,  // 物理攻击，打对方物理防御。
    Magical,  // 法术攻击，打对方法术防御。
}

pub fn choose_damage_kind(physical_attack: f64, magical_attack: f64) -> DamageKind {  // 按「物理攻击 vs 法术攻击」选边。
    if magical_attack > physical_attack {
        DamageKind::Magical
    } else {
        DamageKind::Physical
    }
}

/// 伤害属性，对应技能表的 `Base_DamType`。
///
/// 依据是客户端技能库里的「战魂」技能，原厂把属性直接写进了描述原文：
/// `147 炎击` 写「火属性」且 `DamType = 2`、`149 冰击` 写「冰属性」且 `3`、
/// `151 雷击` 写「电属性」且 `4`、`153 暗击` 写「暗属性」且 `5`。
/// `1` 近战 = 物理，`0` 无属性（机关 / 落石这类固定伤害），`-1` 表示这一级没有伤害。
///
/// 四种元素**走法术通道**（法攻打法防），只有物理走物攻物防通道。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageElement {
    Physical,
    Fire,
    Ice,
    Lightning,
    Dark,
}

impl DamageElement {
    pub const fn from_dam_type(dam_type: i32) -> Option<Self> {  // 从 `Base_DamType` 解析；`0`（无属性）、`-1`（没伤害）与未知值返回 `None`。
        match dam_type {
            1 => Some(Self::Physical),
            2 => Some(Self::Fire),
            3 => Some(Self::Ice),
            4 => Some(Self::Lightning),
            5 => Some(Self::Dark),
            _ => None,
        }
    }

    pub const fn kind(self) -> DamageKind {  // 走物理通道还是法术通道。
        match self {
            Self::Physical => DamageKind::Physical,
            _ => DamageKind::Magical,
        }
    }

    pub const fn is_magical(self) -> bool {  // 是不是法术通道（火 / 冰 / 电 / 暗）。
        !matches!(self, Self::Physical)
    }

    pub const fn name(self) -> &'static str {  // 中文名，日志与文档用。
        match self {
            Self::Physical => "物理",
            Self::Fire => "火",
            Self::Ice => "冰",
            Self::Lightning => "电",
            Self::Dark => "暗",
        }
    }
}

/// V1 一次伤害的全部输入。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DamageInput {
    pub skill_damage: f64,  // 技能固定伤害（`Base_MinDam` 与 `Base_MaxDam` 的中值）。
    pub attack: f64,  // 面板攻击（物理或法术，按选边结果传）。
    pub skill_coeff_percent: f64,  // 技能系数，百分数（100 = 1 倍，暗影 150 = 1.5 倍）。
    pub defender_defense: f64,  // 守方对应防御（物理防御或法术防御）。
    pub defender_level: u32,  // 守方等级（决定 K）。
    pub attacker_level: u32,  // 攻方等级（决定等级压制）。
    pub crit_rate: f64,  // 攻方暴击率（0~1）。
    pub crit_multiplier: f64,  // 暴击伤害倍率（V1 定稿 ×2）。
    /// 守方「受到伤害降低」词条（0~1 小数，精炼 +7 防具的那条暗金）。
    ///
    /// 客户端装备详情页第 14 段会把它画出来（配色只看槽号，无鉴定门），
    /// 所以服务端必须真的把它算进伤害 —— 显示即计算。上限 0.95 只是防止
    /// 数据填错导致 100% 免疫，不是设计上的软上限。
    pub damage_reduce: f64,
    /// 忽略目标防御百分比（0..=100，来自技能 `Base_IgnoreDefend`，如惊天一击 50%）。
    pub ignore_defend_percent: f64,
    /// 必定命中不判闪避（来自技能 `Base_NotJudgeHedge = 1`）。
    pub cannot_dodge: bool,
}

fn effective_defense(defender_defense: f64, ignore_defend_percent: f64) -> f64 {
    let ignore = (ignore_defend_percent / 100.0).clamp(0.0, 1.0);
    (defender_defense * (1.0 - ignore)).max(0.0)
}

/// V1 伤害期望值（暴击按概率折算，不掷骰）。
///
/// ```text
/// base = (技能固定伤害 + 面板攻击) × 技能系数 ÷ 100
/// dr   = D ÷ (D + K)
/// 伤害 = base × (1 − dr) × (1 − 等级压制减伤) × (1 − 受伤降低) × (1 + 暴击率 × (暴击倍率 − 1))
pub fn damage_v1(input: &DamageInput) -> f64 {  // ```
    let base = (input.skill_damage + input.attack) * input.skill_coeff_percent / 100.0;
    let eff_def = effective_defense(input.defender_defense, input.ignore_defend_percent);
    let dr = defense_reduction(eff_def, input.defender_level);
    let suppressed = level_suppress_damage(input.attacker_level, input.defender_level);
    let reduce = input.damage_reduce.clamp(0.0, 0.95);
    let crit_factor =
        1.0 + input.crit_rate.clamp(0.0, 1.0) * (input.crit_multiplier - 1.0);
    (base * (1.0 - dr) * (1.0 - suppressed) * (1.0 - reduce) * crit_factor).max(1.0)
}

/// V1 伤害掷骰结果：显式区分闪避与暴击，避免闪避 0 伤被上层夹成 1。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageRollOutcome {
    pub damage: u32,
    pub is_crit: bool,
    pub is_dodge: bool,
}

/// V1 伤害掷骰详细版：闪避、暴击各掷一次，返回精确结果标记。
pub fn damage_v1_roll_detailed(
    input: &DamageInput,
    roll: &mut impl FnMut(u32) -> u32,
) -> DamageRollOutcome {
    if !input.cannot_dodge {
        let dodge = (0.05 + level_dodge_bonus(input.attacker_level, input.defender_level)).min(0.35);
        if f64::from(roll(PER_BASE as u32)) < dodge * f64::from(PER_BASE) {
            return DamageRollOutcome {
                damage: 0,
                is_crit: false,
                is_dodge: true,
            };
        }
    }
    let base = (input.skill_damage + input.attack) * input.skill_coeff_percent / 100.0;
    let eff_def = effective_defense(input.defender_defense, input.ignore_defend_percent);
    let dr = defense_reduction(eff_def, input.defender_level);
    let suppressed = level_suppress_damage(input.attacker_level, input.defender_level);
    let reduce = input.damage_reduce.clamp(0.0, 0.95);
    let mut damage = base * (1.0 - dr) * (1.0 - suppressed) * (1.0 - reduce);
    let is_crit =
        f64::from(roll(PER_BASE as u32)) < input.crit_rate.clamp(0.0, 1.0) * f64::from(PER_BASE);
    if is_crit {
        damage *= input.crit_multiplier;
    }
    DamageRollOutcome {
        damage: damage.round().max(1.0) as u32,
        is_crit,
        is_dodge: false,
    }
}

/// V1 伤害掷骰版：闪避、暴击都真的掷一次。
///
pub fn damage_v1_roll(input: &DamageInput, roll: &mut impl FnMut(u32) -> u32) -> f64 {  // `roll` 返回 `[0, 1000)` 的整数，由调用方决定随机源（生产用真随机器，测试传闭包）。
    if !input.cannot_dodge {
        let dodge = (0.05 + level_dodge_bonus(input.attacker_level, input.defender_level)).min(0.35);
        if f64::from(roll(PER_BASE as u32)) < dodge * f64::from(PER_BASE) {
            return 0.0;
        }
    }
    let base = (input.skill_damage + input.attack) * input.skill_coeff_percent / 100.0;
    let eff_def = effective_defense(input.defender_defense, input.ignore_defend_percent);
    let dr = defense_reduction(eff_def, input.defender_level);
    let suppressed = level_suppress_damage(input.attacker_level, input.defender_level);
    let reduce = input.damage_reduce.clamp(0.0, 0.95);
    let mut damage = base * (1.0 - dr) * (1.0 - suppressed) * (1.0 - reduce);
    if f64::from(roll(PER_BASE as u32)) < input.crit_rate.clamp(0.0, 1.0) * f64::from(PER_BASE) {
        damage *= input.crit_multiplier;
    }
    damage.max(1.0)
}

#[cfg(test)]
mod element_tests {
    use super::*;

    #[test]
    fn dam_type_按客户端定义解析成五类() {
        assert_eq!(DamageElement::from_dam_type(1), Some(DamageElement::Physical));
        assert_eq!(DamageElement::from_dam_type(2), Some(DamageElement::Fire));
        assert_eq!(DamageElement::from_dam_type(3), Some(DamageElement::Ice));
        assert_eq!(DamageElement::from_dam_type(4), Some(DamageElement::Lightning));
        assert_eq!(DamageElement::from_dam_type(5), Some(DamageElement::Dark));
        // 0 = 无属性、-1 = 没伤害、9 = 未知
        assert_eq!(DamageElement::from_dam_type(0), None);
        assert_eq!(DamageElement::from_dam_type(-1), None);
        assert_eq!(DamageElement::from_dam_type(9), None);
    }

    #[test]
    fn 只有物理走物攻通道其余走法攻() {
        assert_eq!(DamageElement::Physical.kind(), DamageKind::Physical);
        for element in [
            DamageElement::Fire,
            DamageElement::Ice,
            DamageElement::Lightning,
            DamageElement::Dark,
        ] {
            assert_eq!(element.kind(), DamageKind::Magical);
            assert!(element.is_magical());
        }
        assert!(!DamageElement::Physical.is_magical());
    }
}

#[cfg(test)]
mod v1_tests {
    use super::*;

    #[test]
    fn 防御减伤是饱和曲线且封顶百分之八十() {
        // 1 级 K = 812
        assert!((defense_reduction(812.0, 1) - 0.5).abs() < 1e-9);
        // 120 级 K = 800 + 1440 = 2240
        assert!((defense_reduction(2_240.0, 120) - 0.5).abs() < 1e-9);
        assert!((defense_reduction(1_000_000.0, 120) - DEFENSE_REDUCTION_CAP).abs() < 1e-9);
        assert_eq!(defense_reduction(0.0, 60), 0.0);
    }

    #[test]
    fn 等级压制三级以内不生效() {
        assert_eq!(level_suppress_damage(60, 60), 0.0);
        assert_eq!(level_suppress_damage(60, 63), 0.0);
        // 差 5 级 -> x = 2
        let expect = (0.10 * 2f64.powf(1.2)).min(0.75);
        assert!((level_suppress_damage(60, 65) - expect).abs() < 1e-9);
        // 差 20 级封顶
        assert!((level_suppress_damage(60, 80) - V1_LEVEL_SUPPRESS_CAP).abs() < 1e-9);
    }

    #[test]
    fn 攻方打低级怪不增伤() {
        assert_eq!(level_suppress_damage(80, 60), 0.0);
        assert_eq!(level_dodge_bonus(80, 60), 0.0);
        assert_eq!(level_resist_multiplier(80, 60), 1.0);
    }

    #[test]
    fn 等级压制闪避与抗性倍率() {
        // 差 8 级 -> x = 5
        assert!((level_dodge_bonus(60, 68) - 0.15).abs() < 1e-9);
        assert!((level_resist_multiplier(60, 68) - 3.5).abs() < 1e-9);
        // 差 20 级闪避封顶
        assert!((level_dodge_bonus(60, 80) - V1_LEVEL_DODGE_CAP).abs() < 1e-9);
    }

    #[test]
    fn 选边按谁高用谁() {
        assert_eq!(choose_damage_kind(100.0, 50.0), DamageKind::Physical);
        assert_eq!(choose_damage_kind(50.0, 100.0), DamageKind::Magical);
        assert_eq!(choose_damage_kind(100.0, 100.0), DamageKind::Physical);
    }

    #[test]
    fn 一次伤害按乘法结算() {
        let input = DamageInput {
            skill_damage: 100.0,
            attack: 900.0,
            skill_coeff_percent: 100.0,
            defender_defense: 1_000.0,
            defender_level: 60,   // K = 800 + 720 = 1520
            attacker_level: 60,
            crit_rate: 0.0,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        // base = 1000, dr = 1000/2520
        let expect = 1_000.0 * (1.0 - 1_000.0 / 2_520.0);
        assert!((damage_v1(&input) - expect).abs() < 1e-9);
    }

    #[test]
    fn 受伤降低按乘算扣血() {
        let base = DamageInput {
            skill_damage: 0.0,
            attack: 1_000.0,
            skill_coeff_percent: 100.0,
            defender_defense: 0.0,
            defender_level: 60,
            attacker_level: 60,
            crit_rate: 0.0,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        let mut reduced = base;
        reduced.damage_reduce = 0.01; // 精炼 +7 防具的「受到伤害 -1%」
        assert!((damage_v1(&reduced) - damage_v1(&base) * 0.99).abs() < 1e-9);

        // 上限 0.95：数据填爆也不会打出 0 伤。
        let mut capped = base;
        capped.damage_reduce = 5.0;
        assert!((damage_v1(&capped) - damage_v1(&base) * 0.05).abs() < 1e-9);
    }

    #[test]
    fn 暴击期望翻倍按概率折算() {
        let mut input = DamageInput {
            skill_damage: 0.0,
            attack: 1_000.0,
            skill_coeff_percent: 100.0,
            defender_defense: 0.0,
            defender_level: 60,
            attacker_level: 60,
            crit_rate: 0.5,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        let no_crit = damage_v1(&input);
        input.crit_rate = 0.0;
        let plain = damage_v1(&input);
        assert!((no_crit - plain * 1.5).abs() < 1e-9);
    }

    #[test]
    fn 技能系数是百分数() {
        let input = DamageInput {
            skill_damage: 0.0,
            attack: 1_000.0,
            skill_coeff_percent: 150.0,
            defender_defense: 0.0,
            defender_level: 1,
            attacker_level: 1,
            crit_rate: 0.0,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        assert!((damage_v1(&input) - 1_500.0).abs() < 1e-9);
    }

    #[test]
    fn 掷骰版闪避归零且暴击翻倍() {
        let input = DamageInput {
            skill_damage: 0.0,
            attack: 1_000.0,
            skill_coeff_percent: 100.0,
            defender_defense: 0.0,
            defender_level: 60,
            attacker_level: 60,
            crit_rate: 1.0,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        // 第一次 999 不闪避（闪避 5%），第二次 0 必暴击
        let mut seq = [999u32, 0u32].into_iter();
        let mut roll = |_: u32| seq.next().unwrap_or(999);
        let damage = damage_v1_roll(&input, &mut roll);
        assert!((damage - 2_000.0).abs() < 1e-9);

        // 第一次 0 直接闪避
        let mut always_dodge = |_: u32| 0;
        assert_eq!(damage_v1_roll(&input, &mut always_dodge), 0.0);
    }

    #[test]
    fn 掷骰详细版区分闪避普通和暴击() {
        let input = DamageInput {
            skill_damage: 0.0,
            attack: 1_000.0,
            skill_coeff_percent: 100.0,
            defender_defense: 0.0,
            defender_level: 60,
            attacker_level: 60,
            crit_rate: 0.5,
            crit_multiplier: 2.0,
            damage_reduce: 0.0,
            ..DamageInput::default()
        };
        // 闪避
        let mut dodge_roll = |_: u32| 0;
        assert_eq!(
            damage_v1_roll_detailed(&input, &mut dodge_roll),
            DamageRollOutcome { damage: 0, is_crit: false, is_dodge: true }
        );
        // 普通命中
        let mut normal_seq = [999u32, 999u32].into_iter();
        let mut normal_roll = |_: u32| normal_seq.next().unwrap_or(999);
        assert_eq!(
            damage_v1_roll_detailed(&input, &mut normal_roll),
            DamageRollOutcome { damage: 1_000, is_crit: false, is_dodge: false }
        );
        // 暴击命中
        let mut crit_seq = [999u32, 0u32].into_iter();
        let mut crit_roll = |_: u32| crit_seq.next().unwrap_or(999);
        assert_eq!(
            damage_v1_roll_detailed(&input, &mut crit_roll),
            DamageRollOutcome { damage: 2_000, is_crit: true, is_dodge: false }
        );
    }

    #[test]
    fn 忽视防御与必中生效() {
        let input = DamageInput {
            attack: 1_000.0,
            skill_coeff_percent: 100.0,
            defender_defense: 2_000.0,
            defender_level: 115,
            attacker_level: 120,
            crit_multiplier: 2.0,
            ignore_defend_percent: 50.0,
            cannot_dodge: true,
            ..DamageInput::default()
        };
        // K = 800 + 12*115 = 2180; effective_def = 1000; dr = 1000/3180
        let expect = 1_000.0 * (1.0 - 1_000.0 / 3_180.0);
        assert!((damage_v1(&input) - expect).abs() < 1e-9);
        let mut always_zero = |_: u32| 0;
        let outcome = damage_v1_roll_detailed(&input, &mut always_zero);
        assert!(!outcome.is_dodge, "必中技能即使掷出 0 也不闪避");
        assert_eq!(outcome.damage, expect.round() as u32);
    }
}
