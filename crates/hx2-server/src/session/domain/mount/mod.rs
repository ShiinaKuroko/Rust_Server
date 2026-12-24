//! 骑乘（坐骑）系统：上下骑序列 `0x1060 -> 0x1061 -> 0x105F`、骑速状态与灵珠换算。
//!
//! 喂养与养成道具逻辑见 `feed` 子模块。

mod cast;
mod command;
mod feed;
mod orb;
mod panel;
mod ride;
mod seal;
mod skill;
mod tick;

pub(crate) use cast::{
    send_cursor_mode, send_stop_at, start_cast, start_ground_teleport_cast,
    teleport_with_broadcast, tick_casts,
};
pub(crate) use command::{forget_waypoint, load_slot, map_name_of, record_waypoint};
pub(crate) use feed::{confirm_use_guihuagao, feed_mount};
pub use feed::is_mount_feed;
pub(crate) use orb::unseal_mount;
pub(crate) use panel::{
    build_html, build_seal_confirm_html, build_seal_result_html, build_skills_html,
    build_waypoints_html,
};
pub(crate) use ride::{ride_down, ride_up};
pub(crate) use seal::{seal_mount, SealOutcome, SEAL_LIFESPAN_COST};
pub(crate) use tick::{persist_intimacy_remainder, tick_riding};

/// 坐骑域运行时状态（不落库，下线失效）。
pub(crate) struct MountState {
    pub(crate) riding: std::collections::HashMap<i64, RidingState>,
    pub(crate) casts: Vec<cast::PendingCast>,
    pub(crate) ground_teleport: std::collections::HashSet<i64>,
}

impl MountState {
    pub(crate) fn new() -> Self {
        Self {
            riding: std::collections::HashMap::new(),
            casts: Vec::new(),
            ground_teleport: std::collections::HashSet::new(),
        }
    }
}

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{ActiveStatus, StatusBonuses};
use hx2_config::RIDE_GROUP_MAX;
use hx2_db::actor;
use hx2_proto::wire;
use hx2_world::ThingId;

use crate::session::domain::world::movement::{send_move_mode, WALK_STYLE_RUN};
use crate::session::infra::send_via;
use crate::session::world_state::WorldState;
use crate::session::AppState;

/// 单条连接的骑乘状态；`ride_id` 与 `appearance_group` 在 version.1 下同为 `1..=12`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RidingState {
    pub ride_id: u32,
    pub appearance_group: u32,
    pub actor_id: i32,
    /// 本次骑乘起点（由世界 tick 首次认领时填充，与 `runtime::now_ms()` 时钟隔离）。
    pub started_ms: Option<u64>,
    pub processed_ms: u64,
    pub hunger_units: u64,
    /// 跨上下马累计的亲密度零头（ms，`0..MOUNT_RIDING_SETTLE_MS`）。
    pub intimacy_ms: u32,
}

/// 骑乘默认移速档位（`HERO_RUN_STEP_MS` 第 8 档 = 117ms，仅改服务端实体不下发移速帧）。
pub const RIDE_SPEED_LEVEL: u8 = 8;

/// 骑马状态组 ID（`StatusClient!0x10002F60` 按 `ID=1000` 查表，而非对象序号 1465）。
pub const RIDE_STATUS_GROUP_ID: i32 = 1000;

/// 乘骑变速组 ID（按 `ID=517` 查表，而非对象序号 1456；1~8 档为 50/80/160..210%）。
pub const RIDE_SPEED_STATUS_GROUP_ID: i32 = 517;

/// 坐骑最高骑灵等级（1..=5 级，对应移速上限 160%..=200%）。
pub const MOUNT_MAX_RIDE_LEVEL: u32 = 5;

/// 骑灵升级所需经验（下标 0..4 对应 1→2..4→5 级）。
pub const MOUNT_EXP_TO_NEXT: [u32; 4] = [1000, 2000, 4000, 6000];

/// 人物骑术经验累计门槛（跟人物走，换坐骑/封印不掉）。
pub const RIDE_SKILL_TIERS: [u32; 4] = [1000, 3000, 7000, 12000];

/// 当前骑灵等级升到下一级所需经验，满级返回 `None`。
pub fn mount_exp_required(ride_level: u32) -> Option<u32> {
    if !(1..MOUNT_MAX_RIDE_LEVEL).contains(&ride_level) {
        return None;
    }
    Some(MOUNT_EXP_TO_NEXT[(ride_level - 1) as usize])
}

/// 根据人物累计骑术经验计算骑术等级（0..=4）。
pub fn ride_skill_level_of(ride_skill_exp: u32) -> u32 {
    RIDE_SKILL_TIERS
        .iter()
        .filter(|&&threshold| ride_skill_exp >= threshold)
        .count() as u32
}

/// 返回人物骑术下一级所需累计经验，满级返回 `None`。
pub fn ride_skill_next_threshold(ride_skill_exp: u32) -> Option<u32> {
    RIDE_SKILL_TIERS
        .iter()
        .copied()
        .find(|&threshold| ride_skill_exp < threshold)
}

/// 计算实际生效的乘骑变速档位（3..=7 = 160%..=200%），取 `min(骑术档位, 骑灵等级上限)`。
pub fn effective_ride_speed_status_level(
    record: &hx2_db::mount::MountRecord,
    ride_skill_exp: u32,
) -> i32 {
    let ride_level = record.ride_level.clamp(1, MOUNT_MAX_RIDE_LEVEL);
    let skill_level = ride_skill_level_of(ride_skill_exp);
    let level_cap = 2 + ride_level as i32;
    let skill_target = 3 + skill_level.min(4) as i32;
    skill_target.min(level_cap)
}

/// 将乘骑变速档位（3..=7）换算为百分比（160..=200）。
pub fn ride_speed_percent(status_level: i32) -> u32 {
    let steps = (status_level - 3).clamp(0, 4) as u32;
    160 + steps * 10
}

/// 将乘骑变速状态档位映射为服务端实体 `HERO_RUN_STEP_MS` 档位（6..=8）。
pub fn world_speed_level_for_ride(status_level: i32) -> u8 {
    match status_level {
        ..=3 => 6,
        4 | 5 => 7,
        _ => 8,
    }
}

/// 若骑乘中移速档位变化，先 REMOVE 旧档位再 ADD 新档位（`StatusClient` 不覆盖同组）。
pub(crate) fn refresh_ride_speed_if_riding(
    world_state: &mut WorldState,
    actor_id: i32,
    new_status_level: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let uid = i64::from(actor_id);
    if !world_state.mount.riding.contains_key(&uid) {
        return Ok(());
    }
    let old_status = world_state.status.lists.get(&uid).and_then(|list| {
        list.iter()
            .find(|s| s.group_id == RIDE_SPEED_STATUS_GROUP_ID)
            .cloned()
    });
    if old_status.as_ref().map(|s| s.level) == Some(new_status_level) {
        return Ok(());
    }
    let now_ms = crate::session::domain::actor::runtime::now_ms();
    if let Some(ref old) = old_status {
        crate::session::domain::status::send_status(
            writer,
            actor_id,
            old,
            now_ms,
            crate::session::domain::status::STATUS_REMOVE,
        )?;
    }
    let speed_status = build_ride_status(
        RIDE_SPEED_STATUS_GROUP_ID,
        new_status_level,
        "乘骑变速",
        now_ms,
    );
    crate::session::domain::status::send_status(
        writer,
        actor_id,
        &speed_status,
        now_ms,
        crate::session::domain::status::STATUS_ADD,
    )?;
    let list = world_state.status.lists.entry(uid).or_default();
    list.retain(|existing| existing.group_id != RIDE_SPEED_STATUS_GROUP_ID);
    list.push(speed_status);
    let world_level = world_speed_level_for_ride(new_status_level);
    let _ = world_state.world.set_speed_level(ThingId(uid), world_level);
    let _ = crate::session::domain::actor::send_brush_prop(
        writer,
        actor_id,
        40,
        u32::from(world_level),
    );
    Ok(())
}

/// 坐骑饥饿度上限（0 饱腹，100 饿昏强制下骑）。
pub const MOUNT_HUNGER_MAX: u32 = 100;

/// 每次召唤增加的饥饿度。
pub const MOUNT_SUMMON_HUNGER_GAIN: u32 = 5;

/// 拒绝召唤的饥饿度阈值。
pub const MOUNT_HUNGER_REFUSE_SUMMON: u32 = 90;

/// 饥饿度半满提示点。
pub const MOUNT_HUNGER_HALF: u32 = 50;

/// 骑乘时长结算周期（5 分钟）。
pub const MOUNT_RIDING_SETTLE_MS: u64 = 5 * 60 * 1000;

/// 每周期增加的饥饿度（仅计本次骑乘，下马作废）。
pub const MOUNT_RIDING_HUNGER_GAIN: u32 = 1;

/// 每周期增加的亲密度（零头跨上下马累计落库）。
pub const MOUNT_RIDING_INTIMACY_GAIN: u32 = 2;

/// 右侧图标栏坐骑兽头句柄（0 留给 GM 图标）。
pub const SCROLL_ID_MOUNT: u32 = 1;

/// 点击兽头回调文本。
pub const SCROLL_CALLBACK_MOUNT: &str = "ride";

/// 坐骑兽头图标编号（`Data/Pic/DropScroll/%03d.tga`，101..=108 按职业与神/骑灵珠区分）。
pub fn mount_icon_id(occupation: u32, high_grade: bool) -> u32 {
    let index = occupation.saturating_sub(1).min(3);
    101 + index * 2 + u32::from(high_grade)
}

/// 骑乘道具分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RideItemKind {
    Whistle,
    Orb,
}

impl RideItemKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Whistle => "灵笛",
            Self::Orb => "骑灵珠",
        }
    }
}

/// 按模板 ID 判断骑乘道具：14026 灵笛，14031..=14150 灵珠。
pub fn classify_ride_item(template_id: i64) -> Option<RideItemKind> {
    match template_id {
        14026 => Some(RideItemKind::Whistle),
        14031..=14150 => Some(RideItemKind::Orb),
        _ => None,
    }
}

fn character_occupation_level(state: &Arc<AppState>, actor_id: u32) -> io::Result<(u32, u32)> {
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let record = actor::load(&database, actor_id as i32)
        .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        .ok_or_else(|| io::Error::other(format!("actor_id={actor_id} 不存在")))?;
    Ok((
        (record.lCampID as u32).max(1),
        (record.lExploitLevel as u32).max(1),
    ))
}

fn build_ride_status(group_id: i32, level: i32, name: &str, now_ms: u64) -> ActiveStatus {
    ActiveStatus {
        status_id: group_id * 1000 + level,
        group_id,
        level,
        name: name.to_string(),
        expires_at_ms: now_ms.saturating_add(u32::MAX as u64 * 1000),
        next_pulse_ms: 0,
        hp_per_pulse: 0,
        mp_per_pulse: 0,
        pulse_interval_ms: hx2_actor::status::PULSE_INTERVAL_MS,
        bonuses: StatusBonuses::default(),
        sent_to_client: true,
        mana_shield_pct: 0,
        is_shape_toggle: false,
        invincible: false,
        invisible: false,
        blocks_attack: false,
        end_start: None,
        total_duration_ms: 0,
        low_time_warned: true,
    }
}

fn is_ride_status(group_id: i32) -> bool {
    group_id == RIDE_STATUS_GROUP_ID || group_id == RIDE_SPEED_STATUS_GROUP_ID
}

/// 灵珠解封规格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrbSpec {
    pub occupation: u32,
    pub ride_level: u32,
    pub lifespan: u32,
    pub need_level: u32,
}

const ORB_LIFESPANS: [u32; 5] = [50, 40, 30, 20, 10];
const ORB_NEED_LEVELS: [u32; 5] = [40, 40, 50, 60, 70];

/// 解析灵珠模板 ID：神灵珠 `14031..=14050`（1级/20级入门），骑灵珠 `14051..=14150`。
pub fn parse_orb(template_id: i64) -> Option<OrbSpec> {
    if (14031..=14050).contains(&template_id) {
        let index = (template_id - 14031) as u32;
        return Some(OrbSpec {
            occupation: index / 5 + 1,
            ride_level: 1,
            lifespan: ORB_LIFESPANS[(index % 5) as usize],
            need_level: 20,
        });
    }
    if (14051..=14150).contains(&template_id) {
        let index = (template_id - 14051) as u32;
        let ride_level = (index % 25) / 5 + 1;
        return Some(OrbSpec {
            occupation: index / 25 + 1,
            ride_level,
            lifespan: ORB_LIFESPANS[(index % 5) as usize],
            need_level: ORB_NEED_LEVELS[(ride_level - 1) as usize],
        });
    }
    None
}

/// 按原灵珠类别、职业、等级与新寿命反查模板 ID。
pub fn orb_template_for(
    occupation: u32,
    ride_level: u32,
    lifespan: u32,
    original_template: i64,
) -> Option<i64> {
    let lifespan_index = ORB_LIFESPANS.iter().position(|&value| value == lifespan)? as i64;
    if (14031..=14050).contains(&original_template) {
        return Some(14031 + (occupation as i64 - 1) * 5 + lifespan_index);
    }
    if (14051..=14150).contains(&original_template) {
        return Some(
            14051 + (occupation as i64 - 1) * 25 + (ride_level as i64 - 1) * 5 + lifespan_index,
        );
    }
    None
}

pub(crate) fn occupation_name(occupation: u32) -> &'static str {
    match occupation {
        1 => "战士",
        2 => "法师",
        3 => "幻师",
        4 => "暗巫",
        _ => "未知",
    }
}

pub(crate) fn beast_name(occupation: u32) -> &'static str {
    match occupation {
        1 => "逐日",
        2 => "水云",
        3 => "灵犀",
        4 => "遁血",
        _ => "未知",
    }
}

pub(crate) fn ride_level_name(ride_level: u32) -> &'static str {
    match ride_level {
        1 => "初生",
        2 => "幼小",
        3 => "高大",
        4 => "健壮",
        5 => "神骏",
        _ => "未知",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn god_orb_seals_back_to_god_orb_table() {
        let orb = orb_template_for(1, 1, 40, 14031).expect("神灵珠五档寿命必须能反查");
        assert!((14031..=14050).contains(&orb));
        let spec = parse_orb(orb).unwrap();
        assert_eq!(spec.ride_level, 1);
        assert_eq!(spec.lifespan, 40);
    }

    #[test]
    fn riding_orb_seals_back_keeping_ride_level() {
        let before = parse_orb(14074).unwrap();
        assert_eq!(before.ride_level, 5);
        assert_eq!(before.lifespan, 20);

        let orb = orb_template_for(before.occupation, before.ride_level, 10, 14074)
            .expect("骑灵珠五档寿命必须能反查");
        let after = parse_orb(orb).unwrap();
        assert_eq!(after.ride_level, 5);
        assert_eq!(after.occupation, before.occupation);
        assert_eq!(after.lifespan, 10);
    }

    #[test]
    fn lifespan_outside_the_five_steps_is_rejected() {
        for lifespan in ORB_LIFESPANS {
            assert!(orb_template_for(1, 1, lifespan, 14031).is_some());
        }
        assert!(orb_template_for(1, 1, 45, 14031).is_none());
    }

    #[test]
    fn orb_roundtrip_is_stable() {
        for template in [14031i64, 14034, 14050, 14051, 14074, 14100, 14150] {
            let spec = parse_orb(template).unwrap();
            let back = orb_template_for(spec.occupation, spec.ride_level, spec.lifespan, template)
                .expect("解析出来的灵珠必须能反查回去");
            assert_eq!(back, template);
        }
    }

    #[test]
    fn ride_speed_caps_by_mount_level_up_to_200() {
        assert_eq!(mount_exp_required(1), Some(1000));
        assert_eq!(mount_exp_required(2), Some(2000));
        assert_eq!(mount_exp_required(3), Some(4000));
        assert_eq!(mount_exp_required(4), Some(6000));
        assert_eq!(mount_exp_required(5), None);

        assert_eq!(ride_skill_level_of(0), 0);
        assert_eq!(ride_skill_level_of(1000), 1);
        assert_eq!(ride_skill_level_of(3000), 2);
        assert_eq!(ride_skill_level_of(7000), 3);
        assert_eq!(ride_skill_level_of(11999), 3);
        assert_eq!(ride_skill_level_of(12000), 4);
        assert_eq!(ride_skill_next_threshold(12000), None);

        let mut mount = hx2_db::mount::MountRecord::default();
        mount.ride_level = 1;
        assert_eq!(effective_ride_speed_status_level(&mount, 12000), 3);
        assert_eq!(ride_speed_percent(3), 160);

        mount.ride_level = 3;
        assert_eq!(effective_ride_speed_status_level(&mount, 12000), 5);
        assert_eq!(ride_speed_percent(5), 180);

        mount.ride_level = 5;
        assert_eq!(effective_ride_speed_status_level(&mount, 12000), 7);
        assert_eq!(ride_speed_percent(7), 200);

        mount.skills = crate::session::infra::encode_gbk("人宠合一");
        assert_eq!(effective_ride_speed_status_level(&mount, 12000), 7);
        assert_eq!(skill::invincible_duration_ms(&mount), 8_000);
        let no_passive = hx2_db::mount::MountRecord::default();
        assert_eq!(skill::invincible_duration_ms(&no_passive), 4_000);
    }
}
