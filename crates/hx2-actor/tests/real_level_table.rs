//! 用真实 `server/data/Scp/actorexp.cse` 校验等级规则。
//!
//! 单元测试用的是一张手写的小表；这里换成官方 123 行表，确认解析路径与数值都对得上。

use std::path::PathBuf;

use hx2_actor::{ActorData, LevelCurve, LevelTable};
use hx2_config::Config;
use hx2_proto::contracts_db::SActorUpdate_Set;

fn scp_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/Scp")
}

fn real_table() -> hx2_config::Table {
    let config = Config::load(&scp_directory()).expect("加载静态资产失败");
    config
        .scripts
        .table("actorexp.cse")
        .expect("actorexp.cse 未导入，先跑 tools/rustgen/import_script.py")
        .clone()
}

#[test]
fn loads_official_level_curve() {
    let levels = LevelTable::from_table(&real_table());
    // `actorexp.cse` 124 行 = 2 行表头 + 122 行数据，NO 1..122 对应 Level 0..121。
    // 等级是 0 基（客户端 selector 4 也是 0 基，显示时才 +1），所以最高内部等级是 121。
    assert_eq!(levels.len(), 122, "官方表 122 行数据（Level 0..=121）");
    assert_eq!(levels.max_level(), 121);
    assert_eq!(levels.threshold(0), Some(0));
    assert_eq!(levels.threshold(1), Some(80));
    assert_eq!(levels.threshold(2), Some(190));
    assert_eq!(levels.threshold(3), Some(360));
    assert_eq!(levels.money_limits(1), (99_999_999, 99_999_999));
}

#[test]
fn switching_curve_column_changes_threshold() {
    let table = real_table();
    let by_exp = LevelTable::from_table(&table);
    let by_limit = LevelTable::from_table(&table).with_column(LevelCurve::ExpLimit);
    assert_eq!(by_exp.threshold(1), Some(80));
    assert_eq!(by_limit.threshold(1), Some(1190));
}

#[test]
fn one_short_of_threshold_stays_at_level_zero() {
    let levels = LevelTable::from_table(&real_table());
    let outcome = levels.apply(0, 0, 79);
    assert!(!outcome.leveled_up());
    assert_eq!(outcome.to_level, 0);
    assert_eq!(outcome.remaining_to_next(), 1);
}

#[test]
fn reaching_threshold_levels_up_once() {
    let levels = LevelTable::from_table(&real_table());
    let outcome = levels.apply(0, 0, 80);
    assert!(outcome.leveled_up());
    assert_eq!(outcome.to_level, 1);
    assert_eq!(outcome.gained_levels, 1);
}

#[test]
fn large_gain_crosses_several_levels() {
    let levels = LevelTable::from_table(&real_table());
    // 3 级门槛 360，一次给 360 应当连升到 3 级。
    let outcome = levels.apply(0, 0, 360);
    assert_eq!(outcome.to_level, 3);
    assert_eq!(outcome.gained_levels, 3);
}

#[test]
fn actor_data_levels_up_against_official_curve() {
    let levels = LevelTable::from_table(&real_table());
    let mut record = SActorUpdate_Set::default();
    record.lUserID = 1;
    record.lActorID = 2;
    record.lExploitLevel = 0;
    record.lExploitAll = 0;
    let mut actor = ActorData::from_record(record);

    assert_eq!(actor.level(), 0);
    let outcome = actor.add_experience(80, &levels);
    assert!(outcome.leveled_up());
    assert_eq!(actor.level(), 1);
    assert_eq!(actor.experience(), 80);
    // 记录同步写回，存档时才不会丢
    // packed struct 字段不能直接取引用（E0793），先按值拷出来。
    let record_level = actor.record().lExploitLevel;
    let record_experience = actor.record().lExploitAll;
    assert_eq!(record_level, 1);
    assert_eq!(record_experience, 80);
}

#[test]
fn money_cap_uses_official_level_limit() {
    let levels = LevelTable::from_table(&real_table());
    let mut record = SActorUpdate_Set::default();
    record.lExploitLevel = 1;
    record.lHoldMoney = 0;
    let mut actor = ActorData::from_record(record);
    let gained = actor.add_held_money(200_000_000, &levels);
    assert_eq!(gained, 99_999_999, "1 级上限 99,999,999");
    assert_eq!(actor.held_money(), 99_999_999);
}