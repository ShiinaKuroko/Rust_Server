//! 世界节拍：状态结算、坐骑结算、掉落箱、怪物行为、定时存盘。

use std::sync::Arc;

use crate::session::domain::item::dropchest::tick_drop_chests;
use crate::session::domain::monster::tick_monsters;
use crate::session::domain::mount::{tick_casts, tick_riding};
use crate::session::domain::status::tick_statuses;
use crate::session::{actor, AppState, WorldState};

mod panel;
mod save;

use panel::tick_gap_panels;
use save::save_online_players;

pub(crate) use save::save_actor_position;

/// 64ms 定时器轮（对齐原版 GameServer 15.625 Hz tick）。
pub fn tick(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    tick_statuses(state, world_state, now_ms);
    tick_riding(state, world_state, now_ms);
    tick_casts(state, world_state, now_ms);
    let save_due = if now_ms.saturating_sub(world_state.last_save_ms)
        >= hx2_net::session::AUTO_SAVE_INTERVAL_MS as u64
    {
        world_state.last_save_ms = now_ms;
        true
    } else {
        false
    };
    if save_due {
        save_online_players(state, world_state, now_ms);
        crate::session::domain::item::endure::settle_endure(state, world_state);
    }
    tick_drop_chests(state, world_state);
    tick_monsters(state, world_state, now_ms);
    tick_gap_panels(state, world_state, now_ms);
}

/// 移动 gap 面板推送间隔（ms）。
const GAP_PANEL_INTERVAL_MS: u64 = 200;
