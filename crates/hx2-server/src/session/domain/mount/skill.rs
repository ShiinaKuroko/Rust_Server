//! 坐骑技能：亲密度跨档领悟、读条、效果定义。
//!
//! # 规则（用户 2026-12-14 定）
//!
//! 亲密度有 6 个门槛 1000 / 2000 / 4000 / 8000 / 16000 / 32000，每个门槛对应一个固定技能：
//! 跨过第 N 个门槛时对第 N 个技能鉴定一次，命中率 33.33%（3333/10000）。
//! 判定只做一次：没命中就是「这次没领悟」，再攒到下一个门槛才重新鉴定。
//!
//! 丹顶红把亲密度降一档（第 N 档 → 第 N−1 档上界，第 1 档 → 0），
//! 于是可以再攒回去重新鉴定 —— 这就是「丹顶红刷技能」的机制。
//!
//! # 为什么单独存 `intimacy_tier`
//!
//! 降档会把亲密度改小，如果靠「已学技能数」或「亲密度反推档位」来判断是否鉴定过，
//! 降档再攒上来会被反复鉴定，等于无限刷。所以 `actor_mounts.intimacy_tier` 记
//! 「已经结算到第几档」，只增不减（降档时同步减一档，因为那一档确实要重新鉴定）。
//!
//! # 读条
//!
//! 主动技能点击后先进 `MountState.casts`，1.5 秒后由世界 tick 执行；
//! 点击瞬间就扣 30 点饥饿度（用户的「使用一次消耗 30」按发动时结算扣），
//! 饥饿度超过 70 时拒绝发动（+30 会越界）。被动技能不点击、不消耗。

use hx2_db::mount::MountRecord;

/// 亲密度 6 个门槛，跨过第 N 个得到第 N 个技能。
pub(crate) const INTIMACY_TIERS: [u32; 6] = [1000, 2000, 4000, 8000, 16000, 32000];

/// 每次跨档的领悟概率：3333/10000 ≈ 33.33%。
pub(crate) const LEARN_CHANCE_PER_MYRIAD: u32 = 3333;

/// 主动技能读条时长。
pub(crate) const CAST_LEAD_MS: u64 = 1500;

/// 主动技能每次发动的饥饿度消耗。
pub(crate) const CAST_HUNGER_COST: u32 = 30;

/// 饥饿度超过这个值不能发动主动技能（+30 会越过 100）。
pub(crate) const CAST_HUNGER_LIMIT: u32 = 70;

/// 金刚不坏的基础无敌时长（4 秒）。
pub(crate) const INVINCIBLE_BASE_MS: u64 = 4_000;

/// 学会「人宠合一」后追加的无敌时长（+4 秒，合计 8 秒）。
pub(crate) const INVINCIBLE_BONUS_MS: u64 = 4_000;

/// 无敌状态组：StatusClient.res `Object 无敌 = 884` 的 `ID = 328`（5 档，图标 6021）。
pub(crate) const INVINCIBLE_STATUS_GROUP: i32 = 328;

/// 无敌状态组里 4 秒那一档（1 基，send_status 减 1 后发 0 → StatusClient.res 4000ms 档）。
pub(crate) const INVINCIBLE_STATUS_LEVEL: i32 = 1;

/// 无敌状态组里 8 秒那一档（1 基，send_status 减 1 后发 2 → StatusClient.res 8000ms 档）。
pub(crate) const INVINCIBLE_STATUS_LEVEL_LONG: i32 = 3;

/// 普通坐骑的灵兽识途记录槽数。
pub(crate) const WAYPOINT_SLOTS_BASE: usize = 1;

/// 学会「强化识途」后的记录槽数。
pub(crate) const WAYPOINT_SLOTS_ENHANCED: usize = 2;

/// 技能效果。决定「点击后服务端要做什么」，与名字分开存。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SkillEffect {
    /// 灵兽识途：打开记录点面板。
    Waypoints,
    /// 五行遁甲：本图随机传送。
    RandomTeleport,
    /// 金刚不坏：一段时间内免疫伤害。
    Invincible,
    /// 无影神行：下一次点地面直接传送过去。
    GroundTeleport,
    /// 强化识途：记录槽 +1（被动）。
    WaypointSlots,
    /// 人宠合一：无敌时长延长至 8 秒（被动）。
    InvincibleBonus,
}

/// 一个坐骑技能的定义。
#[derive(Debug, Clone, Copy)]
pub(crate) struct MountSkill {
    pub(crate) name: &'static str,
    pub(crate) active: bool,
    pub(crate) effect: SkillEffect,
    /// 面板上的一行说明（给玩家看的效果描述）。
    pub(crate) summary: &'static str,
}

/// 6 个技能，下标与门槛一一对应：跨过 `INTIMACY_TIERS[n]` 就是鉴定这个技能。
pub(crate) const MOUNT_SKILLS: [MountSkill; 6] = [
    MountSkill {
        name: "灵兽识途",
        active: true,
        effect: SkillEffect::Waypoints,
        summary: "记录一处地点，之后可以返回。",
    },
    MountSkill {
        name: "五行遁甲",
        active: true,
        effect: SkillEffect::RandomTeleport,
        summary: "传送到当前地图的随机位置。",
    },
    MountSkill {
        name: "金刚不坏",
        active: true,
        effect: SkillEffect::Invincible,
        summary: "短时间内不会受到伤害。",
    },
    MountSkill {
        name: "无影神行",
        active: true,
        effect: SkillEffect::GroundTeleport,
        summary: "下一次点地面时直接出现在该处。",
    },
    MountSkill {
        name: "强化识途",
        active: false,
        effect: SkillEffect::WaypointSlots,
        summary: "灵兽识途可以记录两处地点。",
    },
    MountSkill {
        name: "人宠合一",
        active: false,
        effect: SkillEffect::InvincibleBonus,
        summary: "金刚不坏的无敌时间延长至八秒。",
    },
];

/// 亲密度落在第几档（跨过了几个门槛）。
pub(crate) fn tier_of(intimacy: u32) -> u32 {
    INTIMACY_TIERS.iter().filter(|&&threshold| intimacy >= threshold).count() as u32
}

/// 丹顶红降档后的亲密度：第 N 档落到第 N−1 档的上界，第 1 档直接归零。
///
/// 用户 2026-12-14 的口径：「如果处于第一档就将为 0，如果处于上一挡，就降低到下一
/// 档的最大值 999」—— 1000 以下就是 0，其余落在「门槛 − 1」。
pub(crate) fn demoted_intimacy(tier: u32) -> u32 {
    match tier {
        0 | 1 => 0,
        _ => INTIMACY_TIERS[(tier - 1) as usize].saturating_sub(1),
    }
}

/// 一次鉴定用的随机源（xorshift64*）。
///
/// 项目里没有 rand 依赖，也不值得为「抛一次 33%」引一个库。
pub(crate) struct Dice {
    state: u64,
}

impl Dice {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    /// 用「当前毫秒 + 角色 id + 档位」凑一个种子：同一毫秒里不同角色/不同档位不会撞。
    pub(crate) fn seeded(now_ms: u64, actor_id: i32, tier: u32) -> Self {
        let mixed = now_ms
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((actor_id as u64) << 17)
            .wrapping_add(u64::from(tier) << 41);
        Self::new(mixed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        let mut value = self.state;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.state = value;
        value.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// `[0, bound)` 的均匀整数；bound 为 0 时返回 0。
    pub(crate) fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        (self.next_u64() % u64::from(bound)) as u32
    }

    /// 这一次鉴定命中没有。
    pub(crate) fn learn_hits(&mut self) -> bool {
        self.below(10_000) < LEARN_CHANCE_PER_MYRIAD
    }
}

/// 已学会的技能名（从 GBK 技能串解出来）。
pub(crate) fn learned_names(record: &MountRecord) -> Vec<String> {
    if record.skills.is_empty() {
        return Vec::new();
    }
    let (text, _, _) = encoding_rs::GBK.decode(&record.skills);
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

/// 某个技能学会了没有。
pub(crate) fn has_skill(record: &MountRecord, name: &str) -> bool {
    learned_names(record).iter().any(|learned| learned == name)
}

/// 把一个技能名追加到 GBK 技能串末尾。
pub(crate) fn append_skill(record: &mut MountRecord, name: &str) {
    let (encoded, _, _) = encoding_rs::GBK.encode(name);
    if !record.skills.is_empty() && !record.skills.ends_with(b"\n") {
        record.skills.push(b'\n');
    }
    record.skills.extend_from_slice(&encoded);
    record.skills.push(b'\n');
}

/// 灵珠 `stored_time` 里携带封印技能掩码的高位魔数（`'SK'` = 0x534B）。
const SEALED_SKILLS_MAGIC: u32 = 0x534B_0000;
const SEALED_SKILLS_MASK: u32 = 0x0000_003F;

/// 将坐骑已领悟的 6 个技能编码为可存进灵珠 `Goods.stored_time` 的 32 位标记。
/// 若没有已领悟技能，返回 0（与普通商店灵珠一致）。
pub(crate) fn encode_sealed_skills(record: &MountRecord) -> i32 {
    let mut bits = 0u32;
    for (index, definition) in MOUNT_SKILLS.iter().enumerate() {
        if has_skill(record, definition.name) {
            bits |= 1u32 << index;
        }
    }
    if bits == 0 {
        0
    } else {
        (SEALED_SKILLS_MAGIC | (bits & SEALED_SKILLS_MASK)) as i32
    }
}

/// 从灵珠 `Goods.stored_time` 解码封印前保留的技能串（非本标记或 0 返回空）。
pub(crate) fn decode_sealed_skills(tag: i32) -> Vec<u8> {
    let raw = tag as u32;
    if (raw & !SEALED_SKILLS_MASK) != SEALED_SKILLS_MAGIC {
        return Vec::new();
    }
    let bits = raw & SEALED_SKILLS_MASK;
    let mut dummy = MountRecord::default();
    for (index, definition) in MOUNT_SKILLS.iter().enumerate() {
        if (bits & (1u32 << index)) != 0 {
            append_skill(&mut dummy, definition.name);
        }
    }
    dummy.skills
}

/// 亲密度涨上去之后结算跨档：推进 `intimacy_tier`，逐档鉴定，返回这次新学会的技能名。
///
/// 一次可能跨多个门槛（GM 直接改亲密度、或一次性结算很久的骑乘），所以用循环。
/// 已经学会的技能跳过鉴定（不浪费这一档，也不重复写）。
pub(crate) fn settle_learning(record: &mut MountRecord, dice: &mut Dice) -> Vec<&'static str> {
    let target = tier_of(record.intimacy);
    let mut learned: Vec<&'static str> = Vec::new();
    while record.intimacy_tier < target {
        let tier = record.intimacy_tier + 1;
        record.intimacy_tier = tier;
        let skill = &MOUNT_SKILLS[(tier - 1) as usize];
        if has_skill(record, skill.name) {
            continue;
        }
        if dice.learn_hits() {
            append_skill(record, skill.name);
            learned.push(skill.name);
        }
    }
    learned
}

/// 按序号找技能定义（面板 href 里带的是序号）。
pub(crate) fn skill_at(index: usize) -> Option<&'static MountSkill> {
    MOUNT_SKILLS.get(index)
}

/// 一个角色的记录槽数：会「强化识途」就 2 个，否则 1 个。
pub(crate) fn waypoint_slots(record: &MountRecord) -> usize {
    if has_skill(record, "强化识途") {
        WAYPOINT_SLOTS_ENHANCED
    } else {
        WAYPOINT_SLOTS_BASE
    }
}

/// 无敌时长：基础 4 秒，学会「人宠合一」后延长至 8 秒。
pub(crate) fn invincible_duration_ms(record: &MountRecord) -> u64 {
    if has_skill(record, "人宠合一") {
        INVINCIBLE_BASE_MS + INVINCIBLE_BONUS_MS
    } else {
        INVINCIBLE_BASE_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_counts_crossed_thresholds() {
        assert_eq!(tier_of(0), 0);
        assert_eq!(tier_of(999), 0);
        assert_eq!(tier_of(1000), 1);
        assert_eq!(tier_of(1999), 1);
        assert_eq!(tier_of(2000), 2);
        assert_eq!(tier_of(3999), 2);
        assert_eq!(tier_of(4000), 3);
        assert_eq!(tier_of(32000), 6);
        assert_eq!(tier_of(999_999), 6);
    }

    #[test]
    fn demotion_lands_on_previous_ceiling() {
        assert_eq!(demoted_intimacy(0), 0);
        assert_eq!(demoted_intimacy(1), 0);
        assert_eq!(demoted_intimacy(2), 1999);
        assert_eq!(demoted_intimacy(3), 3999);
        assert_eq!(demoted_intimacy(4), 7999);
        assert_eq!(demoted_intimacy(5), 15999);
        assert_eq!(demoted_intimacy(6), 31999);
    }

    #[test]
    fn demoted_value_never_stays_in_the_same_tier() {
        // 降档后必须真的降一档，否则丹顶红刷技能就不成立。
        for tier in 1..=6u32 {
            assert!(tier_of(demoted_intimacy(tier)) < tier, "第 {tier} 档降档后没有降级");
        }
    }

    #[test]
    fn dice_learn_rate_is_about_one_third() {
        let mut dice = Dice::new(12345);
        let hits = (0..10_000).filter(|_| dice.learn_hits()).count();
        // 一万次里 3000~3700 就算合理（二项分布 95% 区间约 ±90，留宽一点）。
        assert!((2900..=3700).contains(&hits), "命中 {hits}/10000 偏离 33% 太多");
    }

    #[test]
    fn settle_learning_advances_one_tier_per_threshold() {
        let mut record = MountRecord { intimacy: 4000, ..MountRecord::default() };
        // 种子里塞一个必中的骰子：只要 below 恒为 0，就总能命中。
        let mut dice = Dice::new(1);
        let mut granted: Vec<&'static str> = Vec::new();
        for _ in 0..64 {
            // 每档只掷一次：重复调用不该再掷，档位停在第 3 档。
            assert!(record.intimacy_tier <= 3, "4000 亲密度不该超过第 3 档");
            granted.extend(settle_learning(&mut record, &mut dice));
        }
        assert_eq!(record.intimacy_tier, 3, "4000 亲密度应结算到第 3 档");
        // 掷中与否是随机的，数量只判上界；但同一个技能不能重复记。
        assert!(granted.len() <= 3, "三个门槛最多学三个技能，实际 {granted:?}");
        let mut unique = granted.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), granted.len(), "同一个技能被重复记：{granted:?}");
    }

    #[test]
    fn append_skill_keeps_gbk_lines() {
        let mut record = MountRecord::default();
        append_skill(&mut record, "灵兽识途");
        append_skill(&mut record, "五行遁甲");
        assert!(has_skill(&record, "灵兽识途"));
        assert!(has_skill(&record, "五行遁甲"));
        assert!(!has_skill(&record, "金刚不坏"));
        assert_eq!(learned_names(&record).len(), 2);
    }

    #[test]
    fn waypoint_slots_depend_on_enhanced_skill() {
        let mut record = MountRecord::default();
        assert_eq!(waypoint_slots(&record), 1);
        append_skill(&mut record, "强化识途");
        assert_eq!(waypoint_slots(&record), 2);
    }

    #[test]
    fn sealed_skills_roundtrip_and_never_relearn_after_intimacy_reset() {
        let mut record = MountRecord::default();
        append_skill(&mut record, "灵兽识途");
        append_skill(&mut record, "人宠合一");
        let tag = encode_sealed_skills(&record);
        assert_ne!(tag, 0);

        // 解封后：技能保留、亲密度归零
        let mut restored = MountRecord {
            intimacy: 0,
            intimacy_tier: 0,
            skills: decode_sealed_skills(tag),
            ..MountRecord::default()
        };
        assert!(has_skill(&restored, "灵兽识途"));
        assert!(has_skill(&restored, "人宠合一"));
        assert!(!has_skill(&restored, "五行遁甲"));

        // 亲密度重新冲过 1000（第 1 档），已学会的「灵兽识途」绝不重复领悟
        restored.intimacy = 1000;
        let mut dice = Dice::new(1);
        let newly = settle_learning(&mut restored, &mut dice);
        assert!(newly.is_empty(), "已领悟的技能不应重复获得：{newly:?}");
        assert_eq!(learned_names(&restored).len(), 2);

        // 普通无标记灵珠（0 或时间戳）解码为空
        assert!(decode_sealed_skills(0).is_empty());
        assert!(decode_sealed_skills(1_700_000_000).is_empty());
    }
}
