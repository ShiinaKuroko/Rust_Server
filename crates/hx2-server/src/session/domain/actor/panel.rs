//! 人物面板：按职业 x 等级现算属性，含装备白字与词条加成。
//!
//! 面板是「客户端显示什么、服务端就算什么」的源头：属性同步、建角满血、
//! 施法校验、GM 面板都从这里取快照，战斗域只拿快照做一次伤害结算。

use std::sync::Arc;

use hx2_db::actor;

use hx2_proto::equipment::EQUIPMENT_CONTAINER_ID as CONTAINER_EQUIPMENT;
use crate::session::infra::store::load_goods_book;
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

/// 从装备容器汇总面板白字加成（四攻防的 min/max）。
///
/// 两条必须遵守的规则：
/// 1. **耐久 0 的件跳过** —— 原厂 `CEquipment::OnEquip` 在 `nWareCur <= 0` 时直接
///    return（`SrcServer/ThingServer/Equipment.cpp:1039`），装备还在身上但属性全失效。
/// 2. 白字按升级次数放大，档位取配置表的「基础物品档次」。
pub(crate) fn gear_panel_bonus(state: &Arc<AppState>, actor_id: i32) -> hx2_actor::GearBonus {
    let mut gear = hx2_actor::GearBonus::default();
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let Some(container) = book.container(CONTAINER_EQUIPMENT) else {
        return gear;
    };
    for (place, goods) in container.iter() {
        if goods.goods_id <= 0 {
            continue;
        }
        if hx2_world::is_slot_broken(container, place as u8) {
            continue;
        }
        let Some(prop) = state.config.goods.get(goods.goods_id) else {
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
        let (min_value, max_value) = scale(equip.damage_min, equip.damage_max);
        gear.attack.0 += min_value;
        gear.attack.1 += max_value;
        let (min_value, max_value) = scale(equip.magic_attack_min, equip.magic_attack_max);
        gear.magic_attack.0 += min_value;
        gear.magic_attack.1 += max_value;
        let (min_value, max_value) = scale(equip.defense_min, equip.defense_max);
        gear.physical_defense.0 += min_value;
        gear.physical_defense.1 += max_value;
        let (min_value, max_value) = scale(equip.magic_defense_min, equip.magic_defense_max);
        gear.magic_defense.0 += min_value;
        gear.magic_defense.1 += max_value;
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

fn log_affix_report(actor_id: i32, report: &str) {
    let cache = AFFIX_REPORT.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let Ok(mut cache) = cache.lock() else {
        return;
    };
    if cache.get(&actor_id).map(String::as_str) == Some(report) {
        return;
    }
    println!("{report}");
    cache.insert(actor_id, report.to_string());
}

/// 从装备容器汇总词条（13 个效果槽 → 效果表 `TypeID` → 词条类型）。
///
/// 槽位顺序与原厂 `SrcServer/ThingServer/Equipment.cpp:253-257` 一致：
/// 制造 0~2、升级 3~4、精炼隐藏 5~6、宝石 7~9、卡片 10~12。
/// 槽 0~9 全部计入（含精炼槽 5/6）：客户端第 14 段对这两槽没有前置门，会照画，服务端必须算；
/// 卡片槽 10~12 跳过（`GetEffect` 硬边界 `n < 0xA`）。
///
/// 每次调用都会重拼一份报表，但只在**内容变化时**才打印（见 [`log_affix_report`]）。
pub(crate) fn gear_affix_sum(state: &Arc<AppState>, actor_id: i32) -> hx2_actor::AffixSum {
    let mut sum = hx2_actor::AffixSum::new();
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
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

/// 施法者的面板快照：物攻 / 法攻 / 双暴击 / 双防御都在里面，等级单独带出来。
pub(crate) struct PlayerPanel {
    pub(crate) panel: hx2_actor::Panel,
    pub(crate) level: u32,
    /// 职业（lCampID，1~4）。施法时要拿它校验技能归属。
    pub(crate) job: u32,
    /// 结算期词条（精炼 +7 的致命 / 减伤），伤害公式里叠加到面板暴击率上。
    pub(crate) combat: hx2_actor::CombatBonus,
}

/// 按库里的职业 × 等级现算一份面板（数值体系 V1，含装备白字）。
///
/// 职业存在 `lCampID`（建角色时写 1~4），等级是 `lExploitLevel`（1~120）。
pub(crate) fn player_panel(
    state: &Arc<AppState>,
    actor_id: i64,
    buff: hx2_actor::StatusBonuses,
) -> Option<PlayerPanel> {
    let record = {
        let database = state.database.lock().ok()?;
        actor::load(&database, actor_id as i32).ok().flatten()?
    };
    let job = (record.lCampID as u32).max(1);
    let level = (record.lExploitLevel as u32).max(1);
    let five = hx2_actor::five_attr_at(job, level);
    let gear = gear_panel_bonus(state, actor_id as i32);
    let affix = gear_affix_sum(state, actor_id as i32);
    let input = hx2_actor::PanelInput {
        job,
        level,
        five,
        gear,
        buff,
        ..hx2_actor::PanelInput::default()
    };
    // 一条词条都没有时走轻路径，省掉三段合并。
    let panel = if affix.is_empty() {
        hx2_actor::build_panel(&input)
    } else {
        hx2_actor::build_panel_with_affix(&input, &affix)
    };
    Some(PlayerPanel {
        panel,
        level,
        job,
        combat: affix.combat_bonus(),
    })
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