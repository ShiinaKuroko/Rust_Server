//! 属性计算：原厂 `CActor::RecalculateProp` 的 Rust 版。
//!
//! 逐条对照 `SrcServer/ThingServer/Actor.cpp:1412-1796`，统一形态
//! `(基准_B + 附加_Add) * (1000 + 千分比_Per_Add) / 1000`。
//!
//! 四处原厂例外（不是简化）：攻速那步没有 `/1000`（:1548）、四系防御是加法叠全防（:1567）、
//! 暴击等级纯加不乘千分比（:1606）、暴击率 = 等级*1000/`Daed_Fix` + 基准 + 附加（:1632）。
//!
//! 伤害加深/减免、反击、格挡六个值由装备与状态直接写，公式不平移（:1696-1721）。
//! 客户端只认约 40 个 selector，攻防暴击这些只用于服务端结算，不下发。

use crate::base_prop::ActorBaseProp;

/// 千分比基数。
const PER_BASE: i32 = 1000;

/// 攻速换算分子：原厂 nCommA_Time = 1000000000 / nCommATemp（Actor.cpp:1550）。
const COMM_A_TIME_NUMERATOR: i32 = 1_000_000_000;

/// 移动速度下限（Common/DHardGlobal.h:60）。
pub const MOVE_SPEED_MIN: i32 = 100;
/// 移动速度上限（Common/DHardGlobal.h:61）。
pub const MOVE_SPEED_MAX: i32 = 1000;
/// 攻击耗时下限（Common/DHardGlobal.h:64）。
pub const COMMA_TIME_MIN: i32 = 400;
/// 移速换算除数：原厂 pPartMove->SetMoveTick(SPEED_DIVIDEND / nMoveSpeed)（DHardGlobal.h:62）。
pub const SPEED_DIVIDEND: i32 = 100_000;

/// 附加层：装备 / 状态 / buff 注入的 Add 与千分比。
///
/// 字段与 ActorProp 一一对应，只是多了 _per 后缀的千分比。
/// 本轮全部为 0（装备属性列还没解析），但结构先摆好——接装备时只改这里，不动公式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PropBonus {
    pub hp_max: i32,
    pub hp_max_per: i32,
    pub mp_max: i32,
    pub mp_max_per: i32,
    pub hunger_max: i32,
    pub hunger_max_per: i32,

    pub close_a: i32,
    pub close_a_per: i32,
    pub powder_a: i32,
    pub powder_a_per: i32,
    pub magic_a: i32,
    pub magic_a_per: i32,
    pub builder_a: i32,
    pub builder_a_per: i32,

    pub comm_a: i32,
    pub comm_a_per: i32,

    pub all_d: i32,
    pub all_d_per: i32,
    pub close_d: i32,
    pub close_d_per: i32,
    pub powder_d: i32,
    pub powder_d_per: i32,
    pub magic_d: i32,
    pub magic_d_per: i32,
    pub builder_d: i32,
    pub builder_d_per: i32,

    pub close_dead_l: i32,
    pub powder_dead_l: i32,
    pub magic_dead_l: i32,
    pub builder_dead_l: i32,
    pub close_dead: i32,
    pub powder_dead: i32,
    pub magic_dead: i32,
    pub builder_dead: i32,
    pub dead_def: i32,
    pub dead_hurt: i32,

    pub hit: i32,
    pub hit_per: i32,
    pub miss: i32,
    pub miss_per: i32,

    pub move_speed: i32,
    pub move_speed_per: i32,

    /// 伤害加深（攻击方），外部直写。
    pub hurt_add: i32,
    /// 被伤害减少（防御方），外部直写。
    pub hurt_reduce: i32,
    /// 附加反击率，外部直写。
    pub ag_add: i32,
    /// 附加反击伤害率，外部直写。
    pub ag_hurt_add: i32,
    /// 附加格挡率，外部直写。
    pub block_add: i32,
    /// 附加格挡点数，外部直写。
    pub block_p_add: i32,
}

/// 一个角色的全部派生属性（服务端权威值）。
///
/// 对应原厂 `m_ActorProp`，只留参与公式或被结算用到的字段。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorProp {
    /// 1..=85，recalculate 用来看基表。
    pub level: i32,

    pub hp_cur: i32,
    pub hp_max: i32,
    pub mp_cur: i32,
    pub mp_max: i32,
    pub hunger: i32,
    pub hunger_max: i32,

    /// 100..=1000，服务端内部用。
    pub move_speed: i32,
    /// 下发值 = `move_speed ^ (0xffff & DBID)`（Actor.cpp:1482）。
    pub move_speed_new: i32,
    /// 0 跑 / 1 走 / 2 坐（selector 39）。
    pub walk_style: i32,

    pub close_a: i32,
    pub powder_a: i32,
    pub magic_a: i32,
    pub builder_a: i32,
    pub comm_a_b: i32,
    /// 普通攻击耗时（毫秒）。
    pub comm_a_time: i32,

    pub all_d: i32,
    pub close_d: i32,
    pub powder_d: i32,
    pub magic_d: i32,
    pub builder_d: i32,

    pub close_dead_l: i32,
    pub powder_dead_l: i32,
    pub magic_dead_l: i32,
    pub builder_dead_l: i32,
    /// 暴击率，千分比。
    pub close_dead: i32,
    pub powder_dead: i32,
    pub magic_dead: i32,
    pub builder_dead: i32,

    pub dead_def: i32,
    pub dead_hurt: i32,

    pub hit: i32,
    pub miss: i32,

    /// 伤害加深 / 减免 / 反击 / 格挡：外部直写，公式不平移（Actor.cpp:1696-1721）。
    pub hurt_add: i32,
    pub hurt_reduce: i32,
    pub ag_add: i32,
    pub ag_hurt_add: i32,
    pub block_add: i32,
    pub block_p_add: i32,

}


/// 通用公式族：当前值 = (基准 + 附加) * (1000 + 千分比) / 1000。
///
/// 中间用 i64 是为了避免 (基准 + 附加) * 千分比 在 i32 上溢出；
/// 原厂是 int 运算，但实际数据量级远达不到溢出点，两种实现结果一致。
fn scaled(base: i32, add: i32, per_add: i32) -> i32 {
    let value = (base as i64 + add as i64) * (PER_BASE as i64 + per_add as i64) / PER_BASE as i64;
    value.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

fn limit_zero(value: i32) -> i32 {
    value.max(0)
}

impl ActorProp {
    /// 按等级建一个空属性（当前值全 0，需要调用 recalculate 填满）。
    pub fn new(level: i32) -> Self {
        Self {
            level,
            ..Self::default()
        }
    }

    /// 从基表和附加层重算全部派生属性。
    ///
    /// actor_db_id 用于生成下发用的移动速度（原厂 XOR 混淆），传 0 表示不混淆。
    ///
    /// 【不会重置当前值】：hp_cur / mp_cur / hunger 保持原样，只在超出新上限时截断
    /// —— 重算属性不应该顺带回血。第一次重算前当前值是 0，调用方要么先设 hp_cur，
    /// 要么用 reset_current 明确回满。
    pub fn recalculate(&mut self, base: &ActorBaseProp, bonus: &PropBonus, actor_db_id: i32) {
        self.level = base.level;

        // 移动速度
        self.move_speed = scaled(base.speed_b, bonus.move_speed, bonus.move_speed_per);
        self.move_speed = self.move_speed.clamp(MOVE_SPEED_MIN, MOVE_SPEED_MAX);
        self.move_speed_new = self.move_speed ^ (0x0000_ffff & actor_db_id);

        // 生命 / 魔法 / 饥饿上限
        self.hp_max = scaled(base.hp_max_b, bonus.hp_max, bonus.hp_max_per).max(1);
        self.mp_max = scaled(base.mp_max_b, bonus.mp_max, bonus.mp_max_per).max(1);
        self.hunger_max = scaled(base.hunger_max_b, bonus.hunger_max, bonus.hunger_max_per).max(1);

        // 当前值不许超过上限（原厂 Actor.cpp:1506-1508 是同样的 LIMIT_MAX）
        self.hp_cur = self.hp_cur.min(self.hp_max);
        self.mp_cur = self.mp_cur.min(self.mp_max);
        self.hunger = self.hunger.min(self.hunger_max);

        // 四系攻击
        self.close_a = limit_zero(scaled(base.close_a_b, bonus.close_a, bonus.close_a_per));
        self.powder_a = limit_zero(scaled(base.powder_a_b, bonus.powder_a, bonus.powder_a_per));
        self.magic_a = limit_zero(scaled(base.magic_a_b, bonus.magic_a, bonus.magic_a_per));
        self.builder_a = limit_zero(scaled(
            base.builder_a_b,
            bonus.builder_a,
            bonus.builder_a_per,
        ));

        // 攻击耗时：基准攻速为 0 时取基表的 nASpeed_B（原厂 Actor.cpp:1541-1544）
        if self.comm_a_b == 0 {
            self.comm_a_b = base.a_speed_b;
        }
        let comm_a_temp = (self.comm_a_b as i64 + bonus.comm_a as i64)
            * (PER_BASE as i64 + bonus.comm_a_per as i64);
        let comm_a_temp = if comm_a_temp <= 0 { 1 } else { comm_a_temp };
        let comm_a_time = (COMM_A_TIME_NUMERATOR as i64 / comm_a_temp).clamp(0, i32::MAX as i64);
        self.comm_a_time = (comm_a_time as i32).max(COMMA_TIME_MIN);

        // 全防先算，四系防御 = 全防 + 各自基准（原厂 Actor.cpp:1555-1598）
        self.all_d = limit_zero(scaled(base.all_d_b, bonus.all_d, bonus.all_d_per));
        self.close_d = limit_zero(
            self.all_d + scaled(base.close_d_b, bonus.close_d, bonus.close_d_per),
        );
        self.powder_d = limit_zero(
            self.all_d + scaled(base.powder_d_b, bonus.powder_d, bonus.powder_d_per),
        );
        self.magic_d = limit_zero(
            self.all_d + scaled(base.magic_d_b, bonus.magic_d, bonus.magic_d_per),
        );
        self.builder_d = limit_zero(
            self.all_d + scaled(base.builder_d_b, bonus.builder_d, bonus.builder_d_per),
        );

        // 暴击等级：纯加法，不乘千分比（原厂 Actor.cpp:1603-1626）
        self.close_dead_l = base.close_dead_l_b + bonus.close_dead_l;
        self.powder_dead_l = base.powder_dead_l_b + bonus.powder_dead_l;
        self.magic_dead_l = base.magic_dead_l_b + bonus.magic_dead_l;
        self.builder_dead_l = base.builder_dead_l_b + bonus.builder_dead_l;

        // 暴击率：暴击等级 * 1000 / 暴击修正 + 基准暴击率 + 附加暴击率（原厂 Actor.cpp:1600-1663）
        let dead_fix = if base.daed_fix == 0 { 1 } else { base.daed_fix };
        self.close_dead = limit_zero(
            self.close_dead_l * PER_BASE / dead_fix + base.close_dead_b + bonus.close_dead,
        );
        self.powder_dead = limit_zero(
            self.powder_dead_l * PER_BASE / dead_fix + base.powder_dead_b + bonus.powder_dead,
        );
        self.magic_dead = limit_zero(
            self.magic_dead_l * PER_BASE / dead_fix + base.magic_dead_b + bonus.magic_dead,
        );
        self.builder_dead = limit_zero(
            self.builder_dead_l * PER_BASE / dead_fix + base.builder_dead_b + bonus.builder_dead,
        );

        // 抗暴击 / 暴击伤害加成（原厂 Actor.cpp:1665-1679）
        self.dead_def = limit_zero(base.dead_def_b + bonus.dead_def);
        self.dead_hurt = limit_zero(base.dead_add_b + bonus.dead_hurt);

        // 命中 / 闪避（原厂 Actor.cpp:1681-1694）
        self.hit = limit_zero(scaled(base.hit_b, bonus.hit, bonus.hit_per));
        self.miss = limit_zero(scaled(base.miss_b, bonus.miss, bonus.miss_per));

        // 外部直写（原厂 Actor.cpp:1696-1721 只做同步，不计算）
        self.hurt_add = bonus.hurt_add;
        self.hurt_reduce = bonus.hurt_reduce;
        self.ag_add = bonus.ag_add;
        self.ag_hurt_add = bonus.ag_hurt_add;
        self.block_add = bonus.block_add;
        self.block_p_add = bonus.block_p_add;
    }

    /// 把当前血蓝饥饿拉满（新建角色 / 复活）。
    pub fn reset_current(&mut self) {
        self.hp_cur = self.hp_max;
        self.mp_cur = self.mp_max;
        self.hunger = self.hunger_max;
    }

    pub fn is_dead(&self) -> bool {
        self.hp_cur <= 0
    }

    /// 扣血并返回实际扣掉的值（不会变成负数）。
    pub fn take_damage(&mut self, amount: i32) -> i32 {
        let amount = amount.max(0);
        let actual = amount.min(self.hp_cur.max(0));
        self.hp_cur -= actual;
        actual
    }

    /// 回血并返回实际回复量（不会超上限）。
    pub fn heal(&mut self, amount: i32) -> i32 {
        let amount = amount.max(0);
        let actual = amount.min((self.hp_max - self.hp_cur).max(0));
        self.hp_cur += actual;
        actual
    }

    /// 每个 tick 的移动步长（原厂 pPartMove->SetMoveTick(SPEED_DIVIDEND / nMoveSpeed)）。
    pub fn move_tick(&self) -> i32 {
        SPEED_DIVIDEND / self.move_speed.clamp(MOVE_SPEED_MIN, MOVE_SPEED_MAX)
    }
}


impl PropBonus {
    /// 把五维换算结果折成一份附加属性。
    ///
    /// 五维只影响这几个字段，其余保持 0；调用方再叠加装备 / 状态 / 神魔带来的附加。
    /// 这样「五维 -> 二级属性」只在 [`crate::five_attr`] 里定义一次。
    pub fn from_five_attr(five: &crate::five_attr::FiveAttr) -> Self {
        let bonus = five.derive();
        // 五维在 V1 里用浮点算面板（见 crate::panel）；这里折算成整数属性层，
        // 供老的原厂重算链路使用。暴击在 V1 是「率」不是「等级」，所以 close_dead_l 保持 0。
        PropBonus {
            close_a: bonus.close_a.round() as i32,
            magic_a: bonus.magic_a.round() as i32,
            hp_max: bonus.hp_max.round() as i32,
            mp_max: bonus.mp_max.round() as i32,
            close_d: bonus.close_d.round() as i32,
            magic_d: bonus.magic_d.round() as i32,
            ..PropBonus::default()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_attr_bonus_folds_into_prop_bonus() {
        let five = crate::five_attr::FiveAttr {
            strength: 15,
            constitution: 12,
            dexterity: 8,
            wisdom: 5,
            spirit: 2,
        };
        let bonus = PropBonus::from_five_attr(&five);
        assert_eq!(bonus.close_a, 8);       // 15 x 0.5 = 7.5 -> 8
        assert_eq!(bonus.magic_a, 3);       // 5 x 0.5 = 2.5 -> 3
        assert_eq!(bonus.hp_max, 150);      // 15 x 2 + 12 x 10
        assert_eq!(bonus.mp_max, 24);       // 2 x 12
        assert_eq!(bonus.close_d, 6);       // 12 x 0.5
        assert_eq!(bonus.magic_d, 8);       // 2 x 3.8 = 7.6 -> 8
        assert_eq!(bonus.close_dead_l, 0);  // 暴击在 V1 是率，不是等级
        assert_eq!(bonus.powder_a, 0);
    }

    fn base(level: i32) -> ActorBaseProp {
        ActorBaseProp {
            level,
            hp_max_b: 533,
            mp_max_b: 205,
            hunger_max_b: 900,
            close_a_b: 10,
            powder_a_b: 10,
            magic_a_b: 0,
            close_d_b: 7,
            powder_d_b: 7,
            magic_d_b: 8,
            hit_b: 1000,
            miss_b: 1000,
            speed_b: 400,
            a_speed_b: 1000,
            daed_fix: 1000,
            ..ActorBaseProp::default()
        }
    }

    #[test]
    fn empty_bonus_matches_the_base_row() {
        let mut prop = ActorProp::new(1);
        prop.recalculate(&base(1), &PropBonus::default(), 0);
        assert_eq!(prop.hp_max, 533);
        assert_eq!(prop.mp_max, 205);
        assert_eq!(prop.hunger_max, 900);
        assert_eq!(prop.close_a, 10);
        assert_eq!(prop.close_d, 7, "全防 0 时四系防御保持基准");
        assert_eq!(prop.hit, 1000);
        assert_eq!(prop.move_speed, 400);
    }

    #[test]
    fn thousandth_bonus_is_applied() {
        let mut prop = ActorProp::new(1);
        let bonus = PropBonus {
            hp_max: 100,
            hp_max_per: 500,
            ..PropBonus::default()
        };
        prop.recalculate(&base(1), &bonus, 0);
        // (533 + 100) * 1500 / 1000 = 949（整数除法向下截断）
        assert_eq!(prop.hp_max, 949);
    }

    #[test]
    fn all_defence_is_added_to_each_element() {
        let mut prop = ActorProp::new(1);
        let bonus = PropBonus {
            all_d: 30,
            ..PropBonus::default()
        };
        prop.recalculate(&base(1), &bonus, 0);
        assert_eq!(prop.all_d, 30);
        assert_eq!(prop.close_d, 30 + 7);
        assert_eq!(prop.magic_d, 30 + 8);
    }

    #[test]
    fn critical_level_converts_to_rate_by_fix() {
        let mut prop = ActorProp::new(1);
        let bonus = PropBonus {
            close_dead_l: 50,
            ..PropBonus::default()
        };
        prop.recalculate(&base(1), &bonus, 0);
        assert_eq!(prop.close_dead_l, 50);
        assert_eq!(prop.close_dead, 50, "fix=1000 时 1 点暴击等级 = 1 千分比");
    }

    #[test]
    fn attack_time_is_the_inverse_of_speed() {
        let mut prop = ActorProp::new(1);
        prop.recalculate(&base(1), &PropBonus::default(), 0);
        // 1000000000 / (1000 * 1000) = 1000ms
        assert_eq!(prop.comm_a_time, 1000);

        let fast = PropBonus {
            comm_a_per: 250,
            ..PropBonus::default()
        };
        prop.recalculate(&base(1), &fast, 0);
        // 1000000000 / (1000 * 1250) = 800ms
        assert_eq!(prop.comm_a_time, 800);
    }

    #[test]
    fn move_speed_is_clamped_and_xored_for_the_client() {
        let mut prop = ActorProp::new(1);
        prop.recalculate(&base(1), &PropBonus::default(), 0x1234);
        assert_eq!(prop.move_speed, 400);
        assert_eq!(prop.move_speed_new, 400 ^ 0x1234);
    }

    #[test]
    fn narrow_hp_cap_truncates_current_hp() {
        let mut prop = ActorProp::new(1);
        let bonus = PropBonus {
            hp_max: 1000,
            ..PropBonus::default()
        };
        prop.recalculate(&base(1), &bonus, 0);
        assert_eq!(prop.hp_max, 1533);
        prop.hp_cur = 1500;
        prop.recalculate(&base(1), &PropBonus::default(), 0);
        assert_eq!(prop.hp_max, 533);
        assert_eq!(prop.hp_cur, 533, "上限变小要截断当前值");
    }

    #[test]
    fn damage_and_heal_do_not_overflow_the_bounds() {
        let mut prop = ActorProp::new(1);
        prop.recalculate(&base(1), &PropBonus::default(), 0);
        prop.reset_current();
        assert_eq!(prop.take_damage(9999), 533);
        assert!(prop.is_dead());
        assert_eq!(prop.heal(9999), 533);
        assert_eq!(prop.heal(10), 0, "满血时回复量是 0");
    }

    #[test]
    fn move_tick_divides_speed_into_step() {
        let mut prop = ActorProp::new(1);
        prop.recalculate(&base(1), &PropBonus::default(), 0);
        assert_eq!(prop.move_tick(), SPEED_DIVIDEND / 400);
    }

    #[test]
    fn zero_attack_speed_falls_back_to_base_row() {
        let mut prop = ActorProp::new(1);
        let mut row = base(1);
        row.a_speed_b = 1200;
        prop.recalculate(&row, &PropBonus::default(), 0);
        assert_eq!(prop.comm_a_b, 1200, "comm_a_b 为 0 时取基表 nASpeed_B");
        assert_eq!(prop.comm_a_time, 1_000_000_000 / (1200 * 1000));
    }
}
