//! 统一怪物死亡结算：清 Debuff、播 `0x102D`、延迟清尸、结算经验与升级。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::session::domain::actor::panel::{player_panel_with_shape, status_panel_state};
use crate::session::domain::world::scene_enter::replay_hero_context;
use crate::session::domain::world::world_loop::{Delayed, DelayedAction};
use crate::session::{actor, AppState, ThingId, WorldState};

/// 怪物死亡后倒地动画保留时间（毫秒），到期后才发 `0x1002` 清尸。
pub(crate) const CORPSE_REMOVE_DELAY_MS: u64 = 3_000;

/// 处理怪物击杀收尾（直伤、地火焦熔、后续 AI 统一复用）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_monster_death(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    delayed: &mut Vec<Delayed>,
    connection_id: u64,
    peer: &str,
    attacker: ThingId,
    target_uid: i64,
    template_id: u32,
    monster_template: Option<&hx2_config::MonsterTemplate>,
    monster_level: u32,
    recipients: &[i64],
    now: u64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    world_state.status.clear_monster(target_uid);
    let mut die_buffer = [0u8; 32];
    if let Ok(length) = hx2_proto::wire::encode_thing_action(
        target_uid,
        hx2_proto::wire::ACTION_DIE,
        &[],
        &mut die_buffer,
    ) {
        state.registry.send_many(recipients, &die_buffer[..length]);
    }
    println!(
        "[{peer}]   击杀 uid=0x{target_uid:08X} 模板={template_id}（{CORPSE_REMOVE_DELAY_MS}ms 后清尸）"
    );
    delayed.push(Delayed {
        due_ms: now.saturating_add(CORPSE_REMOVE_DELAY_MS),
        connection_id,
        action: DelayedAction::RemoveCorpse { target_uid },
    });
    grant_kill_experience(
        state,
        world_state,
        peer,
        attacker.0 as i32,
        monster_template,
        monster_level,
        writer,
    )?;
    let monster_name = monster_template
        .map(|t| t.name.as_str())
        .unwrap_or("");
    crate::session::domain::task::on_monster_killed(
        state,
        attacker.0 as i32,
        template_id,
        monster_name,
        writer,
    );
    Ok(())
}

/// 杀怪经验与升级（升级后按最新面板满血满蓝并重发主角上下文）。
fn grant_kill_experience(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    monster: Option<&hx2_config::MonsterTemplate>,
    monster_level: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(monster) = monster else {
        return Ok(());
    };
    if monster.exp <= 0 {
        return Ok(());
    }

    let (outcome, gained, exp_before) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(mut record) = actor::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        else {
            return Ok(());
        };
        let exp_before = i64::from(record.lExploitAll);
        let actor_level = u32::from(record.lExploitLevel).max(1);
        let gained = state
            .config
            .exp_degression
            .apply(monster.exp, actor_level, monster_level);
        let outcome = state.levels.apply(actor_level, exp_before, gained);
        record.lExploitLevel = outcome.to_level.min(u32::from(u8::MAX)) as u8;
        record.lExploitAll = outcome.experience.min(i64::from(i32::MAX)) as i32;
        if let Err(error) = actor::save(&database, &record) {
            println!("[{peer}]   写经验失败: {error:?}");
        }
        (outcome, gained, exp_before)
    };

    let pct = state
        .config
        .exp_degression
        .percent(u32::from(outcome.from_level.max(1)), monster_level);
    println!(
        "[{peer}] [公式DEBUG][经验] 怪{}级 基经验={} × 衰减{pct}‰ => 实得={gained} | 累计={exp_before}->{} / 下一级={} | 等级={}->{}",
        monster_level,
        monster.exp,
        outcome.experience,
        outcome.next_threshold,
        outcome.from_level,
        outcome.to_level,
    );

    if outcome.gained_levels == 0 {
        return Ok(());
    }
    println!(
        "[{peer}]   升级 {} -> {}（跨 {} 级），重算面板并重发主角上下文",
        outcome.from_level, outcome.to_level, outcome.gained_levels
    );

    let (buff, shapeshift) = status_panel_state(
        world_state
            .status
            .lists
            .get(&i64::from(actor_id))
            .map(Vec::as_slice)
            .unwrap_or(&[]),
    );
    if let Some(fresh) = player_panel_with_shape(state, i64::from(actor_id), buff, shapeshift) {
        let hp_max = fresh.panel.hp_max.round().max(1.0) as i32;
        let mp_max = fresh.panel.mp_max.round().max(1.0) as i32;
        if let Ok(database) = state.database.lock() {
            if let Ok(Some(mut record)) = actor::load(&database, actor_id) {
                record.lCurHP = hp_max.min(i32::from(u16::MAX)) as u16;
                record.lCurPW = mp_max.min(i32::from(u16::MAX)) as u16;
                let _ = actor::save(&database, &record);
            }
        }
        if let Some(runtime) = world_state.actors.get_mut(&i64::from(actor_id)) {
            runtime.hp = hp_max;
            runtime.mp = mp_max;
        }
    }
    replay_hero_context(state, world_state, peer, actor_id, writer)
}
