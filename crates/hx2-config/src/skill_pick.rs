//! 技能选优与 DPS 估算：当前该放哪一级技能、复读 + 穿插冷却后的每秒伤害。

use crate::cold_time::ColdTimeTable;
use crate::skill::{Skill, SkillLevel, SkillTable, PER_BASE};

impl SkillTable {
    /// 某职业某等级 DPS 最高的技能等级。
    ///
    /// `attack` 是面板攻击（含装备），参与选优见 [`SkillLevel::score`]。
    pub fn best_level(&self, job: u32, level: u32, attack: i32) -> Option<(&Skill, &SkillLevel)> {
        let mut best: Option<(&Skill, &SkillLevel, f64)> = None;
        for id in self.job_skill_ids(job) {
            let Some(skill) = self.skill(*id) else {
                continue;
            };
            for candidate in &skill.levels {
                if candidate.need_level > level || !candidate.has_damage() {
                    continue;
                }
                let score = candidate.score(attack);
                if best.as_ref().is_none_or(|(_, _, current)| score > *current) {
                    best = Some((skill, candidate, score));
                }
            }
        }
        best.map(|(skill, level, _)| (skill, level))
    }

    /// 某职业某等级可以无限复读的填充技能（`ColdTime = 0`）。
    ///
    /// 「复读 DPS 最高技能」只能在这批里选；有冷却的技能穿插用。
    pub fn filler_level(
        &self,
        job: u32,
        level: u32,
        attack: i32,
    ) -> Option<(&Skill, &SkillLevel)> {
        let mut best: Option<(&Skill, &SkillLevel, f64)> = None;
        for id in self.job_skill_ids(job) {
            let Some(skill) = self.skill(*id) else {
                continue;
            };
            for candidate in &skill.levels {
                if candidate.need_level > level || !candidate.is_filler() || !candidate.has_damage() {
                    continue;
                }
                let score = candidate.score(attack);
                if best.as_ref().is_none_or(|(_, _, current)| score > *current) {
                    best = Some((skill, candidate, score));
                }
            }
        }
        best.map(|(skill, level, _)| (skill, level))
    }

    /// 把 `ColdTime.res` 的冷却接到技能上（按技能 ID 匹配）。
    pub fn attach_cold_time(&mut self, cold: &ColdTimeTable) {
        for skill in &mut self.skills {
            let Some(entry) = cold.get(skill.id) else {
                continue;
            };
            for level in &mut skill.levels {
                level.cold_time_ms = entry.cold_time_ms;
                level.public_cd_ms = entry.public_cd_ms;
            }
        }
    }

    /// 复读填充技能 + 穿插 CD 技能的综合每秒伤害。
    ///
    /// 口径（用户补充4）：每秒次数由填充技能的公共冷却决定，CD 技能按 `1000 / ColdTime`
    /// 占额度，剩下的时间全给填充技能；额度被挤爆时等比压缩。
    pub fn combat_dps(&self, job: u32, level: u32, attack: i32, defense: i32, crit_rate: i32) -> f64 {
        let Some((_, filler)) = self.filler_level(job, level, attack) else {
            return 0.0;
        };
        let rate = filler.casts_per_second();
        // 每个 CD 技能只取当前等级可用的最高一级。
        let mut latest: std::collections::BTreeMap<&str, &SkillLevel> = Default::default();
        for id in self.job_skill_ids(job) {
            let Some(skill) = self.skill(*id) else {
                continue;
            };
            for candidate in &skill.levels {
                if candidate.need_level > level || candidate.is_filler() || !candidate.has_damage() {
                    continue;
                }
                let key = skill.name.as_str();
                match latest.get(key) {
                    Some(current) if current.need_level >= candidate.need_level => {}
                    _ => {
                        latest.insert(key, candidate);
                    }
                }
            }
        }
        let mut used = 0.0;
        let mut total = 0.0;
        // 只放单次伤害高于填充技能的 CD 技能：放低伤技能只会挤掉复读的额度。
        let filler_hit = filler.damage_against(attack, defense);
        for entry in latest.values() {
            if entry.damage_against(attack, defense) <= filler_hit {
                continue;
            }
            let share = entry.share_per_second().min(rate);
            used += share;
            total += entry.damage_against(attack, defense) * share;
        }
        if used > rate && used > 0.0 {
            total *= rate / used;
            used = rate;
        }
        total += filler_hit * (rate - used).max(0.0);
        // 暴击期望：概率 crit_rate/1000，暴击时伤害 x2（dead_hurt = 0）。
        total * (1.0 + f64::from(crit_rate) / f64::from(PER_BASE))
    }
}
