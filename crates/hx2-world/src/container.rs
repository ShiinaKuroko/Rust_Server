//! 服务端容器：包裹、装备栏、仓库、交易栏。
//!
//! 格数由客户端定，不能按 C 侧宏猜：装备栏 16 格（`ThingClient!0x1001D3A6` 的
//! `mov [ebp-0x38], 0x10`）、背包 36 格（`0x1001E90B` 的 `mov [ebp-0x20], 0x24`），
//! 是两个独立容器（1 和 2），不是一个大容器的前后两段。
//!
//! 存档里的 container_id 已落库，不能改：1 装备栏 / 2 包裹 / 3 房屋储藏 / 4、5 各两个背包。

use crate::goods::Goods;

/// 包裹栏
pub const CONTAINER_KIND_PACKET: u8 = 0;
/// 装备栏
pub const CONTAINER_KIND_EQUIP: u8 = 1;
/// 士气装备栏
pub const CONTAINER_KIND_BATTLE_EQUIP: u8 = 2;
/// 仓库
pub const CONTAINER_KIND_WAREHOUSE: u8 = 3;
/// 交易栏
pub const CONTAINER_KIND_TRADE: u8 = 4;
/// 其它（地面、掉落暂存等）
pub const CONTAINER_KIND_OTHER: u8 = 5;
/// 放背包的容器
pub const CONTAINER_KIND_BAGS: u8 = 6;
pub const CONTAINER_KIND_MAX: u8 = 7;

/// 单个容器的格数上限。DHardGlobal.h:136 注释：每个容器最大值为 40。
///
/// 这是**协议/存档**的上限，不是实际容量 —— 实际容量看下面几个按容器号的常量。
pub const CONTAINER_MAX_SIZE: u32 = 40;
/// 容器 1（装备栏）格数。客户端 `ThingClient.dll!0x1001D3A6` 建 16 格。
pub const EQUIP_SLOT_COUNT: u32 = 16;
/// 容器 2（包裹栏/背包）格数。客户端 `ThingClient.dll!0x1001E90B` 建 36 格。
pub const PACKET_SLOT_COUNT: u32 = 36;
/// 仓库单页格数。version.1 的仓库是 5 个页面容器（id 3..7）。
///
/// **36 是用户 2026-12-03 在游戏里实看的格子数**：仓库面板一页铺 6x6，原来按
/// 参考图「6x5」估成 10 格，导致「一页只有 10 格能放」。客户端容器控件完全按服务端
/// 下发的 capacity 铺格子（`TradeClient!sub_1000A6B0` 把 (id, capacity) 原样交给
/// 容器对象），所以这里给 36 客户端就画 36 格。
pub const WAREHOUSE_PAGE_SLOT_COUNT: u32 = 36;
/// 一个背包的格数（BAGS_SIZE_MAX = 20，090326 由 24 改成 20）。
pub const BAG_SLOT_COUNT: u32 = 20;

/// 容器操作失败的原因。全部带上是哪个容器、哪个格位，方便日志直接打。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainerError {
    /// 格位号越界
    OutOfRange {
        container: u32,
        location: i32,
        capacity: u32,
    },
    /// 目标格已经被别的物品占着
    Occupied {
        container: u32,
        location: i32,
        uid: i64,
    },
    /// 整个容器没空位
    Full { container: u32 },
    /// 容器里没有这个 uid
    NoSuchGoods { container: u32, uid: i64 },
    /// 格位是空的
    EmptySlot { container: u32, location: i32 },
    /// 数量不合法
    BadCount { have: i32, want: i32 },
    /// 目标格那一堆跟源格不是同一种（物品 ID / 绑定状态 / 大类不一致），不能叠加
    NotStackable {
        container: u32,
        location: i32,
    },
}

impl ContainerError {
    /// 一句话描述，日志和协议错误码都用它。
    pub fn describe(&self) -> String {
        match self {
            Self::OutOfRange {
                container,
                location,
                capacity,
            } => format!("容器 {} 没有第 {} 格（共 {} 格）", container, location, capacity),
            Self::Occupied {
                container,
                location,
                uid,
            } => format!("容器 {} 第 {} 格已被物品 {} 占用", container, location, uid),
            Self::Full { container } => format!("容器 {} 已经满了", container),
            Self::NoSuchGoods { container, uid } => {
                format!("容器 {} 里找不到物品 {}", container, uid)
            }
            Self::EmptySlot { container, location } => {
                format!("容器 {} 第 {} 格是空的", container, location)
            }
            Self::BadCount { have, want } => format!("数量不合法：有 {} 个，要 {} 个", have, want),
            Self::NotStackable {
                container,
                location,
            } => format!("容器 {} 第 {} 格那堆东西和源格不能叠加", container, location),
        }
    }
}

/// 一排格子。
#[derive(Debug, Clone)]
pub struct Container {
    /// 存档用的容器编号（见文件头的表）。
    pub id: u32,
    /// CONTAINER_KIND_*。
    pub kind: u8,
    /// 需要写回数据库。
    pub need_save: bool,
    pub(crate) slots: Vec<Option<Goods>>,
}

impl Container {
    /// 建一个容器。capacity 按 CONTAINER_MAX_SIZE 夹住，不信任调用方。
    pub fn new(id: u32, kind: u8, capacity: u32) -> Self {
        let capacity = capacity.clamp(1, CONTAINER_MAX_SIZE) as usize;
        Self {
            id,
            kind,
            need_save: true,
            slots: vec![None; capacity],
        }
    }

    pub fn capacity(&self) -> u32 {
        self.slots.len() as u32
    }

    /// 用容器编号推默认格数，省得每个调用点都自己算。
    pub fn default_capacity(id: u32) -> u32 {
        match id {
            1 => EQUIP_SLOT_COUNT,
            2 => PACKET_SLOT_COUNT,
            // version.1 的仓库是 5 个页面容器（id 3..7），每页 10 格。
            // 客户端窗口 168 的动作 400 按 `*(a3 + 4*j + 28)` 的容量建容器
            // （TradeClient!sub_10008E60），服务端下发的记录条数必须与之一致，
            // 否则客户端 CContainer 会收到超出容量的 slot。
            3..=7 => WAREHOUSE_PAGE_SLOT_COUNT,
            _ => PACKET_SLOT_COUNT,
        }
    }

    pub fn get(&self, location: i32) -> Option<&Goods> {
        self.slots.get(location as usize)?.as_ref()
    }

    pub fn get_mut(&mut self, location: i32) -> Option<&mut Goods> {
        self.slots.get_mut(location as usize)?.as_mut()
    }

    /// 按 uid 找格位号。
    pub fn find_uid(&self, uid: i64) -> Option<i32> {
        self.slots
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|goods| goods.uid == uid))
            .map(|index| index as i32)
    }

    /// 第一个空格。没有就 None。
    pub fn find_empty(&self) -> Option<i32> {
        self.slots
            .iter()
            .position(|slot| slot.is_none())
            .map(|index| index as i32)
    }

    pub fn is_full(&self) -> bool {
        self.slots.iter().all(|slot| slot.is_some())
    }

    /// 装了几件（同一件叠放算一件）。
    pub fn goods_count(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }

    /// 某个物品 ID 一共多少个（跨多个格子累加）。
    pub fn total_number(&self, goods_id: i32) -> i32 {
        self.slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter(|goods| goods.goods_id == goods_id)
            .map(|goods| goods.number)
            .sum()
    }

    /// 遍历所有非空格子，带格位号。
    pub fn iter(&self) -> impl Iterator<Item = (i32, &Goods)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.as_ref().map(|goods| (index as i32, goods)))
    }

    /// 只读的格子数组长度（协议层打包时要知道发多少格）。
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::GoodsUidAllocator;
    use hx2_config::goods::GoodsProp;
    use hx2_proto::goods::GOODS_CLASS_MEDICAMENT;

    fn potion(goods_id: i32, name: &str, number: i32) -> (GoodsProp, Goods) {
        let prop = GoodsProp {
            goods_id,
            name: name.to_string(),
            class: GOODS_CLASS_MEDICAMENT,
            sub_class: 1,
            pile_max: 99,
            ..Default::default()
        };
        let goods = Goods::from_prop(1, &prop, number);
        (prop, goods)
    }

    #[test]
    fn capacity_is_clamped_to_the_source_limit() {
        let container = Container::new(1, CONTAINER_KIND_EQUIP, 999);
        assert_eq!(container.capacity(), CONTAINER_MAX_SIZE);
        let container = Container::new(2, CONTAINER_KIND_PACKET, 0);
        assert_eq!(container.capacity(), 1, "0 格容器没有意义，至少给一格");
    }

    #[test]
    fn default_capacity_matches_the_client_container_sizes() {
        // 16 / 36 是客户端 CreateContainer 的实参，不是猜的：
        // ThingClient.dll!0x1001D3A6 写 0x10、0x1001E90B 写 0x24。
        assert_eq!(Container::default_capacity(1), 16, "装备栏 16 格");
        assert_eq!(Container::default_capacity(2), 36, "背包 36 格");
        // 仓库 5 页（容器 3..7）各 10 格，与 0x1047 下发的一致。
        for id in 3..=7 {
            assert_eq!(
                Container::default_capacity(id),
                WAREHOUSE_PAGE_SLOT_COUNT,
                "仓库页 {id}"
            );
        }
    }

    #[test]
    fn add_finds_the_first_empty_slot() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, goods) = potion(4001, "小还丹", 3);
        let slot = container.add(goods, -1, true).expect("空容器一定放得下");
        assert_eq!(slot, 0);
        assert_eq!(container.goods_count(), 1);
        assert_eq!(container.total_number(4001), 3);
    }

    #[test]
    fn same_goods_pile_into_one_slot() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, first) = potion(4001, "小还丹", 3);
        let (_, second) = potion(4001, "小还丹", 4);
        container.add(first, -1, true).expect("第一堆");
        let slot = container.add(second, -1, true).expect("第二堆应该并进去");
        assert_eq!(slot, 0);
        assert_eq!(container.goods_count(), 1);
        assert_eq!(container.total_number(4001), 7);
    }

    #[test]
    fn no_pile_puts_same_goods_into_separate_slots() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, first) = potion(4001, "小还丹", 3);
        let (_, second) = potion(4001, "小还丹", 4);
        container.add(first, -1, false).expect("第一堆");
        let slot = container.add(second, -1, false).expect("不许叠就要新格");
        assert_eq!(slot, 1);
        assert_eq!(container.goods_count(), 2);
    }

    #[test]
    fn full_container_returns_the_goods_back() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 1);
        let (_, first) = potion(4001, "小还丹", 1);
        container.add(first, -1, false).expect("第一件");
        let (_, second) = potion(4002, "另一种药", 1);
        let (returned, error) = container.add(second, -1, false).expect_err("满了要拒");
        assert_eq!(returned.goods_id, 4002, "拒收时必须把物品退回去");
        assert_eq!(error, ContainerError::Full { container: 1 });
    }

    #[test]
    fn out_of_range_location_is_rejected() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, goods) = potion(4001, "小还丹", 1);
        let (_, error) = container.add(goods, 20, false).expect_err("只有 0-19");
        assert_eq!(
            error,
            ContainerError::OutOfRange {
                container: 1,
                location: 20,
                capacity: 20
            }
        );
    }

    #[test]
    fn split_moves_part_and_leaves_the_rest() {
        let mut source = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let mut target = Container::new(2, CONTAINER_KIND_WAREHOUSE, 40);
        let (_, goods) = potion(4001, "小还丹", 10);
        source.add(goods, 0, false).expect("先放一堆");
        let mut allocator = GoodsUidAllocator::default();
        let new_uid = source
            .split_to(0, 3, &mut target, -1, &mut allocator)
            .expect("拆 3 个");
        // uid 由进程级分配器发（GoodsUidAllocator 是全局单调递增，见 goods.rs），
        // 所以这里只守「非 0 且与源物品不同」，不假设它是 1 —— 假设 1 会让测试
        // 依赖执行顺序（并行跑时别的用例已经把计数器推上去了）。
        assert!(new_uid > 0, "拆出来的那堆必须有正 uid");
        // 不能跟源物品比 uid 是否不同：测试用的 potion() 里 uid 是硬编码 1，
        // 而全局分配器第一个值也是 1，两者会撞。真正要守的是「新堆拿到的是
        // 分配器给的那个 uid」。
        assert_eq!(target.get(0).map(|g| g.uid), Some(new_uid));
        assert_eq!(source.total_number(4001), 7);
        assert_eq!(target.total_number(4001), 3);
    }

    #[test]
    fn split_rejects_whole_stack_and_empty_request() {
        let mut source = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let mut target = Container::new(2, CONTAINER_KIND_WAREHOUSE, 40);
        let (_, goods) = potion(4001, "小还丹", 10);
        source.add(goods, 0, false).expect("先放一堆");
        let mut allocator = GoodsUidAllocator::default();
        assert_eq!(
            source.split_to(0, 10, &mut target, -1, &mut allocator),
            Err(ContainerError::BadCount { have: 10, want: 10 })
        );
        assert_eq!(
            source.split_to(0, 0, &mut target, -1, &mut allocator),
            Err(ContainerError::BadCount { have: 10, want: 0 })
        );
        assert_eq!(source.total_number(4001), 10, "拒了就不能动数量");
    }

    #[test]
    fn split_into_full_container_fails_without_touching_source() {
        let mut source = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let mut target = Container::new(2, CONTAINER_KIND_WAREHOUSE, 1);
        let (_, filler) = potion(4002, "占位", 1);
        target.add(filler, 0, false).expect("占满唯一一格");
        let (_, goods) = potion(4001, "小还丹", 10);
        source.add(goods, 0, false).expect("先放一堆");
        let mut allocator = GoodsUidAllocator::default();
        assert_eq!(
            source.split_to(0, 3, &mut target, -1, &mut allocator),
            Err(ContainerError::Full { container: 2 })
        );
        assert_eq!(source.total_number(4001), 10, "目标满了不能先扣源数量");
    }

    #[test]
    fn move_to_another_container_clears_the_source_slot() {
        let mut equip = Container::new(1, CONTAINER_KIND_EQUIP, 20);
        let mut packet = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, goods) = potion(4001, "小还丹", 5);
        equip.add(goods, 3, false).expect("放进装备栏第 3 格");
        let moved = equip
            .move_to(3, &mut packet, 0)
            .expect("搬到包裹栏第 0 格");
        assert_eq!(moved, 0);
        assert!(equip.get(3).is_none(), "源格必须腾空");
        assert_eq!(packet.total_number(4001), 5);
    }

    #[test]
    fn move_to_occupied_slot_is_refused() {
        let mut source = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let mut target = Container::new(2, CONTAINER_KIND_WAREHOUSE, 40);
        let (_, a) = potion(4001, "A", 1);
        let (_, b) = potion(4002, "B", 1);
        source.add(a, 0, false).expect("源物品");
        target.add(b, 0, false).expect("目标占位");
        let error = source.move_to(0, &mut target, 0).expect_err("目标格被占");
        assert_eq!(
            error,
            ContainerError::Occupied {
                container: 2,
                location: 0,
                uid: 1
            }
        );
        assert_eq!(source.total_number(4001), 1, "失败不能动源件");
    }

    #[test]
    fn take_uid_returns_slot_and_goods() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, goods) = potion(4001, "小还丹", 2);
        let slot = container.add(goods, -1, false).expect("放进去");
        let uid = container.get(slot).expect("刚放进去").uid;
        let (taken_slot, taken) = container.take_uid(uid).expect("按 uid 拿出来");
        assert_eq!(taken_slot, slot);
        assert_eq!(taken.goods_id, 4001);
        assert!(container.get(slot).is_none());
    }

    #[test]
    fn iter_skips_empty_slots_and_keeps_locations() {
        let mut container = Container::new(1, CONTAINER_KIND_PACKET, 20);
        let (_, a) = potion(4001, "A", 1);
        let (_, b) = potion(4002, "B", 1);
        container.add(a, 5, false).expect("第 5 格");
        container.add(b, 9, false).expect("第 9 格");
        let locations: Vec<i32> = container.iter().map(|(location, _)| location).collect();
        assert_eq!(locations, vec![5, 9]);
    }
}

