//! 任务持久化：`actor_tasks` 与 `actor_task_history`（进度用逗号分隔整数，零 serde 依赖）。

use rusqlite::{params, OptionalExtension};

use crate::{Database, DbResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveTaskRow {
    pub actor_id: i32,
    pub task_id: u32,
    pub progress: Vec<u32>,
    pub accepted_at: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaskHistoryRow {
    pub task_id: u32,
    pub completed_count: u32,
    pub last_completed_at: i64,
    pub daily_key: i64,
    pub daily_count: u32,
}

fn encode_progress(progress: &[u32]) -> String {
    progress
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn decode_progress(raw: &str) -> Vec<u32> {
    if raw.trim().is_empty() {
        return Vec::new();
    }
    raw.split(',')
        .filter_map(|p| p.trim().parse::<u32>().ok())
        .collect()
}

pub fn load_active(database: &Database, actor_id: i32) -> DbResult<Vec<ActiveTaskRow>> {
    let mut stmt = database.connection().prepare(
        "SELECT actor_id, task_id, progress, accepted_at FROM actor_tasks WHERE actor_id = ?1 ORDER BY task_id ASC",
    )?;
    let rows = stmt.query_map(params![actor_id], |row| {
        let raw_progress: String = row.get(2)?;
        Ok(ActiveTaskRow {
            actor_id: row.get(0)?,
            task_id: row.get::<_, i64>(1)? as u32,
            progress: decode_progress(&raw_progress),
            accepted_at: row.get(3)?,
        })
    })?;
    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    Ok(list)
}

pub fn upsert_active(
    database: &Database,
    actor_id: i32,
    task_id: u32,
    progress: &[u32],
    accepted_at: i64,
) -> DbResult<()> {
    database.connection().execute(
        "INSERT INTO actor_tasks (actor_id, task_id, progress, accepted_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(actor_id, task_id) DO UPDATE SET progress = excluded.progress",
        params![actor_id, i64::from(task_id), encode_progress(progress), accepted_at],
    )?;
    Ok(())
}

pub fn delete_active(database: &Database, actor_id: i32, task_id: u32) -> DbResult<()> {
    database.connection().execute(
        "DELETE FROM actor_tasks WHERE actor_id = ?1 AND task_id = ?2",
        params![actor_id, i64::from(task_id)],
    )?;
    Ok(())
}

pub fn load_history(database: &Database, actor_id: i32, task_id: u32) -> DbResult<Option<TaskHistoryRow>> {
    database
        .connection()
        .query_row(
            "SELECT task_id, completed_count, last_completed_at, daily_key, daily_count
             FROM actor_task_history WHERE actor_id = ?1 AND task_id = ?2",
            params![actor_id, i64::from(task_id)],
            |row| {
                Ok(TaskHistoryRow {
                    task_id: row.get::<_, i64>(0)? as u32,
                    completed_count: row.get::<_, i64>(1)? as u32,
                    last_completed_at: row.get(2)?,
                    daily_key: row.get(3)?,
                    daily_count: row.get::<_, i64>(4)? as u32,
                })
            },
        )
        .optional()
}

pub fn record_completion(
    database: &Database,
    actor_id: i32,
    task_id: u32,
    now_secs: i64,
    daily_key: i64,
) -> DbResult<TaskHistoryRow> {
    let prev = load_history(database, actor_id, task_id)?.unwrap_or(TaskHistoryRow {
        task_id,
        ..TaskHistoryRow::default()
    });
    let next = TaskHistoryRow {
        task_id,
        completed_count: prev.completed_count.saturating_add(1),
        last_completed_at: now_secs,
        daily_key,
        daily_count: if prev.daily_key == daily_key {
            prev.daily_count.saturating_add(1)
        } else {
            1
        },
    };
    database.connection().execute(
        "INSERT INTO actor_task_history (actor_id, task_id, completed_count, last_completed_at, daily_key, daily_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(actor_id, task_id) DO UPDATE SET
           completed_count = excluded.completed_count,
           last_completed_at = excluded.last_completed_at,
           daily_key = excluded.daily_key,
           daily_count = excluded.daily_count",
        params![
            actor_id,
            i64::from(task_id),
            i64::from(next.completed_count),
            next.last_completed_at,
            next.daily_key,
            i64::from(next.daily_count),
        ],
    )?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::memory_database;
    use hx2_proto::contracts_db::SActorUpdate_Set;

    #[test]
    fn active_tasks_and_history_roundtrip() {
        let db = memory_database();
        let mut a = SActorUpdate_Set::default();
        a.lActorID = 20;
        a.lUserID = 1;
        crate::text_to_fixed_bytes("Hero", &mut a.szName);
        crate::actor::save(&db, &a).unwrap();

        upsert_active(&db, 20, 1002, &[1, 0], 500).unwrap();
        let rows = load_active(&db, 20).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].progress, vec![1, 0]);

        upsert_active(&db, 20, 1002, &[3, 0], 500).unwrap();
        assert_eq!(load_active(&db, 20).unwrap()[0].progress, vec![3, 0]);

        let h1 = record_completion(&db, 20, 1002, 600, 20261224).unwrap();
        assert_eq!(h1.completed_count, 1);
        assert_eq!(h1.daily_count, 1);
        let h2 = record_completion(&db, 20, 1002, 700, 20261224).unwrap();
        assert_eq!(h2.completed_count, 2);
        assert_eq!(h2.daily_count, 2);
        let h3 = record_completion(&db, 20, 1002, 800, 20261225).unwrap();
        assert_eq!(h3.daily_count, 1);

        delete_active(&db, 20, 1002).unwrap();
        assert!(load_active(&db, 20).unwrap().is_empty());
    }
}
