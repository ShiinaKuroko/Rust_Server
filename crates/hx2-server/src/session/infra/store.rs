//! 数据持久化原语：角色物品账本的读写。
//!
//! 只做「从库里读出来 / 写回去」，不含任何业务规则；只认 `Database` 与物品总表，
//! 不认识 AppState。

use std::sync::Mutex;

use hx2_config::GoodsTable;
use hx2_db::Database;
use hx2_proto::contracts_db::SGoodsGet_GetSet;

/// 取一个角色的全部物品（按容器、格子排序）。
///
/// 直接吐存档契约 `SGoodsGet_GetSet`（97 字节），不再另造一份字段子集：
/// 存档列与协议结构本来就是同一组字段，多一份 Record 只会多一处「改一半」的分叉。
pub(crate) fn load_actor_goods(database: &Mutex<Database>, actor_id: i32) -> Vec<SGoodsGet_GetSet> {
    let Ok(database) = database.lock() else {
        return Vec::new();
    };
    hx2_db::goods::load_all(&database, actor_id).unwrap_or_default()
}

/// 把一个角色的物品读成账本：存档行 + 配置表模板 → `GoodsBook`。
///
/// 下发和将来的增删都走同一个账本，避免「下发读的是原始行、修改算的是另一套」。
pub(crate) fn load_goods_book(
    database: &Mutex<Database>,
    goods: &GoodsTable,
    actor_id: i32,
) -> hx2_world::GoodsBook {
    let rows = load_actor_goods(database, actor_id);
    hx2_world::GoodsBook::from_records(actor_id, &rows, goods)
}

/// 单次加锁加载面板计算所需的全部存档快照。
pub(crate) struct PanelInputs {
    pub(crate) record: hx2_proto::contracts_db::SActorUpdate_Set,
    pub(crate) book: hx2_world::GoodsBook,
    pub(crate) learned_skills: Vec<hx2_db::skill::ActorSkillRecord>,
    pub(crate) shenmo: hx2_db::shenmo::ShenmoRecord,
}

/// 一次 DB 锁内取齐角色行、物品账本原始行、已学技能表与神魔记录。
pub(crate) fn load_panel_inputs(
    database: &Mutex<Database>,
    goods: &GoodsTable,
    actor_id: i32,
) -> Option<PanelInputs> {
    let (record, rows, learned_skills, shenmo) = {
        let db = database.lock().ok()?;
        let record = hx2_db::actor::load(&db, actor_id).ok().flatten()?;
        let rows = hx2_db::goods::load_all(&db, actor_id).unwrap_or_default();
        let learned_skills = hx2_db::skill::load_all(&db, actor_id).unwrap_or_default();
        let shenmo = hx2_db::shenmo::load(&db, actor_id).unwrap_or_default();
        (record, rows, learned_skills, shenmo)
    };
    let book = hx2_world::GoodsBook::from_records(actor_id, &rows, goods);
    Some(PanelInputs {
        record,
        book,
        learned_skills,
        shenmo,
    })
}

/// 把账本整体写回存档（先删后插，单事务）。
pub(crate) fn persist_goods_book(database: &Mutex<Database>, actor_id: i32, book: &hx2_world::GoodsBook) {
    let records = book.to_records();
    let Ok(mut database) = database.lock() else {
        println!("[goods] 数据库锁不可用，actor {actor_id} 的物品本次不落盘");
        return;
    };
    match hx2_db::goods::replace_all(&mut database, actor_id, &records) {
        Ok(count) => println!("[goods] actor {actor_id} 落盘 {count} 件"),
        Err(error) => println!("[goods] actor {actor_id} 落盘失败: {error}"),
    }
}
