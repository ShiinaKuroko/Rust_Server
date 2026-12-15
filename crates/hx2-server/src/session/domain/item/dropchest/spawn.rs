use super::*;

/// 在世界里生成一只掉落盒，并记下「里面装的是什么」。
///
/// 丢弃物品（`drop_goods_to_ground`）和 GM 指令 `drop` 共用这一段：建 class 6 的
/// CBox、进世界、广播、进 `drop_chests` 账。成功返回盒子 id，进世界失败返回 None。
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    owner_actor_id: i32,
    items: Vec<DropItem>,
    tile_x: i16,
    tile_y: i16,
    writer: &Sender<Vec<u8>>,
) -> Option<i64> {
    let map_id = current_map_id(state, owner_actor_id);
    let goods_class = items
        .first()
        .and_then(|item| state.config.goods.get(item.goods_id))
        .map(|goods| goods.class)
        .unwrap_or(0);
    let chest_id = allocate_drop_chest_id();
    // 每一格都要有自己稳定的 uid：
    // - `uid_low == 0` 表示调用方没有现成的物品 uid（GM 凭空生成），用盒子序号 + 格号
    //   派生一个；客户端要靠它建物品对象，必须唯一且不随重发变。
    // - `uid_high == 0` 会让客户端的 FindThing / CreateItem 直接失败（uid 高半为 0
    //   在它眼里不是合法物品），表现为「盒子能开、列表全空」，所以补成 (map<<16)|4。
    let mut resolved: Vec<DropItem> = Vec::with_capacity(items.len());
    for mut item in items {
        if item.uid_low == 0 {
            // 一格一个全局唯一号：绝不能用 chest_id + index 派生（会与相邻盒子撞号，
            // 客户端按 uid 建容器对象，撞号就串内容 —— 见 allocate_ground_item_uid 注释）。
            item.uid_low = allocate_ground_item_uid();
        }
        // 高半不跟着地图走：客户端把它当容器容量（见 DROP_CHEST_ITEM_UID_HIGH），
        // 带地图号会让拾取窗页数暴涨。
        item.uid_high = DROP_CHEST_ITEM_UID_HIGH;
        resolved.push(item);
    }
    if resolved.is_empty() {
        println!("[{peer}]   掉落箱没有内容，不生成");
        return None;
    }
    let res_id_box = drop_box_res_id(goods_class);
    // 72 字节数据区里 +0x24 的 8 字节是 `SBoxResID { dwResIDBox, dwResIDStar }`
    // （图 ID + 星星 ID），不是物品 uid —— 证据见 `hx2-world/src/thing.rs` 的
    // `BOX_RES_ID_BOX_OFFSET` 勘误与 `ground.rs` 顶部注释。
    let thing = hx2_world::Thing::ground_box(
        ThingId(chest_id),
        map_id,
        hx2_proto::types::POINTS::new(tile_x, tile_y),
        res_id_box,
        BOX_RES_ID_STAR,
        // 这里**故意不填**「盒内物品列表」（`None` = 件数 0）。
        // 2026-11-24 实测：件数填 1 之后客户端收到的盒子再也点不动（右键根本不发
        // 0x103B，服务端日志里一条都没有）。盒内内容改走网络通道（`open_drop_chest`
        // 的 subtype 2 + 物品私有上下文）。
        None,
        false,
    );
    match world_state.world.enter(thing) {
        Ok(outcome) => {
            // 自己也要收一份（me 是发给自己的公共现场包）；announce 只发给周围。
            let _ = send_via(writer, &outcome.me);
            for broadcast in &outcome.announce {
                let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                state.registry.send_many(&recipients, &broadcast.packet);
            }
        }
        Err(error) => {
            println!("[{peer}]   掉落箱进世界失败 {error:?}");
            return None;
        }
    }
    world_state.items.drop_chests.insert(
        chest_id,
        DropChest {
            owner_actor_id,
            map_id,
            items: resolved,
            dropped_at: std::time::Instant::now()},
    );
    Some(chest_id)
}


/// 右键把物品丢到地上（上行 0x1044）。
///
/// body 16 字节 = `[8 字节物品 uid][u16 x][u16 y][u32 容器号]`，比参考源码的
/// `CS_THROWGOODS_CONTEXT`（20 字节）少了 `nPos`，所以格位只能拿 uid 在账本里反查。
///
/// 落地物是 **CBox 地面盒**（version.1 的 class 6，见 `hx2-world/src/thing.rs`），
/// 不是物品实体；盒子里装的就是这件物品自己的 uid —— 客户端建盒子时按它去
/// 自己的物品表找对象（`sub_1000BC50` 的 `[CThingFactory + 44](19, &uid, 8)`），
/// 找不到就让工厂返回 0、盒子建不出来。
///
/// 顺序上**先让盒子上线、再清背包格**：客户端要先有物品对象才能建盒子，
/// 先清格会让对象在盒子到达之前就被释放。
pub(crate) fn drop_goods_to_ground(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if body.len() < 16 {
        println!(
            "[{peer}]   丢弃物品长度异常：期望 16 实际 {} body={:02X?}",
            body.len(),
            body
        );
        return Ok(());
    }
    let uid_low = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let tile_x = u16::from_le_bytes([body[8], body[9]]) as i16;
    let tile_y = u16::from_le_bytes([body[10], body[11]]) as i16;
    let requested_container = u32::from_le_bytes([body[12], body[13], body[14], body[15]]);

    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let Some((container, place, goods)) = book.find(uid_low as i64) else {
        println!(
            "[{peer}]   丢弃物品：uid=0x{uid_low:08X} 不在账本里，忽略"
        );
        return Ok(());
    };
    if container != CONTAINER_INVENTORY && container != CONTAINER_EQUIPMENT {
        println!(
            "[{peer}]   丢弃物品：容器 {container} 不支持丢弃（只有装备栏/背包可丢）"
        );
        return Ok(());
    }
    if requested_container != 0 && requested_container != container {
        println!(
            "[{peer}]   丢弃物品：上行容器号 {requested_container} 与账本 {container} 不符，按账本处理"
        );
    }

    // 距离校验：从世界里的玩家实体取当前坐标，不读库（库里是上次存盘的位置）。
    let Some((player_x, player_y)) = world_state
        .world
        .all_things()
        .find(|thing| thing.id == ThingId(i64::from(actor_id)))
        .map(|thing| (thing.tile.x, thing.tile.y))
    else {
        println!("[{peer}]   丢弃物品：角色不在世界里，忽略");
        return Ok(());
    };
    // 落点收敛：客户端可能把物品丢到屏幕另一头。按用户 2026-11-27 的要求，
    // 超过 3 格不拒绝，而是沿「玩家 → 目标」方向把落点拉回到 3 格处，
    // 再在那附近找一个没被占的格子，保证物品真的落地（否则玩家以为丢出去了）。
    let mut drop_x = tile_x;
    let mut drop_y = tile_y;
    let span = (tile_x - player_x).abs().max((tile_y - player_y).abs());
    if span > DROP_MAX_DISTANCE {
        let delta_x = i32::from(tile_x) - i32::from(player_x);
        let delta_y = i32::from(tile_y) - i32::from(player_y);
        let ratio = f32::from(DROP_MAX_DISTANCE) / f32::from(span);
        drop_x = (i32::from(player_x) + (delta_x as f32 * ratio).round() as i32) as i16;
        drop_y = (i32::from(player_y) + (delta_y as f32 * ratio).round() as i32) as i16;
        println!(
            "[{peer}]   丢弃物品：{span} 格超过 {DROP_MAX_DISTANCE} 格上限，落点收回到 ({drop_x},{drop_y})"
        );
    }
    let (drop_x, drop_y) = find_free_ground_tile(world_state, player_x, player_y, drop_x, drop_y);

    let map_id = current_map_id(state, actor_id);
    let goods_id = goods.goods_id;
    let number = goods.number;
    let uid_high = goods_uid_high(map_id);
    // 绑定物品（客户端「已绑定」字样 = lFlag bit1）丢弃不掉地上，直接销毁。
    // 用户 2026-11-26 要求：客户端弹「该物品不能丢弃, 要销毁吗?」，点「是」就凭空消失。
    // 客户端判据在 `WndMgr!sub_1005A210`（bit3=1 且 bit1=0 且 bit0=0），这里只认 bit1。
    if goods.equip.as_ref().is_some_and(|equip| equip.is_bound_display()) {
        book.take(container, place);
        persist_goods_book(&state.database, actor_id, &book);
        let book = load_goods_book(&state.database, &state.config.goods, actor_id);
        send_slots_after_drag(&state.config, peer, &book, uid_high, container, &[place], writer)?;
        println!("[{peer}]   丢弃绑定物品 → 物品{goods_id}x{number} 直接销毁（不掉地上）");
        return Ok(());
    }


    // 落地物 = class 6 的 CBox，建盒 + 进世界 + 记账都交给 spawn_drop_chest
    // （GM 指令 `drop` 也走同一条路，见 gm_handler）。
    let Some(chest_id) = spawn_drop_chest(
        state,
        world_state,
        peer,
        actor_id,
        vec![DropItem {
            goods_id,
            number,
            uid_low,
            uid_high,
            equip: goods.equip.clone()}],
        drop_x,
        drop_y,
        writer,
    ) else {
        println!("[{peer}]   丢弃物品：掉落箱进世界失败，物品留在背包");
        return Ok(());
    };
    // 箱子已经上线，现在才清背包格 —— 反过来会让箱子指向一件已经不存在的物品。
    book.take(container, place);
    persist_goods_book(&state.database, actor_id, &book);
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    send_slots_after_drag(&state.config, peer, &book, uid_high, container, &[place], writer)?;
    println!(
        "[{peer}]   丢弃物品 → 物品{goods_id}x{number} 从容器{container}格{place} 落到掉落箱 #{chest_id:08X}（({drop_x},{drop_y})）"
    );
    Ok(())
}

