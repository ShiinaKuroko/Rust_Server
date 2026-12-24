//! 背包与装备：使用道具、穿戴、卸下。

use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::io;
use crate::session::{AppState, ThingId, WorldState, actor};
use crate::session::domain::world::scene_enter::replay_hero_context;
use crate::session::domain::item::{send_slots_after_drag, send_clean_show, goods_uid_high, current_map_id, CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use crate::session::session_state::OpenInteraction;

/// 右键使用背包物品（0x1042）。
///
/// 第一阶段只做「点得动」：把那一格的数量减一（最后一瓶就清空），再把该格重新下发，
/// 用户立刻能看到数字变化，证明右键链路通了。
///
/// 物品效果（回血/回蓝/BUFF）**不在这里做** —— 那是后面统一的「物品效果框架」的事，
/// 靠 `MedicamentReact.res` 的 reacttype/reactstate 数据驱动。
/// 给 2180 件物品各写一条分支是这个项目最不能犯的错。
pub(crate) fn use_goods_item(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    // 角色的世界实体 id。骑乘道具要拿它当 `0x105F` / `0x1060` 动作头的 uid，
    // 所以从调用方传进来，不在函数里再查一遍。
    thing_id: ThingId,
    body: &[u8],
    _interaction: Option<OpenInteraction>,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if body.len() < 20 {
        println!(
            "[{peer}]   右键使用物品长度异常：期望 20 实际 {} body={:02X?}",
            body.len(),
            body
        );
        return Ok(());
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    // 穿戴专用魔数：客户端 WndMgr.dll 的补丁在右键背包物品时会额外发一条 0x1042，
    // 把 body 的 +8 字段（正常是常量 16）写成 0xDEAD。
    // 药走原路径已经消耗过一次，这条补充包绝不能再扣数量；
    // 装备走原路径被客户端吃掉了，只有这条补充包会到服务端。
    let wear_only = body.len() >= 12
        && u32::from_le_bytes([body[8], body[9], body[10], body[11]]) == crate::session::infra::PATCH_REPORT_MAGIC;
    let actor_id = actor_id as i32;
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    // uid 是服务端进程级分配的（见 GoodsUidAllocator），只能按 uid 反查，不能按格位算。
    let found = book.find(uid_low as i64).map(|(container, place, _)| (container, place));
    let Some((container_id, place)) = found else {
        println!("[{peer}]   右键使用物品 → uid={uid_low:08X} 不在物品账本里");
        return Ok(());
    };
    if container_id != CONTAINER_INVENTORY && container_id != CONTAINER_EQUIPMENT {
        println!("[{peer}]   右键使用物品 → 容器{container_id} 既不是背包也不是装备栏，跳过");
        return Ok(());
    }
    let Some(goods) = book
        .container(container_id)
        .and_then(|container| container.get(place))
        .cloned()
    else {
        println!("[{peer}]   右键使用物品 → 容器{container_id} 格位{place} 是空的");
        return Ok(());
    };
    // 骑乘道具，两类语义完全不同：
    //
    //   - 灵笛（14026）：永久凭证。右键 = 召唤 / 收回切换，**不扣数量**。
    //   - 灵珠（14031..14150）：消耗品。右键 = 解封成坐骑，**成功才扣 1 个**；
    //     职业不符 / 等级不够 / 已有坐骑都算失败，灵珠原样留着。
    //
    // 放在装备判定之前，是因为它们「不可叠放」——再往下走会被当成装备拒绝。
    if let Some(kind) = crate::session::domain::mount::classify_ride_item(i64::from(goods.goods_id)) {
        match kind {
            crate::session::domain::mount::RideItemKind::Whistle => {
                let riding_now = world_state.mount.riding.contains_key(&thing_id.0);
                let outcome = if riding_now {
                    crate::session::domain::mount::ride_down(
                        state,
                        world_state,
                        peer,
                        thing_id,
                        actor_id as u32,
                        writer,
                    )
                    .map(|()| "下骑")
                } else {
                    crate::session::domain::mount::ride_up(
                        state,
                        world_state,
                        peer,
                        thing_id,
                        actor_id as u32,
                        writer,
                    )
                    .map(|_| "上骑")
                };
                match outcome {
                    Ok(action) => println!(
                        "[{peer}]   右键{}（{}）→ {action}",
                        kind.name(),
                        goods.goods_id
                    ),
                    Err(error) => println!(
                        "[{peer}]   右键{}（{}）失败: {error}",
                        kind.name(),
                        goods.goods_id
                    ),
                }
                return Ok(());
            }
            crate::session::domain::mount::RideItemKind::Orb => {
                let unsealed = crate::session::domain::mount::unseal_mount(
                    state,
                    peer,
                    actor_id as u32,
                    i64::from(goods.goods_id),
                    goods.stored_time,
                    writer,
                );
                match unsealed {
                    Ok(true) => {
                        let remaining = goods.number - 1;
                        if remaining > 0 {
                            if let Some(item) = book
                                .container_mut(container_id)
                                .and_then(|container| container.get_mut(place))
                            {
                                item.set_number(remaining);
                            }
                        } else if let Some(container) = book.container_mut(container_id) {
                            container.remove(place);
                        }
                        persist_goods_book(&state.database, actor_id, &book);
                        let book = load_goods_book(&state.database, &state.config.goods, actor_id);
                        let uid_high = goods_uid_high(current_map_id(state, actor_id));
                        send_slots_after_drag(
                            &state.config,
                            peer,
                            &book,
                            uid_high,
                            container_id,
                            &[place],
                            writer,
                        )?;
                        println!(
                            "[{peer}]   灵珠 {} 解封成功，扣到 {} 个",
                            goods.goods_id, remaining
                        );
                    }
                    Ok(false) => println!(
                        "[{peer}]   灵珠 {} 没解封成功，道具保留",
                        goods.goods_id
                    ),
                    Err(error) => println!(
                        "[{peer}]   解封灵珠 {} 出错: {error}",
                        goods.goods_id
                    ),
                }
                return Ok(());
            }
        }
    }
    // 右键**已穿戴**的装备 = 卸到背包空格（用户 2026-11-23 定下的两条需求之一）。
    if container_id == CONTAINER_EQUIPMENT {
        return unequip_to_bag(
            state,
            world_state,
            peer,
            actor_id,
            &mut book,
            place,
            &goods,
            writer,
        );
    }
    // 装备：右键 = 穿到对应装备栏格位；那格已有装备就互换（旧件回背包这一格）。
    //
    // 槽位来自配置表「可装备位置1/2/3」（`Equipment.cse` 的列 29/30/31）：
    // 三个位置里第一个 >= 0 的就是它该进的格位（实测 1900 皮褂 = 2、1902 石刀 = 7）。
    // 一件装备写三个位置是给「戒指/项链」这类能戴两个环的留的，先只用第一个。
    // 补充包只负责穿戴/卸下：到这里说明它不是装备（药品或杂物），
    // 原路径已经处理过，直接返回，避免数量被扣第二次。
    if wear_only {
        println!(
            "[{peer}]   右键使用物品（穿戴补充包）→ 物品{} 不是装备，跳过消耗",
            goods.goods_id
        );
        return Ok(());
    }
    if !goods.can_pile() {
        let is_equipment = state
            .config
            .goods
            .get(goods.goods_id)
            .is_some_and(|prop| prop.class == hx2_proto::goods::CLIENT_GOODS_CLASS_EQUIPMENT);
        if is_equipment {
            return wear_from_bag(
                state,
                world_state,
                peer,
                actor_id,
                &mut book,
                place,
                &goods,
                false,
                writer,
            );
        }
        println!(
            "[{peer}]   右键使用物品 → 物品{} 不可叠放也不是装备，跳过",
            goods.goods_id
        );
        return Ok(());
    }
    // 消耗品：先按作用表结算（回血 / 回蓝 / 挂状态），处理不了就**不扣数量**。
    //
    // 放在扣数量之前是有意的：状态包与属性包要先发出去，客户端先看到血涨、图标亮，
    // 再收到格子里的数字变少。顺序反了会闪一下旧血量。
    // 坐骑饲料先于通用消耗品判定：大豆 24002 / 晖明丹 24003 在 Warrant.cse（凭证类），
    // 没有 medica 字段也没有 reactid，走 use_consumable 会被直接判「没作用」。
    let consumed = if let Some(shenmo_consumed) =
        crate::session::domain::shenmo::try_use_shenmo_item(
            state,
            world_state,
            peer,
            actor_id,
            goods.goods_id,
            writer,
        )?
    {
        shenmo_consumed
    } else if crate::session::domain::mount::is_mount_feed(goods.goods_id) {
        crate::session::domain::mount::feed_mount(state, world_state, peer, actor_id as u32, goods.goods_id, writer)?
    } else {
        crate::session::domain::item::use_consumable(
            state,
            world_state,
            peer,
            actor_id,
            goods.goods_id,
            crate::session::domain::actor::runtime::now_ms(),
            writer,
        )?
    };
    if !consumed {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 的作用还没实现，本次不消耗",
            goods.goods_id
        );
        return Ok(());
    }
    let remaining = goods.number - 1;
    if remaining > 0 {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 数量 {} → {remaining}",
            goods.goods_id, goods.number
        );
    } else {
        println!(
            "[{peer}]   右键使用物品 → 物品{} 数量 {} → 用完清格",
            goods.goods_id, goods.number
        );
    }
    if remaining > 0 {
        if let Some(item) = book
            .container_mut(CONTAINER_INVENTORY)
            .and_then(|container| container.get_mut(place))
        {
            item.set_number(remaining);
        }
    } else if let Some(container) = book.container_mut(CONTAINER_INVENTORY) {
        container.remove(place);
    }
    persist_goods_book(&state.database, actor_id, &book);
    // 落盘后重新载入：账本 uid 是内容指纹（stable_goods_uid），而拖拽拆分出的
    // 新物品用的是自增 uid（1、2、3…）。不重载就会把自增 uid 发给客户端，
    // 之后它拿这个 uid 找不到东西（右键用物品就是按 uid 找）。
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[place],
        writer,
    )?;
    Ok(())
}


/// 按背包格位穿装备（GM `wear` 命令用）。
///
/// 右键穿戴走不到这里：客户端右键**装备**不发 0x1042，服务端收不到事件。
/// 这里把「取账本 → 取该格 → 调 wear_from_bag」三步补上，让 GM 能手动穿。
pub(crate) fn wear_from_bag_by_place(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    bag_place: i32,
    force: bool,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let Some(goods) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.get(bag_place))
        .cloned()
    else {
        println!("[{peer}]   GM 穿戴 → 背包格位{bag_place} 是空的");
        return Ok(());
    };
    wear_from_bag(
        state,
        world_state,
        peer,
        actor_id,
        &mut book,
        bag_place,
        &goods,
        force,
        writer,
    )
}

/// 右键背包里的装备 → 穿到对应装备栏格位（该格有装备就互换）。
///
/// 复用账本已有的 `drag`：它对「目标格有东西」的实现就是交换，正好等于「替换装备」。
/// 位置来自 `EquipProp.positions`（`Equipment.cse` 的「可装备位置1/2/3」）。
///
/// 刷新三件事：背包那一格、装备栏那一格、**还有 `CLEAN_SHOW`** ——
/// 客户端 `CContainer::OnUpdate` 只重建格子里的物件，不碰人物模型，
/// 少了 CLEAN_SHOW 就会「属性穿上了但外观还是原来的」（2026-11-23 用户实测报过）。
/// 这件装备现在能不能穿：等级不够 / 职业不符都算不能。
///
/// 表里的「使用职业」：0 通用、1~4 四职业、5 是那件 109 级神器（见 EquipProp::job_allowed）。
/// 查不到配置（GM 造的测试物品等）时放行，别把调试路也堵死。
pub(crate) fn wear_block_reason(
    state: &Arc<AppState>,
    actor_id: i32,
    goods: &hx2_world::Goods,
) -> Option<String> {
    let prop = state.config.goods.get(goods.goods_id)?;
    let equip = prop.equip.as_ref()?;
    let database = state.database.lock().ok()?;
    let record = actor::load(&database, actor_id).ok().flatten()?;
    let level = u32::from(record.lExploitLevel).max(1);
    let job = u32::from(record.lCampID).max(1);
    if u32::from(prop.level) > level {
        return Some(format!("需要等级 {}（当前 {}）", prop.level, level));
    }
    if !equip.job_allowed(job) {
        return Some(format!("需要职业 {}（当前 {}）", equip.required_job, job));
    }
    None
}

pub(crate) fn wear_from_bag(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    force: bool,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(prop) = state.config.goods.get(goods.goods_id) else {
        println!("[{peer}]   右键穿戴 → 物品{} 在配置表里查不到", goods.goods_id);
        return Ok(());
    };
    let Some(equip) = prop.equip.as_ref() else {
        println!("[{peer}]   右键穿戴 → 物品{} 没有装备属性", goods.goods_id);
        return Ok(());
    };
    // 职业 / 等级限制（用户 2026-11-26 要求）：不满足就把背包那一格原样刷回去，
    // 客户端收到同一个物品记录就不会把它挪走。`force` 只给 GM 用。
    if !force {
        if let Some(reason) = wear_block_reason(state, actor_id, goods) {
            println!("[{peer}]   右键穿戴被拒 → 物品{} {reason}", goods.goods_id);
            let book = load_goods_book(&state.database, &state.config.goods, actor_id);
            let uid_high = goods_uid_high(current_map_id(state, actor_id));
            return send_slots_after_drag(
                &state.config,
                peer,
                &book,
                uid_high,
                CONTAINER_INVENTORY,
                &[bag_place],
                writer,
            );
        }
    }
    // 「可装备位置1/2/3」三列里有效的那几个就是可选槽位。
    // 单槽位装备（头盔只认 0）只有一个有效值；戒指认 6 和 9、武魂认 5 和 10，是两个。
    let slots: Vec<i32> = equip
        .positions
        .iter()
        .copied()
        .filter(|position| *position >= 0)
        .map(i32::from)
        .collect();
    let Some(&first_slot) = slots.first() else {
        println!("[{peer}]   右键穿戴 → 物品{} 没有可装备位置", goods.goods_id);
        return Ok(());
    };
    // 双槽位规则（用户 2026-11-23 提的需求）：
    //   第一次点 → 穿第一个空槽；第一个满了再点 → 穿第二个空槽；
    //   两个都满了才落在第一个槽上，靠 drag 的交换语义完成替换。
    let target = slots
        .iter()
        .copied()
        .find(|slot| {
            book.container(CONTAINER_EQUIPMENT)
                .and_then(|container| container.get(*slot))
                .is_none()
        })
        .unwrap_or(first_slot);
    match book.drag(
        CONTAINER_INVENTORY,
        bag_place,
        CONTAINER_EQUIPMENT,
        target,
        goods.number,
    ) {
        Ok(kind) => println!(
            "[{peer}]   右键穿戴 → 物品{} 背包{bag_place} → 装备栏{target}（{kind:?}）",
            goods.goods_id
        ),
        Err(error) => {
            println!(
                "[{peer}]   右键穿戴失败 → 物品{} 背包{bag_place} → 装备栏{target}: {error:?}",
                goods.goods_id
            );
            return Ok(());
        }
    }
    persist_goods_book(&state.database, actor_id, book);
    // 落盘后重载：账本里的自增 uid 不能直接发给客户端（见 `use_goods_item` 的同款注释）。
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
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_EQUIPMENT,
        &[target],
        writer,
    )?;
    // 顺序铁律：槽确认 → 属性重算 → CLEAN_SHOW，避免重发主角上下文冲掉头部装备贴图。
    replay_hero_context(state, world_state, peer, actor_id, writer)?;
    send_clean_show(state, peer, actor_id, i64::from(actor_id), writer)?;
    Ok(())
}

/// 右键装备栏里的装备 → 卸到背包第一个空格。
///
/// 需求（2026-11-23 用户拍板）：右键已经穿戴的装备 = 卸下到背包。
/// 客户端侧补丁让右键装备也发 0x1042，服务端这里按「物品在容器 1」分流到卸下。


pub(crate) fn unequip_to_bag(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    equip_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(empty) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.find_empty())
    else {
        println!("[{peer}]   右键卸下 → 背包已满，物品{} 留在装备栏", goods.goods_id);
        return Ok(());
    };
    match book.drag(
        CONTAINER_EQUIPMENT,
        equip_place,
        CONTAINER_INVENTORY,
        empty,
        goods.number,
    ) {
        Ok(kind) => println!(
            "[{peer}]   右键卸下 → 物品{} 装备栏{equip_place} → 背包{empty}（{kind:?}）",
            goods.goods_id
        ),
        Err(error) => {
            println!(
                "[{peer}]   右键卸下失败 → 物品{} 装备栏{equip_place} → 背包{empty}: {error:?}",
                goods.goods_id
            );
            return Ok(());
        }
    }
    persist_goods_book(&state.database, actor_id, book);
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_EQUIPMENT,
        &[equip_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[empty],
        writer,
    )?;
    // 同 wear_from_bag：先重算面板，再发 CLEAN_SHOW 刷新外观。
    replay_hero_context(state, world_state, peer, actor_id, writer)?;
    send_clean_show(state, peer, actor_id, i64::from(actor_id), writer)?;
    Ok(())
}

