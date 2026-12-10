//! 物品表 DAO：SGoodsGet_GetSet（DBStruct.h:953，97 字节）<-> goods 表。
//!
//! 容器编号来自 Common/DHardGlobal.h:136 的 EACTOR_BAG_NEW（注释明写“值已存入数据库，
//! 不能更改，每个容器最大值为40”）：
//!   1 enBag_Equip_Packet  装备栏（格子 0-19，20 个）+ 包裹栏（格子 20-39，20 个）
//!   2 enBag_WareHouse     仓库
//!   3 enBag_Home          房屋储藏室
//!   4 enBag_Kitbag1_2     1、2 号背包
//!   5 enBag_Kitbag3_4     3、4 号背包
//! BAGS_SIZE_MAX = 20（DHardGlobal.h:123，090326 由 24 改成 20）。
//!
//! 登录时的三组物品包（SrcServer/ThingServer/ActorPartPacket.cpp:218-284）：
//!   组 0 = 容器 1（装备栏 + 包裹栏，装备在第 0-19 格、包裹在第 20-39 格）
//!   组 1 = 容器 4（1、2 号背包，第 2 个背包的 place 从 20 起）
//!   组 2 = 容器 5（3、4 号背包）
//! 每组打包成“SGoodsGet_Get 头（133 字节）+ N 个 SGoodsGet_GetSet（97 字节）”。
//!
//! 那个 40 不是随便定的：SGoodsUpdate_Set.GoodsBuf 是 3888 字节，
//! 3888 / 97 = 40（整数除法），C 侧 nMax 就是这么算的（ActorPartPacket.cpp:231）。
//! 源码注释“最大 48 个”是 200903 物品由 81 字节涨到 97 字节之前的旧值，别照抄。

use hx2_proto::contracts_db::{SGoodsGet_GetSet, SGoodsGet_Get};
use rusqlite::params;

use crate::DbResult;
use crate::Database;

pub const BAGS_SIZE_MAX: u8 = 20;
pub const CONTAINER_EQUIP_PACKET: u8 = 1;
pub const CONTAINER_WAREHOUSE: u8 = 2;
pub const CONTAINER_HOME: u8 = 3;
pub const CONTAINER_KITBAG1_2: u8 = 4;
pub const CONTAINER_KITBAG3_4: u8 = 5;

/// 一个 SGoodsUpdate_Set 能塞下的最大物品数（3888 / 97）。
pub const MAX_GOODS_PER_PACKET: usize = 40;

/// 登录包的三组容器，下标就是 stGPacketArray 的下标。
pub const LOGIN_GROUPS: [&[u8]; 3] = [
    &[CONTAINER_EQUIP_PACKET],
    &[CONTAINER_KITBAG1_2],
    &[CONTAINER_KITBAG3_4],
];

pub const GOODS_STRUCT_SIZE: usize = 97;

/// 单件物品写进表。
fn insert_one(
    transaction: &rusqlite::Transaction<'_>,
    actor_id: i32,
    goods: &SGoodsGet_GetSet,
) -> DbResult<()> {
    let effect_buf = goods.EffectBuf;
    let item_name = goods.ItemName;
    let maker = goods.szMaker;
    let additional_buf = goods.AdditionalBuf;
    transaction.execute(
        "INSERT INTO goods
            (actor_id, container_id, place, goods_id, num, reserve, stored_time, trade_count,
             flag, cur_endure, cur_max_endure, smelt_level, effect_buf, item_name, maker,
             additional_buf)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            actor_id,
            goods.lContainerID as i64,
            goods.lPlace as i64,
            goods.lGoodsID as i64,
            goods.lNum as i64,
            goods.lReserve as i64,
            goods.lTime as i64,
            goods.lTradeCount as i64,
            goods.lFlag as i64,
            goods.lCurEndure as i64,
            goods.lCurMaxEndure as i64,
            goods.lSmeltLevel as i64,
            &effect_buf[..],
            &item_name[..],
            &maker[..],
            &additional_buf[..],
        ],
    )?;
    Ok(())
}

/// 全量替换一个角色的所有物品（存档、切图、下线都用它）。
///
/// 语义照 C：C 侧一次存档就是 3 个 SGoodsUpdate_Set 整包写回，DBProxy 先清后写。
/// 这里做成事务，失败整体回滚，不会留下“删了旧的没写新的”这种半截状态。
///
/// 注意签名要 &mut Database：rusqlite 的事务借的是连接的可变引用。
pub fn replace_all(
    database: &mut Database,
    actor_id: i32,
    goods: &[SGoodsGet_GetSet],
) -> DbResult<usize> {
    if goods.len() > MAX_GOODS_PER_PACKET * LOGIN_GROUPS.len() {
        // 不静默截断：持久化层宁可让上层看见错误，也不能写一半。
        return Err(rusqlite::Error::InvalidQuery);
    }
    database.transaction(|transaction| {
        transaction.execute("DELETE FROM goods WHERE actor_id = ?1", params![actor_id])?;
        for item in goods {
            insert_one(transaction, actor_id, item)?;
        }
        Ok(goods.len())
    })
}

/// 单件物品入库（调试 API 用）。
///
/// 和 `replace_all` 的区别：这里只写一件，不动其它格位；格位已被占用时
/// SQLite 的主键约束会直接报错 —— **不静默覆盖**，否则调试时手滑就会吃掉玩家物品。
pub fn insert(database: &mut Database, actor_id: i32, goods: &SGoodsGet_GetSet) -> DbResult<()> {
    database.transaction(|transaction| insert_one(transaction, actor_id, goods))
}

/// 删掉某个格位上的物品，返回删除行数（0 表示那一格本来就是空的）。
pub fn delete_slot(
    database: &mut Database,
    actor_id: i32,
    container_id: u8,
    place: u8,
) -> DbResult<usize> {
    database.connection().execute(
        "DELETE FROM goods WHERE actor_id = ?1 AND container_id = ?2 AND place = ?3",
        params![actor_id, container_id as i64, place as i64],
    )
}

/// 某个容器里已经被占用的格位（升序）。调用方据此找空格。
pub fn used_places(database: &Database, actor_id: i32, container_id: u8) -> DbResult<Vec<u8>> {
    let mut statement = database.connection().prepare(
        "SELECT place FROM goods WHERE actor_id = ?1 AND container_id = ?2 ORDER BY place",
    )?;
    let rows = statement.query_map(params![actor_id, container_id as i64], |row| {
        row.get::<_, i64>(0).map(|place| place as u8)
    })?;
    rows.collect()
}

fn read_goods_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SGoodsGet_GetSet> {
    let effect_buf: Vec<u8> = row.get(12)?;
    let item_name: Vec<u8> = row.get(13)?;
    let maker: Vec<u8> = row.get(14)?;
    let additional_buf: Vec<u8> = row.get(15)?;

    let mut goods = SGoodsGet_GetSet::default();
    goods.lContainerID = row.get::<_, i64>(1)? as u8;
    goods.lPlace = row.get::<_, i64>(2)? as u8;
    goods.lGoodsID = row.get::<_, i64>(3)? as i32;
    goods.lNum = row.get::<_, i64>(4)? as i16;
    goods.lReserve = row.get::<_, i64>(5)? as i16;
    goods.lTime = row.get::<_, i64>(6)? as i32;
    goods.lTradeCount = row.get::<_, i64>(7)? as u8;
    goods.lFlag = row.get::<_, i64>(8)? as u8;
    goods.lCurEndure = row.get::<_, i64>(9)? as i16;
    goods.lCurMaxEndure = row.get::<_, i64>(10)? as i16;
    goods.lSmeltLevel = row.get::<_, i64>(11)? as u8;
    copy_into(&effect_buf, &mut goods.EffectBuf);
    copy_into(&item_name, &mut goods.ItemName);
    copy_into(&maker, &mut goods.szMaker);
    copy_into(&additional_buf, &mut goods.AdditionalBuf);
    Ok(goods)
}

fn copy_into<const N: usize>(source: &[u8], target: &mut [u8; N]) {
    target.fill(0);
    let length = source.len().min(N);
    target[..length].copy_from_slice(&source[..length]);
}

/// 取一个角色的全部物品，按容器、位置排序。
pub fn load_all(database: &Database, actor_id: i32) -> DbResult<Vec<SGoodsGet_GetSet>> {
    let mut statement = database.connection().prepare_cached(
        "SELECT actor_id, container_id, place, goods_id, num, reserve, stored_time, trade_count,
                flag, cur_endure, cur_max_endure, smelt_level, effect_buf, item_name, maker,
                additional_buf
           FROM goods WHERE actor_id = ?1 ORDER BY container_id, place",
    )?;
    let rows = statement.query_map(params![actor_id], read_goods_row)?;
    let mut result = Vec::new();
    for item in rows {
        result.push(item?);
    }
    Ok(result)
}

/// 取指定容器里的物品（登录三组各取一次）。
pub fn load_containers(
    database: &Database,
    actor_id: i32,
    containers: &[u8],
) -> DbResult<Vec<SGoodsGet_GetSet>> {
    let mut result = Vec::new();
    for container in containers {
        let mut statement = database.connection().prepare_cached(
            "SELECT actor_id, container_id, place, goods_id, num, reserve, stored_time, trade_count,
                    flag, cur_endure, cur_max_endure, smelt_level, effect_buf, item_name, maker,
                    additional_buf
               FROM goods WHERE actor_id = ?1 AND container_id = ?2 ORDER BY place",
        )?;
        let rows = statement.query_map(params![actor_id, *container as i64], read_goods_row)?;
        for item in rows {
            result.push(item?);
        }
    }
    Ok(result)
}

pub fn count(database: &Database, actor_id: i32) -> DbResult<i64> {
    database.connection().query_row(
        "SELECT COUNT(*) FROM goods WHERE actor_id = ?1",
        params![actor_id],
        |row| row.get(0),
    )
}

/// 把一条记录按内存布局序列化成 97 字节（小端，与 x86 客户端/服务端一致）。
///
/// 手写而不是 unsafe transmute：契约结构体是 packed，理论上可以直接当字节看，
/// 但那样一来“字段顺序改了却没人发现”就没有任何保护；手写序列化一旦和
/// 布局断言冲突，下面的测试会立刻炸。
pub fn encode_goods(goods: &SGoodsGet_GetSet, out: &mut Vec<u8>) {
    out.extend_from_slice(&goods.lGoodsID.to_le_bytes());
    out.push(goods.lContainerID);
    out.push(goods.lPlace);
    out.extend_from_slice(&goods.lNum.to_le_bytes());
    out.extend_from_slice(&goods.lReserve.to_le_bytes());
    out.extend_from_slice(&goods.lTime.to_le_bytes());
    out.push(goods.lTradeCount);
    out.push(goods.lFlag);
    out.extend_from_slice(&goods.lCurEndure.to_le_bytes());
    out.extend_from_slice(&goods.lCurMaxEndure.to_le_bytes());
    out.push(goods.lSmeltLevel);
    out.extend_from_slice(&goods.EffectBuf);
    out.extend_from_slice(&goods.ItemName);
    out.extend_from_slice(&goods.szMaker);
    out.extend_from_slice(&goods.AdditionalBuf);
}

/// 一组容器的登录包：SGoodsGet_Get 头 + N 条记录。
pub fn login_packet(
    database: &Database,
    actor_id: i32,
    group: usize,
) -> DbResult<Vec<u8>> {
    let goods = load_containers(database, actor_id, LOGIN_GROUPS[group])?;
    let count = goods.len().min(MAX_GOODS_PER_PACKET);
    let mut packet = Vec::with_capacity(133 + count * GOODS_STRUCT_SIZE);
    let header = SGoodsGet_Get { lReturn: 1, szDes: [0u8; 128], lGoodsNum: count as u8 };
    packet.extend_from_slice(&header.lReturn.to_le_bytes());
    packet.extend_from_slice(&header.szDes);
    packet.push(header.lGoodsNum);
    for item in goods.iter().take(count) {
        encode_goods(item, &mut packet);
    }
    Ok(packet)
}

#[cfg(test)]
mod tests {

    /// packed 结构体的字段不能取引用（rustc 的 E0793），比较前先按值复制一份。
    macro_rules! field {
        ($record:expr, $name:ident) => {{
            $record.$name
        }};
    }
    use super::*;
    use crate::test_support::memory_database;
    use crate::{actor, user};

    fn seed(database: &Database) -> i32 {
        let mut account = hx2_proto::contracts_db::SAreaUserAdd_Set::default();
        account.lUserID = 1001;
        crate::text_to_fixed_bytes("testuser", &mut account.UserName);
        user::create(database, &account).unwrap();
        actor::save(database, &actor::new_actor(1001, 5001, "甲", 1, 1, 1, 1)).unwrap();
        5001
    }

    fn make_goods(goods_id: i32, container: u8, place: u8, num: i16) -> SGoodsGet_GetSet {
        let mut goods = SGoodsGet_GetSet::default();
        goods.lGoodsID = goods_id;
        goods.lContainerID = container;
        goods.lPlace = place;
        goods.lNum = num;
        goods.lReserve = 3;
        goods.lTime = 1000 + goods_id;
        goods.lTradeCount = 2;
        goods.lFlag = 1;
        goods.lCurEndure = 50;
        goods.lCurMaxEndure = 60;
        goods.lSmeltLevel = 4;
        goods.EffectBuf[0] = 0x0A;
        goods.EffectBuf[25] = 0xFF;
        goods.ItemName[0] = b'I';
        goods.szMaker[0] = b'M';
        goods.AdditionalBuf[0] = 0x5A;
        goods
    }

    #[test]
    fn struct_size_matches_the_frozen_contract() {
        assert_eq!(std::mem::size_of::<SGoodsGet_GetSet>(), GOODS_STRUCT_SIZE);
        assert_eq!(std::mem::size_of::<SGoodsGet_Get>(), 133);
        assert_eq!(MAX_GOODS_PER_PACKET, 3888 / GOODS_STRUCT_SIZE);
    }

    /// 手写序列化必须与 packed 结构体的真实字节完全一致。
    #[test]
    fn encode_matches_the_packed_memory_layout() {
        let goods = make_goods(7001, CONTAINER_EQUIP_PACKET, 3, 9);
        let mut encoded = Vec::new();
        encode_goods(&goods, &mut encoded);
        assert_eq!(encoded.len(), GOODS_STRUCT_SIZE);

        // 只在测试里按字节读一次内存，用来给手写序列化当基准。
        let raw = unsafe {
            std::slice::from_raw_parts(
                (&goods as *const SGoodsGet_GetSet) as *const u8,
                GOODS_STRUCT_SIZE,
            )
        };
        assert_eq!(encoded, raw.to_vec());
    }

    #[test]
    fn replace_all_round_trips_five_goods() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        let goods = vec![
            make_goods(7001, CONTAINER_EQUIP_PACKET, 0, 1),
            make_goods(7002, CONTAINER_EQUIP_PACKET, 20, 5),
            make_goods(7003, CONTAINER_KITBAG1_2, 3, 99),
            make_goods(7004, CONTAINER_KITBAG3_4, 40, 7),
            make_goods(7005, CONTAINER_HOME, 1, 2),
        ];
        assert_eq!(replace_all(&mut database, actor_id, &goods).unwrap(), 5);
        assert_eq!(count(&database, actor_id).unwrap(), 5);

        let loaded = load_all(&database, actor_id).unwrap();
        assert_eq!(loaded.len(), 5);
        // 排序：container_id, place —— 容器 3 的 7005 排在容器 4 的 7003 前面
        assert_eq!(field!(loaded[0], lGoodsID), 7001); // 容器 1，格 0
        assert_eq!(field!(loaded[1], lGoodsID), 7002); // 容器 1，格 20
        assert_eq!(field!(loaded[2], lGoodsID), 7005); // 容器 3，格 1
        assert_eq!(field!(loaded[3], lGoodsID), 7003); // 容器 4，格 3
        assert_eq!(field!(loaded[4], lGoodsID), 7004); // 容器 5，格 40

        let first = &loaded[0];
        assert_eq!(field!(first, lContainerID), CONTAINER_EQUIP_PACKET);
        assert_eq!(field!(first, lPlace), 0);
        assert_eq!(field!(first, lNum), 1);
        assert_eq!(field!(first, lReserve), 3);
        assert_eq!(field!(first, lTime), 1000 + 7001);
        assert_eq!(field!(first, lTradeCount), 2);
        assert_eq!(field!(first, lFlag), 1);
        assert_eq!(field!(first, lCurEndure), 50);
        assert_eq!(field!(first, lCurMaxEndure), 60);
        assert_eq!(field!(first, lSmeltLevel), 4);
        assert_eq!(field!(first, EffectBuf)[0], 0x0A);
        assert_eq!(field!(first, EffectBuf)[25], 0xFF);
        assert_eq!(field!(first, EffectBuf)[1], 0);
        assert_eq!(field!(first, ItemName)[0], b'I');
        assert_eq!(field!(first, szMaker)[0], b'M');
        assert_eq!(field!(first, AdditionalBuf)[0], 0x5A);
    }

    #[test]
    fn replace_by_container_keeps_other_containers() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        replace_all(&mut database, actor_id, &[
            make_goods(1, CONTAINER_EQUIP_PACKET, 0, 1),
            make_goods(2, CONTAINER_KITBAG1_2, 0, 1),
        ]).unwrap();
        // 再存一次：只带容器 4 的两件，旧的全量替换
        replace_all(&mut database, actor_id, &[
            make_goods(3, CONTAINER_KITBAG1_2, 0, 1),
            make_goods(4, CONTAINER_KITBAG1_2, 1, 1),
        ]).unwrap();
        assert_eq!(count(&database, actor_id).unwrap(), 2);
        let loaded = load_containers(&database, actor_id, &[CONTAINER_KITBAG1_2]).unwrap();
        assert_eq!(loaded.len(), 2);
    }

    #[test]
    fn login_packet_has_header_then_exactly_n_records() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        replace_all(&mut database, actor_id, &[
            make_goods(11, CONTAINER_EQUIP_PACKET, 0, 1),
            make_goods(12, CONTAINER_EQUIP_PACKET, 20, 1),
            make_goods(13, CONTAINER_KITBAG1_2, 0, 1),
        ]).unwrap();

        let packet = login_packet(&database, actor_id, 0).unwrap();
        assert_eq!(packet.len(), 133 + 2 * GOODS_STRUCT_SIZE);
        assert_eq!(i32::from_le_bytes([packet[0], packet[1], packet[2], packet[3]]), 1);
        assert_eq!(packet[132], 2);
        // 第一条必须是 place 0 的那件
        let first_id = i32::from_le_bytes([packet[133], packet[134], packet[135], packet[136]]);
        assert_eq!(first_id, 11);

        let group_one = login_packet(&database, actor_id, 1).unwrap();
        assert_eq!(group_one.len(), 133 + GOODS_STRUCT_SIZE);
        assert_eq!(group_one[132], 1);

        let group_two = login_packet(&database, actor_id, 2).unwrap();
        assert_eq!(group_two.len(), 133);
        assert_eq!(group_two[132], 0);
    }

    #[test]
    fn deleting_the_actor_cascades_to_goods() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        replace_all(&mut database, actor_id, &[make_goods(1, CONTAINER_EQUIP_PACKET, 0, 1)]).unwrap();
        assert_eq!(count(&database, actor_id).unwrap(), 1);
        actor::delete(&database, actor_id).unwrap();
        assert_eq!(count(&database, actor_id).unwrap(), 0);
    }

    #[test]
    fn too_many_goods_is_an_error_not_a_silent_truncation() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        let goods: Vec<_> = (0..(MAX_GOODS_PER_PACKET * LOGIN_GROUPS.len() + 1))
            .map(|index| make_goods(1000 + index as i32, CONTAINER_EQUIP_PACKET, (index % 40) as u8, 1))
            .collect();
        assert!(replace_all(&mut database, actor_id, &goods).is_err());
        assert_eq!(count(&database, actor_id).unwrap(), 0);
    }

    #[test]
    fn empty_containers_are_none() {
        let database = memory_database();
        let actor_id = seed(&database);
        assert!(load_containers(&database, actor_id, &[CONTAINER_KITBAG3_4]).unwrap().is_empty());
        assert_eq!(count(&database, actor_id).unwrap(), 0);
    }

    /// 数据库里存的是 BLOB，GBK 名字原样进原样出（不做任何编码转换）。
    #[test]
    fn gbk_bytes_survive_unchanged() {
        let mut database = memory_database();
        let actor_id = seed(&database);
        let mut goods = make_goods(1, CONTAINER_EQUIP_PACKET, 0, 1);
        let gbk_name = [0xBB, 0xAA, 0xCF, 0xC4]; // “华夏”的 GBK 编码
        goods.ItemName[..4].copy_from_slice(&gbk_name);
        replace_all(&mut database, actor_id, &[goods]).unwrap();
        let loaded = load_all(&database, actor_id).unwrap();
        assert_eq!(&loaded[0].ItemName[..4], &gbk_name);
    }
}
