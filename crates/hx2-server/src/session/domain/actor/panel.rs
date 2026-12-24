//! 人物面板：按职业 x 等级现算属性，含装备白字与词条加成。
//!
//! 面板是「客户端显示什么、服务端就算什么」的源头：属性同步、建角满血、
//! 施法校验、GM 面板都从这里取快照，战斗域只拿快照做一次伤害结算。

use std::sync::Arc;

use hx2_proto::equipment::EQUIPMENT_CONTAINER_ID as CONTAINER_EQUIPMENT;
use crate::session::infra::store::{load_goods_book, load_panel_inputs};
use crate::session::AppState;

/// 装备白字按升级 +N 放大。
///
/// `V = 白板 + N x (白板 / 7 + 1.5 + 0.5 x 档)`，到 +7 即 `白板 x 2 + (10.5 + 3.5 x 档)`。
/// 实测 6 件 +7（含 1 档护甲与 7 档戒指）误差 <= 3，见 `docs/HX2/数值体系-V1.md` 第 3 节。
pub(crate) fn upgraded_value(white: i32, tier: i32, plus: u32) -> f64 {
    let base = white.max(0) as f64;
    if plus == 0 {
        return base;
    }
    base + f64::from(plus) * (base / 7.0 + 1.5 + 0.5 * tier as f64)
}

/// 从装备容器汇总面板白字加成（耐久 0 跳过，白字按升级 +N 放大）。
pub(crate) fn gear_panel_bonus_from_book(
    goods_table: &hx2_config::GoodsTable,
    book: &hx2_world::GoodsBook,
    actor_id: i32,
) -> hx2_actor::GearBonus {
    let mut gear = hx2_actor::GearBonus::default();
    let mut piece_lines: Vec<String> = Vec::new();
    let Some(container) = book.container(CONTAINER_EQUIPMENT) else {
        return gear;
    };
    for (place, goods) in container.iter() {
        if goods.goods_id <= 0 {
            continue;
        }
        if hx2_world::is_slot_broken(container, place as u8) {
            piece_lines.push(format!("  格{place} id={} 耐久=0 已跳过", goods.goods_id));
            continue;
        }
        let Some(prop) = goods_table.get(goods.goods_id) else {
            continue;
        };
        let Some(equip) = prop.equip.as_ref() else {
            continue;
        };
        let plus = goods
            .equip
            .as_ref()
            .map(|block| u32::from(block.update_count()))
            .unwrap_or(0);
        let tier = prop.grade;
        let scale = |min_value: i32, max_value: i32| -> (f64, f64) {
            (
                upgraded_value(min_value, tier, plus),
                upgraded_value(max_value, tier, plus),
            )
        };
        let (a_min, a_max) = scale(equip.damage_min, equip.damage_max);
        gear.attack.0 += a_min;
        gear.attack.1 += a_max;
        let (ma_min, ma_max) = scale(equip.magic_attack_min, equip.magic_attack_max);
        gear.magic_attack.0 += ma_min;
        gear.magic_attack.1 += ma_max;
        let (pd_min, pd_max) = scale(equip.defense_min, equip.defense_max);
        gear.physical_defense.0 += pd_min;
        gear.physical_defense.1 += pd_max;
        let (md_min, md_max) = scale(equip.magic_defense_min, equip.magic_defense_max);
        gear.magic_defense.0 += md_min;
        gear.magic_defense.1 += md_max;
        let mut detail = Vec::new();
        if equip.damage_max > 0 {
            detail.push(format!(
                "物攻{}~{}->{a_min:.1}~{a_max:.1}",
                equip.damage_min, equip.damage_max
            ));
        }
        if equip.magic_attack_max > 0 {
            detail.push(format!(
                "法攻{}~{}->{ma_min:.1}~{ma_max:.1}",
                equip.magic_attack_min, equip.magic_attack_max
            ));
        }
        if equip.defense_max > 0 {
            detail.push(format!(
                "物防{}~{}->{pd_min:.1}~{pd_max:.1}",
                equip.defense_min, equip.defense_max
            ));
        }
        if equip.magic_defense_max > 0 {
            detail.push(format!(
                "法防{}~{}->{md_min:.1}~{md_max:.1}",
                equip.magic_defense_min, equip.magic_defense_max
            ));
        }
        if !detail.is_empty() {
            piece_lines.push(format!(
                "  格{place} {}(id={},档{tier},+{plus}): {}",
                prop.name,
                goods.goods_id,
                detail.join(" ")
            ));
        }
    }
    if !piece_lines.is_empty() {
        let mut report = format!(
            "[公式DEBUG][装备白字] actor={actor_id} 共{}件 (公式: 白板+N*(白板/7+1.5+0.5*档))",
            piece_lines.len()
        );
        for line in &piece_lines {
            report.push('\n');
            report.push_str(line);
        }
        report.push_str(&format!(
            "\n  合计: 物攻={:.1}~{:.1} 法攻={:.1}~{:.1} 物防={:.1}~{:.1} 法防={:.1}~{:.1}",
            gear.attack.0,
            gear.attack.1,
            gear.magic_attack.0,
            gear.magic_attack.1,
            gear.physical_defense.0,
            gear.physical_defense.1,
            gear.magic_defense.0,
            gear.magic_defense.1,
        ));
        log_cached_report(&GEAR_DEBUG_REPORT, actor_id, &report);
    }
    gear
}

/// 把一件装备的效果槽按组格式化成日志串（诊断用，不参与数值计算）。
///
/// 槽位顺序与原厂 `SrcServer/ThingServer/Equipment.cpp:253-257` 一致：
/// 制造 0~2、升级 3~4、精炼隐藏 5~6、宝石 7~9、卡片 10~12。
/// 装备槽 0~9 全部计入（含精炼槽 5/6）。客户端第 14 段（`WndMgr!0x1002D3E0`）对这两槽
/// 没有任何前置门会照画，所以服务端也必须算；卡片槽 10~12 才跳过（`GetEffect` 硬边界 `n < 0xA`）。
/// 效果槽按组打印：`制造[2523,123,4323] 升级[2723,523] 精炼[4745] 宝石[4210,4210,4210]`。
fn format_effect_slots(equip: &hx2_proto::goods::OssEquip) -> String {
    use hx2_proto::goods::{
        EFFECT_ID_NONE, EFFECT_ID_UNPUNCHED, EFFECT_SLOT_CARD, EFFECT_SLOT_CARD_COUNT,
        EFFECT_SLOT_GEM, EFFECT_SLOT_GEM_COUNT, EFFECT_SLOT_MAKE, EFFECT_SLOT_MAKE_COUNT,
        EFFECT_SLOT_REFINE, EFFECT_SLOT_REFINE_COUNT, EFFECT_SLOT_UPDATE, EFFECT_SLOT_UPDATE_COUNT,
    };
    let groups = [
        ("制造", EFFECT_SLOT_MAKE, EFFECT_SLOT_MAKE_COUNT),
        ("升级", EFFECT_SLOT_UPDATE, EFFECT_SLOT_UPDATE_COUNT),
        ("精炼", EFFECT_SLOT_REFINE, EFFECT_SLOT_REFINE_COUNT),
        ("宝石", EFFECT_SLOT_GEM, EFFECT_SLOT_GEM_COUNT),
        ("卡片", EFFECT_SLOT_CARD, EFFECT_SLOT_CARD_COUNT),
    ];
    let mut parts = Vec::new();
    for (label, start, count) in groups {
        let ids: Vec<String> = (start..start + count)
            .map(|slot| equip.effect(slot))
            .filter(|id| *id != EFFECT_ID_NONE && *id != EFFECT_ID_UNPUNCHED)
            .map(|id| id.to_string())
            .collect();
        if !ids.is_empty() {
            parts.push(format!("{label}[{}]", ids.join(",")));
        }
    }
    if parts.is_empty() {
        "（无效果槽）".to_string()
    } else {
        parts.join(" ")
    }
}

/// 词条报表的「变了才打」缓存，键是角色 id。
///
/// 不打缓存的话每次施法 `player_panel` 都会把整张表刷一遍，日志就没法看了。
static AFFIX_REPORT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, String>>> =
    std::sync::OnceLock::new();
static GEAR_DEBUG_REPORT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, String>>> =
    std::sync::OnceLock::new();
static PANEL_DEBUG_REPORT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, String>>> =
    std::sync::OnceLock::new();

fn log_cached_report(
    slot: &std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, String>>>,
    actor_id: i32,
    report: &str,
) {
    let cache = slot.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let Ok(mut cache) = cache.lock() else {
        return;
    };
    if cache.get(&actor_id).map(String::as_str) == Some(report) {
        return;
    }
    println!("{report}");
    cache.insert(actor_id, report.to_string());
}

fn log_affix_report(actor_id: i32, report: &str) {
    log_cached_report(&AFFIX_REPORT, actor_id, report);
}

/// 离图时清理该角色的面板日志缓存，防止长跑进程内存只增不减。
pub(crate) fn clear_panel_debug_cache(actor_id: i32) {
    for slot in [&AFFIX_REPORT, &GEAR_DEBUG_REPORT, &PANEL_DEBUG_REPORT] {
        if let Some(mutex) = slot.get() {
            if let Ok(mut cache) = mutex.lock() {
                cache.remove(&actor_id);
            }
        }
    }
}

/// 幻师幻化形态状态组 ID（男 51 / 女 77）。
pub(crate) const PRIEST_SHAPESHIFT_GROUPS: [i32; 2] = [51, 77];

/// 从角色当前生效的状态列表中汇总面板加成与幻化形态标记。
///
/// 幻师幻化形态（组 51 / 77）在 `hx2_actor::PanelInput.shapeshift = true` 中已经将
/// 基础物防乘以 1.4 并附加敏捷转物攻，因此此处必须清零其 `physical_defense_pct`，
/// 避免与状态表里的 `TypeID 25 (+40%)` 双重结算。
pub(crate) fn status_panel_state(
    list: &[hx2_actor::status::ActiveStatus],
) -> (hx2_actor::StatusBonuses, bool) {
    let mut total = hx2_actor::StatusBonuses::default();
    let mut shapeshift = false;
    for status in list {
        if PRIEST_SHAPESHIFT_GROUPS.contains(&status.group_id) {
            shapeshift = true;
            let mut b = status.bonuses;
            b.physical_defense_pct = 0;
            total.add(b);
        } else {
            total.add(status.bonuses);
        }
    }
    (total, shapeshift)
}

/// 打印完整 6 段面板计算公式 DEBUG 日志（变动时输出，`"进图"` 时无条件输出）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn log_panel_formula_debug(
    tag: &str,
    actor_id: i32,
    job: u32,
    level: u32,
    base_five: hx2_actor::FiveAttr,
    gear: &hx2_actor::GearBonus,
    affix: &hx2_actor::AffixSum,
    buff: &hx2_actor::StatusBonuses,
    shapeshift: bool,
    panel: &hx2_actor::Panel,
) {
    let base = hx2_actor::level_base(job, level);
    let af = affix.five_bonus();
    let total_five = hx2_actor::FiveAttr {
        strength: base_five.strength + af.strength,
        constitution: base_five.constitution + af.constitution,
        dexterity: base_five.dexterity + af.dexterity,
        wisdom: base_five.wisdom + af.wisdom,
        spirit: base_five.spirit + af.spirit,
    };
    let derived = total_five.derive();
    let add_gear = affix.additive_gear();
    let mul = affix.multiplier();
    let combat = affix.combat_bonus();
    let elem_atk = affix.elemental_attack();
    let elem_def = affix.elemental_defense();
    let job_name = match job {
        1 => "战士",
        2 => "法师",
        3 => "幻师",
        4 => "暗巫",
        _ => "未知",
    };
    let shape_tag = if job == 3 {
        format!(" 幻化={}", if shapeshift { "是" } else { "否" })
    } else {
        String::new()
    };
    let report = format!(
        "[公式DEBUG][面板:{tag}] actor={actor_id} 职业={job_name}({job}) Lv.{level}{shape_tag}\n\
         \x20 ① 等级基础: HP={:.1} MP={:.1} 物攻={:.1} 法攻={:.1} 物防={:.1} 法防={:.1}\n\
         \x20 ② 五维(基+词=合): 力{}+{}={} 体{}+{}={} 敏{}+{}={} 智{}+{}={} 精{}+{}={}\n\
         \x20    -> 派生: HP+{:.1} MP+{:.1} 物攻+{:.1} 法攻+{:.1} 物防+{:.1} 法防+{:.1} 物暴={:.1}% 法暴={:.1}%\n\
         \x20 ③ 装备白字(+N放大): 物攻={:.1}~{:.1} 法攻={:.1}~{:.1} 物防={:.1}~{:.1} 法防={:.1}~{:.1}\n\
         \x20 ④ 词条: 加算(HP+{:.0} MP+{:.0} 物攻+{:.0}~{:.0} 法攻+{:.0}~{:.0} 物防+{:.0} 法防+{:.0}) 元素攻={elem_atk:?} 元素防={elem_def:?}\n\
         \x20    乘算(HP×{:.2} MP×{:.2} 物攻×{:.2} 法攻×{:.2} 物防×{:.2} 法防×{:.2}) 结算(物暴+{:.1}% 法暴+{:.1}% 减伤+{:.1}%)\n\
         \x20 ⑤ 状态Buff(含被动): HP+{}({:+}%) 物攻+{}({:+}%) 法攻+{}({:+}%) 物防+{}({:+}%) 法防+{}({:+}%)\n\
         \x20 ⑥ 最终面板: HP={:.0} MP={:.0} 物攻={:.0}~{:.0} 法攻={:.0}~{:.0} 物防={:.0}~{:.0} 法防={:.0}~{:.0} 四系防={:.0}/{:.0}/{:.0}/{:.0} 总物暴={:.1}% 总法暴={:.1}%",
        base.hp, base.mana, base.attack, base.magic_attack, base.physical_defense, base.magic_defense,
        base_five.strength, af.strength, total_five.strength,
        base_five.constitution, af.constitution, total_five.constitution,
        base_five.dexterity, af.dexterity, total_five.dexterity,
        base_five.wisdom, af.wisdom, total_five.wisdom,
        base_five.spirit, af.spirit, total_five.spirit,
        derived.hp_max, derived.mp_max, derived.close_a, derived.magic_a, derived.close_d, derived.magic_d,
        derived.close_crit * 100.0, derived.magic_crit * 100.0,
        gear.attack.0, gear.attack.1, gear.magic_attack.0, gear.magic_attack.1,
        gear.physical_defense.0, gear.physical_defense.1, gear.magic_defense.0, gear.magic_defense.1,
        add_gear.hp, add_gear.mp, add_gear.attack.0, add_gear.attack.1, add_gear.magic_attack.0, add_gear.magic_attack.1,
        add_gear.physical_defense.0, add_gear.magic_defense.0,
        mul.hp, mul.mp, mul.attack, mul.magic_attack, mul.physical_defense, mul.magic_defense,
        combat.crit_rate * 100.0, combat.magic_crit_rate * 100.0, combat.damage_reduce * 100.0,
        buff.hp_max, buff.hp_max_pct, buff.attack, buff.attack_pct, buff.magic_attack, buff.magic_attack_pct, buff.physical_defense, buff.physical_defense_pct, buff.magic_defense, buff.magic_defense_pct,
        panel.hp_max, panel.mp_max,
        panel.attack.0, panel.attack.1,
        panel.magic_attack.0, panel.magic_attack.1,
        panel.physical_defense.0, panel.physical_defense.1,
        panel.magic_defense.0, panel.magic_defense.1,
        panel.fire_defense.0, panel.ice_defense.0, panel.lightning_defense.0, panel.dark_defense.0,
        (panel.crit_rate + combat.crit_rate).clamp(0.0, 1.0) * 100.0,
        (panel.magic_crit_rate + combat.magic_crit_rate).clamp(0.0, 1.0) * 100.0,
    );
    if tag == "进图" {
        println!("{report}");
        if let Ok(mut cache) = PANEL_DEBUG_REPORT
            .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
            .lock()
        {
            cache.insert(actor_id, report);
        }
    } else {
        log_cached_report(&PANEL_DEBUG_REPORT, actor_id, &report);
    }
}

/// 从已加载账本汇总装备词条（槽 0~9 计入，卡片槽 10~12 按客户端硬边界跳过）。
pub(crate) fn gear_affix_sum_from_book(
    state: &Arc<AppState>,
    book: &hx2_world::GoodsBook,
    actor_id: i32,
) -> hx2_actor::AffixSum {
    let mut sum = hx2_actor::AffixSum::new();
    let Some(container) = book.container(CONTAINER_EQUIPMENT) else {
        return sum;
    };
    let mut lines: Vec<String> = Vec::new();
    for (place, goods) in container.iter() {
        if goods.goods_id <= 0 || hx2_world::is_slot_broken(container, place as u8) {
            continue;
        }
        let Some(equip) = goods.equip.as_ref() else {
            continue;
        };
        let mut counted = 0usize;
        for (slot, effect_id) in equip.effects() {
            // 客户端 `CEquipment::GetEffect`（ThingClient!0x100124B0）有硬边界
            // `if (n < 0xA)`：槽 10~12 是卡片槽，客户端永远读不到，算了也不会显示。
            // 按「客户端显示什么服务端就算什么」反向对齐：这三格不参与面板。
            if slot >= hx2_proto::goods::EFFECT_SLOT_CARD {
                continue;
            }
            let Some(entry) = state.config.effects.get(i32::from(effect_id)) else {
                lines.push(format!("     格{place} 效果 ID {effect_id} 不在效果表里，跳过"));
                continue;
            };
            let Ok(type_id) = u16::try_from(entry.type_id) else {
                continue;
            };
            let Some(kind) = hx2_actor::AffixKind::from_type_id(type_id) else {
                lines.push(format!(
                    "     格{place} 效果 {effect_id}（TypeID {type_id} 名字「{}」）不映射到任何词条，跳过",
                    entry.name
                ));
                continue;
            };
            sum.add(kind, f64::from(entry.params));
            counted += 1;
        }
        if counted == 0 {
            continue;
        }
        let name = state
            .config
            .goods
            .get(goods.goods_id)
            .map(|prop| prop.name.as_str())
            .unwrap_or("?");
        let plus = equip.update_count();
        lines.push(format!(
            "     格{place} {name}({}) +{plus} {}",
            goods.goods_id,
            format_effect_slots(equip)
        ));
    }
    if !lines.is_empty() {
        let mut report = format!("[词条] 角色 {actor_id}：{} 件装备带词条", lines.len());
        for line in &lines {
            report.push('\n');
            report.push_str(line);
        }
        report.push_str("\n     合计 ");
        report.push_str(&sum.describe());
        log_affix_report(actor_id, &report);
    }
    sum
}

/// 从数据库加载账本并汇总装备词条（供 GM 查询等单次调用路径复用）。
pub(crate) fn gear_affix_sum(state: &Arc<AppState>, actor_id: i32) -> hx2_actor::AffixSum {
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    gear_affix_sum_from_book(state, &book, actor_id)
}

/// 施法者的面板快照：物攻 / 法攻 / 双暴击 / 双防御都在里面，等级单独带出来。
pub(crate) struct PlayerPanel {
    pub(crate) panel: hx2_actor::Panel,
    pub(crate) level: u32,
    /// 职业（lCampID，1~4）。施法时要拿它校验技能归属。
    pub(crate) job: u32,
    /// 性别（lSex，1 = 男 / 2 = 女）。幻师转换按性别区分状态 51 / 77。
    pub(crate) sex: u8,
    /// 五维（基础 + 装备词条五维），用于治疗精神系数等派生计算。
    pub(crate) five: hx2_actor::FiveAttr,
    /// 四系攻击词条合计（火 / 冰 / 电 / 暗），对应法术元素伤害时叠加。
    pub(crate) elemental_attack: [f64; 4],
    /// 结算期词条（精炼 +7 的致命 / 减伤），伤害公式里叠加到面板暴击率上。
    pub(crate) combat: hx2_actor::CombatBonus,
}

impl PlayerPanel {
    /// 按技能属性在面板 `[min, max]` 区间内掷骰取攻击力（元素技能叠加对应元素攻击词条）。
    pub(crate) fn roll_attack(
        &self,
        element: Option<hx2_actor::DamageElement>,
        roll_range: impl FnOnce(i32, i32) -> i32,
    ) -> f64 {
        use hx2_actor::DamageElement;
        let (min_a, max_a, bonus) = match element {
            Some(DamageElement::Fire) => (
                self.panel.magic_attack.0,
                self.panel.magic_attack.1,
                self.elemental_attack[0],
            ),
            Some(DamageElement::Ice) => (
                self.panel.magic_attack.0,
                self.panel.magic_attack.1,
                self.elemental_attack[1],
            ),
            Some(DamageElement::Lightning) => (
                self.panel.magic_attack.0,
                self.panel.magic_attack.1,
                self.elemental_attack[2],
            ),
            Some(DamageElement::Dark) => (
                self.panel.magic_attack.0,
                self.panel.magic_attack.1,
                self.elemental_attack[3],
            ),
            Some(DamageElement::Physical) | None => (self.panel.attack.0, self.panel.attack.1, 0.0),
        };
        let lo = min_a.round().max(0.0) as i32;
        let hi = max_a.round().max(min_a.round()).max(0.0) as i32;
        f64::from(roll_range(lo, hi)) + bonus
    }
}

/// 从已学技能记录汇总通用被动技能（69~73）加成。
pub(crate) fn passive_skill_bonuses_from_records(
    state: &Arc<AppState>,
    learned: &[hx2_db::skill::ActorSkillRecord],
) -> hx2_actor::StatusBonuses {
    let mut total = hx2_actor::StatusBonuses::default();
    for record in learned {
        let gid = i32::from(record.skill_id);
        if !(69..=73).contains(&gid) || record.level == 0 {
            continue;
        }
        let Some((_group, level)) = state
            .config
            .statuses
            .level_of(gid, i32::from(record.level))
        else {
            continue;
        };
        if let Ok(mut impact) = hx2_actor::status::status_impact(level, &state.config.effects) {
            hx2_actor::status::apply_hybrid_skill_buff(
                gid,
                i32::from(record.level),
                &mut impact.bonuses,
            );
            total.add(impact.bonuses);
        }
    }
    total
}

/// 面板计算完整快照（单次加锁加载，供 `send_hero_context` 与战斗共用）。
pub(crate) struct ComputedHeroPanel {
    pub(crate) record: hx2_proto::contracts_db::SActorUpdate_Set,
    pub(crate) player: PlayerPanel,
    pub(crate) five_slots: [u32; 5],
    pub(crate) shenmo: hx2_db::shenmo::ShenmoRecord,
}

/// 单次 DB 锁 + 单次 `GoodsBook` 反序列化计算完整面板。
pub(crate) fn compute_hero_panel(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
    shapeshift: bool,
    log_tag: &str,
) -> Option<ComputedHeroPanel> {
    compute_hero_panel_ex(state, actor_id, buff, shapeshift, false, log_tag)
}

/// 同 `compute_hero_panel`，并支持传入神魔变身激活态以叠加 11 阶变身加成。
pub(crate) fn compute_hero_panel_ex(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
    shapeshift: bool,
    shenmo_transformed: bool,
    log_tag: &str,
) -> Option<ComputedHeroPanel> {
    let inputs = load_panel_inputs(&state.database, &state.config.goods, actor_id as i32)?;
    let job = (inputs.record.lCampID as u32).max(1);
    let sex = inputs.record.lSex;
    let level = (inputs.record.lExploitLevel as u32).max(1);
    let five = hx2_actor::five_attr_at(job, level);
    let gear = gear_panel_bonus_from_book(&state.config.goods, &inputs.book, actor_id as i32);
    let affix = gear_affix_sum_from_book(state, &inputs.book, actor_id as i32);
    let mut merged_buff = buff;
    merged_buff.add(passive_skill_bonuses_from_records(state, &inputs.learned_skills));
    let train_permanent = if inputs.shenmo.side > 0 && inputs.shenmo.train_level > 0 {
        let occ = hx2_config::shenmo_occupation(job, u32::from(inputs.shenmo.side));
        state
            .config
            .train
            .prop(occ, u32::from(inputs.shenmo.train_level))
            .map(|p| hx2_actor::TrainPermanentBonus {
                five: hx2_actor::FiveAttr {
                    strength: p.strength,
                    constitution: p.constitution,
                    wisdom: p.intelligence,
                    spirit: p.spirit,
                    dexterity: p.dexterity,
                },
                hp: p.hp,
                mp: p.mp,
            })
            .unwrap_or_default()
    } else {
        hx2_actor::TrainPermanentBonus::default()
    };
    let shenmo_bonus = if shenmo_transformed && inputs.shenmo.side > 0 && inputs.shenmo.train_level > 0 {
        hx2_actor::shenmo_bonus(u32::from(inputs.shenmo.train_level))
    } else {
        hx2_actor::ShenmoBonus::default()
    };
    let input = hx2_actor::PanelInput {
        job,
        level,
        five,
        gear,
        shenmo: shenmo_bonus,
        train_permanent,
        shapeshift,
        buff: merged_buff,
    };
    let panel = if affix.is_empty() {
        hx2_actor::build_panel(&input)
    } else {
        hx2_actor::build_panel_with_affix(&input, &affix)
    };
    log_panel_formula_debug(
        log_tag,
        actor_id as i32,
        job,
        level,
        five,
        &gear,
        &affix,
        &merged_buff,
        shapeshift,
        &panel,
    );
    let affix_five = affix.five_bonus();
    let effective_five = hx2_actor::FiveAttr {
        strength: five.strength + train_permanent.five.strength + affix_five.strength,
        constitution: five.constitution + train_permanent.five.constitution + affix_five.constitution,
        dexterity: five.dexterity + train_permanent.five.dexterity + affix_five.dexterity,
        wisdom: five.wisdom + train_permanent.five.wisdom + affix_five.wisdom,
        spirit: five.spirit + train_permanent.five.spirit + affix_five.spirit,
    };
    let five_slots = [
        effective_five.strength.max(0) as u32,
        effective_five.constitution.max(0) as u32,
        effective_five.wisdom.max(0) as u32,
        effective_five.spirit.max(0) as u32,
        effective_five.dexterity.max(0) as u32,
    ];
    Some(ComputedHeroPanel {
        record: inputs.record,
        player: PlayerPanel {
            panel,
            level,
            job,
            sex,
            five: effective_five,
            elemental_attack: affix.elemental_attack(),
            combat: affix.combat_bonus(),
        },
        five_slots,
        shenmo: inputs.shenmo,
    })
}

/// 按库里的职业 × 等级现算一份面板（默认非幻化）。
pub(crate) fn player_panel(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
) -> Option<PlayerPanel> {
    player_panel_with_shape(state, actor_id, buff, false)
}

/// 按库里的职业 × 等级 × 幻化形态现算一份面板。
pub(crate) fn player_panel_with_shape(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
    shapeshift: bool,
) -> Option<PlayerPanel> {
    compute_hero_panel(state, actor_id, buff, shapeshift, "战斗").map(|c| c.player)
}

/// 面板的血蓝上限（建角时按最终面板写满血用）。
///
/// lCurHP / lCurPW 是 u16（0..65535），120 级带满词条约 4 万，仍在范围内；
/// 只有极端叠加（神魔 + 幻化 + 全词条）才可能触顶，那时告警并由写库处钳制。
pub(crate) fn panel_hp_mp_max(state: &Arc<AppState>, actor_id: i64) -> Option<(i32, i32)> {
    let snapshot = player_panel(state, actor_id, hx2_actor::StatusBonuses::default())?;
    let hp = snapshot.panel.hp_max.round().max(1.0) as i32;
    let mp = snapshot.panel.mp_max.round().max(1.0) as i32;
    if hp > i32::from(u16::MAX) || mp > i32::from(u16::MAX) {
        println!(
            "[面板] 角色 {actor_id} 的血蓝上限 {hp}/{mp} 超过 u16 存档上限 65535，写入时会被钳制"
        );
    }
    Some((hp, mp))
}

/// 一行面板快照，`affixshow` 用。术语与游戏内面板一致。
pub(crate) fn describe_panel(state: &Arc<AppState>, actor_id: i64) -> Option<String> {
    let snapshot = player_panel(state, actor_id, hx2_actor::StatusBonuses::default())?;
    let panel = &snapshot.panel;
    let bonus = &snapshot.combat;
    let mut text = format!(
        "职业{} 等级{} | 生命 {:.0} 法术 {:.0} | 物攻 {:.0}-{:.0} 法攻 {:.0}-{:.0} | 物防 {:.0}-{:.0} 法防 {:.0}-{:.0} | 火冰电暗 {:.0}/{:.0}/{:.0}/{:.0}",
        snapshot.job,
        snapshot.level,
        panel.hp_max,
        panel.mp_max,
        panel.attack.0,
        panel.attack.1,
        panel.magic_attack.0,
        panel.magic_attack.1,
        panel.physical_defense.0,
        panel.physical_defense.1,
        panel.magic_defense.0,
        panel.magic_defense.1,
        panel.fire_defense.0,
        panel.ice_defense.0,
        panel.lightning_defense.0,
        panel.dark_defense.0,
    );
    text.push_str(&format!(
        " | 暴击 {:.1}%/法 {:.1}%",
        (panel.crit_rate + bonus.crit_rate) * 100.0,
        (panel.magic_crit_rate + bonus.magic_crit_rate) * 100.0
    ));
    if bonus.damage_reduce != 0.0 {
        text.push_str(&format!(" | 受伤 {:.1}%", -bonus.damage_reduce * 100.0));
    }
    Some(text)
}