use super::*;

/// 把「跑了多久 / 应该走过几格 / 服务端插值位置 / 目的地」推到屏幕上方固定公告位。
///
/// 为什么需要它：服务端只有按 `per_tile_ms` 推出来的插值位置，客户端画面上
/// 人物实际在哪，服务端看不见。把两个数同时摆到屏幕上，用户一边跑一边比，
/// 就能量出「客户端动画」和「服务端插值」差多少格 —— 这是验证移速对齐的
/// 唯一不需要抓包的办法。
///
/// 停稳后 `expected_tiles` 变成整程总格数、`elapsed_ms` 变成整程总时长，
/// 所以用户停下时面板上留的是最后一程的汇总，不会瞬间清零。
pub(crate) fn tick_gap_panels(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    if world_state.runtime.gap_panels.is_empty() {
        return;
    }
    let mut due: Vec<i64> = Vec::new();
    for (actor_id, last_push_ms) in &world_state.runtime.gap_panels {
        if now_ms.saturating_sub(*last_push_ms) >= GAP_PANEL_INTERVAL_MS {
            due.push(*actor_id);
        }
    }
    if due.is_empty() {
        return;
    }
    let mut offline: Vec<i64> = Vec::new();
    for actor_id in due {
        let Some(snapshot) = world_state.world.gap_snapshot(hx2_world::ThingId(actor_id)) else {
            offline.push(actor_id);
            continue;
        };
        let Some(writer) = state.registry.sender_of(actor_id) else {
            offline.push(actor_id);
            continue;
        };
        // `GapSnapshot` 里的 `POINTS` 是 `#[repr(C, packed)]`，直接对字段取引用
        // 会触发 E0793（misaligned reference 是 UB）。先搬到局部变量再格式化。
        let current_x = snapshot.current.x;
        let current_y = snapshot.current.y;
        let destination_x = snapshot.destination.x;
        let destination_y = snapshot.destination.y;
        let total_tiles = snapshot.total_tiles;
        let seconds = snapshot.elapsed_ms as f64 / 1000.0;
        // 四行按用户指定的字段顺序：计时（移动开始 → 服务端停稳）→ 格数 →
        // 服务端位置 → 目的地。停下时前两行定格，后两行相等，一眼能看出偏差。
        let text = format!(
            "用时：{seconds:.1}s\n行走格数：{total_tiles}\n服务器位置：{current_x}，{current_y}\n服务器目的地：{destination_x}，{destination_y}",
        );
        let _ = crate::session::domain::notice::push_help_notice(&writer, actor_id as i32, &text);
        world_state.runtime.gap_panels.insert(actor_id, now_ms);
    }
    for actor_id in offline {
        world_state.runtime.gap_panels.remove(&actor_id);
    }
}

