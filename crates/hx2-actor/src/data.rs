//! 运行时角色对象。
//!
//! ## 设计要点
//!
//! **持久化记录是唯一真值来源**：结构里只有一行 `SActorUpdate_Set` 加一份派生属性
//! `ActorProp`。所有修改都走方法，方法内同步更新记录 —— 避免出现「内存改了但存档没改」
//! 的分裂状态。
//!
//! **当前血蓝的权威在记录里**（`lCurHP` / `lCurPW` 是 u16 持久化字段），派生属性只负责
//! 给出**上限**与战斗结算用的攻防。刷新属性时先把记录的当前值搬进 `ActorProp`，
//! 重算，再把可能被新上限截断的值写回记录。
//!
//! **13 个 opaque buffer 原样透传**（`BattSkillBuffer` / `BagsBuffer` / `PetBuffer` …）：
//! 它们的内部布局还没逐个反出来，所以在拿到证据前**不解释、不重排**，读进来什么样，
//! 写回去什么样。需要改的时候（加物品、学技能）再单独解那一个 buffer。
//!
//! **等级与经验**对应记录里的 `lExploitLevel` / `lExploitAll`（原厂把经验体系叫 Exploit，
//! 历史上是功勋爵位，HX2 沿用字段名）。规则见 crate::level。

use hx2_proto::contracts_db::SActorUpdate_Set;

use crate::attributes::ActorAttributes;
use crate::base_prop::BasePropTable;
use crate::level::{LevelTable, LevelUpOutcome};
use crate::prop::{ActorProp, PropBonus};

/// 角色名字段长度（`SActorUpdate_Set::szName`，GBK + NUL）。
pub const ACTOR_NAME_LEN: usize = 18;

fn clamp_i32(value: i64) -> i32 {
    value.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// 一个在线角色的运行期数据。
#[derive(Clone, Debug)]
pub struct ActorData {
    record: SActorUpdate_Set,
    prop: ActorProp,
}

impl ActorData {
    /// 从库里读到的一行构造。派生属性初始为 0，需要调用 `refresh_attributes`。
    pub fn from_record(record: SActorUpdate_Set) -> Self {
        Self {
            record,
            prop: ActorProp::default(),
        }
    }

    /// 只读访问持久化记录（存档时直接交给 `actor::save`）。
    pub fn record(&self) -> &SActorUpdate_Set {
        &self.record
    }

    /// 取出记录本身（下线存档、转移所有权时用）。
    pub fn into_record(self) -> SActorUpdate_Set {
        self.record
    }

    /// 完整派生属性（攻防血蓝移速攻速暴击…）。
    pub fn prop(&self) -> ActorProp {
        self.prop
    }

    /// 同步协议需要的投影（血蓝上限）。
    pub fn attributes(&self) -> ActorAttributes {
        self.prop.into()
    }

    pub fn user_id(&self) -> i32 {
        self.record.lUserID
    }

    pub fn actor_id(&self) -> i32 {
        self.record.lActorID
    }

    /// 等级（`lExploitLevel`，u8）。
    pub fn level(&self) -> u32 {
        self.record.lExploitLevel as u32
    }

    /// 累计经验（`lExploitAll`，i32）。
    pub fn experience(&self) -> i64 {
        self.record.lExploitAll as i64
    }

    /// 职业（存在 `lCampID` 字段里；客户端 450 字节角色记录 +0x30 也是职业）。
    ///
    /// 注意：属性基表【没有职业维度】（原厂 ActorBaseProp[85] 只按功勋等级索引），
    /// 职业差异在装备 / 状态层体现。这个字段只用于外观与职业限定判定。
    pub fn profession(&self) -> u8 {
        self.record.lCampID
    }

    pub fn sex(&self) -> u8 {
        self.record.lSex
    }

    pub fn face(&self) -> u8 {
        self.record.lFaceID
    }

    pub fn hair_style(&self) -> u8 {
        self.record.lHairStyle
    }

    /// 名字原始字节（GBK，已去掉尾部 NUL）。
    ///
    /// 这里返回 Vec 而不是 `&[u8]`：`SActorUpdate_Set` 是 `#[repr(C, packed)]`，
    /// 字段不能取引用（E0793）。GBK 转 UTF-8 在边界做，不在数据层做。
    pub fn name_bytes(&self) -> Vec<u8> {
        let raw = self.record.szName;
        let end = raw.iter().position(|byte| *byte == 0).unwrap_or(raw.len());
        raw[..end].to_vec()
    }

    pub fn map_id(&self) -> i16 {
        self.record.lCurMapID
    }

    pub fn position(&self) -> (i16, i16) {
        (self.record.lCurMapLocX, self.record.lCurMapLocY)
    }

    /// 当前血量（`lCurHP`，u16）。
    pub fn hp(&self) -> i32 {
        self.record.lCurHP as i32
    }

    /// 当前内力（`lCurPW`，u16）。
    pub fn mp(&self) -> i32 {
        self.record.lCurPW as i32
    }

    pub fn held_money(&self) -> i64 {
        self.record.lHoldMoney as i64
    }

    pub fn ware_money(&self) -> i64 {
        self.record.lWareMoney as i64
    }

    // ---- 修改接口（全部服务端权威，客户端不能直接改这些值）----

    /// 按等级从基表重算全部派生属性。
    ///
    /// 当前血蓝以记录为准：先搬进 `ActorProp`，重算时被新上限截断，再写回记录。
    /// `bonus` 是装备 / 状态附加层，本轮传 `PropBonus::default()`。
    pub fn refresh_attributes(&mut self, table: &BasePropTable, bonus: &PropBonus) {
        // 基表缺失时保持原状：算成 0 上限会把在场角色的血蓝抹平。
        if table.is_empty() {
            return;
        }
        self.prop.level = self.level() as i32;
        self.prop.hp_cur = self.hp();
        self.prop.mp_cur = self.mp();
        let base = table.get(self.level() as i32);
        self.prop.recalculate(&base, bonus, self.actor_id());
        // recalculate 已经把超上限的当前值截断，写回记录。
        self.set_hp(self.prop.hp_cur);
        self.set_mp(self.prop.mp_cur);
    }

    /// 设置当前血量（clamp 到 `[0, hp_max]`）。
    ///
    /// 属性还没刷过（`hp_max == 0`）时不施加上限，避免把血量抹成 0。
    pub fn set_hp(&mut self, value: i32) {
        let value = value.max(0);
        let capped = if self.prop.hp_max > 0 {
            value.min(self.prop.hp_max)
        } else {
            value
        };
        self.prop.hp_cur = capped;
        self.record.lCurHP = capped.min(i32::from(u16::MAX)) as u16;
    }

    /// 设置当前内力（规则同 `set_hp`）。
    pub fn set_mp(&mut self, value: i32) {
        let value = value.max(0);
        let capped = if self.prop.mp_max > 0 {
            value.min(self.prop.mp_max)
        } else {
            value
        };
        self.prop.mp_cur = capped;
        self.record.lCurPW = capped.min(i32::from(u16::MAX)) as u16;
    }

    /// 回满血蓝。
    pub fn heal_to_full(&mut self) {
        self.set_hp(self.prop.hp_max);
        self.set_mp(self.prop.mp_max);
    }

    /// 扣血。返回 true 表示这一下打死了。
    pub fn apply_damage(&mut self, amount: i32) -> bool {
        let remaining = self.hp().saturating_sub(amount.max(0));
        self.set_hp(remaining);
        self.hp() <= 0
    }

    /// 加经验并结算升级。返回结算结果，调用方据此决定要不要下发升级包。
    ///
    /// 升级后要重新调用 `refresh_attributes`，否则血蓝上限还是旧等级的。
    pub fn add_experience(&mut self, amount: i64, levels: &LevelTable) -> LevelUpOutcome {
        let outcome = levels.apply(self.level(), self.experience(), amount);
        self.record.lExploitLevel = outcome.to_level.min(u8::MAX as u32) as u8;
        self.record.lExploitAll = clamp_i32(outcome.experience);
        outcome
    }

    /// 改身上现金，受当前等级的钱上限约束。返回实际变化量。
    pub fn add_held_money(&mut self, amount: i64, levels: &LevelTable) -> i64 {
        let (hold_limit, _) = levels.money_limits(self.level());
        let limit = hold_limit.min(i32::MAX as i64).max(0);
        let current = self.held_money();
        let next = current.saturating_add(amount).clamp(0, limit);
        self.record.lHoldMoney = next as i32;
        next - current
    }

    /// 身上现金再收入 `amount` 文后是否仍不超过等级上限。
    pub fn can_receive_held_money(&self, amount: i64, levels: &LevelTable) -> bool {
        let (hold_limit, _) = levels.money_limits(self.level());
        let limit = hold_limit.min(i32::MAX as i64).max(0);
        amount >= 0
            && self
                .held_money()
                .checked_add(amount)
                .is_some_and(|next| next <= limit)
    }

    /// 改仓库现金，受仓库上限约束。
    pub fn add_ware_money(&mut self, amount: i64, levels: &LevelTable) -> i64 {
        let (_, ware_limit) = levels.money_limits(self.level());
        let limit = ware_limit.min(i32::MAX as i64).max(0);
        let current = self.ware_money();
        let next = current.saturating_add(amount).clamp(0, limit);
        self.record.lWareMoney = next as i32;
        next - current
    }

    /// 挪位置（地图切换 / 传送 / 复活都走这里）。
    pub fn set_position(&mut self, map_id: i16, x: i16, y: i16) {
        self.record.lCurMapID = map_id;
        self.record.lCurMapLocX = x;
        self.record.lCurMapLocY = y;
    }

    /// 记录上一次存档时间（`lLastTime`，Unix 秒）。
    pub fn mark_saved(&mut self, unix_seconds: i32) {
        self.record.lLastTime = unix_seconds;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels() -> LevelTable {
        let text = [
            "序号,等级,经验值,等级经验上限,身上等级金钱上限,仓库等级金钱上限",
            "NO,Level,Exp,ExpLimit,HoldMoneyLimit,WareMoneyLimit",
            "1,0,0,630,1000,1000",
            "2,1,80,1190,2000,2000",
            "3,2,190,2030,3000,3000",
        ]
        .join("\n");
        let table = hx2_config::table::parse(&text).expect("解析失败");
        LevelTable::from_table(&table)
    }

    fn base_table() -> BasePropTable {
        let text = [
            "OccID,OccName,Level,HPMax_B,MPMax_B,HungerMax_B,PhysAtk_B,MagAtk_B,PhysDef_B,MagDef_B,Hit_B,Miss_B,Speed_B,ASpeed_B",
            "职业ID,职业名,等级,HP上限,MP上限,饥饿上限,物攻,法攻,物防,法防,命中,闪避,移速,攻速",
            "1,战士,1,533,205,900,10,0,7,8,1000,1000,400,1000",
            "1,战士,2,900,260,900,15,0,9,10,1000,1000,400,1000",
        ]
        .join("\n");
        let table = hx2_config::table::parse(&text).expect("解析失败");
        BasePropTable::from_table(&table)
    }

    fn sample_actor() -> ActorData {
        let mut record = SActorUpdate_Set::default();
        record.lUserID = 7;
        record.lActorID = 12;
        record.lCurMapID = 1;
        record.lCurMapLocX = 150;
        record.lCurMapLocY = 285;
        record.lExploitLevel = 0;
        record.lExploitAll = 0;
        let name = b"\xb2\xe2\xca\xd4";
        record.szName[..name.len()].copy_from_slice(name);
        ActorData::from_record(record)
    }

    #[test]
    fn exposes_identity_and_position() {
        let actor = sample_actor();
        assert_eq!(actor.user_id(), 7);
        assert_eq!(actor.actor_id(), 12);
        assert_eq!(actor.position(), (150, 285));
        assert_eq!(actor.name_bytes(), b"\xb2\xe2\xca\xd4".to_vec());
    }

    #[test]
    fn experience_beyond_threshold_levels_up() {
        let table = levels();
        let mut actor = sample_actor();
        let outcome = actor.add_experience(120, &table);
        assert!(outcome.leveled_up());
        assert_eq!(actor.level(), 1);
        assert_eq!(actor.experience(), 120);
        // 记录里也同步了。packed struct 的字段不能直接取引用传给 assert_eq!，
        // 先按值拷到局部变量（E0793: reference to field of packed struct is unaligned）。
        let record_level = actor.record().lExploitLevel;
        let record_experience = actor.record().lExploitAll;
        assert_eq!(record_level, 1);
        assert_eq!(record_experience, 120);
    }

    #[test]
    fn money_is_capped_by_level_limit() {
        let table = levels();
        let mut actor = sample_actor();
        let gained = actor.add_held_money(5000, &table);
        assert_eq!(gained, 1000, "0 级上限 1000");
        assert_eq!(actor.held_money(), 1000);
    }

    #[test]
    fn held_money_receipt_respects_the_level_cap() {
        let table = levels();
        let mut actor = sample_actor();
        assert!(actor.can_receive_held_money(1000, &table), "刚好到上限可以收");
        actor.add_held_money(900, &table);
        assert!(actor.can_receive_held_money(100, &table));
        assert!(!actor.can_receive_held_money(101, &table), "超出上限不能收");
        actor.add_held_money(100, &table);
        assert!(!actor.can_receive_held_money(1, &table), "已到上限不能再收");
        assert!(!actor.can_receive_held_money(-1, &table), "负数不是收入");
    }

    #[test]
    fn depot_transfer_moves_money_both_ways() {
        // 仓库「存/取」的核心就是这两步组合：先减一边、再加另一边。
        // 服务端的 transfer_depot_money 走的正是这四行，所以这里盯住它。
        let table = levels();
        let mut actor = sample_actor();
        actor.add_held_money(500, &table);
        assert_eq!(actor.held_money(), 500);

        // 存 300：身上 200、仓库 300。
        assert_eq!(actor.add_held_money(-300, &table), -300);
        actor.add_ware_money(300, &table);
        assert_eq!(actor.held_money(), 200);
        assert_eq!(actor.ware_money(), 300);

        // 取 100：身上 300、仓库 200。
        assert_eq!(actor.add_ware_money(-100, &table), -100);
        actor.add_held_money(100, &table);
        assert_eq!(actor.held_money(), 300);
        assert_eq!(actor.ware_money(), 200);
    }

    #[test]
    fn money_over_the_cap_is_silently_dropped() {
        // 仓库转账必须先算「目标侧还剩多少空间」的原因就在这：
        // add_* 把结果 clamp 到等级上限，返回值小于请求量，少掉的部分没有任何补偿。
        let table = levels();
        let mut actor = sample_actor();
        actor.add_held_money(1000, &table);
        assert_eq!(actor.held_money(), 1000);
        assert_eq!(
            actor.add_held_money(500, &table),
            0,
            "已到上限，一分也加不进去"
        );
        assert_eq!(actor.held_money(), 1000);
    }

    #[test]
    fn refresh_fills_caps_from_the_base_table() {
        let table = base_table();
        let mut actor = sample_actor();
        actor.record.lExploitLevel = 1;
        assert_eq!(actor.attributes().hp_max, 0, "刷属性前没有上限");
        actor.refresh_attributes(&table, &PropBonus::default());
        assert_eq!(actor.attributes().hp_max, 533, "1 级血量上限");
        assert_eq!(actor.attributes().mp_max, 205, "1 级内力上限");
        assert_eq!(actor.prop().close_a, 10, "物理攻击");
        assert_eq!(actor.prop().hit, 1000, "命中");
    }

    #[test]
    fn hp_is_clamped_to_attribute_max() {
        let table = base_table();
        let mut actor = sample_actor();
        actor.record.lExploitLevel = 1;
        actor.set_hp(999);
        assert_eq!(actor.hp(), 999, "没刷属性前不截断");
        actor.refresh_attributes(&table, &PropBonus::default());
        assert_eq!(actor.hp(), 533, "刷属性后截到上限");
        assert_eq!(actor.apply_damage(60), false);
        assert_eq!(actor.hp(), 473);
    }

    #[test]
    fn empty_table_does_not_wipe_hp() {
        let table = BasePropTable::from_rows(Vec::new());
        let mut actor = sample_actor();
        actor.set_hp(80);
        actor.refresh_attributes(&table, &PropBonus::default());
        assert_eq!(actor.hp(), 80, "上限为 0 时不施加上限，避免抹平血量");
        assert_eq!(actor.prop().hp_max, 0);
    }

    #[test]
    fn level_up_then_refresh_raises_the_cap() {
        let table = base_table();
        let mut actor = sample_actor();
        actor.record.lExploitLevel = 1;
        actor.refresh_attributes(&table, &PropBonus::default());
        assert_eq!(actor.attributes().hp_max, 533, "1 级血量上限");
        actor.record.lExploitLevel = 2;
        actor.refresh_attributes(&table, &PropBonus::default());
        assert_eq!(actor.attributes().hp_max, 900, "2 级血量上限");
        assert_eq!(actor.level(), 2);
    }
}
