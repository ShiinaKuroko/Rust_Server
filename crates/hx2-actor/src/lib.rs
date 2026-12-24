//! HX2 人物数据层。
//!
//! 职责边界（对应用户定的 C/S 分工铁律）：
//! - **S 端持有规则**：等级经验、属性数值、升级判定都在这里算，客户端不参与。
//! - **C 端只负责表现**：服务端把算好的数值下发，客户端按 selector 落到 UI 槽位。
//!
//! 分层：
//! - [`data`] —— 运行时角色对象，持久化载体是 `SActorUpdate_Set`（13 个 opaque buffer 原样透传）
//! - [`level`] —— 经验与升级规则，数据源 `server/data/Scp/actorexp.cse`
//! - [`base_prop`] —— 等级 → 基准属性（原厂 `SACTOR_BASE_PROP ActorBaseProp[85]`）
//! - [`prop`] —— 派生属性重算（原厂 `CActor::RecalculateProp` 的 Rust 版）
//! - [`affix`] —— 装备词条（31 类，8 档上限，先加算后乘算）
//! - [`attributes`] —— 同步协议需要的投影（血蓝上限）
//! - [`sync`] —— 与客户端的属性同步包编码
//!
//! 这个 crate **不碰数据库**：读库写库由调用方（hx2-server）用 hx2-db 完成，
//! 这里只负责「一行 SActorUpdate_Set 进来 → 规则算清楚 → 一行 SActorUpdate_Set 出去」。
//! 这样人物规则可以脱离 SQLite 做单元测试。

pub mod attributes;
pub mod combat;
pub mod base_prop;
pub mod data;
pub mod affix;
pub mod five_attr;
pub mod level_curve;
pub mod panel;
pub mod potion;
pub mod job_profile;
pub mod shenmo;
pub mod level;
pub mod prop;
pub mod status;
pub mod sync;

pub use attributes::ActorAttributes;
pub use base_prop::{ActorBaseProp, BasePropTable, BASE_PROP_MAX_LEVEL, DEFAULT_DEAD_FIX};
pub use data::ActorData;
pub use affix::{
    affix_cap, Affix, AffixClass, AffixKind, AffixSum, CombatBonus, PanelMultiplier, MAX_TIER,
};
pub use five_attr::{
    base_five_attr, five_attr_at, growth_weight, FiveAttr, FiveAttrBonus, CRIT_CAP, DODGE_BASE,
};
pub use level_curve::{level_base, LevelBase, MAX_LEVEL};
pub use panel::{build_panel, build_panel_with_affix, GearBonus, Panel, PanelInput};
pub use potion::{
    burst_hp, burst_mp, hot_hp, hot_mp, regen_per_second, BURST_COOLDOWN, HOT_DURATION,
};
pub use job_profile::{combine as combine_job_stance, job_profile, stance_profile, JobProfile, Stance};
pub use shenmo::{shenmo_bonus, shenmo_tier_index, ShenmoBonus, TrainPermanentBonus, SHENMO_MAX_LEVEL};
pub use level::{LevelCurve, LevelRow, LevelTable, LevelUpOutcome};
pub use combat::{
    // 原厂减法模型（对照用）
    damage_expected, damage_with_roll, hit_rate, level_hit_penalty, level_suppress,
    resist_reduction, AttackInput, MIN_HIT_RATE, PER_BASE,
    // V1 乘法模型（实际结算）
    choose_damage_kind, damage_v1, damage_v1_roll, damage_v1_roll_detailed, defense_reduction,
    level_dodge_bonus, level_gap, level_resist_multiplier, level_suppress_damage, DamageElement,
    DamageInput, DamageKind, DamageRollOutcome,
    DEFENSE_K_BASE, DEFENSE_K_PER_LEVEL, DEFENSE_REDUCTION_CAP, V1_LEVEL_DODGE_CAP,
    V1_LEVEL_DODGE_PER_LEVEL, V1_LEVEL_RESIST_PER_LEVEL, V1_LEVEL_SUPPRESS_CAP,
    V1_LEVEL_SUPPRESS_COEFFICIENT, V1_LEVEL_SUPPRESS_EXPONENT, V1_LEVEL_SUPPRESS_FREE,
};
pub use status::{
    apply_hybrid_skill_buff, hybrid_monster_debuff, status_impact, ActiveStatus,
    HybridMonsterDebuff, StatusBonuses, StatusImpact, UnsupportedEffect, PULSE_INTERVAL_MS,
};
pub use prop::{
    ActorProp, PropBonus, COMMA_TIME_MIN, MOVE_SPEED_MAX, MOVE_SPEED_MIN, SPEED_DIVIDEND,
};
pub use sync::{
    decode_sync_prop, encode_multi_prop, encode_single_prop, AttributeDelta, SyncPropEntry,
    SyncPropPacket, CMD_ROOT_SYNC_PROP, SYNC_CTRL_TYPE_ACTOR, SYNC_CTRL_TYPE_MONSTER,
};
