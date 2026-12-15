//! 文本编解码：GBK 与 HTML。
//!
//! 客户端只认 GBK，这里是全项目唯一一处编码转换出口。

/// UTF-8 → GBK。
pub fn encode_gbk(text: &str) -> Vec<u8> {
    let (bytes, _, had_errors) = encoding_rs::GBK.encode(text);
    if had_errors {
        println!("[codec] 警告：GBK 编码丢字符，原文 {text:?}");
    }
    bytes.into_owned()
}

/// 上行 payload 是 C 字符串，截到第一个 NUL 之前。
fn trim_c_string(payload: &[u8]) -> &[u8] {
    let end = payload
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(payload.len());
    &payload[..end]
}

/// 把上行 payload 还原成命令串。
///
/// 客户端把面板 HTML 里的 href **按 GBK 原样回传**，所以必须先按 GBK 解；
/// 按 UTF-8 解会让中文变 U+FFFD，再编码回 GBK 就成了画面上的 `&#65533;`。
pub fn payload_to_command(payload: &[u8]) -> String {
    let bytes = trim_c_string(payload);
    if bytes.is_ascii() {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let (text, _, had_errors) = encoding_rs::GBK.decode(bytes);
    if had_errors {
        String::from_utf8_lossy(bytes).into_owned()
    } else {
        text.into_owned()
    }
}
