//! 拆包与调试用的字节小工具（不含业务语义）。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

/// `[u16 root][u16 main][body]` 拆头。
pub(super) fn split_head(packet: &[u8]) -> Option<(u16, u16, &[u8])> {
    if packet.len() < 4 {
        return None;
    }
    let root = u16::from_le_bytes([packet[0], packet[1]]);
    let main_action = u16::from_le_bytes([packet[2], packet[3]]);
    Some((root, main_action, &packet[4..]))
}

/// 从字节串里读一个 NUL 结尾的片段。
pub(super) fn read_c_string(bytes: &[u8], offset: usize, limit: usize) -> String {
    let end = (offset + limit).min(bytes.len());
    if offset >= end {
        return String::new();
    }
    let slice = &bytes[offset..end];
    let stop = slice.iter().position(|byte| *byte == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..stop]).into_owned()
}

pub(super) fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let four = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
}

/// 把可打印 ASCII 抠出来、其余换成点，便于在二进制里找字符串锚点。
pub(super) fn ascii_preview(bytes: &[u8], limit: usize) -> String {
    let shown = bytes.len().min(limit);
    let mut text = String::with_capacity(shown);
    for byte in &bytes[..shown] {
        text.push(if byte.is_ascii_graphic() || *byte == b' ' { *byte as char } else { '.' });
    }
    text
}

pub(super) fn hex_preview(bytes: &[u8], limit: usize) -> String {
    let shown = bytes.len().min(limit);
    let mut text = String::with_capacity(shown * 3);
    for byte in &bytes[..shown] {
        text.push_str(&format!("{byte:02X} "));
    }
    if bytes.len() > shown {
        text.push_str("…");
    }
    text.trim_end().to_string()
}

