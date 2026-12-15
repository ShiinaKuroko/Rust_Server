//! 地面掉落物：class 6 的 `CBox`（地面口袋），配套「点它 → 弹 4×6 物品列表」。
//!
//! ## 为什么绕了一圈才回到 CBox
//!
//! 2026-11-24 之前一直以为 class 6 的公共上下文包在客户端「进工厂前就被整体丢弃」，
//! 依据是 8 字节短 body 探针逼不出 `CreateThing() : dwThingClassID = 6 Failed!`。
//! 那一轮正交实验（同一次丢弃发 class 6 / class 2 两个包）也确实只有 class 2 显示。
//!
//! 后来用「72 字节 body（少 4 字节 count）」做探针，客户端立刻打出
//! `CreateThing() : dwThingClassID = 6 Failed!` + `can not create uid = ... ThingClassID = 6`
//! ——**包其实到了工厂**，之前 8 字节探针是卡在更前面的长度校验。
//!
//! 真正让盒子「建得出来、画不出来」的是另一处：数据区 `+0x24` 那 8 字节。
//! 参考源码 `SrcClient/ThingClient/Box.cpp:363-424` 与 `.1` 的 `sub_1000BC50` 一致：
//!
//! ```cpp
//! struct SBoxResID { DWORD dwResIDBox; DWORD dwResIDStar; };   // 8 字节
//! resid.dwResIDBox  = m_BoxProp.dwResID;        // 地上那张图
//! resid.dwResIDStar = ClientPara.lStartResID;   // 星星光效，可填 0
//! m_pMapItemView = CreateItem(miStaticObj_Article, (LPCSTR)&resid, 8);
//! ```
//!
//! 我们原来往里填的是**物品 uid**，客户端于是拿 uid 当图 ID 去 `bmp.fsp` 找
//! `{uid}.sfp` —— trace 里那对 `magic image(524292) not exist!` /
//! `static image(...) not exist!` 就是它（524292 = 0x80004 = 物品 uid 的高 32 位）。
//! 现在改成真的图 ID，就能画出来。

use std::sync::atomic::{AtomicI64, Ordering};

/// 掉落盒实体 id 的起点。
///
/// 用 0x06 段：2026-11-24 的实验里 uid = 0x00000000_06009000 的 class 6 包
/// 客户端**静默接受、零报错**，而同一批里 72 字节 body 的包才打 CreateThing Failed
/// —— 说明这一段 uid 的 class 6 能一路进到工厂。
pub const DROP_CHEST_THING_ID_BASE: i64 = 0x0600_0001;

static NEXT_DROP_CHEST_ID: AtomicI64 = AtomicI64::new(DROP_CHEST_THING_ID_BASE);

/// 分配一个新的掉落盒实体 id。进程级单调递增，重启从头来。
///
/// 上限：不回收、不复用。盒子被捡走以后这个 id 就空着，与参考源码
/// `UIDGenerator.cpp:20,64` 的 `dwstRotatoryID_UID` 同语义。
pub fn allocate_drop_chest_id() -> i64 {
    NEXT_DROP_CHEST_ID.fetch_add(1, Ordering::Relaxed)
}

/// 地面物品 uid 低 32 位的发号器。
///
/// **不能用「盒子 id + 格号」派生**：盒子 id 是 +1 递增、格号也是 +1 递增，
/// 于是盒子 N 的第 2 格和盒子 N+1 的第 1 格必然算出同一个值。
/// 2026-11-27 实测就是这个 bug：小红盒子(#7)的物品 uid 0x76000007 与
/// 装备盒子(#6) 第 2 格的 uid 完全相同，客户端按 uid 建容器对象就串了，
/// 表现为「点小红看到 装备 小红 装备」。
///
/// 改成全局单调发号，一格一个，绝不重复。起点 0x0010_0000 躲开小整数 uid。
static NEXT_GROUND_ITEM_UID: AtomicI64 = AtomicI64::new(0x0010_0000);

pub fn allocate_ground_item_uid() -> u32 {
    let serial = NEXT_GROUND_ITEM_UID.fetch_add(1, Ordering::Relaxed);
    0x7000_0000 | ((serial as u32) & 0x0FFF_FFFF)
}

/// 地面掉落物用哪张图 —— 客户端拿这个 ID 去 `Data/Res/bmp.fsp` 里找 `{id}.sfp`。
///
/// `.1` 的物品表**没有**「地上图片」这一列（`Equipment.cse` 92 列里只有物品栏图片），
/// 原厂的 `ResBox.res` / `ResBoxInfo.cse` / `ClientPara` 本机都不存在
/// （`hx2_local_Server` 的 .1/.2、前人伪服的 `Scp/` 都翻过），
/// 所以「哪件物品掉在地上变成哪个图」只能自己定。
///
/// 三张图是用户 2026-11-24 在 `bmp.fsp` 里逐个渲染放大确认过的（语义正好把物品大类分开）：
///   2023 = 31×24 棕红色麻布包裹，斜放 —— 材料（宝石 / 矿石 / 晶石）
///   2024 = 34×27 金棕色皮箱 / 钱袋，斜放 —— 装备
///   2025 = 25×19 打开的木箱，盖子掀开 —— 杂物 / 药水
///
/// 材料这一类物品不在 `Medicament.cse` 里，而在 `Warrant.cse`（凭证表，物品类 3）：
///   `Warrant.cse:8`  → `4000,寒铁矿石,3,1`，描述「工作技能的材料」
///   `Warrant.cse:18` → `4050,月痕晶石,3,3`，描述同上
///   `Warrant.cse:308`→ `19611,完美宝石,3,5`
/// 所以「物品类 3 → 麻布包裹」不是猜的，是这一整类就是材料 / 凭证。
/// 物品类 4（元宝、货币，`Valuables.cse` 只有金币银币铜币点天五件）跟着杂物走。
pub fn drop_box_res_id(goods_class: u8) -> i32 {
    use hx2_proto::goods::{
        CLIENT_GOODS_CLASS_EQUIPMENT, CLIENT_GOODS_CLASS_MEDICAMENT, CLIENT_GOODS_CLASS_WARRANT,
    };
    const CLOTH_BUNDLE: i32 = 2023;  // 材料 / 凭证：棕红麻布包裹
    const LEATHER_BOX: i32 = 2024;   // 装备：金棕皮箱
    const OPEN_CRATE: i32 = 2025;    // 杂物 / 药水：掀盖木箱
    match goods_class {
        CLIENT_GOODS_CLASS_EQUIPMENT => LEATHER_BOX,
        CLIENT_GOODS_CLASS_MEDICAMENT => OPEN_CRATE,
        CLIENT_GOODS_CLASS_WARRANT => CLOTH_BUNDLE,
        _ => OPEN_CRATE,
    }
}

/// 一只掉落盒最多能摆几格。
///
/// 客户端 CTreasureWnd（窗口 135）一页画 2 行 × 3 列 = 6 格。但**容器容量**在客户端那里
/// 等于盒内物品的 uid 高半（见 `container.rs` 的 `DROP_CHEST_ITEM_UID_HIGH`，固定 4），
/// 容量 4 时第 5、6 格就算不下 —— 装进去也显示不出来。所以一盒最多装 4 件，
/// 多出来的由调用方开第二个盒子（GM 丢物品那段已经按这个常量拆盒）。
/// 用户 2026-12-10 定：「一个盒子的掉落不超过 4」。
pub const DROP_CHEST_SLOTS: usize = 4;

/// 掉落盒里的一格：一种物品 + 数量。
///
/// 和背包一个语义：**一格 = 一份**。可叠加的物品（药品 / 材料）一格能放 `pile_max` 件，
/// 不可叠加的（装备）一格只能 1 件 —— 所以「丢三把武器」摆出来是三个格子。
/// 用户 2026-11-27 明确要求：「有堆叠上限的按照每一格堆叠上限来，就和背包一样，
/// 装备这种不可堆叠的，一个盒子里装三个装备那就是占三格」。
#[derive(Debug, Clone)]
pub struct DropItem {
    pub goods_id: i32,
    pub number: i32,
    /// 这件物品在客户端眼里的 8 字节 uid 低半（内容指纹）。打开盒子时要靠它让
    /// 客户端把物品对象建出来（CBox::sub_1000BE70 拿它查本地物品表，查不到
    /// 就自己 CreateItem），所以丢的那一刻就得记下来。
    pub uid_low: u32,
    /// uid 高半 = (map << 16) | 4，见 container.rs 的 goods_uid_high。
    pub uid_high: u32,
    /// 装备的个体数据（73 字节 `SOssData_Equip`）。
    ///
    /// 词条 / 精炼 / 宝石 / 卡片全在 `effect_buf` 里，光靠 `goods_id` 重建出来的是白板，
    /// 所以丢的那一刻必须把整块抄下来，捡回来再贴回新物品上（`pick_up_drop_chest`）。
    /// 药品 / 材料这类没有个体数据的物品是 None。
    pub equip: Option<hx2_proto::goods::OssEquip>,
}

/// 地上一只掉落盒。
///
/// 拾取时按 `goods_id` + `number` 重新放回背包（`GoodsBook::add_counted` 会重新分配 uid），
/// 所以不存原物品的背包 uid —— 客户端那边这个 uid 已经随背包格清空失效了。
#[derive(Debug, Clone)]
#[allow(dead_code)] // owner_actor_id / map_id 现在只填不读；等做归属判定和跨图清理时要用。
pub struct DropChest {
    /// 丢东西的角色。目前不做归属判定（谁都能捡），先留着给后面用。
    pub owner_actor_id: i32,
    pub map_id: i32,
    /// 盒内各格，最多 `DROP_CHEST_SLOTS` 格。空 vec 不该存在（空盒子直接销毁）。
    pub items: Vec<DropItem>,
    /// 落地时刻。超过 `DROP_CHEST_LIFETIME` 没人理就自动消失；
    /// 被打开时重置（用户 2026-11-26：「触发拾取时要停止计时」）。
    pub dropped_at: std::time::Instant,
}

/// 便捷构造：一只盒子只装一格（测试辅助）。
#[cfg(test)]
impl DropChest {
    pub fn single(
        owner_actor_id: i32,
        map_id: i32,
        goods_id: i32,
        number: i32,
        uid_low: u32,
        uid_high: u32,
        equip: Option<hx2_proto::goods::OssEquip>,
    ) -> Self {
        Self {
            owner_actor_id,
            map_id,
            items: vec![DropItem {
                goods_id,
                number,
                uid_low,
                uid_high,
                equip,
            }],
            dropped_at: std::time::Instant::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_chest_ids_are_in_box_segment_and_increasing() {
        let first = allocate_drop_chest_id();
        let second = allocate_drop_chest_id();
        assert!(second > first, "第二个必须更大");
        // class 6 的 CBox 用 0x06 段（实测客户端接受），不要落进 0x0201 怪物段
        assert!((0x0600_0000..0x0601_0000).contains(&first), "掉落盒要在 0x06 段");
        assert!(first >= DROP_CHEST_THING_ID_BASE);
    }

    /// 三张图各自对应一个物品大类，且互不相同（否则地上分不出是什么）。
    #[test]
    fn drop_box_res_id_maps_each_goods_class_to_its_own_picture() {
        use hx2_proto::goods::{
            CLIENT_GOODS_CLASS_EQUIPMENT, CLIENT_GOODS_CLASS_MEDICAMENT, CLIENT_GOODS_CLASS_VALUABLES,
            CLIENT_GOODS_CLASS_WARRANT,
        };
        let equip = drop_box_res_id(CLIENT_GOODS_CLASS_EQUIPMENT);
        let medic = drop_box_res_id(CLIENT_GOODS_CLASS_MEDICAMENT);
        let warrant = drop_box_res_id(CLIENT_GOODS_CLASS_WARRANT);
        let valuables = drop_box_res_id(CLIENT_GOODS_CLASS_VALUABLES);
        assert_eq!(equip, 2024, "装备 = 金棕皮箱");
        assert_eq!(medic, 2025, "药品 = 掀盖木箱");
        assert_eq!(warrant, 2023, "材料 / 凭证 = 麻布包裹");
        assert_eq!(valuables, 2025, "元宝跟着杂物走");
        assert_ne!(equip, medic);
        assert_ne!(equip, warrant);
        assert_ne!(medic, warrant);
    }
}