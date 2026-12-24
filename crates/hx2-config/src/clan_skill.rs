//! 氏族 / 修炼 8 项被动技能表（`client/d63fd889_skill_require.res`）。

use std::collections::HashMap;

use crate::res::ResObject;

/// 单项氏族修炼技能的一级描述。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClanSkillLevel {
    pub level: u16,
    pub desc: String,
    pub require_text: String,
}

/// 单项氏族修炼技能定义（id = 1..=8）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClanSkillDef {
    pub id: u16,
    pub name: String,
    pub icon: Vec<i32>,
    pub max_level: u16,
    pub levels: Vec<ClanSkillLevel>,
}

/// 8 项氏族被动技能表。
#[derive(Debug, Clone, Default)]
pub struct ClanSkillTable {
    skills: HashMap<u16, ClanSkillDef>,
}

impl ClanSkillTable {
    pub fn from_res(root: &ResObject) -> Self {
        let mut skills = HashMap::new();
        for child in &root.children {
            let Some(id_i32) = child.prop_i32("id") else {
                continue;
            };
            let Ok(id) = u16::try_from(id_i32) else {
                continue;
            };
            let mut levels = Vec::new();
            for (idx, lv_obj) in child.children.iter().enumerate() {
                levels.push(ClanSkillLevel {
                    level: idx as u16,
                    desc: lv_obj.prop("desc").unwrap_or("").trim().to_string(),
                    require_text: lv_obj.prop("require").unwrap_or("").trim().to_string(),
                });
            }
            let max_level = levels.len().saturating_sub(1) as u16;
            skills.insert(
                id,
                ClanSkillDef {
                    id,
                    name: child.name.clone(),
                    icon: child.prop_i32_list("icon"),
                    max_level,
                    levels,
                },
            );
        }
        Self { skills }
    }

    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }

    pub fn len(&self) -> usize {
        self.skills.len()
    }

    pub fn get(&self, id: u16) -> Option<&ClanSkillDef> {
        self.skills.get(&id)
    }

    pub fn all_sorted(&self) -> Vec<&ClanSkillDef> {
        let mut list: Vec<&ClanSkillDef> = self.skills.values().collect();
        list.sort_by_key(|s| s.id);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    #[test]
    fn parses_real_clan_skill_require_res() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/Scp/client/d63fd889_skill_require.res");
        let text = std::fs::read_to_string(path).expect("read d63fd889_skill_require.res");
        let root = res::parse(&text).expect("parse d63fd889_skill_require.res");
        let table = ClanSkillTable::from_res(&root);
        assert_eq!(table.len(), 8);
        assert_eq!(table.get(1).map(|s| s.name.as_str()), Some("铁甲术"));
    }
}
