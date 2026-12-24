//! 技能系统：技能学习闭环与 `0x1007` 技能全表同步。
//!
//! 协议证据（2026-12-16 实证）：
//! - 上行 `(5, 9, 5)` 技能学习请求：`SkillStudy_Logout\0` + `u8 count` + `count` 组 `[k\0][v\0]`
//!   （`"1"` = `skill_id`，`"2"` = `target_level`，`"3"` = `task_id`）。
//! - 下行 `0x1007`（`ACTION_SKILL_TABLE`）：`SkillClient!sub_10007150` 严格校验 520 字节，
//!   前 260B 为 65 项 `[u16 skill_id][u16 level]`，后 260B 为 65 项 `[u16 skill_id][u16 use_count]`。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_proto::skill::{encode_skill_table_with_v2, ACTION_SKILL_TABLE, SKILL_TABLE_LEN};
use hx2_proto::wire::encode_thing_action;

use crate::session::domain::notice::push_notice;
use crate::session::domain::notice::text::format_money;
use crate::session::domain::world::scene_enter::replay_hero_context;
use crate::session::infra::send_via;
use crate::session::{AppState, WorldState};

/// 客户端点击 `CSkillLearnWnd`「学习」按钮上行的解析结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SkillStudyRequest {
    pub skill_id: u16,
    pub target_level: u16,
    pub task_id: u32,
}

/// 技能学习成功后的返回信息，供上层刷新导师面板。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SkillLearnOutcome {
    pub job: u32,
    pub task_id: u32,
}

/// 解析 `(5, 9, 5)` 的 payload：`[path\0][u8 count][k1\0][v1\0]...`。
pub(crate) fn parse_skill_study_request(payload: &[u8]) -> Option<SkillStudyRequest> {
    let nul_pos = payload.iter().position(|&b| b == 0)?;
    let path = &payload[..nul_pos];
    if path != b"SkillStudy_Logout" {
        return None;
    }
    let mut cursor = nul_pos + 1;
    let count = usize::from(*payload.get(cursor)?);
    cursor += 1;

    let mut skill_id: Option<u16> = None;
    let mut target_level: Option<u16> = None;
    let mut task_id: u32 = 10153;

    for _ in 0..count {
        let key_end = payload[cursor..].iter().position(|&b| b == 0)?;
        let key = std::str::from_utf8(&payload[cursor..cursor + key_end]).ok()?;
        cursor += key_end + 1;

        let val_end = payload[cursor..].iter().position(|&b| b == 0)?;
        let value = std::str::from_utf8(&payload[cursor..cursor + val_end]).ok()?;
        cursor += val_end + 1;

        match key {
            "1" => skill_id = value.parse::<u16>().ok(),
            "2" => target_level = value.parse::<u16>().ok(),
            "3" => {
                if let Ok(parsed) = value.parse::<u32>() {
                    task_id = parsed;
                }
            }
            _ => {}
        }
    }

    Some(SkillStudyRequest {
        skill_id: skill_id?,
        target_level: target_level?,
        task_id,
    })
}

/// 100 级终极技能 ID（四职业各两个，必须使用对应学习卷轴解锁后才可向导师学习）。
pub(crate) const ULTIMATE_SKILL_IDS: [i32; 8] = [91, 92, 93, 94, 95, 96, 97, 98];

/// 判断指定技能是否属于需要卷轴解锁的 100 级终极技能。
pub(crate) fn is_ultimate_skill(skill_id: i32) -> bool {
    ULTIMATE_SKILL_IDS.contains(&skill_id)
}

/// 各职业建角时默认发放的 1 级初始技能 ID。
pub(crate) fn starter_skill_for_job(job: u32) -> u16 {
    match job {
        1 => 1,  // 战士：寒光斩
        2 => 18, // 法师：疾火珠
        3 => 35, // 幻师：紫电
        4 => 53, // 暗巫：暗影
        _ => 1,
    }
}

/// 建角时向 `actor_skills` 写入对应职业的 1 级初始技能。
pub(crate) fn grant_starter_skill(database: &hx2_db::Database, actor_id: i32, job: u32) {
    let starter = starter_skill_for_job(job);
    if let Err(error) = hx2_db::skill::upsert(database, actor_id, starter, 1, 0) {
        println!("[技能] 给新角色 actor_id={actor_id} 发放初始技能 {starter} 失败: {error}");
    }
}

/// 查询某角色当前可在技能导师处学习的 `(skill_id, max_level)` 清单。
///
/// 未通过卷轴解锁的 100 级终极技能（`91..=98`）会被过滤掉，不出现在导师列表中。
pub(crate) fn job_teachable_skills(
    state: &Arc<AppState>,
    actor_id: i32,
    job: u32,
) -> Vec<(i32, usize)> {
    let unlocked = state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::skill::list_unlocked(&database, actor_id).ok())
        .unwrap_or_default();
    state
        .config
        .skill
        .job_skill_ids(job)
        .iter()
        .filter(|&&skill_id| {
            !is_ultimate_skill(skill_id) || unlocked.contains(&(skill_id as u16))
        })
        .map(|&skill_id| {
            let max_level = state
                .config
                .skill
                .skill(skill_id)
                .map(|skill| skill.levels.len().max(1))
                .unwrap_or(1);
            (skill_id, max_level)
        })
        .collect()
}

/// 下发 520 字节 `0x1007` 技能全表（前 260B V1 技能，后 260B SkillV2 技能树）。
pub(crate) fn send_skill_table(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    thing_uid: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<usize> {
    let (records, job, shenmo) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let records = hx2_db::skill::load_all(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读已学技能失败: {error}")))?;
        let job = hx2_db::actor::load(&database, actor_id)
            .ok()
            .flatten()
            .map(|r| (r.lCampID as u32).max(1))
            .unwrap_or(1);
        let shenmo = hx2_db::shenmo::load(&database, actor_id).unwrap_or_default();
        (records, job, shenmo)
    };

    let v1_entries: Vec<(u16, u16)> = records
        .iter()
        .map(|row| (row.skill_id, row.level))
        .collect();
    let v2_entries = crate::session::domain::shenmo::build_v2_slots(state, actor_id, job, &shenmo);
    let body = encode_skill_table_with_v2(&v1_entries, &v2_entries);
    let mut packet = vec![0u8; 14 + SKILL_TABLE_LEN];
    let written = encode_thing_action(thing_uid, ACTION_SKILL_TABLE, &body, &mut packet)
        .map_err(|error| io::Error::other(format!("编码 0x1007 技能表失败: {error:?}")))?;
    packet.truncate(written);
    send_via(writer, &packet)?;
    println!(
        "[{peer}] 场景服 → 0x1007 技能表 actor_id={actor_id} uid={thing_uid:08X} V1={} V2={} 包长={written}",
        v1_entries.len(),
        v2_entries.len()
    );
    Ok(v1_entries.len())
}

/// 执行技能学习：校验职业/等级/金钱/经验 → 扣费落库 → 推 `0x1007` → 刷主角上下文。
pub(crate) fn learn_skill(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    thing_uid: i64,
    request: SkillStudyRequest,
    writer: &Sender<Vec<u8>>,
) -> io::Result<Option<SkillLearnOutcome>> {
    let (mut record, current_level, ultimate_unlocked) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(actor_record) = hx2_db::actor::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        else {
            return Ok(None);
        };
        let level = hx2_db::skill::get_level(&database, actor_id, request.skill_id)
            .map_err(|error| io::Error::other(format!("读技能等级失败: {error}")))?;
        let unlocked = if is_ultimate_skill(i32::from(request.skill_id)) {
            hx2_db::skill::is_unlocked(&database, actor_id, request.skill_id)
                .map_err(|error| io::Error::other(format!("读终极技能解锁状态失败: {error}")))?
        } else {
            true
        };
        (actor_record, level, unlocked)
    };

    let job = (record.lCampID as u32).max(1);
    let actor_level = (record.lExploitLevel as u32).max(1);
    let skill_id_i32 = i32::from(request.skill_id);

    if !state.config.skill.job_skill_ids(job).contains(&skill_id_i32) {
        push_notice(writer, actor_id, "当前职业无法学习该技能")?;
        return Ok(None);
    }
    let Some(skill_cfg) = state.config.skill.skill(skill_id_i32) else {
        push_notice(writer, actor_id, "技能配置不存在")?;
        return Ok(None);
    };

    // 100 级终极技能（91..=98）必须先通过学习卷轴解锁后才能学第 1 级。
    if is_ultimate_skill(skill_id_i32) && current_level == 0 && !ultimate_unlocked {
        push_notice(writer, actor_id, "该终极技能需要先使用对应的技能学习卷轴解锁")?;
        return Ok(None);
    }

    // 防止网络延迟下的重复点击触发误报
    if request.target_level <= current_level {
        return Ok(None);
    }
    if request.target_level != current_level + 1 {
        push_notice(writer, actor_id, "请按顺序逐级学习该技能")?;
        return Ok(None);
    }
    let Some(level_cfg) = skill_cfg.levels.get(usize::from(request.target_level - 1)) else {
        push_notice(writer, actor_id, "该技能已达到最高等级")?;
        return Ok(None);
    };

    // 客户端 InteractClient!sub_10019B80 显示的需要等级为 Base_StudyNeedLevel + 1
    let required_level = level_cfg.need_level + 1;
    if actor_level < required_level {
        push_notice(
            writer,
            actor_id,
            &format!("学习该技能需要{required_level}级，当前等级不足"),
        )?;
        return Ok(None);
    }

    let held_money = record.lHoldMoney.max(0) as u32;
    if held_money < level_cfg.study_need_money {
        push_notice(
            writer,
            actor_id,
            &format!(
                "学习该技能需要{}，当前金钱不足",
                format_money(level_cfg.study_need_money)
            ),
        )?;
        return Ok(None);
    }

    let held_exp = record.lExploitAll.max(0) as u32;
    if held_exp < level_cfg.study_need_exp {
        push_notice(
            writer,
            actor_id,
            &format!(
                "学习该技能需要{}点经验，当前经验不足",
                level_cfg.study_need_exp
            ),
        )?;
        return Ok(None);
    }

    record.lHoldMoney = (held_money - level_cfg.study_need_money) as i32;
    record.lExploitAll = (held_exp - level_cfg.study_need_exp) as i32;
    {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::skill::upsert(&database, actor_id, request.skill_id, request.target_level, 0)
            .map_err(|error| io::Error::other(format!("写已学技能失败: {error}")))?;
        hx2_db::actor::save(&database, &record)
            .map_err(|error| io::Error::other(format!("扣除金钱经验写库失败: {error}")))?;
    }

    // 清除可能存在的调试覆盖，保证客户端显示扣除后的真实金钱与经验
    if let Ok(mut table) = state.debug_overrides.lock() {
        table.edit(actor_id, |entry| {
            entry.gold = None;
            entry.experience = None;
        });
    }

    println!(
        "[{peer}]   学习技能成功 actor_id={actor_id} 技能「{}」({}) Lv.{} -> Lv.{} 消耗金钱={} 经验={}",
        skill_cfg.name,
        request.skill_id,
        current_level,
        request.target_level,
        level_cfg.study_need_money,
        level_cfg.study_need_exp
    );

    // 1. 先推 520B 0x1007 更新客户端 SkillClient 已学等级并点亮 K 键技能栏
    send_skill_table(state, peer, actor_id, thing_uid, writer)?;
    // 2. 重发主角上下文刷新金钱与经验
    replay_hero_context(state, world_state, peer, actor_id, writer)?;
    // 3. 飘字提示
    let notice = if current_level == 0 {
        format!("学会了技能：{} {}级", skill_cfg.name, request.target_level)
    } else {
        format!("技能升级：{} {}级", skill_cfg.name, request.target_level)
    };
    push_notice(writer, actor_id, &notice)?;

    Ok(Some(SkillLearnOutcome {
        job,
        task_id: request.task_id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_client_skill_study_payload() {
        // 2026-12-16 真机日志实证 36B payload：SkillStudy_Logout + 3 对键值 (1=29, 2=1, 3=10153)
        let raw: Vec<u8> = [
            b"SkillStudy_Logout\0".as_slice(),
            &[3],
            b"1\029\0",
            b"2\01\0",
            b"3\010153\0",
        ]
        .concat();
        assert_eq!(raw.len(), 36);
        let parsed = parse_skill_study_request(&raw).expect("应当成功解析真机学习请求");
        assert_eq!(
            parsed,
            SkillStudyRequest {
                skill_id: 29,
                target_level: 1,
                task_id: 10153,
            }
        );
    }

    #[test]
    fn rejects_non_skill_study_path() {
        let raw = b"OtherAction\0\x011\029\0";
        assert!(parse_skill_study_request(raw).is_none());
    }
}
