//! 任务系统：接取、进度推进、掉落、交付、奖励发放与 `0x105B` 大地图标点同步。

pub(crate) mod ui;

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use hx2_config::{TaskCategory, TaskDef, TaskObjective, TaskReward};
use hx2_proto::thing::{encode_task_point, MISC_MSG_ADD_TASK_POINT, MISC_MSG_REMOVE_TASK_POINT};

use crate::session::domain::actor::add_held_money;
use crate::session::domain::item::{
    current_map_id, goods_uid_high, send_slots_after_drag, CONTAINER_INVENTORY,
};
use crate::session::domain::notice::text::format_money;
use crate::session::domain::notice::push_notice;
use crate::session::domain::status::apply_skill_status;
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use crate::session::infra::{encode_gbk, send_via};
use crate::session::world_state::WorldState;
use crate::session::AppState;

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn daily_key(ts: i64) -> i64 {
    ts / 86_400
}

fn bag_count(state: &Arc<AppState>, actor_id: i32, goods_id: i32) -> u32 {
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    book.container(CONTAINER_INVENTORY)
        .map(|c| {
            c.iter()
                .filter(|(_, item)| item.goods_id == goods_id)
                .map(|(_, item)| item.number.max(0) as u32)
                .sum()
        })
        .unwrap_or(0)
}

pub(crate) fn compute_progress(
    state: &Arc<AppState>,
    actor_id: i32,
    def: &TaskDef,
    stored: &[u32],
) -> Vec<u32> {
    def.objectives
        .iter()
        .enumerate()
        .map(|(idx, obj)| match obj {
            TaskObjective::CollectItem { goods_id, .. } => {
                bag_count(state, actor_id, *goods_id as i32)
            }
            _ => stored.get(idx).copied().unwrap_or(0),
        })
        .collect()
}

pub(crate) fn is_task_ready(def: &TaskDef, progress: &[u32]) -> bool {
    def.objectives.iter().enumerate().all(|(idx, obj)| {
        progress.get(idx).copied().unwrap_or(0) >= obj.required_count()
    })
}

/// 接取任务。
pub(crate) fn accept_task(
    state: &Arc<AppState>,
    actor_id: i32,
    task_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(def) = state.config.tasks.get(task_id) else {
        push_notice(writer, actor_id, "任务不存在")?;
        return Ok(false);
    };
    let ts = now_secs();
    let dkey = daily_key(ts);
    let (level, job, already_active, history) = {
        let db = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(rec) = hx2_db::actor::load(&db, actor_id).ok().flatten() else {
            return Ok(false);
        };
        let active = hx2_db::task::load_active(&db, actor_id)
            .unwrap_or_default()
            .into_iter()
            .any(|r| r.task_id == task_id);
        let hist = hx2_db::task::load_history(&db, actor_id, task_id).ok().flatten();
        (u32::from(rec.lExploitLevel).max(1), u32::from(rec.lCampID).max(1), active, hist)
    };
    if already_active {
        push_notice(writer, actor_id, "该任务已在进行中")?;
        return Ok(false);
    }
    if level < def.prerequisites.min_level {
        push_notice(
            writer,
            actor_id,
            &format!("接取「{}」需要 {} 级", def.title, def.prerequisites.min_level),
        )?;
        return Ok(false);
    }
    if let Some(max_lv) = def.prerequisites.max_level {
        if level > max_lv {
            push_notice(writer, actor_id, "等级超过任务限制")?;
            return Ok(false);
        }
    }
    if !def.prerequisites.occupations.is_empty() && !def.prerequisites.occupations.contains(&job) {
        push_notice(writer, actor_id, "当前职业无法接取该任务")?;
        return Ok(false);
    }
    if let Some(hist) = history {
        match def.category {
            TaskCategory::Main { .. } | TaskCategory::Side => {
                if hist.completed_count > 0 {
                    push_notice(writer, actor_id, "该任务已完成，不能重复接取")?;
                    return Ok(false);
                }
            }
            TaskCategory::Repeatable {
                cooldown_secs,
                daily_limit,
            } => {
                if cooldown_secs > 0 && ts - hist.last_completed_at < cooldown_secs as i64 {
                    push_notice(writer, actor_id, "任务冷却中，请稍后再试")?;
                    return Ok(false);
                }
                if let Some(limit) = daily_limit {
                    if hist.daily_key == dkey && hist.daily_count >= limit {
                        push_notice(writer, actor_id, "今日该任务次数已达上限")?;
                        return Ok(false);
                    }
                }
            }
        }
    }
    // 对话目标在接取即标记为 1，方便玩家直接查看并交付。
    let initial: Vec<u32> = def
        .objectives
        .iter()
        .map(|obj| if matches!(obj, TaskObjective::Talk { .. }) { 1 } else { 0 })
        .collect();
    if let Ok(db) = state.database.lock() {
        let _ = hx2_db::task::upsert_active(&db, actor_id, task_id, &initial, ts);
    }
    push_task_waypoints(actor_id, def, writer);
    push_notice(writer, actor_id, &format!("已接取任务：{}", def.title))?;
    Ok(true)
}

/// 放弃任务。
pub(crate) fn abandon_task(
    state: &Arc<AppState>,
    actor_id: i32,
    task_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if let Ok(db) = state.database.lock() {
        let _ = hx2_db::task::delete_active(&db, actor_id, task_id);
    }
    if let Some(def) = state.config.tasks.get(task_id) {
        remove_task_waypoints(actor_id, def, writer);
        push_notice(writer, actor_id, &format!("已放弃任务：{}", def.title))?;
    }
    Ok(())
}

/// 交付任务：检查全部目标 → 扣收集物 → 发全部奖励 → 记历史 → 清标点。
pub(crate) fn turn_in_task(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    task_id: u32,
    now_ms: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(def) = state.config.tasks.get(task_id) else {
        push_notice(writer, actor_id, "任务不存在")?;
        return Ok(false);
    };
    let stored = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::task::load_active(&db, actor_id).ok())
        .and_then(|rows| rows.into_iter().find(|r| r.task_id == task_id))
        .map(|r| r.progress);
    let Some(stored) = stored else {
        push_notice(writer, actor_id, "尚未接取该任务")?;
        return Ok(false);
    };
    let progress = compute_progress(state, actor_id, def, &stored);
    if !is_task_ready(def, &progress) {
        push_notice(writer, actor_id, "任务目标尚未全部完成")?;
        return Ok(false);
    }

    // 扣除标记 consume=true 的收集物品。
    let mut touched_slots: Vec<i32> = Vec::new();
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let mut book_dirty = false;
    for obj in &def.objectives {
        if let TaskObjective::CollectItem {
            goods_id,
            count,
            consume: true,
            ..
        } = obj
        {
            let mut left = *count as i32;
            let places: Vec<i32> = book
                .container(CONTAINER_INVENTORY)
                .map(|c| {
                    c.iter()
                        .filter(|(_, item)| item.goods_id == *goods_id as i32)
                        .map(|(slot, _)| slot)
                        .collect()
                })
                .unwrap_or_default();
            for slot in places {
                if left <= 0 {
                    break;
                }
                let take = book
                    .container(CONTAINER_INVENTORY)
                    .and_then(|c| c.get(slot))
                    .map(|item| item.number.min(left))
                    .unwrap_or(0);
                if take <= 0 {
                    continue;
                }
                let current_num = book
                    .container(CONTAINER_INVENTORY)
                    .and_then(|c| c.get(slot))
                    .map(|item| item.number)
                    .unwrap_or(0);
                left -= take;
                if current_num <= take {
                    book.take(CONTAINER_INVENTORY, slot);
                } else if let Some(item) = book
                    .container_mut(CONTAINER_INVENTORY)
                    .and_then(|c| c.get_mut(slot))
                {
                    item.set_number(current_num - take);
                }
                touched_slots.push(slot);
                book_dirty = true;
            }
        }
    }

    // 发放奖励。
    let mut money_gain = 0i64;
    let mut exp_gain = 0i64;
    let mut status_rewards = Vec::new();
    for reward in &def.rewards {
        match reward {
            TaskReward::Money { copper } => money_gain += *copper as i64,
            TaskReward::Exp { amount } => exp_gain += *amount,
            TaskReward::Item { goods_id, count } => {
                if let Ok((placed, _left)) = book.add_counted(
                    CONTAINER_INVENTORY,
                    *goods_id as i32,
                    *count as i32,
                    &state.config.goods,
                ) {
                    for (slot, _) in placed {
                        touched_slots.push(slot);
                        book_dirty = true;
                    }
                }
            }
            TaskReward::Status {
                status_id,
                level,
                label,
            } => status_rewards.push((*status_id, *level, label.clone())),
        }
    }
    if book_dirty {
        persist_goods_book(&state.database, actor_id, &book);
        let refreshed = load_goods_book(&state.database, &state.config.goods, actor_id);
        let uid_high = goods_uid_high(current_map_id(state, actor_id));
        touched_slots.sort_unstable();
        touched_slots.dedup();
        let _ = send_slots_after_drag(
            &state.config,
            peer,
            &refreshed,
            uid_high,
            CONTAINER_INVENTORY,
            &touched_slots,
            writer,
        );
    }
    if money_gain > 0 {
        let _ = add_held_money(state, actor_id, money_gain);
    }
    if exp_gain > 0 {
        if let Ok(db) = state.database.lock() {
            if let Ok(Some(mut rec)) = hx2_db::actor::load(&db, actor_id) {
                let lv = u32::from(rec.lExploitLevel).max(1);
                let out = state.levels.apply(lv, i64::from(rec.lExploitAll), exp_gain);
                rec.lExploitLevel = out.to_level.min(255) as u8;
                rec.lExploitAll = out.experience.min(i64::from(i32::MAX)) as i32;
                let _ = hx2_db::actor::save(&db, &rec);
            }
        }
    }
    for (sid, slv, _) in status_rewards {
        let _ = apply_skill_status(state, world_state, peer, actor_id, sid, slv, now_ms, writer);
    }

    let ts = now_secs();
    if let Ok(db) = state.database.lock() {
        let _ = hx2_db::task::delete_active(&db, actor_id, task_id);
        let _ = hx2_db::task::record_completion(&db, actor_id, task_id, ts, daily_key(ts));
    }
    remove_task_waypoints(actor_id, def, writer);
    let _ = crate::session::domain::world::scene_enter::replay_hero_context(
        state,
        world_state,
        peer,
        actor_id,
        writer,
    );
    let mut summary = format!("完成任务：{}", def.title);
    if money_gain > 0 {
        summary.push_str(&format!("，获得 {}", format_money(money_gain as u32)));
    }
    if exp_gain > 0 {
        summary.push_str(&format!("，经验 +{exp_gain}"));
    }
    push_notice(writer, actor_id, &summary)?;
    Ok(true)
}

/// 击杀怪物钩子（由 `combat/death.rs` 调用）：推进打怪/悬赏任务进度。
pub(crate) fn on_monster_killed(
    state: &Arc<AppState>,
    actor_id: i32,
    template_id: u32,
    monster_name: &str,
    writer: &Sender<Vec<u8>>,
) {
    let active = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::task::load_active(&db, actor_id).ok())
        .unwrap_or_default();
    if active.is_empty() {
        return;
    }
    for mut row in active {
        let Some(def) = state.config.tasks.get(row.task_id) else {
            continue;
        };
        if row.progress.len() < def.objectives.len() {
            row.progress.resize(def.objectives.len(), 0);
        }
        let mut changed = false;
        for (idx, obj) in def.objectives.iter().enumerate() {
            let (ids, names, need) = match obj {
                TaskObjective::KillMonster {
                    monster_ids,
                    monster_names,
                    count,
                    ..
                } => (monster_ids, monster_names, *count),
                TaskObjective::BossBounty {
                    boss_ids,
                    boss_names,
                    count,
                    ..
                } => (boss_ids, boss_names, *count),
                _ => continue,
            };
            if row.progress[idx] >= need {
                continue;
            }
            let any_match = ids.is_empty() && names.is_empty();
            let id_match = ids.contains(&template_id);
            let name_match = !monster_name.is_empty() && names.iter().any(|n| n == monster_name);
            if any_match || id_match || name_match {
                row.progress[idx] = (row.progress[idx] + 1).min(need);
                changed = true;
                let _ = push_notice(
                    writer,
                    actor_id,
                    &format!("{}：{} ({}/{need})", def.title, obj.label(), row.progress[idx]),
                );
            }
        }
        if changed {
            if let Ok(db) = state.database.lock() {
                let _ = hx2_db::task::upsert_active(
                    &db,
                    actor_id,
                    row.task_id,
                    &row.progress,
                    row.accepted_at,
                );
            }
        }
    }
}

/// 进图时同步所有进行中任务的大地图标点（`0x105B`）。
pub(crate) fn sync_active_waypoints(state: &Arc<AppState>, actor_id: i32, writer: &Sender<Vec<u8>>) {
    let active = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::task::load_active(&db, actor_id).ok())
        .unwrap_or_default();
    for row in active {
        if let Some(def) = state.config.tasks.get(row.task_id) {
            push_task_waypoints(actor_id, def, writer);
        }
    }
}

pub(crate) fn push_task_waypoints(actor_id: i32, def: &TaskDef, writer: &Sender<Vec<u8>>) {
    for (idx, wp) in def.waypoints.iter().enumerate() {
        let point_id = (def.id * 100 + idx as u32) as i32;
        if let Some(pkt) = encode_task_point(
            i64::from(actor_id),
            MISC_MSG_ADD_TASK_POINT,
            point_id,
            wp.map_id as i32,
            i32::from(wp.x),
            i32::from(wp.y),
            wp.icon_id as i32,
            &encode_gbk(&wp.desc),
        ) {
            let _ = send_via(writer, &pkt);
        }
    }
}

pub(crate) fn remove_task_waypoints(actor_id: i32, def: &TaskDef, writer: &Sender<Vec<u8>>) {
    for (idx, wp) in def.waypoints.iter().enumerate() {
        let point_id = (def.id * 100 + idx as u32) as i32;
        if let Some(pkt) = encode_task_point(
            i64::from(actor_id),
            MISC_MSG_REMOVE_TASK_POINT,
            point_id,
            wp.map_id as i32,
            i32::from(wp.x),
            i32::from(wp.y),
            wp.icon_id as i32,
            &[],
        ) {
            let _ = send_via(writer, &pkt);
        }
    }
}
