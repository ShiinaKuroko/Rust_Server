//! 用真实 `server/data/Scp/actorbaseprop.csv` 校验属性基表与重算链路。
//!
//! 这份数据是前人从怪表拟合出来的（见 base_prop 模块注释），不是官方原表。
//! 测试只保证「解析正确、取值正确、链路通」，不保证数值准。

use std::path::PathBuf;

use hx2_actor::{ActorData, BasePropTable, PropBonus, BASE_PROP_MAX_LEVEL};
use hx2_config::Config;
use hx2_proto::contracts_db::SActorUpdate_Set;

fn scp_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/Scp")
}

fn real_table() -> hx2_config::Table {
    let config = Config::load(&scp_directory()).expect("加载静态资产失败");
    config
        .scripts
        .table("actorbaseprop.csv")
        .expect("actorbaseprop.csv 未导入")
        .clone()
}

#[test]
fn is_one_dimensional_with_85_levels() {
    let table = BasePropTable::from_table(&real_table());
    assert_eq!(
        table.len(),
        BASE_PROP_MAX_LEVEL as usize,
        "原厂 EXPLOIT_L_MAX = 85，没有职业维度"
    );
    assert_eq!(table.max_level(), 85);
}

#[test]
fn reads_level_one_baselines() {
    let table = BasePropTable::from_table(&real_table());
    let row = table.get(1);
    assert_eq!(row.level, 1);
    assert_eq!(row.hp_max_b, 533);
    assert_eq!(row.mp_max_b, 205);
    assert_eq!(row.speed_b, 400);
    assert_eq!(row.a_speed_b, 1000);
    assert_eq!(row.hit_b, 1000);
    assert_eq!(row.miss_b, 1000);
}

#[test]
fn baselines_grow_with_level() {
    let table = BasePropTable::from_table(&real_table());
    let level_one = table.get(1);
    let level_ten = table.get(10);
    assert!(level_ten.hp_max_b > level_one.hp_max_b, "高等级血量上限应更大");
    assert!(level_ten.close_d_b > level_one.close_d_b, "高等级物防应更大");
    assert_eq!(level_ten.speed_b, level_one.speed_b, "移速基准不随等级变");
}

#[test]
fn unmapped_columns_keep_documented_defaults() {
    let row = BasePropTable::from_table(&real_table()).get(1);
    assert_eq!(row.builder_a_b, 0, "攻城攻击没有数据");
    assert_eq!(row.all_d_b, 0, "全防没有数据");
    assert_eq!(row.close_dead_l_b, 0, "暴击等级没有数据");
    assert_eq!(row.dead_add_b, 0, "暴伤加成没有数据");
    assert_eq!(row.daed_fix, 1000, "暴击修正取默认");
    // 拟合表只有一列物理攻击 / 一列物理防御，近战与远程共用。
    assert_eq!(row.powder_a_b, row.close_a_b);
    assert_eq!(row.powder_d_b, row.close_d_b);
}

#[test]
fn refresh_fills_caps_for_a_real_actor() {
    let table = BasePropTable::from_table(&real_table());

    let mut record = SActorUpdate_Set::default();
    record.lExploitLevel = 10;
    record.lCampID = 1;
    let mut actor = ActorData::from_record(record);

    assert_eq!(actor.attributes().hp_max, 0, "刷属性前没有上限");
    actor.refresh_attributes(&table, &PropBonus::default());
    assert_eq!(actor.attributes().hp_max, 1248, "战士 10 级血量上限");
    assert_eq!(actor.attributes().mp_max, 342, "战士 10 级内力上限");
    // 派生属性也一起算出来了（战斗结算要用）。
    assert!(actor.prop().close_a > 0, "物理攻击要有值");
    assert_eq!(actor.prop().comm_a_time.max(400), actor.prop().comm_a_time, "攻速有下限");
}

#[test]
fn profession_does_not_change_the_base_row() {
    // 基表按等级一维，职业差异在装备 / 状态层，不在基表。
    let table = BasePropTable::from_table(&real_table());
    let mut warrior = SActorUpdate_Set::default();
    warrior.lExploitLevel = 5;
    warrior.lCampID = 1;
    let mut mage = warrior.clone();
    mage.lCampID = 2;

    let mut warrior = ActorData::from_record(warrior);
    let mut mage = ActorData::from_record(mage);
    warrior.refresh_attributes(&table, &PropBonus::default());
    mage.refresh_attributes(&table, &PropBonus::default());
    assert_eq!(warrior.attributes(), mage.attributes());
}

#[test]
fn higher_level_cap_truncates_a_smaller_level() {
    let table = BasePropTable::from_table(&real_table());
    let mut record = SActorUpdate_Set::default();
    record.lExploitLevel = 10;
    let mut actor = ActorData::from_record(record);
    actor.refresh_attributes(&table, &PropBonus::default());
    actor.heal_to_full();
    assert_eq!(actor.hp(), 1248);

    // 降级后上限变小，当前值必须被截断：库里的 lCurHP 已经大于 1 级上限。
    let mut downgraded_record = SActorUpdate_Set::default();
    downgraded_record.lExploitLevel = 1;
    downgraded_record.lCurHP = 1248;
    let mut downgraded = ActorData::from_record(downgraded_record);
    downgraded.refresh_attributes(&table, &PropBonus::default());
    assert_eq!(downgraded.attributes().hp_max, 533);
    assert_eq!(downgraded.hp(), 533);
}
