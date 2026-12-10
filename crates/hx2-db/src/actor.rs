//! 角色表 DAO：SActorUpdate_Set（DBStruct.h:838，2537 字节）<-> actors 表。
//!
//! 表里 49 列 = 契约的 49 个字段，顺序与 DBStruct.h 一致，方便对着源码核偏移。
//! C 侧的对应关系：
//!   REQUESTID_ACTOR_UPDATE -> CRunStateSink::UnLockActor 之前的一次存档（SActorUpdate_Set）
//!   REQUESTID_ACTOR_LOGIN  -> GetLoginData 拼 SActorLogin_Get（2661 字节）
//!   REQUESTID_ACTOR_GET    -> 选角列表（SAreaGetActor，逐项 SActorGet_GetSet）
//!
//! 存档语义照 C：一次 UPDATE 就是整行覆盖。C 的 DBProxy 是“收到 2537 字节整包就整行
//! UPDATE”，不是按字段增量；这里也用 ON CONFLICT DO UPDATE 整行覆盖，
//! 但**不能**用 REPLACE INTO —— 那等于 DELETE+INSERT，会顺着 ON DELETE CASCADE
//! 把该角色的物品全删掉。

use hx2_proto::contracts_db::{SActorGet_GetSet, SActorLogin_Get, SActorUpdate_Set};
use rusqlite::{params, OptionalExtension};

use crate::{text_to_fixed_bytes, DbResult, Database};

/// 整行覆盖写。actor_id 已存在就 UPDATE，不存在就 INSERT。
pub fn save(database: &Database, record: &SActorUpdate_Set) -> DbResult<()> {
    let name = record.szName;
    let batt_skill_buffer = record.BattSkillBuffer;
    let live_skill_buffer = record.LiveSkillBuffer;
    let status_buffer = record.StatusBuffer;
    let cold_time_buffer = record.ColdTimeBuffer;
    let shortcut_buffer = record.ShortCutBuffer;
    let bags_buffer = record.BagsBuffer;
    let con_skill_buffer = record.ConSkillBuffer;
    let check_buffer = record.CheckBuffer;
    let pet_buffer = record.PetBuffer;
    let bag_goods_buffer = record.BagGoodsBuffer;
    let vehical_buffer = record.VehicalBuffer;
    let key_prop_buffer = record.KeyPropBuffer;
    let appear_res = record.AppearRes;
    let other_buff = record.OtherBuff;
    let reserve_buff = record.ReserveBuff;
    let rank_buff = record.RankBuff;

    database.connection().execute(
        "INSERT INTO actors (user_id, actor_id, name, sex, camp_id, face_id, hair_style, clan_id,
         cur_map_id, cur_map_loc_x, cur_map_loc_y, back_map_id, back_map_loc_x, back_map_loc_y,
         hold_money, ware_money, home_money, cur_hp, cur_pw, cur_je, exploit_level, exploit_all,
         batt_skill_buffer, live_skill_buffer, status_buffer, cold_time_buffer, shortcut_buffer,
         bags_buffer, con_skill_buffer, check_buffer, pet_buffer, bag_goods_buffer,
         vehical_buffer, key_prop_buffer, config, gm_purview, last_time, new_mail,
         appear_res, other_buff, point, land_num, level_time, battle_power, reserve_buff,
         shopping_money, create_time, pay_flag, rank_buff)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
                 ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34,
                 ?35, ?36, ?37, ?38, ?39, ?40, ?41, ?42, ?43, ?44, ?45, ?46, ?47, ?48, ?49)
         ON CONFLICT(actor_id) DO UPDATE SET
         user_id = excluded.user_id, sex = excluded.sex, camp_id = excluded.camp_id,
         face_id = excluded.face_id, hair_style = excluded.hair_style, clan_id = excluded.clan_id,
         cur_map_id = excluded.cur_map_id, cur_map_loc_x = excluded.cur_map_loc_x,
         cur_map_loc_y = excluded.cur_map_loc_y, back_map_id = excluded.back_map_id,
         back_map_loc_x = excluded.back_map_loc_x, back_map_loc_y = excluded.back_map_loc_y,
         hold_money = excluded.hold_money, ware_money = excluded.ware_money,
         home_money = excluded.home_money, cur_hp = excluded.cur_hp, cur_pw = excluded.cur_pw,
         cur_je = excluded.cur_je, exploit_level = excluded.exploit_level,
         exploit_all = excluded.exploit_all, batt_skill_buffer = excluded.batt_skill_buffer,
         live_skill_buffer = excluded.live_skill_buffer, status_buffer = excluded.status_buffer,
         cold_time_buffer = excluded.cold_time_buffer, shortcut_buffer = excluded.shortcut_buffer,
         bags_buffer = excluded.bags_buffer, con_skill_buffer = excluded.con_skill_buffer,
         check_buffer = excluded.check_buffer, pet_buffer = excluded.pet_buffer,
         bag_goods_buffer = excluded.bag_goods_buffer, vehical_buffer = excluded.vehical_buffer,
         key_prop_buffer = excluded.key_prop_buffer, config = excluded.config,
         gm_purview = excluded.gm_purview, last_time = excluded.last_time,
         new_mail = excluded.new_mail, appear_res = excluded.appear_res,
         other_buff = excluded.other_buff, point = excluded.point, land_num = excluded.land_num,
         level_time = excluded.level_time, battle_power = excluded.battle_power,
         reserve_buff = excluded.reserve_buff, shopping_money = excluded.shopping_money,
         create_time = excluded.create_time, pay_flag = excluded.pay_flag,
         rank_buff = excluded.rank_buff",
        params![
            record.lUserID as i64,
            record.lActorID as i64,
            &name[..],
            record.lSex as i64,
            record.lCampID as i64,
            record.lFaceID as i64,
            record.lHairStyle as i64,
            record.lClanID as i64,
            record.lCurMapID as i64,
            record.lCurMapLocX as i64,
            record.lCurMapLocY as i64,
            record.lBackMapID as i64,
            record.lBackMapLocX as i64,
            record.lBackMapLocY as i64,
            record.lHoldMoney as i64,
            record.lWareMoney as i64,
            record.lHomeMoney as i64,
            record.lCurHP as i64,
            record.lCurPW as i64,
            record.lCurJE as i64,
            record.lExploitLevel as i64,
            record.lExploitAll as i64,
            &batt_skill_buffer[..],
            &live_skill_buffer[..],
            &status_buffer[..],
            &cold_time_buffer[..],
            &shortcut_buffer[..],
            &bags_buffer[..],
            &con_skill_buffer[..],
            &check_buffer[..],
            &pet_buffer[..],
            &bag_goods_buffer[..],
            &vehical_buffer[..],
            &key_prop_buffer[..],
            record.lConfig as i64,
            record.lGMPurview as i64,
            record.lLastTime as i64,
            record.lNewMail as i64,
            &appear_res[..],
            &other_buff[..],
            record.lPoint as i64,
            record.lLandNum as i64,
            record.lLevelTime as i64,
            record.lBattlePower as i64,
            &reserve_buff[..],
            record.lShoppingMoney as i64,
            record.lCreateTime as i64,
            record.lPayFlag as i64,
            &rank_buff[..],
        ],
    )?;
    Ok(())
}

/// 载入整行（对应 C 的 SActorUpdate_Set 读取）。
pub fn load(database: &Database, actor_id: i32) -> DbResult<Option<SActorUpdate_Set>> {
    let mut statement = database.connection().prepare_cached(
        "SELECT user_id, actor_id, name, sex, camp_id, face_id, hair_style, clan_id,
                cur_map_id, cur_map_loc_x, cur_map_loc_y, back_map_id, back_map_loc_x,
                back_map_loc_y, hold_money, ware_money, home_money, cur_hp, cur_pw, cur_je,
                exploit_level, exploit_all, batt_skill_buffer, live_skill_buffer, status_buffer,
                cold_time_buffer, shortcut_buffer, bags_buffer, con_skill_buffer, check_buffer,
                pet_buffer, bag_goods_buffer, vehical_buffer, key_prop_buffer, config,
                gm_purview, last_time, new_mail, appear_res, other_buff, point, land_num,
                level_time, battle_power, reserve_buff, shopping_money, create_time, pay_flag,
                rank_buff
           FROM actors WHERE actor_id = ?1",
    )?;
    let row = statement.query_row(params![actor_id], read_actor_row).optional()?;
    Ok(row)
}

fn read_actor_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SActorUpdate_Set> {
    let name: Vec<u8> = row.get(2)?;
    let batt_skill_buffer: Vec<u8> = row.get(22)?;
    let live_skill_buffer: Vec<u8> = row.get(23)?;
    let status_buffer: Vec<u8> = row.get(24)?;
    let cold_time_buffer: Vec<u8> = row.get(25)?;
    let shortcut_buffer: Vec<u8> = row.get(26)?;
    let bags_buffer: Vec<u8> = row.get(27)?;
    let con_skill_buffer: Vec<u8> = row.get(28)?;
    let check_buffer: Vec<u8> = row.get(29)?;
    let pet_buffer: Vec<u8> = row.get(30)?;
    let bag_goods_buffer: Vec<u8> = row.get(31)?;
    let vehical_buffer: Vec<u8> = row.get(32)?;
    let key_prop_buffer: Vec<u8> = row.get(33)?;
    let appear_res: Vec<u8> = row.get(38)?;
    let other_buff: Vec<u8> = row.get(39)?;
    let reserve_buff: Vec<u8> = row.get(44)?;
    let rank_buff: Vec<u8> = row.get(48)?;

    let mut record = SActorUpdate_Set::default();
    record.lUserID = row.get::<_, i64>(0)? as i32;
    record.lActorID = row.get::<_, i64>(1)? as i32;
    copy_into(&name, &mut record.szName);
    record.lSex = row.get::<_, i64>(3)? as u8;
    record.lCampID = row.get::<_, i64>(4)? as u8;
    record.lFaceID = row.get::<_, i64>(5)? as u8;
    record.lHairStyle = row.get::<_, i64>(6)? as u8;
    record.lClanID = row.get::<_, i64>(7)? as i32;
    record.lCurMapID = row.get::<_, i64>(8)? as i16;
    record.lCurMapLocX = row.get::<_, i64>(9)? as i16;
    record.lCurMapLocY = row.get::<_, i64>(10)? as i16;
    record.lBackMapID = row.get::<_, i64>(11)? as i16;
    record.lBackMapLocX = row.get::<_, i64>(12)? as i16;
    record.lBackMapLocY = row.get::<_, i64>(13)? as i16;
    record.lHoldMoney = row.get::<_, i64>(14)? as i32;
    record.lWareMoney = row.get::<_, i64>(15)? as i32;
    record.lHomeMoney = row.get::<_, i64>(16)? as i32;
    // lCurHP / lCurPW 是 u16（0..65535）：120 级满词条血量超 i16 上限，
    // 见 tools/rustgen/gen_contracts.py 的 FIELD_TYPE_OVERRIDE。
    record.lCurHP = row.get::<_, i64>(17)?.clamp(0, i64::from(u16::MAX)) as u16;
    record.lCurPW = row.get::<_, i64>(18)?.clamp(0, i64::from(u16::MAX)) as u16;
    record.lCurJE = row.get::<_, i64>(19)? as i16;
    record.lExploitLevel = row.get::<_, i64>(20)? as u8;
    record.lExploitAll = row.get::<_, i64>(21)? as i32;
    copy_into(&batt_skill_buffer, &mut record.BattSkillBuffer);
    copy_into(&live_skill_buffer, &mut record.LiveSkillBuffer);
    copy_into(&status_buffer, &mut record.StatusBuffer);
    copy_into(&cold_time_buffer, &mut record.ColdTimeBuffer);
    copy_into(&shortcut_buffer, &mut record.ShortCutBuffer);
    copy_into(&bags_buffer, &mut record.BagsBuffer);
    copy_into(&con_skill_buffer, &mut record.ConSkillBuffer);
    copy_into(&check_buffer, &mut record.CheckBuffer);
    copy_into(&pet_buffer, &mut record.PetBuffer);
    copy_into(&bag_goods_buffer, &mut record.BagGoodsBuffer);
    copy_into(&vehical_buffer, &mut record.VehicalBuffer);
    copy_into(&key_prop_buffer, &mut record.KeyPropBuffer);
    record.lConfig = row.get::<_, i64>(34)? as i32;
    record.lGMPurview = row.get::<_, i64>(35)? as i32;
    record.lLastTime = row.get::<_, i64>(36)? as i32;
    record.lNewMail = row.get::<_, i64>(37)? as u8;
    copy_into(&appear_res, &mut record.AppearRes);
    copy_into(&other_buff, &mut record.OtherBuff);
    record.lPoint = row.get::<_, i64>(40)? as i32;
    record.lLandNum = row.get::<_, i64>(41)? as u8;
    record.lLevelTime = row.get::<_, i64>(42)? as i32;
    record.lBattlePower = row.get::<_, i64>(43)? as i32;
    copy_into(&reserve_buff, &mut record.ReserveBuff);
    record.lShoppingMoney = row.get::<_, i64>(45)? as i32;
    record.lCreateTime = row.get::<_, i64>(46)? as i32;
    record.lPayFlag = row.get::<_, i64>(47)? as i32;
    copy_into(&rank_buff, &mut record.RankBuff);
    Ok(record)
}

fn copy_into<const N: usize>(source: &[u8], target: &mut [u8; N]) {
    target.fill(0);
    let length = source.len().min(N);
    target[..length].copy_from_slice(&source[..length]);
}

/// 把整行转成登录包结构（对应 CRunStateSink::GetLoginData 的逐字段搬运）。
pub fn to_login_packet(record: &SActorUpdate_Set) -> SActorLogin_Get {
    let mut packet = SActorLogin_Get::default();
    packet.lReturn = 1;
    packet.szName = record.szName;
    packet.lSex = record.lSex;
    packet.lCampID = record.lCampID;
    packet.lFaceID = record.lFaceID;
    packet.lHairStyle = record.lHairStyle;
    packet.lClanID = record.lClanID;
    packet.lCurMapID = record.lCurMapID;
    packet.lCurMapLocX = record.lCurMapLocX;
    packet.lCurMapLocY = record.lCurMapLocY;
    packet.lBackMapID = record.lBackMapID;
    packet.lBackMapLocX = record.lBackMapLocX;
    packet.lBackMapLocY = record.lBackMapLocY;
    packet.lHoldMoney = record.lHoldMoney;
    packet.lWareMoney = record.lWareMoney;
    packet.lHomeMoney = record.lHomeMoney;
    packet.lCurHP = record.lCurHP;
    packet.lCurPW = record.lCurPW;
    packet.lCurJE = record.lCurJE;
    packet.lExploitLevel = record.lExploitLevel;
    packet.lExploitAll = record.lExploitAll;
    packet.BattSkillBuffer = record.BattSkillBuffer;
    packet.LiveSkillBuffer = record.LiveSkillBuffer;
    packet.StatusBuffer = record.StatusBuffer;
    packet.ColdTimeBuffer = record.ColdTimeBuffer;
    packet.ShortCutBuffer = record.ShortCutBuffer;
    packet.BagsBuffer = record.BagsBuffer;
    packet.ConSkillBuffer = record.ConSkillBuffer;
    packet.CheckBuffer = record.CheckBuffer;
    packet.PetBuffer = record.PetBuffer;
    packet.BagGoodsBuffer = record.BagGoodsBuffer;
    packet.VehicalBuffer = record.VehicalBuffer;
    packet.KeyPropBuffer = record.KeyPropBuffer;
    packet.lConfig = record.lConfig;
    packet.lGMPurview = record.lGMPurview;
    packet.lLastTime = record.lLastTime;
    packet.lNewMail = record.lNewMail;
    packet.AppearRes = record.AppearRes;
    packet.OtherBuff = record.OtherBuff;
    packet.lPoint = record.lPoint;
    packet.lLandNum = record.lLandNum;
    packet.lLevelTime = record.lLevelTime;
    packet.lBattlePower = record.lBattlePower;
    packet.ReserveBuff = record.ReserveBuff;
    packet.lShoppingMoney = record.lShoppingMoney;
    packet.lCreateTime = record.lCreateTime;
    packet.lPayFlag = record.lPayFlag;
    packet.RankBuff = record.RankBuff;
    packet
}

/// 一个账号下的角色列表（对应 SAreaGetActor 的逐项 SActorGet_GetSet）。
pub fn list_brief(database: &Database, user_id: i32) -> DbResult<Vec<SActorGet_GetSet>> {
    let mut statement = database.connection().prepare_cached(
        "SELECT name, actor_id, sex, camp_id, face_id, hair_style, exploit_level,
                cur_map_id, back_map_id, appear_res, other_buff, pay_flag
           FROM actors WHERE user_id = ?1 ORDER BY actor_id",
    )?;
    let rows = statement.query_map(params![user_id], |row| {
        let name: Vec<u8> = row.get(0)?;
        let appear_res: Vec<u8> = row.get(9)?;
        let other_buff: Vec<u8> = row.get(10)?;
        let mut brief = SActorGet_GetSet::default();
        copy_into(&name, &mut brief.szName);
        brief.lActorID = row.get::<_, i64>(1)? as i32;
        brief.lSex = row.get::<_, i64>(2)? as u8;
        brief.lCampID = row.get::<_, i64>(3)? as u8;
        brief.lFaceID = row.get::<_, i64>(4)? as u8;
        brief.lHairStyle = row.get::<_, i64>(5)? as u8;
        brief.lExploitLevel = row.get::<_, i64>(6)? as u8;
        brief.lMapID = row.get::<_, i64>(7)? as i16;
        brief.lBackMapID = row.get::<_, i64>(8)? as i16;
        copy_into(&appear_res, &mut brief.AppearRes);
        copy_into(&other_buff, &mut brief.OtherBuff);
        brief.lFlag = row.get::<_, i64>(11)? as i32;
        Ok(brief)
    })?;
    let mut result = Vec::new();
    for item in rows {
        result.push(item?);
    }
    Ok(result)
}

/// 角色名是否已被占用。actors.name 有唯一索引，建号前先查一次是为了给出
/// 「名字重复」这种能看懂的报错，而不是把 SQLite 的约束冲突原样抛上去。
pub fn name_exists(database: &Database, name: &str) -> DbResult<bool> {
    let count: i64 = database.connection().query_row(
        "SELECT COUNT(*) FROM actors WHERE name = ?1",
        params![name.as_bytes()],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn count_by_user(database: &Database, user_id: i32) -> DbResult<i64> {
    database.connection().query_row(
        "SELECT COUNT(*) FROM actors WHERE user_id = ?1",
        params![user_id],
        |row| row.get(0),
    )
}

/// 下发的角色 id：全表最大 + 1（C 侧由 DBProxy 分配，这里只保证不撞）。
pub fn next_actor_id(database: &Database) -> DbResult<i32> {
    let maximum: Option<i64> = database
        .connection()
        .query_row("SELECT MAX(actor_id) FROM actors", [], |row| row.get(0))?;
    Ok(maximum.unwrap_or(0) as i32 + 1)
}

/// 删角色。goods 随外键级联删除（依赖 Database 打开时设的 PRAGMA foreign_keys = ON）。
pub fn delete(database: &Database, actor_id: i32) -> DbResult<usize> {
    database.connection().execute("DELETE FROM actors WHERE actor_id = ?1", params![actor_id])
}

/// 新建角色的最小样本：只有名字/性别/出生点，其余走默认。
pub fn new_actor(user_id: i32, actor_id: i32, name: &str, sex: u8, map_id: i16,
                 loc_x: i16, loc_y: i16) -> SActorUpdate_Set {
    let mut record = SActorUpdate_Set::default();
    record.lUserID = user_id;
    record.lActorID = actor_id;
    text_to_fixed_bytes(name, &mut record.szName);
    record.lSex = sex;
    record.lCurMapID = map_id;
    record.lCurMapLocX = loc_x;
    record.lCurMapLocY = loc_y;
    record.lBackMapID = map_id;
    record.lBackMapLocX = loc_x;
    record.lBackMapLocY = loc_y;
    record.lCurHP = 100;
    record.lCurPW = 100;
    record.lCurJE = 100;
    record.lExploitLevel = 1;
    record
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
    use crate::user;

    fn account(database: &Database) -> i32 {
        let mut account = hx2_proto::contracts_db::SAreaUserAdd_Set::default();
        account.lUserID = 1001;
        crate::text_to_fixed_bytes("testuser", &mut account.UserName);
        user::create(database, &account).unwrap();
        1001
    }

    #[test]
    fn save_then_load_round_trips_every_field() {
        let database = memory_database();
        let user_id = account(&database);
        let mut record = new_actor(user_id, 5001, "剑客", 1, 12, 340, 560);
        record.lClanID = 77;
        record.lHoldMoney = 123456;
        record.lWareMoney = 999;
        record.lHomeMoney = 5;
        record.lExploitAll = 4096;
        record.BattSkillBuffer[0] = 0x11;
        record.BattSkillBuffer[307] = 0x22;
        record.LiveSkillBuffer[409] = 0x33;
        record.PetBuffer[0] = 0x44;
        record.RankBuff[59] = 0x55;
        record.ReserveBuff[127] = 0x66;
        record.lConfig = 0x7FFF;
        record.lGMPurview = 3;
        record.lPayFlag = 1;
        save(&database, &record).unwrap();

        let loaded = load(&database, 5001).unwrap().expect("角色应存在");
        assert_eq!(field!(loaded, lUserID), user_id);
        assert_eq!(field!(loaded, lActorID), 5001);
        assert_eq!(crate::fixed_bytes_to_text(&loaded.szName), "剑客");
        assert_eq!(field!(loaded, lSex), 1);
        assert_eq!(field!(loaded, lCurMapID), 12);
        assert_eq!(field!(loaded, lCurMapLocX), 340);
        assert_eq!(field!(loaded, lCurMapLocY), 560);
        assert_eq!(field!(loaded, lClanID), 77);
        assert_eq!(field!(loaded, lHoldMoney), 123456);
        assert_eq!(field!(loaded, lWareMoney), 999);
        assert_eq!(field!(loaded, lHomeMoney), 5);
        assert_eq!(field!(loaded, lExploitAll), 4096);
        assert_eq!(field!(loaded, lCurHP), 100);
        assert_eq!(field!(loaded, BattSkillBuffer)[0], 0x11);
        assert_eq!(field!(loaded, BattSkillBuffer)[307], 0x22);
        assert_eq!(field!(loaded, BattSkillBuffer)[1], 0);
        assert_eq!(field!(loaded, LiveSkillBuffer)[409], 0x33);
        assert_eq!(field!(loaded, PetBuffer)[0], 0x44);
        assert_eq!(field!(loaded, RankBuff)[59], 0x55);
        assert_eq!(field!(loaded, ReserveBuff)[127], 0x66);
        assert_eq!(field!(loaded, lConfig), 0x7FFF);
        assert_eq!(field!(loaded, lGMPurview), 3);
        assert_eq!(field!(loaded, lPayFlag), 1);
    }

    #[test]
    fn saving_again_overwrites_instead_of_duplicating() {
        let database = memory_database();
        let user_id = account(&database);
        let mut record = new_actor(user_id, 5001, "法师", 0, 3, 10, 20);
        save(&database, &record).unwrap();
        record.lCurMapID = 30;
        record.lHoldMoney = 42;
        save(&database, &record).unwrap();
        assert_eq!(count_by_user(&database, user_id).unwrap(), 1);
        let loaded = load(&database, 5001).unwrap().unwrap();
        assert_eq!(field!(loaded, lCurMapID), 30);
        assert_eq!(field!(loaded, lHoldMoney), 42);
    }

    #[test]
    fn login_packet_drops_account_and_actor_id_but_keeps_the_rest() {
        let database = memory_database();
        let user_id = account(&database);
        let mut record = new_actor(user_id, 5001, "道士", 0, 7, 100, 200);
        record.lClanID = 9;
        record.CheckBuffer[7] = 0xEE;
        save(&database, &record).unwrap();
        let loaded = load(&database, 5001).unwrap().unwrap();
        let packet = to_login_packet(&loaded);
        assert_eq!(field!(packet, lReturn), 1);
        assert_eq!(crate::fixed_bytes_to_text(&packet.szName), "道士");
        assert_eq!(field!(packet, lCurMapID), 7);
        assert_eq!(field!(packet, lClanID), 9);
        assert_eq!(field!(packet, CheckBuffer)[7], 0xEE);
        // 2661 - 140 = 2521 的差值来自去掉 lUserID/lActorID 两个字段、加上 lReturn/szDes
        assert_eq!(std::mem::size_of::<SActorLogin_Get>(), 2661);
    }

    #[test]
    fn list_brief_returns_every_actor_of_the_account_in_id_order() {
        let database = memory_database();
        let user_id = account(&database);
        let mut other = hx2_proto::contracts_db::SAreaUserAdd_Set::default();
        other.lUserID = 1002;
        crate::text_to_fixed_bytes("other", &mut other.UserName);
        user::create(&database, &other).unwrap();

        save(&database, &new_actor(user_id, 5002, "第二个", 1, 1, 1, 1)).unwrap();
        save(&database, &new_actor(user_id, 5001, "第一个", 1, 2, 2, 2)).unwrap();
        save(&database, &new_actor(1002, 6001, "别人的", 1, 3, 3, 3)).unwrap();

        let briefs = list_brief(&database, user_id).unwrap();
        assert_eq!(briefs.len(), 2);
        assert_eq!(field!(briefs[0], lActorID), 5001);
        assert_eq!(field!(briefs[1], lActorID), 5002);
        assert_eq!(crate::fixed_bytes_to_text(&briefs[0].szName), "第一个");
        assert_eq!(field!(briefs[0], lMapID), 2);
        assert_eq!(count_by_user(&database, 1002).unwrap(), 1);
    }

    #[test]
    fn next_actor_id_starts_at_one_and_follows_the_maximum() {
        let database = memory_database();
        let user_id = account(&database);
        assert_eq!(next_actor_id(&database).unwrap(), 1);
        save(&database, &new_actor(user_id, 41, "甲", 1, 1, 1, 1)).unwrap();
        assert_eq!(next_actor_id(&database).unwrap(), 42);
        save(&database, &new_actor(user_id, 5000, "乙", 1, 1, 1, 1)).unwrap();
        assert_eq!(next_actor_id(&database).unwrap(), 5001);
    }

    #[test]
    fn delete_removes_only_that_actor() {
        let database = memory_database();
        let user_id = account(&database);
        save(&database, &new_actor(user_id, 5001, "甲", 1, 1, 1, 1)).unwrap();
        save(&database, &new_actor(user_id, 5002, "乙", 1, 1, 1, 1)).unwrap();
        assert_eq!(delete(&database, 5001).unwrap(), 1);
        assert!(load(&database, 5001).unwrap().is_none());
        assert!(load(&database, 5002).unwrap().is_some());
    }

    #[test]
    fn unknown_actor_is_none() {
        let database = memory_database();
        assert!(load(&database, 12345).unwrap().is_none());
    }
}
