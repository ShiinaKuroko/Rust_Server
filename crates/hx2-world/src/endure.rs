//! 装备耐久：槽位表 + 三条磨损规则 + 128 点档次 + 修理损耗。
//!
//! 源码依据（全部在 `hx2_Server_Source_code`）：
//!
//! | 规则 | 位置 |
//! |---|---|
//! | 耐久钳制 [0, 上限]，上限 ≤ 50000 | `SrcServer/ThingServer/Equipment.cpp:553-595` |
//! | 耐久 0 装备失效 | `Equipment.cpp:1039` `OnEquip` 直接 return |
//! | 攻击磨损（4 个位全掉 1） | `ThingServer/ActorPartEquip.cpp:1434` |
//! | 受伤磨损（8 个位全掉 1） | `ActorPartEquip.cpp:1550` |
//! | 死亡磨损（全身按等级比例） | `ActorPartEquip.cpp:1670` |
//! | 修理：上限永久损失 10% | `WorkSkillServer_V2/WorkSkillPart.cpp:5629-5644` |
//!
//! **注意原厂不是「随机掉一件」**：`nRandIndex` 只是打乱起始遍历顺序，
//! 循环 `nEquipNum` 次会把该组里**每一件存在的装备都掉 1 点**。

use crate::container::Container;
use crate::goods::Goods;

// ---------------------------------------------------------------------------
// 槽位（客户端装备栏 16 格，按「凹」形 U 字顺序：左列从上到下 → 底排从左到右 → 右列从下到上）
// ---------------------------------------------------------------------------

pub const SLOT_HELMET: u8 = 0;  // 头盔。
pub const SLOT_SHOULDER: u8 = 1;  // 护肩。
pub const SLOT_ARMOR: u8 = 2;  // 衣服。
pub const SLOT_LEGGING: u8 = 3;  // 护腿。
pub const SLOT_EMPTY: u8 = 4;  // 空槽（未来自定义）。
pub const SLOT_SOUL_LEFT: u8 = 5;  // 左武魂。
pub const SLOT_RING_LEFT: u8 = 6;  // 左戒指。
pub const SLOT_MAIN_HAND: u8 = 7;  // 主手（刀 / 斧 / 法杖 / 剑）。
pub const SLOT_OFF_HAND: u8 = 8;  // 副手（只有盾）。
pub const SLOT_RING_RIGHT: u8 = 9;  // 右戒指。
pub const SLOT_SOUL_RIGHT: u8 = 10;  // 右武魂。
pub const SLOT_BOOTS: u8 = 11;  // 鞋子。
pub const SLOT_WRIST: u8 = 12;  // 护腕。
pub const SLOT_BELT: u8 = 13;  // 腰带。
pub const SLOT_CLOAK: u8 = 14;  // 披风。
pub const SLOT_NECKLACE: u8 = 15;  // 项链。
pub const SLOT_COUNT: u8 = 16;  // 装备栏总格数。

pub const ATTACK_WEAR_SLOTS: [u8; 4] =  // 攻击时磨损的 4 个位（原厂：左手套、主手、戒指 1~4、副手、右手套）。
    [SLOT_RING_LEFT, SLOT_MAIN_HAND, SLOT_OFF_HAND, SLOT_RING_RIGHT];

pub const DAMAGE_WEAR_SLOTS: [u8; 8] = [  // 受伤时磨损的 8 个位（原厂：左右项链、背部、护腿、主副手、鞋、腰带、衣服、头）。
    SLOT_NECKLACE,
    SLOT_LEGGING,
    SLOT_MAIN_HAND,
    SLOT_OFF_HAND,
    SLOT_BOOTS,
    SLOT_BELT,
    SLOT_ARMOR,
    SLOT_HELMET,
];

// ---------------------------------------------------------------------------
// 常量
// ---------------------------------------------------------------------------

pub const ENDURE_RANK_SHIFT: u32 = 7;  // 耐久档次的分母：每 128 点一档。
pub const ENDURE_REMIND: u16 = 4;  // 低于这个档次开始每次降档都提醒客户端。
pub const ENDURE_MAX: i32 = 50_000;  // 耐久上限的硬天花板（`EQUIPMENT_WARE_MAX`）。
pub const REPAIR_LOSS_PERCENT: i32 = 10;  // 每次修理永久损失「已损失量」的百分比。

// ---------------------------------------------------------------------------
// 纯公式
// ---------------------------------------------------------------------------

pub fn rank(cur_endure: i32) -> u16 {  // 耐久档次。0 表示已损坏，1 起每 128 点一档。
    if cur_endure >= 1 {
        (1 + ((cur_endure - 1) >> ENDURE_RANK_SHIFT)) as u16
    } else {
        0
    }
}

pub fn death_wear_amount(max_endure: i32, level: u32) -> i32 {  // 死亡时按等级扣多少：每 10 级 1% 上限（`(等级 + 9) / 10` 个百分比）。
    let sect = (level as i32 + 9) / 10;
    (max_endure * sect) / 100
}

/// 修理：补满，但上限永久损失「已损失量」的 10%。
///
pub fn repair(cur_endure: i32, max_endure: i32) -> (i32, i32) {  // 返回 `(新当前耐久, 新上限)`。已经满的不动。
    let missing = max_endure - cur_endure;
    if missing <= 0 {
        return (cur_endure, max_endure);
    }
    let new_max = max_endure - (missing * REPAIR_LOSS_PERCENT) / 100;
    (new_max, new_max)
}

pub fn wear(cur_endure: i32, max_endure: i32, amount: i32) -> i32 {  // 掉一次耐久，结果钳在 `0..=max_endure`。
    (cur_endure - amount).clamp(0, max_endure.max(0))
}

/// 一次掉落造成的档次变化与是否需要下发。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankChange {
    pub before: u16,  // 掉之前的档次。
    pub after: u16,  // 掉之后的档次。
}

impl RankChange {
    pub fn changed(&self) -> bool {  // 档次变了（含掉到 0）。
        self.before != self.after
    }

    pub fn should_notify(&self) -> bool {  // 需要给客户端发 `SC_Endure_Change`（降档且已进入警戒区）。
        self.changed() && (self.after == 0 || self.after < ENDURE_REMIND)
    }

    pub fn still_usable(&self) -> bool {  // 装备还能不能用。
        self.after > 0
    }
}

// ---------------------------------------------------------------------------
// 容器上的磨损
// ---------------------------------------------------------------------------

/// 一次磨损的结果，调用方拿它决定要不要下发 `SC_Endure_Change`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotWear {
    pub slot: u8,  // 装备栏格号。
    pub goods_uid: i64,  // 物品运行期 uid。
    pub rank_change: RankChange,  // 档次变化。
    pub broken: bool,  // 这次磨损把装备打坏了（耐久归零）。
}

fn wear_slot(container: &mut Container, slot: u8, amount: i32) -> Option<SlotWear> {  // 磨损一个格子；空位、非装备、已经 0 耐久的都跳过。
    let goods = container.get_mut(i32::from(slot))?;
    let equip = goods.equip.as_mut()?;
    let before_endure = i32::from(equip.cur_endure);
    if before_endure <= 0 {
        return None;
    }
    let max_endure = i32::from(equip.cur_max_endure);
    let after_endure = wear(before_endure, max_endure, amount);
    equip.cur_endure = after_endure as i16;

    Some(SlotWear {
        slot,
        goods_uid: goods.uid,
        rank_change: RankChange {
            before: rank(before_endure),
            after: rank(after_endure),
        },
        broken: after_endure <= 0,
    })
}

fn wear_group(  // 按一组槽位依次磨损，起始位置由 `roll` 打乱（复现原厂的随机起点）。
    container: &mut Container,
    slots: &[u8],
    amount: i32,
    roll: u32,
) -> Vec<SlotWear> {
    let mut present: Vec<u8> = slots
        .iter()
        .copied()
        .filter(|slot| container.get(i32::from(*slot)).is_some())
        .collect();
    if present.is_empty() {
        return Vec::new();
    }
    // 原厂用 nRandIndex 打乱起点，但把整组都走一遍
    let start = (roll as usize) % present.len();
    present.rotate_left(start);

    let mut out = Vec::with_capacity(present.len());
    for slot in present {
        if let Some(result) = wear_slot(container, slot, amount) {
            out.push(result);
        }
    }
    out
}

pub fn wear_on_attack(container: &mut Container, roll: u32) -> Vec<SlotWear> {  // 攻击磨损：`ATTACK_WEAR_SLOTS` 里每一件存在的装备各掉 1 点。
    wear_group(container, &ATTACK_WEAR_SLOTS, 1, roll)
}

pub fn wear_on_damage(container: &mut Container, roll: u32) -> Vec<SlotWear> {  // 受伤磨损：`DAMAGE_WEAR_SLOTS` 里每一件存在的装备各掉 1 点。
    wear_group(container, &DAMAGE_WEAR_SLOTS, 1, roll)
}

pub fn wear_on_death(container: &mut Container, level: u32) -> Vec<SlotWear> {  // 被怪打死时磨损：全身 16 格（跳过空槽位），每件按等级比例掉。
    let mut out = Vec::with_capacity(SLOT_COUNT as usize);
    for slot in 0..SLOT_COUNT {
        if slot == SLOT_EMPTY {
            continue;
        }
        let amount = match container.get(i32::from(slot)) {
            Some(goods) => match goods.equip.as_ref() {
                Some(equip) => death_wear_amount(i32::from(equip.cur_max_endure), level),
                None => continue,
            },
            None => continue,
        };
        if amount <= 0 {
            continue;
        }
        if let Some(result) = wear_slot(container, slot, amount) {
            out.push(result);
        }
    }
    out
}

pub fn repair_goods(goods: &mut Goods) -> Option<(i32, i32)> {  // 修理一件装备，返回 `(新当前耐久, 新上限)`；不是装备或已满返回 None。
    let equip = goods.equip.as_mut()?;
    let before = (i32::from(equip.cur_endure), i32::from(equip.cur_max_endure));
    let after = repair(before.0, before.1);
    if after == before {
        return None;
    }
    equip.cur_endure = after.0 as i16;
    equip.cur_max_endure = after.1 as i16;
    Some(after)
}

pub fn is_slot_broken(container: &Container, slot: u8) -> bool {  // 这个格子的装备是不是已经损坏（耐久 0）。
    match container.get(i32::from(slot)).and_then(|goods| goods.equip.as_ref()) {
        Some(equip) => i32::from(equip.cur_endure) <= 0,
        None => false,
    }
}

pub fn broken_slots(container: &Container) -> Vec<u8> {  // 装备栏里坏掉的格子号（面板算数值时要跳过）。
    (0..SLOT_COUNT)
        .filter(|slot| is_slot_broken(container, *slot))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::{Container, CONTAINER_KIND_EQUIP, EQUIP_SLOT_COUNT};
    use crate::goods::Goods;
    use hx2_config::goods::GoodsProp;
    use hx2_proto::goods::GOODS_CLASS_EQUIPMENT;

    fn equip_goods(uid: i64, max_endure: i32) -> Goods {
        let prop = GoodsProp {
            goods_id: 1,
            class: GOODS_CLASS_EQUIPMENT,
            pile_max: 1,
            ..Default::default()
        };
        let mut goods = Goods::from_prop(uid, &prop, 1);
        let block = goods.equip.as_mut().expect("装备块");
        block.cur_max_endure = max_endure as i16;
        block.cur_endure = max_endure as i16;
        goods
    }

    fn equip_container() -> Container {
        Container::new(1, CONTAINER_KIND_EQUIP, EQUIP_SLOT_COUNT)
    }

    #[test]
    fn 档次按一百二十八点一档且零耐久是零档() {
        assert_eq!(rank(0), 0);
        assert_eq!(rank(1), 1);
        assert_eq!(rank(128), 1);
        assert_eq!(rank(129), 2);
        assert_eq!(rank(256), 2);
        assert_eq!(rank(12_800), 100);
    }

    #[test]
    fn 死亡按等级每十级扣百分之一() {
        assert_eq!(death_wear_amount(12_800, 1), 128);
        assert_eq!(death_wear_amount(12_800, 10), 128);
        assert_eq!(death_wear_amount(12_800, 11), 256);
        assert_eq!(death_wear_amount(12_800, 120), 1_536);
        assert_eq!(death_wear_amount(100, 5), 1);
    }

    #[test]
    fn 修理补满但上限永久损失一成损耗() {
        // 8 档衣服 12800 打空 → 上限 11520
        assert_eq!(repair(0, 12_800), (11_520, 11_520));
        // 再打空 → 10368
        assert_eq!(repair(0, 11_520), (10_368, 10_368));
        // 只掉一半：12800 -> 6400，损失 640，新的 12160
        assert_eq!(repair(6_400, 12_800), (12_160, 12_160));
        // 满耐久不修
        assert_eq!(repair(12_800, 12_800), (12_800, 12_800));
    }

    #[test]
    fn 攻击磨损把四个攻击位全部走一遍() {
        let mut container = equip_container();
        container.add(equip_goods(1, 1_000), SLOT_MAIN_HAND as i32, false).unwrap();
        container.add(equip_goods(2, 1_000), SLOT_OFF_HAND as i32, false).unwrap();
        container.add(equip_goods(3, 1_000), SLOT_RING_LEFT as i32, false).unwrap();
        // 头盔不在攻击位，不该掉
        container.add(equip_goods(4, 1_000), SLOT_HELMET as i32, false).unwrap();

        let wears = wear_on_attack(&mut container, 0);
        assert_eq!(wears.len(), 3);
        for wear in &wears {
            assert_eq!(wear.rank_change.before, 8);
            assert_eq!(wear.rank_change.after, 8);
        }
        let endure_at = |container: &Container, slot: u8| -> i16 {
            container.get(i32::from(slot)).unwrap().equip.as_ref().unwrap().cur_endure()
        };
        assert_eq!(endure_at(&container, SLOT_MAIN_HAND), 999);
        assert_eq!(endure_at(&container, SLOT_OFF_HAND), 999);
        assert_eq!(endure_at(&container, SLOT_RING_LEFT), 999);
        // 头盔没掉
        assert_eq!(endure_at(&container, SLOT_HELMET), 1_000);
    }

    #[test]
    fn 受伤磨损走八个防护位() {
        let mut container = equip_container();
        for (slot, uid) in [
            (SLOT_HELMET, 1),
            (SLOT_ARMOR, 2),
            (SLOT_LEGGING, 3),
            (SLOT_MAIN_HAND, 4),
            (SLOT_BOOTS, 5),
            (SLOT_BELT, 6),
            (SLOT_NECKLACE, 7),
            (SLOT_OFF_HAND, 8),
            // 戒指不在受伤位
            (SLOT_RING_LEFT, 9),
        ] {
            container.add(equip_goods(uid, 1_000), i32::from(slot), false).unwrap();
        }
        let wears = wear_on_damage(&mut container, 0);
        assert_eq!(wears.len(), 8, "受伤位 8 件全掉，戒指不在这组");
        let ring = container.get(SLOT_RING_LEFT as i32).unwrap().equip.as_ref().unwrap().cur_endure();
        assert_eq!(ring, 1_000, "戒指不该掉");
    }

    #[test]
    fn 死亡磨损全身且跳过空槽() {
        let mut container = equip_container();
        container.add(equip_goods(1, 12_800), SLOT_ARMOR as i32, false).unwrap();
        container.add(equip_goods(2, 100), SLOT_SOUL_LEFT as i32, false).unwrap();
        let wears = wear_on_death(&mut container, 120);
        assert_eq!(wears.len(), 2);
        let armor = container.get(SLOT_ARMOR as i32).unwrap().equip.as_ref().unwrap().cur_endure();
        assert_eq!(armor, 12_800 - 1_536, "衣服掉 12%");
        let soul = container.get(SLOT_SOUL_LEFT as i32).unwrap().equip.as_ref().unwrap().cur_endure();
        assert_eq!(soul, 88, "武魂上限 100，120 级死亡掉 12% = 12 点");
    }

    #[test]
    fn 耐久掉到零要报坏且不再磨损() {
        let mut container = equip_container();
        container.add(equip_goods(1, 1), SLOT_MAIN_HAND as i32, false).unwrap();
        let first = wear_on_attack(&mut container, 0);
        assert_eq!(first.len(), 1);
        assert!(first[0].broken);
        assert_eq!(first[0].rank_change.after, 0);
        assert!(first[0].rank_change.should_notify());
        // 已经 0 的不再产生事件
        let second = wear_on_attack(&mut container, 0);
        assert!(second.is_empty());
        assert!(is_slot_broken(&container, SLOT_MAIN_HAND));
        assert_eq!(broken_slots(&container), vec![SLOT_MAIN_HAND]);
    }

    #[test]
    fn 修理一件装备写回新上限() {
        let mut goods = equip_goods(1, 12_800);
        goods.equip.as_mut().unwrap().cur_endure = 0;
        let result = repair_goods(&mut goods);
        assert_eq!(result, Some((11_520, 11_520)));
        let block = goods.equip.as_ref().unwrap();
        assert_eq!(block.cur_endure(), 11_520);
        assert_eq!(block.cur_max_endure(), 11_520);
        // 已经满的修不了
        assert_eq!(repair_goods(&mut goods), None);
    }
}
