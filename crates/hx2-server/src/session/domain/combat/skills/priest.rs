//! 幻师技能组特殊规则（甘露驱散、还魂术复活、幻爪连击、旋龙索钳制、合掌断魂、幻师转换、隐身破隐）。

use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::sync::{PROP_HP, PROP_MP};
use hx2_proto::skill::{encode_cure_effect, ACTION_CURE};
use hx2_proto::types::POINTS;

use crate::session::domain::actor::push_sync_prop;
use crate::session::domain::combat::packets::visible_recipients;
use crate::session::domain::combat::skills::common::is_hostile_monster;
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::cancel_actor_status_group;
use crate::session::{AppState, ThingId, WorldState};

pub(crate) const SKILL_GANLU: u16 = 39;
pub(crate) const SKILL_HUANHUN: u16 = 41;
pub(crate) const SKILL_HUANZHAO: u16 = 47;
pub(crate) const SKILL_XUANLONGSUO: u16 = 48;
pub(crate) const SKILL_HEZHANG: u16 = 50;
pub(crate) const SKILL_SHAPESHIFT: u16 = 51;
pub(crate) const SKILL_STEALTH: u16 = 95;
pub(crate) const STEALTH_GROUPS: [i32; 2] = [108, 109];
pub(crate) const SHAPESHIFT_GROUPS: [i32; 2] = [51, 77];

/// 幻爪无形（47）3 连击无配置间隔时补 150ms 依次跳字。
pub(crate) fn normalize_wave_timing(skill_id: u16, attack_num: i32, time_space: i32) -> (i32, i32) {
    if skill_id == SKILL_HUANZHAO && attack_num > 1 && time_space <= 0 {
        (attack_num.max(1), 150)
    } else {
        (attack_num.max(1), time_space.max(0))
    }
}

/// 幻师转换（51）按性别分流：男号 51 / 女号 `Ex_ChangeShapStatusID` (77)。
pub(crate) fn resolve_shapeshift_status_id(
    skill_id: u16,
    sex: u8,
    level_info: &hx2_config::SkillLevel,
) -> i32 {
    if skill_id == SKILL_SHAPESHIFT && sex == 2 && level_info.change_shape_status_id > 0 {
        level_info.change_shape_status_id
    } else {
        level_info.status_id
    }
}

/// 施放攻击/敌对技能时自动解除幻师隐身（组 108 / 109）。
pub(crate) fn break_stealth_on_offensive_cast(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    attacker: ThingId,
    now: u64,
    writer: &Sender<Vec<u8>>,
) {
    let mut broke = false;
    for stealth_group in STEALTH_GROUPS {
        if cancel_actor_status_group(
            state,
            world_state,
            peer,
            attacker.0 as i32,
            stealth_group,
            now,
            writer,
        ) {
            broke = true;
        }
    }
    if broke {
        let _ = push_notice(writer, attacker.0 as i32, "施放攻击技能解除了「隐身」");
    }
}

/// 甘露（39）：按目标阵营提示（驱散状态待 AI 阶段落地）。
pub(crate) fn resolve_dispel(
    state: &Arc<AppState>,
    world_state: &WorldState,
    peer: &str,
    attacker: ThingId,
    primary_target_uid: i64,
    writer: &Sender<Vec<u8>>,
) {
    let target_is_hostile = primary_target_uid > 0
        && world_state.world.all_things().any(|t| {
            t.id == ThingId(primary_target_uid)
                && t.monster
                    .as_ref()
                    .is_some_and(|m| is_hostile_monster(state, m.template_id, m.is_npc))
        });
    let msg = if target_is_hostile {
        "目标身上没有可驱散的有利状态"
    } else {
        "目标身上没有可驱散的不利状态"
    };
    println!("[{peer}]   甘露(39) target=0x{primary_target_uid:08X}: {msg}");
    let _ = push_notice(writer, attacker.0 as i32, msg);
}

/// 还魂术（41）：复活同地图死亡的在线友方玩家并恢复 HP/MP。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_revive(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    attacker: ThingId,
    my_map: Option<i32>,
    my_tile: Option<POINTS>,
    skill_id: u16,
    effective_level: u16,
    level_info: &hx2_config::SkillLevel,
    primary_target_uid: i64,
    writer: &Sender<Vec<u8>>,
) {
    let ally_dead = (primary_target_uid > 0 && primary_target_uid != attacker.0)
        .then(|| {
            world_state
                .world
                .all_things()
                .find(|t| t.id == ThingId(primary_target_uid) && t.monster.is_none())
                .filter(|t| {
                    my_map == Some(t.map_id)
                        && world_state
                            .actors
                            .get(&t.id.0)
                            .is_some_and(|rt| rt.hp == 0)
                })
                .map(|t| t.id.0)
        })
        .flatten();
    if let Some(ally_uid) = ally_dead {
        let (hp_after, hp_max, mp_after, mp_max) = world_state
            .actors
            .get_mut(&ally_uid)
            .map(|rt| {
                let revive_hp = level_info.fill_hp.max(1).min(rt.hp_max);
                rt.hp = revive_hp;
                rt.mp = rt.mp.saturating_add(level_info.fill_mp.max(0)).min(rt.mp_max);
                (rt.hp, rt.hp_max, rt.mp, rt.mp_max)
            })
            .unwrap_or((1, 1, 0, 0));
        let ally_sender = state.registry.sender_of(ally_uid);
        let prop_writer = ally_sender.as_ref().unwrap_or(writer);
        let _ = push_sync_prop(prop_writer, ally_uid as i32, PROP_HP, hp_after);
        let _ = push_sync_prop(prop_writer, ally_uid as i32, PROP_MP, mp_after);
        let cure_body = encode_cure_effect(Some(ally_uid as u64), skill_id, hp_after);
        let mut cure_packet = [0u8; 64];
        if let Ok(len) =
            hx2_proto::wire::encode_thing_action(ally_uid, ACTION_CURE, &cure_body, &mut cure_packet)
        {
            let recipients = visible_recipients(world_state, my_map, my_tile);
            state.registry.send_many(&recipients, &cure_packet[..len]);
        }
        println!(
            "[{peer}] [公式DEBUG][复活] 还魂术(41) Lv.{effective_level} ally={ally_uid} HP={hp_after}/{hp_max} MP={mp_after}/{mp_max}"
        );
    } else {
        let _ = push_notice(writer, attacker.0 as i32, "没有可复活的友方目标");
    }
}
