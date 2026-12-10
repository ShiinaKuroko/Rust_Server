//! HX2 持久化层（SQLite）。
//!
//! 三层：
//!   1. schema.sql —— 三张表，列名与 Common/DBStruct.h 的字段一一对应；
//!   2. user / actor / goods —— 把契约结构体与表行互转的 DAO；
//!   3. Database —— 连接与建表。
//!
//! 为什么用契约结构体当 IO 类型而不是另造一堆 Record：
//! 服务端登录链路（SrcServer/GameServer/RunStateSink.cpp 的 GetLoginData /
//! GetGoodsLoginData）本来就是拿 `SActorLogin_Get` / `SGoodsGet_Get` 往网络层塞。
//! DAO 直接吐契约结构体，world 层就不需要再做一次字段对字段的搬运，
//! 也不会出现“DAO 结构体与协议结构体各改一半”的分叉。

pub mod actor;
pub mod goods;
pub mod mount;
pub mod user;

use std::path::Path;

use rusqlite::Connection;

/// 建表脚本，编译期嵌进二进制（schema.sql 与代码永不脱节）。
pub const SCHEMA_SQL: &str = include_str!("../schema.sql");

pub type DbResult<T> = Result<T, rusqlite::Error>;

pub struct Database {
    connection: Connection,
}

impl Database {
    /// 打开（或新建）一个库文件，并确保表结构就绪。
    pub fn open(path: impl AsRef<Path>) -> DbResult<Self> {
        let connection = Connection::open(path)?;
        Self::prepare(connection)
    }

    /// 内存库，测试与单机临时世界用。
    pub fn open_in_memory() -> DbResult<Self> {
        let connection = Connection::open_in_memory()?;
        Self::prepare(connection)
    }

    fn prepare(connection: Connection) -> DbResult<Self> {
        // 外键默认是关的，goods 的 ON DELETE CASCADE 靠它，必须先开。
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        // WAL 让“写一笔存档”不会阻塞正在跑的查询；内存库不支持，失败不算错。
        let _ = connection.execute_batch("PRAGMA journal_mode = WAL;");
        connection.execute_batch(SCHEMA_SQL)?;
        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// 事务包装：闭包里返回 Err 就整体回滚。
    pub fn transaction<T, F>(&mut self, body: F) -> DbResult<T>
    where
        F: FnOnce(&rusqlite::Transaction<'_>) -> DbResult<T>,
    {
        let transaction = self.connection.transaction()?;
        let value = body(&transaction)?;
        transaction.commit()?;
        Ok(value)
    }
}

/// 契约里的定长 char[] 是补零的字节串，读出时截到第一个 0。
pub(crate) fn fixed_bytes_to_text(raw: &[u8]) -> String {
    let end = raw.iter().position(|&byte| byte == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..end]).into_owned()
}

/// 反向：写进定长数组，超出就截断，剩余补 0。
pub(crate) fn text_to_fixed_bytes<const N: usize>(text: &str, target: &mut [u8; N]) {
    target.fill(0);
    let source = text.as_bytes();
    let length = source.len().min(N);
    target[..length].copy_from_slice(&source[..length]);
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::Database;

    /// 每个测试一个独立的内存库。
    pub fn memory_database() -> Database {
        Database::open_in_memory().expect("内存库建表失败")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_proto::contracts_db::{SActorUpdate_Set, SAreaUserAdd_Set};

    fn temporary_path(tag: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("hx2_db_{}_{}.sqlite", std::process::id(), tag));
        path
    }

    fn clean(path: &std::path::Path) {
        for suffix in ["", "-wal", "-shm"] {
            let mut candidate = path.as_os_str().to_owned();
            candidate.push(suffix);
            let _ = std::fs::remove_file(std::path::PathBuf::from(candidate));
        }
    }

    /// 真落盘：写完关掉，重新打开还在。:memory: 测不出这个。
    #[test]
    fn file_database_persists_across_reopen() {
        let path = temporary_path("persist");
        clean(&path);

        {
            let database = Database::open(&path).expect("建库失败");
            let mut account = SAreaUserAdd_Set::default();
            account.lUserID = 7001;
            text_to_fixed_bytes("persisted", &mut account.UserName);
            text_to_fixed_bytes("hash", &mut account.szPermitPwd);
            crate::user::create(&database, &account).unwrap();

            let mut record = SActorUpdate_Set::default();
            record.lUserID = 7001;
            record.lActorID = 8001;
            text_to_fixed_bytes("存档角色", &mut record.szName);
            record.lHoldMoney = 88888;
            crate::actor::save(&database, &record).unwrap();
        }

        {
            let database = Database::open(&path).expect("重开失败");
            let account = crate::user::find_by_name(&database, "persisted").unwrap().unwrap();
            assert_eq!(field_of(&account, |value| value.lUserID), 7001);
            let actor = crate::actor::load(&database, 8001).unwrap().unwrap();
            assert_eq!(field_of(&actor, |value| value.lHoldMoney), 88888);
            assert_eq!(field_of(&actor, |value| value.lActorID), 8001);
        }

        clean(&path);
    }

    /// packed 字段不能取引用，测试里统一用闭包按值取出来。
    fn field_of<T: Copy>(record: &T, read: impl Fn(&T) -> i32) -> i32 {
        read(record)
    }

    #[test]
    fn memory_database_starts_with_empty_tables() {
        let database = Database::open_in_memory().unwrap();
        assert!(crate::user::load(&database, 1).unwrap().is_none());
        assert!(crate::actor::load(&database, 1).unwrap().is_none());
        assert_eq!(crate::goods::count(&database, 1).unwrap(), 0);
    }

    #[test]
    fn schema_is_idempotent() {
        let path = temporary_path("idempotent");
        clean(&path);
        {
            let _first = Database::open(&path).unwrap();
        }
        {
            // 第二次打开会再执行一遍 CREATE TABLE IF NOT EXISTS，不应报错
            let database = Database::open(&path).unwrap();
            let mut names: Vec<String> = {
                let mut statement = database
                    .connection()
                    .prepare(
                        "SELECT name FROM sqlite_master
                         WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
                    )
                    .unwrap();
                let rows = statement.query_map([], |row| row.get::<_, String>(0)).unwrap();
                rows.map(|row| row.unwrap()).collect()
            };
            names.sort();
            assert_eq!(
                names,
                vec!["actor_mounts", "actors", "goods", "users"],
                "建表脚本就是这四张表"
            );
        }
        clean(&path);
    }

    #[test]
    fn foreign_keys_are_enabled() {
        let database = Database::open_in_memory().unwrap();
        let enabled: i64 = database
            .connection()
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(enabled, 1);
    }
}
