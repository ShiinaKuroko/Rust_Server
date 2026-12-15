use super::*;

pub(crate) fn pick_up_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    chest_id: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let Some(chest) = world_state.items.drop_chests.remove(&chest_id) else {
        return Ok(());
    };

    let uid_high = goods_uid_high(current_map_id(state, actor_id));
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    // 逐格往背包里放：可叠加的一格放 `pile_max` 件，装备这类一格 1 件。
    // 背包满了放不下的格留在盒子里，箱子不销毁 —— 不能让东西凭空蒸发
    // （用户 2026-11-27：`超过上限之后，剩余的不会留在盒子里，而是直接消失了`）。
    let mut remaining: Vec<DropItem> = Vec::new();
    let mut placed_all: Vec<(i32, i64)> = Vec::new();
    let mut taken_summary: Vec<String> = Vec::new();
    for item in &chest.items {
        match book.add_counted(
            CONTAINER_INVENTORY,
            item.goods_id,
            item.number,
            &state.config.goods,
        ) {
            Ok((placed, left)) => {
                // 装备的个体数据（词条 / 精炼 / 宝石 / 卡片都在 `effect_buf` 里）不走 add：
                // `add` 只按 `goods_id` 造一件白板，所以捡回来之后把丢掉那一刻抄下来的
                // 73 字节贴回新物品上。不贴的话用户会看到「丢一次、捡回来词条没了」。
                if let Some(equip) = item.equip.clone() {
                    if let Some((place, _)) = placed.first() {
                        if let Some(goods) = book
                            .container_mut(CONTAINER_INVENTORY)
                            .and_then(|container| container.get_mut(*place))
                        {
                            goods.equip = Some(equip);
                        }
                    }
                }
                placed_all.extend(placed);
                if left > 0 {
                    let mut rest = item.clone();
                    rest.number = left;
                    // 个体数据只有一份（`OssEquip` 摘录的是丢掉那一刻的状态），跟着第一件走了。
                    rest.equip = None;
                    remaining.push(rest);
                }
                taken_summary.push(format!("物品{}x{}", item.goods_id, item.number - left));
            }
            Err(error) => {
                // 这一格完全放不下：原样留在盒子里。
                println!(
                    "[{peer}]   拾取：物品{} 放不进背包（{error:?}），留在箱子",
                    item.goods_id
                );
                remaining.push(item.clone());
            }
        }
    }
    if placed_all.is_empty() {
        // 一件都没放进去：箱子原样放回去。
        world_state.items.drop_chests.insert(chest_id, chest);
        println!("[{peer}]   拾取失败：背包放不下，箱子 #{chest_id:08X} 留着");
        return Ok(());
    }
    persist_goods_book(&state.database, actor_id, &book);
    // 落库后重载：add 分出来的是临时 uid，客户端要的是稳定 uid。
    let book = load_goods_book(&state.database, &state.config.goods, actor_id);
    for (place, _uid) in &placed_all {
        send_slots_after_drag(
            &state.config,
            peer,
            &book,
            uid_high,
            CONTAINER_INVENTORY,
            &[*place],
            writer,
        )?;
    }
    if !remaining.is_empty() {
        // 拿走一部分，剩下的（数量或整格）留在盒子里继续能捡。
        let mut rest = chest.clone();
        rest.items = remaining;
        rest.dropped_at = std::time::Instant::now();
        let left_summary: Vec<String> = rest
            .items
            .iter()
            .map(|item| format!("物品{}x{}", item.goods_id, item.number))
            .collect();
        let left_container_id = rest.items.last().map(|item| item.uid_low);
        world_state.items.drop_chests.insert(chest_id, rest.clone());
        // 客户端那个 4×6 窗口还是旧内容，得重推一遍容器，否则捡走的那几格还显示着。
        if let Some(container_id) = left_container_id {
            send_drop_chest_container(peer, container_id, &rest, writer)?;
        }
        println!(
            "[{peer}]   拾取 → 从箱子 #{chest_id:08X} 拿走 {}，还剩 {}",
            taken_summary.join(" "),
            left_summary.join(" ")
        );
        return Ok(());
    }
    // 全部拿完 → 从世界里删掉箱子。`leave` 的广播只发给邻居（detach 之后自己不在
    // 九宫格里），所以自己这一份要单独发，否则点完箱子屏幕上还留着影子。
    let mut destroy = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN];
    let len = hx2_proto::wire::encode_thing_destroy(chest_id, &mut destroy)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "销毁包编码失败"))?;
    destroy.truncate(len);
    send_via(writer, &destroy)?;
    match world_state.world.leave(ThingId(chest_id)) {
        Ok(broadcasts) => {
            for broadcast in broadcasts {
                let recipients: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                state.registry.send_many(&recipients, &broadcast.packet);
            }
        }
        Err(error) => println!("[{peer}]   拾取：箱子 {chest_id:08X} 移出世界失败 {error:?}")}
    println!(
        "[{peer}]   拾取 → 箱子 #{chest_id:08X} 清空，拿走 {}，落位 {placed_all:?}",
        taken_summary.join(" ")
    );
    Ok(())
}

/// 走到掉落物旁边（切比雪夫距离 ≤ 1）就把它捡走。
///
/// 客户端对场景里的怪物/NPC 右键不发任何上行包，所以拾取没法挂在「点击」上，
/// 只能由服务端在移动到达时判断。一次移动可能跨过好几个箱子，全部拾取。
#[allow(dead_code)]
pub(crate) fn pick_up_nearby_drop_chests(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    tile: hx2_proto::types::POINTS,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let map_id = current_map_id(state, actor_id);
    // 先只挑出「同一张图、离得够近」的箱子 id，避免在锁里动世界状态。
    let nearby: Vec<i64> = {
        let chests = &world_state.items.drop_chests;
        chests
            .iter()
            .filter(|(_, chest)| chest.map_id == map_id)
            .filter(|(id, _)| {
                world_state
                    .world
                    .all_things()
                    .find(|thing| thing.id == ThingId(**id))
                    .map(|thing| {
                        (thing.tile.x - tile.x).abs().max((thing.tile.y - tile.y).abs()) <= 1
                    })
                    .unwrap_or(false)
            })
            .map(|(id, _)| *id)
            .collect()
    };
    for chest_id in nearby {
        pick_up_drop_chest(state, world_state, peer, actor_id, chest_id, writer)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chest(box_id: i64, goods_id: i32, uid_low: u32) -> (i64, DropChest) {
        (
            box_id,
            DropChest::single(1, 8, goods_id, 1, uid_low, 0x0008_0004, None),
        )
    }

    /// 客户端拿盒内物品的 uid 当容器号来查内容，必须能按这个 uid 找回盒子。
    #[test]
    fn match_drop_chest_finds_the_chest_holding_that_item() {
        let chests: std::collections::HashMap<i64, DropChest> =
            [chest(0x0600_0001, 2000, 0xDA10_4779), chest(0x0600_0002, 1856, 0x5D4D_7408)]
                .into_iter()
                .collect();

        let (box_id, found) = match_drop_chest(&chests, 0xDA10_4779).expect("盒子 1 必须命中");
        assert_eq!(box_id, 0x0600_0001, "拾取时要靠这个 id 把盒子从世界里摘掉");
        assert_eq!(found.items[0].goods_id, 2000);
        let (box_id, other) = match_drop_chest(&chests, 0x5D4D_7408).expect("盒子 2 必须命中");
        assert_eq!(box_id, 0x0600_0002);
        assert_eq!(other.items[0].goods_id, 1856);
    }

    /// 不是盒子物品的容器号（背包 1、仓库 2、随便一个数）不能被误判成盒子。
    #[test]
    fn match_drop_chest_ignores_non_box_container_ids() {
        let chests: std::collections::HashMap<i64, DropChest> =
            [chest(0x0600_0001, 2000, 0xDA10_4779)].into_iter().collect();

        assert!(match_drop_chest(&chests, 1).is_none());
        assert!(match_drop_chest(&chests, 2).is_none());
        assert!(match_drop_chest(&chests, 0x1234_5678).is_none());
    }
}

