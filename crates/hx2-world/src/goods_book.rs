//! 一个角色的物品账本：装备栏 + 包裹栏 + 仓库，以及它们的增删改。
//!
//! 这一层是「配置表 → 运行期物品 → 容器 → 存档」的中枢：
//!   - 从 `hx2-config` 的 `GoodsTable` 拿模板（名字、叠放上限、大类）；
//!   - 每个格位放一个 `Goods` 实例；
//!   - 与存档契约 `SGoodsGet_GetSet` 互转；
//!   - 增删改全部走 `Container`，所以「往满容器里塞」「拆一半」「换格位」
//!     这些边界只有一处实现。
//!
//! 为什么不在这里碰 `Database`：持久化属于 `hx2-db`，本层只认
//! `&[SGoodsGet_GetSet]`。这样 world 层不需要知道 SQL，也不会出现
//! 「world 改一行、db 改一行」的分叉。

use std::collections::BTreeMap;

use hx2_config::goods::GoodsTable;

use crate::container::{Container, ContainerError, CONTAINER_KIND_EQUIP, CONTAINER_KIND_PACKET};
use crate::goods::{Goods, GoodsUidAllocator};

/// 一个角色的全部物品容器编号，顺序即下发/存档顺序。
///
/// 1 装备栏 16 格 / 2 包裹栏 36 格 / 3..7 仓库 5 页各 10 格，
/// 容量见 `Container::default_capacity`。
pub const BOOK_CONTAINER_IDS: [u32; 7] = [1, 2, 3, 4, 5, 6, 7];
/// 装备栏容器编号。
pub const BOOK_EQUIP_CONTAINER: u32 = 1;
/// 包裹栏容器编号。
pub const BOOK_PACKET_CONTAINER: u32 = 2;
/// 仓库容器编号。
pub const BOOK_WAREHOUSE_CONTAINER: u32 = 3;

/// 一次拖动的实际语义。
///
/// 下发只看账本最终状态，不看这里；这个返回值用来写日志、回答调试接口。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragKind {
    /// 整堆搬到空格
    Move,
    /// 拆出一部分放到空格
    Split { count: i32 },
    /// 并进另一堆（count 是实际并进去的数量，可能小于请求值）
    Merge { count: i32 },
    /// 与另一格对调
    Swap,
}

/// 一个角色的物品账本。
#[derive(Debug, Clone)]
pub struct GoodsBook {
    /// 角色存档 id。
    pub actor_id: i32,
    pub(crate) containers: BTreeMap<u32, Container>,
    pub(crate) allocator: GoodsUidAllocator,
}


impl GoodsBook {
    /// 空账本，三个标准容器按客户端容量建好。
    pub fn new(actor_id: i32) -> Self {
        let mut containers = BTreeMap::new();
        for id in BOOK_CONTAINER_IDS {
            let kind = if id == BOOK_EQUIP_CONTAINER {
                CONTAINER_KIND_EQUIP
            } else {
                CONTAINER_KIND_PACKET
            };
            containers.insert(id, Container::new(id, kind, Container::default_capacity(id)));
        }
        Self {
            actor_id,
            containers,
            allocator: GoodsUidAllocator::default(),
        }
    }

    /// 从存档行还原。
    ///
    /// 认不出的 `goods_id`（配置表里没有）**照样保留**：玩家的东西不能因为策划
    /// 删了一行配置就蒸发，`Goods::from_db` 会给出「不叠放」的兜底。
    ///
    /// 超出格位的行（客户端容量改小后的老档）直接跳过：那一格客户端根本画不出来，
    /// 硬塞进去只会在下发时被丢掉。

    pub fn container(&self, id: u32) -> Option<&Container> {
        self.containers.get(&id)
    }

    pub fn container_mut(&mut self, id: u32) -> Option<&mut Container> {
        self.containers.get_mut(&id)
    }

    pub fn container_ids(&self) -> Vec<u32> {
        self.containers.keys().copied().collect()
    }

    /// 按 uid 跨容器找。
    pub fn find(&self, uid: i64) -> Option<(u32, i32, &Goods)> {
        for (id, container) in &self.containers {
            if let Some(place) = container.find_uid(uid) {
                if let Some(goods) = container.get(place) {
                    return Some((*id, place, goods));
                }
            }
        }
        None
    }

    /// 往容器里放 `count` 个 `goods_id`：先补进已有同类堆，剩下的占新格。
    ///
    /// 返回实际落位的 `(格位, uid)`；一件都没放下时返回 `Full`。
    /// 中途放不下时**保留已放下的部分**并返回已落位列表 —— 调用方要「全放或全不放」
    /// 就先自己算容量，再调本函数。
    pub fn add(
        &mut self,
        container_id: u32,
        goods_id: i32,
        count: i32,
        table: &GoodsTable,
    ) -> Result<Vec<(i32, i64)>, ContainerError> {
        self.add_counted(container_id, goods_id, count, table)
            .map(|(placed, _left)| placed)
    }

    /// 和 Self::add 一样，但把「没放下的数量」也返回出来。
    ///
    /// 捡掉落盒要用它：盒子里的东西是全部倒进背包的，背包放不下时必须知道还剩几件，
    /// 好把剩下的塞回盒子里，而不是让 add 悄悄截断、东西凭空蒸发。
    pub fn add_counted(
        &mut self,
        container_id: u32,
        goods_id: i32,
        count: i32,
        table: &GoodsTable,
    ) -> Result<(Vec<(i32, i64)>, i32), ContainerError> {
        if count <= 0 {
            return Err(ContainerError::BadCount {
                have: 0,
                want: count,
            });
        }
        let Some(prop) = table.get(goods_id) else {
            return Err(ContainerError::NoSuchGoods {
                container: container_id,
                uid: goods_id as i64,
            });
        };
        let pile_max = prop.pile_max.max(1);
        let Some(container) = self.containers.get_mut(&container_id) else {
            return Err(ContainerError::OutOfRange {
                container: container_id,
                location: -1,
                capacity: 0,
            });
        };

        let mut placed = Vec::new();
        let mut left = count;

        // 第一轮：补进已有同类堆（同 goods_id、可叠、未满、绑定状态一致）。
        let mut piles: Vec<(i32, i32)> = Vec::new();
        for (place, goods) in container.iter() {
            if goods.goods_id == goods_id && goods.can_pile() && goods.number < pile_max {
                piles.push((place, goods.number));
            }
        }
        for (place, existing) in piles {
            if left == 0 {
                break;
            }
            let room = (pile_max - existing).min(left);
            if room <= 0 {
                continue;
            }
            if let Some(slot) = container.get_mut(place) {
                slot.number += room;
                let uid = slot.uid;
                left -= room;
                placed.push((place, uid));
            }
        }

        // 第二轮：占空格，每格最多 pile_max 个。
        while left > 0 {
            let Some(place) = container.find_empty() else {
                break;
            };
            let take = left.min(pile_max);
            let uid = self.allocator.allocate();
            let goods = Goods::from_prop(uid, prop, take);
            if container.add(goods, place, false).is_err() {
                break;
            }
            left -= take;
            placed.push((place, uid));
        }

        if placed.is_empty() {
            return Err(ContainerError::Full {
                container: container_id,
            });
        }
        Ok((placed, left))
    }

    /// 按 uid 整堆拿走。
    pub fn remove(&mut self, uid: i64) -> Option<Goods> {
        for container in self.containers.values_mut() {
            if let Some((_, goods)) = container.take_uid(uid) {
                return Some(goods);
            }
        }
        None
    }

    /// 拿走某格的物品。
    pub fn take(&mut self, container_id: u32, place: i32) -> Option<Goods> {
        self.containers.get_mut(&container_id)?.remove(place)
    }


    pub fn goods_count(&self) -> usize {
        self.containers.values().map(Container::goods_count).sum()
    }

    /// 某个 `goods_id` 的总数量（跨容器）。
    pub fn total_number(&self, goods_id: i32) -> i32 {
        self.containers
            .values()
            .map(|container| container.total_number(goods_id))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::WAREHOUSE_PAGE_SLOT_COUNT;
    use hx2_proto::contracts_db::SGoodsGet_GetSet;
    use hx2_config::goods::GoodsProp;
    use hx2_proto::goods::{CLIENT_GOODS_CLASS_EQUIPMENT, CLIENT_GOODS_CLASS_MEDICAMENT};

    /// 只有两条物品的迷你表：2000 可叠 99 个、1900 装备不可叠。
    fn table() -> GoodsTable {
        let mut table = GoodsTable::default();
        table.insert(GoodsProp {
            goods_id: 2000,
            name: "续命丹".to_string(),
            class: CLIENT_GOODS_CLASS_MEDICAMENT,
            pile_max: 99,
            ..Default::default()
        });
        table.insert(GoodsProp {
            goods_id: 1900,
            name: "皮褂".to_string(),
            class: CLIENT_GOODS_CLASS_EQUIPMENT,
            pile_max: 1,
            ..Default::default()
        });
        table
    }

    #[test]
    fn new_book_uses_the_client_container_sizes() {
        let book = GoodsBook::new(1);
        assert_eq!(book.container(1).unwrap().capacity(), 16, "装备栏 16 格");
        assert_eq!(book.container(2).unwrap().capacity(), 36, "背包 36 格");
        assert_eq!(
            book.container(3).unwrap().capacity(),
            WAREHOUSE_PAGE_SLOT_COUNT,
            "仓库第 1 页 36 格"
        );
        assert_eq!(
            book.container(7).unwrap().capacity(),
            WAREHOUSE_PAGE_SLOT_COUNT,
            "仓库第 5 页 36 格"
        );
        assert_eq!(book.goods_count(), 0);
    }

    #[test]
    fn add_piles_into_the_existing_stack_first() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 10, &table).unwrap();
        book.add(2, 2000, 20, &table).unwrap();
        assert_eq!(book.container(2).unwrap().goods_count(), 1, "同种物品只占一格");
        assert_eq!(book.total_number(2000), 30);
    }

    #[test]
    fn add_opens_new_slots_after_the_pile_is_full() {
        let table = table();
        let mut book = GoodsBook::new(1);
        // pile_max = 99，塞 200 个 → 99 + 99 + 2 三格
        let placed = book.add(2, 2000, 200, &table).unwrap();
        assert_eq!(placed.len(), 3);
        assert_eq!(book.container(2).unwrap().goods_count(), 3);
        assert_eq!(book.total_number(2000), 200);
    }

    #[test]
    fn add_refuses_unknown_goods_and_non_positive_counts() {
        let table = table();
        let mut book = GoodsBook::new(1);
        assert!(matches!(
            book.add(2, 9999, 1, &table),
            Err(ContainerError::NoSuchGoods { .. })
        ));
        assert!(matches!(
            book.add(2, 2000, 0, &table),
            Err(ContainerError::BadCount { .. })
        ));
    }

    #[test]
    fn records_round_trip_through_a_new_book() {
        let table = table();
        let mut book = GoodsBook::new(7);
        book.add(1, 1900, 1, &table).unwrap();
        book.add(2, 2000, 120, &table).unwrap(); // 99 + 21 两格
        let rows = book.to_records();
        assert_eq!(rows.len(), 3);

        let restored = GoodsBook::from_records(7, &rows, &table);
        assert_eq!(restored.goods_count(), 3);
        assert_eq!(restored.total_number(2000), 120);
        assert_eq!(restored.total_number(1900), 1);
        // 还原**不合并**：存档里两行同 goods_id 的，读回来还是两格。
        assert_eq!(restored.container(2).unwrap().goods_count(), 2);
    }

    #[test]
    fn split_moves_part_and_keeps_the_rest() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 50, &table).unwrap();
        let from = book.container(2).unwrap().iter().next().unwrap().0;

        let uid = book.split(2, from, 20, 2, 5).unwrap();
        assert!(uid > 0, "新物品要拿到独立 uid");
        assert_eq!(book.container(2).unwrap().get(from).unwrap().number, 30);
        assert_eq!(book.container(2).unwrap().get(5).unwrap().number, 20);
    }

    #[test]
    fn split_into_an_occupied_slot_leaves_the_source_untouched() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 50, &table).unwrap();
        let from = book.container(2).unwrap().iter().next().unwrap().0;
        book.add(3, 2000, 36 * 99, &table).unwrap();
        let occupied = book.container(3).unwrap().iter().next().unwrap().0;

        assert!(matches!(
            book.split(2, from, 10, 3, occupied),
            Err(ContainerError::Occupied { .. })
        ));
        assert_eq!(
            book.container(2).unwrap().get(from).unwrap().number,
            50,
            "目标格被占时源物品一件都不能少"
        );
    }

    #[test]
    fn move_to_carries_the_whole_stack() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 30, &table).unwrap();
        let from = book.container(2).unwrap().iter().next().unwrap().0;

        let to = book.move_to(2, from, 1, 3).unwrap();
        assert_eq!(to, 3);
        assert!(book.container(2).unwrap().get(from).is_none());
        assert_eq!(book.container(1).unwrap().get(3).unwrap().number, 30);
    }

    #[test]
    fn remove_by_uid_reaches_across_containers() {
        let table = table();
        let mut book = GoodsBook::new(1);
        let placed = book.add(3, 2000, 10, &table).unwrap();
        let uid = placed[0].1;

        let goods = book.remove(uid).expect("应该能在容器 3 里按 uid 找到");
        assert_eq!(goods.number, 10);
        assert_eq!(book.goods_count(), 0);
    }

    #[test]
    fn unknown_goods_id_survives_a_round_trip() {
        // 存档里有一行配置表已删掉的物品：读进来不能丢，写回去还得在。
        let mut row = SGoodsGet_GetSet::default();
        row.lGoodsID = 88888;
        row.lContainerID = 2;
        row.lPlace = 4;
        row.lNum = 3;

        let table = table(); // 表里没有 88888
        let book = GoodsBook::from_records(1, &[row], &table);
        assert_eq!(book.goods_count(), 1);

        let rows = book.to_records();
        assert_eq!(rows.len(), 1);
        let goods_id = rows[0].lGoodsID;
        let number = rows[0].lNum;
        assert_eq!(goods_id, 88888);
        assert_eq!(number, 3);
    }

    #[test]
    fn out_of_range_slot_in_a_saved_row_is_dropped() {
        // 客户端容量从 40 改成 16 之后，老档里可能有第 20 格。
        let mut row = SGoodsGet_GetSet::default();
        row.lGoodsID = 1900;
        row.lContainerID = 1;
        row.lPlace = 20;
        row.lNum = 1;

        let book = GoodsBook::from_records(1, &[row], &table());
        assert_eq!(book.goods_count(), 0, "画不出来的格位不该占内存");
    }

    #[test]
    fn drag_into_a_free_slot_moves_the_whole_pile() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 30, &table).unwrap();
        let from = book.container(2).unwrap().iter().next().unwrap().0;

        assert_eq!(book.drag(2, from, 2, 9, 30).unwrap(), DragKind::Move);
        assert!(book.container(2).unwrap().get(from).is_none(), "源格要空");
        assert_eq!(book.container(2).unwrap().get(9).unwrap().number, 30);
    }

    #[test]
    fn drag_part_of_a_pile_splits_it() {
        let table = table();
        let mut book = GoodsBook::new(1);
        book.add(2, 2000, 50, &table).unwrap();
        let from = book.container(2).unwrap().iter().next().unwrap().0;

        assert_eq!(
            book.drag(2, from, 2, 8, 20).unwrap(),
            DragKind::Split { count: 20 }
        );
        assert_eq!(book.container(2).unwrap().get(from).unwrap().number, 30);
        assert_eq!(book.container(2).unwrap().get(8).unwrap().number, 20);
    }

    #[test]
    fn drag_onto_a_same_kind_pile_merges_up_to_pile_max() {
        let table = table();
        let mut book = GoodsBook::new(1);
        let prop = table.get(2000).unwrap();
        book.container_mut(2)
            .unwrap()
            .add(Goods::from_prop(1, prop, 95), 0, false)
            .unwrap();
        book.container_mut(2)
            .unwrap()
            .add(Goods::from_prop(2, prop, 10), 1, false)
            .unwrap();

        // 目标堆 95/99 只剩 4 个位置，拖 10 个过去只能进 4 个，其余留在源格。
        assert_eq!(
            book.drag(2, 1, 2, 0, 10).unwrap(),
            DragKind::Merge { count: 4 }
        );
        assert_eq!(book.container(2).unwrap().get(0).unwrap().number, 99);
        assert_eq!(book.container(2).unwrap().get(1).unwrap().number, 6);
    }

    #[test]
    fn drag_onto_a_different_item_swaps_them() {
        let table = table();
        let mut book = GoodsBook::new(1);
        let equip = table.get(1900).unwrap();
        book.container_mut(1)
            .unwrap()
            .add(Goods::from_prop(3, equip, 1), 0, false)
            .unwrap();
        book.add(2, 2000, 5, &table).unwrap();

        // 装备和药不能叠，拖上去就是两格对调。
        assert_eq!(book.drag(1, 0, 2, 0, 1).unwrap(), DragKind::Swap);
        assert_eq!(book.container(1).unwrap().get(0).unwrap().goods_id, 2000);
        assert_eq!(book.container(2).unwrap().get(0).unwrap().goods_id, 1900);
    }

    #[test]
    fn drag_part_of_a_pile_onto_an_occupied_slot_is_rejected() {
        let table = table();
        let mut book = GoodsBook::new(1);
        let equip = table.get(1900).unwrap();
        book.container_mut(1)
            .unwrap()
            .add(Goods::from_prop(3, equip, 1), 0, false)
            .unwrap();
        book.add(2, 2000, 5, &table).unwrap();

        // 拆一半再对调没有语义，整堆换才有。
        assert!(book.drag(2, 0, 1, 0, 2).is_err());
        assert_eq!(book.container(1).unwrap().get(0).unwrap().goods_id, 1900);
    }
}

