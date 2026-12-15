//! 商店：开窗、商品下发的容器视图，以及买卖交易。

mod open;

pub(crate) use crate::session::domain::item::SHOP_CONTAINER_ID;
pub(crate) use open::{send_shop_goods, send_shop_open, SHOP_GRID_CAPACITY};

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState};
use crate::session::domain::item::{send_slots_after_drag, goods_uid_high, current_map_id, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book, persist_goods_book};

pub(crate) fn sell_goods_to_shop(
    state: &Arc<AppState>,
    world_state: &crate::session::WorldState,
    peer: &str,
    actor_id: i32,
    open_shop: Option<&crate::session::session_state::OpenShop>,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(shop) = open_shop else {
        println!("[{peer}]   右键出售 → 没有打开的商店上下文，忽略");
        return Ok(false);
    };
    let actor_thing_id = hx2_world::ThingId(i64::from(actor_id));
    let npc_thing_id = hx2_world::ThingId(i64::from(shop.npc_uid_low));
    let actor_map = world_state
        .world
        .all_things()
        .find(|thing| thing.id == actor_thing_id)
        .map(|thing| thing.map_id);
    let npc = world_state.world.all_things().find(|thing| {
        thing.id == npc_thing_id
            && thing.map_id == shop.map_id
            && thing.monster.as_ref().is_some_and(|m| m.is_npc)
    });
    let actor_tile = world_state.world.current_tile(actor_thing_id);
    if actor_map != Some(shop.map_id) {
        println!("[{peer}]   右键出售 → 角色已离开商店所在地图，忽略");
        return Ok(false);
    }
    let (Some(npc), Some(tile)) = (npc, actor_tile) else {
        println!("[{peer}]   右键出售 → 找不到商店 NPC 或角色坐标，忽略");
        return Ok(false);
    };
    let dx = (tile.x as i32 - npc.tile.x as i32).abs();
    let dy = (tile.y as i32 - npc.tile.y as i32).abs();
    let range = crate::session::contract::interact::NPC_TALK_RANGE;
    if dx * dx + dy * dy > range * range {
        println!("[{peer}]   右键出售 → 距离商店 {dx}x{dy} 超过 {range} 格，忽略");
        return Ok(false);
    }

    let Some(prop) = state.config.goods.get(goods.goods_id) else {
        println!("[{peer}]   右键出售 → 物品{} 不在配置表里", goods.goods_id);
        return Ok(false);
    };
    let unit = i64::from(prop.sell_price);
    if unit <= 0 {
        println!(
            "[{peer}]   右键出售 → 物品{} 没有回收价，商人不收",
            goods.goods_id
        );
        crate::session::domain::notice::push_notice(writer, actor_id, "该物品无法出售")?;
        return Ok(false);
    }
    let count = goods.number.max(1);
    let total = unit * i64::from(count);
    let Ok(total_u32) = u32::try_from(total) else {
        println!("[{peer}]   右键出售 → 金额溢出，忽略");
        return Ok(false);
    };
    if !crate::session::domain::actor::can_receive_held_money(state, actor_id, total) {
        crate::session::domain::notice::push_notice(writer, actor_id, "金钱已满，无法卖出物品")?;
        return Ok(false);
    }
    if book.take(CONTAINER_INVENTORY, bag_place).is_none() {
        println!("[{peer}]   右键出售 → 背包{bag_place} 是空的");
        return Ok(false);
    }
    persist_goods_book(&state.database, actor_id, book);
    let held_after = crate::session::domain::actor::add_held_money(state, actor_id, total);
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    let result = hx2_proto::shop::encode_npc_trade_result(
        actor_id,
        shop.npc_uid_low,
        shop.npc_uid_high,
        hx2_proto::shop::NPC_TRADE_SUBCMD_SELL,
        goods.goods_id.max(0) as u32,
        count as u32,
        total_u32,
    );
    crate::session::infra::send_via(writer, &result)?;
    println!(
        "[{peer}]   右键出售 → 物品{} ×{count} 卖了 {total} 文，身上现有 {held_after} 文",
        goods.goods_id
    );
    Ok(true)
}

