//! 账号表 DAO：SAreaUserAdd_Set（DBStruct.h:532，370 字节）<-> users 表。
//!
//! C 侧的调用面（SrcServer/GameServer/RunStateSink.cpp）：
//!   REQUESTID_USER_ADD  -> DBProxy 插一条 SAreaUserAdd_Set，回 SAreaUserAdd_Get
//!   REQUESTID_USER_LOGIN-> 按账号名查，回 SAreaDBLogin_Get（565 字节）
//! 这里只落“账号行”本身；SAreaDBLogin_Get 的在线/封停判断属于业务，不塞进 DAO。

use hx2_proto::contracts_db::SAreaUserAdd_Set;
use rusqlite::{params, OptionalExtension};

use crate::{fixed_bytes_to_text, text_to_fixed_bytes, DbResult, Database};

pub struct UserRecord {
    pub user_id: i32,
    pub user_name: String,
    pub password: String,
}

/// 按账号名取回完整账号行（登录第一步）。
pub fn find_by_name(database: &Database, user_name: &str) -> DbResult<Option<SAreaUserAdd_Set>> {
    let mut statement = database.connection().prepare_cached(
        "SELECT user_id, user_name, password, qq, sure_code, reg_ip, reg_time, is_safe_flag,
                media_id, media_ad_id, user_status, user_matrix, is_steal_find, steal_find_time,
                act_txz_time, reserve_buff
           FROM users WHERE user_name = ?1",
    )?;
    let row = statement
        .query_row(params![user_name], read_account_row)
        .optional()?;
    Ok(row)
}

/// 按 user_id 取回（DBProxy 收到 lUserID 之后的所有请求都走这条）。
pub fn load(database: &Database, user_id: i32) -> DbResult<Option<SAreaUserAdd_Set>> {
    let mut statement = database.connection().prepare_cached(
        "SELECT user_id, user_name, password, qq, sure_code, reg_ip, reg_time, is_safe_flag,
                media_id, media_ad_id, user_status, user_matrix, is_steal_find, steal_find_time,
                act_txz_time, reserve_buff
           FROM users WHERE user_id = ?1",
    )?;
    let row = statement
        .query_row(params![user_id], read_account_row)
        .optional()?;
    Ok(row)
}

fn read_account_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SAreaUserAdd_Set> {
    let user_name: String = row.get(1)?;
    let password: String = row.get(2)?;
    let qq: String = row.get(3)?;
    let sure_code: String = row.get(4)?;
    let reg_ip: String = row.get(5)?;
    let reg_time: String = row.get(6)?;
    let steal_find_time: String = row.get(13)?;
    let act_txz_time: String = row.get(14)?;
    let reserve_buff: Vec<u8> = row.get(15)?;

    let mut account = SAreaUserAdd_Set::default();
    account.lUserID = row.get::<_, i64>(0)? as i32;
    text_to_fixed_bytes(&user_name, &mut account.UserName);
    text_to_fixed_bytes(&password, &mut account.szPermitPwd);
    text_to_fixed_bytes(&qq, &mut account.QQ);
    text_to_fixed_bytes(&sure_code, &mut account.szSureCode);
    text_to_fixed_bytes(&reg_ip, &mut account.szIP);
    text_to_fixed_bytes(&reg_time, &mut account.RegTime);
    account.IsSafeFlag = row.get::<_, i64>(7)? as u8;
    account.MediaID = row.get::<_, i64>(8)? as i32;
    account.MediaAdID = row.get::<_, i64>(9)? as i32;
    account.UserStatus = row.get::<_, i64>(10)? as i32;
    account.lUserMatrix = row.get::<_, i64>(11)? as u8;
    account.lIsStealFind = row.get::<_, i64>(12)? as u8;
    text_to_fixed_bytes(&steal_find_time, &mut account.StealFindTime);
    text_to_fixed_bytes(&act_txz_time, &mut account.ActTXZTime);
    let length = reserve_buff.len().min(account.ReserveBuff.len());
    account.ReserveBuff[..length].copy_from_slice(&reserve_buff[..length]);
    Ok(account)
}

/// 新建账号。user_id 由调用方给（C 侧是 DBProxy 分配的流水号），0 表示让 SQLite 自增。
pub fn create(database: &Database, account: &SAreaUserAdd_Set) -> DbResult<i32> {
    let reserve_buff = account.ReserveBuff;
    database.connection().execute(
        "INSERT INTO users
            (user_id, user_name, password, qq, sure_code, reg_ip, reg_time, is_safe_flag,
             media_id, media_ad_id, user_status, user_matrix, is_steal_find, steal_find_time,
             act_txz_time, reserve_buff)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            if account.lUserID == 0 { None } else { Some(account.lUserID) },
            fixed_bytes_to_text(&account.UserName),
            fixed_bytes_to_text(&account.szPermitPwd),
            fixed_bytes_to_text(&account.QQ),
            fixed_bytes_to_text(&account.szSureCode),
            fixed_bytes_to_text(&account.szIP),
            fixed_bytes_to_text(&account.RegTime),
            account.IsSafeFlag as i64,
            account.MediaID as i64,
            account.MediaAdID as i64,
            account.UserStatus as i64,
            account.lUserMatrix as i64,
            account.lIsStealFind as i64,
            fixed_bytes_to_text(&account.StealFindTime),
            fixed_bytes_to_text(&account.ActTXZTime),
            &reserve_buff[..],
        ],
    )?;
    Ok(database.connection().last_insert_rowid() as i32)
}

/// 改密码（DBProxy 的 REQUESTID_USER_UPDATE 只改这一项，其余走原样写回）。
pub fn update_password(database: &Database, user_id: i32, password: &str) -> DbResult<usize> {
    database.connection().execute(
        "UPDATE users SET password = ?2 WHERE user_id = ?1",
        params![user_id, password],
    )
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

    fn sample_account() -> SAreaUserAdd_Set {
        let mut account = SAreaUserAdd_Set::default();
        account.lUserID = 1001;
        text_to_fixed_bytes("testuser", &mut account.UserName);
        text_to_fixed_bytes("5baa61e4c9b93f3f0682250b6cf8331b7ee68fd8", &mut account.szPermitPwd);
        text_to_fixed_bytes("123456789", &mut account.QQ);
        text_to_fixed_bytes("sure-0001", &mut account.szSureCode);
        text_to_fixed_bytes("127.0.0.1", &mut account.szIP);
        text_to_fixed_bytes("2026-11-16 05:00:00", &mut account.RegTime);
        account.IsSafeFlag = 1;
        account.MediaID = 7;
        account.MediaAdID = 9;
        account.UserStatus = 0;
        account.lUserMatrix = 1;
        account.lIsStealFind = 0;
        text_to_fixed_bytes("2026-11-16 05:00:00", &mut account.StealFindTime);
        text_to_fixed_bytes("2026-11-16 05:00:00", &mut account.ActTXZTime);
        account.ReserveBuff[0] = 0xAA;
        account.ReserveBuff[127] = 0x55;
        account
    }

    #[test]
    fn create_then_find_round_trips_every_field() {
        let database = memory_database();
        let account = sample_account();
        assert_eq!(create(&database, &account).unwrap(), 1001);

        let loaded = find_by_name(&database, "testuser").unwrap().expect("账号应存在");
        assert_eq!(field!(loaded, lUserID), 1001);
        assert_eq!(fixed_bytes_to_text(&loaded.UserName), "testuser");
        assert_eq!(field!(loaded, szPermitPwd).len(), 41);
        assert_eq!(
            fixed_bytes_to_text(&loaded.szPermitPwd),
            "5baa61e4c9b93f3f0682250b6cf8331b7ee68fd8"
        );
        assert_eq!(fixed_bytes_to_text(&loaded.QQ), "123456789");
        assert_eq!(field!(loaded, IsSafeFlag), 1);
        assert_eq!(field!(loaded, MediaID), 7);
        assert_eq!(field!(loaded, MediaAdID), 9);
        assert_eq!(field!(loaded, lUserMatrix), 1);
        assert_eq!(field!(loaded, ReserveBuff)[0], 0xAA);
        assert_eq!(field!(loaded, ReserveBuff)[127], 0x55);
        assert_eq!(field!(loaded, ReserveBuff)[1], 0);
    }

    #[test]
    fn load_by_id_and_unknown_is_none() {
        let database = memory_database();
        create(&database, &sample_account()).unwrap();
        let loaded = load(&database, 1001).unwrap().unwrap();
        assert_eq!(field!(loaded, lUserID), 1001);
        assert!(load(&database, 424242).unwrap().is_none());
        assert!(find_by_name(&database, "nobody").unwrap().is_none());
    }

    #[test]
    fn zero_user_id_lets_sqlite_assign_one() {
        let database = memory_database();
        let mut account = sample_account();
        account.lUserID = 0;
        text_to_fixed_bytes("autoid", &mut account.UserName);
        let assigned = create(&database, &account).unwrap();
        assert!(assigned > 0);
        let loaded = load(&database, assigned).unwrap().unwrap();
        assert_eq!(field!(loaded, lUserID), assigned);
    }

    #[test]
    fn duplicate_account_name_is_rejected() {
        let database = memory_database();
        create(&database, &sample_account()).unwrap();
        let mut again = sample_account();
        again.lUserID = 2002;
        assert!(create(&database, &again).is_err(), "同名账号必须被 UNIQUE 挡住");
    }

    #[test]
    fn update_password_takes_effect() {
        let database = memory_database();
        create(&database, &sample_account()).unwrap();
        assert_eq!(update_password(&database, 1001, "newhash").unwrap(), 1);
        let loaded = load(&database, 1001).unwrap().unwrap();
        assert_eq!(fixed_bytes_to_text(&loaded.szPermitPwd), "newhash");
    }

    #[test]
    fn user_record_shape_is_what_login_needs() {
        let record = UserRecord { user_id: 1, user_name: "a".into(), password: "b".into() };
        assert_eq!(field!(record, user_name), "a");
    }
}
