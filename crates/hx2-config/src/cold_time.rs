//! 技能冷却表（`ColdTime.res`）。
//!
//! `ColdTime = 0` 是填充技能（可无限复读），`> 0` 是穿插技能。
//! 公共冷却主流 1000ms，战士 800ms，法师疾火珠 1100ms（2026-11-20 实测）。

use crate::res::ResObject;

/// `ColdTime.res` 的一条：技能 ID -> 冷却。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColdTimeEntry {
    /// 技能自身冷却（毫秒），0 = 填充技能。
    pub cold_time_ms: i32,
    /// 公共冷却（毫秒）。
    pub public_cd_ms: i32,
}

/// 冷却表：按技能 ID 索引。
#[derive(Debug, Default)]
pub struct ColdTimeTable {
    pub(crate) entries: Vec<(i32, ColdTimeEntry)>,
}

impl ColdTimeTable {
    /// 从 `ColdTime.res` 的根对象构造。
    ///
    /// 结构是 `Object 技能集合 > Object 战士技能集合 > Object 寒光斩 { Value = 1; ... }`，
    /// 技能 ID 来自子对象里的 `Value`（不是 Object 头部的数字）。
    /// 只收名字里带「技能」的集合：同一份文件里还有「聊天」「物品集合」，它们的 `Value` 会撞号。
    pub fn from_script(root: &ResObject) -> Self {
        let mut entries = Vec::new();
        // 两层：`技能集合 > 战士技能集合 > 寒光斩`，所以对子集合还要再下一层。
        let mut buckets: Vec<&ResObject> = Vec::new();
        for group in &root.children {
            if group.name.contains("聊天") || group.name.contains("物品") {
                continue;
            }
            if group.prop("Value").is_some() {
                buckets.push(group);
            } else if group.name.contains("技能") {
                buckets.extend(group.children.iter().filter(|c| c.name.contains("技能")));
            }
        }
        for bucket in buckets {
            for skill in &bucket.children {
                let Some(value) = skill.prop_i32("Value") else {
                    continue;
                };
                let mut entry = ColdTimeEntry { cold_time_ms: -1, public_cd_ms: 1000 };
                for sub in &skill.children {
                    let Some(cold) = sub.prop_i32("ColdTime") else {
                        continue;
                    };
                    if sub.name.contains("公共冷却") {
                        entry.public_cd_ms = cold;
                    } else {
                        entry.cold_time_ms = cold;
                    }
                }
                entries.push((value, entry));
            }
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, skill_id: i32) -> Option<&ColdTimeEntry> {
        self.entries
            .iter()
            .find(|(id, _)| *id == skill_id)
            .map(|(_, entry)| entry)
    }
}
