//! 坐骑技能读条与效果落地。
//!
//! 主动技能点击后不是立刻生效：服务端把「谁在读哪个技能、几毫秒后到期」记进
//! `MountState.casts`，由世界 tick 到点执行。这样读条期间玩家掉线、或者服务端卡一下，
//! 都不会出现「技能凭空生效」。
//!
//! 进度条复用客户端 137 号窗口（`ProcessBar`），协议见 [`build_process_packet`]。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::thing::{
    CMD_ROOT_THING, MISC_MSG_SHOW_PROCESS, THING_ACTION_EVENT, THING_MAIN_ACTION,
};
use hx2_world::ThingId;

use crate::session::domain::notice::{push_system_message, NOTICE_TYPE_FLOAT};
use crate::session::domain::actor::runtime::now_ms;
use crate::session::infra::{encode_gbk, send_via};
use crate::session::world_state::WorldState;
use crate::session::{AppState, POINTS};

use super::skill::{
    has_skill, invincible_duration_ms, skill_at, Dice, SkillEffect,
    CAST_HUNGER_COST, CAST_HUNGER_LIMIT, CAST_LEAD_MS, INVINCIBLE_STATUS_GROUP,
    INVINCIBLE_STATUS_LEVEL, INVINCIBLE_STATUS_LEVEL_LONG,
};
use super::MOUNT_HUNGER_MAX;

/// 读条 UI 的落点：原厂技能读条在屏幕 (420,588)。
pub(crate) const PROCESS_BAR_X: i32 = 420;
pub(crate) const PROCESS_BAR_Y: i32 = 588;

/// 一条排队中的读条。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PendingCast {
    pub(crate) actor_id: i32,
    /// 客户端用的 uid（= actor_id），进度条包要它。
    pub(crate) uid: u32,
    pub(crate) peer: String,
    /// `MOUNT_SKILLS` 的下标。
    pub(crate) skill_index: usize,
    pub(crate) ready_at_ms: u64,
}

/// 组一条「显示进度条」包。
///
/// # 协议
///
/// ```text
/// [u16 5][u16 5][u32 uid_low][u32 uid_high][u16 0x105B][u32 nMSGID]
/// [i32 毫秒][i32 x][i32 y][char 描述[33]][i32 正向]
/// ```
///
/// 事件号 0x105B 与图标栏同一条杂项通道。`nMSGID` 取 **6**：源码
/// `MSGID_SHOWPROCESSBAR = 7`，但二进制的杂项枚举整体比源码少一位
/// （ADDSCROLL 源码 4 / 二进制 3，REMOVESCROLL 5 / 4），所以这里按 6 发。
/// 客户端没反应时只改 `MISC_MSG_SHOW_PROCESS` 这一个常量试 7。
pub(crate) fn build_process_packet(
    uid: u32,
    duration_ms: i32,
    x: i32,
    y: i32,
    description_gbk: &[u8],
    positive: bool,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 4 + 4 + 4 + 33 + 4);
    body.extend_from_slice(&MISC_MSG_SHOW_PROCESS.to_le_bytes());
    body.extend_from_slice(&duration_ms.to_le_bytes());
    body.extend_from_slice(&x.to_le_bytes());
    body.extend_from_slice(&y.to_le_bytes());
    let mut text = [0u8; 33];
    let take = description_gbk.len().min(32);
    text[..take].copy_from_slice(&description_gbk[..take]);
    body.extend_from_slice(&text);
    body.extend_from_slice(&i32::from(positive).to_le_bytes());

    let mut packet = Vec::with_capacity(14 + body.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_ACTION.to_le_bytes());
    packet.extend_from_slice(&uid.to_le_bytes());
    packet.extend_from_slice(&0u32.to_le_bytes());
    packet.extend_from_slice(&THING_ACTION_EVENT.to_le_bytes());
    packet.extend_from_slice(&body);
    packet
}

/// 发起一次读条。返回 false 表示没发动（没有坐骑 / 没学会 / 饥饿度不够）。
pub(crate) fn start_cast(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    uid: u32,
    skill_index: usize,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(skill) = skill_at(skill_index) else {
        println!("[{peer}]   坐骑技能：没有第 {skill_index} 号技能");
        return Ok(false);
    };
    if !skill.active {
        push_system_message(
            writer,
            actor_id,
            NOTICE_TYPE_FLOAT,
            &format!("{}是被动技能，不需要发动", skill.name),
        )?;
        return Ok(false);
    }

    let Some(record) = super::panel::load_mount(state, actor_id) else {
        push_system_message(writer, actor_id, NOTICE_TYPE_FLOAT, "当前没有骑乘灵兽")?;
        return Ok(false);
    };
    if !has_skill(&record, skill.name) {
        push_system_message(
            writer,
            actor_id,
            NOTICE_TYPE_FLOAT,
            &format!("还没有领悟{}", skill.name),
        )?;
        return Ok(false);
    }
    if record.hunger > CAST_HUNGER_LIMIT {
        push_system_message(
            writer,
            actor_id,
            NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵饥饿度 {}，发动技能需要消耗 {CAST_HUNGER_COST} 点，请先喂食",
                record.hunger
            ),
        )?;
        return Ok(false);
    }

    // 饥饿度在「发动」这一刻就扣，不等读条结束 —— 读条中途掉线也照样消耗。
    let before = record.hunger;
    let mut updated = record.clone();
    updated.hunger = updated.hunger.saturating_add(CAST_HUNGER_COST).min(MOUNT_HUNGER_MAX);
    {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount::save(&database, actor_id, &updated)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
    }

    let packet = build_process_packet(
        uid,
        CAST_LEAD_MS as i32,
        PROCESS_BAR_X,
        PROCESS_BAR_Y,
        &encode_gbk(skill.name),
        true,
    );
    send_via(writer, &packet)?;

    // 同一角色只留一条读条：连点两个技能时后按的替换前一个。
    world_state
        .mount
        .casts
        .retain(|cast| cast.actor_id != actor_id);
    world_state.mount.casts.push(PendingCast {
        actor_id,
        uid,
        peer: peer.to_string(),
        skill_index,
        ready_at_ms: now_ms().saturating_add(CAST_LEAD_MS),
    });

    println!(
        "[{peer}]   坐骑技能 {} 开始读条 {}ms，饥饿度 {} → {}",
        skill.name, CAST_LEAD_MS, before, updated.hunger
    );
    Ok(true)
}

/// 世界 tick：把到期的读条执行掉。
pub(crate) fn tick_casts(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    let mut due: Vec<PendingCast> = Vec::new();
    {
        let mut pending = Vec::with_capacity(world_state.mount.casts.len());
        for cast in world_state.mount.casts.drain(..) {
            if cast.ready_at_ms <= now_ms {
                due.push(cast);
            } else {
                pending.push(cast);
            }
        }
        world_state.mount.casts = pending;
    }
    for cast in due {
        if let Err(error) = apply_cast(state, world_state, &cast) {
            println!("[{}]   坐骑技能第 {} 号执行失败: {error}", cast.peer, cast.skill_index);
        }
    }
}

/// 执行一条到期的读条。
fn apply_cast(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    cast: &PendingCast,
) -> io::Result<()> {
    let Some(skill) = skill_at(cast.skill_index) else {
        return Ok(());
    };
    let Some(writer) = state.registry.sender_of(i64::from(cast.actor_id)) else {
        // 读条期间掉线：技能作废（饥饿度已经扣过，与「按了就付代价」一致）。
        println!("[{}]   坐骑技能 {} 到期但连接已断，作废", cast.peer, skill.name);
        return Ok(());
    };
    let actor_id = cast.actor_id;
    let peer = cast.peer.as_str();
    match skill.effect {
        SkillEffect::Waypoints => {
            let html = super::build_waypoints_html(state, actor_id, "")?;
            crate::session::contract::interact::send_interact_html(
                peer,
                "灵兽识途",
                &html,
                &writer,
            )?;
            println!("[{peer}]   灵兽识途 → 打开记录点面板");
        }
        SkillEffect::RandomTeleport => {
            match random_tile(state, world_state, actor_id, cast.uid) {
                Some(target) => {
                    let (to_x, to_y) = (target.x, target.y);
                    teleport_with_broadcast(state, world_state, peer, actor_id, target)?;
                    push_system_message(
                        &writer,
                        actor_id,
                        NOTICE_TYPE_FLOAT,
                        &format!("五行遁甲：已传送到({to_x},{to_y})"),
                    )?;
                }
                None => {
                    push_system_message(
                        &writer,
                        actor_id,
                        NOTICE_TYPE_FLOAT,
                        "当前地图无法发动五行遁甲",
                    )?;
                }
            }
        }
        SkillEffect::Invincible => {
            let duration = match super::panel::load_mount(state, actor_id) {
                Some(record) => invincible_duration_ms(&record),
                None => 0,
            };
            if duration > 0 {
                grant_invincible(world_state, peer, actor_id, duration, &writer)?;
            }
        }
        SkillEffect::GroundTeleport => {
            world_state.mount.ground_teleport.insert(i64::from(actor_id));
            push_system_message(
                &writer,
                actor_id,
                NOTICE_TYPE_FLOAT,
                "无影神行：点地面即可瞬移到该处",
            )?;
            println!("[{peer}]   无影神行 → 待命，等下一次点地面");
        }
        // 被动技能进不了读条队列（start_cast 已挡），这里只是把枚举写全。
        SkillEffect::WaypointSlots | SkillEffect::InvincibleBonus => {}
    }
    Ok(())
}

/// 随机传送的落点：先在地图尺寸内随机，再吸附到最近的可走格。
fn random_tile(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    actor_id: i32,
    uid: u32,
) -> Option<POINTS> {
    let thing = ThingId(i64::from(actor_id));
    let current = world_state.world.current_tile(thing)?;
    let map_id = world_state.world.map_of(thing)?;
    let (width, height) = match state.config.map_infor.get(map_id) {
        Some(entry) if entry.size_tiles.0 > 0 && entry.size_tiles.1 > 0 => entry.size_tiles,
        _ => {
            let map = world_state.world.map(map_id)?;
            (map.grid.size_x(), map.grid.size_y())
        }
    };
    if width <= 0 || height <= 0 {
        return None;
    }
    let map = world_state.world.map(map_id)?;
    let mut dice = Dice::seeded(now_ms(), actor_id, uid);
    for _ in 0..32 {
        let tile = POINTS::new(
            (dice.below(width as u32) as i16).clamp(0, i16::MAX),
            (dice.below(height as u32) as i16).clamp(0, i16::MAX),
        );
        if tile == current {
            continue;
        }
        if let Some(walkable) = map.nearest_walkable(tile, 4) {
            println!("[坐骑] 五行遁甲随机落点 {tile:?} → 可走点 {walkable:?}");
            return Some(walkable);
        }
    }
    println!("[坐骑] 五行遁甲 32 次都没找到可走点，放弃");
    None
}

/// 同图传送 + 广播（与 GM 传送同一条路径）。
pub(crate) fn teleport_with_broadcast(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    target: POINTS,
) -> io::Result<()> {
    let thing = ThingId(i64::from(actor_id));
    match world_state.world.teleport(thing, target) {
        Ok(broadcasts) => {
            let mut sent = 0usize;
            for broadcast in broadcasts {
                let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                sent += state.registry.send_many(&recipients, &broadcast.packet);
            }
            let (to_x, to_y) = (target.x, target.y);
            println!("[{peer}]   坐骑传送 → ({to_x},{to_y})，广播给 {sent} 个实体");
            Ok(())
        }
        Err(error) => Err(io::Error::other(format!("传送失败: {error:?}"))),
    }
}

/// 挂无敌状态并下发。
fn grant_invincible(
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    duration_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let now_ms = now_ms();
    let level = if duration_ms > 6_000 {
        INVINCIBLE_STATUS_LEVEL_LONG
    } else {
        INVINCIBLE_STATUS_LEVEL
    };
    let status = hx2_actor::status::ActiveStatus {
        status_id: INVINCIBLE_STATUS_GROUP * 1000 + level,
        group_id: INVINCIBLE_STATUS_GROUP,
        level,
        name: "金刚不坏".to_string(),
        expires_at_ms: now_ms.saturating_add(duration_ms),
        next_pulse_ms: 0,
        hp_per_pulse: 0,
        mp_per_pulse: 0,
        bonuses: hx2_actor::status::StatusBonuses::default(),
        sent_to_client: true,
        low_time_warned: false,
    };
    crate::session::domain::status::send_status(
        writer,
        actor_id,
        &status,
        now_ms,
        crate::session::domain::status::STATUS_ADD,
    )?;
    // 服务端记账：状态列表是判定的唯一依据（怪物攻击玩家的链路以后从这里读）。
    world_state
        .status
        .lists
        .entry(i64::from(actor_id))
        .or_default()
        .push(status);
    push_system_message(
        writer,
        actor_id,
        NOTICE_TYPE_FLOAT,
        &format!("金刚不坏：{} 秒内不会受到伤害", duration_ms / 1000),
    )?;
    println!("[{peer}]   金刚不坏 → {duration_ms}ms 无敌");
    Ok(())
}

/// 灵兽识途 / 无影神行共用的「记录槽数」查询（面板与发动都要用）。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_packet_layout_matches_the_scroll_channel() {
        let packet = build_process_packet(7, 1500, 420, 588, b"\xC1\xE9\xCA\xDE", true);
        assert_eq!(u16::from_le_bytes([packet[0], packet[1]]), CMD_ROOT_THING);
        assert_eq!(u16::from_le_bytes([packet[2], packet[3]]), THING_MAIN_ACTION);
        assert_eq!(u32::from_le_bytes([packet[4], packet[5], packet[6], packet[7]]), 7);
        assert_eq!(u32::from_le_bytes([packet[8], packet[9], packet[10], packet[11]]), 0);
        assert_eq!(
            u16::from_le_bytes([packet[12], packet[13]]),
            THING_ACTION_EVENT
        );
        assert_eq!(
            u32::from_le_bytes([packet[14], packet[15], packet[16], packet[17]]),
            MISC_MSG_SHOW_PROCESS
        );
        assert_eq!(
            i32::from_le_bytes([packet[18], packet[19], packet[20], packet[21]]),
            1500
        );
        assert_eq!(packet.len(), 14 + 4 + 4 + 4 + 4 + 33 + 4);
    }

    #[test]
    fn description_is_truncated_to_32_bytes_and_nul_padded() {
        let long = vec![b'x'; 40];
        let packet = build_process_packet(1, 100, 0, 0, &long, false);
        let text_start = 14 + 4 + 4 + 4 + 4;
        assert_eq!(&packet[text_start..text_start + 32], &long[..32]);
        assert_eq!(packet[text_start + 32], 0);
        assert_eq!(
            i32::from_le_bytes([
                packet[text_start + 33],
                packet[text_start + 34],
                packet[text_start + 35],
                packet[text_start + 36]
            ]),
            0
        );
    }
}
