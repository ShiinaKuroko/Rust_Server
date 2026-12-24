//! 神魔技能与修验系统：经验条同步、SkillV2 加点/洗点/转阵营、变身状态与修验道具。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use hx2_actor::shenmo::{shenmo_bonus, ShenmoBonus, SHENMO_MAX_LEVEL};
use hx2_config::shenmo_occupation;
use hx2_db::shenmo::ShenmoRecord;
use hx2_proto::skill::{
    encode_skill_v2_reset, encode_skill_v2_upgrade, ACTION_SKILL_V2, ACTION_TRAIN_SYNC,
};
use hx2_proto::wire::encode_thing_action;

use crate::session::domain::actor::{send_brush_prop};
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::{apply_skill_status, cancel_actor_status_group};
use crate::session::infra::send_via;
use crate::session::world_state::WorldState;
use crate::session::AppState;

pub(crate) const PROP_SHENMO_SIDE: u32 = 1071;
pub(crate) const PROP_SHENMO_LEVEL: u32 = 1072;
pub(crate) const PROP_SHENMO_EXP: u32 = 1073;

/// 变身主动技能 ID（神道 105..=108 / 魔道 109..=112）。
pub(crate) fn is_transform_skill(skill_id: u16) -> bool {
    (105..=112).contains(&skill_id)
}

/// 对应职业 + 道向的变身主动技能 ID。
pub(crate) fn transform_skill_for(job: u32, side: u8) -> Option<u16> {
    let base = match side {
        2 => 105u16, // 神道：105战/106法/107幻/108暗
        1 => 109u16, // 魔道：109战/110法/111幻/112暗
        _ => return None,
    };
    Some(base + job.saturating_sub(1).min(3) as u16)
}

/// 对应分支 + 阶位（0..=10）在 `c1cc1110_status.res` 中的变身状态 ID（1473..=1500）。
pub(crate) fn transform_status_group(job: u32, side: u8, train_level: u32) -> i32 {
    let tier = hx2_actor::shenmo_tier_index(train_level) as i32; // 0..=10
    if tier < 10 {
        if side == 2 {
            1473 + tier
        } else {
            1487 + tier
        }
    } else {
        let j = job.saturating_sub(1).min(3) as i32;
        if side == 2 {
            1483 + j
        } else {
            1497 + j
        }
    }
}

/// 检查状态列表中是否存在激活的神魔变身状态（`1473..=1500`）。
pub(crate) fn is_transformed(statuses: &[hx2_actor::status::ActiveStatus]) -> bool {
    statuses
        .iter()
        .any(|s| (1473..=1500).contains(&s.group_id))
}

/// 由修验炼丹配方 ID（`80001..=113000`）O(1) 算出产出的修验丹 ID（`150001..=155500`）、等级与品质。
pub(crate) fn xiuyan_recipe_to_pill(recipe_id: u32) -> Option<(u32, u8, u8)> {
    if !(80001..=113000).contains(&recipe_id) {
        return None;
    }
    let idx = recipe_id - 80001;
    let tier_idx = idx / 30;
    let grade = ((idx % 30) / 6) as u8;
    let train_lv = (tier_idx / 11 + 1) as u8;
    let pill_id = 150001 + tier_idx * 5 + u32::from(grade);
    Some((pill_id, train_lv, grade))
}

/// 计算修验丹（`150001..=155500`）提供的修验经验值（严格 1:2:6:20:60 品质倍率）。
pub(crate) fn xiuyan_pill_exp(pill_id: u32) -> Option<u32> {
    if !(150001..=155500).contains(&pill_id) {
        return None;
    }
    let idx = pill_id - 150001;
    let tier_idx = idx / 5;
    let grade = (idx % 5) as usize;
    let level = tier_idx / 11; // 0..99
    let step = tier_idx % 11; // 0..10
    const GRADE_MUL: [f64; 5] = [1.0, 2.0, 6.0, 20.0, 60.0];
    // 1 级阶 0 = 300；每升 1 级约 ×1.0488，同级每阶 +1%（100 级阶 10 约 38,227）。
    let base = 300.0 * 1.0488f64.powi(level as i32) * (1.0 + step as f64 * 0.01);
    Some((base * GRADE_MUL[grade]).round().max(1.0) as u32)
}

/// 计算当前生效的神魔变身加成（未变身返回默认 0）。
pub(crate) fn active_transform_bonus(
    statuses: &[hx2_actor::status::ActiveStatus],
    record: &ShenmoRecord,
) -> ShenmoBonus {
    if record.side > 0 && record.train_level > 0 && is_transformed(statuses) {
        shenmo_bonus(u32::from(record.train_level))
    } else {
        ShenmoBonus::default()
    }
}

/// 推送 `0x1035(1071/1072/1073)` + `0x106F`，实时刷新修验经验条、`wid=243` 与 `wid=244`。
pub(crate) fn send_train_sync(
    actor_id: i32,
    record: &ShenmoRecord,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    send_brush_prop(writer, actor_id, PROP_SHENMO_SIDE, u32::from(record.side))?;
    send_brush_prop(writer, actor_id, PROP_SHENMO_LEVEL, u32::from(record.train_level))?;
    send_brush_prop(writer, actor_id, PROP_SHENMO_EXP, record.train_exp)?;
    let mut packet = [0u8; 32];
    let len = encode_thing_action(i64::from(actor_id), ACTION_TRAIN_SYNC, &[], &mut packet)
        .map_err(|e| io::Error::other(format!("0x106F 组包失败: {e:?}")))?;
    send_via(writer, &packet[..len])
}

/// 构造 `0x1007` 后半区 65 槽的 SkillV2 列表（未学填 0，触发技能随修验等级定阶）。
pub(crate) fn build_v2_slots(
    state: &Arc<AppState>,
    actor_id: i32,
    job: u32,
    record: &ShenmoRecord,
) -> Vec<(u16, u16)> {
    if record.side == 0 {
        return Vec::new();
    }
    let occ = shenmo_occupation(job, u32::from(record.side));
    let learned = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::shenmo::load_v2_skills(&db, actor_id, record.side).ok())
        .unwrap_or_default();
    let trigger_id = state.config.skill_v2.trigger_skill_id(occ);
    let tier_level = (u32::from(record.train_level) / 10 + 1).min(11) as u16;
    let mut slots = Vec::new();
    for &id in state.config.skill_v2.branch_ids(occ) {
        if trigger_id == Some(id) {
            slots.push((id, if record.train_level > 0 { tier_level } else { 0 }));
        } else {
            let lv = learned
                .iter()
                .find(|&&(sid, _)| sid == id)
                .map(|&(_, lv)| lv)
                .unwrap_or(0);
            slots.push((id, lv));
        }
    }
    slots
}

/// 处理 `0x1070` 客户端神魔技能加点请求（5 步权威校验）。
pub(crate) fn handle_skill_v2_study(
    state: &Arc<AppState>,
    _world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    thing_uid: i64,
    skill_v2_id: u16,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let (record, job, learned, v1_skills) = {
        let db = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(actor_rec) = hx2_db::actor::load(&db, actor_id)
            .map_err(|e| io::Error::other(format!("读角色失败: {e}")))?
        else {
            return Ok(());
        };
        let sm = hx2_db::shenmo::load(&db, actor_id).unwrap_or_default();
        let learned = hx2_db::shenmo::load_v2_skills(&db, actor_id, sm.side).unwrap_or_default();
        let v1 = hx2_db::skill::load_all(&db, actor_id).unwrap_or_default();
        (sm, (actor_rec.lCampID as u32).max(1), learned, v1)
    };
    if record.side == 0 {
        push_notice(writer, actor_id, "您尚未加入神魔修验")?;
        return Ok(());
    }
    let occ = shenmo_occupation(job, u32::from(record.side));
    if !state.config.skill_v2.branch_ids(occ).contains(&skill_v2_id)
        || state.config.skill_v2.is_trigger_skill(skill_v2_id)
    {
        push_notice(writer, actor_id, "该天赋不属于当前修验分支")?;
        return Ok(());
    }
    let Some(def) = state.config.skill_v2.get(skill_v2_id) else {
        push_notice(writer, actor_id, "天赋配置不存在")?;
        return Ok(());
    };
    let cur_lv = learned
        .iter()
        .find(|&&(id, _)| id == skill_v2_id)
        .map(|&(_, lv)| lv)
        .unwrap_or(0);
    if cur_lv >= def.max_level {
        push_notice(writer, actor_id, "该天赋已达最高等级")?;
        return Ok(());
    }
    let lv_cfg = def
        .levels
        .get(usize::from(cur_lv))
        .cloned()
        .unwrap_or_default();

    let mut spent_total = 0u32;
    let mut spent_below = 0u32;
    for &(sid, lv) in &learned {
        if let Some(d) = state.config.skill_v2.get(sid) {
            let pts: u32 = d
                .levels
                .iter()
                .take(usize::from(lv))
                .map(|l| l.study_need_point)
                .sum();
            spent_total += pts;
            if d.skill_rank < def.skill_rank {
                spent_below += pts;
            }
        }
    }
    if spent_total + lv_cfg.study_need_point > u32::from(record.train_level) {
        push_notice(writer, actor_id, "剩余修验技能点不足")?;
        return Ok(());
    }
    if spent_below < lv_cfg.front_rank_require {
        push_notice(
            writer,
            actor_id,
            &format!("需要低阶累计投入 {} 点天赋", lv_cfg.front_rank_require),
        )?;
        return Ok(());
    }
    if let Some((req_id, req_lv)) = lv_cfg.need_skill_v1 {
        let have = v1_skills
            .iter()
            .find(|r| r.skill_id == req_id)
            .map(|r| r.level)
            .unwrap_or(0);
        if have < req_lv {
            push_notice(writer, actor_id, "前置普通技能等级不足")?;
            return Ok(());
        }
    }
    if let Some((req_id, req_lv)) = lv_cfg.need_skill_v2 {
        let have = learned
            .iter()
            .find(|&&(id, _)| id == req_id)
            .map(|&(_, lv)| lv)
            .unwrap_or(0);
        if have < req_lv {
            push_notice(writer, actor_id, "前置神魔天赋等级不足")?;
            return Ok(());
        }
    }

    let next_lv = cur_lv + 1;
    let mut unlocked_primary = false;
    {
        let db = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::shenmo::upsert_v2_skill(&db, actor_id, record.side, skill_v2_id, next_lv)
            .map_err(|e| io::Error::other(format!("写 SkillV2 失败: {e}")))?;
        if def.is_primary_skill {
            if let Some(primary_id) = def.primary_skill_id {
                let _ = hx2_db::skill::upsert(&db, actor_id, primary_id, next_lv, 0);
                unlocked_primary = true;
            }
        }
    }
    let body = encode_skill_v2_upgrade(skill_v2_id);
    let mut packet = [0u8; 32];
    let len = encode_thing_action(thing_uid, ACTION_SKILL_V2, &body, &mut packet)
        .map_err(|e| io::Error::other(format!("0x1070 组包失败: {e:?}")))?;
    send_via(writer, &packet[..len])?;
    if unlocked_primary {
        crate::session::domain::skill::send_skill_table(state, peer, actor_id, thing_uid, writer)?;
    }
    println!(
        "[{peer}]   神魔天赋升级：actor={actor_id} {}({skill_v2_id}) Lv.{cur_lv}->{next_lv}",
        def.name
    );
    Ok(())
}

/// 加入神道（2）或魔道（1），发放 1 级变身技能并同步全部原生 UI。
pub(crate) fn join_shenmo(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    side: u8,
    writer: &Sender<Vec<u8>>,
) -> io::Result<String> {
    if side != 1 && side != 2 {
        return Ok("道向仅支持 1(魔道) 或 2(神道)".to_string());
    }
    let (mut record, job) = {
        let db = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(actor_rec) = hx2_db::actor::load(&db, actor_id)
            .map_err(|e| io::Error::other(format!("读角色失败: {e}")))?
        else {
            return Ok("角色不存在".to_string());
        };
        let mut sm = hx2_db::shenmo::load(&db, actor_id).unwrap_or_default();
        sm.side = side;
        if sm.train_level == 0 {
            sm.train_level = 1;
            sm.train_exp = 0;
        }
        let job = (actor_rec.lCampID as u32).max(1);
        if let Some(old_skill) = transform_skill_for(job, if side == 1 { 2 } else { 1 }) {
            let _ = db
                .connection()
                .execute(
                    "DELETE FROM actor_skills WHERE actor_id = ?1 AND skill_id = ?2",
                    rusqlite_delete_params(actor_id, old_skill),
                );
        }
        if let Some(new_skill) = transform_skill_for(job, side) {
            let _ = hx2_db::skill::upsert(&db, actor_id, new_skill, 1, 0);
        }
        hx2_db::shenmo::save(&db, actor_id, &sm)
            .map_err(|e| io::Error::other(format!("保存神魔记录失败: {e}")))?;
        (sm, job)
    };
    let _ = job;
    send_train_sync(actor_id, &record, writer)?;
    crate::session::domain::skill::send_skill_table(
        state,
        peer,
        actor_id,
        i64::from(actor_id),
        writer,
    )?;
    let _ = crate::session::domain::world::scene_enter::replay_hero_context(
        state,
        world_state,
        peer,
        actor_id,
        writer,
    );
    let side_name = if side == 2 { "神道" } else { "魔道" };
    record.side = side;
    push_notice(
        writer,
        actor_id,
        &format!("已加入{side_name}（修验 {} 级）", record.train_level),
    )?;
    Ok(format!("已加入{side_name}，修验等级 {}", record.train_level))
}

fn rusqlite_delete_params(actor_id: i32, skill_id: u16) -> [i64; 2] {
    [i64::from(actor_id), i64::from(skill_id)]
}

/// 增加修验经验并自动升级，实时刷新 `0x1035 + 0x106F`。
pub(crate) fn add_train_exp(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    amount: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let mut record = {
        let Ok(db) = state.database.lock() else {
            return Ok(false);
        };
        hx2_db::shenmo::load(&db, actor_id).unwrap_or_default()
    };
    if record.side == 0 {
        push_notice(writer, actor_id, "尚未加入神魔修验，无法获得修验值")?;
        return Ok(false);
    }
    let before_lv = record.train_level;
    record.train_exp = record.train_exp.saturating_add(amount);
    while u32::from(record.train_level) < SHENMO_MAX_LEVEL {
        let need = state
            .config
            .train
            .need_exp(u32::from(record.train_level))
            .unwrap_or(u32::MAX);
        if need == 0 || record.train_exp < need {
            break;
        }
        record.train_exp -= need;
        record.train_level += 1;
    }
    if let Ok(db) = state.database.lock() {
        let _ = hx2_db::shenmo::save(&db, actor_id, &record);
    }
    send_train_sync(actor_id, &record, writer)?;
    if record.train_level > before_lv {
        push_notice(
            writer,
            actor_id,
            &format!("修验升级：{before_lv} -> {} 级！", record.train_level),
        )?;
        let _ = crate::session::domain::world::scene_enter::replay_hero_context(
            state,
            world_state,
            peer,
            actor_id,
            writer,
        );
    } else {
        push_notice(writer, actor_id, &format!("修验经验 +{amount}"))?;
    }
    Ok(true)
}

/// 直接设置修验等级（GM 命令）。
pub(crate) fn set_train_level(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    level: u8,
    writer: &Sender<Vec<u8>>,
) -> io::Result<String> {
    let clamped = level.clamp(1, SHENMO_MAX_LEVEL as u8);
    let mut record = {
        let Ok(db) = state.database.lock() else {
            return Ok("数据库锁不可用".to_string());
        };
        hx2_db::shenmo::load(&db, actor_id).unwrap_or_default()
    };
    if record.side == 0 {
        return Ok("角色尚未入道，请先执行 shenmo join god|demon".to_string());
    }
    record.train_level = clamped;
    record.train_exp = 0;
    if let Ok(db) = state.database.lock() {
        let _ = hx2_db::shenmo::save(&db, actor_id, &record);
    }
    send_train_sync(actor_id, &record, writer)?;
    let _ = crate::session::domain::world::scene_enter::replay_hero_context(
        state,
        world_state,
        peer,
        actor_id,
        writer,
    );
    Ok(format!("修验等级已设为 {clamped}"))
}

/// 切换神/魔道向（孔雀石 / GM），保留双阵营各自的 SkillV2 存档。
pub(crate) fn switch_side(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<String> {
    let current = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::shenmo::load(&db, actor_id).ok())
        .unwrap_or_default();
    if current.side == 0 {
        return Ok("尚未入道".to_string());
    }
    if world_state
        .status
        .lists
        .get(&i64::from(actor_id))
        .is_some_and(|l| is_transformed(l))
    {
        push_notice(writer, actor_id, "请先解除神魔变身再转换阵营")?;
        return Ok("变身状态下不可转阵营".to_string());
    }
    let next_side = if current.side == 2 { 1 } else { 2 };
    let msg = join_shenmo(state, world_state, peer, actor_id, next_side, writer)?;
    let record = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::shenmo::load(&db, actor_id).ok())
        .unwrap_or_default();
    let job = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::actor::load(&db, actor_id).ok().flatten())
        .map(|r| (r.lCampID as u32).max(1))
        .unwrap_or(1);
    let slots = build_v2_slots(state, actor_id, job, &record);
    send_v2_reset(i64::from(actor_id), &slots, writer)?;
    Ok(msg)
}

/// 重置当前阵营 SkillV2 加点（寿山石 / GM）。
pub(crate) fn reset_skill_v2(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<String> {
    let (record, job) = {
        let db = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let sm = hx2_db::shenmo::load(&db, actor_id).unwrap_or_default();
        if sm.side == 0 {
            return Ok("尚未入道".to_string());
        }
        let job = hx2_db::actor::load(&db, actor_id)
            .ok()
            .flatten()
            .map(|r| (r.lCampID as u32).max(1))
            .unwrap_or(1);
        let _ = hx2_db::shenmo::clear_v2_skills(&db, actor_id, sm.side);
        (sm, job)
    };
    let slots = build_v2_slots(state, actor_id, job, &record);
    send_v2_reset(i64::from(actor_id), &slots, writer)?;
    crate::session::domain::skill::send_skill_table(
        state,
        peer,
        actor_id,
        i64::from(actor_id),
        writer,
    )?;
    push_notice(writer, actor_id, "已重置当前阵营神魔天赋点")?;
    Ok("神魔天赋点已重置".to_string())
}

fn send_v2_reset(thing_uid: i64, slots: &[(u16, u16)], writer: &Sender<Vec<u8>>) -> io::Result<()> {
    let body = encode_skill_v2_reset(slots);
    let mut packet = vec![0u8; 14 + body.len()];
    let len = encode_thing_action(thing_uid, ACTION_SKILL_V2, &body, &mut packet)
        .map_err(|e| io::Error::other(format!("0x1070 重置包失败: {e:?}")))?;
    packet.truncate(len);
    send_via(writer, &packet)
}

/// 施放变身技能 `105..=112`：切换 `.1` 变身状态 `#1473..=1500` 并重算面板。
pub(crate) fn cast_shenmo_transform(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let (record, job) = {
        let Ok(db) = state.database.lock() else {
            return Ok(());
        };
        let sm = hx2_db::shenmo::load(&db, actor_id).unwrap_or_default();
        let job = hx2_db::actor::load(&db, actor_id)
            .ok()
            .flatten()
            .map(|r| (r.lCampID as u32).max(1))
            .unwrap_or(1);
        (sm, job)
    };
    if record.side == 0 || record.train_level == 0 {
        push_notice(writer, actor_id, "尚未加入神魔修验")?;
        return Ok(());
    }
    let key = i64::from(actor_id);
    if let Some(active_gid) = world_state
        .status
        .lists
        .get(&key)
        .and_then(|l| l.iter().find(|s| (1473..=1500).contains(&s.group_id)).map(|s| s.group_id))
    {
        cancel_actor_status_group(state, world_state, peer, actor_id, active_gid, now_ms, writer);
        let _ = crate::session::domain::world::scene_enter::replay_hero_context(
            state,
            world_state,
            peer,
            actor_id,
            writer,
        );
        push_notice(writer, actor_id, "已解除神魔变身")?;
        return Ok(());
    }
    let gid = transform_status_group(job, record.side, u32::from(record.train_level));
    apply_skill_status(state, world_state, peer, actor_id, gid, 1, now_ms, writer)?;
    let _ = crate::session::domain::world::scene_enter::replay_hero_context(
        state,
        world_state,
        peer,
        actor_id,
        writer,
    );
    push_notice(writer, actor_id, "已激活神魔变身状态")?;
    Ok(())
}

/// 拦截神魔右键道具（修验丹 / 炼气丹 / 孔雀石 / 寿山石 / 配方）。返回 `Ok(Some(consumed))`。
pub(crate) fn try_use_shenmo_item(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    goods_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<Option<bool>> {
    if let Some(exp) = xiuyan_pill_exp(goods_id as u32) {
        let consumed = add_train_exp(state, world_state, peer, actor_id, exp, writer)?;
        return Ok(Some(consumed));
    }
    if (60261..=60265).contains(&goods_id) {
        let mut record = state
            .database
            .lock()
            .ok()
            .and_then(|db| hx2_db::shenmo::load(&db, actor_id).ok())
            .unwrap_or_default();
        if record.side == 0 {
            push_notice(writer, actor_id, "尚未加入神魔修验")?;
            return Ok(Some(false));
        }
        record.weekly_bonus_secs = record.weekly_bonus_secs.saturating_add(3600);
        if let Ok(db) = state.database.lock() {
            let _ = hx2_db::shenmo::save(&db, actor_id, &record);
        }
        push_notice(writer, actor_id, "本周神魔变身时长 +1 小时")?;
        return Ok(Some(true));
    }
    if (50104..=50108).contains(&goods_id) {
        let msg = switch_side(state, world_state, peer, actor_id, writer)?;
        push_notice(writer, actor_id, &msg)?;
        return Ok(Some(!msg.contains("不可") && !msg.contains("尚未")));
    }
    if (50109..=50113).contains(&goods_id) {
        let msg = reset_skill_v2(state, peer, actor_id, writer)?;
        push_notice(writer, actor_id, &msg)?;
        return Ok(Some(!msg.contains("尚未")));
    }
    if let Some((pill_id, train_lv, _)) = xiuyan_recipe_to_pill(goods_id as u32) {
        let exp = xiuyan_pill_exp(pill_id).unwrap_or(0);
        push_notice(
            writer,
            actor_id,
            &format!("修验配方（{train_lv}级，成品修验丹 #{pill_id}，+{exp} 修验值）"),
        )?;
        let _ = SystemTime::now().duration_since(UNIX_EPOCH);
        return Ok(Some(false));
    }
    Ok(None)
}
