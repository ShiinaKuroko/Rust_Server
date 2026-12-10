//! 生效中的状态实例与结算规则（药品 / 卷轴 / 烟花都走这里）。
//!
//! 数据链见 `task_plan`：物品「作用id」→ 作用表 `reactstate` → 状态表 `(组, 等级)`
//! → 效果表 `TypeID`/`Params`。这个模块只做最后一跳：**把效果表的数值翻译成
//! 「加多少血、每秒加几次」**，不碰网络、不碰数据库。
//!
//! 客户端那边（`SrcClient/StatusClient/StatusControl.cpp:217-238` `OnAdd`）只建一个
//! 本地状态对象画图标，**不回血也不结算**。所以血蓝必须服务端推 —— 这是
//! 「客户端能看到的服务端就必须算」的直接后果。

use hx2_config::effect::EffectTable;
use hx2_config::status::{StatusGroup, StatusLevel};

/// 「每秒回复生命」类效果的 `TypeID`。
pub const TYPE_HP_RESTORE: i32 = 34;
/// 「每秒回复法力」类效果的 `TypeID`。
pub const TYPE_MP_RESTORE: i32 = 35;

/// 「物理攻击 +N」类效果（物攻药水，TypeID 6）。
pub const TYPE_ATTACK_ADD: i32 = 6;
/// 「法术攻击 +N」类效果（TypeID 16）。
pub const TYPE_MAGIC_ATTACK_ADD: i32 = 16;
/// 「物理防御 +N」类效果（TypeID 24）。
pub const TYPE_PHYSICAL_DEFENSE_ADD: i32 = 24;
/// 「法术防御 +N」类效果（TypeID 26）。
pub const TYPE_MAGIC_DEFENSE_ADD: i32 = 26;
/// 「生命上限 +N」类效果（TypeID 42）。
pub const TYPE_HP_MAX_ADD: i32 = 42;

/// 持续回复的结算间隔（毫秒）。
///
/// 效果表 `Params = 40,1000` 的第二个数就是这个间隔，但 `EffectEntry::params` 只留了
/// 第一个数。真表里 3450~3455 / 3530~3535 全是 1000，所以这里写死；将来真出现别的
/// 间隔，再把 `Params` 拆成列表（`prop_i32_list` 已经能读）。
pub const PULSE_INTERVAL_MS: u32 = 1000;

/// 限时加成剩余跌到这个值时提醒一次（用户 2026-11-28 定的规则：5 分钟）。
pub const LOW_TIME_WARN_MS: u64 = 5 * 60 * 1000;

/// 临时加减益：直接加到面板上的五个字段。
///
/// 数据来源是效果表的 TypeID 6 / 16 / 24 / 26 / 42（见 `docs/HX2/技能效果体系.md`），
/// 对应状态表 804~808 五组攻防药水，时长 1800 秒。客户端拿到状态 ID 只画图标，
/// 面板数值必须服务端加成后再下发 —— 与回血是同一个「客户端能看到的服务端就得算」。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusBonuses {
    pub attack: i32,
    pub magic_attack: i32,
    pub physical_defense: i32,
    pub magic_defense: i32,
    pub hp_max: i32,
}

impl StatusBonuses {
    /// 一条加成都没有（纯回复类状态）。
    pub fn is_empty(&self) -> bool {
        self.attack == 0
            && self.magic_attack == 0
            && self.physical_defense == 0
            && self.magic_defense == 0
            && self.hp_max == 0
    }

    /// 把一组生效中的状态加成汇总。
    pub fn sum_of(list: &[ActiveStatus]) -> Self {
        let mut total = Self::default();
        for status in list {
            total.add(status.bonuses);
        }
        total
    }

    /// 叠加另一条。
    pub fn add(&mut self, other: Self) {
        self.attack = self.attack.saturating_add(other.attack);
        self.magic_attack = self.magic_attack.saturating_add(other.magic_attack);
        self.physical_defense = self.physical_defense.saturating_add(other.physical_defense);
        self.magic_defense = self.magic_defense.saturating_add(other.magic_defense);
        self.hp_max = self.hp_max.saturating_add(other.hp_max);
    }
}

/// 一个状态级结算出来的效果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusImpact {
    /// 喝下立刻加的血（瞬补药）。
    pub hp_instant: i32,
    /// 喝下立刻加的法力。
    pub mp_instant: i32,
    /// 每个结算间隔加的血（持续药）。
    pub hp_per_pulse: i32,
    /// 每个结算间隔加的法力。
    pub mp_per_pulse: i32,
    /// 临时加减益（攻防药水）。
    pub bonuses: StatusBonuses,
}

impl StatusImpact {
    /// 是不是瞬时效果（没有持续结算）。
    pub fn is_instant(&self) -> bool {
        self.hp_per_pulse == 0 && self.mp_per_pulse == 0
    }

    /// 这次结算要加多少血。
    pub fn hp_of_pulse(&self) -> i32 {
        self.hp_per_pulse
    }

    /// 要不要挂成「生效中的状态」。
    ///
    /// 瞬时回血药不挂（Time = 25，喝完就结算完）；攻防药水虽然不结算一次血，
    /// 但限时 1800 秒且要下发图标，必须挂。
    pub fn needs_status(&self) -> bool {
        !self.is_instant() || !self.bonuses.is_empty()
    }
}

/// 效果表里有一类我们还没实现的属性（比如临时加攻防），这个状态先不挂。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedEffect {
    pub effect_id: i32,
    pub type_id: i32,
}

/// 把一个「状态组 + 等级」翻译成血蓝增减。
///
/// 只认 `TypeID` 34（生命回复）与 35（法力回复）；碰到别的类型返回
/// `UnsupportedEffect`，调用方据此跳过整条作用（**不能只加一半**，否则玩家会看到
/// 「图标亮了但面板没变」）。
///
/// 瞬时还是持续由 `Time` 决定：`Time < PULSE_INTERVAL_MS` 是瞬时药（真表里是 25），
/// 否则按每秒一次持续 `Time / 1000` 次。这个判据的直接证据是 801 组 `Time = 25`
/// 配 `Des = 瞬间回复600点生命值`，800 组 `Time = 10000` 配 `Des = 每秒回复40点生命值`。
pub fn status_impact(
    level: &StatusLevel,
    effects: &EffectTable,
) -> Result<StatusImpact, UnsupportedEffect> {
    let mut hp = 0i32;
    let mut mp = 0i32;
    let mut bonuses = StatusBonuses::default();
    for effect_id in &level.effects {
        let Some(entry) = effects.get(*effect_id) else {
            return Err(UnsupportedEffect {
                effect_id: *effect_id,
                type_id: -1,
            });
        };
        match entry.type_id {
            TYPE_HP_RESTORE => hp = hp.saturating_add(entry.params),
            TYPE_MP_RESTORE => mp = mp.saturating_add(entry.params),
            TYPE_ATTACK_ADD => bonuses.attack = bonuses.attack.saturating_add(entry.params),
            TYPE_MAGIC_ATTACK_ADD => {
                bonuses.magic_attack = bonuses.magic_attack.saturating_add(entry.params)
            }
            TYPE_PHYSICAL_DEFENSE_ADD => {
                bonuses.physical_defense = bonuses.physical_defense.saturating_add(entry.params)
            }
            TYPE_MAGIC_DEFENSE_ADD => {
                bonuses.magic_defense = bonuses.magic_defense.saturating_add(entry.params)
            }
            TYPE_HP_MAX_ADD => bonuses.hp_max = bonuses.hp_max.saturating_add(entry.params),
            other => {
                return Err(UnsupportedEffect {
                    effect_id: entry.effect_id,
                    type_id: other,
                })
            }
        }
    }
    if level.time_ms < PULSE_INTERVAL_MS as i32 {
        Ok(StatusImpact {
            hp_instant: hp,
            mp_instant: mp,
            hp_per_pulse: 0,
            mp_per_pulse: 0,
            bonuses,
        })
    } else {
        Ok(StatusImpact {
            hp_instant: 0,
            mp_instant: 0,
            hp_per_pulse: hp,
            mp_per_pulse: mp,
            bonuses,
        })
    }
}

/// 一个正在生效的状态。
///
/// 同一 `status_id` 再次挂上时**刷新时间**而不是叠加（原厂 `StatusControl` 按
/// 主ID + 等级匹配已有对象，计数归零才移除），具体见 `refresh_from`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveStatus {
    /// 下发 ID = 组ID × 1000 + 等级（`StatusServer/StatusControl.cpp:891`）。
    pub status_id: i32,
    pub group_id: i32,
    pub level: i32,
    /// 组名，只用于日志。
    pub name: String,
    /// 到期时刻（毫秒，单调时钟）。
    pub expires_at_ms: u64,
    /// 下次持续结算时刻。瞬时状态不会用到。
    pub next_pulse_ms: u64,
    /// 每个间隔加的血。
    pub hp_per_pulse: i32,
    /// 每个间隔加的法力。
    pub mp_per_pulse: i32,
    /// 这条状态给面板加多少攻防 / 血上限。
    pub bonuses: StatusBonuses,
    /// 客户端有没有这个状态的图标（没发的就不用发移除包）。
    pub sent_to_client: bool,
    /// 「剩余 5 分钟」那条提示发过没有。
    ///
    /// 不加这个标记的话，每 64ms 一拍、最后 5 分钟会重复提示近五千次。
    pub low_time_warned: bool,
}

impl ActiveStatus {
    /// 按「组 + 等级 + 结算结果」造一个实例。`now_ms` 是单调时钟毫秒。
    pub fn new(
        group: &StatusGroup,
        level: &StatusLevel,
        impact: StatusImpact,
        now_ms: u64,
        sent_to_client: bool,
    ) -> Self {
        let lifetime = if level.time_ms > 0 {
            level.time_ms as u64
        } else {
            // Time = -1 是永久。用 u32 上限当「足够久」，反正下线就清空。
            u32::MAX as u64 * 1000
        };
        Self {
            status_id: group.id * 1000 + level.level,
            group_id: group.id,
            level: level.level,
            name: group.name.clone(),
            expires_at_ms: now_ms.saturating_add(lifetime),
            next_pulse_ms: now_ms.saturating_add(PULSE_INTERVAL_MS as u64),
            hp_per_pulse: impact.hp_per_pulse,
            mp_per_pulse: impact.mp_per_pulse,
            bonuses: impact.bonuses,
            sent_to_client,
            low_time_warned: false,
        }
    }

    /// 到点该结算了吗。
    pub fn should_pulse(&self, now_ms: u64) -> bool {
        (self.hp_per_pulse > 0 || self.mp_per_pulse > 0) && now_ms >= self.next_pulse_ms
    }

    /// 结算过一口，把下次时刻推后一拍。
    pub fn mark_pulsed(&mut self) {
        self.next_pulse_ms = self.next_pulse_ms.saturating_add(PULSE_INTERVAL_MS as u64);
    }

    /// 到期了。
    pub fn is_expired(&self, now_ms: u64) -> bool {
        now_ms >= self.expires_at_ms
    }

    /// 剩余时长（毫秒），下发状态包用。
    pub fn remaining_ms(&self, now_ms: u64) -> i32 {
        let left = self.expires_at_ms.saturating_sub(now_ms);
        i32::try_from(left).unwrap_or(i32::MAX)
    }

    /// 这一拍刚好跌破 5 分钟就返回 true，之后一律 false。
    ///
    /// 只看「剩余 <= 阈值」会在之后每一拍都成立，所以用标记兜住；永久状态
    /// （`Time = -1`）的剩余恒为 `i32::MAX`，永远不会触发。
    pub fn take_low_time_warning(&mut self, now_ms: u64) -> bool {
        if self.low_time_warned || self.remaining_ms(now_ms) > LOW_TIME_WARN_MS as i32 {
            return false;
        }
        self.low_time_warned = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_config::res as config_res;

    const EFFECT_SAMPLE: &str = r#"
Object 生命恢复 = 34
{
	TypeID = 34
	Object 每秒回复生命 = 1
	{
		Des =  每秒回复40点生命值
		ID = 3450
		Params = 40
	}
	Object 瞬间回复生命 = 2
	{
		Des =  瞬间回复600点生命值
		ID = 3470
		Params = 600
	}
}

Object 法力恢复 = 35
{
	TypeID = 35
	Object 每秒回复法力 = 1
	{
		Des =  每秒回复40点法术值
		ID = 3530
		Params = 40
	}
}

Object 临时物理攻击 = 306
{
	TypeID = 6
	Object 攻击 = 1
	{
		Des =  物理攻击力增加10点
		ID = 30620
		Params = 10
	}
}

Object 移速 = 52
{
	TypeID = 52
	Object 跑速 = 1
	{
		Des =  跑步速度60%
		ID = 5201
		Params = 60
	}
}"#;

    const STATUS_SAMPLE: &str = r#"
Object 生命持续回复 = 2
{
	ID = 800
	LightEffect = 44
	PicID = 6087
	Object 持续生命药水1 = 3
	{
		Des    =  每秒回复40点生命值
		Effect = 3450
		Time   = 10000
	}
}

Object 生命瞬间回复 = 5
{
	ID = 801
	LightEffect = -1
	PicID = 0
	Object 瞬间生命药水1 = 6
	{
		Des    =  瞬间回复600点生命值
		Effect = 3470
		Time   = 25
	}
}

Object 攻防药水 = 7
{
	ID = 804
	LightEffect = -1
	PicID = 6088
	Object 物攻药水1 = 8
	{
		Des    =  物理攻击力增加10点
		Effect = 30620
		Time   = 1800000
	}
}"#;

    fn tables() -> (hx2_config::StatusTable, EffectTable) {
        let effects_root = config_res::parse(EFFECT_SAMPLE).expect("效果样本");
        let status_root = config_res::parse(STATUS_SAMPLE).expect("状态样本");
        (
            hx2_config::StatusTable::from_res(&status_root),
            EffectTable::from_res(&effects_root),
        )
    }

    #[test]
    fn sustained_potion_becomes_per_pulse() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(800, 1).expect("800 第 1 级");
        let impact = status_impact(level, &effects).expect("3450 是回复类");
        assert!(!impact.is_instant());
        assert_eq!(impact.hp_per_pulse, 40);
        assert_eq!(impact.mp_per_pulse, 0);
        assert_eq!(impact.hp_instant, 0);

        let active = ActiveStatus::new(group, level, impact, 1_000, true);
        assert_eq!(active.status_id, 800_001, "组ID × 1000 + 等级");
        assert_eq!(active.expires_at_ms, 11_000, "10 秒后到期");
        assert_eq!(active.next_pulse_ms, 2_000, "喝下 1 秒后结第一口");
        assert!(active.should_pulse(2_000));
        assert!(!active.should_pulse(1_999));
    }

    #[test]
    fn ten_seconds_of_sustained_potion_adds_ten_pulses() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(800, 1).expect("800 第 1 级");
        let impact = status_impact(level, &effects).expect("回复类");
        let mut active = ActiveStatus::new(group, level, impact, 0, true);
        let mut total = 0;
        // 世界 tick 的顺序必须是「先结算、后判到期」：第 10 口正好落在到期那一刻。
        for now in 0..=12_000u64 {
            if active.should_pulse(now) {
                total += active.hp_per_pulse;
                active.mark_pulsed();
            }
            if active.is_expired(now) {
                break;
            }
        }
        assert_eq!(total, 400, "每秒 40 点 × 10 秒 = 400");
    }

    #[test]
    fn instant_potion_becomes_a_single_shot() {
        let (statuses, effects) = tables();
        let (_, level) = statuses.level_of(801, 1).expect("801 第 1 级");
        let impact = status_impact(level, &effects).expect("3470 是回复类");
        assert!(impact.is_instant());
        assert_eq!(impact.hp_instant, 600);
    }

    #[test]
    fn same_group_sums_multiple_effect_ids() {
        // 玉泉琼浆 = Effect 3475,3551（同时回血回蓝）。用样本里的 3450 + 3530 拼一条。
        let root = config_res::parse(STATUS_SAMPLE).expect("状态样本");
        let mut table = hx2_config::StatusTable::from_res(&root);
        let _ = &mut table;
        // 直接构造一个双效果等级来验证求和逻辑。
        let level = StatusLevel {
            level: 1,
            time_ms: 1000,
            effects: vec![3450, 3530],
            description: String::new(),
        };
        let (_, effects) = tables();
        let impact = status_impact(&level, &effects).expect("两个都是回复类");
        assert_eq!(impact.hp_per_pulse, 40);
        assert_eq!(impact.mp_per_pulse, 40);
    }

    #[test]
    fn potion_bonus_lands_on_the_panel_fields() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(804, 1).expect("804 第 1 级");
        let impact = status_impact(level, &effects).expect("TypeID 6 是临时加攻");
        assert_eq!(impact.bonuses.attack, 10);
        assert_eq!(impact.hp_per_pulse, 0, "攻防药水不结算血量");
        assert!(impact.needs_status(), "限时加减益要挂成状态：下发图标 + 到期扣回");
        let active = ActiveStatus::new(group, level, impact, 0, true);
        assert_eq!(
            StatusBonuses::sum_of(std::slice::from_ref(&active)).attack,
            10,
        );
    }

    #[test]
    fn unsupported_effect_type_is_rejected() {
        // TypeID 52 是「跑步速度 60%」，属于移速系统，不在这一版的状态加成里。
        // 碰不认识的效果要整条放弃，不能只加一半。
        let level = StatusLevel {
            level: 1,
            time_ms: 1_800_000,
            effects: vec![5201],
            description: String::new(),
        };
        let (_, effects) = tables();
        let error = status_impact(&level, &effects).expect_err("移速不在加成范围");
        assert_eq!(error.type_id, 52);
        assert_eq!(error.effect_id, 5201);
    }

    #[test]
    fn refresh_keeps_the_same_status_id() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(800, 1).expect("800 第 1 级");
        let impact = status_impact(level, &effects).expect("回复类");
        let first = ActiveStatus::new(group, level, impact, 0, true);
        let second = ActiveStatus::new(group, level, impact, 5_000, true);
        assert_eq!(first.status_id, second.status_id);
        assert_eq!(second.expires_at_ms, 15_000, "重复喝药刷新到期时间");
    }

    #[test]
    fn low_time_warning_fires_once_when_five_minutes_left() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(804, 1).expect("804 第 1 级");
        let impact = status_impact(level, &effects).expect("TypeID 6 是临时加攻");
        // 804 第 1 级 Time = 1800000（30 分钟）。
        let mut active = ActiveStatus::new(group, level, impact, 0, true);
        assert_eq!(active.remaining_ms(0), 1_800_000);

        // 还剩 6 分钟：不该提示。
        assert!(!active.take_low_time_warning(1_440_000));
        assert!(!active.low_time_warned);

        // 还剩 5 分钟整：提示一次。
        assert!(active.take_low_time_warning(1_500_000));
        assert!(active.low_time_warned);

        // 之后的每一拍都不能重复提示，否则 5 分钟里会刷几千条。
        assert!(!active.take_low_time_warning(1_500_064));
        assert!(!active.take_low_time_warning(1_700_000));
    }

    #[test]
    fn permanent_status_never_warns() {
        // Time = -1 是永久（原厂 StatusControl.cpp 用这个值），剩余恒为 i32::MAX。
        let level = StatusLevel {
            level: 1,
            time_ms: -1,
            effects: vec![],
            description: String::new(),
        };
        let group = StatusGroup {
            id: 810,
            name: "永久".to_string(),
            pic_id: 0,
            light_effect: 0,
            levels: vec![level.clone()],
        };
        let impact = StatusImpact::default();
        let mut active = ActiveStatus::new(&group, &level, impact, 0, false);
        // 进程跑一小时（3,600,000ms）也远远没到「永久」的剩余量，不能报预警。
        assert!(!active.take_low_time_warning(3_600_000));
        assert!(!active.low_time_warned);
    }
}
