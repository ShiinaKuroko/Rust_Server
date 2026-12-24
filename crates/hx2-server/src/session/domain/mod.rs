//! 功能模块层：每个子模块 = 一组原子规则 + 原子动作。
//!
//! 模块之间原则上互不调用，共享的原子能力下沉 `infra`，跨域组合放 `contract`。
//!
//! 现状（2026-12-12 实测，扫 `crate::session::domain::X` 引用）：
//! - world → actor / item / notice / status
//! - item → actor / mount / notice / status / world
//! - mount → actor / notice / status / world
//! - status → actor / notice / world
//! - actor 是叶子，不引用其它域
//!
//! 两组真实双向（业务本质，不是笔误）：
//! - item ↔ world：物品变更后要重发主角上下文（读世界里的坐标与行走模式），
//!   世界侧又要读物品（掉落箱、耐久、仓库）。
//! - status ↔ world：状态 tick 由世界驱动，状态变化后同样要重发主角上下文。
//!
//! 两条环的共同结点是 `world::scene_enter::replay_hero_context`：它要
//! AppState + WorldState 的完整状态，下沉 `infra` 拿不到，上提 `contract` 又成了
//! domain→contract 反向依赖。6 人本地服不值得为它引事件总线，保持现状。

pub(crate) mod actor;
pub(crate) mod chat;
pub(crate) mod combat;
pub(crate) mod item;
pub(crate) mod monster;
pub(crate) mod mount;
pub(crate) mod notice;
pub(crate) mod npc;
pub(crate) mod shenmo;
pub(crate) mod skill;
pub(crate) mod status;
pub(crate) mod task;
pub(crate) mod world;
