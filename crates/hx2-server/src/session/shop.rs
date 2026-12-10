//! 商店窗口（root 5 / main 5 / action **0x1045**）。
//!
//! ## 证据状态：消息号已由客户端反汇编确认，A/B 两个参数待定
//!
//! 2026-11-30 之前的版本按前人伪服写 `0x100D`，**那是错的**：
//! capstone 扫 `TradeClient.dll` 整个 `.text`（376,832 字节）`0x100D` 0 处命中，
//! `0x1045` 6 处命中，全部落在 `sub_1001A970`~`sub_1001B0D0` 这 7 个函数里。
//! `sub_1001B0D0` 是 `CNpcTrade::Register`，注册参数就是 `4165, 3, 0`。
//!
//! 收包侧 `sub_1001AEB0`（`CNpcTrade::OnAction`）读 `[u32 field0][u32 field1][u32 subcmd]`，
//! subcmd 查表 `dword_1007987C`：`[0]` = 打开商店（`sub_1001B280`）。
//!
//! ## 四个参数（2026-12-02 定案）
//!
//! - `field0` / `field1`：NPC 的 8 字节 uid_low / uid_high。开窗后 1 秒起
//!   `CSaleWnd::OnTimer` 用它们查场景对象算距离，>= 10 格就关窗。
//! - **`arg_a` = 容器 ID，`arg_b` = 容器容量**。`sub_1001B280` 把子体前 8 字节原样交给
//!   `sub_1001CF00` → `sub_1001E150(A, B)`，那里用 A 查 `CContainerMgr`、查不到就用
//!   `{id=A, capacity=B}` 新建一个。商店窗口本质就是「一个容器视图」，
//!   和装备栏 / 背包 / 仓库完全同一套控件。
//!
//! 所以「格子为什么空」的答案是：**A/B 一直发的是 NPC uid 和 0** ——
//! 客户端建了一个 0 格的空容器，而 `CContainer::OnUpdate` 会把
//! `slot >= capacity` 的记录整批丢弃。商品得由本模块用 `(5,7,4)` 容器包塞进去。
//!
//! ## 解耦
//!
//! `handle_npc_meet` 先用 [`hx2_config::ShopTable::find`] 判断这个 NPC 是不是商人：
//! 是 ⇒ 走本模块发商店包；不是 ⇒ 仍然发 GM HTML 面板。两套通道互不干扰。

use std::io;
use std::sync::mpsc::Sender;

use hx2_config::ShopEntry;

/// 把客户端 GBK 名字字节解成 UTF-8（截到第一个 NUL）。
///
/// `Thing::name` 存的是 GBK 原样字节（`hx2-world/src/thing.rs:108` 的注释写明了不转码），
/// 而 `npc_shop.res` 里是 UTF-8。两边对齐只能在这里转一次。
pub(crate) fn decode_thing_name(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    if bytes[..end].is_ascii() {
        return String::from_utf8_lossy(&bytes[..end]).into_owned();
    }
    let (text, _, _) = encoding_rs::GBK.decode(&bytes[..end]);
    text.into_owned()
}

/// 给某个连接推「打开商店」包。
///
/// 2026-11-30 按客户端反汇编重写：动作号 **0x1045**（`CNpcTrade::Register` 注册的那个），
/// 不是伪服说的 0x100D。线格式见 [`hx2_proto::shop::encode_npc_trade_open`]。
///
/// `arg_a` = 容器 ID、`arg_b` = 容器容量（见模块头）。正常调用用
/// [`SHOP_CONTAINER_ID`] / [`SHOP_GRID_CAPACITY`]；GM 命令 `shop` 仍可任意组合当旋钮。
pub(crate) fn send_shop_open(
    peer: &str,
    actor_id: i32,
    entry: &ShopEntry,
    npc_uid_low: u32,
    npc_uid_high: u32,
    arg_a: u32,
    arg_b: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let packet =
        hx2_proto::shop::encode_npc_trade_open(actor_id, npc_uid_low, npc_uid_high, arg_a, arg_b);
    super::send_via(writer, &packet)?;
    println!(
        "[{peer}] 场景服 → (5,{}) 商店 open 包长={} 商人「{}」{} 件货 npc_uid={npc_uid_low:08X}/{npc_uid_high:08X} a={arg_a} b={arg_b} 包={:02X?}",
        hx2_proto::shop::ACTION_NPC_TRADE,
        packet.len(),
        entry.name,
        entry.goods.len(),
        packet
    );
    Ok(())
}

/// 商店窗口用的容器 ID。
///
/// 客户端 `sub_1001E150(A, B)` 拿 A 去容器管理器查已有容器
/// （`CContainerMgr` vtable 0x10014428，第 2 槽 = `sub_10004610` 按 id 查找），
/// 查不到就调第 1 槽 = `sub_10004450` 新建：20 字节描述 `{id=A, capacity=B, 0, ?, 1}`
/// 交给 `CContainer::Init`（`sub_10001140` 里 `this[1]=id; this[2]=capacity`）。
///
/// 所以 A 只是「一个容器编号」，和装备栏 1 / 背包 2 / 仓库 3..7 同一命名空间。
///
/// **必须避开 1..7**：hx2-world/src/goods_book.rs:25 的 BOOK_CONTAINER_IDS
/// 就是 [1,2,3,4,5,6,7]（装备栏 16 / 背包 36 / 仓库 5 页 ×10），
/// 服务端每次同步仓库都会往这些 id 发 (5,7,4) 空记录。
/// 2026-12-02 实证：取 4 时客户端确有容器 4（容量 10，来自仓库第 2 页），
/// 我们发的 36 条按 slot >= 10 被 CContainer::OnUpdate 整批丢弃，
/// 紧接着服务端的仓库同步又发 10 条 remove，把窗口彻底清空。
/// 取 8 起才是空闲号段（客户端此时没有 id=8 的容器，会按 {8, 36} 现建）。
pub(crate) const SHOP_CONTAINER_ID: u32 = 8;

/// 商店窗口的格子数：`CGoodsControl` 是 6×6=36（`sub_10011210` 里两重 6 次循环建格）。
///
/// `CContainer::OnUpdate`（`0x10001750`）第一条判断就是
/// `if (slot < 0 || slot >= capacity) { 报错; return; }` —— **整批记录直接丢弃**。
/// 之前 B 一直发 0，等于「0 格容器」，任何记录都越界，所以格子永远是空的。
pub(crate) const SHOP_GRID_CAPACITY: u32 = 36;

/// 商店某格商品实例的 uid_low。
///
/// 商品不进货本、不存档，每次开窗现算。uid 里编码模板 ID 是必须的：
/// 客户端物品对象按 uid 缓存，同一格换商品但 uid 不变时它只更新 auxiliary，
/// 图标会停在上一件物品上（`send_slots_after_drag` 的注释记过同一个坑）。
///
/// **2026-12-04 结论：不要用固定号段。** 原先用 `0x4000_0000 | (模板ID<<10) | 格号`，
/// 客户端把这一段 uid 建成了**另一类物件**（派生对象 vtable `0x62B75AAC`，
/// 与背包物品的 `0x62B76904` 不同）。容器建物品前的门禁
/// `ContainerClient!0x10004100` 要求 `场景查找->vt[6]()->vt[1]() == 4`（物品类），
/// 这一段查到的物件类型编号不是 4 ⇒ 门禁静默返回 0 ⇒ 物品不建、格子全空。
/// 实测该门禁 256 次检查 0 次通过。
///
/// 现在改用稳定哈希（FNV-1a）生成随机段，与背包物品的 uid 形态一致；
/// 高 2 位固定 0，避开 `0x4000_0000` 及以上客户端自用号段。
fn shop_goods_uid(goods_id: i32, slot: u32) -> u32 {
    const FNV_OFFSET_BASIS: u32 = 0x811C_9DC5;
    const FNV_PRIME: u32 = 0x0100_0193;
    let template = (goods_id.max(0) as u32) & 0x3FFF;
    let slot = slot & 0x3FF;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in template
        .to_le_bytes()
        .iter()
        .chain(slot.to_le_bytes().iter())
    {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // 高 2 位清零：避开 0x4000_0000 起的客户端自用号段；再避开 0，0 是删除标记的同义词。
    (hash & 0x3FFF_FFFF) | 1
}

/// 把商人的货架铺进商店容器。
///
/// 顺序不能反：**物品上下文必须先到**。客户端 `CContainer::OnUpdate` 收到记录会立刻
/// 去物件表查这件物品建对象（`sub_10002050`），上下文没到就建不出来，表现为
/// 「格子里有 uid 但画不出图标」。
///
/// 每格发且只发一条：有货发物品 uid，空槽发删除标记（`ContainerRecord::removal`）。
/// 同一 slot 发两条会被客户端当成两次独立更新处理。
pub(crate) fn send_shop_goods(
    config: &hx2_config::Config,
    peer: &str,
    writer: &Sender<Vec<u8>>,
    entry: &ShopEntry,
    uid_high: u32,
    container_id: u32,
    capacity: u32,
) -> io::Result<()> {
    let slots = capacity as usize;
    let mut records = Vec::with_capacity(slots);
    let mut item_count = 0usize;
    for slot in 0..slots {
        let goods_id = entry.goods.get(slot).copied().unwrap_or(0);
        let prop = if goods_id > 0 {
            config.goods.get(goods_id)
        } else {
            None
        };
        let Some(prop) = prop else {
            records.push(hx2_proto::equipment::ContainerRecord::removal(slot as u32));
            continue;
        };
        let uid_low = shop_goods_uid(goods_id, slot as u32);
        // 商品数量固定 1 件（商店是「按件卖」的货架，堆叠数由物品模板自己决定）。
        let goods = hx2_world::Goods::from_prop(
            (uid_low as i64) | ((uid_high as i64) << 32),
            prop,
            1,
        );
        super::container::send_goods_context(config, writer, uid_low, uid_high, &goods)?;
        records.push(hx2_proto::equipment::ContainerRecord {
            uid_low,
            uid_high,
            slot: slot as u32,
            lock: 0,
            auxiliary: 0,
            reserved: 0,
        });
        item_count += 1;
    }
    println!(
        "[{peer}]   商店货架 container_id={container_id} 容量={capacity} 上架={item_count} 件（其余为空槽）"
    );
    super::container::send_container_update(peer, container_id, &records, writer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_thing_name_stops_at_nul_and_decodes_gbk() {
        // 「杂货店掌柜」的 GBK 字节 + 3 个 NUL 填充（客户端名字字段是定长 32）。
        // 首两个字是 D4D3 不是 B2D6 —— 后者解出来是「仓货店掌柜」，
        // 手抄 GBK 极易错一位，改这里前先用 Python 核一遍 `"杂货店掌柜".encode("gbk").hex()`。
        let mut raw = vec![0xD4, 0xD3, 0xBB, 0xF5, 0xB5, 0xEA, 0xD5, 0xC6, 0xB9, 0xF1];
        raw.extend_from_slice(&[0u8; 22]);
        assert_eq!(decode_thing_name(&raw), "杂货店掌柜");
    }

    #[test]
    fn decode_thing_name_keeps_ascii() {
        assert_eq!(decode_thing_name(b"NPC\0\0"), "NPC");
    }

    /// 34 字节 = 14 字节动作头 + 20 字节 body。
    ///
    /// 线格式（全部小端）：
    /// [0..2] u16 root=5 / [2..4] u16 main=5 / [4..12] u64 uid=**自己** /
    /// [12..14] u16 0x1045 /
    /// [14..18] u32 f0=NPC uid_low / [18..22] u32 f1=NPC uid_high /
    /// [22..26] u32 subcmd=0 / [26..30] u32 A / [30..34] u32 B
    ///
    /// 这条测试是「线格式没被改坏」的最小检查，两条约束都由客户端钉死：
    /// 1. 动作号必须落在 [12..14]（和 0x103E 共用 SC_THING_ACTION_HEAD），
    ///    且头里的 u64 必须是自己 —— 0x103E / 0x1047 两条真机验证能通的链路都是 actor_id；
    /// 2. body 必须 >= 20 字节 —— `CNpcTrade::OnAction` 要求总长 >= 12，
    ///    先吞 8 字节 f0/f1、再读 4 字节 subcmd，剩下的当子体；而 handler 0
    ///    自己还要求子体 >= 8。只发 12 字节的 [subcmd][A][B] 会让 f0=subcmd、
    ///    子体长度 0，handler 直接什么都不做（2026-11-30 真机点四次不弹窗）。
    #[test]
    fn shop_open_packet_is_34_bytes_with_1045_action() {
        let packet = hx2_proto::shop::encode_npc_trade_open(15, 0x1122_3344, 0, 7, 0);
        assert_eq!(packet.len(), 34);
        assert_eq!(&packet[0..2], &5u16.to_le_bytes(), "root = 5");
        assert_eq!(&packet[2..4], &5u16.to_le_bytes(), "main = 5");
        assert_eq!(&packet[4..12], &15u64.to_le_bytes(), "uid = 自己");
        assert_eq!(&packet[12..14], &0x1045u16.to_le_bytes(), "动作号 = 0x1045");
        assert_eq!(&packet[14..18], &0x1122_3344u32.to_le_bytes(), "f0 = uid_low");
        assert_eq!(&packet[18..22], &0u32.to_le_bytes(), "f1 = uid_high");
        assert_eq!(&packet[22..26], &0u32.to_le_bytes(), "subcmd = 0 = open");
        assert_eq!(&packet[26..30], &7u32.to_le_bytes(), "arg_a");
        assert_eq!(&packet[30..34], &0u32.to_le_bytes(), "arg_b");
    }
}
