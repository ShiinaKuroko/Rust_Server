//! 灵兽识途的记录点操作：记录当前位置、清除一处。
//!
//! 传送（同图与跨图）要动会话和延时队列，放在 `contract/dispatch/interact.rs`，
//! 这里只做「不牵动世界拓扑」的两件事。

use std::io;
use std::sync::Arc;

use hx2_db::mount_waypoint::WaypointRecord;
use hx2_world::ThingId;

use crate::session::infra::encode_gbk;
use crate::session::world_state::WorldState;
use crate::session::AppState;

use super::skill::{has_skill, waypoint_slots};

/// 读一个角色记录的全部传送点。
pub(crate) fn load_all(state: &Arc<AppState>, actor_id: i32) -> Vec<WaypointRecord> {
    state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount_waypoint::load_all(&database, actor_id).ok())
        .unwrap_or_default()
}

/// 读一个槽。
pub(crate) fn load_slot(state: &Arc<AppState>, actor_id: i32, slot: u32) -> Option<WaypointRecord> {
    state
        .database
        .lock()
        .ok()
        .and_then(|database| hx2_db::mount_waypoint::load(&database, actor_id, slot).ok().flatten())
}

/// 地图名：配置表现名优先，没有就退回地图号。
pub(crate) fn map_name_of(state: &Arc<AppState>, map_id: i32) -> String {
    if let Some(entry) = state.config.map_infor.get(map_id) {
        if !entry.map_name.is_empty() {
            return entry.map_name.clone();
        }
    }
    format!("地图 {map_id}")
}

/// 读取地图 `.map` 文件头前 16 字节算出 `y_off = (height + 31) / 32 - 1`（带内存缓存）。
fn map_y_off(state: &Arc<AppState>, map_id: i32) -> Option<i32> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<i32, Option<i32>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&map_id) {
            return *hit;
        }
    }
    let map_file = state.config.map_infor.get(map_id)?.map_file.as_str();
    let candidates = [
        format!("hx2_local_Client/华夏Ⅱonline version.1/Data/Map/{map_file}"),
        format!("hx2_local_Client/华夏Ⅱonline version.1 - depot/Data/Map/{map_file}"),
    ];
    let computed = candidates.iter().find_map(|path| {
        let mut file = std::fs::File::open(path).ok()?;
        let mut header = [0u8; 16];
        std::io::Read::read_exact(&mut file, &mut header).ok()?;
        let height = i32::from_le_bytes([header[12], header[13], header[14], header[15]]);
        if height > 0 {
            Some((height + 31) / 32 - 1)
        } else {
            None
        }
    });
    if let Ok(mut guard) = cache.lock() {
        guard.insert(map_id, computed);
    }
    computed
}

/// 将服务端内部格子坐标 `(tile_x, tile_y)` 换算为客户端右上角小地图显示坐标 `(display_x, display_y)`。
/// 公式已由北郡一实测校验：`(126, 276) -> (14, 112)`（`y_off = 374`）。
pub(crate) fn tile_to_display_coord(
    state: &Arc<AppState>,
    map_id: i32,
    tile_x: i32,
    tile_y: i32,
) -> (i32, i32) {
    let Some(y_off) = map_y_off(state, map_id) else {
        return (tile_x, tile_y);
    };
    let display_x = (tile_x + tile_y - y_off) >> 1;
    let display_y = (tile_x - tile_y + y_off) >> 1;
    (display_x, display_y)
}

/// 把当前站的位置记到第一个空槽。
///
/// 返回 (是否记下, 给玩家看的一句话)。槽满不覆盖 —— 覆盖会静默丢掉旧记录，
/// 而记录点是玩家自己攒的，丢掉比多一点一次更糟。
pub(crate) fn record_waypoint(
    state: &Arc<AppState>,
    world_state: &WorldState,
    actor_id: i32,
) -> io::Result<(bool, String)> {
    let Some(record) = super::panel::load_mount(state, actor_id) else {
        return Ok((false, "当前没有骑乘灵兽。".to_string()));
    };
    if !has_skill(&record, "灵兽识途") {
        return Ok((false, "还没有领悟灵兽识途。".to_string()));
    }
    let slots = waypoint_slots(&record);
    let stored = load_all(state, actor_id);
    let Some(free_slot) = (0..slots)
        .find(|slot| !stored.iter().any(|item| item.slot as usize == *slot))
    else {
        return Ok((false, "记录点已满，请先清除一处。".to_string()));
    };

    let thing = ThingId(i64::from(actor_id));
    let Some(tile) = world_state.world.current_tile(thing) else {
        return Ok((false, "角色还没进世界，稍后再试。".to_string()));
    };
    let Some(map_id) = world_state.world.map_of(thing) else {
        return Ok((false, "角色还没进世界，稍后再试。".to_string()));
    };
    let map_name = map_name_of(state, map_id);
    let waypoint = WaypointRecord {
        slot: free_slot as u32,
        map_id,
        map_name: encode_gbk(&map_name),
        x: i32::from(tile.x),
        y: i32::from(tile.y),
    };
    {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount_waypoint::upsert(&database, actor_id, &waypoint)
            .map_err(|error| io::Error::other(format!("写记录点失败: {error}")))?;
    }
    let (tile_x, tile_y) = (tile.x, tile.y);
    let (show_x, show_y) = tile_to_display_coord(state, map_id, i32::from(tile_x), i32::from(tile_y));
    println!(
        "[灵兽识途] actor {actor_id} 记录第 {} 槽：{map_name} tile=({tile_x}, {tile_y}) show=({show_x}, {show_y})",
        free_slot + 1,
    );
    Ok((true, format!("已记录：{map_name} ({show_x}, {show_y})")))
}

/// 清掉一个槽。
pub(crate) fn forget_waypoint(
    state: &Arc<AppState>,
    actor_id: i32,
    slot: u32,
) -> io::Result<(bool, String)> {
    let slot_count = match super::panel::load_mount(state, actor_id) {
        Some(record) => waypoint_slots(&record),
        None => return Ok((false, "当前没有骑乘灵兽。".to_string())),
    };
    if slot as usize >= slot_count {
        return Ok((false, "没有这一处记录点。".to_string()));
    }
    let removed = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount_waypoint::remove(&database, actor_id, slot)
            .map_err(|error| io::Error::other(format!("清除记录点失败: {error}")))?
    };
    if removed {
        println!("[灵兽识途] actor {actor_id} 清除第 {} 槽", slot + 1);
        Ok((true, "已清除这一处记录点。".to_string()))
    } else {
        Ok((false, "这一处还没有记录。".to_string()))
    }
}
