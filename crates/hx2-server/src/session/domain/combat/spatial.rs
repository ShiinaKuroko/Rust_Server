//! 战斗空间几何计算：冲锋落点、瞬移射线、前方距离钳制、AOE 目标检索。

use std::sync::Arc;

use hx2_proto::types::POINTS;

use crate::session::domain::combat::skills::common::is_hostile_monster;
use crate::session::{AppState, WorldState};

/// 冲锋落点：优先取目标沿连线退一格的可走相邻格，不可走则取目标 8 邻格中离施法者最近的空位。
pub(crate) fn pick_charge_destination(
    world_state: &WorldState,
    map_id: i32,
    from: POINTS,
    target: POINTS,
) -> Option<POINTS> {
    let map = world_state.world.map(map_id)?;
    let dx = (i32::from(from.x) - i32::from(target.x)).signum() as i16;
    let dy = (i32::from(from.y) - i32::from(target.y)).signum() as i16;
    let preferred = POINTS::new(target.x + dx, target.y + dy);
    if preferred != target && map.is_walkable(preferred) {
        return Some(preferred);
    }
    let mut candidates: Vec<POINTS> = Vec::new();
    for oy in -1..=1i16 {
        for ox in -1..=1i16 {
            if ox == 0 && oy == 0 {
                continue;
            }
            let p = POINTS::new(target.x + ox, target.y + oy);
            if map.is_walkable(p) {
                candidates.push(p);
            }
        }
    }
    candidates.sort_by_key(|p| {
        let ddx = i32::from(p.x) - i32::from(from.x);
        let ddy = i32::from(p.y) - i32::from(from.y);
        ddx * ddx + ddy * ddy
    });
    candidates.into_iter().next()
}

/// 瞬移落点：沿起点到目标点射线最多走 `max_distance` 格，返回撞障碍前最远可走格。
pub(crate) fn pick_blink_destination(
    world_state: &WorldState,
    map_id: i32,
    from: POINTS,
    target: POINTS,
    max_distance: i32,
) -> Option<POINTS> {
    let map = world_state.world.map(map_id)?;
    let dx = i32::from(target.x) - i32::from(from.x);
    let dy = i32::from(target.y) - i32::from(from.y);
    let dist = dx.abs().max(dy.abs());
    if dist == 0 || max_distance <= 0 {
        return None;
    }
    let steps = dist.min(max_distance);
    let mut best: Option<POINTS> = None;
    for step in 1..=steps {
        let px =
            (f64::from(from.x) + f64::from(dx) * f64::from(step) / f64::from(dist)).round() as i16;
        let py =
            (f64::from(from.y) + f64::from(dy) * f64::from(step) / f64::from(dist)).round() as i16;
        let pt = POINTS::new(px, py);
        if map.is_walkable(pt) {
            best = Some(pt);
        } else {
            break;
        }
    }
    best
}

/// 将地面施法坐标钳制到距施法者不超过 `max_dist` 格。
pub(crate) fn clamp_distance(from: POINTS, x: i16, y: i16, max_dist: i32) -> (i16, i16) {
    let dx = i32::from(x) - i32::from(from.x);
    let dy = i32::from(y) - i32::from(from.y);
    let dist = dx.abs().max(dy.abs());
    if dist > max_dist {
        let scale = f64::from(max_dist) / f64::from(dist);
        (
            from.x + (f64::from(dx) * scale).round() as i16,
            from.y + (f64::from(dy) * scale).round() as i16,
        )
    } else {
        (x, y)
    }
}

/// 在指定地图圆心周围检索存活的敌对怪物快照。
pub(crate) fn find_hostile_monsters_in_radius(
    state: &Arc<AppState>,
    world_state: &WorldState,
    map_id: i32,
    center: POINTS,
    radius: i16,
    exclude_uid: i64,
    cap: usize,
) -> Vec<(i64, i32, u32, POINTS, i32, u32)> {
    world_state
        .world
        .all_things()
        .filter(|t| {
            t.map_id == map_id
                && t.id.0 != exclude_uid
                && t.monster
                    .as_ref()
                    .is_some_and(|m| m.hp > 0 && is_hostile_monster(state, m.template_id, m.is_npc))
                && (t.tile.x - center.x).abs().max((t.tile.y - center.y).abs()) <= radius
        })
        .filter_map(|t| {
            t.monster
                .as_ref()
                .map(|m| (t.id.0, t.map_id, m.template_id, t.tile, m.level, m.hp))
        })
        .take(cap)
        .collect()
}
