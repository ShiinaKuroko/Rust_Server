//! 怪物与 NPC 运行时域：刷怪、AI 行为（游荡/巡逻）与怪物 Debuff 结算。

pub(crate) mod ai;
pub(crate) mod debuff;
pub(crate) mod spawn;

pub(crate) use ai::tick_monsters;
pub(crate) use spawn::spawn_map_things;
