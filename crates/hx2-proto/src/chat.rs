//! 频道聊天协议（`root = 3`，无 main/uid/action 14B 动作头）。
//!
//! 字节布局实证自 `ChatClient.dll`：`sub_10007190` / `sub_1000F8B0` / `sub_100053E0` /
//! `sub_1000FCE0` / `sub_1000FE60` / `sub_10005F90`。
//!
//! 公共 41B 头：`[u8 channel][u32 uid_low][u32 uid_high][32B sender_name]`。
//! 扩展段：
//! - `0` 系统：`[u8 flag][u16 len][text]` -> `44 + len`
//! - `1` 附近 / `5` 世界 / `7` 喇叭：`[u16 len][text]` -> `43 + len`
//! - `2` 私聊：`[32B receiver_name][u16 len][text]` -> `75 + len`
//! - `3` 队伍：`[u32 team_id][u16 len][text]` -> `47 + len`
//! - `4` 氏族：`[u64 clan_id][u16 len][text]` -> `51 + len`

pub const CMD_ROOT_CHAT: u16 = 3;

pub const CHANNEL_SYSTEM: u8 = 0;
pub const CHANNEL_LOCAL: u8 = 1;
pub const CHANNEL_PRIVATE: u8 = 2;
pub const CHANNEL_TEAM: u8 = 3;
pub const CHANNEL_CLAN: u8 = 4;
pub const CHANNEL_WORLD: u8 = 5;
pub const CHANNEL_CUSTOM: u8 = 6;
pub const CHANNEL_HORN: u8 = 7;

pub const CHAT_HEADER_LEN: usize = 41;
pub const CHAT_NAME_LEN: usize = 32;
pub const CHAT_BODY_MIN: usize = 41;
pub const CHAT_BODY_MAX: usize = 2048;
pub const CHAT_TEXT_MAX: usize = 512;

/// 一条频道聊天消息（字符串均保持原始 GBK 字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatPacket {
    pub channel: u8,
    pub sender_uid: u64,
    pub sender_name: Vec<u8>,
    pub receiver_name: Vec<u8>,
    pub team_id: u32,
    pub clan_id: u64,
    pub system_flag: u8,
    pub text: Vec<u8>,
}

impl ChatPacket {
    pub fn system(text: Vec<u8>) -> Self {
        Self {
            channel: CHANNEL_SYSTEM,
            sender_uid: 0,
            sender_name: Vec::new(),
            receiver_name: Vec::new(),
            team_id: 0,
            clan_id: 0,
            system_flag: 0,
            text,
        }
    }

    pub fn simple(channel: u8, sender_uid: u64, sender_name: Vec<u8>, text: Vec<u8>) -> Self {
        Self {
            channel,
            sender_uid,
            sender_name,
            receiver_name: Vec::new(),
            team_id: 0,
            clan_id: 0,
            system_flag: 0,
            text,
        }
    }

    pub fn private(
        sender_uid: u64,
        sender_name: Vec<u8>,
        receiver_name: Vec<u8>,
        text: Vec<u8>,
    ) -> Self {
        Self {
            channel: CHANNEL_PRIVATE,
            sender_uid,
            sender_name,
            receiver_name,
            team_id: 0,
            clan_id: 0,
            system_flag: 0,
            text,
        }
    }
}

/// 解码 `root = 3` 之后的聊天包体。
pub fn decode_chat_body(body: &[u8]) -> Option<ChatPacket> {
    if body.len() < CHAT_BODY_MIN || body.len() > CHAT_BODY_MAX {
        return None;
    }
    let channel = body[0];
    if channel > CHANNEL_HORN {
        return None;
    }
    let uid_low = u32::from_le_bytes(body[1..5].try_into().ok()?);
    let uid_high = u32::from_le_bytes(body[5..9].try_into().ok()?);
    let sender_uid = u64::from(uid_low) | (u64::from(uid_high) << 32);
    let sender_name = read_c_bytes(&body[9..41]);

    let mut packet = ChatPacket {
        channel,
        sender_uid,
        sender_name,
        receiver_name: Vec::new(),
        team_id: 0,
        clan_id: 0,
        system_flag: 0,
        text: Vec::new(),
    };

    match channel {
        CHANNEL_SYSTEM => {
            if body.len() < 44 {
                return None;
            }
            packet.system_flag = body[41];
            let text_len = usize::from(u16::from_le_bytes([body[42], body[43]]));
            if body.len() != 44 + text_len {
                return None;
            }
            packet.text = read_c_bytes(&body[44..44 + text_len]);
        }
        CHANNEL_LOCAL | CHANNEL_WORLD | CHANNEL_HORN => {
            if body.len() < 43 {
                return None;
            }
            let text_len = usize::from(u16::from_le_bytes([body[41], body[42]]));
            if body.len() != 43 + text_len {
                return None;
            }
            packet.text = read_c_bytes(&body[43..43 + text_len]);
        }
        CHANNEL_PRIVATE => {
            if body.len() < 75 {
                return None;
            }
            packet.receiver_name = read_c_bytes(&body[41..73]);
            let text_len = usize::from(u16::from_le_bytes([body[73], body[74]]));
            if body.len() != 75 + text_len {
                return None;
            }
            packet.text = read_c_bytes(&body[75..75 + text_len]);
        }
        CHANNEL_TEAM => {
            if body.len() < 47 {
                return None;
            }
            packet.team_id = u32::from_le_bytes(body[41..45].try_into().ok()?);
            let text_len = usize::from(u16::from_le_bytes([body[45], body[46]]));
            if body.len() != 47 + text_len {
                return None;
            }
            packet.text = read_c_bytes(&body[47..47 + text_len]);
        }
        CHANNEL_CLAN => {
            if body.len() < 51 {
                return None;
            }
            packet.clan_id = u64::from_le_bytes(body[41..49].try_into().ok()?);
            let text_len = usize::from(u16::from_le_bytes([body[49], body[50]]));
            if body.len() != 51 + text_len {
                return None;
            }
            packet.text = read_c_bytes(&body[51..51 + text_len]);
        }
        CHANNEL_CUSTOM => {
            packet.text = body[41..].to_vec();
        }
        _ => return None,
    }
    Some(packet)
}

/// 编码不含 `root` 的聊天包体（文本带结尾 `\0`，总长不超过 `CHAT_BODY_MAX`）。
pub fn encode_chat_body(packet: &ChatPacket) -> Option<Vec<u8>> {
    if packet.channel > CHANNEL_HORN {
        return None;
    }
    let mut text = read_c_bytes(&packet.text);
    if text.len() >= CHAT_TEXT_MAX {
        text.truncate(CHAT_TEXT_MAX - 1);
    }
    let text_len = (text.len() + 1) as u16;

    let mut out = Vec::with_capacity(75 + usize::from(text_len));
    out.push(packet.channel);
    out.extend_from_slice(&(packet.sender_uid as u32).to_le_bytes());
    out.extend_from_slice(&((packet.sender_uid >> 32) as u32).to_le_bytes());
    write_fixed_name(&mut out, &packet.sender_name);

    match packet.channel {
        CHANNEL_SYSTEM => {
            out.push(packet.system_flag);
            out.extend_from_slice(&text_len.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
        }
        CHANNEL_LOCAL | CHANNEL_WORLD | CHANNEL_HORN => {
            out.extend_from_slice(&text_len.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
        }
        CHANNEL_PRIVATE => {
            write_fixed_name(&mut out, &packet.receiver_name);
            out.extend_from_slice(&text_len.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
        }
        CHANNEL_TEAM => {
            out.extend_from_slice(&packet.team_id.to_le_bytes());
            out.extend_from_slice(&text_len.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
        }
        CHANNEL_CLAN => {
            out.extend_from_slice(&packet.clan_id.to_le_bytes());
            out.extend_from_slice(&text_len.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
        }
        CHANNEL_CUSTOM => {
            out.extend_from_slice(&packet.text);
        }
        _ => return None,
    }
    if out.len() > CHAT_BODY_MAX {
        return None;
    }
    Some(out)
}

/// 编码完整发送帧：`[u16 CMD_ROOT_CHAT = 3][chat_body]`。
pub fn encode_chat_frame(packet: &ChatPacket) -> Option<Vec<u8>> {
    let body = encode_chat_body(packet)?;
    let mut frame = Vec::with_capacity(2 + body.len());
    frame.extend_from_slice(&CMD_ROOT_CHAT.to_le_bytes());
    frame.extend_from_slice(&body);
    Some(frame)
}

fn read_c_bytes(slice: &[u8]) -> Vec<u8> {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    slice[..end].to_vec()
}

fn write_fixed_name(out: &mut Vec<u8>, name: &[u8]) {
    let mut buf = [0u8; CHAT_NAME_LEN];
    let stripped_len = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    let copy_len = stripped_len.min(CHAT_NAME_LEN - 1);
    buf[..copy_len].copy_from_slice(&name[..copy_len]);
    out.extend_from_slice(&buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_channels_match_verified_offsets() {
        let cases = vec![
            (ChatPacket::system(b"hello".to_vec()), 44 + 6),
            (
                ChatPacket::simple(CHANNEL_LOCAL, 0x0001_0000_0002, b"Hero".to_vec(), b"hi".to_vec()),
                43 + 3,
            ),
            (
                ChatPacket::private(0x42, b"Alice".to_vec(), b"Bob".to_vec(), b"secret".to_vec()),
                75 + 7,
            ),
            (
                ChatPacket {
                    channel: CHANNEL_TEAM,
                    sender_uid: 7,
                    sender_name: b"Cap".to_vec(),
                    receiver_name: Vec::new(),
                    team_id: 99,
                    clan_id: 0,
                    system_flag: 0,
                    text: b"go".to_vec(),
                },
                47 + 3,
            ),
            (
                ChatPacket {
                    channel: CHANNEL_CLAN,
                    sender_uid: 8,
                    sender_name: b"Boss".to_vec(),
                    receiver_name: Vec::new(),
                    team_id: 0,
                    clan_id: 123456,
                    system_flag: 0,
                    text: b"war".to_vec(),
                },
                51 + 4,
            ),
            (
                ChatPacket::simple(CHANNEL_WORLD, 9, b"Mage".to_vec(), b"wtb".to_vec()),
                43 + 4,
            ),
            (
                ChatPacket::simple(CHANNEL_HORN, 10, b"Rich".to_vec(), b"horn!".to_vec()),
                43 + 6,
            ),
        ];

        for (packet, expected_len) in cases {
            let body = encode_chat_body(&packet).expect("encode");
            assert_eq!(body.len(), expected_len, "channel={} len", packet.channel);
            let decoded = decode_chat_body(&body).expect("decode");
            assert_eq!(decoded, packet);
            let frame = encode_chat_frame(&packet).expect("frame");
            assert_eq!(u16::from_le_bytes([frame[0], frame[1]]), CMD_ROOT_CHAT);
            assert_eq!(&frame[2..], body.as_slice());
        }
    }

    #[test]
    fn rejects_invalid_channel_or_mismatched_length() {
        let mut body = vec![0u8; 43];
        body[0] = 8;
        assert!(decode_chat_body(&body).is_none());

        let mut local = encode_chat_body(&ChatPacket::simple(
            CHANNEL_LOCAL,
            1,
            b"A".to_vec(),
            b"hi".to_vec(),
        ))
        .unwrap();
        local.push(0);
        assert!(decode_chat_body(&local).is_none());
    }
}
