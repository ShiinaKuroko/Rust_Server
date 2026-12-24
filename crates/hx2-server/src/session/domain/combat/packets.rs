//! 战斗相关封包广播封装。

use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::skill::{
    encode_change_loc_for_skill, encode_skill_cast_effect, encode_skill_fail,
    ACTION_CHANGE_LOC_FOR_SKILL, ACTION_SKILL_FAIL,
};
use hx2_proto::types::POINTS;

use crate::session::{AppState, ThingId, WorldState};

/// 收集某个地图格点视野内的在线玩家 UID 列表。
pub(crate) fn visible_recipients(
    world_state: &WorldState,
    map_id: Option<i32>,
    tile: Option<POINTS>,
) -> Vec<i64> {
    match (map_id, tile) {
        (Some(map_id), Some(tile)) => world_state
            .world
            .map(map_id)
            .map(|map| map.visible_ids(tile))
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.0)
            .collect(),
        _ => Vec::new(),
    }
}

/// 下发 `0x1017` 技能确认/失败包（`SkillClient!sub_100073C0` 严格 6B）。
pub(crate) fn send_skill_fail(
    writer: &Sender<Vec<u8>>,
    attacker: ThingId,
    check_id: u16,
    fail_code: i32,
) {
    let body = encode_skill_fail(check_id, fail_code);
    let mut packet = [0u8; 32];
    if let Ok(length) =
        hx2_proto::wire::encode_thing_action(attacker.0, ACTION_SKILL_FAIL, &body, &mut packet)
    {
        let _ = writer.send(packet[..length].to_vec());
    }
}

/// 广播 `0x1018` 技能位移包（`ThingClient!sub_10016F50` 4B `[i16 x][i16 y]`）。
pub(crate) fn broadcast_change_loc_for_skill(
    state: &Arc<AppState>,
    recipients: &[i64],
    attacker: ThingId,
    destination: POINTS,
    writer: &Sender<Vec<u8>>,
) {
    let body = encode_change_loc_for_skill(destination.x, destination.y);
    let mut packet = [0u8; 32];
    if let Ok(length) = hx2_proto::wire::encode_thing_action(
        attacker.0,
        ACTION_CHANGE_LOC_FOR_SKILL,
        &body,
        &mut packet,
    ) {
        let slice = &packet[..length];
        if state.registry.send_many(recipients, slice) == 0 {
            let _ = writer.send(slice.to_vec());
        }
    }
}

/// 广播 `0x100D` / `0x100E` 给周围其他玩家（排除施法者本人避免本地 `0x400D`/`0x400E` 双重触发）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn broadcast_skill_effect(
    state: &Arc<AppState>,
    world_state: &WorldState,
    attacker: ThingId,
    map_id: Option<i32>,
    tile: Option<POINTS>,
    action_id: u16,
    skill_id: u16,
    level: u16,
    target_uid: Option<u64>,
    target_x: i16,
    target_y: i16,
    check_id: u16,
) {
    let body = encode_skill_cast_effect(skill_id, level, target_uid, target_x, target_y, check_id);
    let mut packet = [0u8; 64];
    let Ok(length) =
        hx2_proto::wire::encode_thing_action(attacker.0, action_id, &body, &mut packet)
    else {
        return;
    };
    let mut recipients = visible_recipients(world_state, map_id, tile);
    recipients.retain(|id| *id != attacker.0);
    if !recipients.is_empty() {
        state.registry.send_many(&recipients, &packet[..length]);
    }
}
