//! 神魔技能树配置（`SkillV2.res`）。
//!
//! 包含 8 条分支的 `Occupation1..=8` 技能 ID 清单、变身触发技能 `triggerskills`
//! （`147..=154`）、以及各 SkillV2 的前置/耗点/主动技能映射。

use std::collections::HashMap;

use crate::res::ResObject;

/// 单个 SkillV2 等级块。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillV2Level {
    pub level: u16,
    pub study_need_point: u32,
    pub front_rank_require: u32,
    pub need_skill_v1: Option<(u16, u16)>,
    pub need_skill_v2: Option<(u16, u16)>,
}

/// 单个 SkillV2 节点定义。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillV2Def {
    pub id: u16,
    pub name: String,
    pub occupation: u32,
    pub skill_rank: u32,
    pub max_level: u16,
    pub is_primary_skill: bool,
    pub primary_skill_id: Option<u16>,
    pub affect_all_skill: bool,
    pub affect_skill: Option<u16>,
    pub levels: Vec<SkillV2Level>,
}

/// `SkillV2.res` 全表视图。
#[derive(Debug, Clone, Default)]
pub struct SkillV2Table {
    defs: HashMap<u16, SkillV2Def>,
    branches: [Vec<u16>; 8],
    trigger_skills: [Option<u16>; 8],
}

impl SkillV2Table {
    pub fn from_res(root: &ResObject) -> Self {
        let mut table = Self::default();
        for occ in 1..=8usize {
            let key = format!("Occupation{occ}");
            table.branches[occ - 1] = root
                .prop_i32_list(&key)
                .into_iter()
                .filter_map(|v| u16::try_from(v).ok())
                .collect();
        }
        let triggers = root.prop_i32_list("triggerskills");
        for occ in 1..=8usize {
            if let Some(&tid) = triggers.get(occ) {
                if tid >= 0 {
                    table.trigger_skills[occ - 1] = u16::try_from(tid).ok();
                }
            }
        }
        for child in &root.children {
            let Some(id_i32) = child.prop_i32("ID") else {
                continue;
            };
            let Ok(id) = u16::try_from(id_i32) else {
                continue;
            };
            let mut levels = Vec::new();
            for (idx, lv_obj) in child.children.iter().enumerate() {
                let study_need_point = lv_obj.prop_i32("StudyNeedPoint").unwrap_or(1).max(0) as u32;
                let front_rank_require =
                    lv_obj.prop_i32("FrontRankRequire").unwrap_or(0).max(0) as u32;
                let need_skill_v1 = parse_pair(lv_obj.prop("Study_SkillV1RestrictParam"));
                let need_skill_v2 = parse_pair(lv_obj.prop("Study_SkillV2RestrictParam"));
                levels.push(SkillV2Level {
                    level: (idx + 1) as u16,
                    study_need_point,
                    front_rank_require,
                    need_skill_v1,
                    need_skill_v2,
                });
            }
            let max_level = child
                .prop_i32("Maxlevel")
                .map(|v| v.max(1) as u16)
                .unwrap_or_else(|| levels.len().max(1) as u16);
            let def = SkillV2Def {
                id,
                name: child
                    .prop("Name")
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| child.name.clone()),
                occupation: child.prop_i32("Occupation").unwrap_or(0).max(0) as u32,
                skill_rank: child.prop_i32("SkillRank").unwrap_or(0).max(0) as u32,
                max_level,
                is_primary_skill: child.prop_i32("IsPrimarySkill").unwrap_or(0) != 0,
                primary_skill_id: child
                    .prop_i32("PrimarySkillID")
                    .and_then(|v| u16::try_from(v).ok()),
                affect_all_skill: child.prop_i32("AffectAllSkill").unwrap_or(0) != 0,
                affect_skill: child
                    .prop_i32("AffectSkill")
                    .and_then(|v| u16::try_from(v).ok()),
                levels,
            };
            table.defs.insert(id, def);
        }
        table
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn get(&self, id: u16) -> Option<&SkillV2Def> {
        self.defs.get(&id)
    }

    /// 某分支（1..=8）包含的全部 SkillV2 ID（顺序对齐客户端窗口 `wid=240/241`）。
    pub fn branch_ids(&self, occ: u32) -> &[u16] {
        if !(1..=8).contains(&occ) {
            return &[];
        }
        &self.branches[(occ - 1) as usize]
    }

    /// 某分支（1..=8）对应的变身触发 SkillV2 ID（`147..=154`）。
    pub fn trigger_skill_id(&self, occ: u32) -> Option<u16> {
        if !(1..=8).contains(&occ) {
            return None;
        }
        self.trigger_skills[(occ - 1) as usize]
    }

    /// 判断某 SkillV2 ID 是否是任意分支的变身触发槽。
    pub fn is_trigger_skill(&self, id: u16) -> bool {
        self.trigger_skills.iter().any(|t| *t == Some(id))
    }
}

fn parse_pair(raw: Option<&str>) -> Option<(u16, u16)> {
    let mut parts = raw?.split(',').filter_map(|p| p.trim().parse::<u16>().ok());
    let first = parts.next()?;
    let second = parts.next()?;
    if first == 0 && second == 0 {
        None
    } else {
        Some((first, second))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    #[test]
    fn parses_branch_and_trigger_mapping() {
        let sample = r#"
Occupation1 = 0,18,151
triggerskills = -1,151,147
Object 刀专精魔 = 1
{
    ID = 0
    Name = 刀专精魔
    Occupation = 1
    SkillRank = 0
    Maxlevel = 5
    AffectAllSkill = 1
    Object lv1 = 2
    {
        StudyNeedPoint = 1
        FrontRankRequire = 0
    }
}
Object 武器封印 = 109
{
    ID = 18
    Name = 武器封印
    Occupation = 1
    SkillRank = 3
    Maxlevel = 5
    IsPrimarySkill = 1
    PrimarySkillID = 99
    Object lv1 = 110
    {
        StudyNeedPoint = 3
        FrontRankRequire = 80
        Study_SkillV2RestrictParam = 0,1
    }
}
"#;
        let root = res::parse(sample).expect("parse sample");
        let table = SkillV2Table::from_res(&root);
        assert_eq!(table.len(), 2);
        assert_eq!(table.branch_ids(1), &[0, 18, 151]);
        assert_eq!(table.trigger_skill_id(1), Some(151));
        assert_eq!(table.trigger_skill_id(2), Some(147));
        assert!(table.is_trigger_skill(151));
        let seal = table.get(18).expect("武器封印");
        assert!(seal.is_primary_skill);
        assert_eq!(seal.primary_skill_id, Some(99));
        assert_eq!(seal.levels[0].front_rank_require, 80);
        assert_eq!(seal.levels[0].need_skill_v2, Some((0, 1)));
    }

    #[test]
    fn parses_real_skill_v2_res() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/Scp/SkillV2.res");
        let text = std::fs::read_to_string(path).expect("read SkillV2.res");
        let root = res::parse(&text).expect("parse SkillV2.res");
        let table = SkillV2Table::from_res(&root);
        assert!(table.len() >= 150, "实际 len={}", table.len());
        assert_eq!(table.trigger_skill_id(1), Some(151));
        assert_eq!(table.trigger_skill_id(2), Some(147));
        assert!(table.get(0).is_some(), "SkillV2 ID 0 (刀专精魔) 必须存在");
    }
}
