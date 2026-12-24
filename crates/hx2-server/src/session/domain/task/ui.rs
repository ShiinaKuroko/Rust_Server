//! 任务 HTML 对话框渲染（支持 `autopath="1"` 一键自动寻路与彩色加粗奖励展示）。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_config::{TaskCategory, TaskReward};

use crate::session::domain::notice::send_interact_html;
use crate::session::domain::notice::text::format_money;
use crate::session::domain::task::{compute_progress, is_task_ready};
use crate::session::infra::encode_gbk;
use crate::session::AppState;

/// 下发全部任务日志 / 可接任务列表。
pub(crate) fn send_task_log_html(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let active = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::task::load_active(&db, actor_id).ok())
        .unwrap_or_default();
    let mut html = String::from(
        r#"<div width="520" height="460" left="140" top="80"><text size="16" color="255,215,0" b="1">任务日志</text><br><br>"#,
    );
    html.push_str(r#"<text size="14" color="160,210,255" b="1">【进行中任务】</text><br>"#);
    if active.is_empty() {
        html.push_str(r#"<text size="13" color="200,200,200">暂无进行中的任务</text><br>"#);
    } else {
        for row in &active {
            if let Some(def) = state.config.tasks.get(row.task_id) {
                let progress = compute_progress(state, actor_id, def, &row.progress);
                let tag = if is_task_ready(def, &progress) { "（可交付）" } else { "" };
                html.push_str(&format!(
                    r#"<a href="task:view {}" size="13">{} {}</a><br>"#,
                    def.id, def.title, tag
                ));
            }
        }
    }
    html.push_str(r#"<br><text size="14" color="160,210,255" b="1">【可查阅任务】</text><br>"#);
    for def in state.config.tasks.all_sorted() {
        let cat = match def.category {
            TaskCategory::Main { .. } => "[主线]",
            TaskCategory::Side => "[支线]",
            TaskCategory::Repeatable { .. } => "[日常]",
        };
        html.push_str(&format!(
            r#"<a href="task:view {}" size="13">{cat} {}</a><br>"#,
            def.id, def.title
        ));
    }
    html.push_str(r#"<br><a href="task:close" size="13" closewindow="1">关闭</a></div>"#);
    let gbk = encode_gbk(&crate::html::kit::apply_layout(&html));
    send_interact_html(peer, "任务日志", &gbk, writer)
}

/// 下发单个任务的详情页（剧情 + 自动寻路指引 + 彩色加粗奖励 + 接取/交付/放弃）。
pub(crate) fn send_task_detail_html(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    task_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(def) = state.config.tasks.get(task_id) else {
        return send_task_log_html(state, peer, actor_id, writer);
    };
    let active = state
        .database
        .lock()
        .ok()
        .and_then(|db| hx2_db::task::load_active(&db, actor_id).ok())
        .and_then(|rows| rows.into_iter().find(|r| r.task_id == task_id));
    let mut html = format!(
        r#"<div width="520" height="480" left="140" top="80"><text size="16" color="255,215,0" b="1">{}</text><br><br>"#,
        def.title
    );
    let (body_text, ready) = match &active {
        None => (&def.text.offer, false),
        Some(row) => {
            let p = compute_progress(state, actor_id, def, &row.progress);
            if is_task_ready(def, &p) {
                (&def.text.ready_to_turnin, true)
            } else {
                (&def.text.in_progress, false)
            }
        }
    };
    html.push_str(&format!(r#"<text size="13" color="235,235,235">{body_text}</text><br><br>"#));

    html.push_str(r#"<text size="14" color="160,210,255" b="1">【任务目标】</text><br>"#);
    let progress = active
        .as_ref()
        .map(|row| compute_progress(state, actor_id, def, &row.progress))
        .unwrap_or_default();
    for (idx, obj) in def.objectives.iter().enumerate() {
        let cur = progress.get(idx).copied().unwrap_or(0);
        let need = obj.required_count();
        let color = if cur >= need { "128,255,128" } else { "255,220,160" };
        html.push_str(&format!(
            r#"<text size="13" color="{color}">- {} ({cur}/{need})</text><br>"#,
            obj.label()
        ));
    }

    if !def.waypoints.is_empty() {
        html.push_str(r#"<br><text size="14" color="160,210,255" b="1">【地图指引】</text><br>"#);
        for wp in &def.waypoints {
            html.push_str(&format!(
                r#"<a href="{},{},{}" autopath="1" closewindow="1" size="13">{} ({}, {}) - {}</a><br>"#,
                wp.map_id, wp.x, wp.y, wp.map_name, wp.x, wp.y, wp.desc
            ));
        }
    }

    if !def.rewards.is_empty() {
        html.push_str(r#"<br><text size="14" color="160,210,255" b="1">【任务奖励】</text><br>"#);
        for reward in &def.rewards {
            html.push_str(&render_reward_line(state, reward));
        }
    }

    html.push_str("<br>");
    if active.is_none() {
        html.push_str(&format!(
            r#"<a href="task:accept {}" size="14">【接取任务】</a>　"#,
            def.id
        ));
    } else if ready {
        html.push_str(&format!(
            r#"<a href="task:turnin {}" size="14">【交付任务】</a>　"#,
            def.id
        ));
    } else {
        html.push_str(&format!(
            r#"<a href="task:abandon {}" size="14">【放弃任务】</a>　"#,
            def.id
        ));
    }
    html.push_str(r#"<a href="task:log" size="13">【返回列表】</a>　<a href="task:close" size="13" closewindow="1">【关闭】</a></div>"#);
    let gbk = encode_gbk(&crate::html::kit::apply_layout(&html));
    send_interact_html(peer, &def.title, &gbk, writer)
}

fn render_reward_line(state: &Arc<AppState>, reward: &TaskReward) -> String {
    match reward {
        TaskReward::Item { goods_id, count } => {
            let name = state
                .config
                .goods
                .get(*goods_id as i32)
                .map(|g| g.name.as_str())
                .unwrap_or("神秘物品");
            format!(
                r#"<text size="13" color="120,255,120" b="1">物品：{name} x {count}</text><br>"#
            )
        }
        TaskReward::Money { copper } => {
            format!(
                r#"<text size="13" color="255,215,0" b="1">金钱：{}</text><br>"#,
                format_money(*copper as u32)
            )
        }
        TaskReward::Exp { amount } => {
            format!(r#"<text size="13" color="140,220,255" b="1">经验：{amount}</text><br>"#)
        }
        TaskReward::Status { label, .. } => {
            format!(r#"<text size="13" color="230,150,255" b="1">状态：{label}</text><br>"#)
        }
    }
}
