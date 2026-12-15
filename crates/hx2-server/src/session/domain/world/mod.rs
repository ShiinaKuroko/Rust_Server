//! 世界系统：地图与进出图、九宫格同步、移动、刷怪、战斗。
//!
//! 世界状态由 `WorldLoop` 线程独占持有；对外的动作入口从 `contract` 进来，
//! 但 item / status 这两个域会直接调本域的原子能力（重发主角上下文、tick 状态）。

pub(crate) mod combat;
pub(crate) mod movement;
pub(crate) mod runtime;
pub(crate) mod scene;
pub(crate) mod scene_enter;
pub(crate) mod world_loop;
pub(crate) mod world_tick;
