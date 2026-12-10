//! 运行期物品实例：把「配置表的一行」和「存档表的一行」缝成一个内存对象。
//!
//! 源码依据：
//!   - 存档行 SGoodsGet_GetSet  Common/DBStruct.h:953（97 字节）
//!   - 装备块 SOssData_Equip    SrcServer/Include/IGoods.h（73 字节）
//!   - 物品接口 IGoods          SrcServer/Include/IGoods.h
//!   - 拆分类 CRealyGoods::SplitRealyGoods  SrcServer/ContainerServer/RealyGoods.cpp
//!
//! C 侧分三层：IGoods（纯虚）→ CGoods（ThingServer/GoodsBuild.cpp）→
//! CContainerGoods（ContainerServer/ContainerGoods.cpp，容器里的一格）。
//! 这里只要两层：Goods 是物品本身，「它在哪一格」交给 Container 的槽位，
//! 不额外造一个「格子对象」——那是 C 里为了虚函数派发才有的中间层。
//!
//! 关键区别，别混：
//!   - uid  运行期句柄（C 的 typedef __int64 UID），切图会重新分配，不进存档；
//!   - goods_id 配置 ID，存档里只有它，没有 uid；
//!   - ItemID 16 字节防复制身分证（见 hx2_proto::goods::GoodsItemId），
//!     存档表里也没有这一列，它只在协议里出现。

use std::sync::atomic::{AtomicI64, Ordering};

use hx2_config::goods::GoodsProp;
use hx2_proto::contracts_db::SGoodsGet_GetSet;
use hx2_proto::goods::{GOODS_CLASS_EQUIPMENT, OssEquip};

/// 存档行里物品名的定长（SGoodsGet_GetSet::ItemName 是 [u8; 16]）。
pub const ITEM_NAME_LEN: usize = 16;

/// 运行期物品。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goods {
    /// 运行期唯一句柄。从存档载入时由 GoodsUidAllocator 新分配。
    pub uid: i64,
    /// 配置 ID（表里的「物品ID」）。
    pub goods_id: i32,
    /// 大类：1 装备 / 2 药品 / 3 物资 / 4 背包。配置缺失时是 0。
    pub class: u8,
    /// 叠放数量。
    pub number: i32,
    /// 名字，GBK 原样字节（存档列只有 16 字节，超长部分由配置表提供）。
    pub name: Vec<u8>,
    /// EBIND 位：当前实例的绑定状态（进背包后会被「获取绑定」改掉）。
    pub bind: u8,
    /// EGoods_Config 位，从配置抄来，决定这堆东西会不会换图消失之类。
    pub config_flags: u32,
    /// 叠放上限，从配置抄来；0 或 1 表示不可叠放。
    pub pile_max: i32,
    /// 存盘时间戳（SGoodsGet_GetSet::lTime）。
    pub stored_time: i32,
    /// 交易次数（GOODS_TRADE_COUNT_MAX = 30 封顶）。
    pub trade_count: i8,
    /// 装备数据；非装备是 None。
    pub equip: Option<OssEquip>,
}

impl Goods {
    /// 按配置造一个新物品。数量由调用方给（掉落 1 个、NPC 卖 1 个都走这里）。
    pub fn from_prop(uid: i64, prop: &GoodsProp, number: i32) -> Self {
        let name = prop.name.as_bytes().to_vec();
        let equip = if prop.class == GOODS_CLASS_EQUIPMENT {
            // 新造的装备按配置表的「最大耐久上限」拉满。
            // 不初始化会留 0/0，而耐久 0 在规则上是「已损坏、属性失效」。
            let max_endure = prop
                .equip
                .as_ref()
                .map(|equip| equip.durability_max.max(0).min(i32::from(i16::MAX)))
                .unwrap_or(0) as i16;
            Some(OssEquip {
                cur_endure: max_endure,
                cur_max_endure: max_endure,
                ..OssEquip::default()
            })
        } else {
            None
        };
        Self {
            uid,
            goods_id: prop.goods_id,
            class: prop.class,
            number,
            name,
            bind: 0,
            config_flags: prop.config_flags,
            pile_max: prop.pile_max,
            stored_time: 0,
            trade_count: 0,
            equip,
        }
    }

    /// 从存档行恢复。配置可能缺失（表被改过、物品已下架），
    /// 缺了就按 0 处理，不能因为查不到配置就丢掉玩家东西。
    pub fn from_db(uid: i64, row: &SGoodsGet_GetSet, prop: Option<&GoodsProp>) -> Self {
        let goods_id = row.lGoodsID;
        let number = row.lNum as i32;
        let stored_time = row.lTime;
        let trade_count = row.lTradeCount as i8;
        let reserve = row.lReserve;
        let flag = row.lFlag;
        let cur_endure = row.lCurEndure;
        let cur_max_endure = row.lCurMaxEndure;
        let smelt_level = row.lSmeltLevel;
        let effect_buf = row.EffectBuf;
        let item_name = row.ItemName;
        let maker = row.szMaker;
        let additional_buf = row.AdditionalBuf;

        let (class, pile_max, config_flags) = match prop {
            Some(prop) => (prop.class, prop.pile_max, prop.config_flags),
            None => (0, 0, 0),
        };

        let name = trim_name(&item_name);
        // 装备判定不看配置：配置表更新后老装备还得认出来。
        // 只要存档里带了装备专有字段，就当装备恢复。
        let looks_like_equipment = class == GOODS_CLASS_EQUIPMENT
            || reserve != 0
            || cur_max_endure != 0
            || maker.iter().any(|byte| *byte != 0);
        let equip = if looks_like_equipment {
            let mut block = OssEquip {
                reserve,
                cur_endure,
                cur_max_endure,
                flag,
                smelt_level,
                trade_count,
                // 存档表没有 survive_time 独立列，原厂把它塞在 lTime 里，
                // 而 lTime 同时又被当存盘时间用。此处先留 0，等真正做
                // 限时物品时再决定用哪一列，不要靠猜。
                survive_time: 0,
                effect_buf,
                maker,
                additional_buf,
            };
            // 老存档补救：耐久未初始化前的装备存的是 0/0，按规则就是「已损坏、
            // 属性全失效」。配置表里有上限就补满，否则玩家上线会看到一身废铁。
            if block.cur_max_endure == 0 {
                if let Some(max_endure) = prop
                    .and_then(|prop| prop.equip.as_ref())
                    .map(|equip| equip.durability_max.max(0).min(i32::from(i16::MAX)))
                {
                    block.cur_max_endure = max_endure as i16;
                    block.cur_endure = max_endure as i16;
                }
            }
            Some(block)
        } else {
            None
        };

        Self {
            uid,
            goods_id,
            class,
            number,
            name,
            bind: if let Some(equip) = &equip {
                if equip.is_bound() {
                    hx2_proto::goods::BIND_TRADE
                } else {
                    0
                }
            } else {
                0
            },
            config_flags,
            pile_max,
            stored_time,
            trade_count,
            equip,
        }
    }

    /// 写回存档行。格位由调用方给（容器 ID 和格子号都不属于物品自己）。
    pub fn to_db(&self, container_id: u8, place: u8) -> SGoodsGet_GetSet {
        let mut row = SGoodsGet_GetSet::default();
        row.lGoodsID = self.goods_id;
        row.lContainerID = container_id;
        row.lPlace = place;
        row.lNum = clamp_i16(self.number) as i16;
        row.lTime = self.stored_time;
        row.lTradeCount = self.trade_count as u8;
        if let Some(equip) = &self.equip {
            row.lReserve = equip.reserve;
            row.lFlag = equip.flag;
            row.lCurEndure = equip.cur_endure;
            row.lCurMaxEndure = equip.cur_max_endure;
            row.lSmeltLevel = equip.smelt_level;
            row.EffectBuf = equip.effect_buf;
            row.szMaker = equip.maker;
            row.AdditionalBuf = equip.additional_buf;
        }
        let length = self.name.len().min(ITEM_NAME_LEN);
        row.ItemName[..length].copy_from_slice(&self.name[..length]);
        row
    }

    /// 能不能叠放：配置允许（pile_max > 1）且带得动。
    pub fn can_pile(&self) -> bool {
        self.pile_max > 1
    }

    /// 还能塞进去多少个。
    pub fn pile_room(&self) -> i32 {
        if self.can_pile() {
            (self.pile_max - self.number).max(0)
        } else {
            0
        }
    }

    /// 两堆能不能并成一堆。除了同一个物品，还得绑定状态一致 —— 
    /// 否则绑定装备会和未绑定装备混成一堆，等于洗白绑定。
    pub fn is_stackable_with(&self, other: &Self) -> bool {
        self.can_pile()
            && other.can_pile()
            && self.goods_id == other.goods_id
            && self.bind == other.bind
            && self.class == other.class
    }

    /// 从本堆拆出 count 个，返回新物品（uid 由调用方分配）。
    ///
    /// 对应 CRealyGoods::SplitRealyGoods：数量必须 0 < count < 本堆数量，
    /// 否则拒绝 —— 拆全部等于移动，不该走拆分的路径。
    pub fn split(&mut self, count: i32, new_uid: i64) -> Option<Self> {
        if count <= 0 || count >= self.number {
            return None;
        }
        self.number -= count;
        let mut piece = self.clone();
        piece.uid = new_uid;
        piece.number = count;
        Some(piece)
    }

    pub fn set_number(&mut self, number: i32) {
        self.number = number.clamp(0, clamp_i16(i32::MAX) as i32);
    }

    /// 生效中的名字：存档里的 16 字节优先，空了就用配置表的全名。
    pub fn display_name(&self, prop: Option<&GoodsProp>) -> Vec<u8> {
        if self.name.is_empty() {
            match prop {
                Some(prop) => prop.name.as_bytes().to_vec(),
                None => Vec::new(),
            }
        } else {
            self.name.clone()
        }
    }

    /// 装备当前耐久够不够（非装备恒 true，没有耐久概念）。
    pub fn has_endurance(&self) -> bool {
        match &self.equip {
            Some(equip) => equip.cur_endure > 0,
            None => true,
        }
    }

    /// 扣耐久。返回扣完还剩多少；非装备返回 None 表示不适用。
    pub fn consume_endurance(&mut self, amount: i16) -> Option<i16> {
        let equip = self.equip.as_mut()?;
        equip.cur_endure = (equip.cur_endure - amount).max(0);
        Some(equip.cur_endure)
    }

    /// 绑定：把 EBIND 位并到实例上，同时同步到装备块的 flag。
    pub fn set_bind(&mut self, bind: u8) {
        self.bind = bind;
        if let Some(equip) = self.equip.as_mut() {
            let mut flag = equip.flag;
            if bind & hx2_proto::goods::BIND_TRADE != 0 {
                flag |= hx2_proto::goods::OSS_FLAG_BIND;
            } else {
                flag &= !hx2_proto::goods::OSS_FLAG_BIND;
            }
            equip.flag = flag;
        }
    }
}

/// 物品 UID 的低 32 位计数器：进程级、单调递增、永不复用。
///
/// 依据 `SrcServer/GameServer/UIDGenerator.cpp:20,64`——
/// C 侧是 `static DWORD dwstRotatoryID_UID = 1;` 然后 `dwRotatoryID = dwstRotatoryID_UID++`，
/// 全局静态，不是每个容器、也不是每次加载重来。客户端 `CContainer::OnUpdate`（`0x10001750`）
/// 拿 uid 判等决定要不要重建对象（`if (现有对象 GetUID() == 记录 uid) 只写 auxiliary`），
/// 所以 uid 必须跟着物品走：跟格位走会在同格换内容时保持原值，跟每次加载重置则会把
/// 旧 uid 复用给别的物品，两种都会让客户端显示上一件东西的图标。
static NEXT_GOODS_UID: AtomicI64 = AtomicI64::new(1);

/// 分配运行期物品句柄。计数器在进程级，实例本身没有状态。
#[derive(Debug, Clone, Copy, Default)]
pub struct GoodsUidAllocator;

impl GoodsUidAllocator {
    /// `start` 只为调用方签名兼容而保留：真实计数器是进程级的，不从参数起算。
    pub fn new(_start: i64) -> Self {
        Self
    }

    pub fn allocate(&mut self) -> i64 {
        NEXT_GOODS_UID.fetch_add(1, Ordering::Relaxed)
    }
}

fn clamp_i16(value: i32) -> i32 {
    value.clamp(i16::MIN as i32, i16::MAX as i32)
}

/// 取到第一个 0 字节为止的定长名字。
fn trim_name(raw: &[u8; ITEM_NAME_LEN]) -> Vec<u8> {
    let length = raw.iter().position(|byte| *byte == 0).unwrap_or(ITEM_NAME_LEN);
    raw[..length].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_config::goods::GoodsProp;
    use hx2_proto::goods::{GOODS_CLASS_MEDICAMENT, GOODS_CONFIG_HBIND};

    fn potion_prop() -> GoodsProp {
        GoodsProp {
            goods_id: 4001,
            name: "小还丹".to_string(),
            class: GOODS_CLASS_MEDICAMENT,
            sub_class: 1,
            pile_max: 99,
            config_flags: GOODS_CONFIG_HBIND,
            ..Default::default()
        }
    }

    #[test]
    fn new_goods_takes_numbers_from_config() {
        let goods = Goods::from_prop(7, &potion_prop(), 5);
        assert_eq!(goods.uid, 7);
        assert_eq!(goods.goods_id, 4001);
        assert_eq!(goods.number, 5);
        assert_eq!(goods.pile_max, 99);
        assert!(goods.can_pile());
        assert_eq!(goods.pile_room(), 94);
        assert!(goods.equip.is_none());
    }

    #[test]
    fn single_item_cannot_pile() {
        let mut prop = potion_prop();
        prop.pile_max = 1;
        let goods = Goods::from_prop(1, &prop, 1);
        assert!(!goods.can_pile());
        assert_eq!(goods.pile_room(), 0);
    }

    #[test]
    fn bind_state_participates_in_stacking() {
        let prop = potion_prop();
        let plain = Goods::from_prop(1, &prop, 1);
        let mut bound = plain.clone();
        bound.uid = 2;
        bound.set_bind(hx2_proto::goods::BIND_TRADE);
        assert!(plain.is_stackable_with(&plain.clone()));
        assert!(!plain.is_stackable_with(&bound));
    }

    #[test]
    fn split_rejects_whole_and_empty() {
        let mut goods = Goods::from_prop(1, &potion_prop(), 10);
        assert!(goods.split(0, 100).is_none());
        assert!(goods.split(10, 100).is_none());
        assert_eq!(goods.number, 10, "拆失败不能改动原数量");
    }

    #[test]
    fn split_moves_count_and_keeps_the_rest() {
        let mut goods = Goods::from_prop(1, &potion_prop(), 10);
        let piece = goods.split(3, 42).expect("3 小于 10，应当拆得出");
        assert_eq!(goods.number, 7);
        assert_eq!(piece.number, 3);
        assert_eq!(piece.uid, 42);
        assert_eq!(piece.goods_id, goods.goods_id);
    }

    #[test]
    fn db_round_trip_keeps_every_stored_field() {
        let mut goods = Goods::from_prop(1, &potion_prop(), 12);
        goods.stored_time = 1_700_000_000;
        goods.trade_count = 3;
        goods.name = b"huan dan".to_vec();
        let row = goods.to_db(4, 21);
        let back = Goods::from_db(9, &row, Some(&potion_prop()));
        assert_eq!(back.number, 12);
        assert_eq!(back.stored_time, 1_700_000_000);
        assert_eq!(back.trade_count, 3);
        assert_eq!(back.name, b"huan dan");
        assert_eq!(back.class, GOODS_CLASS_MEDICAMENT);
        assert_eq!(back.pile_max, 99);
        assert!(back.equip.is_none(), "药品不该被当成装备");
    }

    #[test]
    fn db_round_trip_keeps_equipment_block() {
        let prop = GoodsProp {
            goods_id: 1,
            name: "异兽盔".to_string(),
            class: GOODS_CLASS_EQUIPMENT,
            pile_max: 1,
            ..Default::default()
        };
        let mut goods = Goods::from_prop(1, &prop, 1);
        {
            let equip = goods.equip.as_mut().expect("装备必须带装备块");
            equip.cur_endure = 3000;
            equip.cur_max_endure = 3584;
            equip.smelt_level = 3;
            equip.maker = *b"smith\0\0\0\0\0\0\0\0\0\0\0\0\0";
            equip.effect_buf[0] = 8;
        }
        let row = goods.to_db(1, 0);
        let back = Goods::from_db(2, &row, Some(&prop));
        let equip = back.equip.as_ref().expect("存档带耐久，必须恢复成装备");
        assert_eq!(equip.cur_endure(), 3000);
        assert_eq!(equip.cur_max_endure(), 3584);
        assert_eq!(equip.smelt_level(), 3);
        let maker_bytes = equip.maker;
        assert_eq!(&maker_bytes[..5], b"smith");
        assert_eq!(equip.effect_buf[0], 8);
    }

    #[test]
    fn new_equipment_starts_at_full_endurance() {
        // 8 档衣服 12800 耐久：新造出来必须是满的，0 在规则上等于「已损坏」。
        let prop = GoodsProp {
            goods_id: 1,
            class: GOODS_CLASS_EQUIPMENT,
            pile_max: 1,
            equip: Some(hx2_config::goods::EquipProp {
                durability_max: 12_800,
                ..Default::default()
            }),
            ..Default::default()
        };
        let goods = Goods::from_prop(1, &prop, 1);
        let equip = goods.equip.as_ref().expect("装备块");
        assert_eq!(equip.cur_endure(), 12_800);
        assert_eq!(equip.cur_max_endure(), 12_800);
    }

    #[test]
    fn old_save_without_endurance_is_filled_from_config() {
        // 老存档里耐久是 0/0（初始化逻辑之前就写进库的），按配置补满，
        // 否则玩家上线会看到一身「已损坏」的装备。
        let prop = GoodsProp {
            goods_id: 1,
            class: GOODS_CLASS_EQUIPMENT,
            equip: Some(hx2_config::goods::EquipProp {
                durability_max: 3_584,
                ..Default::default()
            }),
            ..Default::default()
        };
        let row = SGoodsGet_GetSet {
            lGoodsID: 1,
            lNum: 1,
            lCurEndure: 0,
            lCurMaxEndure: 0,
            ..Default::default()
        };
        let goods = Goods::from_db(2, &row, Some(&prop));
        let equip = goods.equip.as_ref().expect("装备块");
        assert_eq!(equip.cur_endure(), 3_584);
        assert_eq!(equip.cur_max_endure(), 3_584);
    }

    #[test]
    fn unknown_goods_id_still_loads() {
        // 配置里查不到（None）也不能丢数据，只是 class / pile_max 归零。
        let row = SGoodsGet_GetSet {
            lGoodsID: 99999,
            lNum: 4,
            ..Default::default()
        };
        let goods = Goods::from_db(1, &row, None);
        assert_eq!(goods.goods_id, 99999);
        assert_eq!(goods.number, 4);
        assert_eq!(goods.class, 0);
        assert_eq!(goods.pile_max, 0);
    }

    #[test]
    fn endurance_is_drained_but_never_below_zero() {
        let prop = GoodsProp {
            goods_id: 1,
            class: GOODS_CLASS_EQUIPMENT,
            ..Default::default()
        };
        let mut goods = Goods::from_prop(1, &prop, 1);
        {
            let equip = goods.equip.as_mut().expect("装备块");
            equip.cur_endure = 10;
        }
        assert!(goods.has_endurance());
        assert_eq!(goods.consume_endurance(3), Some(7));
        assert_eq!(goods.consume_endurance(99), Some(0));
        assert!(!goods.has_endurance());
    }

    #[test]
    fn allocator_never_hands_out_zero_or_repeats() {
        // 计数器是进程级的，不假设起始值；只守三条不变量。
        let mut allocator = GoodsUidAllocator::default();
        let mut another = GoodsUidAllocator::new(0);
        let first = allocator.allocate();
        let second = allocator.allocate();
        let third = another.allocate();
        assert!(first > 0, "0 是 INVALID_UID");
        assert!(second > first, "同一实例内单调递增");
        assert!(third > second, "换实例也不能把 uid 重排");
    }
}
