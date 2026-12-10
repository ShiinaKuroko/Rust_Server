//! 物品域常量与个体数据：照 `Common/DGoodsProp.h`（28,806 B）逐条搬。
//!
//! 这一层只有数据和规则，不碰协议也不碰 DB：
//!
//! - 四个大类 `EGOODS`（装备 / 药品 / 物资 / 背包），
//! - 14 个数字属性 `EGOODS_PROP`，
//! - 装备的 20 个位置 / 17 个子类 / 19 种种类 / 4 种用途，
//! - 8+6 个配置位 `EGoods_Config`、3 个绑定位 `EBIND`，
//! - 19 个效果索引 `EIndex_E`（制造 / 升级 / 精炼 / 宝石 / 卡片），
//! - `SOssData_Equip` 的 73 字节个体数据（耐久 / 精炼 / 磨损 / 制造者）。
//!
//! 客户端不跑脚本，物品的一切数值都由服务端算好下发；所以这里的常量是
//! **协议与存档共用的唯一口径**，不要在别处再抄一遍数字。
//!
//! 边界：`EGOODS_PROP` 里的字符串属性（名字 / 制造者）不在这里，
//! 它们直接在 `OssEquip`/`SGoodsGet_GetSet` 的定长数组里。

// 数量与长度上限（DGoodsProp.h 开头的 #define）

pub const EQUIPMENT_MAX_SMELT_LEVEL: u8 = 15;  // 装备最多精炼等级。
/// 装备最大耐久上限值。
///
/// 源码是 `#define EQUIPMENT_WARE_MAX 50000`，而承载它的 `lCurMaxEndure` 是
/// `short`（i16）—— 50000 存进 i16 会截断。这里保留 **i32** 表示这个「上限值」
pub const EQUIPMENT_WARE_MAX: i32 = 50000;  // 本身，和字段类型区分开：比较时 (i16 as i32) 再比，不要直接塞回 i16。
pub const EQUIPMENT_SLOT_MAX: u8 = 3;  // 装备最大凹槽数。
pub const GOODS_TRADE_COUNT_MAX: u8 = 30;  // 物品最大交易次数（-1 表示无限制，所以是 i8 域上的 u8 计数）。
pub const GOODS_NUMBER_MAX: i32 = 65000;  // 物品最大叠加数量。
pub const MAKER_NAME_LEN: usize = 18;  // 制造者名字长度（GBK 字节，不是字符数）。
pub const PACKET_OBJECT_MAXCOUNT: usize = 20;  // 一个角色的包裹栏最大件数。
pub const PACKET_KITBAG_SETPOS: u8 = 44;  // 包裹在数据库里的起始格位（装备占 0-19，包裹占 20-39）。
pub const KITBAG_SIZE_MAX: u8 = 20;  // 单个小背包的容量。
pub const EQUIPMENT_CARDS_STATUS_MAX: usize = 4;  // 装备套卡状态 ID 的最大数量。
pub const PACKET_BAGGOODS_DB_LEN: usize = 388;  // 小背包物品的数据库长度。
pub const MEDICA_EXTEND_BUF_LEN: usize = 16;  // 药品扩展缓冲区长度（抄卷等）。

// EGOODS：四个大类

pub const GOODS_CLASS_EQUIPMENT: u8 = 1;  // 装备。
pub const GOODS_CLASS_MEDICAMENT: u8 = 2;  // 药品（含卷轴 / 宠物胶囊 / 载具）。
pub const GOODS_CLASS_MATERIEL: u8 = 3;  // 物资（材料 / 宝石 / 卡片 / 配方）。
pub const GOODS_CLASS_KITBAG: u8 = 4;  // 背包（小背包本身也是物品）。
pub const GOODS_CLASS_MAX: u8 = 5;  // `enGoods_Max`。

pub fn is_valid_goods_class(class: u8) -> bool {  // 大类是否合法。
    (GOODS_CLASS_EQUIPMENT..GOODS_CLASS_MAX).contains(&class)
}

// 配置表「物品类」列的取值 —— 这是**客户端物品工厂认的类 ID**，不是上面的 EGOODS
//
// 两套值域长得像但语义不同，别混：
// - 上面 `EGOODS`（1 装备 / 2 药品 / 3 物资 / 4 背包）是服务端 `IGoods::GetGoodsClass`
//   与 `AddPropNum` 用的物品大类；
// - 下面这套是客户端按 ID 选类的分派键：ThingClient.dll 物品工厂
//   `0x1000F270` 拿模板 `+0x24` 处的类 ID 分到 `CEquipment / CMedicament /
//   CWarrant / CValuables` 四个类，再调各类 vtable 槽 7 `OnSetPrivateContext`
//   校验数据区长度。
//
// 证据：四张配置表实测「物品类」列 —— `Equipment.cse` = 1、`Medicament.cse` = 2、
// `Warrant.cse` = 3、`Valuables.cse` = 4；四个类的 vtable 槽 7 目标分别是
// `0x10011D50`（要求 108 字节）/ `0x10014640`（41）/ `0x1001C7D0`（36）/
// `0x1001BE80`（36）。

pub const CLIENT_GOODS_CLASS_EQUIPMENT: u8 = 1;  // 客户端物品类：装备（数据区 108 字节）。
pub const CLIENT_GOODS_CLASS_MEDICAMENT: u8 = 2;  // 客户端物品类：药品 / 卷轴 / 宠物胶囊 / 载具（数据区 41 字节）。
pub const CLIENT_GOODS_CLASS_WARRANT: u8 = 3;  // 客户端物品类：凭证（数据区 36 字节）。
pub const CLIENT_GOODS_CLASS_VALUABLES: u8 = 4;  // 客户端物品类：元宝 / 货币（数据区 36 字节）。
pub const CLIENT_GOODS_CLASS_MAX: u8 = 5;  // 客户端物品类上界（不含）。

pub fn is_valid_client_goods_class(class: u8) -> bool {  // 客户端物品类 ID 是否合法。
    (CLIENT_GOODS_CLASS_EQUIPMENT..CLIENT_GOODS_CLASS_MAX).contains(&class)
}

// EGOODS_PROP：14 个数字属性，值即序号

pub const GOODS_PROP_ID: u8 = 0;  // 物品 ID（配置表的主键）。
pub const GOODS_PROP_NAME: u8 = 1;  // 名字（字符串属性，实际走定长字节数组）。
pub const GOODS_PROP_MAKER_NAME: u8 = 2;  // 制造者名字（字符串属性）。
pub const GOODS_PROP_NUMBER: u8 = 3;  // 数量。
pub const GOODS_PROP_BIND_TYPE: u8 = 4;  // 绑定类型（`EBIND` 位）。
pub const GOODS_PROP_TRADE_COUNT: u8 = 5;  // 交易次数。
pub const GOODS_PROP_SURVIVE_TIME: u8 = 6;  // 剩余存在时间（秒）。
pub const GOODS_PROP_SUB_CLASS: u8 = 7;  // 子类（按大类解释：装备→`EquipSub`，药品→`MedicaSub`，物资→`MaterielSub`）。
pub const GOODS_PROP_WARE_CUR: u8 = 8;  // 当前耐久（仅装备）。
pub const GOODS_PROP_WARE_MAX: u8 = 9;  // 最大耐久上限（仅装备）。
pub const GOODS_PROP_SLOT_LEFT: u8 = 10;  // 剩余凹槽（仅装备）。
pub const GOODS_PROP_SMELT_LEVEL: u8 = 11;  // 精炼等级（仅装备，0..=15）。
pub const GOODS_PROP_HAVE_IDENTIFY: u8 = 12;  // 是否已鉴定。
pub const GOODS_PROP_COMM_A_S: u8 = 13;  // 通用附加数值（`CommA_S`）。
pub const GOODS_PROP_MAX: u8 = 14;  // `enGoodsProp_Max`。

pub fn is_equipment_only_prop(prop: u8) -> bool {  // 某个属性是否只对装备有意义。
    matches!(
        prop,
        GOODS_PROP_WARE_CUR
            | GOODS_PROP_WARE_MAX
            | GOODS_PROP_SLOT_LEFT
            | GOODS_PROP_SMELT_LEVEL
            | GOODS_PROP_HAVE_IDENTIFY
    )
}

// EQUIP_POS：20 个装备位

pub const EQUIP_POS_EYE: u8 = 0;  // 眼睛。
pub const EQUIP_POS_NECKLACE_LEFT: u8 = 1;  // 左项链。
pub const EQUIP_POS_MOUTH: u8 = 2;  // 嘴。
pub const EQUIP_POS_BACK: u8 = 3;  // 背部。
pub const EQUIP_POS_GLOVE_LEFT: u8 = 4;  // 左手套。
pub const EQUIP_POS_LEG: u8 = 5;  // 护腿。
pub const EQUIP_POS_WEAPON_MAIN: u8 = 6;  // 主手武器。
pub const EQUIP_POS_RING_1: u8 = 7;  // 戒指 1。
pub const EQUIP_POS_RING_2: u8 = 8;  // 戒指 2。
pub const EQUIP_POS_RING_3: u8 = 9;  // 戒指 3。
pub const EQUIP_POS_RING_4: u8 = 10;  // 戒指 4。
pub const EQUIP_POS_WEAPON_OFF: u8 = 11;  // 副手武器。
pub const EQUIP_POS_SHOE: u8 = 12;  // 鞋子。
pub const EQUIP_POS_GLOVE_RIGHT: u8 = 13;  // 右手套。
pub const EQUIP_POS_BELT: u8 = 14;  // 腰带。
pub const EQUIP_POS_CLOTHES: u8 = 15;  // 衣服。
pub const EQUIP_POS_NECKLACE_RIGHT: u8 = 16;  // 右项链。
pub const EQUIP_POS_HEAD: u8 = 17;  // 头部。
pub const EQUIP_POS_CASUAL_HAT: u8 = 18;  // 休闲帽。
pub const EQUIP_POS_CASUAL_CLOTHES: u8 = 19;  // 休闲衣。
pub const EQUIP_POS_MAX: u8 = 20;  // `enEquipPos_MAX`。

pub fn is_valid_equip_pos(pos: u8) -> bool {  // 装备位是否合法。
    pos < EQUIP_POS_MAX
}

// EQUIP_POS_Client：九宫格广播用的 13 个位置

pub const EQUIP_POS_CLIENT_EYE: u8 = 0;  // 客户端广播位：眼睛。
pub const EQUIP_POS_CLIENT_MOUTH: u8 = 1;  // 客户端广播位：嘴。
pub const EQUIP_POS_CLIENT_BACK: u8 = 2;  // 客户端广播位：背。
pub const EQUIP_POS_CLIENT_GLOVE_LEFT: u8 = 3;  // 客户端广播位：左手套。
pub const EQUIP_POS_CLIENT_LEG: u8 = 4;  // 客户端广播位：护腿。
pub const EQUIP_POS_CLIENT_WEAPON_MAIN: u8 = 5;  // 客户端广播位：主手。
pub const EQUIP_POS_CLIENT_WEAPON_OFF: u8 = 6;  // 客户端广播位：副手。
pub const EQUIP_POS_CLIENT_SHOE: u8 = 7;  // 客户端广播位：鞋。
pub const EQUIP_POS_CLIENT_GLOVE_RIGHT: u8 = 8;  // 客户端广播位：右手套。
pub const EQUIP_POS_CLIENT_CLOTHES: u8 = 9;  // 客户端广播位：衣服。
pub const EQUIP_POS_CLIENT_HEAD: u8 = 10;  // 客户端广播位：头。
pub const EQUIP_POS_CLIENT_CASUAL_HAT: u8 = 11;  // 客户端广播位：休闲帽。
pub const EQUIP_POS_CLIENT_CASUAL_CLOTHES: u8 = 12;  // 客户端广播位：休闲衣。
pub const EQUIP_POS_CLIENT_MAX: u8 = 13;  // 客户端广播位数量。

/// 把服务端的 20 个装备位映射到客户端广播的 13 个位置。
///
/// 项链三格（左/右）与戒指四格在客户端只占一个「背」和一个「衣服」之外的
/// 视觉位，官方 `ST_Equip_Pos_Client_Table` 就是这么压的：
/// 左/右项链都落到「背」之后的槽外——客户端不单独显示项链，
/// 所以这里返回 `None` 表示「不需要广播外观」。
pub fn client_pos_of(server_pos: u8) -> Option<u8> {
    match server_pos {
        EQUIP_POS_EYE => Some(EQUIP_POS_CLIENT_EYE),
        EQUIP_POS_MOUTH => Some(EQUIP_POS_CLIENT_MOUTH),
        EQUIP_POS_BACK => Some(EQUIP_POS_CLIENT_BACK),
        EQUIP_POS_GLOVE_LEFT => Some(EQUIP_POS_CLIENT_GLOVE_LEFT),
        EQUIP_POS_LEG => Some(EQUIP_POS_CLIENT_LEG),
        EQUIP_POS_WEAPON_MAIN => Some(EQUIP_POS_CLIENT_WEAPON_MAIN),
        EQUIP_POS_WEAPON_OFF => Some(EQUIP_POS_CLIENT_WEAPON_OFF),
        EQUIP_POS_SHOE => Some(EQUIP_POS_CLIENT_SHOE),
        EQUIP_POS_GLOVE_RIGHT => Some(EQUIP_POS_CLIENT_GLOVE_RIGHT),
        EQUIP_POS_CLOTHES => Some(EQUIP_POS_CLIENT_CLOTHES),
        EQUIP_POS_HEAD => Some(EQUIP_POS_CLIENT_HEAD),
        EQUIP_POS_CASUAL_HAT => Some(EQUIP_POS_CLIENT_CASUAL_HAT),
        EQUIP_POS_CASUAL_CLOTHES => Some(EQUIP_POS_CLIENT_CASUAL_CLOTHES),
        // 项链 / 腰带 / 戒指：客户端没有独立外观位
        _ => None,
    }
}

// EQUIP_SUB：17 个子类

pub const EQUIP_SUB_HEAD: u8 = 1;  // 头。
pub const EQUIP_SUB_EYE: u8 = 2;  // 眼。
pub const EQUIP_SUB_MOUTH: u8 = 3;  // 嘴。
pub const EQUIP_SUB_NECKLACE: u8 = 4;  // 项链。
pub const EQUIP_SUB_CLOTHES: u8 = 5;  // 衣服。
pub const EQUIP_SUB_BELT: u8 = 6;  // 腰带。
pub const EQUIP_SUB_GLOVE: u8 = 7;  // 手套。
pub const EQUIP_SUB_RING: u8 = 8;  // 戒指。
pub const EQUIP_SUB_LEG: u8 = 9;  // 护腿。
pub const EQUIP_SUB_BACK: u8 = 10;  // 背。
pub const EQUIP_SUB_WEAPON_MAIN: u8 = 11;  // 主手。
pub const EQUIP_SUB_WEAPON_OFF: u8 = 12;  // 副手。
pub const EQUIP_SUB_WEAPON_BOTH: u8 = 13;  // 双手武器。
pub const EQUIP_SUB_SHOE: u8 = 14;  // 鞋。
pub const EQUIP_SUB_CASUAL_HEAD: u8 = 15;  // 休闲头。
pub const EQUIP_SUB_CASUAL_CLOTHES: u8 = 16;  // 休闲衣。
pub const EQUIP_SUB_MAX: u8 = 17;  // `enEquipSub_MAX`。

pub fn is_valid_equip_sub(sub: u8) -> bool {  // 子类是否合法。
    (EQUIP_SUB_HEAD..EQUIP_SUB_MAX).contains(&sub)
}

// EQUIP_KIND：装备种类。
//
// 编号取自 `Equipment.cse` 第 28 列（表头「装备种类」/ 说明行 `EquipKind`）**全表 512 件
// 的实测分布 + 「可装备位置」列的对应关系**，不是原厂 2006 年 HXIIOL 的
// `Common/DGoodsProp.h` 那套 19 种枚举——华夏2（2009）改过编号，原厂枚举除
// 头盔（1）以外全部错位（原厂 6=护腿，实测 6=戒指；原厂 12=双手枪，实测 12=刀）。
// 实测依据：kind 1 异兽盔/位置 0、kind 4 异兽护腿/位置 3、kind 12 紫铜刀/位置 7、
// kind 18 冷铁盾/位置 8、kind 19 白虎★/位置 5，名字族与位置双证一致。
// 5 / 13 / 14 / 16 / 17 在表里 0 件，不定义。

pub const EQUIP_KIND_HELMET: u8 = 1;  // 头盔。位置 0。
pub const EQUIP_KIND_SHOULDER: u8 = 2;  // 护肩。位置 1。
pub const EQUIP_KIND_ARMOR: u8 = 3;  // 铠甲。位置 2。
pub const EQUIP_KIND_LEG: u8 = 4;  // 护腿。位置 3。
pub const EQUIP_KIND_RING: u8 = 6;  // 戒指。位置 6 / 9。
pub const EQUIP_KIND_SHOE: u8 = 7;  // 靴。位置 11。
pub const EQUIP_KIND_BRACER: u8 = 8;  // 护腕。位置 12。
pub const EQUIP_KIND_BELT: u8 = 9;  // 腰带。位置 13。
pub const EQUIP_KIND_CLOAK: u8 = 10;  // 披风。位置 14。
pub const EQUIP_KIND_NECKLACE: u8 = 11;  // 项链。位置 15。
pub const EQUIP_KIND_BLADE: u8 = 12;  // 刀类武器。位置 7。
pub const EQUIP_KIND_AXE: u8 = 15;  // 斧类武器。位置 7。
pub const EQUIP_KIND_SHIELD: u8 = 18;  // 盾。位置 8。
pub const EQUIP_KIND_SOUL: u8 = 19;  // 武魂。位置 5 / 10。
pub const EQUIP_KIND_MAX: u8 = 20;

pub fn is_valid_equip_kind(kind: u8) -> bool {  // 种类是否合法。
    (EQUIP_KIND_HELMET..EQUIP_KIND_MAX).contains(&kind)
}

// EQUIP_PURPOSE：4 种用途

pub const EQUIP_PURPOSE_WEAPON: u8 = 1;  // 武器。
pub const EQUIP_PURPOSE_ARMOUR: u8 = 2;  // 防具。
pub const EQUIP_PURPOSE_ADORN: u8 = 3;  // 饰品。
pub const EQUIP_PURPOSE_PRODUCE: u8 = 4;  // 生产工具。

pub fn equip_kind_purpose(kind: u8) -> Option<u8> {  // 种类 -> 用途。
    match kind {
        EQUIP_KIND_HELMET
        | EQUIP_KIND_SHOULDER
        | EQUIP_KIND_ARMOR
        | EQUIP_KIND_LEG
        | EQUIP_KIND_SHOE
        | EQUIP_KIND_BRACER
        | EQUIP_KIND_BELT
        | EQUIP_KIND_CLOAK
        | EQUIP_KIND_SHIELD => Some(EQUIP_PURPOSE_ARMOUR),
        EQUIP_KIND_RING | EQUIP_KIND_NECKLACE | EQUIP_KIND_SOUL => Some(EQUIP_PURPOSE_ADORN),
        EQUIP_KIND_BLADE | EQUIP_KIND_AXE => Some(EQUIP_PURPOSE_WEAPON),
        _ => None,
    }
}

// 武器 / 护甲 flag 位

pub const WEAPON_FLAG_NO_WEAPON: u32 = 0x0001;  // 不能当武器用（空手）。
pub const WEAPON_FLAG_DIRK: u32 = 0x0002;  // 匕首。
pub const WEAPON_FLAG_SWORD_ONE: u32 = 0x0004;  // 单手剑。
pub const WEAPON_FLAG_SWORD_TWO: u32 = 0x0008;  // 双手剑。
pub const WEAPON_FLAG_AXE_TWO: u32 = 0x0010;  // 双手斧。
pub const WEAPON_FLAG_GUN_TWO: u32 = 0x0020;  // 双手枪。
pub const WEAPON_FLAG_MAGIC_BOOK: u32 = 0x0040;  // 魔法书。

pub const ARMOR_FLAG_NONE: u32 = 0x0001;  // 无护甲。
pub const ARMOR_FLAG_CLOTH: u32 = 0x0002;  // 布甲（F = fabric）。
pub const ARMOR_FLAG_LIGHT: u32 = 0x0004;  // 轻甲（L = light）。
pub const ARMOR_FLAG_HEAVY: u32 = 0x0008;  // 重甲（H = heavy）。

// EMEDICA_SUB：药品子类（1..=300）

pub const MEDICA_SUB_MEDICINE: u16 = 1;  // 普通药品。
pub const MEDICA_SUB_BUILDING_SCROLL: u16 = 2;  // 生产建筑卷轴。
pub const MEDICA_SUB_SUMMON_SCROLL: u16 = 3;  // 召唤怪物卷轴。
pub const MEDICA_SUB_SKILL_LEARN_SCROLL: u16 = 4;  // 技能学习卷轴。
pub const MEDICA_SUB_SCRIBE_LEARN_SCROLL: u16 = 5;  // 抄卷学卷轴。
pub const MEDICA_SUB_SKILL_USE_SCROLL: u16 = 6;  // 技能使用卷轴。
pub const MEDICA_SUB_TELEPORT_SCROLL: u16 = 7;  // 传送卷轴。
pub const MEDICA_SUB_REPAIR_SCROLL: u16 = 8;  // 修理卷轴。
pub const MEDICA_SUB_KITBAG_RENEW: u16 = 9;  // 背包续时。
pub const MEDICA_SUB_UNBIND: u16 = 10;  // 解绑。
pub const MEDICA_SUB_INVITATION: u16 = 11;  // 请贴。
pub const MEDICA_SUB_EQUIP_RENEW: u16 = 12;  // 装备续时。
pub const MEDICA_SUB_PET_CAPSULE: u16 = 13;  // 宠物胶囊。
pub const MEDICA_SUB_FURNITURE_SCROLL: u16 = 14;  // 家具卷轴。
pub const MEDICA_SUB_PET_CARD: u16 = 15;  // 宠物生物卡。
pub const MEDICA_SUB_PET_ITEM_FIRST: u16 = 16;  // 宠物道具子类起点。
pub const MEDICA_SUB_PET_ITEM_LAST: u16 = 23;  // 宠物道具子类终点。
pub const MEDICA_SUB_PET_ITEM_MAX: u16 = 30;  // 宠物道具子类上限。
pub const MEDICA_SUB_VEHICLE_FIRST: u16 = 31;  // 载具子类起点。
pub const MEDICA_SUB_VEHICLE_LAST: u16 = 40;  // 载具子类终点。
pub const MEDICA_SUB_EQUIP_DEGRADE: u16 = 99;  // 装备降级。
pub const MEDICA_SUB_MEMORY_SCROLL_FIRST: u16 = 100;  // 记忆卷轴子类起点。
pub const MEDICA_SUB_HOUSE_DEED: u16 = 101;  // 房契。
pub const MEDICA_SUB_LAND: u16 = 102;  // 土地。
pub const MEDICA_SUB_SOUL_STONE: u16 = 103;  // 灵魂石。
pub const MEDICA_SUB_SOUL_ORB: u16 = 104;  // 灵魂宝珠。
pub const MEDICA_SUB_BOUNDARY_STONE: u16 = 105;  // 界石。
pub const MEDICA_SUB_EXP_DOUBLE_STONE: u16 = 106;  // 经验翻倍石。
pub const MEDICA_SUB_IDENTITY_CARD: u16 = 107;  // 身份卡。
pub const MEDICA_SUB_FASHION_GEM: u16 = 108;  // 时装宝石。
pub const MEDICA_SUB_FASHION_REFINE_STONE: u16 = 109;  // 时装精练石。
pub const MEDICA_SUB_FASHION_CARD: u16 = 110;  // 时装卡片。
pub const MEDICA_SUB_STAR_ORB: u16 = 111;  // 星宝珠。
pub const MEDICA_SUB_RUNE: u16 = 112;  // 符文。
pub const MEDICA_SUB_MEMORY_SCROLL_MAX: u16 = 300;  // 记忆卷轴子类范围上限。

// EMEDICA_TARGET / EMEDICA_UTYPE

pub const MEDICA_TARGET_SELF: u8 = 0;  // 目标：自己。
pub const MEDICA_TARGET_SELF_TILE: u8 = 1;  // 目标：自己所在位置。
pub const MEDICA_TARGET_ACTOR: u8 = 2;  // 目标：指定的人。
pub const MEDICA_TARGET_AREA: u8 = 3;  // 目标：指定区域。

pub const MEDICA_USE_STATUS: u8 = 0;  // 用法：加状态。
pub const MEDICA_USE_SKILL: u8 = 1;  // 用法：放技能。
pub const MEDICA_USE_LUA: u8 = 2;  // 用法：走 Lua。
pub const MEDICA_USE_SPECIAL: u8 = 3;  // 用法：特别处理。

// EMATERIEL_SUB：物资子类

pub const MATERIEL_SUB_MATERIAL: u8 = 1;  // 普通材料。
pub const MATERIEL_SUB_GEM: u8 = 2;  // 宝石。
pub const MATERIEL_SUB_INHERIT_STONE: u8 = 3;  // 属性继承石。
pub const MATERIEL_SUB_CARD: u8 = 4;  // 卡片。
pub const MATERIEL_SUB_RECIPE: u8 = 5;  // 生活技能配方。
pub const MATERIEL_SUB_MAX: u8 = 6;  // `enMaterielSub_MAX`。

// EBIND：3 个绑定位

pub const BIND_TRADE: u8 = 0x01;  // 为 1 表示不可交易 / 拍卖 / 给予 / 邮寄。
pub const BIND_SELL_NPC: u8 = 0x02;  // 为 1 表示不可卖给 NPC。
pub const BIND_CLEAR_NMAP: u8 = 0x04;  // 为 1 表示换图消失。

// EGoods_Config：物品配置位（配置表里的 8 位 + 6 个特殊）

pub const GOODS_CONFIG_HBIND: u32 = 0x0001;  // 获取绑定：获得后不允许交易 / 拍卖 / 给予 / 邮寄。
pub const GOODS_CONFIG_EBIND: u32 = 0x0002;  // 装备绑定：装备后不允许交易 / 拍卖 / 给予 / 邮寄。
pub const GOODS_CONFIG_DESTROY: u32 = 0x0004;  // 不可丢弃销毁。
pub const GOODS_CONFIG_SELL: u32 = 0x0008;  // 不可出售给 NPC。
pub const GOODS_CONFIG_CLEAR_NMAP: u32 = 0x0010;  // 切换地图消失。
pub const GOODS_CONFIG_TIME_TYPE: u32 = 0x0020;  // 存在时间类型（0 游戏时间 / 1 现实时间）。
pub const GOODS_CONFIG_IS_DESTROY: u32 = 0x0040;  // 正在被销毁。
pub const GOODS_CONFIG_LOGOUT_DROP: u32 = 0x0080;  // 下线掉落。
pub const GOODS_CONFIG_NEXT_MAP_DROP: u32 = 0x0100;  // 切换地图掉落（优先于 `CLEAR_NMAP`）。
pub const GOODS_CONFIG_DROP_CALL_LUA: u32 = 0x0200;  // 丢弃时回调 Lua `OnDropGoods`。
pub const GOODS_CONFIG_BIT_MAX: u32 = 0x0800;  // 位配置最大值。
pub const GOODS_CONFIG_PILE: u32 = 0x1000;  // 允许叠放的数量上限。
pub const GOODS_CONFIG_DIE_DROP: u32 = 0x2000;  // 死亡掉落几率（0..=100）。
pub const GOODS_CONFIG_DIE_DESTROY: u32 = 0x4000;  // 死亡销毁几率（百分数）。

// EGoods_Flag：创建物品时指定的标志

pub const GOODS_CREATE_BIND_TRADE: u32 = 0x1;  // 创建时绑定（不可交易）。
pub const GOODS_CREATE_BIND_SELL: u32 = 0x2;  // 创建时不可卖 NPC。
pub const GOODS_CREATE_CLEAR_NMAP: u32 = 0x4;  // 创建时换图消失。

// 装备效果槽（`EffectBuf[26]` 的分解）
//
// 权威来自原厂两处代码：
// - `Common/DHardGlobal.h:77-79` 定死各段长度：制造 3 / 升级 2 / 精炼隐藏 2；
// - `SrcServer/ThingServer/Equipment.cpp:253-257` 定死偏移：0 / 6 / 10 / 14 / 20。
// 宝石与卡片各 3 个由 26 字节总量反推（6 字节一段 = 3 个 WORD）。
//
// | 段 | 偏移 | 字节 | 槽数 | 含义 |
// |---|---|---|---|---|
// | `wEffectAdd`    | 0  | 6 | 3 | 制造效果（基础词条） |
// | `wEffectUpdate` | 6  | 4 | 2 | 升级效果（类型对应前 2 个制造效果） |
// | `wEffectAddH`   | 10 | 4 | 2 | 精炼隐藏属性（**鉴定后**才算数） |
// | `wGemID`        | 14 | 6 | 3 | 宝石（65535 = 未打孔，0 = 已打孔未镶嵌） |
// | `wCradID`       | 20 | 6 | 3 | 卡片 |
//
// 13 个槽 × 2 字节 = 26 字节，正好等于 [`OSS_EQUIP_EFFECT_BUF_LEN`]。
// 每个槽存的是**效果 ID**（`EffectClient.res` 里的 `ID` 字段），0 表示空。
pub const EFFECT_SLOT_MAKE: usize = 0;  // 制造效果起点。
pub const EFFECT_SLOT_MAKE_COUNT: usize = 3;  // 制造效果槽数。
pub const EFFECT_SLOT_UPDATE: usize = EFFECT_SLOT_MAKE + EFFECT_SLOT_MAKE_COUNT;  // 升级效果起点。
pub const EFFECT_SLOT_UPDATE_COUNT: usize = 2;  // 升级效果槽数。
pub const EFFECT_SLOT_REFINE: usize = EFFECT_SLOT_UPDATE + EFFECT_SLOT_UPDATE_COUNT;  // 精炼隐藏属性起点。
pub const EFFECT_SLOT_REFINE_COUNT: usize = 2;  // 精炼隐藏属性槽数。
/// 客户端**实际画精炼词条的那一格**。
///
/// 区间是 5~6 两格，但玩家 2026-11-25 定死「槽 5 是空槽，精炼 +7 只进槽 6」：
/// 客户端按下标染色（i=5 蓝紫 `159,64,255`、i=6 橙 `255,132,0` 即暗金），
/// 填 5 会显示成紫色。**新代码一律写这一格，不要写 `EFFECT_SLOT_REFINE`**。
pub const EFFECT_SLOT_REFINE_DISPLAY: usize = EFFECT_SLOT_REFINE + 1;
pub const EFFECT_SLOT_GEM: usize = EFFECT_SLOT_REFINE + EFFECT_SLOT_REFINE_COUNT;  // 宝石起点。
pub const EFFECT_SLOT_GEM_COUNT: usize = 3;  // 宝石槽数。
pub const EFFECT_SLOT_CARD: usize = EFFECT_SLOT_GEM + EFFECT_SLOT_GEM_COUNT;  // 卡片起点。
pub const EFFECT_SLOT_CARD_COUNT: usize = 3;  // 卡片槽数。
pub const EFFECT_SLOT_MAX: usize = EFFECT_SLOT_CARD + EFFECT_SLOT_CARD_COUNT;  // 效果槽总数（13）。

pub const EFFECT_ID_NONE: u16 = 0;  // 该槽没有效果。
pub const EFFECT_ID_UNPUNCHED: u16 = 0xFFFF;  // 宝石槽专用：还没打孔。

// SOssData_Equip：73 字节个体数据

pub const OSS_EQUIP_LEN: usize = 73;  // 个体数据总长。
pub const OSS_EQUIP_EFFECT_BUF_LEN: usize = 26;  // 效果缓冲区：13 个 WORD 效果槽（制造 3 + 升级 2 + 精炼 2 + 宝石 3 + 卡片 3）。
pub const OSS_EQUIP_ADDITIONAL_BUF_LEN: usize = 16;  // 附加数据缓冲区长度。

pub const OSS_FLAG_BIND: u8 = 0x1;  // `m_lFlag` 的位：已绑定。
pub const OSS_FLAG_IDENTIFY: u8 = 0x2;  // `m_lFlag` 的位：客户端「已绑定」字样开关。
pub const OSS_FLAG_ACTIVE: u8 = 0x4;  // `m_lFlag` 的位：已激活。
pub const OSS_FLAG_SELL_NPC: u8 = 0x8;  // `m_lFlag` 的位：可以卖给 NPC（注意是反义位，0 表示不可以）。

/// `SOssData_Equip`：装备 / 记忆卷轴 / 宠物胶囊等等需要「个体数据」的物品。
///
/// 字段逐个对应 `Common/DGoodsProp.h` 的 `#pragma pack(1)` 结构，73 字节。
/// 名字沿用 C 侧写法（`non_snake_case` 在本 crate 已全局放开）。
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct OssEquip {
    pub reserve: i16,  // 熟练度 8 位 + 保留 2 位 + 卡片槽 2 位 + 精炼等级 4 位。
    pub cur_endure: i16,  // 当前耐久。
    pub cur_max_endure: i16,  // 当前最大耐久上限。
    pub flag: u8,  // `OSS_FLAG_*` 位。
    pub smelt_level: u8,  // 凹槽数量 2 位 + 升级次数 6 位。
    pub trade_count: i8,  // 可在玩家间流通的次数（0..=30，-1 表示无限制）。
    pub survive_time: i32,  // 存在的游戏时间（秒，-1 表示无限制）。
    pub effect_buf: [u8; OSS_EQUIP_EFFECT_BUF_LEN],  // 制造 6 + 升级 4 + 精炼 4 + 宝石 6 + 卡片 6。
    pub maker: [u8; MAKER_NAME_LEN],  // 制造者的名字（GBK，18 字节）。
    pub additional_buf: [u8; OSS_EQUIP_ADDITIONAL_BUF_LEN],  // 附加数据。
}

/// packed 结构不能 derive Debug / PartialEq（derive 会生成字段引用，未对齐），
/// 所以按 73 字节编码逐字节比较；Debug 也只打编码后的字节。
impl core::fmt::Debug for OssEquip {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let encoded = self.encode();
        formatter
            .debug_struct("OssEquip")
            .field("reserve", &self.reserve())
            .field("cur_endure", &self.cur_endure())
            .field("cur_max_endure", &self.cur_max_endure())
            .field("flag", &self.flag())
            .field("bytes", &encoded)
            .finish()
    }
}

impl PartialEq for OssEquip {
    fn eq(&self, other: &Self) -> bool {
        self.encode() == other.encode()
    }
}

impl Eq for OssEquip {}

impl OssEquip {  // 逐字段取值，避免调用点写出未对齐引用（E0793）。
    pub fn reserve(&self) -> i16 {
        let value = self.reserve;
        value
    }

    pub fn cur_endure(&self) -> i16 {
        let value = self.cur_endure;
        value
    }

    pub fn cur_max_endure(&self) -> i16 {
        let value = self.cur_max_endure;
        value
    }

    pub fn flag(&self) -> u8 {
        let value = self.flag;
        value
    }

    pub fn smelt_level(&self) -> u8 {
        let value = self.smelt_level;
        value
    }

    pub fn trade_count(&self) -> i8 {
        let value = self.trade_count;
        value
    }

    pub fn survive_time(&self) -> i32 {
        let value = self.survive_time;
        value
    }
}

impl Default for OssEquip {
    fn default() -> Self {
        Self {
            reserve: 0,
            cur_endure: 0,
            cur_max_endure: 0,
            flag: 0,
            smelt_level: 0,
            trade_count: 0,
            survive_time: 0,
            effect_buf: [0; OSS_EQUIP_EFFECT_BUF_LEN],
            maker: [0; MAKER_NAME_LEN],
            additional_buf: [0; OSS_EQUIP_ADDITIONAL_BUF_LEN],
        }
    }
}

impl OssEquip {
    pub fn proficiency(&self) -> u8 {  // `reserve` 里的熟练度（低 8 位）。
        (self.reserve & 0xFF) as u8
    }

    pub fn reserved_bits(&self) -> u8 {  // `reserve` 里的保留位（第 8-9 位）。
        ((self.reserve >> 8) & 0x03) as u8
    }

    pub fn card_slots(&self) -> u8 {  // `reserve` 里的卡片槽数目（第 10-11 位）。
        ((self.reserve >> 10) & 0x03) as u8
    }

    pub fn refine_level(&self) -> u8 {  // `reserve` 里的精炼等级（高 4 位）。
        ((self.reserve >> 12) & 0x0F) as u8
    }

    pub fn slot_count(&self) -> u8 {  // `smelt_level` 里的凹槽数量（低 2 位）。
        self.smelt_level & 0x03
    }

    pub fn update_count(&self) -> u8 {  // `smelt_level` 里的升级次数（高 6 位）。
        (self.smelt_level >> 2) & 0x3F
    }
    /// 读第 `slot` 个效果槽（0..EFFECT_SLOT_MAX），返回效果 ID。越界当作空槽。
    ///
    /// `EffectBuf` 里每槽是小端 2 字节。packed 结构不能直接取字段引用，
    /// 先整体拷贝一份再按下标读。
    pub fn effect(&self, slot: usize) -> u16 {
        if slot >= EFFECT_SLOT_MAX {
            return EFFECT_ID_NONE;
        }
        let buffer = self.effect_buf;
        let offset = slot * 2;
        u16::from_le_bytes([buffer[offset], buffer[offset + 1]])
    }

    /// 写第 `slot` 个效果槽。越界忽略。
    pub fn set_effect(&mut self, slot: usize, effect_id: u16) {
        if slot >= EFFECT_SLOT_MAX {
            return;
        }
        let mut buffer = self.effect_buf;
        let bytes = effect_id.to_le_bytes();
        buffer[slot * 2] = bytes[0];
        buffer[slot * 2 + 1] = bytes[1];
        self.effect_buf = buffer;
    }

    /// 把所有非空效果槽枚举出来：`(槽号, 效果 ID)`。
    ///
    /// 宝石槽的 EFFECT_ID_UNPUNCHED（65535）跳过，不算效果。
    pub fn effects(&self) -> impl Iterator<Item = (usize, u16)> + '_ {
        (0..EFFECT_SLOT_MAX).filter_map(move |slot| {
            let effect_id = self.effect(slot);
            (effect_id != EFFECT_ID_NONE && effect_id != EFFECT_ID_UNPUNCHED)
                .then_some((slot, effect_id))
        })
    }

    pub fn is_bound(&self) -> bool {  // 是否绑定。
        self.flag & OSS_FLAG_BIND != 0
    }

    pub fn is_bound_display(&self) -> bool {  // 详情页是否显示「已绑定」字样。
        self.flag & OSS_FLAG_IDENTIFY != 0
    }

    pub fn is_active(&self) -> bool {  // 是否已激活。
        self.flag & OSS_FLAG_ACTIVE != 0
    }

    pub fn can_sell_to_npc(&self) -> bool {  // 是否可以卖给 NPC（`0` 表示不可以，注意取反）。
        self.flag & OSS_FLAG_SELL_NPC == 0
    }

    pub fn encode(&self) -> [u8; OSS_EQUIP_LEN] {  // 序列化成 73 字节。
        let mut out = [0u8; OSS_EQUIP_LEN];
        out[0..2].copy_from_slice(&self.reserve.to_le_bytes());
        out[2..4].copy_from_slice(&self.cur_endure.to_le_bytes());
        out[4..6].copy_from_slice(&self.cur_max_endure.to_le_bytes());
        out[6] = self.flag;
        out[7] = self.smelt_level;
        out[8] = self.trade_count as u8;
        out[9..13].copy_from_slice(&self.survive_time.to_le_bytes());
        out[13..39].copy_from_slice(&self.effect_buf);
        out[39..57].copy_from_slice(&self.maker);
        out[57..73].copy_from_slice(&self.additional_buf);
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 从 73 字节解出来。
        if bytes.len() < OSS_EQUIP_LEN {
            return None;
        }
        let mut item = Self::default();
        item.reserve = i16::from_le_bytes([bytes[0], bytes[1]]);
        item.cur_endure = i16::from_le_bytes([bytes[2], bytes[3]]);
        item.cur_max_endure = i16::from_le_bytes([bytes[4], bytes[5]]);
        item.flag = bytes[6];
        item.smelt_level = bytes[7];
        item.trade_count = bytes[8] as i8;
        item.survive_time = i32::from_le_bytes([bytes[9], bytes[10], bytes[11], bytes[12]]);
        item.effect_buf.copy_from_slice(&bytes[13..39]);
        item.maker.copy_from_slice(&bytes[39..57]);
        item.additional_buf.copy_from_slice(&bytes[57..73]);
        Some(item)
    }
}

// 物品唯一 ID（16 字节，不是 UID）

/// `SGoods_ItemID`：物品的**唯一 ID**，16 字节，`#pragma pack(1)`。
///
/// 与 `UID`（`__int64`，8 字节）是两个东西：
/// - `UID` 是运行期的实体句柄，切图 / 重登会变；
/// - 这个 16 字节 ID 是**防复制用的身分证**，跨服跨图不变。
///
/// 布局照 `SrcServer/ThingServer/ExclusiveItemID.h`，
/// 生成逻辑照 `ExclusiveItemID.cpp:60-86`：
/// `chYear = tm_year`（**不是 tm_year + 1900**，2026 年存的是 126）、
/// `chMonth = tm_mon + 1`、流水号是进程内 `static WORD s_wRotatoryID = 1` 自增。
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GoodsItemId {
    pub year: i8,  // 年。注意存的是 `tm_year`（年份 - 1900），不是四位年份。
    pub month: i8,  // 月（1-12）。
    pub day: i8,  // 日。
    pub hour: i8,  // 时。
    pub minute: i8,  // 分。
    pub second: i8,  // 秒。
    pub actor_dbid: u32,  // 第一个拥有者的角色 DBID。
    pub map_id: u16,  // 产生的静态地图 ID。
    pub rotatory_id: u16,  // 流水号（进程内自增，从 1 开始）。
    pub server_id: i8,  // 场景服 ID（`ServerPara.m_dwServerID` 截成 1 字节）。
    pub res_from: i8,  // 产生来源，见 `IOss.h` 的 `ERES_FROM`。
}

pub const GOODS_ITEM_ID_LEN: usize = 16;  // 唯一 ID 长度。

impl Default for GoodsItemId {
    fn default() -> Self {
        Self {
            year: 0,
            month: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            actor_dbid: 0,
            map_id: 0,
            rotatory_id: 0,
            server_id: 0,
            res_from: 0,
        }
    }
}

impl GoodsItemId {
    pub fn is_empty(&self) -> bool {  // 是否全零（未初始化）。
        self.encode().iter().all(|byte| *byte == 0)
    }

    pub fn year_full(&self) -> i32 {  // 四位年份。C 侧存的是 `tm_year`，这里补回 1900 方便打印与入库。
        self.year as i32 + 1900
    }

    pub fn encode(&self) -> [u8; GOODS_ITEM_ID_LEN] {  // 序列化成 16 字节。
        let mut out = [0u8; GOODS_ITEM_ID_LEN];
        out[0] = self.year as u8;
        out[1] = self.month as u8;
        out[2] = self.day as u8;
        out[3] = self.hour as u8;
        out[4] = self.minute as u8;
        out[5] = self.second as u8;
        out[6..10].copy_from_slice(&self.actor_dbid.to_le_bytes());
        out[10..12].copy_from_slice(&self.map_id.to_le_bytes());
        out[12..14].copy_from_slice(&self.rotatory_id.to_le_bytes());
        out[14] = self.server_id as u8;
        out[15] = self.res_from as u8;
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {  // 从 16 字节解出来。
        if bytes.len() < GOODS_ITEM_ID_LEN {
            return None;
        }
        Some(Self {
            year: bytes[0] as i8,
            month: bytes[1] as i8,
            day: bytes[2] as i8,
            hour: bytes[3] as i8,
            minute: bytes[4] as i8,
            second: bytes[5] as i8,
            actor_dbid: u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]),
            map_id: u16::from_le_bytes([bytes[10], bytes[11]]),
            rotatory_id: u16::from_le_bytes([bytes[12], bytes[13]]),
            server_id: bytes[14] as i8,
            res_from: bytes[15] as i8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oss_equip_is_seventy_three_bytes_at_documented_layout() {
        assert_eq!(std::mem::size_of::<OssEquip>(), OSS_EQUIP_LEN);

        let item = OssEquip {
            reserve: 0x1234,
            cur_endure: 100,
            cur_max_endure: 200,
            flag: OSS_FLAG_BIND | OSS_FLAG_IDENTIFY,
            smelt_level: 0b0000_1011,
            trade_count: 5,
            survive_time: -1,
            effect_buf: [0xAB; OSS_EQUIP_EFFECT_BUF_LEN],
            maker: [b'M'; MAKER_NAME_LEN],
            additional_buf: [0xCD; OSS_EQUIP_ADDITIONAL_BUF_LEN],
        };
        let bytes = item.encode();
        assert_eq!(bytes.len(), OSS_EQUIP_LEN);
        assert_eq!(&bytes[0..2], &0x1234i16.to_le_bytes());
        assert_eq!(&bytes[2..4], &100i16.to_le_bytes());
        assert_eq!(&bytes[4..6], &200i16.to_le_bytes());
        assert_eq!(bytes[6], OSS_FLAG_BIND | OSS_FLAG_IDENTIFY);
        assert_eq!(bytes[7], 0b0000_1011);
        assert_eq!(bytes[8], 5);
        assert_eq!(&bytes[9..13], &(-1i32).to_le_bytes());
        assert_eq!(bytes[13], 0xAB);
        assert_eq!(bytes[38], 0xAB);
        assert_eq!(bytes[39], b'M');
        assert_eq!(bytes[56], b'M');
        assert_eq!(bytes[57], 0xCD);
        assert_eq!(bytes[72], 0xCD);

        // 手写序列化必须与真实内存布局一致（只在测试里读一次内存）
        let raw = unsafe {
            std::slice::from_raw_parts((&item as *const OssEquip) as *const u8, OSS_EQUIP_LEN)
        };
        assert_eq!(&bytes[..], raw);

        let decoded = OssEquip::decode(&bytes).expect("应当能解");
        // packed 结构体的宽字段不能取引用（rustc E0793），先按值复制。
        let reserve = decoded.reserve;
        let cur_endure = decoded.cur_endure;
        let cur_max_endure = decoded.cur_max_endure;
        let flag = decoded.flag;
        let smelt_level = decoded.smelt_level;
        let trade_count = decoded.trade_count;
        let survive_time = decoded.survive_time;
        let effect_buf = decoded.effect_buf;
        let maker = decoded.maker;
        let additional_buf = decoded.additional_buf;
        assert_eq!(reserve, 0x1234);
        assert_eq!(cur_endure, 100);
        assert_eq!(cur_max_endure, 200);
        assert_eq!(flag, OSS_FLAG_BIND | OSS_FLAG_IDENTIFY);
        assert_eq!(smelt_level, 0b0000_1011);
        assert_eq!(trade_count, 5);
        assert_eq!(survive_time, -1);
        assert_eq!(effect_buf[0], 0xAB);
        assert_eq!(maker[0], b'M');
        assert_eq!(additional_buf[0], 0xCD);
    }

    #[test]
    fn oss_equip_rejects_short_buffer() {
        assert!(OssEquip::decode(&[0u8; OSS_EQUIP_LEN - 1]).is_none());
        assert!(OssEquip::decode(&[0u8; OSS_EQUIP_LEN]).is_some());
    }

    #[test]
    fn oss_equip_bit_fields_decode_as_documented() {
        let mut item = OssEquip::default();
        assert_eq!(item.proficiency(), 0);
        assert_eq!(item.card_slots(), 0);
        assert_eq!(item.refine_level(), 0);

        // 熟练度 0x12、保留 0b10、卡片槽 0b01、精炼 0xF
        item.reserve = 0xF000u16 as i16 | (0b01 << 10) | (0b10 << 8) | 0x12;
        assert_eq!(item.proficiency(), 0x12);
        assert_eq!(item.reserved_bits(), 0b10);
        assert_eq!(item.card_slots(), 0b01);
        assert_eq!(item.refine_level(), 0xF);

        // 凹槽 0b11（3 个）、升级 0b000101（5 次）
        item.smelt_level = (5 << 2) | 0b11;
        assert_eq!(item.slot_count(), 3);
        assert_eq!(item.update_count(), 5);
    }

    #[test]
    fn oss_effect_slots_round_trip_thirteen_words() {
        let mut item = OssEquip::default();
        assert_eq!(item.effects().count(), 0, "默认装备没有效果");

        // 制造 3 槽、升级 2 槽、精炼 2 槽、宝石 3 槽、卡片 3 槽，共 13 个 WORD = 26 字节。
        item.set_effect(EFFECT_SLOT_MAKE, 100);
        item.set_effect(EFFECT_SLOT_MAKE + 2, 133);
        item.set_effect(EFFECT_SLOT_UPDATE, 2400);
        item.set_effect(EFFECT_SLOT_REFINE, 4740);
        item.set_effect(EFFECT_SLOT_GEM, EFFECT_ID_UNPUNCHED);
        item.set_effect(EFFECT_SLOT_GEM + 1, 5001);
        item.set_effect(EFFECT_SLOT_CARD, 7001);

        assert_eq!(item.effect(EFFECT_SLOT_MAKE), 100);
        assert_eq!(item.effect(EFFECT_SLOT_MAKE + 2), 133);
        assert_eq!(item.effect(EFFECT_SLOT_REFINE), 4740);
        // 越界读回空槽，不 panic。
        assert_eq!(item.effect(EFFECT_SLOT_MAX), EFFECT_ID_NONE);
        item.set_effect(EFFECT_SLOT_MAX, 1234);
        assert_eq!(item.effect(EFFECT_SLOT_MAX), EFFECT_ID_NONE);

        // 未打孔宝石（0xFFFF）不算效果。
        let slots: Vec<usize> = item.effects().map(|(slot, _)| slot).collect();
        assert_eq!(slots, vec![EFFECT_SLOT_MAKE, EFFECT_SLOT_MAKE + 2, EFFECT_SLOT_UPDATE, EFFECT_SLOT_REFINE, EFFECT_SLOT_GEM + 1, EFFECT_SLOT_CARD]);
        let ids: Vec<u16> = item.effects().map(|(_, id)| id).collect();
        assert_eq!(ids, vec![100, 133, 2400, 4740, 5001, 7001]);

        // 26 字节全用满，正好顶到 szMaker 之前。
        assert_eq!(EFFECT_SLOT_MAX * 2, 26);
    }

    #[test]
    fn oss_flag_sell_npc_is_inverted() {
        // 位为 1 表示「可以卖」的语义在 C 注释里是反的：0x4 = 能否出售给 NPC
        // 源码注释「0x4:能否出售给NPC」，实际使用处是 0 表示不能卖。
        let mut item = OssEquip::default();
        assert!(item.can_sell_to_npc(), "flag=0 表示可以卖");
        item.flag = OSS_FLAG_SELL_NPC;
        assert!(!item.can_sell_to_npc(), "flag 置了这一位表示不能卖");
    }

    #[test]
    fn goods_class_and_prop_ranges_are_validated() {
        assert!(is_valid_goods_class(GOODS_CLASS_EQUIPMENT));
        assert!(is_valid_goods_class(GOODS_CLASS_KITBAG));
        assert!(!is_valid_goods_class(0));
        assert!(!is_valid_goods_class(GOODS_CLASS_MAX));

        assert_eq!(GOODS_PROP_MAX, 14);
        assert_eq!(EQUIP_POS_MAX, 20);
        assert_eq!(EQUIP_POS_CLIENT_MAX, 13);
        assert_eq!(EQUIP_SUB_MAX, 17);
        assert_eq!(EQUIP_KIND_MAX, 20);
        assert_eq!(EFFECT_SLOT_MAX, 13);
    }

    #[test]
    fn equip_kind_maps_to_purpose() {
        // 防具：头盔 / 护肩 / 铠甲 / 护腿 / 靴 / 护腕 / 腰带 / 披风 / 盾。
        for kind in [
            EQUIP_KIND_HELMET,
            EQUIP_KIND_SHOULDER,
            EQUIP_KIND_ARMOR,
            EQUIP_KIND_LEG,
            EQUIP_KIND_SHOE,
            EQUIP_KIND_BRACER,
            EQUIP_KIND_BELT,
            EQUIP_KIND_CLOAK,
            EQUIP_KIND_SHIELD,
        ] {
            assert_eq!(equip_kind_purpose(kind), Some(EQUIP_PURPOSE_ARMOUR), "kind={kind}");
        }
        // 饰品：戒指 / 项链 / 武魂。
        for kind in [EQUIP_KIND_RING, EQUIP_KIND_NECKLACE, EQUIP_KIND_SOUL] {
            assert_eq!(equip_kind_purpose(kind), Some(EQUIP_PURPOSE_ADORN), "kind={kind}");
        }
        // 武器：刀 / 斧。
        for kind in [EQUIP_KIND_BLADE, EQUIP_KIND_AXE] {
            assert_eq!(equip_kind_purpose(kind), Some(EQUIP_PURPOSE_WEAPON), "kind={kind}");
        }
        assert_eq!(equip_kind_purpose(0), None);
        assert_eq!(equip_kind_purpose(5), None, "表里 0 件的编号不归任何用途");
        assert_eq!(equip_kind_purpose(EQUIP_KIND_MAX), None);
    }

    #[test]
    fn client_pos_mapping_covers_thirteen_positions() {
        let mut seen = 0;
        for pos in 0..EQUIP_POS_MAX {
            if let Some(client_pos) = client_pos_of(pos) {
                assert!(client_pos < EQUIP_POS_CLIENT_MAX, "pos={pos}");
                seen += 1;
            }
        }
        // 20 个服务端位里，项链 2 格 / 腰带 1 格 / 戒指 4 格不广播 = 7 个跳过
        assert_eq!(seen, EQUIP_POS_CLIENT_MAX);
        assert_eq!(client_pos_of(EQUIP_POS_NECKLACE_LEFT), None);
        assert_eq!(client_pos_of(EQUIP_POS_RING_1), None);
        assert_eq!(client_pos_of(EQUIP_POS_BELT), None);
        assert_eq!(client_pos_of(EQUIP_POS_WEAPON_MAIN), Some(EQUIP_POS_CLIENT_WEAPON_MAIN));
    }

    #[test]
    fn goods_item_id_is_sixteen_bytes_in_source_order() {
        assert_eq!(std::mem::size_of::<GoodsItemId>(), GOODS_ITEM_ID_LEN);

        let id = GoodsItemId {
            // 2026 年 => tm_year = 126
            year: 126,
            month: 11,
            day: 19,
            hour: 21,
            minute: 30,
            second: 45,
            actor_dbid: 0x0000_ABCD,
            map_id: 0x1234,
            rotatory_id: 0x5678,
            server_id: 3,
            res_from: 0x0A,
        };
        let bytes = id.encode();
        assert_eq!(bytes.len(), GOODS_ITEM_ID_LEN);
        assert_eq!(bytes[0], 126);
        assert_eq!(bytes[1], 11);
        assert_eq!(bytes[2], 19);
        assert_eq!(bytes[3], 21);
        assert_eq!(bytes[4], 30);
        assert_eq!(bytes[5], 45);
        assert_eq!(&bytes[6..10], &0x0000_ABCDu32.to_le_bytes());
        assert_eq!(&bytes[10..12], &0x1234u16.to_le_bytes());
        assert_eq!(&bytes[12..14], &0x5678u16.to_le_bytes());
        assert_eq!(bytes[14], 3);
        assert_eq!(bytes[15], 0x0A);

        // 手写序列化必须与真实内存布局一致（只在测试里读一次内存）
        let raw = unsafe {
            std::slice::from_raw_parts((&id as *const GoodsItemId) as *const u8, GOODS_ITEM_ID_LEN)
        };
        assert_eq!(&bytes[..], raw);

        let decoded = GoodsItemId::decode(&bytes).expect("应当能解");
        // packed 结构体的宽字段不能取引用（rustc E0793），先按值复制。
        let year = decoded.year;
        let month = decoded.month;
        let actor_dbid = decoded.actor_dbid;
        let map_id = decoded.map_id;
        let rotatory_id = decoded.rotatory_id;
        let server_id = decoded.server_id;
        let res_from = decoded.res_from;
        assert_eq!(year, 126);
        assert_eq!(decoded.year_full(), 2026);
        assert_eq!(month, 11);
        assert_eq!(actor_dbid, 0x0000_ABCD);
        assert_eq!(map_id, 0x1234);
        assert_eq!(rotatory_id, 0x5678);
        assert_eq!(server_id, 3);
        assert_eq!(res_from, 0x0A);

        assert!(GoodsItemId::default().is_empty());
        assert!(!id.is_empty());
        assert!(GoodsItemId::decode(&[0u8; GOODS_ITEM_ID_LEN - 1]).is_none());
    }
}