//! 容器与物品的契约入口：`(5,7)` 容器请求、右键快速交互。
//!
//! 具体动作在 `domain::item::{inventory,depot,shop,dropchest}`，共享能力在 `domain::item` 与 `infra`。

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, WorldState};
use crate::session::infra::hex_preview;
use crate::session::domain::world::scene_enter::replay_hero_context;
use crate::session::domain::item::{send_container_contents, send_container_update, send_slots_after_drag, send_clean_show, goods_uid_high, current_map_id, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use crate::session::domain::item::depot::{deposit_goods_to_depot, take_goods_from_depot};
use crate::session::domain::item::dropchest::{
    find_drop_chest_by_item_uid, pick_up_drop_chest, send_drop_chest_container,
};
use crate::session::domain::item::inventory::{unequip_to_bag, wear_block_reason, wear_from_bag};
use crate::session::domain::item::shop::sell_goods_to_shop;
use crate::session::session_state::OpenInteraction;

/// 快速交互结果：区分未命中、已处理、以及是否需要刷新主角上下文（金钱变化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuickOutcome {
    NotHandled,
    Handled { money_changed: bool },
}

pub(crate) fn handle_quick_interaction(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    interaction: Option<OpenInteraction>,
    open_shop: Option<&crate::session::session_state::OpenShop>,
    equipment_panel_open: Option<bool>,
    container_id: u32,
    place: i32,
    uid_low: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<QuickOutcome> {
    if place < 0 {
        return Ok(QuickOutcome::Handled { money_changed: false });
    }
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    // 装备栏里的东西：右键永远是「脱下回背包」，跟开的是仓库还是商店无关。
    // 2026-12-03 实测踩坑：不加这条时，仓库开着右键装备栏会被当成「存入」丢掉，
    // 用户看到的现象是「点一下装备就没了」。
    if container_id == CONTAINER_EQUIPMENT {
        let Some(goods) = book
            .container(CONTAINER_EQUIPMENT)
            .and_then(|container| container.get(place))
            .cloned()
        else {
            return Ok(QuickOutcome::Handled { money_changed: false });
        };
        unequip_to_bag(state, world_state, peer, actor_id, &mut book, place, &goods, writer)?;
        return Ok(QuickOutcome::Handled { money_changed: false });
    }
    // 背包装备的右键语义看「装备栏窗口开没开」（用户 2026-12-03 定下的规则）：
    //   装备栏开着   = 用户在整理人物面板 → 穿上 / 替换
    //   装备栏没开   = 用户在仓库/商店干活 → 交给下面的窗口分流（存进仓库 / 卖给商人）
    // 旧客户端不上报窗口状态（None）时保持老行为「永远穿」，免得旧补丁突然开始存装备。
    if container_id == CONTAINER_INVENTORY {
        if let Some(goods) = book
            .container(CONTAINER_INVENTORY)
            .and_then(|container| container.get(place))
            .cloned()
        {
            let is_equipment = state
                .config
                .goods
                .get(goods.goods_id)
                .is_some_and(|prop| prop.class == hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT);
            let should_wear = equipment_panel_open.unwrap_or(true);
            if is_equipment && should_wear {
                wear_from_bag(
                    state,
                    world_state,
                    peer,
                    actor_id,
                    &mut book,
                    place,
                    &goods,
                    false,
                    writer,
                )?;
                return Ok(QuickOutcome::Handled { money_changed: false });
            }
            if is_equipment {
                println!(
                    "[{peer}]   快速交互 → 背包装备{} 但装备栏没开，按当前窗口分流",
                    goods.goods_id
                );
            }
        }
    }
    // 其余才按「当前开着哪个窗口」分流：药品 / 材料才是可存可卖的东西。
    let depot_first = crate::session::domain::item::depot::DEPOT_CONTAINER_ID_BASE;
    let depot_last = depot_first + crate::session::domain::item::depot::DEPOT_MAX_LEVEL;
    match interaction {
        Some(OpenInteraction::Depot) if container_id == CONTAINER_INVENTORY => {
            let Some(goods) = book
                .container(CONTAINER_INVENTORY)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(QuickOutcome::Handled { money_changed: false });
            };
            deposit_goods_to_depot(state, peer, actor_id, &mut book, place, &goods, writer)?;
            Ok(QuickOutcome::Handled { money_changed: false })
        }
        Some(OpenInteraction::Depot) if (depot_first..depot_last).contains(&container_id) => {
            let Some(goods) = book
                .container(container_id)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(QuickOutcome::Handled { money_changed: false });
            };
            take_goods_from_depot(state, peer, actor_id, &mut book, container_id, place, &goods, writer)?;
            Ok(QuickOutcome::Handled { money_changed: false })
        }
        Some(OpenInteraction::Shop) if container_id == CONTAINER_INVENTORY => {
            let Some(goods) = book
                .container(CONTAINER_INVENTORY)
                .and_then(|container| container.get(place))
                .cloned()
            else {
                return Ok(QuickOutcome::Handled { money_changed: false });
            };
            let sold = sell_goods_to_shop(
                state,
                world_state,
                peer,
                actor_id,
                open_shop,
                &mut book,
                place,
                &goods,
                writer,
            )?;
            Ok(QuickOutcome::Handled { money_changed: sold })
        }
        // 不做商店货架右键快速购买（用户 2026-12-15 明确）：商店购买仅走原生 0x1045。
        Some(OpenInteraction::Shop) if container_id == crate::session::domain::item::shop::SHOP_CONTAINER_ID => {
            println!("[{peer}]   右键商店货架 → 已禁用右键快速购买，忽略");
            Ok(QuickOutcome::Handled { money_changed: false })
        }
        Some(_) => {
            println!(
                "[{peer}]   快速交互 → 容器{container_id} 不符合当前窗口语义，忽略（uid={uid_low:08X} 格位{place}）"
            );
            Ok(QuickOutcome::Handled { money_changed: false })
        }
        None => Ok(QuickOutcome::Handled { money_changed: false }),
    }
}


/// 处理客户端上行的 (5,7) 容器请求。
///
/// 上行布局：root(5) / action(7) / u16 子消息号 / payload。子消息号见
/// `hx2_proto::equipment`（version.1 实测：0 移动、2 移除、5 打开、6 关闭）。
pub(crate) fn handle_container_request(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    use hx2_proto::equipment::{
        decode_container_id, ContainerMoveRequest, ContainerRemoveRequest, CONTAINER_SUB_CLOSE,
        CONTAINER_SUB_MOVE, CONTAINER_SUB_OPEN, CONTAINER_SUB_REMOVE, CONTAINER_SUB_TAKE_ALL,
    };
    if body.len() < 2 {
        println!("[{peer}]   容器请求短于 2 字节，丢弃");
        return Ok(());
    }
    let sub = u16::from_le_bytes([body[0], body[1]]);
    let payload = &body[2..];
    match sub {
        CONTAINER_SUB_OPEN => {
            let Some(container_id) = decode_container_id(payload) else {
                println!("[{peer}]   容器打开请求 payload {} 字节，不是 4，丢弃", payload.len());
                return Ok(());
            };
            if container_id == 0 {
                // 客户端在容器 id 还没同步上时会先发 0，两个主容器都铺一遍。
                send_container_contents(state, peer, actor_id, CONTAINER_EQUIPMENT, writer)?;
                return send_container_contents(state, peer, actor_id, CONTAINER_INVENTORY, writer);
            }
            // 盒子容器：客户端拿盒内物品的 uid 当容器号来问内容，命中掉落盒就回
            // 「第 0 格 = 这件物品」，否则它会拿到一个空容器、拾取窗口判定无数据。
            if let Some((_box_id, chest)) = find_drop_chest_by_item_uid(world_state, container_id) {
                return send_drop_chest_container(peer, container_id, &chest, writer);
            }
            send_container_contents(state, peer, actor_id, container_id, writer)
        }
        CONTAINER_SUB_CLOSE => {
            println!(
                "[{peer}]   容器关闭 {}",
                decode_container_id(payload).unwrap_or(0)
            );
            Ok(())
        }
        CONTAINER_SUB_MOVE => {
            let Some(request) = ContainerMoveRequest::decode(payload) else {
                println!(
                    "[{peer}]   容器移动请求 payload {} 字节，不足 28，丢弃",
                    payload.len()
                );
                return Ok(());
            };
            println!(
                "[{peer}]   容器移动 uid={:#x} {}:{} -> {}:{} 数量={}",
                request.uid(),
                request.source_container_id,
                request.source_location,
                request.target_container_id,
                request.target_location,
                request.number
            );
            if request.number <= 0 {
                println!("[{peer}]   移动数量 {} 非正，拒绝", request.number);
                return Ok(());
            }
            // 「单个拾取」在客户端就是一个普通拖拽：把格子从盒子容器拖到背包。
            // 盒子容器不在物品账本里（它是掉落盒虚拟出来的），所以必须在查账本之前
            // 拦下来，否则只会撞上「源格是空的」然后无限重发。
            // （2026-11-26 日志：`容器移动 uid=0x800045d4d75bb 1565357499:0 -> 2:15 数量=1`）
            if let Some((box_id, _chest)) =
                find_drop_chest_by_item_uid(world_state, request.source_container_id)
            {
                println!(
                    "[{peer}]   从掉落盒容器 {} 拾取（盒子 #{box_id:016X}）",
                    request.source_container_id
                );
                // 先把客户端手里那个盒子容器清空：盒子捡走后它不该再显示任何东西。
                let capacity =
                    hx2_world::Container::default_capacity(request.source_container_id);
                let cleared: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
                    .map(hx2_proto::equipment::ContainerRecord::removal)
                    .collect();
                send_container_update(peer, request.source_container_id, &cleared, writer)?;
                return pick_up_drop_chest(state, world_state, peer, actor_id, box_id, writer);
            }
            let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
            // 定位只按「客户端说的源格位」：服务端账本一个格只有一件东西，格位就够。
            // uid 不能拿来做判据 —— 它是物品身份指纹（见 `stable_goods_uid`），
            // 物品每换一次格就会变，客户端手里常常还是上一轮的旧值。比 uid 会让
            // 一半拖动被误判成「物品不存在」而整包重发（36 条记录 + 全部物品上下文），
            // 玩家看到的就是「拖一下卡一下」。
            let source_exists = book
                .container(request.source_container_id)
                .and_then(|container| container.get(request.source_location))
                .is_some();
            if !source_exists {
                println!(
                    "[{peer}]   移动请求 源格 {}:{} 是空的，重发源容器",
                    request.source_container_id, request.source_location
                );
                return send_container_contents(
                    state,
                    peer,
                    actor_id,
                    request.source_container_id,
                    writer,
                );
            }
            let source_container = request.source_container_id;
            let target_container = request.target_container_id;
            let source_slot = request.source_location;
            let target_slot = request.target_location;
            // 拖进装备栏 = 右键穿戴的另一种走法，限制必须一致（用户 2026-11-26 要求）。
            // 拒绝时把被拖的源格原样刷回去，客户端收到的记录没变就不会把物品挪走。
            if target_container == CONTAINER_EQUIPMENT {
                let claimed = book
                    .container(source_container)
                    .and_then(|container| container.get(source_slot))
                    .cloned();
                if let Some(claimed) = claimed {
                    if let Some(reason) = wear_block_reason(state, actor_id, &claimed) {
                        println!(
                            "[{peer}]   拖拽穿戴被拒 → 物品{} {reason}",
                            claimed.goods_id
                        );
                        return send_container_contents(
                            state,
                            peer,
                            actor_id,
                            source_container,
                            writer,
                        );
                    }
                }
            }
            // 一条移动请求覆盖四种语义：目标空 → 移动/拆分；目标同类可叠 → 叠加；
            // 其它 → 对调。判定只在服务端做一次（客户端发什么都不能替它决定）。
            match book.drag(
                source_container,
                source_slot,
                target_container,
                target_slot,
                request.number,
            ) {
                Ok(kind) => {
                    println!(
                        "[{peer}]   拖动 {kind:?} {source_container}:{source_slot} -> {target_container}:{target_slot}"
                    );
                    persist_goods_book(&state.database, actor_id, &book);
                    // 落盘后重新载入：账本 uid 是内容指纹（stable_goods_uid），而拖拽拆分出的
                    // 新物品用的是自增 uid（1、2、3…）。不重载就会把自增 uid 发给客户端，
                    // 之后它拿这个 uid 找不到东西（右键用物品就是按 uid 找）。
                    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
                    let uid_high = goods_uid_high(current_map_id(state, actor_id));
                    // 每格一条记录，理由见 send_slots_after_drag 的注释。
                    // 同容器合成一个包（伪服 inventory.py:316 也是这么做的），
                    // 跨容器只能分两个包 —— 记录里没有容器号，不能混发。
                    if source_container == target_container {
                        let mut slots = vec![source_slot, target_slot];
                        slots.dedup();
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            source_container,
                            &slots,
                            writer,
                        )?;
                    } else {
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            source_container,
                            &[source_slot],
                            writer,
                        )?;
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            target_container,
                            &[target_slot],
                            writer,
                        )?;
                    }
                    // 装备栏变动要重发外观快照：CLEAN_SHOW 是「整体重置」语义，不发的话
                    // 客户端保留上一帧外观 —— 脱下装备人物模型还穿着，就是这个原因。
                    if source_container == CONTAINER_EQUIPMENT
                        || target_container == CONTAINER_EQUIPMENT
                    {
                        send_clean_show(state, peer, actor_id, actor_id as i64, writer)?;
                        // 装备变了，面板必须重算：物攻/物防的区间是「五维单值 +
                        // Σ装备 min/max」撑开的，只重发外观的话属性面板还是旧数字。
                        replay_hero_context(state, world_state, peer, actor_id, writer)?;
                    }
                    Ok(())
                }
                Err(error) => {
                    println!("[{peer}]   拖动失败: {}", error.describe());
                    Ok(())
                }
            }
        }
        CONTAINER_SUB_REMOVE => {
            let Some(request) = ContainerRemoveRequest::decode(payload) else {
                println!(
                    "[{peer}]   容器移除请求 payload {} 字节，不足 16，丢弃",
                    payload.len()
                );
                return Ok(());
            };
            println!(
                "[{peer}]   容器移除 uid={:#x} {}:{}",
                request.uid(),
                request.source_container_id,
                request.source_location
            );
            let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
            // 定位只按「客户端说的源格位」，理由同移动分支：uid 是物品身份指纹，
            // 物品换过格就会变，拿它当判据会让一半请求被误判成「物品不存在」。
            let source_exists = book
                .container(request.source_container_id)
                .and_then(|container| container.get(request.source_location))
                .is_some();
            if !source_exists {
                println!(
                    "[{peer}]   移除请求 源格 {}:{} 是空的，重发源容器",
                    request.source_container_id, request.source_location
                );
                return send_container_contents(
                    state,
                    peer,
                    actor_id,
                    request.source_container_id,
                    writer,
                );
            }
            match book.take(request.source_container_id, request.source_location) {
                Some(goods) => {
                    println!(
                        "[{peer}]   已移除 {} x{}",
                        goods.goods_id, goods.number
                    );
                    persist_goods_book(&state.database, actor_id, &book);
                    // 这里走全量重发：`send_container_contents` 自己会重新载入账本，
                    // uid 天然是落盘后的内容指纹，不需要在本地再 reload 一次。
                    send_container_contents(
                        state,
                        peer,
                        actor_id,
                        request.source_container_id,
                        writer,
                    )?;
                    // 从装备栏移除同样要重发外观，不然人物模型还挂着脱下来的装备。
                    if request.source_container_id == CONTAINER_EQUIPMENT {
                        send_clean_show(state, peer, actor_id, actor_id as i64, writer)?;
                        replay_hero_context(state, world_state, peer, actor_id, writer)?;
                    }
                    Ok(())
                }
                None => {
                    println!("[{peer}]   源格没有物品，移除无效");
                    Ok(())
                }
            }
        }
        CONTAINER_SUB_TAKE_ALL => {
            // 「全部拾取」：payload = [u32 目标容器][u32 源容器]。
            // 目前只有一种源容器有内容 —— 掉落盒虚拟容器，所以就是整盒捡走。
            if payload.len() != 8 {
                println!(
                    "[{peer}]   全部拾取 payload {} 字节，不是 8，丢弃",
                    payload.len()
                );
                return Ok(());
            }
            let target_container = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
            let source_container = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            println!(
                "[{peer}]   全部拾取 源容器 {source_container} -> 目标容器 {target_container}"
            );
            let Some((box_id, _chest)) = find_drop_chest_by_item_uid(world_state, source_container) else {
                println!(
                    "[{peer}]   全部拾取：源容器 {source_container} 不是掉落盒，暂不处理"
                );
                return Ok(());
            };
            let capacity = hx2_world::Container::default_capacity(source_container);
            let cleared: Vec<hx2_proto::equipment::ContainerRecord> = (0..capacity)
                .map(hx2_proto::equipment::ContainerRecord::removal)
                .collect();
            send_container_update(peer, source_container, &cleared, writer)?;
            pick_up_drop_chest(state, world_state, peer, actor_id, box_id, writer)
        }
        // 子消息号 1 和 7 的语义还没有证据：只记日志，不动作。
        other => {
            println!(
                "[{peer}]   容器子消息 {other} 未实现，payload {} 字节 {}",
                payload.len(),
                hex_preview(payload, 32)
            );
            Ok(())
        }
    }
}

/// 右键包里的「快速交互」变体：仓库 / 商店 / 装备栏格子右键。
///
/// 原版客户端只给背包物品发右键包，仓库和商店格子一个包都不发；这条变体来自
/// 客户端补丁，把容器号与格位塞进包尾。旧格式 `body[16..20]=0xDEAD` 且容器号在
/// `body[8..16]`；新格式 `body[16]` 低 7 位 `0xA4` 表示字段有效、格位一律按 uid 反查。
pub(crate) fn try_quick_interaction(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    body: &[u8],
    interaction: Option<OpenInteraction>,
    open_shop: Option<&crate::session::session_state::OpenShop>,
    writer: &Sender<Vec<u8>>,
) -> io::Result<QuickOutcome> {
    if body.len() < 12 {
        return Ok(QuickOutcome::NotHandled);
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let old_quick = body.len() >= 24
        && u32::from_le_bytes([body[16], body[17], body[18], body[19]]) == crate::session::infra::PATCH_REPORT_MAGIC
        && interaction.is_some();
    let new_quick = body.len() >= 22
        && body[16] & 0xFE == crate::session::domain::item::QUICK_PANEL_REPORT_MARK & 0xFE
        && interaction.is_some();
    if !old_quick && !new_quick {
        return Ok(QuickOutcome::NotHandled);
    }
    let (quick_container, quick_place) = if old_quick {
        (
            u32::from_le_bytes([body[8], body[9], body[10], body[11]]),
            i32::from_le_bytes([body[12], body[13], body[14], body[15]]),
        )
    } else {
        // 装备栏是纯 UI 窗口，客户端开关它一个包都不发，只能靠补丁上报。
        let book = load_goods_book(&state.database, &state.config.goods, actor_id as i32);
        let Some(found) = book
            .find(uid_low as i64)
            .map(|(container, place, _)| (container, place))
        else {
            println!("[{peer}]   快速交互 → uid={uid_low:08X} 不在物品账本里，忽略");
            return Ok(QuickOutcome::Handled { money_changed: false });
        };
        found
    };
    let equipment_panel_open = if new_quick {
        Some(body[16] & 1 != 0)
    } else {
        None
    };
    handle_quick_interaction(
        state,
        world_state,
        peer,
        actor_id as i32,
        interaction,
        open_shop,
        equipment_panel_open,
        quick_container,
        quick_place,
        uid_low,
        writer,
    )
}
