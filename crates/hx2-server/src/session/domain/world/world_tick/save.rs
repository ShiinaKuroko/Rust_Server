use super::*;

/// 把在线玩家的当前坐标整行写回库（原厂是 CRunStateSink::UnLockActor 前的存档）。
///
/// 存档语义照 actor::save 是整行覆盖，所以先 load 再改三个字段；
/// 别拿默认记录拼，否则离线角色的技能/背包会被清空。
pub(crate) fn save_online_players(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    now_ms: u64,
) {
    // 先把坐标抄出来，别占着世界状态去等数据库锁。
    let positions: Vec<(i32, i16, i16, i16)> = world_state
        .world
        .all_things()
        .filter(|thing| thing.class_id == hx2_world::THING_CLASS_ACTOR)
        .map(|thing| {
            // packed 字段不能取引用，逐字段复制。
            let tile_x = thing.tile.x;
            let tile_y = thing.tile.y;
            (thing.actor_dbid, thing.map_id as i16, tile_x, tile_y)
        })
        .collect();
    if positions.is_empty() {
        return;
    }

    let Ok(database) = state.database.lock() else {
        return;
    };
    let mut saved = 0;
    for (actor_dbid, map_id, tile_x, tile_y) in positions {
        let Ok(Some(mut record)) = actor::load(&database, actor_dbid) else {
            continue;
        };
        record.lCurMapID = map_id;
        record.lCurMapLocX = tile_x;
        record.lCurMapLocY = tile_y;
        if actor::save(&database, &record).is_ok() {
            saved += 1;
        }
    }
    println!("[tick {now_ms}ms] 定时存盘：{saved} 个在线角色");
}

/// 下线前把当前坐标写回数据库。
///
/// 物品是拖动时即时落库的（`persist_goods_book`），这里只补坐标 —— 不然客户端
/// 走到新位置再小退，重进会被拉回上一次存盘的位置。
pub(crate) fn save_actor_position(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    actor_id: u32,
) {
    let mut position: Option<(i16, i16, i16)> = None;
    for thing in world_state.world.all_things() {
        if thing.actor_dbid == actor_id as i32 {
            position = Some((thing.map_id as i16, thing.tile.x, thing.tile.y));
            break;
        }
    }
    let Some((map_id, tile_x, tile_y)) = position else {
        return;
    };
    let Ok(database) = state.database.lock() else {
        return;
    };
    let Ok(Some(mut record)) = actor::load(&database, actor_id as i32) else {
        return;
    };
    record.lCurMapID = map_id;
    record.lCurMapLocX = tile_x;
    record.lCurMapLocY = tile_y;
    match actor::save(&database, &record) {
        Ok(()) => println!("[下线存盘] actor_id={actor_id} map={map_id} 位置=({tile_x},{tile_y})"),
        Err(error) => println!("[下线存盘] actor_id={actor_id} 失败: {error}")}
}

