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
/// 「物理攻击 +%」类效果（TypeID 9，如磐石形态 -10%）。
pub const TYPE_ATTACK_PCT: i32 = 9;
/// 「物理致命一击概率 +%」类效果（TypeID 10，如暴烈狂魔）。
pub const TYPE_CRIT_RATE_PCT: i32 = 10;
/// 「法术致命一击概率 +%」类效果（TypeID 11，如暴烈狂魔）。
pub const TYPE_MAGIC_CRIT_RATE_PCT: i32 = 11;
/// 「法术攻击 +N」类效果（TypeID 16）。
pub const TYPE_MAGIC_ATTACK_ADD: i32 = 16;
/// 「法术攻击 +%」类效果（TypeID 17）。
pub const TYPE_MAGIC_ATTACK_PCT: i32 = 17;
/// 「物理防御 +N」类效果（TypeID 24）。
pub const TYPE_PHYSICAL_DEFENSE_ADD: i32 = 24;
/// 「物理防御 +%」类效果（TypeID 25，如磐石形态 +20%、幻化形态 +40%）。
pub const TYPE_PHYSICAL_DEFENSE_PCT: i32 = 25;
/// 「法术防御 +N」类效果（TypeID 26）。
pub const TYPE_MAGIC_DEFENSE_ADD: i32 = 26;
/// 「法术防御 +%」类效果（TypeID 27，如磐石形态 +20%）。
pub const TYPE_MAGIC_DEFENSE_PCT: i32 = 27;
/// 「反弹伤害 +N」类效果（TypeID 31，如暗巫偿还）。
pub const TYPE_DAMAGE_REFLECT: i32 = 31;
/// 「生命上限 +N」类效果（TypeID 42）。
pub const TYPE_HP_MAX_ADD: i32 = 42;
/// 「生命上限 +%」类效果（TypeID 43）。
pub const TYPE_HP_MAX_PCT: i32 = 43;
/// 「吸伤转法力消耗」类效果（TypeID 46，如灵符御敌）。
pub const TYPE_MANA_SHIELD: i32 = 46;
/// 「受到伤害降低 +%」类效果（TypeID 47，如金钟御体）。
pub const TYPE_DAMAGE_REDUCE_PCT: i32 = 47;
/// 「无敌」类效果（TypeID 103，如雾隐迷踪、幻影无形）。
pub const TYPE_INVINCIBLE: i32 = 103;
/// 「禁止骑乘」类效果（TypeID 106，如幻化形态、幻影无形）。
pub const TYPE_FORBID_RIDE: i32 = 106;
/// 「隐身」类效果（TypeID 108，如幻影无形）。
pub const TYPE_INVISIBLE: i32 = 108;
/// 「持续治疗（按基础治疗量百分比）」类效果（TypeID 155，如归元、玉泉）。
pub const TYPE_HEAL_OVER_TIME: i32 = 155;
/// 「无法攻击/施法」类效果（TypeID 200，如雾隐迷踪）。
pub const TYPE_CANNOT_ATTACK: i32 = 200;
/// 「改变形态」类效果（TypeID 201，如战士磐石形态、法师群攻形态、幻师幻化形态、暗巫召唤形态）。
pub const TYPE_CHANGE_SHAPE: i32 = 201;
/// 「伤害转移至宠物」类效果（TypeID 225，如暗巫刑伤）。
pub const TYPE_PET_DAMAGE_TRANSFER: i32 = 225;
/// 「清除当前所有有害状态」类效果（TypeID 227，如雾隐迷踪）。
pub const TYPE_CLEANSE_DEBUFF: i32 = 227;
/// 「免疫所有有害状态」类效果（TypeID 228，如雾隐迷踪）。
pub const TYPE_IMMUNE_DEBUFF: i32 = 228;

/// 默认持续回复的结算间隔（毫秒）。
///
/// 效果表 `Params = 40,1000` 的第二个数是真实间隔；缺省或非正数时回退到 1000ms。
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
    pub attack_pct: i32,
    pub magic_attack_pct: i32,
    pub physical_defense_pct: i32,
    pub magic_defense_pct: i32,
    pub hp_max_pct: i32,
}

impl StatusBonuses {
    /// 一条加成都没有（纯回复类状态）。
    pub fn is_empty(&self) -> bool {
        self.attack == 0
            && self.magic_attack == 0
            && self.physical_defense == 0
            && self.magic_defense == 0
            && self.hp_max == 0
            && self.attack_pct == 0
            && self.magic_attack_pct == 0
            && self.physical_defense_pct == 0
            && self.magic_defense_pct == 0
            && self.hp_max_pct == 0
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
        self.attack_pct = self.attack_pct.saturating_add(other.attack_pct);
        self.magic_attack_pct = self.magic_attack_pct.saturating_add(other.magic_attack_pct);
        self.physical_defense_pct = self.physical_defense_pct.saturating_add(other.physical_defense_pct);
        self.magic_defense_pct = self.magic_defense_pct.saturating_add(other.magic_defense_pct);
        self.hp_max_pct = self.hp_max_pct.saturating_add(other.hp_max_pct);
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
    /// 结算间隔（毫秒）。0 表示使用默认 `PULSE_INTERVAL_MS`。
    pub pulse_interval_ms: u32,
    /// 临时加减益（攻防药水 / 技能 Buff）。
    pub bonuses: StatusBonuses,
    /// 是否为形态切换状态（TypeID 201，如战士磐石形态、法师群攻形态）。
    pub is_shape_toggle: bool,
    /// 持续治疗参数（TypeID 155，`Params = pct, flat, interval_ms`）。
    pub hot_pct: i32,
    pub hot_flat: i32,
    /// 吸伤转蓝耗百分比（TypeID 46，如灵符御敌 50%）。
    pub mana_shield_pct: i32,
    /// 无敌标记（TypeID 103，如雾隐迷踪、幻影无形）。
    pub invincible: bool,
    /// 隐身标记（TypeID 108，如幻影无形）。
    pub invisible: bool,
    /// 禁止攻击/施法标记（TypeID 200，如雾隐迷踪）。
    pub blocks_attack: bool,
}

impl StatusImpact {
    /// 按施放时的基础治疗量展开 `TypeID 155`（如归元）的每跳回血值。
    pub fn resolve_hot(mut self, base_cure: i32) -> Self {
        if self.hot_pct > 0 {
            let per = ((i64::from(base_cure.max(0)) + i64::from(self.hot_flat))
                * i64::from(self.hot_pct)
                / 100)
                .max(1) as i32;
            self.hp_per_pulse = self.hp_per_pulse.saturating_add(per);
        }
        self
    }

    /// 生效的结算间隔（毫秒）：未指定时回退到 `PULSE_INTERVAL_MS`。
    pub fn effective_pulse_interval_ms(&self) -> u32 {
        if self.pulse_interval_ms > 0 {
            self.pulse_interval_ms
        } else {
            PULSE_INTERVAL_MS
        }
    }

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
        !self.is_instant()
            || !self.bonuses.is_empty()
            || self.is_shape_toggle
            || self.hot_pct > 0
            || self.mana_shield_pct > 0
            || self.invincible
            || self.invisible
            || self.blocks_attack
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
    let mut pulse_interval_ms = 0u32;
    let mut bonuses = StatusBonuses::default();
    let mut is_shape_toggle = false;
    let mut hot_pct = 0i32;
    let mut hot_flat = 0i32;
    let mut mana_shield_pct = 0i32;
    let mut invincible = false;
    let mut invisible = false;
    let mut blocks_attack = false;
    for effect_id in &level.effects {
        let Some(entry) = effects.get(*effect_id) else {
            return Err(UnsupportedEffect {
                effect_id: *effect_id,
                type_id: -1,
            });
        };
        match entry.type_id {
            TYPE_HP_RESTORE => {
                hp = hp.saturating_add(entry.params);
                if let Some(interval) = entry.pulse_interval_ms() {
                    pulse_interval_ms = if pulse_interval_ms == 0 {
                        interval
                    } else {
                        pulse_interval_ms.min(interval)
                    };
                }
            }
            TYPE_MP_RESTORE => {
                mp = mp.saturating_add(entry.params);
                if let Some(interval) = entry.pulse_interval_ms() {
                    pulse_interval_ms = if pulse_interval_ms == 0 {
                        interval
                    } else {
                        pulse_interval_ms.min(interval)
                    };
                }
            }
            TYPE_ATTACK_ADD => bonuses.attack = bonuses.attack.saturating_add(entry.params),
            TYPE_ATTACK_PCT => bonuses.attack_pct = bonuses.attack_pct.saturating_add(entry.params),
            TYPE_MAGIC_ATTACK_ADD => {
                bonuses.magic_attack = bonuses.magic_attack.saturating_add(entry.params)
            }
            TYPE_MAGIC_ATTACK_PCT => {
                bonuses.magic_attack_pct = bonuses.magic_attack_pct.saturating_add(entry.params)
            }
            TYPE_PHYSICAL_DEFENSE_ADD => {
                bonuses.physical_defense = bonuses.physical_defense.saturating_add(entry.params)
            }
            TYPE_PHYSICAL_DEFENSE_PCT => {
                bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(entry.params)
            }
            TYPE_MAGIC_DEFENSE_ADD => {
                bonuses.magic_defense = bonuses.magic_defense.saturating_add(entry.params)
            }
            TYPE_MAGIC_DEFENSE_PCT => {
                bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(entry.params)
            }
            TYPE_HP_MAX_ADD => bonuses.hp_max = bonuses.hp_max.saturating_add(entry.params),
            TYPE_HP_MAX_PCT => bonuses.hp_max_pct = bonuses.hp_max_pct.saturating_add(entry.params),
            TYPE_MANA_SHIELD => {
                mana_shield_pct = entry.param_list.first().copied().unwrap_or(entry.params).max(0);
            }
            TYPE_DAMAGE_REDUCE_PCT => {}
            TYPE_INVINCIBLE => invincible = true,
            TYPE_INVISIBLE => invisible = true,
            TYPE_FORBID_RIDE
            | TYPE_PET_DAMAGE_TRANSFER
            | TYPE_DAMAGE_REFLECT
            | TYPE_CRIT_RATE_PCT
            | TYPE_MAGIC_CRIT_RATE_PCT => {}
            TYPE_HEAL_OVER_TIME => {
                hot_pct = entry.param_list.first().copied().unwrap_or(entry.params);
                hot_flat = entry.param_list.get(1).copied().unwrap_or(0);
                if let Some(&interval) = entry.param_list.get(2) {
                    if interval > 0 {
                        let interval_u32 = interval as u32;
                        pulse_interval_ms = if pulse_interval_ms == 0 {
                            interval_u32
                        } else {
                            pulse_interval_ms.min(interval_u32)
                        };
                    }
                }
            }
            TYPE_CANNOT_ATTACK => blocks_attack = true,
            TYPE_CHANGE_SHAPE => is_shape_toggle = true,
            TYPE_CLEANSE_DEBUFF | TYPE_IMMUNE_DEBUFF => {}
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
            pulse_interval_ms,
            bonuses,
            is_shape_toggle,
            hot_pct,
            hot_flat,
            mana_shield_pct,
            invincible,
            invisible,
            blocks_attack,
        })
    } else {
        Ok(StatusImpact {
            hp_instant: 0,
            mp_instant: 0,
            hp_per_pulse: hp,
            mp_per_pulse: mp,
            pulse_interval_ms,
            bonuses,
            is_shape_toggle,
            hot_pct,
            hot_flat,
            mana_shield_pct,
            invincible,
            invisible,
            blocks_attack,
        })
    }
}

/// 按技能等级线性缩放百分比（至少 1%，满级恰好等于 `max_pct`）。
fn scale_pct(level: i32, max_level: i32, max_pct: i32) -> i32 {
    if level <= 0 || max_level <= 0 || max_pct == 0 {
        return 0;
    }
    let lv = level.clamp(1, max_level);
    let sign = max_pct.signum();
    let abs = max_pct.abs();
    let scaled = (lv * abs + max_level / 2) / max_level;
    sign * scaled.max(1)
}

/// 职业 BUFF 与通用被动纯百分比加成覆盖（单机 + 智能 NPC 爽玩档）。
///
/// 清空旧固定值，全部改为按技能等级线性缩放的纯百分比结算。
pub fn apply_hybrid_skill_buff(group_id: i32, level: i32, bonuses: &mut StatusBonuses) {
    match group_id {
        // 虎啸龙吟（战士，3m）：纯百分比 +25% 物攻
        4 => {
            bonuses.attack = 0;
            bonuses.attack_pct = bonuses.attack_pct.saturating_add(scale_pct(level, 22, 25));
        }
        // 战意滔天（战士，12s）：纯百分比爆发 +45% 物攻 / -15% 双防
        11 => {
            bonuses.attack = 0;
            bonuses.physical_defense = 0;
            bonuses.magic_defense = 0;
            bonuses.attack_pct = bonuses.attack_pct.saturating_add(scale_pct(level, 6, 45));
            let def_pen = scale_pct(level, 6, -15);
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(def_pen);
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(def_pen);
        }
        // 盾壁如山（战士，5m）：纯百分比 +30% 双防
        12 => {
            bonuses.physical_defense = 0;
            bonuses.magic_defense = 0;
            let p = scale_pct(level, 19, 30);
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(p);
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(p);
        }
        // 流光护体（法师，10m）：纯百分比 +30% 双防
        19 => {
            bonuses.physical_defense = 0;
            bonuses.magic_defense = 0;
            let p = scale_pct(level, 13, 30);
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(p);
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(p);
        }
        // 雷霆之怒（法师，15s）：纯百分比爆发 +40% 法攻
        28 => {
            bonuses.magic_attack = 0;
            bonuses.magic_attack_pct = bonuses.magic_attack_pct.saturating_add(scale_pct(level, 6, 40));
        }
        // 真元（幻师，30m）：纯百分比 +25% 双防 & 生命上限
        37 => {
            bonuses.physical_defense = 0;
            bonuses.magic_defense = 0;
            bonuses.hp_max = 0;
            let p = scale_pct(level, 21, 25);
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(p);
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(p);
            bonuses.hp_max_pct = bonuses.hp_max_pct.saturating_add(p);
        }
        // 斗气（幻师，5m）：纯百分比 +20% 双攻
        44 => {
            bonuses.attack = 0;
            bonuses.magic_attack = 0;
            let p = scale_pct(level, 7, 20);
            bonuses.attack_pct = bonuses.attack_pct.saturating_add(p);
            bonuses.magic_attack_pct = bonuses.magic_attack_pct.saturating_add(p);
        }
        // 刑伤（暗巫，5m）：纯百分比 +25% 双防
        60 => {
            bonuses.physical_defense = 0;
            bonuses.magic_defense = 0;
            let p = scale_pct(level, 11, 25);
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(p);
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(p);
        }
        // 通用被动 69~73（Lv.18）：纯百分比 +1.5%/级（满级 +27%）
        69 => {
            bonuses.attack = 0;
            bonuses.attack_pct = bonuses.attack_pct.saturating_add(scale_pct(level, 18, 27));
        }
        70 => {
            bonuses.magic_attack = 0;
            bonuses.magic_attack_pct = bonuses.magic_attack_pct.saturating_add(scale_pct(level, 18, 27));
        }
        71 => {
            bonuses.physical_defense = 0;
            bonuses.physical_defense_pct = bonuses.physical_defense_pct.saturating_add(scale_pct(level, 18, 27));
        }
        72 => {
            bonuses.magic_defense = 0;
            bonuses.magic_defense_pct = bonuses.magic_defense_pct.saturating_add(scale_pct(level, 18, 27));
        }
        73 => {
            bonuses.hp_max = 0;
            bonuses.hp_max_pct = bonuses.hp_max_pct.saturating_add(scale_pct(level, 18, 27));
        }
        _ => {}
    }
}

/// 怪物身上的百分比减益覆盖项（劫杀 / 化功巫毒 / 蚀皮腐骨）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HybridMonsterDebuff {
    pub pdef_pct: i32,
    pub mdef_pct: i32,
    pub atk_pct: i32,
    pub vuln_pct: i32,
    pub replaces_flat: bool,
}

/// 返回指定怪物 Debuff 组与等级的百分比覆盖配置。
pub fn hybrid_monster_debuff(group_id: i32, level: i32) -> Option<HybridMonsterDebuff> {
    match group_id {
        // 劫杀（战士，10s）：改为 +25% 最终受击易伤
        15 => Some(HybridMonsterDebuff {
            vuln_pct: scale_pct(level, 6, 25),
            replaces_flat: true,
            ..HybridMonsterDebuff::default()
        }),
        // 化功巫毒（暗巫，60s）：改为 -25% 双攻
        63 => Some(HybridMonsterDebuff {
            atk_pct: scale_pct(level, 7, -25),
            replaces_flat: true,
            ..HybridMonsterDebuff::default()
        }),
        // 蚀皮腐骨（暗巫，15s）：改为 -35% 双防
        64 => {
            let d = scale_pct(level, 8, -35);
            Some(HybridMonsterDebuff {
                pdef_pct: d,
                mdef_pct: d,
                replaces_flat: true,
                ..HybridMonsterDebuff::default()
            })
        }
        _ => None,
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
    /// 持续结算间隔（毫秒）。
    pub pulse_interval_ms: u32,
    /// 这条状态给面板加多少攻防 / 血上限。
    pub bonuses: StatusBonuses,
    /// 客户端有没有这个状态的图标（没发的就不用发移除包）。
    pub sent_to_client: bool,
    /// 吸伤转蓝耗百分比（如灵符御敌 50%）。
    pub mana_shield_pct: i32,
    /// 是否为形态切换状态（TypeID 201）。
    pub is_shape_toggle: bool,
    /// 无敌标记（如雾隐迷踪、幻影无形）。
    pub invincible: bool,
    /// 隐身标记（如幻影无形）。
    pub invisible: bool,
    /// 禁止攻击/施法标记（如雾隐迷踪）。
    pub blocks_attack: bool,
    /// 到期后自动衔接的下一个状态（`EndStartID = group,level`，如幻影无形 108 -> 109）。
    pub end_start: Option<(i32, i32)>,
    /// 初始总时长（毫秒）。0 表示永久状态（`Time <= 0`）。
    pub total_duration_ms: u64,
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
            // Time = -1 或 0 是永久。用 u32 上限当「足够久」，反正下线就清空。
            u32::MAX as u64 * 1000
        };
        let total_duration_ms = if level.time_ms > 0 { lifetime } else { 0 };
        let pulse_interval_ms = impact.effective_pulse_interval_ms();
        Self {
            status_id: group.id * 1000 + level.level,
            group_id: group.id,
            level: level.level,
            name: group.name.clone(),
            expires_at_ms: now_ms.saturating_add(lifetime),
            next_pulse_ms: now_ms.saturating_add(u64::from(pulse_interval_ms)),
            hp_per_pulse: impact.hp_per_pulse,
            mp_per_pulse: impact.mp_per_pulse,
            pulse_interval_ms,
            bonuses: impact.bonuses,
            sent_to_client,
            mana_shield_pct: impact.mana_shield_pct,
            is_shape_toggle: impact.is_shape_toggle,
            invincible: impact.invincible,
            invisible: impact.invisible,
            blocks_attack: impact.blocks_attack,
            end_start: level.end_start,
            total_duration_ms,
            // 永久状态或初始总时长 <= 5 分钟的短 BUFF 不弹「还剩 N 分钟」预警。
            low_time_warned: level.time_ms <= 0 || lifetime <= LOW_TIME_WARN_MS,
        }
    }

    /// 是否为永久状态（`Time <= 0`）。
    pub fn is_permanent(&self) -> bool {
        self.total_duration_ms == 0
    }

    /// 到点该结算了吗。
    pub fn should_pulse(&self, now_ms: u64) -> bool {
        (self.hp_per_pulse > 0 || self.mp_per_pulse > 0) && now_ms >= self.next_pulse_ms
    }

    /// 结算过一口，把下次时刻推后一拍。
    pub fn mark_pulsed(&mut self) {
        self.next_pulse_ms = self
            .next_pulse_ms
            .saturating_add(u64::from(self.pulse_interval_ms.max(1)));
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
		Params = 40,1000
	}
	Object 瞬间回复生命 = 2
	{
		Des =  瞬间回复600点生命值
		ID = 3470
		Params = 600,1000
	}
	Object 慢速回复生命 = 3
	{
		Des =  每3秒回复30点生命值
		ID = 3410
		Params = 30,3000
	}
}

Object 法力恢复 = 35
{
	TypeID = 35
	Object 每秒回复法力 = 1
	{
		Des =  每秒回复40点法术值
		ID = 3530
		Params = 40,1000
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
            time_ex_ms: 0,
            end_start: None,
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
            time_ex_ms: 0,
            end_start: None,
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
            time_ex_ms: 0,
            end_start: None,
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
        assert!(active.is_permanent());
        assert!(!active.take_low_time_warning(3_600_000));
        assert!(active.low_time_warned);
    }

    #[test]
    fn short_buff_never_warns_five_minutes() {
        let (statuses, effects) = tables();
        let (group, level) = statuses.level_of(800, 1).expect("800 第 1 级 10 秒");
        let impact = status_impact(level, &effects).expect("回复类");
        let mut active = ActiveStatus::new(group, level, impact, 0, true);
        assert_eq!(active.total_duration_ms, 10_000);
        assert!(!active.is_permanent());
        assert!(!active.take_low_time_warning(0));
        assert!(!active.take_low_time_warning(5_000));
    }

    #[test]
    fn shape_toggle_parses_percentage_bonuses() {
        let effect_text = r#"
Object 形态 = 201
{
	TypeID = 201
	Object 改变形态 = 1
	{
		ID = 20100
		Params = 0
	}
}
Object 物攻百 = 9
{
	TypeID = 9
	Object 物攻减10 = 1
	{
		ID = 930
		Params = -10
	}
}
Object 物防百 = 25
{
	TypeID = 25
	Object 物防加20 = 1
	{
		ID = 2530
		Params = 20
	}
}
Object 法防百 = 27
{
	TypeID = 27
	Object 法防加20 = 1
	{
		ID = 2730
		Params = 20
	}
}
"#;
        let effects = hx2_config::effect::EffectTable::from_res(
            &config_res::parse(effect_text).expect("形态效果样例"),
        );
        let level = StatusLevel {
            level: 1,
            time_ms: 0,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![20100, 930, 2530, 2730],
            description: "磐石形态".to_string(),
        };
        let impact = status_impact(&level, &effects).expect("磐石形态应解析成功");
        assert!(impact.is_shape_toggle);
        assert!(impact.needs_status());
        assert_eq!(impact.bonuses.attack_pct, -10);
        assert_eq!(impact.bonuses.physical_defense_pct, 20);
        assert_eq!(impact.bonuses.magic_defense_pct, 20);
    }

    #[test]
    fn mage_hot_mana_shield_and_fog_effects_parse() {
        let effect_text = r#"
Object 持续治疗 = 155
{
	TypeID = 155
	Object 归元 = 1
	{
		ID = 15519
		Params = 10,144,1000
	}
}
Object 法力护盾 = 46
{
	TypeID = 46
	Object 灵符御敌 = 1
	{
		ID = 4607
		Params = 50,100
	}
}
Object 无法攻击 = 200
{
	TypeID = 200
	Object 禁攻 = 1
	{
		ID = 20000
		Params = 0
	}
}
Object 无敌 = 103
{
	TypeID = 103
	Object 无敌 = 1
	{
		ID = 10300
		Params = 0
	}
}
Object 驱散 = 227
{
	TypeID = 227
	Object 驱散 = 1
	{
		ID = 22700
		Params = 0
	}
}
Object 免疫 = 228
{
	TypeID = 228
	Object 免疫 = 1
	{
		ID = 22800
		Params = 0
	}
}
"#;
        let effects = hx2_config::effect::EffectTable::from_res(
            &config_res::parse(effect_text).expect("法师效果样例"),
        );

        let hot_lv = StatusLevel {
            level: 20,
            time_ms: 16_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![15519],
            description: "归元".to_string(),
        };
        let hot = status_impact(&hot_lv, &effects)
            .expect("归元应解析成功")
            .resolve_hot(1013);
        assert_eq!(hot.hp_per_pulse, 115); // (1013 + 144) * 10 / 100 = 115
        assert!(hot.needs_status());

        let shield_lv = StatusLevel {
            level: 8,
            time_ms: 15_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![4607],
            description: "灵符御敌".to_string(),
        };
        let shield = status_impact(&shield_lv, &effects).expect("灵符御敌应解析成功");
        assert_eq!(shield.mana_shield_pct, 50);
        assert!(shield.needs_status());

        let fog_lv = StatusLevel {
            level: 3,
            time_ms: 10_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![20000, 10300, 22700, 22800],
            description: "雾隐迷踪".to_string(),
        };
        let fog = status_impact(&fog_lv, &effects).expect("雾隐迷踪应解析成功");
        assert!(fog.invincible);
        assert!(fog.blocks_attack);
        assert!(fog.needs_status());
    }

    #[test]
    fn custom_pulse_interval_from_effect_params() {
        let (_, effects) = tables();
        let level = StatusLevel {
            level: 1,
            time_ms: 9_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![3410],
            description: "每3秒回复30点生命值".to_string(),
        };
        let group = StatusGroup {
            id: 899,
            name: "慢回".to_string(),
            pic_id: 6087,
            light_effect: 44,
            levels: vec![level.clone()],
        };
        let impact = status_impact(&level, &effects).expect("3410 应解析为 TypeID 34");
        assert_eq!(impact.hp_per_pulse, 30);
        assert_eq!(impact.pulse_interval_ms, 3000);
        let mut active = ActiveStatus::new(&group, &level, impact, 1_000, true);
        assert_eq!(active.pulse_interval_ms, 3000);
        assert!(!active.should_pulse(3_999));
        assert!(active.should_pulse(4_000));
        active.mark_pulsed();
        assert_eq!(active.next_pulse_ms, 7_000);
    }

    #[test]
    fn priest_and_warlock_special_effects_parse() {
        let effect_text = r#"
Object 形态 = 201
{
	TypeID = 201
	Object 改变 = 1
	{
		ID = 20100
		Params = 0
	}
}
Object 物防百 = 25
{
	TypeID = 25
	Object 物防加40 = 1
	{
		ID = 2531
		Params = 40
	}
}
Object 禁骑 = 106
{
	TypeID = 106
	Object 禁止骑乘 = 1
	{
		ID = 10608
		Params = 1048576
	}
}
Object 隐身 = 108
{
	TypeID = 108
	Object 隐身 = 1
	{
		ID = 10800
		Params = 0
	}
}
Object 无敌 = 103
{
	TypeID = 103
	Object 无敌 = 1
	{
		ID = 10300
		Params = 0
	}
}
Object 物防 = 24
{
	TypeID = 24
	Object 物防330 = 1
	{
		ID = 32470
		Params = 330
	}
}
Object 法防 = 26
{
	TypeID = 26
	Object 法防330 = 1
	{
		ID = 32670
		Params = 330
	}
}
Object 转伤 = 225
{
	TypeID = 225
	Object 刑伤 = 1
	{
		ID = 22507
		Params = 30,100
	}
}
Object 反弹 = 31
{
	TypeID = 31
	Object 偿还 = 1
	{
		ID = 3134
		Params = 505
	}
}
Object 物暴 = 10
{
	TypeID = 10
	Object 暴击 = 1
	{
		ID = 1033
		Params = 90
	}
}
Object 法暴 = 11
{
	TypeID = 11
	Object 法暴 = 1
	{
		ID = 1133
		Params = 90
	}
}
Object 减伤 = 47
{
	TypeID = 47
	Object 减伤 = 1
	{
		ID = 4723
		Params = 66
	}
}
"#;
        let effects = hx2_config::effect::EffectTable::from_res(
            &config_res::parse(effect_text).expect("幻师暗巫效果样例"),
        );

        let shape_lv = StatusLevel {
            level: 1,
            time_ms: 0,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![20100, 2531, 10608],
            description: "幻化形态".to_string(),
        };
        let shape_impact = status_impact(&shape_lv, &effects).expect("幻化形态应解析成功");
        assert!(shape_impact.is_shape_toggle);
        assert_eq!(shape_impact.bonuses.physical_defense_pct, 40);

        let stealth_lv = StatusLevel {
            level: 1,
            time_ms: 1_000,
            time_ex_ms: 0,
            end_start: Some((109, 1)),
            effects: vec![10800, 10300, 10608],
            description: "隐身".to_string(),
        };
        let stealth_group = StatusGroup {
            id: 108,
            name: "隐身".to_string(),
            pic_id: 6081,
            light_effect: 354,
            levels: vec![stealth_lv.clone()],
        };
        let stealth_impact = status_impact(&stealth_lv, &effects).expect("幻影无形应解析成功");
        assert!(stealth_impact.invisible);
        assert!(stealth_impact.invincible);
        assert!(stealth_impact.needs_status());
        let active_stealth = ActiveStatus::new(&stealth_group, &stealth_lv, stealth_impact, 0, true);
        assert_eq!(active_stealth.end_start, Some((109, 1)));
        assert!(active_stealth.invisible);

        let xingshang_lv = StatusLevel {
            level: 11,
            time_ms: 300_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![32470, 32670, 22507],
            description: "刑伤".to_string(),
        };
        let xingshang = status_impact(&xingshang_lv, &effects).expect("刑伤应解析成功");
        assert_eq!(xingshang.bonuses.physical_defense, 330);
        assert_eq!(xingshang.bonuses.magic_defense, 330);

        let pet_buff_lv = StatusLevel {
            level: 4,
            time_ms: 12_000,
            time_ex_ms: 0,
            end_start: None,
            effects: vec![1033, 1133, 4723, 3134],
            description: "暴烈狂魔/偿还".to_string(),
        };
        status_impact(&pet_buff_lv, &effects).expect("宠物类效果 TypeID 应放行");
    }

    #[test]
    fn 纯百分比技能增益与怪物减益计算正确() {
        let mut huxiao = StatusBonuses { attack: 130, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(4, 1, &mut huxiao);
        assert_eq!(huxiao.attack, 0);
        assert_eq!(huxiao.attack_pct, 1);
        let mut huxiao_max = StatusBonuses { attack: 130, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(4, 22, &mut huxiao_max);
        assert_eq!(huxiao_max.attack, 0);
        assert_eq!(huxiao_max.attack_pct, 25);

        // 爆发类 11 / 28 清空旧固定值，改为纯百分比
        let mut zhanyi = StatusBonuses {
            attack: 500,
            physical_defense: -538,
            magic_defense: -538,
            ..StatusBonuses::default()
        };
        apply_hybrid_skill_buff(11, 6, &mut zhanyi);
        assert_eq!(zhanyi.attack, 0);
        assert_eq!(zhanyi.physical_defense, 0);
        assert_eq!(zhanyi.magic_defense, 0);
        assert_eq!(zhanyi.attack_pct, 45);
        assert_eq!(zhanyi.physical_defense_pct, -15);
        assert_eq!(zhanyi.magic_defense_pct, -15);

        let mut zhanyi_lv1 = StatusBonuses { attack: 100, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(11, 1, &mut zhanyi_lv1);
        assert_eq!(zhanyi_lv1.attack, 0);
        assert_eq!(zhanyi_lv1.attack_pct, 8);
        assert_eq!(zhanyi_lv1.physical_defense_pct, -3);

        let mut leiting = StatusBonuses { magic_attack: 565, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(28, 6, &mut leiting);
        assert_eq!(leiting.magic_attack, 0);
        assert_eq!(leiting.magic_attack_pct, 40);

        let mut dunbi = StatusBonuses { physical_defense: 1280, magic_defense: 1280, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(12, 19, &mut dunbi);
        assert_eq!(dunbi.physical_defense, 0);
        assert_eq!(dunbi.magic_defense, 0);
        assert_eq!(dunbi.physical_defense_pct, 30);
        assert_eq!(dunbi.magic_defense_pct, 30);

        let mut liuguang = StatusBonuses { physical_defense: 455, magic_defense: 455, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(19, 13, &mut liuguang);
        assert_eq!(liuguang.physical_defense, 0);
        assert_eq!(liuguang.magic_defense, 0);
        assert_eq!(liuguang.physical_defense_pct, 30);
        assert_eq!(liuguang.magic_defense_pct, 30);

        let mut zhenyuan = StatusBonuses {
            physical_defense: 330,
            magic_defense: 330,
            hp_max: 1020,
            ..StatusBonuses::default()
        };
        apply_hybrid_skill_buff(37, 21, &mut zhenyuan);
        assert_eq!(zhenyuan.physical_defense, 0);
        assert_eq!(zhenyuan.magic_defense, 0);
        assert_eq!(zhenyuan.hp_max, 0);
        assert_eq!(zhenyuan.physical_defense_pct, 25);
        assert_eq!(zhenyuan.magic_defense_pct, 25);
        assert_eq!(zhenyuan.hp_max_pct, 25);

        let mut douqi = StatusBonuses { attack: 80, magic_attack: 80, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(44, 7, &mut douqi);
        assert_eq!(douqi.attack, 0);
        assert_eq!(douqi.magic_attack, 0);
        assert_eq!(douqi.attack_pct, 20);
        assert_eq!(douqi.magic_attack_pct, 20);

        let mut xingshang = StatusBonuses { physical_defense: 330, magic_defense: 330, ..StatusBonuses::default() };
        apply_hybrid_skill_buff(60, 11, &mut xingshang);
        assert_eq!(xingshang.physical_defense, 0);
        assert_eq!(xingshang.magic_defense, 0);
        assert_eq!(xingshang.physical_defense_pct, 25);
        assert_eq!(xingshang.magic_defense_pct, 25);

        for (gid, check) in [
            (69, (27, 0, 0, 0, 0)),
            (70, (0, 27, 0, 0, 0)),
            (71, (0, 0, 27, 0, 0)),
            (72, (0, 0, 0, 27, 0)),
            (73, (0, 0, 0, 0, 27)),
        ] {
            let mut b = StatusBonuses {
                attack: 194,
                magic_attack: 194,
                physical_defense: 388,
                magic_defense: 388,
                hp_max: 1940,
                ..StatusBonuses::default()
            };
            apply_hybrid_skill_buff(gid, 18, &mut b);
            assert_eq!(
                match gid {
                    69 => b.attack,
                    70 => b.magic_attack,
                    71 => b.physical_defense,
                    72 => b.magic_defense,
                    73 => b.hp_max,
                    _ => unreachable!(),
                },
                0
            );
            assert_eq!(
                (b.attack_pct, b.magic_attack_pct, b.physical_defense_pct, b.magic_defense_pct, b.hp_max_pct),
                check
            );
        }

        let jiesha_1 = hybrid_monster_debuff(15, 1).unwrap();
        assert_eq!(jiesha_1.vuln_pct, 4);
        assert!(jiesha_1.replaces_flat);
        let jiesha_6 = hybrid_monster_debuff(15, 6).unwrap();
        assert_eq!(jiesha_6.vuln_pct, 25);

        let huagong_1 = hybrid_monster_debuff(63, 1).unwrap();
        assert_eq!(huagong_1.atk_pct, -4);
        let huagong_7 = hybrid_monster_debuff(63, 7).unwrap();
        assert_eq!(huagong_7.atk_pct, -25);

        let shipi_1 = hybrid_monster_debuff(64, 1).unwrap();
        assert_eq!(shipi_1.pdef_pct, -4);
        assert_eq!(shipi_1.mdef_pct, -4);
        let shipi_8 = hybrid_monster_debuff(64, 8).unwrap();
        assert_eq!(shipi_8.pdef_pct, -35);
        assert_eq!(shipi_8.mdef_pct, -35);
        assert!(shipi_8.replaces_flat);

        assert!(hybrid_monster_debuff(20, 1).is_none());
    }
}
