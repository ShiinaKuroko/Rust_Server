//! 商店原生 0x1045 上行：购买与出售。

use hx2_proto::shop::{
    decode_npc_trade_request, encode_npc_trade_result, NpcTradeRequest, NPC_TRADE_SUBCMD_BUY,
    NPC_TRADE_SUBCMD_SELL,
};
use hx2_world::ThingId;

use crate::session::contract::interact::NPC_TALK_RANGE;
use crate::session::domain::actor::add_held_money;
use crate::session::domain::item::{
    goods_uid_high, send_slots_after_drag, CONTAINER_INVENTORY,
};
use crate::session::domain::notice::send_sys_notice;
use crate::session::domain::world::scene_enter::resend_hero_context;
use crate::session::infra::send_via;
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use crate::session::session_state::{OpenInteraction, OpenShop};
use crate::session::WorldLoop;

impl WorldLoop {
    pub(super) fn cmd_shop_trade(&mut self, connection_id: u64, packet: Vec<u8>) {
        let Some((npc_uid, request)) = decode_npc_trade_request(&packet) else {
            println!("[商店] 0x1045 上行包无法解析（{} 字节）", packet.len());
            return;
        };
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        let Some((actor_id, peer, writer, open_shop)) = read_trade_session(sessions, connection_id)
        else {
            return;
        };
        let expected_npc_uid = u64::from(open_shop.npc_uid_low)
            | (u64::from(open_shop.npc_uid_high) << 32);
        if npc_uid != expected_npc_uid {
            println!("[{peer}] 0x1045 交易 NPC uid 与打开的商店不一致，忽略");
            return;
        }
        let actor_thing_id = ThingId(i64::from(actor_id));
        let Some(actor_map) = world_state
            .world
            .all_things()
            .find(|thing| thing.id == actor_thing_id)
            .map(|thing| thing.map_id)
        else {
            println!("[{peer}] 0x1045 交易但世界里找不到角色 {actor_id}，忽略");
            return;
        };
        if actor_map != open_shop.map_id {
            println!("[{peer}] 0x1045 交易但角色已离开商店所在地图，忽略");
            return;
        }
        let npc_thing_id = ThingId(i64::from(open_shop.npc_uid_low));
        let Some(npc) = world_state.world.all_things().find(|thing| {
            thing.id == npc_thing_id
                && thing.map_id == open_shop.map_id
                && thing.monster.as_ref().is_some_and(|m| m.is_npc)
        }) else {
            println!("[{peer}] 0x1045 交易但世界里找不到商店 NPC，忽略");
            return;
        };
        let Some(tile) = world_state.world.current_tile(actor_thing_id) else {
            println!("[{peer}] 0x1045 交易但找不到角色当前位置，忽略");
            return;
        };
        let dx = (tile.x as i32 - npc.tile.x as i32).abs();
        let dy = (tile.y as i32 - npc.tile.y as i32).abs();
        if dx * dx + dy * dy > NPC_TALK_RANGE * NPC_TALK_RANGE {
            println!("[{peer}] 0x1045 交易距离 {dx}x{dy} 超过 {NPC_TALK_RANGE} 格，忽略");
            return;
        }

        match request {
            NpcTradeRequest::Open => {}
            NpcTradeRequest::Repair { .. } => {
                println!("[{peer}] 0x1045 修理请求尚未接入，忽略");
            }
            NpcTradeRequest::Buy { goods_id, count } => {
                let goods_id = goods_id as i32;
                if count == 0 || count > i32::MAX as u32 {
                    println!("[{peer}] 商店购买数量非法（{count}），忽略");
                    return;
                }
                if !open_shop.entry.sells(goods_id) {
                    println!("[{peer}] 商店不出售物品 {goods_id}，忽略");
                    return;
                }
                let Some(prop) = state.config.goods.get(goods_id) else {
                    println!("[{peer}] 商品 {goods_id} 不在配置表里");
                    return;
                };
                let unit_price = i64::from(prop.buy_price);
                if unit_price <= 0 {
                    println!("[{peer}] 商品 {goods_id} 没有买价");
                    return;
                }
                let Some(total) = unit_price.checked_mul(i64::from(count)) else {
                    println!("[{peer}] 购买金额溢出，忽略");
                    return;
                };
                let Ok(total_u32) = u32::try_from(total) else {
                    println!("[{peer}] 购买金额超出协议范围，忽略");
                    return;
                };
                let held_money = {
                    let Ok(database) = state.database.lock() else {
                        return;
                    };
                    match hx2_db::actor::load(&database, actor_id) {
                        Ok(Some(record)) => hx2_actor::ActorData::from_record(record).held_money(),
                        _ => 0,
                    }
                };
                if held_money < total {
                    let msg = format!(
                        "购买该物品需要{}，当前金钱不足",
                        crate::session::domain::notice::text::format_money(total_u32)
                    );
                    let _ = crate::session::domain::notice::push_notice(&writer, actor_id, &msg);
                    return;
                }
                let book = load_goods_book(&state.database, &state.config.goods, actor_id);
                let mut candidate = book.clone();
                let (placed, left) = match candidate.add_counted(
                    CONTAINER_INVENTORY,
                    goods_id,
                    count as i32,
                    &state.config.goods,
                ) {
                    Ok(result) => result,
                    Err(error) => {
                        println!("[{peer}] 商店购买放不进背包: {error:?}");
                        let _ = crate::session::domain::notice::push_notice(&writer, actor_id, "背包已满");
                        return;
                    }
                };
                if left > 0 || placed.is_empty() {
                    let _ = crate::session::domain::notice::push_notice(&writer, actor_id, "背包已满");
                    return;
                }
                persist_goods_book(&state.database, actor_id, &candidate);
                add_held_money(state, actor_id, -total);
                let book = load_goods_book(&state.database, &state.config.goods, actor_id);
                let uid_high = goods_uid_high(open_shop.map_id);
                let slots: Vec<i32> = placed.iter().map(|(slot, _uid)| *slot).collect();
                if let Err(error) = send_slots_after_drag(
                    &state.config,
                    &peer,
                    &book,
                    uid_high,
                    CONTAINER_INVENTORY,
                    &slots,
                    &writer,
                ) {
                    println!("[{peer}] 商店购买后刷新背包失败: {error}");
                }
                if let Err(error) =
                    resend_hero_context(state, world_state, sessions, actor_id, false)
                {
                    println!("[{peer}] 商店购买后刷新属性失败: {error}");
                }
                let result = encode_npc_trade_result(
                    actor_id,
                    open_shop.npc_uid_low,
                    open_shop.npc_uid_high,
                    NPC_TRADE_SUBCMD_BUY,
                    goods_id.max(0) as u32,
                    count,
                    total_u32,
                );
                if let Err(error) = send_via(&writer, &result) {
                    println!("[{peer}] 商店购买结果下发失败: {error}");
                }
                println!("[{peer}] 商店购买 物品 {goods_id} ×{count}，花费 {total}");
            }
            NpcTradeRequest::Sell { uid, count } => {
                if count == 0 || count > i32::MAX as u32 {
                    println!("[{peer}] 商店出售数量非法（{count}），忽略");
                    return;
                }
                let expected_high = goods_uid_high(open_shop.map_id);
                if (uid >> 32) as u32 != expected_high {
                    println!("[{peer}] 出售物品 uid 高位与商店地图不符，忽略");
                    return;
                }
                let uid_low = uid as u32;
                let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
                let Some((container_id, place, goods_id, goods_number)) = book
                    .find(i64::from(uid_low))
                    .map(|(container_id, place, goods)| {
                        (container_id, place, goods.goods_id, goods.number)
                    })
                else {
                    println!("[{peer}] 出售物品 uid {uid_low:08X} 不在账本里，忽略");
                    return;
                };
                if container_id != CONTAINER_INVENTORY {
                    println!("[{peer}] 出售物品不在背包里，忽略");
                    return;
                }
                if goods_number <= 0 || count > goods_number as u32 {
                    println!("[{peer}] 出售数量 {count} 超过背包数量 {goods_number}，忽略");
                    return;
                }
                let Some(prop) = state.config.goods.get(goods_id) else {
                    println!("[{peer}] 出售物品 {goods_id} 不在配置表里");
                    return;
                };
                let unit_price = i64::from(prop.sell_price);
                if unit_price <= 0 {
                    let _ = send_sys_notice(&peer, "这件东西商人不收", &writer);
                    return;
                }
                let Some(total) = unit_price.checked_mul(i64::from(count)) else {
                    println!("[{peer}] 出售金额溢出，忽略");
                    return;
                };
                let Ok(total_u32) = u32::try_from(total) else {
                    println!("[{peer}] 出售金额超出协议范围，忽略");
                    return;
                };
                if !crate::session::domain::actor::can_receive_held_money(state, actor_id, total) {
                    let _ = send_sys_notice(&peer, "金钱已满，无法卖出物品", &writer);
                    return;
                }
                if count == goods_number as u32 {
                    book.take(CONTAINER_INVENTORY, place);
                } else if let Some(goods) = book
                    .container_mut(CONTAINER_INVENTORY)
                    .and_then(|container| container.get_mut(place))
                {
                    goods.number -= count as i32;
                }
                persist_goods_book(&state.database, actor_id, &book);
                add_held_money(state, actor_id, total);
                let book = load_goods_book(&state.database, &state.config.goods, actor_id);
                if let Err(error) = send_slots_after_drag(
                    &state.config,
                    &peer,
                    &book,
                    expected_high,
                    CONTAINER_INVENTORY,
                    &[place],
                    &writer,
                ) {
                    println!("[{peer}] 商店出售后刷新背包失败: {error}");
                }
                if let Err(error) =
                    resend_hero_context(state, world_state, sessions, actor_id, false)
                {
                    println!("[{peer}] 商店出售后刷新属性失败: {error}");
                }
                let result = encode_npc_trade_result(
                    actor_id,
                    open_shop.npc_uid_low,
                    open_shop.npc_uid_high,
                    NPC_TRADE_SUBCMD_SELL,
                    goods_id.max(0) as u32,
                    count,
                    total_u32,
                );
                if let Err(error) = send_via(&writer, &result) {
                    println!("[{peer}] 商店出售结果下发失败: {error}");
                }
                println!("[{peer}] 商店出售 物品 {goods_id} ×{count}，得到 {total}");
            }
        }
    }
}

fn read_trade_session(
    sessions: &std::collections::HashMap<u64, crate::session::SessionState>,
    connection_id: u64,
) -> Option<(i32, String, std::sync::mpsc::Sender<Vec<u8>>, OpenShop)> {
    let session = sessions.get(&connection_id)?;
    let actor_id = session.my_actor_id? as i32;
    if !matches!(session.open_interaction, Some(OpenInteraction::Shop)) {
        println!("[{}] 0x1045 交易但商店未打开，忽略", session.peer);
        return None;
    }
    let open_shop = session.open_shop.clone()?;
    Some((
        actor_id,
        session.peer.clone(),
        session.writer.clone(),
        open_shop,
    ))
}
