//! 状态系统：人物 BUFF 的挂载、移除与 `0x103D` 下发；策略判定见 `policy`，节拍结算见 `tick`。

mod policy;
mod tick;

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::ActiveStatus;
use hx2_actor::sync::{PROP_HP, PROP_MP};
use hx2_proto::msgid::msgid::CSC_STATUS;
use hx2_proto::skill::{encode_cure_effect, ACTION_CURE};
use hx2_proto::wire::encode_thing_action;

use crate::session::domain::actor::push_sync_prop;
use crate::session::infra::send_via;
use crate::session::world_state::WorldState;
use crate::session::AppState;

pub(crate) use crate::session::domain::monster::debuff::{
    apply_monster_debuff, break_monster_damage_debuffs, MonsterDebuff,
};
pub(crate) use policy::{
    higher_level_conflict, minutes_ceil, restore_block_reason, restore_refresh_blocked,
    same_level_refresh_blocked,
};
pub(crate) use tick::tick_statuses;

/// 状态域运行时状态（不落库，key 为 `ThingId.0`）。
pub(crate) struct StatusState {
    pub(crate) lists: HashMap<i64, Vec<ActiveStatus>>,
    pub(crate) monster_debuffs: HashMap<i64, Vec<MonsterDebuff>>,
}

impl StatusState {
    pub(crate) fn new() -> Self {
        Self {
            lists: HashMap::new(),
            monster_debuffs: HashMap::new(),
        }
    }

    pub(crate) fn is_monster_immobile(&self, uid: i64, now_ms: u64) -> bool {
        self.monster_debuffs.get(&uid).is_some_and(|list| {
            list.iter()
                .any(|d| now_ms < d.expires_at_ms && (d.immobile || d.stunned || d.feared))
        })
    }

    pub(crate) fn is_monster_invincible(&self, uid: i64, now_ms: u64) -> bool {
        self.monster_debuffs
            .get(&uid)
            .is_some_and(|list| list.iter().any(|d| now_ms < d.expires_at_ms && d.invincible))
    }

    pub(crate) fn is_monster_immune_debuff(&self, uid: i64, now_ms: u64) -> bool {
        self.monster_debuffs
            .get(&uid)
            .is_some_and(|list| list.iter().any(|d| now_ms < d.expires_at_ms && d.immune_debuff))
    }

    pub(crate) fn monster_defense_delta(&self, uid: i64, dam_type: i32, now_ms: u64) -> i32 {
        self.monster_debuffs
            .get(&uid)
            .map(|list| {
                list.iter()
                    .filter(|d| now_ms < d.expires_at_ms)
                    .map(|d| if dam_type <= 1 { d.pdef_delta } else { d.mdef_delta })
                    .sum()
            })
            .unwrap_or(0)
    }

    pub(crate) fn monster_defense_pct(&self, uid: i64, dam_type: i32, now_ms: u64) -> i32 {
        self.monster_debuffs
            .get(&uid)
            .map(|list| {
                list.iter()
                    .filter(|d| now_ms < d.expires_at_ms)
                    .map(|d| if dam_type <= 1 { d.pdef_pct } else { d.mdef_pct })
                    .sum::<i32>()
                    .max(-80)
            })
            .unwrap_or(0)
    }

    pub(crate) fn monster_vuln_pct(&self, uid: i64, now_ms: u64) -> i32 {
        self.monster_debuffs
            .get(&uid)
            .map(|list| {
                list.iter()
                    .filter(|d| now_ms < d.expires_at_ms)
                    .map(|d| d.vuln_pct)
                    .sum()
            })
            .unwrap_or(0)
    }

    pub(crate) fn monster_slow_delta(&self, uid: i64, now_ms: u64) -> i32 {
        self.monster_debuffs
            .get(&uid)
            .and_then(|list| {
                list.iter()
                    .filter(|d| now_ms < d.expires_at_ms && d.slow_delta < 0)
                    .map(|d| d.slow_delta)
                    .min()
            })
            .unwrap_or(0)
    }

    #[allow(dead_code)]
    pub(crate) fn is_monster_slowed(&self, uid: i64, now_ms: u64) -> bool {
        self.monster_slow_delta(uid, now_ms) < 0
    }

    pub(crate) fn has_attack_block(&self, actor_id: i64, now_ms: u64) -> bool {
        self.lists.get(&actor_id).is_some_and(|list| {
            list.iter()
                .any(|s| s.blocks_attack && !s.is_expired(now_ms))
        })
    }

    pub(crate) fn monster_extra_damage(&self, uid: i64, now_ms: u64) -> i32 {
        self.monster_debuffs
            .get(&uid)
            .map(|list| {
                list.iter()
                    .filter(|d| now_ms < d.expires_at_ms)
                    .map(|d| d.extra_damage_taken)
                    .sum()
            })
            .unwrap_or(0)
    }

    pub(crate) fn clear_monster(&mut self, uid: i64) {
        self.monster_debuffs.remove(&uid);
    }
}

/// 状态包 body 子类型（客户端 `StatusClient!0x10007330` 只认 0=ADD / 1=REMOVE）。
pub(crate) const STATUS_ADD: u16 = 0;
pub(crate) const STATUS_REMOVE: u16 = 1;

/// 状态上下文长度（`StatusClient!0x100011F0` 与 `0x10007680` 要求严格 24 字节）。
pub(crate) const STATUS_CONTEXT_LEN: usize = 24;

/// 状态包缓冲：14B 动作头 + 2B 子类型 + 24B 上下文，留余量。
pub(crate) const STATUS_PACKET_MAX: usize = 64;

/// 主动取消玩家身上指定组的状态。
pub(crate) fn cancel_actor_status_group(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    group_id: i32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> bool {
    let key = i64::from(actor_id);
    let removed = world_state.status.lists.get_mut(&key).and_then(|list| {
        let pos = list.iter().position(|s| s.group_id == group_id)?;
        Some(list.remove(pos))
    });
    let Some(old) = removed else {
        return false;
    };
    if world_state
        .status
        .lists
        .get(&key)
        .is_some_and(|list| list.is_empty())
    {
        world_state.status.lists.remove(&key);
    }
    if old.sent_to_client {
        let _ = send_status(writer, actor_id, &old, now_ms, STATUS_REMOVE);
    }
    if !old.bonuses.is_empty()
        || old.is_shape_toggle
        || crate::session::domain::actor::panel::PRIEST_SHAPESHIFT_GROUPS.contains(&old.group_id)
    {
        resync_panel_after_buff(state, world_state, peer, actor_id, writer);
    }
    println!(
        "[{peer}]   取消状态：actor={actor_id} {} 组{group_id}",
        old.name
    );
    true
}

/// 状态变动后重发主角上下文（内部单锁计算最新面板并同步血蓝上限）。
pub(crate) fn resync_panel_after_buff(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) {
    if let Err(error) = crate::session::domain::world::scene_enter::replay_hero_context(
        state,
        world_state,
        peer,
        actor_id,
        writer,
    ) {
        println!("[{peer}]   重发主角上下文失败: {error}");
    }
}

/// 发送 `0x1014 ACTION_CURE` 治疗飘字（18 字节上下文）。
pub(crate) fn send_cure_flow(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    amount: i32,
) -> io::Result<()> {
    if amount <= 0 {
        return Ok(());
    }
    let body = encode_cure_effect(Some(actor_id as u64), 0, amount);
    let mut packet = [0u8; 64];
    let len = encode_thing_action(actor_id as i64, ACTION_CURE, &body, &mut packet).map_err(
        |error| io::Error::new(io::ErrorKind::InvalidData, format!("治疗飘字组包失败: {error:?}")),
    )?;
    send_via(writer, &packet[..len])
}

/// 发送状态包 `CSC_STATUS (0x103D)`：body = `[WORD 子类型][24B 上下文]`。
///
/// `+0x00` 组 ID、`+0x04` 0 基等级下标（`StatusClient!0x100011F0`）、`+0x10` 剩余毫秒（永久为 `-1`）。
pub(crate) fn send_status(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    status: &ActiveStatus,
    now_ms: u64,
    kind: u16,
) -> io::Result<()> {
    let mut body = Vec::with_capacity(2 + STATUS_CONTEXT_LEN);
    body.extend_from_slice(&kind.to_le_bytes());
    body.extend_from_slice(&status.group_id.to_le_bytes());
    body.extend_from_slice(&(status.level - 1).to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    let remaining_ms = status.remaining_ms(now_ms);
    let wire_remaining_ms: i32 = if remaining_ms >= i32::MAX {
        -1
    } else {
        remaining_ms
    };
    body.extend_from_slice(&wire_remaining_ms.to_le_bytes());
    body.extend_from_slice(&0i32.to_le_bytes());
    let mut packet = [0u8; STATUS_PACKET_MAX];
    let len = encode_thing_action(actor_id as i64, CSC_STATUS, &body, &mut packet).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("状态包组包失败: {error:?}"),
        )
    })?;
    send_via(writer, &packet[..len])
}

/// 给角色挂载技能状态；同组已有时先 REMOVE 再 ADD（客户端 `sub_100074D0` 忽略同档覆盖）。
pub(crate) fn apply_skill_status(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    group_id: i32,
    status_level: i32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    apply_skill_status_with_cure(
        state,
        world_state,
        peer,
        actor_id,
        group_id,
        status_level,
        now_ms,
        0,
        writer,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_skill_status_with_cure(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    group_id: i32,
    status_level: i32,
    now_ms: u64,
    base_cure: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some((group, level)) = state.config.statuses.level_of(group_id, status_level) else {
        println!("[{peer}]   技能状态 {group_id}#{status_level} 不在状态表里，跳过");
        return Ok(false);
    };
    let mut impact = match hx2_actor::status::status_impact(level, &state.config.effects) {
        Ok(impact) => impact.resolve_hot(base_cure),
        Err(unsupported) => {
            println!(
                "[{peer}]   技能状态 {group_id}#{status_level} 含未实现效果 {} (TypeID {})，仅同步图标不加数值",
                unsupported.effect_id, unsupported.type_id
            );
            hx2_actor::status::StatusImpact::default()
        }
    };
    hx2_actor::status::apply_hybrid_skill_buff(group_id, level.level, &mut impact.bonuses);

    let key = i64::from(actor_id);
    if let Some(runtime) = world_state.actors.get_mut(&key) {
        if impact.hp_instant > 0 {
            runtime.heal(impact.hp_instant);
            let _ = push_sync_prop(writer, actor_id, PROP_HP, runtime.hp);
        }
        if impact.mp_instant > 0 {
            runtime.mp = runtime.mp.saturating_add(impact.mp_instant).min(runtime.mp_max);
            let _ = push_sync_prop(writer, actor_id, PROP_MP, runtime.mp);
        }
    }
    let sent_to_client = group.should_send_to_client(level);
    if !impact.needs_status() && !sent_to_client {
        println!(
            "[{peer}]   技能瞬时状态结算：actor={actor_id} {} 组{group_id} Lv.{} (hp={} mp={})",
            group.name, level.level, impact.hp_instant, impact.mp_instant
        );
        return Ok(true);
    }

    let (bonus_before, shape_before) = crate::session::domain::actor::panel::status_panel_state(
        world_state
            .status
            .lists
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    let new_status = ActiveStatus::new(group, level, impact, now_ms, sent_to_client);

    let mut replaced: Vec<ActiveStatus> = Vec::new();
    {
        let list = world_state.status.lists.entry(key).or_default();
        let mut keep = Vec::with_capacity(list.len());
        for existing in list.drain(..) {
            if existing.group_id != new_status.group_id {
                keep.push(existing);
            } else {
                replaced.push(existing);
            }
        }
        *list = keep;
        list.push(new_status.clone());
    }

    let (bonus_after, shape_after) = crate::session::domain::actor::panel::status_panel_state(
        world_state
            .status
            .lists
            .get(&key)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );

    if bonus_after != bonus_before || shape_after != shape_before {
        resync_panel_after_buff(state, world_state, peer, actor_id, writer);
    }

    for old in &replaced {
        if old.sent_to_client {
            send_status(writer, actor_id, old, now_ms, STATUS_REMOVE)?;
        }
    }
    if new_status.sent_to_client {
        send_status(writer, actor_id, &new_status, now_ms, STATUS_ADD)?;
    }
    println!(
        "[{peer}]   技能挂状态：actor={actor_id} {}({}) 组{} 等级{} 时长={}ms (hp/跳={} shield={}% inv={})",
        new_status.name,
        new_status.status_id,
        new_status.group_id,
        new_status.level,
        level.time_ms,
        new_status.hp_per_pulse,
        new_status.mana_shield_pct,
        new_status.invincible
    );
    Ok(true)
}

/// 切换型状态开关（如形态切换）：已开启则移除并重算面板，未开启则挂载。
#[allow(clippy::too_many_arguments)]
pub(crate) fn toggle_skill_status(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    group_id: i32,
    status_level: i32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let key = i64::from(actor_id);
    let existing = world_state.status.lists.get_mut(&key).and_then(|list| {
        let pos = list.iter().position(|s| s.group_id == group_id)?;
        Some(list.remove(pos))
    });
    if let Some(old) = existing {
        if world_state
            .status
            .lists
            .get(&key)
            .is_some_and(|list| list.is_empty())
        {
            world_state.status.lists.remove(&key);
        }
        if old.sent_to_client {
            send_status(writer, actor_id, &old, now_ms, STATUS_REMOVE)?;
        }
        if !old.bonuses.is_empty()
            || old.is_shape_toggle
            || crate::session::domain::actor::panel::PRIEST_SHAPESHIFT_GROUPS
                .contains(&old.group_id)
        {
            resync_panel_after_buff(state, world_state, peer, actor_id, writer);
        }
        println!(
            "[{peer}]   切换关闭形态：actor={actor_id} {} 组{group_id}",
            old.name
        );
        return Ok(false);
    }
    apply_skill_status(
        state,
        world_state,
        peer,
        actor_id,
        group_id,
        status_level,
        now_ms,
        writer,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_body_is_word_plus_24_byte_context() {
        let mut body = Vec::new();
        body.extend_from_slice(&STATUS_ADD.to_le_bytes());
        body.extend_from_slice(&800i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        body.extend_from_slice(&5_000i32.to_le_bytes());
        body.extend_from_slice(&0i32.to_le_bytes());
        assert_eq!(body.len(), 2 + STATUS_CONTEXT_LEN, "WORD + 6 DWORD");
        assert_eq!(&body[0..2], &[0, 0]);
        let word = |at: usize| i32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]]);
        assert_eq!(word(2), 800);
        assert_eq!(word(6), 0);
        assert_eq!(word(18), 5_000);
    }
}
