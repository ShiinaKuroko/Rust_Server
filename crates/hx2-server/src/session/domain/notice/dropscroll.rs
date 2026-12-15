//! 右侧卷轴图标（CDropScrollWnd）的协议封装 —— 「能下发图标」这件事的唯一出口。
//!
//! # 链路（已双向实测）
//!
//! 服务端发 `(5,5)` 动作包：
//!
//! ```text
//! [u16 5][u16 5][u32 uid_low][u32 uid_high][u16 0x105B][u32 nMSGID]...
//! ```
//!
//! 客户端侧：`CActor::OnMessage` → `FireAction` → `CMiscMsgCenter::OnAction`
//! → `ProcessFunctionSet[nMSGID]` → `CWndMgr::OnEvent(199, 事件号, payload, 0)`
//! → `CDropScrollWnd::OnEvent` → `__AddDropItem` / 删除 / 清空。
//!
//! 图标本体是 `Data/Pic/DropScroll/%03d.tga`（`sub_100246D0` 里 sprintf 的格式串），
//! 36×36，从窗口右下角往上堆。
//!
//! # 点击回调
//!
//! 图标被点击时，客户端把 callback 原样当成交互窗口的上行文本发回来（`(5,9)`），
//! 服务端在 `interact.rs` 的 `handle_client_reply` 里收到它。所以 callback 就是
//! 「这个图标被点了应该执行什么」的全部信息 —— 服务端自己定的动词表。
//!
//! # 为什么参数里要 UID
//!
//! 客户端的 `CMiscMsgCenter` 挂在**主角对象**上（`dwActorPoint = g_pGlobal->GetHero()`），
//! 所以这条包的 uid 必须是主角自己的 uid（本服里 = actor_id，高位 0），
//! 发别人的 uid 会被 `ThingTable->Find` 找不到而丢弃。

use std::io;
use std::sync::mpsc::Sender;

use hx2_proto::thing::{
    CMD_ROOT_THING, DROP_SCROLL_CALLBACK_MAX, MISC_MSG_ADD_SCROLL, MISC_MSG_CLEAR_SCROLL,
    MISC_MSG_REMOVE_SCROLL, THING_ACTION_EVENT, THING_MAIN_ACTION,
};

use crate::session::infra::encode_gbk;

/// 组一条「添加图标」包。
///
/// `callback` 是点击后回传给服务端的文本（例如 `"gm"` 或 `"ride"`），
/// 超过 [`DROP_SCROLL_CALLBACK_MAX`] 会被截断；空串表示「点了没反应」。
pub fn build_add(uid_low: u32, uid_high: u32, scroll_id: u32, icon_id: u32, callback: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(12 + callback.len() + 1);
    body.extend_from_slice(&MISC_MSG_ADD_SCROLL.to_le_bytes());
    body.extend_from_slice(&scroll_id.to_le_bytes());
    body.extend_from_slice(&icon_id.to_le_bytes());
    let take = callback.len().min(DROP_SCROLL_CALLBACK_MAX);
    body.extend_from_slice(&callback[..take]);
    body.push(0); // 客户端按 C 字符串读 callback，必须带 NUL。
    wrap(uid_low, uid_high, &body)
}

/// 组一条「按 scrollID 删除图标」包。
pub fn build_remove(uid_low: u32, uid_high: u32, scroll_id: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&MISC_MSG_REMOVE_SCROLL.to_le_bytes());
    body.extend_from_slice(&scroll_id.to_le_bytes());
    wrap(uid_low, uid_high, &body)
}

/// 组一条「清空全部图标」包。
///
/// 客户端那一侧的 `sub_10025320` 不读任何参数，但 body 仍然补到 8 字节：
/// `CMainActionReceiver::OnReceived` 要求整个 body >= 10 字节（uid 8 + 子消息 2），
/// 4 字节的 body 会在接收器那层就被丢掉。
pub fn build_clear(uid_low: u32, uid_high: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&MISC_MSG_CLEAR_SCROLL.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    wrap(uid_low, uid_high, &body)
}

/// 套上 `[root][main][uid_low][uid_high][事件号]` 头。
fn wrap(uid_low: u32, uid_high: u32, body: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(14 + body.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_ACTION.to_le_bytes());
    packet.extend_from_slice(&uid_low.to_le_bytes());
    packet.extend_from_slice(&uid_high.to_le_bytes());
    packet.extend_from_slice(&THING_ACTION_EVENT.to_le_bytes());
    packet.extend_from_slice(body);
    packet
}

/// 常驻的「GM 面板入口」图标：scrollID 0（坐骑兽头是 1，互不冲突）。
pub const SCROLL_ID_GM: u32 = 0;

/// GM 入口的图标编号（`Data/Pic/DropScroll/202.tga`，功能图标区的第一个）。
///
/// 想换成别的样子改这里就行 —— 202..=570 都是 32×32 的功能图标。
pub const SCROLL_ICON_GM: u32 = 202;

/// 点 GM 图标时回传的文本。服务端 `handle_client_reply` 收到未知命令会回 GM 面板，
/// 所以这个串本身不需要特殊处理（`gm` 会被当命令解析，结果仍回到 GM 面板）。
pub const SCROLL_CALLBACK_GM: &str = "gm";

/// 下发一个角色「一上线就该有」的图标。
///
/// 现在只有 GM 面板入口这一张。以后要加常驻图标（任务追踪、活动入口）都从这里发。
pub(crate) fn send_persistent_icons(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: u32,
) -> io::Result<()> {
    send_add(peer, writer, uid, SCROLL_ID_GM, SCROLL_ICON_GM, SCROLL_CALLBACK_GM)
}

/// 加一个图标并投进写队列。
///
/// `callback` 传 UTF-8 文本，这里转 GBK —— 客户端按 GBK 显示/回传。
pub(crate) fn send_add(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: u32,
    scroll_id: u32,
    icon_id: u32,
    callback: &str,
) -> io::Result<()> {
    let callback_gbk = encode_gbk(callback);
    let packet = build_add(uid, 0, scroll_id, icon_id, &callback_gbk);
    crate::session::infra::send_via(writer, &packet)?;
    println!(
        "[{peer}] 场景服 → 图标添加 scroll={scroll_id} icon={icon_id} callback={callback:?} 包长={}",
        packet.len()
    );
    Ok(())
}

/// 删一个图标并投进写队列。
pub(crate) fn send_remove(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: u32,
    scroll_id: u32,
) -> io::Result<()> {
    let packet = build_remove(uid, 0, scroll_id);
    crate::session::infra::send_via(writer, &packet)?;
    println!("[{peer}] 场景服 → 图标删除 scroll={scroll_id} 包长={}", packet.len());
    Ok(())
}

/// 清空全部图标并投进写队列（销毁链路 P3 用）。
#[allow(dead_code)]
pub(crate) fn send_clear(peer: &str, writer: &Sender<Vec<u8>>, uid: u32) -> io::Result<()> {
    let packet = build_clear(uid, 0);
    crate::session::infra::send_via(writer, &packet)?;
    println!("[{peer}] 场景服 → 图标清空 包长={}", packet.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_u16(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }

    fn read_u32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn add_packet_matches_wire_format() {
        let packet = build_add(16, 0, 7, 101, b"gm");
        // 头：root 5 / main 5 / uid 16 / high 0 / 事件 0x105B。
        assert_eq!(read_u16(&packet, 0), 5);
        assert_eq!(read_u16(&packet, 2), 5);
        assert_eq!(read_u32(&packet, 4), 16);
        assert_eq!(read_u32(&packet, 8), 0);
        assert_eq!(read_u16(&packet, 12), 0x105B);
        // body：nMSGID 3 / scroll 7 / icon 101 / callback "gm" + NUL。
        assert_eq!(read_u32(&packet, 14), MISC_MSG_ADD_SCROLL);
        assert_eq!(read_u32(&packet, 18), 7);
        assert_eq!(read_u32(&packet, 22), 101);
        assert_eq!(&packet[26..28], b"gm");
        assert_eq!(packet[28], 0);
        assert_eq!(packet.len(), 29); // 14 + 12 + 2 + 1
    }

    #[test]
    fn remove_packet_carries_scroll_id() {
        let packet = build_remove(16, 0, 7);
        assert_eq!(read_u16(&packet, 12), 0x105B);
        assert_eq!(read_u32(&packet, 14), MISC_MSG_REMOVE_SCROLL);
        assert_eq!(read_u32(&packet, 18), 7);
        assert_eq!(packet.len(), 22);
    }

    #[test]
    fn clear_packet_is_at_least_ten_bytes_after_header() {
        let packet = build_clear(16, 0);
        assert_eq!(read_u32(&packet, 14), MISC_MSG_CLEAR_SCROLL);
        // 整包 22 字节，减 root+main 4 字节后 body 18 >= 接收器要求的 10。
        assert_eq!(packet.len(), 22);
    }
}