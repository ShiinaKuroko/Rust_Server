//! 骑乘面板：吹响灵笛召唤后弹出的窗口。
//!
//! **HTML 不在这里拼**。全部在 `server/data/html/mount/` 下，改文案和布局只改文件，
//! 存盘即生效（模板引擎带热重载）。这里只做两件事：从数据库读坐骑记录、把字段装进
//! `Vars` 交给模板。
//!
//! ## 窗口位置
//!
//! 位置与尺寸按用户 2026-12-12 截图标定：窗口落在右侧红框区（屏幕约 x 815~1200、
//! y 320~790）。
//!
//! 客户端 UI 坐标系是 1024x768，不是屏幕像素：XDesktop 构造函数把桌面宽高写死成
//! 1024/768（WndSys sub_1002B010），资源表里所有窗口 rect 也都在 1024x768 内
//! （唯二超出的是地图音效区和光标表，不是窗口）。全屏 1280x960 时整体放大 1.25 倍，
//! 所以声明值 = 目标屏幕坐标 / 1.25：left 815/1.25 = 652、top 320/1.25 = 256。
//! 改这里之前先确认这个缩放系数没变。
//!
//! 这组参数（350x420 @ 652,256）已被用户定为**通用 NPC 对话窗口模板**，
//! 新面板直接照抄；完整说明见 docs/HX2/通用NPC对话窗口.md。
//!
//! ## 排版只能用全角空格（改模板前必读）
//!
//! 460 的 HTML 控件是 46002 `Html控件:html`（`linespace=2, margin=2, rect=18,160,240,255`），
//! 内容区实际只有 **240px 宽**，而且没有任何对齐属性。客户端标签解析器支持的属性全集是
//! `href / name / size / type / string / src / fpackage / act / delay / closewindow / http`
//! ——**没有 align、没有 width、没有 left**。
//!
//! 所以模板里立三条规矩：
//!
//! 1. **一行里只允许出现一个宽度可变的字段**。一旦一行里既有「状态词」又有「数值」，
//!    两段的起点就没法对齐。
//! 2. **标签列用全角空格补到固定宽度**。中文全角字符在同一个字号下严格等宽（14px），
//!    所以用全角空格补齐是可靠的；半角空格（7px）与数字宽度在非等宽字体下不可靠。
//! 3. **不追求跨行右对齐**。左边界对齐就够，右边界参差是正常的左对齐列表。
//!
//! ## 页面
//!
//! 主页面 / 骑灵技能 / 封印确认 / 封印结果 / 无坐骑引导，五个模板共用同一个 460 窗口，
//! 靠按钮切换内容，不新开窗口（客户端没有按 ID 动态创建窗口的通道）。页面切换走
//! `mount:` 前缀的 href，客户端把 href 原文上行到 `(5,9)`，服务端在 `interact_reply` 里分派。

use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use crate::html::Vars;
use crate::session::infra::encode_gbk;
use crate::session::AppState;

use super::{
    beast_name, occupation_name, ride_level_name, skill, MOUNT_HUNGER_MAX, SEAL_LIFESPAN_COST,
};

/// 模板渲染失败时兜底的一页。宁可显示一句错误，也不要给客户端发一个空 HTML
/// —— 空内容会让窗口显示成一片空白，玩家以为是卡了。
const FALLBACK_HTML: &str = "<div width=\"350\" height=\"420\" left=\"652\" top=\"256\"><text color=\"255,120,120\">　面板加载失败。</text><br></div>";

/// 渲染一个模板并转成客户端要的 GBK 字节。
fn render(state: &Arc<AppState>, name: &str, vars: &Vars) -> Vec<u8> {
    match state.html.render(name, vars) {
        Ok(html) => {
            let html = crate::html::kit::apply_layout(&html);
            // 临时诊断：确认下发字节里真的带了顶部留白行。
            let head: Vec<&str> = html.lines().take(3).collect();
            eprintln!("[mount] 下发 {name} {} 字节，前三行={head:?}", html.len());
            encode_gbk(&html)
        }
        Err(error) => {
            println!("[html] 渲染 {name} 失败：{error}");
            encode_gbk(FALLBACK_HTML)
        }
    }
}

/// 饥饿度的一句话提示 + 颜色。0 = 饱腹，100 = 饿昏（用户 2026-12-12 定稿）。
fn hunger_hint(hunger: u32) -> (&'static str, &'static str) {
    match hunger {
        0..=29 => ("饱腹", "150,220,150"),
        30..=59 => ("微饿", "255,220,140"),
        60..=89 => ("饥饿", "255,170,90"),
        _ => ("饥饿难耐", "255,110,90"),
    }
}

/// 亲密度的一句话评语。0 起步，越高越亲。
fn intimacy_hint(intimacy: u32) -> &'static str {
    match intimacy {
        0..=19 => "生疏",
        20..=49 => "熟悉",
        50..=79 => "亲昵",
        _ => "心意相通",
    }
}

/// 这颗灵珠是神灵珠（入门）还是骑灵珠（进阶）。
///
/// 灵珠模板 ID 本身就编码了类别：14031~14050 是神灵珠，14051~14150 是骑灵珠
/// （见 `super::orb_template_for` 与 docs/HX2/骑乘系统.md 十三.2）。
fn is_god_orb(orb_template: i64) -> bool {
    (14031..=14050).contains(&orb_template)
}

/// 灵珠类别名，显示在副标题里。
fn orb_kind_name(orb_template: i64) -> &'static str {
    if is_god_orb(orb_template) {
        "神灵珠"
    } else {
        "骑灵珠"
    }
}

/// 读当前角色的坐骑记录。
pub(crate) fn load_mount(state: &Arc<AppState>, actor_id: i32) -> Option<hx2_db::mount::MountRecord> {
    state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount::load(&database, actor_id).ok().flatten())
}

/// 三个页面共用的抬头字段。
fn head_vars(record: &hx2_db::mount::MountRecord) -> Vars {
    Vars::new()
        .text("level_name", ride_level_name(record.ride_level))
        .text("ride_level", record.ride_level.to_string())
        .text("beast_name", beast_name(record.occupation))
        .text("occupation_name", occupation_name(record.occupation))
        .text("orb_kind", orb_kind_name(record.orb_template))
}

/// 六个技能一行一个：名字 + 状态 +（已领悟的主动技能）发动链接。
///
/// 六个技能始终全列出来 —— 玩家要能看到「还有什么没学」，只列已学的
/// 会让人以为技能就这么几个。
fn skill_rows(record: &hx2_db::mount::MountRecord) -> Vec<HashMap<String, String>> {
    let learned = skill::learned_names(record);
    skill::MOUNT_SKILLS
        .iter()
        .enumerate()
        .map(|(index, definition)| {
            let known = learned.iter().any(|name| name == definition.name);
            let mut row = HashMap::new();
            row.insert("name".to_string(), definition.name.to_string());
            row.insert(
                "state".to_string(),
                match (known, definition.active) {
                    (true, true) => "已领悟",
                    (true, false) => "已领悟 · 被动",
                    (false, _) => "未领悟",
                }
                .to_string(),
            );
            row.insert(
                "color".to_string(),
                if known { "235,235,235" } else { "150,150,150" }.to_string(),
            );
            row.insert(
                "action".to_string(),
                if known && definition.active {
                    if definition.effect == skill::SkillEffect::Waypoints {
                        // 灵兽识途直接打开记录点面板，不先读条、不扣饥饿度。
                        "　<a href=\"mount:waypoints\" size=\"14\">【发动】</a>".to_string()
                    } else {
                        format!(
                            "　<a href=\"mount:cast {index}\" size=\"14\" closewindow=\"1\">【发动】</a>"
                        )
                    }
                } else {
                    String::new()
                },
            );
            // 说明只在学会之后给：没学会的玩家不需要先读一遍规则。
            row.insert(
                "summary".to_string(),
                if known { definition.summary.to_string() } else { String::new() },
            );
            row
        })
        .collect()
}

/// 「下一档的门槛」与「这一档可能领悟什么」，两行分开给。
///
/// 内容区只有 240px 宽，一句话太长会被客户端截断；而且只说事实与下一步
/// （见 AGENTS.md 第 8 节），不写概率数字 —— 概率是内部规则。
fn next_tier_vars(record: &hx2_db::mount::MountRecord) -> (String, String) {
    let start = skill::tier_of(record.intimacy) as usize;
    if let Some(index) = (start..skill::MOUNT_SKILLS.len())
        .find(|&idx| !skill::has_skill(record, skill::MOUNT_SKILLS[idx].name))
    {
        let threshold = skill::INTIMACY_TIERS[index];
        let next = skill::MOUNT_SKILLS[index].name;
        return (
            format!("下一档：亲密度 {threshold}"),
            format!("可领悟：{next}（当前 {}）", record.intimacy),
        );
    }
    let all_learned = skill::MOUNT_SKILLS
        .iter()
        .all(|def| skill::has_skill(record, def.name));
    if all_learned {
        (
            "全部技能已领悟".to_string(),
            "六个灵兽技能均已掌握".to_string(),
        )
    } else {
        (
            "后续档位均已领悟".to_string(),
            "可用丹顶红回落补学前置技能".to_string(),
        )
    }
}

/// 桂花糕即将跨过未领悟技能门槛时的二次确认页。
pub(crate) fn build_guihuagao_confirm_html(
    state: &Arc<AppState>,
    intimacy: u32,
    after_intimacy: u32,
    threshold: u32,
    skill_name: &str,
) -> Vec<u8> {
    let vars = Vars::new()
        .text("intimacy", intimacy.to_string())
        .text("after_intimacy", after_intimacy.to_string())
        .text("threshold", threshold.to_string())
        .text("skill_name", skill_name);
    render(state, "mount/guihuagao_confirm", &vars)
}

/// 主页面。
pub(crate) fn build_html(state: &Arc<AppState>, actor_id: i32, last_result: &str) -> Vec<u8> {
    let Some(record) = load_mount(state, actor_id) else {
        return render(state, "mount/no_mount", &Vars::new());
    };
    let ride_skill_exp = state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount::load_ride_skill_exp(&database, actor_id).ok())
        .unwrap_or(0);
    let ride_skill_level = super::ride_skill_level_of(ride_skill_exp);
    let speed_level = super::effective_ride_speed_status_level(&record, ride_skill_exp);
    let speed_percent = super::ride_speed_percent(speed_level);
    let exp_display = match super::mount_exp_required(record.ride_level) {
        Some(need) => format!("{}/{need}", record.exp),
        None => "已满级".to_string(),
    };
    let ride_skill_display = match super::ride_skill_next_threshold(ride_skill_exp) {
        Some(next) => format!("{ride_skill_level}级 ({ride_skill_exp}/{next})"),
        None => format!("{ride_skill_level}级 (已满级)"),
    };

    let (hint, hint_color) = hunger_hint(record.hunger);
    let vars = head_vars(&record)
        .text("result", last_result)
        .text("hunger", record.hunger.to_string())
        .text("hunger_hint", hint)
        .text("hunger_color", hint_color)
        .text("hunger_max", MOUNT_HUNGER_MAX.to_string())
        .text("intimacy", record.intimacy.to_string())
        .text("intimacy_hint", intimacy_hint(record.intimacy))
        .text("exp", exp_display)
        .text("ride_skill", ride_skill_display)
        .text("speed_percent", format!("{speed_percent}%"))
        .text("lifespan", record.lifespan.to_string())
        // 只有学会灵兽识途才给入口：没学会的玩家看不到这一项。
        .flag("has_waypoints", skill::has_skill(&record, "灵兽识途"));
    render(state, "mount/panel", &vars)
}

/// 骑灵技能页。
pub(crate) fn build_skills_html(state: &Arc<AppState>, actor_id: i32) -> Vec<u8> {
    let Some(record) = load_mount(state, actor_id) else {
        return render(state, "mount/no_mount", &Vars::new());
    };
    let rows = skill_rows(&record);
    let (next_threshold, next_skill) = next_tier_vars(&record);
    let vars = head_vars(&record)
        .text("next_threshold", next_threshold)
        .text("next_skill", next_skill)
        .rows("skills", rows);
    render(state, "mount/skills", &vars)
}

/// 读一个角色记录的全部传送点。
fn load_waypoints(
    state: &Arc<AppState>,
    actor_id: i32,
) -> Vec<hx2_db::mount_waypoint::WaypointRecord> {
    state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount_waypoint::load_all(&database, actor_id).ok())
        .unwrap_or_default()
}

/// 记录点上显示的地图名：优先用配置表里的现名，回退到落库时的 GBK 名。
///
/// 配置表改名（私服改过 mapinfor）时以配置表为准，玩家不会看到旧名字。
fn waypoint_map_name(state: &Arc<AppState>, map_id: i32, stored: &[u8]) -> String {
    if let Some(entry) = state.config.map_infor.get(map_id) {
        if !entry.map_name.is_empty() {
            return entry.map_name.clone();
        }
    }
    if !stored.is_empty() {
        let (text, _, _) = encoding_rs::GBK.decode(stored);
        let text = text.trim();
        if !text.is_empty() {
            return text.to_string();
        }
    }
    format!("地图 {map_id}")
}

/// 灵兽识途页：已记录的两处地点 + 记录/前往/清除。
pub(crate) fn build_waypoints_html(
    state: &Arc<AppState>,
    actor_id: i32,
    last_result: &str,
) -> io::Result<Vec<u8>> {
    let Some(record) = load_mount(state, actor_id) else {
        return Ok(render(state, "mount/no_mount", &Vars::new()));
    };
    let slot_count = skill::waypoint_slots(&record);
    let stored = load_waypoints(state, actor_id);
    let mut rows = Vec::with_capacity(slot_count);
    for slot in 0..slot_count {
        let mut row = HashMap::new();
        row.insert("text".to_string(), String::new());
        let found = stored.iter().find(|item| item.slot as usize == slot);
        match found {
            Some(item) => {
                let name = waypoint_map_name(state, item.map_id, &item.map_name);
                let (show_x, show_y) = super::command::tile_to_display_coord(
                    state,
                    item.map_id,
                    item.x,
                    item.y,
                );
                row.insert(
                    "text".to_string(),
                    format!("{}. {} ({},{})", slot + 1, name, show_x, show_y),
                );
                row.insert("color".to_string(), "235,235,235".to_string());
                row.insert(
                    "action".to_string(),
                    format!(
                        "　<a href=\"mount:goto {slot}\" size=\"14\">【前往】</a><a href=\"mount:forget {slot}\" size=\"14\">【清除】</a>"
                    ),
                );
            }
            None => {
                row.insert("text".to_string(), format!("{}. 未记录", slot + 1));
                row.insert("color".to_string(), "150,150,150".to_string());
                row.insert("action".to_string(), String::new());
            }
        }
        rows.push(row);
    }
    let full = stored.len() >= slot_count;
    let vars = head_vars(&record)
        .text("result", last_result)
        .flag("full", full)
        .rows("slots", rows);
    Ok(render(state, "mount/waypoints", &vars))
}

/// 封印二次确认页。
///
/// 文案规则（用户 2026-12-13）：
/// * 一次只说**当前这颗灵珠**对应的规则，不把两种灵珠的规则一起摆出来；
/// * 寿命即将耗尽时说清后果，不写「10 → 0」这种算式。
pub(crate) fn build_seal_confirm_html(state: &Arc<AppState>, actor_id: i32) -> Vec<u8> {
    let Some(record) = load_mount(state, actor_id) else {
        return render(state, "mount/no_mount", &Vars::new());
    };
    let after_lifespan = record.lifespan.saturating_sub(SEAL_LIFESPAN_COST);
    let vars = head_vars(&record)
        .flag("fatal", after_lifespan == 0)
        .flag("is_god", is_god_orb(record.orb_template))
        .text("after_lifespan", after_lifespan.to_string());
    render(state, "mount/seal_confirm", &vars)
}

/// 封印结果页：封印是破坏性操作，做完必须有一个明确的落地页。
///
/// 不能因为坐骑已经删掉就直接掉回「尚未拥有骑灵」的引导页 —— 那样玩家看不到任何结果，
/// 会以为操作失败了（用户 2026-12-13 就是这么反馈的）。
pub(crate) fn build_seal_result_html(
    state: &Arc<AppState>,
    actor_id: i32,
    message: &str,
    succeeded: bool,
) -> Vec<u8> {
    let vars = Vars::new()
        .text("result", message)
        .text(
            "result_color",
            if succeeded {
                "150,230,150"
            } else {
                "255,160,140"
            },
        )
        .flag("has_mount", load_mount(state, actor_id).is_some());
    render(state, "mount/seal_result", &vars)
}
