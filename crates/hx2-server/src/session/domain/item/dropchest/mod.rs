//! 掉落箱：生成、开启、拾取、消失。

use hx2_world::thing::ThingId;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, THING_ACTION_HEAD_LEN, WorldState};
use crate::session::infra::send_via;
pub(crate) use crate::session::domain::item::ground::DropChest;
pub(crate) use crate::session::domain::item::ground::DropItem;
use crate::session::domain::item::ground::allocate_drop_chest_id;
use crate::session::domain::item::ground::allocate_ground_item_uid;
use crate::session::domain::item::ground::drop_box_res_id;
use crate::session::domain::item::{send_item_context, send_goods_context, send_container_update, send_slots_after_drag, goods_uid_high, current_map_id, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book, persist_goods_book};

mod open;
mod pickup;
mod spawn;

pub(crate) use open::open_drop_chest;
pub(crate) use pickup::pick_up_drop_chest;
pub(crate) use spawn::{drop_goods_to_ground, spawn_drop_chest};

/// 按「盒内物品的 uid 低位」找掉落盒。
///
/// 客户端打开盒子后会自己发一条 `(5,7,5)` 容器请求，**容器号用的就是盒里那件物品的
/// uid 低位** —— 它把盒内物品当成一个容器（2026-11-26 日志实证：两个盒子分别请求
/// `3658499961` / `1565357064`，与盒内物品 uid 完全一致）。
pub(crate) fn find_drop_chest_by_item_uid(
    world_state: &WorldState,
    item_uid_low: u32,
) -> Option<(i64, DropChest)> {
    match_drop_chest(&world_state.items.drop_chests, item_uid_low)
}

/// `find_drop_chest_by_item_uid` 的纯逻辑部分，抽出来是为了能单测。
///
/// 返回 (盒子 id, 盒内容)：拾取时要靠盒子 id 把它从世界里摘掉。
pub(crate) fn match_drop_chest(
    chests: &std::collections::HashMap<i64, DropChest>,
    item_uid_low: u32,
) -> Option<(i64, DropChest)> {
    chests
        .iter()
        .find(|(_, chest)| chest.items.iter().any(|item| item.uid_low == item_uid_low))
        .map(|(box_id, chest)| (*box_id, chest.clone()))
}

/// 把掉落盒的内容当成一个容器下发：第 0 格 = 盒里那件物品，其余格全发删除标记。
///
/// 客户端拿容器号（= 盒内物品 uid）去问内容时，如果回的是「全空容器」，它建出来的
/// 就是个空容器，拾取窗口那边查到了容器但里面没东西，判定「没数据」把自己藏起来
/// —— 这正是窗口一直不弹的原因（2026-11-26）。
pub(crate) fn send_drop_chest_container(
    peer: &str,
    container_id: u32,
    chest: &DropChest,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    // 只发「实际有东西」的格数，不铺满整个容器。
    //
    // 客户端拾取窗的页数 = 容器格子总数 / 6 + 1（WndMgr!sub_1007ACA0，每页列数 6），
    // 而容器格子数由客户端建这个容器时的容量决定。早先这里把整容器铺满（36 格）
    // 当删除标记，客户端就认为容器有 36 格 —— 只有 1 件东西也能一路翻到第 7 页的空页
    // （用户 2026-12-10 实测：单件物品仍可上下翻页）。件数即容量，页数才跟内容一致。
    let mut records: Vec<hx2_proto::equipment::ContainerRecord> = chest
        .items
        .iter()
        .enumerate()
        .map(|(slot, item)| hx2_proto::equipment::ContainerRecord {
            uid_low: item.uid_low,
            uid_high: item.uid_high,
            slot: slot as u32,
            lock: 0,
            auxiliary: 0,
            reserved: 0})
        .collect();
    if records.is_empty() {
        // 空盒不该出现（空盒子直接销毁），真遇到就发一格删除标记占位，
        // 免得客户端收到 0 条记录后连容器都不建。
        records.push(hx2_proto::equipment::ContainerRecord::removal(0));
    }
    let summary: Vec<String> = chest
        .items
        .iter()
        .map(|item| format!("物品{}x{}", item.goods_id, item.number))
        .collect();
    println!(
        "[{peer}] 场景服 → 盒子容器 container_id={container_id} 共 {} 格：{}",
        chest.items.len(),
        summary.join(" ")
    );
    send_container_update(peer, container_id, &records, writer)
}


/// 丢弃物品最多多少格（参考源码 `CAction_Actor_ThrowGoods_CSC::OnAction` 的
/// `AccountSpace(ptTile, pActor->GetLoc()) > 16` → 「距离太远, 无法丢弃物品!」）。
///
/// 原厂给的是 16 格，但 16 格等于半个屏幕，玩家点到屏幕另一头也能扔东西。
/// 2026-11-27 用户要求：**最多 3 格，而且超距时不拒绝** —— 自动把落点收到 3 格内
/// 最近的一个空格上，别让玩家点了半天没反应（m18190 第 3 条）。
pub(crate) const DROP_MAX_DISTANCE: i16 = 3;

/// 在 `desired` 附近找一个没被实体占用的地面格。
///
/// 玩家丢东西的落点由客户端给，可能正好压在怪物 / 掉落箱 / 别的玩家身上；
/// 直接落上去会和已有实体重合，客户端把两个东西画在一起。从 `desired` 开始按
/// 半径逐圈外扩（同圈内先 x 后 y），但**不超出玩家周围 `DROP_MAX_DISTANCE` 格** ——
/// 找空位是为了不重叠，不是为了让东西飞得更远。全占满就退回 `desired`，
/// 宁可重叠也别让物品凭空消失。
pub(crate) fn find_free_ground_tile(
    world_state: &WorldState,
    player_x: i16,
    player_y: i16,
    desired_x: i16,
    desired_y: i16,
) -> (i16, i16) {
    let occupied: Vec<(i16, i16)> = world_state
        .world
        .all_things()
        .map(|thing| (thing.tile.x, thing.tile.y))
        .collect();
    for radius in 0..=DROP_MAX_DISTANCE {
        for offset_x in -radius..=radius {
            for offset_y in -radius..=radius {
                if offset_x.abs().max(offset_y.abs()) != radius {
                    continue;
                }
                let candidate = (
                    desired_x.saturating_add(offset_x),
                    desired_y.saturating_add(offset_y),
                );
                if (candidate.0 - player_x).abs().max((candidate.1 - player_y).abs())
                    > DROP_MAX_DISTANCE
                {
                    continue;
                }
                if !occupied.contains(&candidate) {
                    return candidate;
                }
            }
        }
    }
    (desired_x, desired_y)
}

/// 掉落盒里物品补发私有上下文时给的耐久。
///
/// 客户端 4x6 拾取列表里的物品也是走 CEquipment / CMedicament 那套私有上下文建的，
/// 耐久给 0 会显示成已损坏；给满分和 GM 发放物品时的取值一致。
pub(crate) const DROP_CHEST_ITEM_ENDURE: u32 = 1000;

/// 掉落盒里物品的 uid 高半。
///
/// 客户端打开盒子时会拿「盒内物品的 8 字节 uid」去建容器，并把 **uid_high 直接当容器容量**：
/// CContainer 构造函数（ContainerClient RVA 0x10001140）把第 2 个参数写进 this+8，
/// 而拾取窗页数 = this+8 / 每页列数 + 1（WndMgr RVA 0x1007ACA0）。
/// 带真实地图号的 0x00080004 = 524292，页数算出来八万多页 —— 只有一件也能一直翻
/// （2026-12-10 用户截图 + 运行时实测 this+8 = 524292）。
/// 低 16 位必须是物件分类 4，高 16 位给 0，容量就是 4 → 一页（≤4 件不翻页）。
pub(crate) const DROP_CHEST_ITEM_UID_HIGH: u32 = 4;

/// 掉落盒的星星光效资源 ID（`SBoxResID.dwResIDStar`）。
///
/// 62 = 客户端 `bmp.fsp` 里的「箱子闪光01」，用户 2026-11-24 逐个渲染确认过。
/// 之前这里填 0 等于不闪，地上那堆东西完全没有「可以捡」的提示。
pub(crate) const BOX_RES_ID_STAR: i32 = 62;

/// 掉落盒没人理的存活上限（用户 2026-11-26 要求地面掉落有计时）。
pub(crate) const DROP_CHEST_LIFETIME: std::time::Duration = std::time::Duration::from_secs(300);

/// 清掉超时的掉落盒。
///
/// 计时从落地开始，被打开就重置（见 `open_drop_chest`）。广播销毁包给所有在线玩家
/// 而不是只给邻居：这条路径没有「发起者」，在线数 ≤ 6，8 字节一条不值得按地图过滤。
pub(crate) fn tick_drop_chests(state: &Arc<AppState>, world_state: &mut WorldState) {
    let now = std::time::Instant::now();
    let expired: Vec<i64> = world_state
        .items
        .drop_chests
        .iter()
        .filter(|(_, chest)| now.duration_since(chest.dropped_at) >= DROP_CHEST_LIFETIME)
        .map(|(id, _)| *id)
        .collect();
    for chest_id in expired {
        world_state.items.drop_chests.remove(&chest_id);
        let mut destroy = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN];
        let Ok(len) = hx2_proto::wire::encode_thing_destroy(chest_id, &mut destroy) else {
            continue;
        };
        destroy.truncate(len);
        if let Err(error) = world_state.world.leave(ThingId(chest_id)) {
            println!("   掉落盒 {chest_id:08X} 超时移出世界失败 {error:?}");
        }
        let players: Vec<i64> = world_state.actors.keys().copied().collect();
        state.registry.send_many(&players, &destroy);
        println!("   掉落盒 {chest_id:08X} 超过 {DROP_CHEST_LIFETIME:?} 没人捡，已清除");
    }
    close_stale_box_windows(state, world_state);
}

/// 玩家离已经打开的盒子超过这么远，服务端就替他把拾取窗关掉。
///
/// 客户端这边没有任何「走远自动关」的判断：窗口 135（CTreasureWnd）只在收到
/// 下行 0x103B 子类型 3 时才关（ThingClient!sub_1000C0F0）。所以必须服务端补
/// （用户 2026-12-10 实测：走出很远窗口还开着）。
pub(crate) const DROP_CHEST_CLOSE_RANGE: i32 = 6;

/// 扫描一遍「谁开着哪个盒子」，超距离（或盒子已经没了 / 玩家已经走了）就补发关闭包。
pub(crate) fn close_stale_box_windows(state: &Arc<AppState>, world_state: &mut WorldState) {
    let stale: Vec<(i32, i64)> = {
        let opens = &world_state.items.box_open_at;
        opens
            .keys()
            .copied()
            .filter(|(actor_id, box_uid)| {
                let actor_tile = world_state
                    .world
                    .current_tile(hx2_world::ThingId(i64::from(*actor_id)));
                let box_tile = world_state
                    .world
                    .current_tile(hx2_world::ThingId(*box_uid));
                match (actor_tile, box_tile) {
                    (Some(actor_point), Some(box_point)) => {
                        let gap_x = i32::from(actor_point.x) - i32::from(box_point.x);
                        let gap_y = i32::from(actor_point.y) - i32::from(box_point.y);
                        gap_x.abs().max(gap_y.abs()) > DROP_CHEST_CLOSE_RANGE
                    }
                    // 盒子已经清掉了、或者玩家已经不在世界里 —— 一律按「该关」处理。
                    _ => true}
            })
            .collect()
    };
    for (actor_id, box_uid) in stale {
        let mut body = Vec::with_capacity(16);
        body.extend_from_slice(&(box_uid as u32).to_le_bytes());
        body.extend_from_slice(&((box_uid >> 32) as u32).to_le_bytes());
        body.extend_from_slice(&3u32.to_le_bytes());
        body.extend_from_slice(&0u32.to_le_bytes());
        let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
        if let Ok(len) = hx2_proto::wire::encode_thing_action(
            box_uid,
            crate::session::ACTION_OPEN_BOX,
            &body,
            &mut packet,
        ) {
            packet.truncate(len);
            let delivered = state.registry.send_many(&[i64::from(actor_id)], &packet);
            if delivered > 0 {
                println!("   [actor {actor_id}] 离盒子 {box_uid:016X} 太远，服务端补发关闭拾取窗");
            }
        }
        world_state.items.box_open_at.remove(&(actor_id, box_uid));
    }
}

