//! 通用交互窗口 `(5,9)` 封包构造与下发（HTML 正文与自定义标题栏）。

use std::io;
use std::sync::mpsc::Sender;

use hx2_proto::thing::{CMD_ROOT_THING, THING_MAIN_INTERACT};

use crate::session::infra::{encode_gbk, send_via};

/// `InteractClient!sub_1000EC00` 子类型：0 = HTML 正文，5 = 技能学习窗，6 = 标题栏补丁扩展。
pub const INTERACT_SUBTYPE_HTML: u16 = 0;
pub const INTERACT_SUBTYPE_SKILL_LEARN: u16 = 5;
pub const INTERACT_SUBTYPE_TITLE: u16 = 6;

/// 构造 `(5,9,0) + HTML` 包（无 uid 前缀，`sub_1000EC00` 直接读首 u16 子类型）。
pub fn build_interact_html_packet(html: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(6 + html.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_INTERACT.to_le_bytes());
    packet.extend_from_slice(&INTERACT_SUBTYPE_HTML.to_le_bytes());
    packet.extend_from_slice(html);
    packet
}

/// 构造 `(5,9,6) + [u16 len] + GBK + \0` 标题栏包（`SetWindowTextA` 要求末尾 `\0`）。
pub fn build_interact_title_packet(title_gbk: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(9 + title_gbk.len());
    packet.extend_from_slice(&CMD_ROOT_THING.to_le_bytes());
    packet.extend_from_slice(&THING_MAIN_INTERACT.to_le_bytes());
    packet.extend_from_slice(&INTERACT_SUBTYPE_TITLE.to_le_bytes());
    packet.extend_from_slice(&(title_gbk.len() as u16).to_le_bytes());
    packet.extend_from_slice(title_gbk);
    packet.push(0);
    packet
}

/// 下发交互窗口；`title` 非空时先发标题包再发 HTML 正文。
pub(crate) fn send_interact_html(
    peer: &str,
    title: &str,
    html: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    if !title.is_empty() {
        let title_packet = build_interact_title_packet(&encode_gbk(title));
        send_via(writer, &title_packet)?;
        println!("[{peer}] 场景服 → (5,9,6) 窗口标题「{title}」");
    }
    let packet = build_interact_html_packet(html);
    send_via(writer, &packet)?;
    let head = html.first().copied().unwrap_or(0);
    println!(
        "[{peer}] 场景服 → (5,9) 交互窗口 包长={} 正文={} 字节 首字节={:#04X}",
        packet.len(),
        html.len(),
        head
    );
    Ok(())
}
