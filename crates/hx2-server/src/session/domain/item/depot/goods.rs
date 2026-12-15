use super::*;

pub(crate) fn deposit_goods_to_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    bag_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let depot_first = DEPOT_CONTAINER_ID_BASE;
    let depot_last = depot_first + DEPOT_MAX_LEVEL;
    let target = (depot_first..depot_last).find_map(|container_id| {
        book.container(container_id)
            .and_then(|container| container.find_empty())
            .map(|place| (container_id, place))
    });
    let Some((depot_container, depot_place)) = target else {
        println!(
            "[{peer}]   右键存入 → 仓库 {depot_first}..{depot_last} 全满，物品{} 留在背包",
            goods.goods_id
        );
        crate::session::domain::notice::push_notice(writer, actor_id, "仓库已满")?;
        return Ok(());
    };
    if let Err(error) = book.drag(
        CONTAINER_INVENTORY,
        bag_place,
        depot_container,
        depot_place,
        goods.number,
    ) {
        println!(
            "[{peer}]   右键存入失败 → 物品{} 背包{bag_place} → 仓库{depot_container}:{depot_place}: {error:?}",
            goods.goods_id
        );
        return Ok(());
    }
    persist_goods_book(&state.database, actor_id, book);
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
        depot_container,
        &[depot_place],
        writer,
    )?;
    println!(
        "[{peer}]   右键存入 → 物品{} 背包{bag_place} → 仓库{depot_container}:{depot_place}",
        goods.goods_id
    );
    Ok(())
}

pub(crate) fn take_goods_from_depot(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    book: &mut hx2_world::GoodsBook,
    depot_container: u32,
    depot_place: i32,
    goods: &hx2_world::Goods,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(bag_place) = book
        .container(CONTAINER_INVENTORY)
        .and_then(|container| container.find_empty())
    else {
        println!(
            "[{peer}]   右键取出 → 背包已满，物品{} 留在仓库",
            goods.goods_id
        );
        crate::session::domain::notice::push_notice(writer, actor_id, "背包已满")?;
        return Ok(());
    };
    if let Err(error) = book.drag(
        depot_container,
        depot_place,
        CONTAINER_INVENTORY,
        bag_place,
        goods.number,
    ) {
        println!(
            "[{peer}]   右键取出失败 → 物品{} 仓库{depot_container}:{depot_place} → 背包{bag_place}: {error:?}",
            goods.goods_id
        );
        return Ok(());
    }
    persist_goods_book(&state.database, actor_id, book);
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        depot_container,
        &[depot_place],
        writer,
    )?;
    send_slots_after_drag(
        &state.config,
        peer,
        &book,
        uid_high,
        CONTAINER_INVENTORY,
        &[bag_place],
        writer,
    )?;
    println!(
        "[{peer}]   右键取出 → 物品{} 仓库{depot_container}:{depot_place} → 背包{bag_place}",
        goods.goods_id
    );
    Ok(())
}



