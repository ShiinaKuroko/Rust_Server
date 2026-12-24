//! 战士技能组特殊规则（冲锋、斩杀、形态切换）。

pub(crate) const SKILL_JIFENGZHAN: u16 = 7;
pub(crate) const SKILL_JUEMIEZHAN: u16 = 9;
pub(crate) const STATUS_PANSHI: i32 = 17;

/// 是否需要冲锋位移至目标身边（疾风斩或射程 >= 2 的 `NeedServerAnswer` 技能）。
pub(crate) fn is_charge_skill(skill_id: u16, gun_shot: i32) -> bool {
    skill_id == SKILL_JIFENGZHAN || gun_shot >= 2
}

/// 决灭斩斩杀条件：目标当前血量低于最大血量的 30%。
pub(crate) fn should_trigger_execute(
    skill_id: u16,
    skill_level: Option<&hx2_config::SkillLevel>,
    target_cur_hp: u32,
    monster_max_hp: u32,
) -> bool {
    skill_id == SKILL_JUEMIEZHAN
        && skill_level.is_some_and(|l| l.sp_coeffient > 0)
        && u64::from(target_cur_hp) * 100 < u64::from(monster_max_hp) * 30
}
