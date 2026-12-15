//! 装备词条生成：正常逻辑（掉落 / 合成）给装备挂词条的唯一入口。
//!
//! 约束来自《数值体系-V1》3.4.1：词条数值不得超过该装备档次的上限，一件装备最多 5 条有效词条。
//! GM 调试命令直接写槽、可以绕过这里（测试用），但所有正常生成路径都必须过本模块。
//!
//! ponytail: 只做「数值 → 效果 ID」的翻译和落槽，不判定该不该有词条——那属于掉落/合成各自的设计，
//! 由调用方给出「想要哪些」，这里只保证结果合法。

// 掉落 / 合成这两条正常生成路径还没实现，本模块暂时只有测试在调。
// 接上第一个调用点后删掉这一行，让编译器继续帮我们看死代码。
#![allow(dead_code)]

use hx2_actor::affix::{affix_cap, clamp_value, tier_of_level, AffixKind};
use hx2_config::effect::EffectTable;
use hx2_config::goods::{GoodsProp, GoodsTable};
use hx2_proto::goods::{equip_kind_purpose, OssEquip, EFFECT_SLOT_MAKE, EFFECT_SLOT_UPDATE};

use crate::session::domain::actor::runtime::Dice;

/// 一件装备最多挂几条词条：0~2 制造、3~4 升级。
pub const MAX_AFFIX_COUNT: usize = 5;

/// 把「想要哪些词条」落成装备槽位上的效果 ID，返回实际写入的 `(槽位, 效果 ID)`。
///
/// 数值超上限的按上限反查；效果表里查不到对应 ID 的条目跳过——宁可不给词条，
/// 也不往槽里写一个客户端解析不出来的 ID。
pub fn apply_affixes(
    equip: &mut OssEquip,
    prop: &GoodsProp,
    specs: &[(AffixKind, f64)],
    effects: &EffectTable,
) -> Vec<(usize, u16)> {
    let tier = tier_of_level(i32::from(prop.level));
    let mut written = Vec::new();
    for (index, (kind, value)) in specs.iter().take(MAX_AFFIX_COUNT).enumerate() {
        if kind.type_id() == 0 {
            continue;  // 效果表里没有这一类（最小/最大法术攻击），没有 ID 可写。
        }
        let capped = clamp_value(*kind, tier, *value);
        let Some(effect_id) = effects.find_id(kind.type_id(), capped.round() as i32) else {
            continue;
        };
        let slot = affix_slot(index);
        equip.set_effect(slot, effect_id);
        written.push((slot, effect_id));
    }
    written
}

/// 第 `index` 条词条落在哪个槽：前 3 条走制造段，其后走升级段。
fn affix_slot(index: usize) -> usize {
    if index < EFFECT_SLOT_UPDATE - EFFECT_SLOT_MAKE {
        EFFECT_SLOT_MAKE + index
    } else {
        EFFECT_SLOT_UPDATE + (index - (EFFECT_SLOT_UPDATE - EFFECT_SLOT_MAKE))
    }
}

/// 一件掉落装备的随机附加：几个孔 + 几条属性词条。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropAttachments {
    /// 孔位数量（0~3）。
    pub sockets: u8,
    /// 属性词条（最多 3 条），数值已按装备档次取好。
    pub affixes: Vec<(AffixKind, f64)>,
}

/// 掉落装备的点数上限：普通 / 精英 3 点，BOSS 4 点。
const DROP_POINTS_NORMAL: u8 = 3;
const DROP_POINTS_BOSS: u8 = 4;
/// 孔位与属性各自的上限：都是 3。
const MAX_SOCKETS: u8 = 3;
const MAX_DROPPED_AFFIXES: u8 = 3;
/// 随机词条取该档上限的 60%~100%。
const DROP_AFFIX_MIN_RATIO: f64 = 0.6;

/// 怪物档次：决定等级窗口、点数上限与点数分布。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropGrade {
    Normal,
    Elite,
    Boss,
}

impl DropGrade {
    /// 允许掉的装备「使用等级」相对怪物等级的偏离：普通 ±2、精英 ±3、BOSS ±4。
    pub fn level_window(self) -> i32 {
        match self {
            DropGrade::Normal => 2,
            DropGrade::Elite => 3,
            DropGrade::Boss => 4,
        }
    }

    /// 点数上限。
    pub fn max_points(self) -> u8 {
        match self {
            DropGrade::Boss => DROP_POINTS_BOSS,
            _ => DROP_POINTS_NORMAL,
        }
    }

    /// 点数 0/1/2/3/4 的权重。**必须单调递减**：消耗预算越多的装备越少见；
    /// 档次越高，高点数越容易出（BOSS 才有 4 点）。
    fn point_weights(self) -> &'static [u32] {
        match self {
            DropGrade::Normal => &[50, 28, 15, 7],
            DropGrade::Elite => &[32, 29, 23, 16],
            DropGrade::Boss => &[28, 25, 20, 14, 10],
        }
    }
}

/// 掷掉落的预算点数（0..=该档次上限）。
pub fn roll_budget_points(dice: &mut Dice, grade: DropGrade) -> u8 {
    let weights = grade.point_weights();
    let total: u32 = weights.iter().sum();
    let mut roll = dice.below(total);
    for (points, weight) in weights.iter().enumerate() {
        if roll < *weight {
            return points as u8;
        }
        roll -= *weight;
    }
    (weights.len() - 1) as u8
}

/// 按预算点数随机拼装：孔数 + 词条数 = 点数，两者各不超过 3。
///
/// 4 点只可能出现在 BOSS 身上（普通/精英上限 3），且 4 点的形状只有
/// 1+3 / 2+2 / 3+1，永远不会出现 4 条属性（词条数被 3 封住）。
pub fn roll_drop_attachments(
    dice: &mut Dice,
    tier: u8,
    budget: u8,
    purpose: Option<u8>,
) -> DropAttachments {
    let budget = budget.min(DROP_POINTS_BOSS);
    let min_sockets = budget.saturating_sub(MAX_DROPPED_AFFIXES);
    let max_sockets = MAX_SOCKETS.min(budget);
    let mut shapes = Vec::new();
    for sockets in min_sockets..=max_sockets {
        shapes.push((sockets, budget - sockets));
    }
    let (sockets, affix_count) = shapes[dice.below(shapes.len() as u32) as usize];

    let pool = drop_affix_pool(purpose);
    let mut affixes = Vec::with_capacity(usize::from(affix_count));
    for _ in 0..affix_count {
        let kind = pool[dice.below(pool.len() as u32) as usize];
        affixes.push((kind, roll_affix_value(dice, kind, tier)));
    }
    DropAttachments { sockets, affixes }
}

/// 把掷出来的附加落到装备上：写孔数、写词条槽，返回实际写入的 `(槽位, 效果 ID)`。
///
/// 孔数写进 `smelt_level` 低 2 位（升级次数保持 0，掉落件不精炼）。
pub fn apply_drop_attachments(
    equip: &mut OssEquip,
    prop: &GoodsProp,
    attachments: &DropAttachments,
    effects: &EffectTable,
) -> Vec<(usize, u16)> {
    equip.smelt_level = (equip.smelt_level & !0x03) | attachments.sockets.min(MAX_SOCKETS);
    apply_affixes(equip, prop, &attachments.affixes, effects)
}

/// 掉落词条池（玩家 2026-11-25 定的口径）。
///
/// - 防具 / 盾：五维 + 生命/法力 + 物防/法防 + 物防%/法防% + 生命%/法力% + 四系防御。
///   **不含「受到伤害降低」**——那一类是精炼专属，掉落不出。
/// - 武器 / 饰品：五维 + 物攻/法攻（含最小/最大） + 物攻%/法攻% + 暴击 + 四系攻击。
///
/// 最小/最大法术攻击没有独立 `TypeID`，反查不到 ID，天然不在池子里。
pub fn drop_affix_pool(purpose: Option<u8>) -> Vec<AffixKind> {
    use hx2_proto::goods::EQUIP_PURPOSE_ARMOUR;
    match purpose {
        Some(EQUIP_PURPOSE_ARMOUR) => vec![
            AffixKind::Strength,
            AffixKind::Constitution,
            AffixKind::Dexterity,
            AffixKind::Wisdom,
            AffixKind::Spirit,
            AffixKind::Hp,
            AffixKind::Mp,
            AffixKind::PhysicalDefense,
            AffixKind::MagicDefense,
            AffixKind::PhysicalDefensePercent,
            AffixKind::MagicDefensePercent,
            AffixKind::HpPercent,
            AffixKind::MpPercent,
            AffixKind::FireDefense,
            AffixKind::IceDefense,
            AffixKind::LightningDefense,
            AffixKind::DarkDefense,
        ],
        // 武器与饰品同池；用途不明（None）或生产工具也走这一池。
        _ => {
            vec![
                AffixKind::Strength,
                AffixKind::Constitution,
                AffixKind::Dexterity,
                AffixKind::Wisdom,
                AffixKind::Spirit,
                AffixKind::Attack,
                AffixKind::MagicAttack,
                AffixKind::MinAttack,
                AffixKind::MaxAttack,
                AffixKind::AttackPercent,
                AffixKind::MagicAttackPercent,
                AffixKind::CriticalRate,
                AffixKind::MagicCriticalRate,
                AffixKind::FireAttack,
                AffixKind::IceAttack,
                AffixKind::LightningAttack,
                AffixKind::DarkAttack,
            ]
        }
    }
}

/// 一条随机词条的数值：该档上限的 60%~100%，取整后至少 1、不超过上限。
fn roll_affix_value(dice: &mut Dice, kind: AffixKind, tier: u8) -> f64 {
    let cap = affix_cap(kind, tier);
    if cap <= 1.0 {
        return cap;  // 上限只有 1 的值（如致命 1%）没有随机空间
    }
    let ratio = DROP_AFFIX_MIN_RATIO
        + (1.0 - DROP_AFFIX_MIN_RATIO) * (f64::from(dice.below(1001)) / 1000.0);
    (cap * ratio).round().clamp(1.0, cap)
}

/// 一件掉落出来的装备。
#[derive(Clone, Debug)]
pub struct DroppedEquipment {
    pub goods_id: i32,
    /// 装备表里的「使用等级」，非 0。
    pub level: u16,
    pub equip: OssEquip,
    pub attachments: DropAttachments,
}

/// 掷一件掉落装备：在「怪物等级 ± 窗口」的装备里挑一件，再按点数拼装附加。
///
/// 窗口与点数分布由怪物档次决定（见 `DropGrade`）：普通 ±2 / 精英 ±3 / BOSS ±4。
/// 窗口内没有任何装备时返回 `None`，由调用方决定是否换别的掉落，不在这里拦等级。
pub fn roll_drop_equipment(
    dice: &mut Dice,
    monster_level: i32,
    grade: DropGrade,
    goods: &GoodsTable,
    effects: &EffectTable,
) -> Option<DroppedEquipment> {
    let window = grade.level_window();
    let low_level = (monster_level - window).max(1);
    let high_level = (monster_level + window).max(1);
    let candidates = goods.equipment_ids_in_level_range(low_level, high_level);
    if candidates.is_empty() {
        return None;
    }
    let goods_id = candidates[dice.below(candidates.len() as u32) as usize];
    let prop = goods.get(goods_id)?;

    let tier = tier_of_level(i32::from(prop.level));
    let budget = roll_budget_points(dice, grade);
    let purpose = prop
        .equip
        .as_ref()
        .and_then(|equip| equip_kind_purpose(equip.kind));
    let attachments = roll_drop_attachments(dice, tier, budget, purpose);

    let mut equip = OssEquip::default();
    if let Some(equip_prop) = prop.equip.as_ref() {
        // 掉落件是满耐久；表值超过 i16 上限时截断，不让它回绕成负数。
        let durability = equip_prop.durability_max.clamp(0, i32::from(i16::MAX)) as i16;
        equip.cur_max_endure = durability;
        equip.cur_endure = durability;
    }
    apply_drop_attachments(&mut equip, prop, &attachments, effects);
    Some(DroppedEquipment {
        goods_id,
        level: prop.level,
        equip,
        attachments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_config::res;
    use hx2_proto::goods::EFFECT_SLOT_REFINE_DISPLAY;

    /// 合成一张小效果表：物防% 只放 3/4/10% 三档，够验证「按档次钳制 + 反查」。
    const SAMPLE: &str = r#"
Object 增加物理防御百分比 = 25
{
	TypeID = 25
	Object 物理防御 = 1
	{
		Des = 物理防御＋3%
		ID = 2512
		Params = 3
	}
	Object 物理防御 = 2
	{
		Des = 物理防御＋4%
		ID = 2517
		Params = 4
	}
	Object 物理防御 = 3
	{
		Des = 物理防御＋10%
		ID = 2523
		Params = 10
	}
	Object 物理防御 = 4
	{
		Des = 物理防御＋3%
		ID = 2519
		Params = 3
	}
}"#;

    fn sample_table() -> EffectTable {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        EffectTable::from_res(&root)
    }

    fn prop_with_level(level: u16) -> GoodsProp {
        let mut prop = GoodsProp::default();
        prop.level = level;
        prop
    }

    #[test]
    fn low_tier_equipment_gets_clamped_to_its_own_cap() {
        // 20 级是 2 档，物防% 上限 4%：想要 10% 也只能拿到 4%。
        let mut equip = OssEquip::default();
        let written = apply_affixes(
            &mut equip,
            &prop_with_level(20),
            &[(AffixKind::PhysicalDefensePercent, 10.0)],
            &sample_table(),
        );
        assert_eq!(written, vec![(EFFECT_SLOT_MAKE, 2517)]);
        assert_eq!(equip.effect(EFFECT_SLOT_MAKE), 2517);
    }

    #[test]
    fn top_tier_equipment_keeps_the_full_ten_percent() {
        let mut equip = OssEquip::default();
        let written = apply_affixes(
            &mut equip,
            &prop_with_level(118),
            &[(AffixKind::PhysicalDefensePercent, 10.0)],
            &sample_table(),
        );
        assert_eq!(written, vec![(EFFECT_SLOT_MAKE, 2523)]);
    }

    #[test]
    fn tier_boundaries_follow_the_use_level_caps() {
        // 19/20 与 99/100 是档次分界：同一句话，跨过一级上限就跳一档。
        assert_eq!(tier_of_level(19), 1);
        assert_eq!(tier_of_level(20), 2);
        assert_eq!(tier_of_level(99), 7);
        assert_eq!(tier_of_level(100), 8);
        assert_eq!(tier_of_level(0), 1, "使用等级 0 按一档处理");
    }

    #[test]
    fn at_most_five_affixes_land_on_equipment_slots() {
        // 六条词条只写前五条，且不碰精炼展示槽 6（那是 +7 用的）。
        let mut equip = OssEquip::default();
        let specs = [(AffixKind::PhysicalDefensePercent, 10.0); 6];
        let written = apply_affixes(&mut equip, &prop_with_level(118), &specs, &sample_table());
        assert_eq!(written.len(), MAX_AFFIX_COUNT);
        assert_eq!(
            written.iter().map(|(slot, _)| *slot).collect::<Vec<_>>(),
            vec![0, 1, 2, EFFECT_SLOT_UPDATE, EFFECT_SLOT_UPDATE + 1]
        );
        assert_eq!(equip.effect(EFFECT_SLOT_REFINE_DISPLAY), 0, "不占精炼展示槽");
    }

    #[test]
    fn unknown_value_is_skipped_instead_of_writing_garbage() {
        // 效果表里没有 7% 这一条，跳过而不是写 0 以外的瞎 ID。
        let mut equip = OssEquip::default();
        let written = apply_affixes(
            &mut equip,
            &prop_with_level(64),
            &[(AffixKind::PhysicalDefensePercent, 7.0)],
            &sample_table(),
        );
        assert!(written.is_empty());
        assert_eq!(equip.effect(EFFECT_SLOT_MAKE), 0);
    }

    #[test]
    fn drop_pools_follow_the_equipment_purpose() {
        use hx2_proto::goods::{EQUIP_PURPOSE_ARMOUR, EQUIP_PURPOSE_WEAPON};

        let armour = drop_affix_pool(Some(EQUIP_PURPOSE_ARMOUR));
        assert!(armour.contains(&AffixKind::PhysicalDefensePercent));
        assert!(armour.contains(&AffixKind::FireDefense));
        assert!(!armour.contains(&AffixKind::Attack), "防具不出物攻词条");
        assert!(!armour.contains(&AffixKind::FireAttack), "防具不出四系攻击");
        assert!(
            !armour.contains(&AffixKind::DamageReduce),
            "受到伤害降低是精炼专属，掉落不出"
        );

        let weapon = drop_affix_pool(Some(EQUIP_PURPOSE_WEAPON));
        assert!(weapon.contains(&AffixKind::Attack));
        assert!(weapon.contains(&AffixKind::CriticalRate));
        assert!(weapon.contains(&AffixKind::FireAttack));
        assert!(!weapon.contains(&AffixKind::PhysicalDefense), "武器不出物防词条");
        assert!(!weapon.contains(&AffixKind::HpPercent), "武器不出生命%词条");

        // 所有池子成员都必须能反查到效果 ID，否则生成时会被静默跳过。
        for kind in armour.iter().chain(weapon.iter()) {
            assert_ne!(kind.type_id(), 0, "{kind:?} 没有 TypeID");
        }
    }

    #[test]
    fn budget_points_get_rarer_the_more_they_cost() {
        // 权重必须单调递减，且档次越高平均吃更多预算（BOSS 才有 4 点）。
        let mut averages = Vec::new();
        for grade in [DropGrade::Normal, DropGrade::Elite, DropGrade::Boss] {
            let mut counts = [0usize; 6];
            let mut dice = Dice::new(20261125);
            for _ in 0..20000 {
                counts[usize::from(roll_budget_points(&mut dice, grade))] += 1;
            }
            let max_points = usize::from(grade.max_points());
            assert_eq!(
                counts[max_points + 1], 0,
                "{grade:?} 不该出 {} 点，实际 {counts:?}",
                max_points + 1
            );
            for points in 1..=max_points {
                assert!(
                    counts[points - 1] > counts[points],
                    "{grade:?} 的点数分布必须递减，实际 {counts:?}"
                );
            }
            let total: usize = counts.iter().sum();
            let weighted: usize = counts.iter().enumerate().map(|(points, n)| points * n).sum();
            averages.push(weighted as f64 / total as f64);
        }
        assert!(
            averages[0] < averages[1] && averages[1] < averages[2],
            "档次越高平均预算越多，实际 {averages:?}"
        );
    }

    #[test]
    fn normal_and_elite_drops_use_exactly_three_points() {
        let mut dice = Dice::new(20261125);
        for _ in 0..500 {
            let roll = roll_drop_attachments(&mut dice, 8, DROP_POINTS_NORMAL, None);
            assert_eq!(
                usize::from(roll.sockets) + roll.affixes.len(),
                3,
                "3 点预算必须用满：{} 孔 + {} 词条",
                roll.sockets,
                roll.affixes.len()
            );
            assert!(roll.affixes.len() <= 3);
            assert!(roll.sockets <= 3);
        }
    }

    #[test]
    fn four_point_shapes_are_boss_only_and_never_four_affixes() {
        // 4 点只有 1+3 / 2+2 / 3+1 三种形状，永远不会出 4 条属性。
        let mut dice = Dice::new(777);
        let mut shapes = std::collections::BTreeSet::new();
        for _ in 0..2000 {
            let roll = roll_drop_attachments(&mut dice, 8, DROP_POINTS_BOSS, None);
            assert_eq!(
                usize::from(roll.sockets) + roll.affixes.len(),
                4,
                "4 点预算必须用满"
            );
            assert!(
                roll.affixes.len() <= 3,
                "BOSS 也不会掉 4 条属性，实际 {}",
                roll.affixes.len()
            );
            assert!(roll.sockets <= 3);
            shapes.insert((roll.sockets, roll.affixes.len()));
        }
        assert_eq!(shapes.len(), 3, "4 点只有三种形状，实际 {shapes:?}");
        assert!(shapes.contains(&(2, 2)), "2 孔 2 属必须能出：{shapes:?}");
    }

    #[test]
    fn drop_affix_values_stay_within_the_tier_cap() {
        let mut dice = Dice::new(424242);
        for _ in 0..500 {
            let roll = roll_drop_attachments(&mut dice, 1, DROP_POINTS_NORMAL, None);
            for (kind, value) in &roll.affixes {
                let cap = affix_cap(*kind, 1);
                assert!(*value >= 1.0, "{kind:?} 的值 {value} 小于 1");
                assert!(*value <= cap, "{kind:?} 的值 {value} 超过一档上限 {cap}");
            }
        }
    }

    #[test]
    fn apply_drop_attachments_writes_sockets_and_leaves_synthesis_slots_empty() {
        let mut equip = OssEquip::default();
        let attachments = DropAttachments {
            sockets: 3,
            affixes: vec![(AffixKind::PhysicalDefensePercent, 10.0); 3],
        };
        let written = apply_drop_attachments(
            &mut equip,
            &prop_with_level(118),
            &attachments,
            &sample_table(),
        );
        assert_eq!(equip.slot_count(), 3, "孔数写进 smelt_level 低 2 位");
        assert_eq!(equip.update_count(), 0, "掉落件不精炼");
        assert_eq!(written.len(), 3);
        assert_eq!(equip.effect(EFFECT_SLOT_UPDATE), 0, "槽 3 只给合成用");
        assert_eq!(equip.effect(EFFECT_SLOT_UPDATE + 1), 0, "槽 4 只给合成用");
        assert_eq!(equip.effect(EFFECT_SLOT_REFINE_DISPLAY), 0, "槽 6 只给 +7 用");
    }

    /// 真装备表；测试环境没有 `server/data/Scp` 时返回 `None`，让调用方跳过。
    fn real_goods_table() -> Option<GoodsTable> {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/Scp");
        if !directory.is_dir() {
            return None;
        }
        let scripts = hx2_config::ScriptTables::load_directory(&directory);
        let goods = GoodsTable::from_scripts(&scripts);
        if goods.is_empty() {
            None
        } else {
            Some(goods)
        }
    }

    #[test]
    fn drop_level_window_follows_the_monster_grade() {
        // 真表长时抽样：普通 ±2 / 精英 ±3 / BOSS ±4。
        let Some(goods) = real_goods_table() else {
            return;
        };
        let effects = EffectTable::default();
        let mut dice = Dice::new(5150);
        for (grade, window) in [
            (DropGrade::Normal, 2i32),
            (DropGrade::Elite, 3),
            (DropGrade::Boss, 4),
        ] {
            for _ in 0..300 {
                let drop = roll_drop_equipment(&mut dice, 60, grade, &goods, &effects)
                    .unwrap_or_else(|| panic!("60 级附近应当有装备可掉：{grade:?}"));
                let level = i32::from(drop.level);
                assert!(
                    (level - 60).abs() <= window,
                    "{grade:?} 掉了 {level} 级装备，窗口 ±{window} 已经越界"
                );
            }
        }
    }

    #[test]
    fn dropped_equipment_starts_at_full_durability() {
        let Some(goods) = real_goods_table() else {
            return;
        };
        let effects = EffectTable::default();
        let mut dice = Dice::new(9001);
        let mut checked = 0;
        while checked < 200 {
            let Some(drop) =
                roll_drop_equipment(&mut dice, 100, DropGrade::Normal, &goods, &effects)
            else {
                break;
            };
            checked += 1;
            let Some(prop) = goods.get(drop.goods_id) else {
                panic!("掉出了表里没有的装备 {}", drop.goods_id);
            };
            let Some(equip_prop) = prop.equip.as_ref() else {
                continue;
            };
            let expected = equip_prop.durability_max.clamp(0, i32::from(i16::MAX)) as i16;
            assert_eq!(drop.equip.cur_max_endure(), expected, "上限耐久取表值");
            assert_eq!(drop.equip.cur_endure(), expected, "掉落件满耐久");
        }
        assert!(
            checked >= 200,
            "真表应当有足够的 100 级装备，实际只抽到 {checked} 件"
        );
    }
}
