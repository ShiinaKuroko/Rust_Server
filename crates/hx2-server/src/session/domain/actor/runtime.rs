//! 在线角色的运行时状态：当前血量 / 当前法力 / 技能冷却。
//!
//! 为什么单独一份而不是塞进 `hx2_actor::ActorData`：那份是**存档记录**（49 列契约，
//! 与 `SActorUpdate_Set` 对齐），而血量法力冷却都是「下线即失效」的瞬时量，
//! 落库只会给 SQLite 添压力。所以在线状态放内存，存盘节拍里只把该留的写回去。
//!
//! 进图时按面板满血满蓝（见 `session::select_actor`），施法扣法力、设冷却、回血都走这里。

use std::collections::HashMap;

/// 一个在线角色的可变状态。
#[derive(Debug, Clone)]
pub struct ActorRuntime {
    pub hp: i32,
    pub mp: i32,
    pub hp_max: i32,
    pub mp_max: i32,
    /// 技能 ID → 下次可用时刻（毫秒，单调时钟）。
    cooldowns: HashMap<i32, u64>,
    /// 瞬回类药品的共享冷却：所有瞬间回血药共用这一条。
    ///
    /// 用户 2026-11-28 拍板「25 秒冷却是共享的」—— 按瓶独立的话，五种红药轮着喝
    /// 就等于没有冷却。持续回复药不吃这条，它们靠挂上的 BUFF 剩余时间判 5 秒窗口。
    instant_hp_ready_at_ms: u64,
    /// 同上，瞬回蓝药那一条（红蓝各算一套）。
    instant_mp_ready_at_ms: u64,
    /// 当前读条/蓄气序列号，用于移动或重新施法时使旧定时任务失效。
    prep_seq: u64,
    /// 是否正在蓄气等待 `0x1008`。
    preparing: bool,
}

impl ActorRuntime {
    /// 进图：满血满蓝。
    pub fn new(hp_max: i32, mp_max: i32) -> Self {
        let hp_max = hp_max.max(1);
        let mp_max = mp_max.max(0);
        Self {
            hp: hp_max,
            mp: mp_max,
            hp_max,
            mp_max,
            cooldowns: HashMap::new(),
            instant_hp_ready_at_ms: 0,
            instant_mp_ready_at_ms: 0,
            prep_seq: 0,
            preparing: false,
        }
    }

    /// 进图：保留存档当前血蓝，同时记录真实面板上限（避免上限成长后被旧存档钳死）。
    pub fn with_current(hp: i32, hp_max: i32, mp: i32, mp_max: i32) -> Self {
        let hp_max = hp_max.max(1);
        let mp_max = mp_max.max(0);
        Self {
            hp: hp.clamp(0, hp_max),
            mp: mp.clamp(0, mp_max),
            hp_max,
            mp_max,
            cooldowns: HashMap::new(),
            instant_hp_ready_at_ms: 0,
            instant_mp_ready_at_ms: 0,
            prep_seq: 0,
            preparing: false,
        }
    }

    /// 面板上限变了（升级 / 换装）：同步上限，当前值夹到新上限内。
    pub fn sync_caps(&mut self, hp_max: i32, mp_max: i32) {
        let hp_max = hp_max.max(1);
        let mp_max = mp_max.max(0);
        if hp_max != self.hp_max {
            self.hp_max = hp_max;
            self.hp = self.hp.min(hp_max).max(0);
        }
        if mp_max != self.mp_max {
            self.mp_max = mp_max;
            self.mp = self.mp.min(mp_max).max(0);
        }
    }

    /// 法力够不够付这一次施法。
    pub fn has_mana(&self, cost: i32) -> bool {
        cost <= 0 || self.mp >= cost
    }

    /// 开始一次读条/蓄气，返回唯一序列号。
    pub fn begin_prepare(&mut self) -> u64 {
        self.prep_seq = self.prep_seq.wrapping_add(1);
        self.preparing = true;
        self.prep_seq
    }

    /// 取消当前读条/蓄气（移动、释放或重新起手时调用）。
    pub fn cancel_prepare(&mut self) {
        if self.preparing {
            self.prep_seq = self.prep_seq.wrapping_add(1);
            self.preparing = false;
        }
    }

    /// 完成指定序列号的读条；已被取消或被新读条覆盖时返回 false。
    pub fn finish_prepare(&mut self, seq: u64) -> bool {
        if self.preparing && self.prep_seq == seq {
            self.preparing = false;
            true
        } else {
            false
        }
    }

    /// 扣法力；不够返回 false 且不扣。
    pub fn pay_mana(&mut self, cost: i32) -> bool {
        if cost <= 0 {
            return true;
        }
        if self.mp < cost {
            return false;
        }
        self.mp -= cost;
        true
    }

    /// 回血，返回实际回复量（不超上限）。
    pub fn heal(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let before = self.hp;
        self.hp = (self.hp.saturating_add(amount)).min(self.hp_max);
        self.hp - before
    }

    /// 扣血，返回实际扣除量。
    pub fn take_damage(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let before = self.hp;
        self.hp = (self.hp.saturating_sub(amount)).max(0);
        before - self.hp
    }

    /// 这个技能什么时候能再放（毫秒时间戳）。
    pub fn ready_at(&self, skill_id: i32) -> u64 {
        self.cooldowns.get(&skill_id).copied().unwrap_or(0)
    }

    /// 还要等多久（毫秒），0 表示现在就能放。
    pub fn cooldown_remaining(&self, skill_id: i32, now_ms: u64) -> u64 {
        self.ready_at(skill_id).saturating_sub(now_ms)
    }

    /// 记一次施法：设冷却。`cooldown_ms <= 0` 表示无冷却（填充技能）。
    pub fn mark_cast(&mut self, skill_id: i32, now_ms: u64, cooldown_ms: i32) {
        if cooldown_ms <= 0 {
            return;
        }
        let ready = now_ms.saturating_add(cooldown_ms as u64);
        let slot = self.cooldowns.entry(skill_id).or_insert(0);
        if ready > *slot {
            *slot = ready;
        }
    }

    /// 血空了没有。战斗结算目前直接比 hp，等状态域接管死亡判定再用它。
    #[allow(dead_code)]
    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }

    /// 瞬回药能不能喝。双补药要两条冷却都到期。
    pub fn instant_potion_ready(&self, hp: bool, mp: bool, now_ms: u64) -> bool {
        (!hp || self.instant_hp_ready_at_ms <= now_ms)
            && (!mp || self.instant_mp_ready_at_ms <= now_ms)
    }

    /// 喝下瞬回药后记共享冷却。已有一条更晚的就保留更晚的。
    pub fn mark_instant_potion(&mut self, hp: bool, mp: bool, now_ms: u64, cooldown_ms: u64) {
        if cooldown_ms == 0 {
            return;
        }
        let ready = now_ms.saturating_add(cooldown_ms);
        if hp && ready > self.instant_hp_ready_at_ms {
            self.instant_hp_ready_at_ms = ready;
        }
        if mp && ready > self.instant_mp_ready_at_ms {
            self.instant_mp_ready_at_ms = ready;
        }
    }
}

/// 进程内单调毫秒。
///
/// 冷却只关心「距离上次放了多久」，用单调时钟即可，不受系统改时间影响。
/// 全进程一个基准，第一次调用时记下。
pub fn now_ms() -> u64 {
    use std::sync::OnceLock;
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// 简易随机源（xorshift64）。
///
/// 不引 `rand`：整个服务端只需要「伤害上下限随机」和「暴击判定」两处，
/// 一个 8 行实现就够，且种子可注入让测试完全可复现。
#[derive(Debug, Clone)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// 闭区间 `[low, high]`。`high < low` 时返回 `low`。
    pub fn range(&mut self, low: i32, high: i32) -> i32 {
        if high <= low {
            return low;
        }
        let span = (high - low) as u32 + 1;
        low + (self.next_u32() % span) as i32
    }

    /// `0..bound` 的整数。
    pub fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            0
        } else {
            self.next_u32() % bound
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 进图满血满蓝() {
        let runtime = ActorRuntime::new(533, 205);
        assert_eq!(runtime.hp, 533);
        assert_eq!(runtime.mp, 205);
    }

    #[test]
    fn 法力不够就不扣() {
        let mut runtime = ActorRuntime::new(533, 10);
        assert!(!runtime.pay_mana(37));
        assert_eq!(runtime.mp, 10);
        assert!(runtime.pay_mana(10));
        assert_eq!(runtime.mp, 0);
    }

    #[test]
    fn 回血不超上限() {
        let mut runtime = ActorRuntime::new(533, 205);
        runtime.take_damage(100);
        assert_eq!(runtime.heal(50), 50);
        assert_eq!(runtime.heal(9999), 50);
        assert_eq!(runtime.hp, 533);
    }

    #[test]
    fn 冷却按时间戳记账() {
        let mut runtime = ActorRuntime::new(100, 100);
        assert_eq!(runtime.cooldown_remaining(20, 1000), 0);
        runtime.mark_cast(20, 1000, 6000);
        assert_eq!(runtime.cooldown_remaining(20, 3000), 4000);
        assert_eq!(runtime.cooldown_remaining(20, 7000), 0);
    }

    #[test]
    fn 无冷却技能不记冷却() {
        let mut runtime = ActorRuntime::new(100, 100);
        runtime.mark_cast(1, 1000, 0);
        assert_eq!(runtime.cooldown_remaining(1, 1000), 0);
    }

    #[test]
    fn 瞬回冷却红蓝各算一套且共享() {
        let mut runtime = ActorRuntime::new(533, 205);
        assert!(runtime.instant_potion_ready(true, false, 0));

        runtime.mark_instant_potion(true, false, 1_000, 25_000);
        // 红药冷却中：换另一瓶红药也拦住（共享）。
        assert!(!runtime.instant_potion_ready(true, false, 10_000));
        // 蓝药没喝过，不受影响。
        assert!(runtime.instant_potion_ready(false, true, 10_000));
        // 26 秒后就解锁了。
        assert!(runtime.instant_potion_ready(true, false, 26_001));

        runtime.mark_instant_potion(true, false, 30_000, 25_000);
        assert!(!runtime.instant_potion_ready(true, false, 40_000));
        assert!(runtime.instant_potion_ready(true, false, 55_001));
    }

    #[test]
    fn 双补药要两条冷却都到期() {
        let mut runtime = ActorRuntime::new(533, 205);
        runtime.mark_instant_potion(true, false, 0, 25_000);
        assert!(!runtime.instant_potion_ready(true, true, 1_000), "红药冷却中，双补也不行");
        runtime.mark_instant_potion(false, true, 2_000, 25_000);
        assert!(!runtime.instant_potion_ready(true, true, 26_001), "血解锁了但蓝还锁着");
        assert!(runtime.instant_potion_ready(true, true, 27_001));
    }

    #[test]
    fn 随机落在闭区间内() {
        let mut dice = Dice::new(42);
        for _ in 0..1000 {
            let value = dice.range(7, 10);
            assert!((7..=10).contains(&value), "越界: {value}");
        }
    }

    #[test]
    fn 同种子可复现() {
        let mut a = Dice::new(7);
        let mut b = Dice::new(7);
        for _ in 0..10 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn 保留存档当前值但不压低面板上限() {
        let runtime = ActorRuntime::with_current(32_149, 32_149, 1_069, 4_488);
        assert_eq!(runtime.mp, 1_069);
        assert_eq!(runtime.mp_max, 4_488);
        assert_eq!(runtime.hp, 32_149);
        assert_eq!(runtime.hp_max, 32_149);
    }

    #[test]
    fn 读条序列号支持取消与防旧包覆盖() {
        let mut runtime = ActorRuntime::new(100, 100);
        let first = runtime.begin_prepare();
        runtime.cancel_prepare();
        assert!(!runtime.finish_prepare(first));

        let second = runtime.begin_prepare();
        let third = runtime.begin_prepare();
        assert!(!runtime.finish_prepare(second));
        assert!(runtime.finish_prepare(third));
        assert!(!runtime.finish_prepare(third));
    }
}
