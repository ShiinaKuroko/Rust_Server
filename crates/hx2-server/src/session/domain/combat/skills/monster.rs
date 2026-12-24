//! 怪物攻击特效与怪物技能组（预留给下一阶段怪物 AI 接入）。

use hx2_proto::types::POINTS;

use crate::session::ThingId;

/// 怪物发起一次普攻或技能攻击的统一上下文（AI 阶段接入伤害结算与 `0x100E`/`0x1012` 广播）。
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct MonsterSkillCast {
    pub(crate) monster_uid: ThingId,
    pub(crate) template_id: u32,
    pub(crate) skill_id: u16,
    pub(crate) level: u16,
    pub(crate) target_uid: Option<u64>,
    pub(crate) target_tile: POINTS,
}
