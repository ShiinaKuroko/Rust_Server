//! 药品回血（`docs/HX2/数值体系-V1.md` 第 6 节，数据来自 `Medicament.cse` 解密文本）。
//!
//! 两类：
//! - **持续治疗**：每秒回血，持续 10 秒；
//! - **瞬间回血**：一次回满固定值，冷却 25 秒。
//!
//! 数值是原厂表里的固定值，不随等级或五维变化。

/// 持续治疗时长（秒）。
pub const HOT_DURATION: f64 = 10.0;
/// 瞬间回血冷却（秒）。
pub const BURST_COOLDOWN: f64 = 25.0;

/// 一档药品（使用等级 + 数值）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PotionTier {
    /// 使用等级下限。
    pub level: u32,
    /// 每秒回血（持续）或一次回血（瞬间）。
    pub value: f64,
}

/// 持续治疗（生命）。
pub const HOT_HP: &[PotionTier] = &[
    PotionTier { level: 0, value: 40.0 },
    PotionTier { level: 19, value: 86.0 },
    PotionTier { level: 39, value: 156.0 },
    PotionTier { level: 59, value: 242.0 },
    PotionTier { level: 79, value: 356.0 },
    PotionTier { level: 99, value: 506.0 },
];

/// 瞬间回血（生命）。
pub const BURST_HP: &[PotionTier] = &[
    PotionTier { level: 0, value: 600.0 },
    PotionTier { level: 19, value: 1_300.0 },
    PotionTier { level: 39, value: 2_400.0 },
    PotionTier { level: 59, value: 3_800.0 },
    PotionTier { level: 79, value: 5_400.0 },
];

/// 持续治疗（法术值）。
pub const HOT_MP: &[PotionTier] = &[
    PotionTier { level: 0, value: 40.0 },
    PotionTier { level: 19, value: 86.0 },
    PotionTier { level: 39, value: 156.0 },
    PotionTier { level: 59, value: 242.0 },
    PotionTier { level: 79, value: 356.0 },
];

/// 瞬间回血（法术值）。
pub const BURST_MP: &[PotionTier] = &[
    PotionTier { level: 0, value: 400.0 },
    PotionTier { level: 19, value: 900.0 },
    PotionTier { level: 39, value: 1_700.0 },
    PotionTier { level: 59, value: 2_700.0 },
    PotionTier { level: 79, value: 3_900.0 },
];

fn pick(table: &[PotionTier], level: u32) -> f64 {
    let mut value = 0.0;
    for tier in table {
        if level >= tier.level {
            value = tier.value;
        }
    }
    value
}

/// 该等级能用的持续治疗药，每秒回多少血。
pub fn hot_hp(level: u32) -> f64 {
    pick(HOT_HP, level)
}

/// 该等级能用的瞬间回血药，一次回多少。
pub fn burst_hp(level: u32) -> f64 {
    pick(BURST_HP, level)
}

/// 该等级能用的持续治疗药，每秒回多少法术值。
pub fn hot_mp(level: u32) -> f64 {
    pick(HOT_MP, level)
}

/// 该等级能用的瞬间回血药，一次回多少法术值。
pub fn burst_mp(level: u32) -> f64 {
    pick(BURST_MP, level)
}

/// 持续治疗 + 瞬间治疗摊平后的每秒回血。
pub fn regen_per_second(level: u32) -> f64 {
    hot_hp(level) + burst_hp(level) / BURST_COOLDOWN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 一档续命丹每秒四十() {
        assert_eq!(hot_hp(0), 40.0);
        assert_eq!(hot_hp(18), 40.0);
    }

    #[test]
    fn 十九级换成小还丹() {
        assert_eq!(hot_hp(19), 86.0);
        assert_eq!(burst_hp(19), 1_300.0);
    }

    #[test]
    fn 满级龙涎续命丹每秒五百零六() {
        assert_eq!(hot_hp(120), 506.0);
        assert_eq!(burst_hp(120), 5_400.0);
    }

    #[test]
    fn 摊平回血等于持续加瞬间摊到每秒() {
        let expect = 506.0 + 5_400.0 / 25.0;
        assert!((regen_per_second(120) - expect).abs() < 1e-9);
    }
}
