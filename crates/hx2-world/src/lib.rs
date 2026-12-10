//! HX2 世界层：九宫格索引 + 实体 + 进出世界 + 视野广播 + 移动。
//!
//! 这是 P3.5 的最小闭环，目标是「协议层能端到端跑通」而不是「功能齐全」：
//! 战斗、任务、交易、副本都还没有，但谁看得见谁、包长什么样、广播发给谁已经固定。

pub mod container;
pub mod container_rule;
pub mod endure;
pub mod goods;
pub mod goods_book;
pub mod goods_ops;
pub mod goods_store;
pub mod grid;
pub mod map;
pub mod thing;
pub mod world;

pub use container::{
    Container, ContainerError, BAG_SLOT_COUNT, CONTAINER_KIND_BAGS, CONTAINER_KIND_BATTLE_EQUIP,
    CONTAINER_KIND_EQUIP, CONTAINER_KIND_MAX, CONTAINER_KIND_OTHER, CONTAINER_KIND_PACKET,
    CONTAINER_KIND_TRADE, CONTAINER_KIND_WAREHOUSE, CONTAINER_MAX_SIZE, EQUIP_SLOT_COUNT,
    PACKET_SLOT_COUNT, WAREHOUSE_PAGE_SLOT_COUNT,
};
pub use endure::{
    broken_slots, death_wear_amount, is_slot_broken, rank, repair, repair_goods, wear,
    wear_on_attack, wear_on_damage, wear_on_death, RankChange, SlotWear, ATTACK_WEAR_SLOTS,
    DAMAGE_WEAR_SLOTS, ENDURE_MAX, ENDURE_REMIND, ENDURE_RANK_SHIFT, REPAIR_LOSS_PERCENT,
    SLOT_ARMOR, SLOT_BELT, SLOT_BOOTS, SLOT_CLOAK, SLOT_COUNT, SLOT_EMPTY, SLOT_HELMET,
    SLOT_LEGGING, SLOT_MAIN_HAND, SLOT_NECKLACE, SLOT_OFF_HAND, SLOT_RING_LEFT, SLOT_RING_RIGHT,
    SLOT_SHOULDER, SLOT_SOUL_LEFT, SLOT_SOUL_RIGHT, SLOT_WRIST,
};
pub use goods::{Goods, GoodsUidAllocator, ITEM_NAME_LEN};
pub use goods_book::{
    GoodsBook, BOOK_CONTAINER_IDS, BOOK_EQUIP_CONTAINER, BOOK_PACKET_CONTAINER,
    BOOK_WAREHOUSE_CONTAINER,
};
pub use grid::{GridId, GridMan};
pub use thing::{
    Behavior, MonsterState, Thing, ThingId, DEFAULT_PATROL_RADIUS, THING_CLASS_ACTOR,
    THING_CLASS_GOODS, THING_CLASS_MONSTER, THING_CLASS_NPC,
};
pub use map::Map;
pub use world::{Broadcast, EnterOutcome, GapSnapshot, MoveOutcome, World, WorldError};
