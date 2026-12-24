//! 公共技能与通用敌对/训练木桩判定。

use std::sync::Arc;

use crate::session::AppState;

/// 通用被动技能 ID 区间（69 强攻术 / 70 五行咒 / 71 凝甲术 / 72 护身咒 / 73 培源大法）。
#[allow(dead_code)]
pub(crate) const PASSIVE_SKILL_RANGE: std::ops::RangeInclusive<i32> = 69..=73;

/// 北郡一训练木桩模板 ID 与自动回血阈值。
pub(crate) const TRAINING_DUMMY_TEMPLATE_ID: u32 = 99_999;
pub(crate) const TRAINING_DUMMY_REFILL_THRESHOLD: u32 = 2_500_000;
pub(crate) const TRAINING_DUMMY_MAX_HP: u32 = 5_000_000;

/// 判定怪物实体是否属于敌对阵营（`camp == 0` 且非功能 NPC/守卫）。
pub(crate) fn is_hostile_monster(state: &Arc<AppState>, template_id: u32, is_npc: bool) -> bool {
    !is_npc
        && state
            .config
            .monster
            .get(template_id as i32)
            .is_some_and(|template| template.camp == 0)
}

/// 单次加锁读取角色已学技能等级及对应配置（同时返回 `learned_level` 与 `effective_level`）。
pub(crate) fn lookup_skill_level(
    state: &Arc<AppState>,
    actor_id: i64,
    skill_id: u16,
    player_level: u32,
) -> (u16, u16, Option<&hx2_config::Skill>, Option<hx2_config::SkillLevel>) {
    let learned_level = state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::skill::get_level(&database, actor_id as i32, skill_id).ok())
        .unwrap_or(0);
    let skill_cfg = state.config.skill.skill(i32::from(skill_id));
    let (skill_level, effective_level) = match skill_cfg {
        Some(skill) if learned_level > 0 => {
            let idx = usize::from(learned_level - 1);
            let lvl = skill
                .levels
                .get(idx)
                .or_else(|| skill.levels.last())
                .copied();
            (lvl, learned_level)
        }
        Some(skill) => {
            let lvl = skill
                .levels
                .iter()
                .filter(|level| level.need_level <= player_level)
                .last()
                .copied();
            (lvl, 1)
        }
        None => (None, 1),
    };
    (learned_level, effective_level, skill_cfg, skill_level)
}
