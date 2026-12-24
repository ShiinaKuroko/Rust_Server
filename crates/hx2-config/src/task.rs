//! 任务系统配置（`tasks.res`，零第三方依赖）。
//!
//! 分类支持主线 / 支线 / 可重复；目标支持对话 / 打怪 / 收集 / BOSS 悬赏；
//! 奖励支持物品 / 金钱 / 经验 / 状态；并自动建 NPC 接交反查索引。

use std::collections::HashMap;
use std::path::Path;

use crate::res::{self, ResObject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskCategory {
    Main { chapter: u16, order: u16 },
    Side,
    Repeatable { cooldown_secs: u64, daily_limit: Option<u32> },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskPrereq {
    pub min_level: u32,
    pub max_level: Option<u32>,
    pub required_tasks: Vec<u32>,
    pub occupations: Vec<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskText {
    pub summary: String,
    pub offer: String,
    pub in_progress: String,
    pub ready_to_turnin: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskWaypoint {
    pub map_id: u32,
    pub map_name: String,
    pub x: i16,
    pub y: i16,
    /// `CTaskPointMgr` 预加载的 14 枚有效图标：`0..=3`, `10..=14`, `50..=54`。
    pub icon_id: u32,
    pub desc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskObjective {
    Talk {
        npc_template_id: u32,
        label: String,
    },
    KillMonster {
        monster_ids: Vec<u32>,
        monster_names: Vec<String>,
        count: u32,
        label: String,
    },
    CollectItem {
        goods_id: u32,
        count: u32,
        consume: bool,
        label: String,
    },
    BossBounty {
        boss_ids: Vec<u32>,
        boss_names: Vec<String>,
        count: u32,
        announce_on_complete: bool,
        label: String,
    },
}

impl TaskObjective {
    pub fn required_count(&self) -> u32 {
        match self {
            Self::Talk { .. } => 1,
            Self::KillMonster { count, .. }
            | Self::CollectItem { count, .. }
            | Self::BossBounty { count, .. } => (*count).max(1),
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Talk { label, .. }
            | Self::KillMonster { label, .. }
            | Self::CollectItem { label, .. }
            | Self::BossBounty { label, .. } => label,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskDropRule {
    pub monster_ids: Vec<u32>,
    pub monster_names: Vec<String>,
    pub goods_id: u32,
    pub rate_permille: u32,
    pub max_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskReward {
    Item { goods_id: u32, count: u32 },
    Money { copper: u64 },
    Exp { amount: i64 },
    Status { status_id: i32, level: i32, label: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDef {
    pub id: u32,
    pub title: String,
    pub category: TaskCategory,
    pub accept_npc: Vec<u32>,
    pub submit_npc: Vec<u32>,
    pub prerequisites: TaskPrereq,
    pub text: TaskText,
    pub waypoints: Vec<TaskWaypoint>,
    pub objectives: Vec<TaskObjective>,
    pub rewards: Vec<TaskReward>,
    pub task_drops: Vec<TaskDropRule>,
}

/// 任务配置表及 NPC 接交反查表。
#[derive(Debug, Clone, Default)]
pub struct TaskTable {
    tasks: HashMap<u32, TaskDef>,
    order: Vec<u32>,
    accept_by_npc: HashMap<u32, Vec<u32>>,
    submit_by_npc: HashMap<u32, Vec<u32>>,
}

impl TaskTable {
    pub fn load_file(path: impl AsRef<Path>) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let root = res::parse(&text).ok()?;
        Some(Self::from_res(&root))
    }

    pub fn from_res(root: &ResObject) -> Self {
        let mut table = Self::default();
        for child in &root.children {
            if let Some(def) = parse_task_object(child) {
                let id = def.id;
                for &npc in &def.accept_npc {
                    table.accept_by_npc.entry(npc).or_default().push(id);
                }
                for &npc in &def.submit_npc {
                    table.submit_by_npc.entry(npc).or_default().push(id);
                }
                table.order.push(id);
                table.tasks.insert(id, def);
            }
        }
        table
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn get(&self, id: u32) -> Option<&TaskDef> {
        self.tasks.get(&id)
    }

    pub fn all_sorted(&self) -> Vec<&TaskDef> {
        self.order
            .iter()
            .filter_map(|id| self.tasks.get(id))
            .collect()
    }

    pub fn accept_for_npc(&self, npc_template_id: u32) -> &[u32] {
        self.accept_by_npc
            .get(&npc_template_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn submit_for_npc(&self, npc_template_id: u32) -> &[u32] {
        self.submit_by_npc
            .get(&npc_template_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

fn parse_task_object(obj: &ResObject) -> Option<TaskDef> {
    let id = obj.id.and_then(|v| u32::try_from(v).ok())?;
    let title = obj
        .prop("title")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| obj.name.clone());
    let category = match obj.prop("category").unwrap_or("side").trim() {
        "main" => TaskCategory::Main {
            chapter: obj.prop_i32("chapter").unwrap_or(1).max(0) as u16,
            order: obj.prop_i32("order").unwrap_or(1).max(0) as u16,
        },
        "repeatable" => TaskCategory::Repeatable {
            cooldown_secs: obj.prop_i64("cooldown_secs").unwrap_or(0).max(0) as u64,
            daily_limit: obj
                .prop_i32("daily_limit")
                .filter(|&v| v > 0)
                .map(|v| v as u32),
        },
        _ => TaskCategory::Side,
    };

    let accept_npc = parse_u32_list(obj.prop("accept_npc"));
    let submit_npc = parse_u32_list(obj.prop("submit_npc"));
    let prerequisites = TaskPrereq {
        min_level: obj.prop_i32("min_level").unwrap_or(1).max(0) as u32,
        max_level: obj.prop_i32("max_level").map(|v| v.max(0) as u32),
        required_tasks: parse_u32_list(obj.prop("required_tasks")),
        occupations: parse_u32_list(obj.prop("occupations")),
    };
    let text = TaskText {
        summary: obj.prop("summary").unwrap_or("").trim().to_string(),
        offer: obj.prop("offer").unwrap_or("").trim().to_string(),
        in_progress: obj.prop("in_progress").unwrap_or("").trim().to_string(),
        ready_to_turnin: obj.prop("ready_to_turnin").unwrap_or("").trim().to_string(),
    };

    let mut waypoints = Vec::new();
    let mut objectives = Vec::new();
    let mut rewards = Vec::new();
    let mut task_drops = Vec::new();

    for child in &obj.children {
        match child.kind.as_deref().unwrap_or("") {
            "waypoint" => {
                waypoints.push(TaskWaypoint {
                    map_id: child.prop_i32("map_id").unwrap_or(0).max(0) as u32,
                    map_name: child.prop("map_name").unwrap_or("").trim().to_string(),
                    x: child.prop_i32("x").unwrap_or(0) as i16,
                    y: child.prop_i32("y").unwrap_or(0) as i16,
                    icon_id: child.prop_i32("icon_id").unwrap_or(10).max(0) as u32,
                    desc: child.prop("desc").unwrap_or("").trim().to_string(),
                });
            }
            "objective" => {
                let label = child.prop("label").unwrap_or(&child.name).trim().to_string();
                match child.prop("kind").unwrap_or("").trim() {
                    "talk" => objectives.push(TaskObjective::Talk {
                        npc_template_id: child.prop_i32("npc_id").unwrap_or(0).max(0) as u32,
                        label,
                    }),
                    "kill" => objectives.push(TaskObjective::KillMonster {
                        monster_ids: parse_u32_list(child.prop("monster_ids")),
                        monster_names: parse_str_list(child.prop("monster_names")),
                        count: child.prop_i32("count").unwrap_or(1).max(1) as u32,
                        label,
                    }),
                    "collect" => objectives.push(TaskObjective::CollectItem {
                        goods_id: child.prop_i32("goods_id").unwrap_or(0).max(0) as u32,
                        count: child.prop_i32("count").unwrap_or(1).max(1) as u32,
                        consume: child.prop_i32("consume").unwrap_or(1) != 0,
                        label,
                    }),
                    "boss" => objectives.push(TaskObjective::BossBounty {
                        boss_ids: parse_u32_list(child.prop("boss_ids")),
                        boss_names: parse_str_list(child.prop("boss_names")),
                        count: child.prop_i32("count").unwrap_or(1).max(1) as u32,
                        announce_on_complete: child.prop_i32("announce").unwrap_or(0) != 0,
                        label,
                    }),
                    _ => {}
                }
            }
            "reward" => match child.prop("kind").unwrap_or("").trim() {
                "item" => rewards.push(TaskReward::Item {
                    goods_id: child.prop_i32("goods_id").unwrap_or(0).max(0) as u32,
                    count: child.prop_i32("count").unwrap_or(1).max(1) as u32,
                }),
                "money" => rewards.push(TaskReward::Money {
                    copper: child.prop_i64("copper").unwrap_or(0).max(0) as u64,
                }),
                "exp" => rewards.push(TaskReward::Exp {
                    amount: child.prop_i64("amount").unwrap_or(0).max(0),
                }),
                "status" => rewards.push(TaskReward::Status {
                    status_id: child.prop_i32("status_id").unwrap_or(0),
                    level: child.prop_i32("level").unwrap_or(1).max(1),
                    label: child.prop("label").unwrap_or(&child.name).trim().to_string(),
                }),
                _ => {}
            },
            "drop" => {
                task_drops.push(TaskDropRule {
                    monster_ids: parse_u32_list(child.prop("monster_ids")),
                    monster_names: parse_str_list(child.prop("monster_names")),
                    goods_id: child.prop_i32("goods_id").unwrap_or(0).max(0) as u32,
                    rate_permille: child.prop_i32("rate_permille").unwrap_or(1000).max(0) as u32,
                    max_count: child.prop_i32("max_count").unwrap_or(1).max(1) as u32,
                });
            }
            _ => {}
        }
    }

    Some(TaskDef {
        id,
        title,
        category,
        accept_npc,
        submit_npc,
        prerequisites,
        text,
        waypoints,
        objectives,
        rewards,
        task_drops,
    })
}

fn parse_u32_list(raw: Option<&str>) -> Vec<u32> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    raw.split(',')
        .filter_map(|p| p.trim().parse::<u32>().ok())
        .collect()
}

fn parse_str_list(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    raw.split(',')
        .map(|p| p.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_task_res_and_builds_npc_indices() {
        let sample = r#"
Object 初入北郡 = 1001
{
    title = 初入北郡
    category = main
    chapter = 1
    order = 1
    accept_npc = 10153
    submit_npc = 10153
    min_level = 1
    summary = 与技能导师交谈
    offer = 欢迎来到北郡！
    in_progress = 还没谈完呢。
    ready_to_turnin = 很好，收下奖励吧。
    Object 导师:waypoint
    {
        map_id = 8
        map_name = 北郡（一）
        x = 174
        y = 350
        icon_id = 10
        desc = 技能导师
    }
    Object 交谈:objective
    {
        kind = talk
        npc_id = 10153
        label = 与技能导师交谈
    }
    Object 铜钱:reward
    {
        kind = money
        copper = 5000
    }
}
"#;
        let root = res::parse(sample).expect("parse sample task");
        let table = TaskTable::from_res(&root);
        assert_eq!(table.len(), 1);
        assert_eq!(table.accept_for_npc(10153), &[1001]);
        assert_eq!(table.submit_for_npc(10153), &[1001]);
        let task = table.get(1001).unwrap();
        assert_eq!(task.waypoints.len(), 1);
        assert_eq!(task.objectives[0].required_count(), 1);
        assert_eq!(task.rewards, vec![TaskReward::Money { copper: 5000 }]);
    }
}
