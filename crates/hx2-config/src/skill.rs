//! 技能表（`skill.res`）。
//!
//! 三个必须记住的事实（2026-11-20 实测）：
//! 1. `Base_DamCoeffient` 是百分数（100 = 1 倍），作用在 `(技能固定伤害 + 攻击 - 防御)` 整体上；
//! 2. 每个技能每一级是独立子对象，四职业技能 ID 列表挂在 `Global_Config` 上；
//! 3. 选最优技能必须把攻击算进来 —— 攻击远大于技能伤害时高系数技能恒强。

use crate::res::ResObject;

/// 千分比基数：技能系数 100 = `PER_BASE`。
pub const PER_BASE: i32 = 1000;

/// 一个技能的某一个等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillLevel {
    /// 学习这一级需要的角色等级（`Base_StudyNeedLevel`）。
    pub need_level: u32,
    /// 学习这一级消耗的金钱（铜币，`Base_StudyNeedMoney`）。
    pub study_need_money: u32,
    /// 学习这一级消耗的经验（`Base_StudyNeedExp`）。
    pub study_need_exp: u32,
    pub min_damage: i32,
    pub max_damage: i32,
    /// 百分数：100 = 1 倍。
    pub coefficient_percent: i32,
    /// 技能自身冷却（毫秒）。0 表示填充技能，可无限复读；负数表示没有冷却数据。
    pub cold_time_ms: i32,
    /// 公共冷却（毫秒），决定每秒能放几次。缺省 1000。
    pub public_cd_ms: i32,
    /// `Base_DamType`：攻击属性。`-1` 没伤害、`0` 无属性、`1` 近战、`2` 火药、`3` 魔法、
    /// `4` 攻城、`5` 特殊。后四个对应火 / 冰 / 电 / 暗（客户端「战魂」技能的描述原文就写着）。
    pub dam_type: i32,
    /// `Base_ConsumeMp`：每施放一次消耗的法力。
    pub consume_mp: i32,
    /// `Base_GunShot`：射程（格）。
    pub gun_shot: i32,
    /// `Base_MaxTargerNum`：最多命中几个目标（单体是 1）。
    pub max_targets: i32,
    /// `Base_TimeAttack`：出手动作时长（毫秒）。
    pub time_attack: i32,
    /// `Base_TimeHit`：命中判定延迟（毫秒）。0 表示立即结算。
    pub time_hit: i32,
    /// `Base_TimePrep`：聚气时长（毫秒）。0 表示瞬发。
    pub time_prep: i32,
    /// `Base_StatusID`：命中后挂的状态 ID（指向 `StatusClient.res` 组里的 `ID` 字段）。
    /// `-1` 表示这个技能不挂状态。
    pub status_id: i32,
    /// `Base_StatusLV`：状态表里该状态的级数（1 基，对应技能等级）。
    pub status_level: i32,
    /// `Base_HaveCure = 1`：这个技能是治疗技能。
    pub have_cure: bool,
    /// `Base_MinCure` / `Base_MaxCure`：治疗量上下限。
    pub min_cure: i32,
    pub max_cure: i32,
    /// `Base_CureMentalPro`：治疗量的精神系数（千分比，200 = 精神 x 0.2）。
    pub cure_mental_pro: i32,
    /// `Base_HaveStatus`：0 无、1 给敌人挂状态、2 给自己挂状态。
    pub have_status: i32,
    /// `Base_IgnoreDefend`：忽略目标防御百分比（0..=100）。
    pub ignore_defend: i32,
    /// `Base_NotJudgeHedge`：必定命中不判闪避。
    pub not_judge_hedge: bool,
    /// `Ex_SpCoeffient`：特殊条件下的伤害系数（如决灭斩对低血目标）。
    pub sp_coeffient: i32,
    /// `Base_Width`：范围技能宽度（格）。
    pub width: i32,
    /// `Base_AttackNum`：持续多段攻击次数（默认 1）。
    pub attack_num: i32,
    /// `Base_TimeSpace`：多段攻击间隔（毫秒）。
    pub time_space: i32,
    /// `Base_TimeCtrl`：持续施法总时长（毫秒）。
    pub time_ctrl: i32,
    /// `Base_TimeTile`：飞行技能每格飞行耗时（毫秒）。
    pub time_tile: i32,
    /// `Ex_SpDistance`：特殊位移距离（如法师化影移形 12 格）。
    pub sp_distance: i32,
    /// `Ex_ChangeShapStatusID`：变身技能对应另一性别的状态组 ID（如幻师转换女号 77）。
    pub change_shape_status_id: i32,
    /// `Ex_FillHP`：复活等技能回复的生命值。
    pub fill_hp: i32,
    /// `Ex_FillMp`：复活等技能回复的法力值。
    pub fill_mp: i32,
}

impl SkillLevel {
    /// `严谨的伤害口径`：技能固定伤害取上下限均值。
    pub fn average_damage(&self) -> f64 {
        f64::from(self.min_damage + self.max_damage) / 2.0
    }

    /// 转成源码用的千分比（`Attack.cpp` 是 `x 系数 / 1000`）。
    pub fn coefficient_permille(&self) -> i32 {
        self.coefficient_percent * PER_BASE / 100
    }

    /// 这一级是否真的造成伤害（`Base_HaveDam = 1` 且 `DamType >= 0`）。
    ///
    /// 纯增益 / 召唤 / 治疗技能同样有等级块，但选「复读哪个技能」时必须排除。
    pub fn has_damage(&self) -> bool {
        self.dam_type >= 0 && self.max_damage > 0
    }

    /// 是不是可以无限复读的填充技能。
    pub fn is_filler(&self) -> bool {
        self.cold_time_ms <= 0
    }

    /// 每秒能放几次（由公共冷却决定）。
    pub fn casts_per_second(&self) -> f64 {
        1000.0 / self.public_cd_ms.max(1) as f64
    }

    /// CD 技能每秒能占多少额度（填充技能返回 0）。
    pub fn share_per_second(&self) -> f64 {
        if self.is_filler() {
            return 0.0;
        }
        1000.0 / self.cold_time_ms as f64
    }

    /// 一次命中的期望伤害（不含暴击）。
    pub fn damage_against(&self, attack: i32, defense: i32) -> f64 {
        let raw = self.average_damage() + f64::from(attack - defense);
        (raw * f64::from(self.coefficient_percent) / 100.0).max(1.0)
    }

    /// 是不是治疗技能（`Base_HaveCure = 1` 且有治疗量）。
    ///
    /// 治疗量和伤害是两套字段：治疗读 `Base_MinCure/MaxCure`，伤害读 `Base_MinDam/MaxDam`。
    pub fn is_heal(&self) -> bool {
        self.have_cure && self.max_cure > 0
    }

    /// 治疗量取上下限均值。
    ///
    /// `Base_CureMentalPro`（精神系数）只登记不用：源码里 0 命中，语义未证实，
    /// 先按「基础治疗量」结算，等实测再补精神加成。
    pub fn average_cure(&self) -> f64 {
        f64::from(self.min_cure + self.max_cure) / 2.0
    }

    /// 命中后要不要挂状态。
    pub fn has_status(&self) -> bool {
        self.status_id > 0
    }

    /// 选优分：`(平均伤害 + 攻击 x 0.5) x 系数 / 100`。
    ///
    /// `攻击 x 0.5` 是净伤害（攻击减防御）的近似，与数值计算器的校准口径一致。
    pub fn score(&self, attack: i32) -> f64 {
        (self.average_damage() + f64::from(attack) * 0.5) * f64::from(self.coefficient_percent) / 100.0
    }
}

/// 一个技能（含它的全部等级）。
#[derive(Debug, Clone)]
pub struct Skill {
    pub id: i32,
    pub name: String,
    pub max_level: u32,
    /// `AttackType`：0 敌对单体、5 选择地面、6 自身/周围等。
    pub attack_type: i32,
    /// `NeedServerAnswer == 1`：施法后客户端等待 `0x1017` 确认才播放攻击与开 CD。
    pub need_server_answer: bool,
    /// `BeFly == 1`：飞行弹道技能（命中延迟叠加 `距离 * Base_TimeTile`）。
    pub be_fly: bool,
    pub levels: Vec<SkillLevel>,
}

/// 四职业的技能表。
#[derive(Debug, Default)]
pub struct SkillTable {
    pub(crate) skills: Vec<Skill>,
    /// 下标是职业 1..=4；0 空着。
    job_skills: [Vec<i32>; 5],
}

impl SkillTable {
    /// 从 `skill.res` 的根对象构造。
    pub fn from_script(root: &ResObject) -> Self {
        let mut skills = Vec::new();
        for child in &root.children {
            if child.name == "Global_Config" {
                continue;
            }
            let Some(id) = child.id.and_then(|id| i32::try_from(id).ok()) else {
                continue;
            };
            let levels: Vec<SkillLevel> = child
                .children
                .iter()
                .filter_map(parse_level)
                .collect();
            if levels.is_empty() {
                continue;
            }
            skills.push(Skill {
                id,
                name: child.name.clone(),
                max_level: child
                    .prop_i32("MaxLevel")
                    .and_then(|value| u32::try_from(value).ok())
                    .unwrap_or(levels.len() as u32),
                attack_type: child.prop_i32("AttackType").unwrap_or(0),
                need_server_answer: child.prop_i32("NeedServerAnswer").unwrap_or(0) == 1,
                be_fly: child.prop_i32("BeFly").unwrap_or(0) == 1,
                levels,
            });
        }

        let mut job_skills: [Vec<i32>; 5] = Default::default();
        if let Some(config) = root.find_descendant("Global_Config") {
            for (index, key) in JOB_SKILL_LISTS.iter().enumerate() {
                job_skills[index + 1] = config.prop_i32_list(key);
            }
        }

        Self { skills, job_skills }
    }

    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }

    pub fn skill_count(&self) -> usize {
        self.skills.len()
    }

    /// 全部技能（含治疗 / 召唤 / 增益这些没有伤害的）。
    pub fn skills(&self) -> &[Skill] {
        &self.skills
    }

    /// 某职业的技能 ID 列表（来自 `Global_Config`）。
    pub fn job_skill_ids(&self, job: u32) -> &[i32] {
        self.job_skills.get(job as usize).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn skill(&self, id: i32) -> Option<&Skill> {
        self.skills.iter().find(|skill| skill.id == id)
    }

}

const JOB_SKILL_LISTS: [&str; 4] = [
    "ZhanShiSkillList",
    "FaShiSkillList",
    "MuShiSkillList",
    "AnWuSkillList",
];

/// 认一个「等级块」子对象。
///
/// 官方技能树里，一个技能的每一级都是一个独立子对象，字段名统一以 `Base_` / `Ex_` 开头。
/// **不能用 `Base_MinDam` 当门槛**：治疗、召唤、变身、增益这些技能没有伤害字段，
/// 早先按 `Base_MinDam?` 过滤把 219 个技能砍到 74 个，玩家放「幻师转换」会查不到表。
fn parse_level(object: &ResObject) -> Option<SkillLevel> {
    const LEVEL_MARKERS: [&str; 6] = [
        "Base_MinDam",
        "Base_MaxDam",
        "Base_DamType",
        "Base_SubDesc",
        "Base_ConsumeMp",
        "Base_StudyNeedLevel",
    ];
    if !LEVEL_MARKERS.iter().any(|key| object.prop(key).is_some()) {
        return None;
    }
    let min_damage = object.prop_i32("Base_MinDam").unwrap_or(0);
    let max_damage = object.prop_i32("Base_MaxDam").unwrap_or(min_damage);
    Some(SkillLevel {
        need_level: object
            .prop_i32("Base_StudyNeedLevel")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(1),
        study_need_money: object
            .prop_i32("Base_StudyNeedMoney")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(0),
        study_need_exp: object
            .prop_i32("Base_StudyNeedExp")
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(0),
        min_damage,
        max_damage,
        // 缺省 100 是原版行为：没写系数的技能就是 1 倍。
        coefficient_percent: object.prop_i32("Base_DamCoeffient").unwrap_or(100),
        // 冷却要等 ColdTime.res 接进来才知道；负数表示「暂无数据」，按填充处理。
        cold_time_ms: -1,
        public_cd_ms: 1000,
        dam_type: object.prop_i32("Base_DamType").unwrap_or(-1),
        consume_mp: object.prop_i32("Base_ConsumeMp").unwrap_or(0),
        gun_shot: object.prop_i32("Base_GunShot").unwrap_or(1),
        max_targets: object.prop_i32("Base_MaxTargerNum").unwrap_or(1).max(1),
        time_attack: object.prop_i32("Base_TimeAttack").unwrap_or(0),
        time_hit: object.prop_i32("Base_TimeHit").unwrap_or(0),
        time_prep: object.prop_i32("Base_TimePrep").unwrap_or(0),
        status_id: object.prop_i32("Base_StatusID").unwrap_or(-1),
        status_level: object.prop_i32("Base_StatusLV").unwrap_or(0),
        have_cure: object.prop_i32("Base_HaveCure").unwrap_or(0) == 1,
        min_cure: object.prop_i32("Base_MinCure").unwrap_or(0),
        max_cure: object.prop_i32("Base_MaxCure").unwrap_or(0),
        cure_mental_pro: object.prop_i32("Base_CureMentalPro").unwrap_or(0),
        have_status: object.prop_i32("Base_HaveStatus").unwrap_or(0),
        ignore_defend: object.prop_i32("Base_IgnoreDefend").unwrap_or(0).clamp(0, 100),
        not_judge_hedge: object.prop_i32("Base_NotJudgeHedge").unwrap_or(0) == 1,
        sp_coeffient: object.prop_i32("Ex_SpCoeffient").unwrap_or(0),
        width: object.prop_i32("Base_Width").unwrap_or(0),
        attack_num: object.prop_i32("Base_AttackNum").unwrap_or(1).max(1),
        time_space: object.prop_i32("Base_TimeSpace").unwrap_or(0),
        time_ctrl: object.prop_i32("Base_TimeCtrl").unwrap_or(0),
        time_tile: object.prop_i32("Base_TimeTile").unwrap_or(0),
        sp_distance: object.prop_i32("Ex_SpDistance").unwrap_or(0),
        change_shape_status_id: object.prop_i32("Ex_ChangeShapStatusID").unwrap_or(0),
        fill_hp: object.prop_i32("Ex_FillHP").unwrap_or(0),
        fill_mp: object.prop_i32("Ex_FillMp").unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cold_time::{ColdTimeEntry, ColdTimeTable};
    use crate::res::parse;

    const SAMPLE: &str = r#"
Object 寒光斩 = 1
{
	MaxLevel = 2
	Object 寒光斩1级 = 1001
	{
		Base_StudyNeedLevel = 1
		Base_MinDam = 7
		Base_MaxDam = 10
		Base_DamType = 1
		Base_ConsumeMp = 3
		Base_GunShot = 1
		Base_TimeAttack = 720
		Base_TimeHit = 420
	}
	Object 寒光斩2级 = 1002
	{
		Base_StudyNeedLevel = 10
		Base_MinDam = 60
		Base_MaxDam = 80
		Base_DamType = 1
		Base_ConsumeMp = 7
		Base_GunShot = 1
	}
}
Object 破碎诀 = 2
{
	MaxLevel = 1
	Object 破碎诀1级 = 2001
	{
		Base_StudyNeedLevel = 1
		Base_MinDam = 14
		Base_MaxDam = 19
		Base_DamCoeffient = 60
		Base_DamType = 1
	}
}
Object 幻师转换 = 51
{
	MaxLevel = 1
	Object 幻师转换1级 = 51001
	{
		Base_StudyNeedLevel = 16
		Base_SubDesc = 在治疗形态和幻化形态之间转换
		Base_ConsumeMp = 40
	}
}
Object Global_Config = 1000000
{
	ZhanShiSkillList = 1,2
	FaShiSkillList = 1
	MuShiSkillList = 2,51
	AnWuSkillList = 1
}
"#;

    fn table() -> SkillTable {
        SkillTable::from_script(&parse(SAMPLE).expect("样例应能解析"))
    }

    #[test]
    fn 解析出技能与等级块() {
        let table = table();
        assert_eq!(table.skill_count(), 3);
        let cold = table.skill(1).expect("寒光斩");
        assert_eq!(cold.name, "寒光斩");
        assert_eq!(cold.max_level, 2);
        assert_eq!(cold.levels.len(), 2);
        // 没写系数就是 100（1 倍）
        assert_eq!(cold.levels[0].coefficient_percent, 100);
        assert_eq!(cold.levels[0].coefficient_permille(), PER_BASE);
        assert_eq!(table.skill(2).expect("破碎诀").levels[0].coefficient_permille(), 600);
        // 攻击属性与施法信息
        let cold = &table.skill(1).expect("寒光斩").levels[0];
        assert_eq!(cold.dam_type, 1);
        assert_eq!(cold.consume_mp, 3);
        assert_eq!(cold.gun_shot, 1);
        assert_eq!(cold.time_attack, 720);
        assert_eq!(cold.time_hit, 420);
        assert_eq!(cold.max_targets, 1);
        assert!(cold.has_damage());
    }

    #[test]
    fn 无伤害技能也进表但不能被选作攻击技能() {
        let table = table();
        let transform = table.skill(51).expect("幻师转换应按等级块解析出来");
        assert_eq!(transform.levels.len(), 1);
        let level = &transform.levels[0];
        assert_eq!(level.dam_type, -1);
        assert!(!level.has_damage());
        // 选优只能选有伤害的
        let (skill, _) = table.best_level(3, 120, 1000).expect("破碎诀应是唯一解");
        assert_eq!(skill.name, "破碎诀");
    }

    #[test]
    fn 职业列表来自_global_config() {
        let table = table();
        assert_eq!(table.job_skill_ids(1), &[1, 2]);
        assert_eq!(table.job_skill_ids(2), &[1]);
        assert_eq!(table.job_skill_ids(4), &[1]);
        // 越界职业不 panic
        assert!(table.job_skill_ids(9).is_empty());
    }

    #[test]
    fn 等级门槛挡住高级块() {
        let table = table();
        let (skill, level) = table.best_level(1, 1, 100).expect("1 级应有技能");
        assert_eq!(skill.name, "寒光斩");
        assert_eq!(level.need_level, 1);
        let (_, level) = table.best_level(1, 10, 100).expect("10 级应有技能");
        assert_eq!(level.need_level, 10);
    }

    #[test]
    fn 选优必须把攻击算进来() {
        let table = table();
        // 低攻击时：破碎诀 16.5x0.6=9.9 > 寒光斩 8.5x1.0=8.5，确实该选破碎诀
        let (skill, _) = table.best_level(1, 1, 0).expect("1 级应有技能");
        assert_eq!(skill.name, "破碎诀");
        // 攻击 1000 时：寒光斩 (8.5+500)x1.0=508.5 > 破碎诀 (16.5+500)x0.6=309.9
        let (skill, _) = table.best_level(1, 1, 1000).expect("1 级应有技能");
        assert_eq!(skill.name, "寒光斩");
    }

    const COLD_SAMPLE: &str = r#"
Object 技能集合 = 1
{
	Object 战士技能集合 = 3
	{
		Object 寒光斩 = 101
		{
			Value = 1
			Object 寒光斩 = 102
			{
				ID = 101
				ColdTime = 0
			}
			Object 公共冷却 = 103
			{
				ID = 3
				ColdTime = 800
			}
		}
		Object 破碎诀 = 201
		{
			Value = 2
			Object 破碎诀 = 202
			{
				ID = 201
				ColdTime = 6000
			}
			Object 公共冷却 = 203
			{
				ID = 3
				ColdTime = 500
			}
		}
	}
}
Object 聊天 = 12
{
	Object 世界频道 = 300001
	{
		Value = 1
		Object 世界频道 = 300002
		{
			ID = 300001
			ColdTime = 30000
		}
	}
}
"#;

    fn cold_table() -> ColdTimeTable {
        ColdTimeTable::from_script(&parse(COLD_SAMPLE).expect("冷却样例应能解析"))
    }

    #[test]
    fn 解析冷却表并跳过非技能集合() {
        let cold = cold_table();
        // 只收「技能集合」：聊天里的世界频道 Value 也是 1，不能覆盖寒光斩
        assert_eq!(cold.len(), 2);
        let cold_sword = cold.get(1).expect("寒光斩");
        assert_eq!(cold_sword.cold_time_ms, 0);
        assert_eq!(cold_sword.public_cd_ms, 800);
        let shatter = cold.get(2).expect("破碎诀");
        assert_eq!(shatter.cold_time_ms, 6000);
        assert_eq!(shatter.public_cd_ms, 500);
    }

    #[test]
    fn 接到技能上之后填充技能只认零冷却() {
        let mut table = table();
        table.attach_cold_time(&cold_table());
        // 破碎诀 6 秒冷却，不能当复读技能
        let (skill, level) = table.filler_level(1, 10, 1000).expect("应有填充技能");
        assert_eq!(skill.name, "寒光斩");
        assert!(level.is_filler());
        assert!((level.casts_per_second() - 1.25).abs() < 1e-9);
        // 破碎诀是 6 秒 CD；幻师（3 号职业）列表里只有破碎诀，所以没有可复读技能
        let (shatter, _) = table.best_level(3, 10, 0).expect("应有技能");
        assert_eq!(shatter.name, "破碎诀");
        assert!(table.filler_level(3, 10, 0).is_none());
    }

    #[test]
    fn 低伤冷却技能不会拉低_dps() {
        let mut with_all = table();
        with_all.attach_cold_time(&cold_table());
        let with_cd = with_all.combat_dps(1, 10, 1000, 500, 0);
        // 只给寒光斩接冷却（破碎诀按「无数据」当填充），DPS 必然更低（破碎诀是 0.6 倍系数）
        let mut only_filler = table();
        let cold = ColdTimeTable {
            entries: vec![(1, ColdTimeEntry { cold_time_ms: 0, public_cd_ms: 800 })],
        };
        only_filler.attach_cold_time(&cold);
        let without_cd = only_filler.combat_dps(1, 10, 1000, 500, 0);
        // 破碎诀单次伤害低于寒光斩，按规则被跳过，所以两者应完全相等
        assert!((with_cd - without_cd).abs() < 1e-9);
    }

    #[test]
    fn 冷却未接时按填充处理() {
        let table = table();
        // 没接 ColdTime 时 cold_time_ms = -1，仍可当填充技能
        let (skill, level) = table.filler_level(1, 1, 100).expect("应有技能");
        assert_eq!(skill.name, "寒光斩");
        assert_eq!(level.cold_time_ms, -1);
    }
    #[test]
    fn 空表也不报错() {
        let empty = SkillTable::default();
        assert!(empty.is_empty());
        assert!(empty.best_level(1, 120, 5000).is_none());
    }

    #[test]
    fn 解析技能扩展属性() {
        let script = r#"
Object 疾风斩 = 7
{
	MaxLevel = 1
	NeedServerAnswer = 1
	Object 疾风斩1级 = 7001
	{
		Base_StudyNeedLevel = 1
		Base_DamType = 1
		Base_MinDam = 100
		Base_MaxDam = 120
		Base_HaveStatus = 1
		Base_StatusID = 7
		Base_StatusLV = 1
		Base_IgnoreDefend = 50
		Base_NotJudgeHedge = 1
		Ex_SpCoeffient = 210
		Base_Width = 7
		Base_AttackNum = 3
		Base_TimeSpace = 1000
		Base_TimeCtrl = 3000
		Base_TimeTile = 60
		Ex_SpDistance = 12
		Ex_ChangeShapStatusID = 77
		Ex_FillHP = 3000
		Ex_FillMp = 1800
	}
}
Object 分身斩 = 92
{
	MaxLevel = 1
	AttackType = 5
	BeFly = 1
	Object 分身斩1级 = 92001
	{
		Base_StudyNeedLevel = 99
		Base_DamType = 1
		Base_MinDam = 518
		Base_MaxDam = 701
		Base_AttackNum = 3
		Base_TimeSpace = 1000
		Base_TimeCtrl = 3000
	}
}
"#;
        let table = SkillTable::from_script(&parse(script).expect("扩展样例应能解析"));
        let dash = table.skill(7).expect("疾风斩");
        assert!(dash.need_server_answer);
        assert!(!dash.be_fly);
        assert_eq!(dash.attack_type, 0);
        let lv = &dash.levels[0];
        assert_eq!(lv.have_status, 1);
        assert_eq!(lv.ignore_defend, 50);
        assert!(lv.not_judge_hedge);
        assert_eq!(lv.sp_coeffient, 210);
        assert_eq!(lv.width, 7);
        assert_eq!(lv.attack_num, 3);
        assert_eq!(lv.time_space, 1000);
        assert_eq!(lv.time_ctrl, 3000);
        assert_eq!(lv.time_tile, 60);
        assert_eq!(lv.sp_distance, 12);
        assert_eq!(lv.change_shape_status_id, 77);
        assert_eq!(lv.fill_hp, 3000);
        assert_eq!(lv.fill_mp, 1800);

        let clone = table.skill(92).expect("分身斩");
        assert_eq!(clone.attack_type, 5);
        assert!(clone.be_fly);
        assert!(!clone.need_server_answer);
        assert_eq!(clone.levels[0].attack_num, 3);
    }
}

