//! 新角色出生、初始装备/物品、联调 GM 建角规则与测试装备发放。

use crate::session::domain::item::{CONTAINER_EQUIPMENT, CONTAINER_INVENTORY};
use crate::session::{Config, Database, SGoodsGet_GetSet};

/// 出生点：北郡一（`mapinfor` 的 `staticrelivepoint = 8, 175, 337`）。
pub(crate) const NEW_ACTOR_MAP_ID: i16 = 8;
pub(crate) const NEW_ACTOR_X: i16 = 175;
pub(crate) const NEW_ACTOR_Y: i16 = 337;

/// 调试号（`GMA*`）初始等级。
pub(crate) const DEBUG_ACCOUNT_LEVEL: u8 = 120;

/// 调试装备精炼打包字节：低 2 位凹槽数（3）、高 6 位升级次数（7）。
pub(crate) const DEBUG_EQUIP_SMELT_LEVEL: u8 = (7 << 2) | 3;

const DEBUG_EFFECT_SLOTS: [usize; 9] = [0, 1, 2, 3, 4, 6, 7, 8, 9];
const DEBUG_ARMOUR_EFFECTS: [u16; 9] = [2523, 123, 4319, 2723, 523, 4745, 4210, 4210, 4210];
const DEBUG_OFFENSE_EFFECTS: [u16; 9] = [921, 821, 623, 523, 123, 4901, 619, 619, 619];

/// 建角默认头像索引（`ActorHeadRes.cse` 按职业和性别取首项）。
pub(crate) fn default_face_index(career: u32, sex: u8) -> u8 {
    match (career, sex) {
        (1, 1) => 21,
        (1, 2) => 1,
        (2, 1) => 29,
        (2, 2) => 9,
        (3, 1) => 17,
        (3, 2) => 13,
        (4, 1) => 25,
        (4, 2) => 5,
        _ => 21,
    }
}

/// 解析建角名 GM 调试规则，返回 `(初始等级, 是否发放满级全装)`。
pub(crate) fn parse_gm_create_mode(name: &str) -> (u8, bool) {
    let upper = name.to_ascii_uppercase();
    if upper.starts_with("GMA") {
        return (DEBUG_ACCOUNT_LEVEL, true);
    }
    if let Some(rest) = upper.strip_prefix("GM") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(level) = rest.parse::<u16>() {
                if (1..=120).contains(&level) {
                    return (level as u8, false);
                }
            }
        }
    }
    (1, false)
}

/// 新角色初始物品：3 件 1 级装备（容器 1）+ 50 红 + 50 蓝（容器 2）。
pub(crate) fn starter_goods(profession: u32) -> [(u8, u8, i32, i32); 5] {
    let (cloth, skirt, weapon) = match profession {
        2 => (1903, 1904, 1905),
        3 => (1906, 1907, 1908),
        4 => (1909, 1910, 1911),
        _ => (1900, 1901, 1902),
    };
    let equip = CONTAINER_EQUIPMENT as u8;
    let bag = CONTAINER_INVENTORY as u8;
    [
        (equip, 2, cloth, 1),
        (equip, 3, skirt, 1),
        (equip, 7, weapon, 1),
        (bag, 0, 2000, 50),
        (bag, 1, 2010, 50),
    ]
}

/// 写入新角色初始物品（先删格再插，可重复调用）。
pub(crate) fn grant_starter_goods(database: &mut Database, actor_id: i32, profession: u32) {
    for (container_id, place, goods_id, num) in starter_goods(profession) {
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = goods_id;
        record.lContainerID = container_id;
        record.lPlace = place;
        record.lNum = num as i16;
        record.lCurEndure = 1000;
        record.lCurMaxEndure = 1000;
        let written = hx2_db::goods::delete_slot(database, actor_id, container_id, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("初始物品写库失败 actor={actor_id} goods={goods_id}: {error}");
        }
    }
}

/// 调试号满级装备清单（各职业 112~119 级，战士额外带盾 247）。
pub(crate) fn debug_equipment(career: u32) -> Vec<(u8, i32)> {
    let (helmet, shoulder, armor, leg, belt, cloak, bracer, shoe, weapon) = match career {
        2 => (310, 340, 400, 490, 430, 370, 460, 520, 1257),
        3 => (610, 640, 700, 790, 730, 670, 760, 820, 1307),
        4 => (910, 940, 1000, 1090, 1030, 970, 1060, 1120, 1357),
        _ => (11, 40, 100, 190, 130, 70, 160, 220, 1207),
    };
    let mut slots = vec![
        (0u8, helmet),
        (1, shoulder),
        (2, armor),
        (3, leg),
        (6, 1827),
        (7, weapon),
        (11, shoe),
        (12, bracer),
        (13, belt),
        (14, cloak),
        (15, 1856),
    ];
    if career == 1 {
        slots.push((8, 247));
    }
    slots
}

fn debug_effect_template(kind: u8) -> [u16; 9] {
    match kind {
        6 | 11 | 12 | 15 | 19 => DEBUG_OFFENSE_EFFECTS,
        _ => DEBUG_ARMOUR_EFFECTS,
    }
}

/// 向装备栏写入 +7、已鉴定且带 9 条词条的调试装备。
pub(crate) fn grant_debug_goods(
    database: &mut Database,
    actor_id: i32,
    career: u32,
    config: &Config,
) {
    for (place, goods_id) in debug_equipment(career) {
        let equip = config.goods.get(goods_id).and_then(|prop| prop.equip.as_ref());
        let max_endure = equip
            .map(|equip| equip.durability_max.clamp(1, i32::from(i16::MAX)) as i16)
            .unwrap_or(1000);
        let effects = debug_effect_template(equip.map(|equip| equip.kind).unwrap_or(0));
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = goods_id;
        record.lContainerID = CONTAINER_EQUIPMENT as u8;
        record.lPlace = place;
        record.lNum = 1;
        record.lCurEndure = max_endure;
        record.lCurMaxEndure = max_endure;
        record.lSmeltLevel = DEBUG_EQUIP_SMELT_LEVEL;
        record.lFlag |= hx2_proto::goods::OSS_FLAG_IDENTIFY;
        let mut buffer = [0u8; 26];
        for (index, effect_id) in effects.iter().enumerate() {
            let slot = DEBUG_EFFECT_SLOTS[index];
            buffer[slot * 2] = (effect_id & 0xFF) as u8;
            buffer[slot * 2 + 1] = (effect_id >> 8) as u8;
        }
        record.EffectBuf = buffer;
        let written = hx2_db::goods::delete_slot(database, actor_id, CONTAINER_EQUIPMENT as u8, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("调试装备写库失败 actor={actor_id} goods={goods_id}: {error}");
        }
    }
}

/// 向背包 20~28 格写入词条数 1~9 递增的测试项链（1856）。
pub(crate) fn grant_affix_test_goods(database: &mut Database, actor_id: i32, config: &Config) {
    const TEST_GOODS_ID: i32 = 1856;
    const TEST_FIRST_PLACE: u8 = 20;
    const TEST_SLOTS: [usize; 9] = [0, 1, 2, 3, 4, 7, 8, 9, 10];
    const TEST_EFFECTS: [u16; 9] = [2523, 123, 4319, 2723, 523, 4745, 4210, 4210, 4210];
    let max_endure = config
        .goods
        .get(TEST_GOODS_ID)
        .and_then(|prop| prop.equip.as_ref())
        .map(|equip| equip.durability_max.clamp(1, i32::from(i16::MAX)) as i16)
        .unwrap_or(1000);
    for count in 1..=9usize {
        let place = TEST_FIRST_PLACE + count as u8 - 1;
        let mut record = SGoodsGet_GetSet::default();
        record.lGoodsID = TEST_GOODS_ID;
        record.lContainerID = CONTAINER_INVENTORY as u8;
        record.lPlace = place;
        record.lNum = 1;
        record.lCurEndure = max_endure;
        record.lCurMaxEndure = max_endure;
        let mut buffer = [0u8; 26];
        for (index, effect_id) in TEST_EFFECTS.iter().take(count).enumerate() {
            let slot = TEST_SLOTS[index];
            buffer[slot * 2] = (effect_id & 0xFF) as u8;
            buffer[slot * 2 + 1] = (effect_id >> 8) as u8;
        }
        record.EffectBuf = buffer;
        let written = hx2_db::goods::delete_slot(database, actor_id, CONTAINER_INVENTORY as u8, place)
            .and_then(|_| hx2_db::goods::insert(database, actor_id, &record));
        if let Err(error) = written {
            println!("词条测试装备写库失败 actor={actor_id} 词条数={count}: {error}");
        }
    }
}
