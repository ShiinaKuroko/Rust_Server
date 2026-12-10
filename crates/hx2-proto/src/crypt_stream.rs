//! 通讯加密：流层（`CStreamEncrypter`）与整包层（`MEncrypter`）。
//!
//! 依据（逐行对照，客户端是唯一契约）：
//!   `SrcServer/SocketSystem/STREAMENCRYPT/StreamEncrypter.cpp:31-114`（Encrypt）、`:121-187`（Decrypt）
//!   `SrcServer/SocketSystem/STREAMENCRYPT/MEncrypter.cpp:50-94`（Encrypt）、`:103-170`（Decrypt）、`:174-183`（CRC）
//!   `SrcServer/SocketSystem/EncryptHelper.cpp:23-38`（强：`new MEncrypter` + DES key）、
//!   `:41-65`（弱：`new CStreamEncrypter(FALSE)` + key `[38,95,13,49]`）
//!
//! 两个方向的形状**不一样**，这是最容易搞错的地方：
//!   - 客户端 → 服务端（强）：`[8 字节 DES 头][圆整到 4 字节的正文]`，正文由 `MEncrypter` 内部的
//!     `CStreamEncrypter`（默认构造 = `ROUND_UP_4BYTES = TRUE`）加密，所以一定圆整。
//!   - 服务端 → 客户端（弱）：只有正文，`CStreamEncrypter(FALSE)`，不圆整、无 DES 头、无 CRC；
//!     尾部不足 4 字节走逐字节分支。
//!
//! 全部核心函数都是 `const fn`，正确性由本文件末尾的编译期断言保证（本机无链接器，
//! `cargo test` 不可用；`cargo build` 是当前唯一能自动执行检查的途径）。

use crate::crypt::{des_decrypt_block, des_encrypt_block};

/// 弱加密（服务端 → 客户端）的 4 字节流密钥：`EncryptHelper.cpp:54-57`。
pub const STREAM_KEY_SERVER_TO_CLIENT: [u8; 4] = [0x26, 0x5F, 0x0D, 0x31];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoError {
    /// 包不足 8 字节，连 DES 头都放不下。
    PacketTooShort,
    /// 输出缓冲区不够。
    BufferTooSmall,
    /// 密文正文不是 4 字节的倍数（`CStreamEncrypter(TRUE)` 解密时必然报错）。
    BodyNotAligned,
    /// 头部声明长度与密文长度不符。
    LengthMismatch,
    /// `byFlag` 没有严格递增（放重放）。
    FlagNotIncremented,
    /// CRC 与正文不符。
    ChecksumMismatch,
}

const fn pad4(length: usize) -> usize {
    (length + 3) & !3
}

/// 4 字节块变换，对应内联汇编 `ror eax, cl` / `xor eax, lValue`。
/// x86 的 `ror/rol` 把 CL 掩到 5 位，等价于对 32 位取 `count % 32`，即 Rust 的 rotate。
const fn stream_word(value: u32, key_value: u32, count: u32, decrypt: bool) -> u32 {
    if decrypt {
        (value ^ key_value).rotate_left(count)
    } else {
        value.rotate_right(count) ^ key_value
    }
}

/// 尾部单字节变换（`ROUND_UP_4BYTES = FALSE` 分支），对应 `ror al, cl` / `xor al, cl`。
const fn stream_byte(value: u8, key_byte: u8, decrypt: bool) -> u8 {
    if decrypt {
        (value ^ key_byte).rotate_left(key_byte as u32)
    } else {
        value.rotate_right(key_byte as u32) ^ key_byte
    }
}

/// `CStreamEncrypter::Encrypt/Decrypt` 的等价实现，作用于定长数组。
///
/// 与 C 的差异只有一个：C 在 `ROUND_UP_4BYTES = TRUE` 且尾部不足 4 字节时，会把
/// **缓冲区之后的越界字节**一并卷进密文块（`memcpy` 到 `lTemp` 后其实没用，汇编读的是
/// `[inBuffer]`）。接收方按 `wLen` 截断、CRC 也只覆盖 `wLen`，所以那些填充字节从不被使用；
/// 本实现统一补 0，语义等价且可复现。
pub const fn stream_crypt<const N: usize>(input: [u8; N], key: [u8; 4], decrypt: bool) -> [u8; N] {
    let key_value = u32::from_le_bytes(key);
    let mut out = input;
    let mut offset = 0;
    let mut flag = 0;
    while offset + 4 <= N {
        let word = u32::from_le_bytes([
            out[offset],
            out[offset + 1],
            out[offset + 2],
            out[offset + 3],
        ]);
        let bytes = stream_word(word, key_value, key[flag] as u32, decrypt).to_le_bytes();
        out[offset] = bytes[0];
        out[offset + 1] = bytes[1];
        out[offset + 2] = bytes[2];
        out[offset + 3] = bytes[3];
        offset += 4;
        flag = (flag + 1) & 3;
    }
    let tail_start = offset;
    while offset < N {
        out[offset] = stream_byte(out[offset], key[offset - tail_start], decrypt);
        offset += 1;
    }
    out
}

/// `MEncrypter::CalculateCRC`：每 4 字节当 u32 累加，取最低字节。
pub const fn calculate_crc(input: &[u8]) -> u8 {
    let mut total: u32 = 0;
    let mut offset = 0;
    while offset + 4 <= input.len() {
        total = total.wrapping_add(u32::from_le_bytes([
            input[offset],
            input[offset + 1],
            input[offset + 2],
            input[offset + 3],
        ]));
        offset += 4;
    }
    (total & 0xFF) as u8
}

/// `MEncrypter::Encrypt`：把 `body` 加密封进 `out`，返回整包长度（`8 + pad4(body.len())`）。
///
/// 与 C 的差异：C 用 `rand()%256` 自己生成 4 字节流密钥；这里由调用方传入，
/// 让加密过程变成纯函数、可编译期验证。服务端只负责解密该方向，此函数用于对照测试。
pub const fn encrypt_client_packet(
    schedule: &[u32; 32],
    body: &[u8],
    stream_key: [u8; 4],
    by_flag: u8,
    out: &mut [u8],
) -> Result<usize, CryptoError> {
    let body_len = body.len();
    let padded_len = pad4(body_len);
    let total_len = 8 + padded_len;
    if out.len() < total_len {
        return Err(CryptoError::BufferTooSmall);
    }

    let header_plain = [
        stream_key[0],
        stream_key[1],
        stream_key[2],
        stream_key[3],
        calculate_crc(body),
        by_flag,
        (body_len & 0xFF) as u8,
        ((body_len >> 8) & 0xFF) as u8,
    ];
    let header = des_encrypt_block(schedule, &header_plain);

    let mut index = 0;
    while index < 8 {
        out[index] = header[index];
        index += 1;
    }

    let key_value = u32::from_le_bytes(stream_key);
    let mut offset = 0;
    let mut flag = 0;
    while offset < padded_len {
        let mut word_bytes = [0u8; 4];
        let mut inner = 0;
        while inner < 4 {
            let position = offset + inner;
            word_bytes[inner] = if position < body_len { body[position] } else { 0 };
            inner += 1;
        }
        let word = u32::from_le_bytes(word_bytes);
        let bytes = stream_word(word, key_value, stream_key[flag] as u32, false).to_le_bytes();
        out[8 + offset] = bytes[0];
        out[8 + offset + 1] = bytes[1];
        out[8 + offset + 2] = bytes[2];
        out[8 + offset + 3] = bytes[3];
        offset += 4;
        flag = (flag + 1) & 3;
    }

    Ok(total_len)
}

/// `MEncrypter::Decrypt`：解开一个 C→S 整包，返回 (明文长度, 本包 byFlag)。
///
/// `last_flag` 是同一个连接上收到过的上一个 `byFlag`（新连接传 0xFF 表示"期待 0"，
/// 或传 `by_flag - 1`）。
pub const fn decrypt_client_packet(
    schedule: &[u32; 32],
    packet: &[u8],
    last_flag: u8,
    out: &mut [u8],
) -> Result<(usize, u8), CryptoError> {
    if packet.len() < 8 {
        return Err(CryptoError::PacketTooShort);
    }

    let header = des_decrypt_block(
        schedule,
        &[
            packet[0], packet[1], packet[2], packet[3],
            packet[4], packet[5], packet[6], packet[7],
        ],
    );
    let body_len = u16::from_le_bytes([header[6], header[7]]) as usize;
    let stream_key = [header[0], header[1], header[2], header[3]];
    let by_flag = header[5];

    let cipher_len = packet.len() - 8;
    if cipher_len % 4 != 0 {
        return Err(CryptoError::BodyNotAligned);
    }
    if cipher_len < pad4(body_len) {
        return Err(CryptoError::LengthMismatch);
    }
    if out.len() < body_len {
        return Err(CryptoError::BufferTooSmall);
    }

    let flag_ok = if by_flag == 0 {
        last_flag == 255
    } else {
        by_flag.wrapping_sub(last_flag) == 1
    };
    if !flag_ok {
        return Err(CryptoError::FlagNotIncremented);
    }

    let key_value = u32::from_le_bytes(stream_key);
    let mut offset = 0;
    let mut flag = 0;
    while offset + 4 <= cipher_len {
        let word = u32::from_le_bytes([
            packet[8 + offset],
            packet[8 + offset + 1],
            packet[8 + offset + 2],
            packet[8 + offset + 3],
        ]);
        let bytes = stream_word(word, key_value, stream_key[flag] as u32, true).to_le_bytes();
        let mut inner = 0;
        while inner < 4 {
            let position = offset + inner;
            if position < body_len {
                out[position] = bytes[inner];
            }
            inner += 1;
        }
        offset += 4;
        flag = (flag + 1) & 3;
    }

    let mut total: u32 = 0;
    let mut crc_offset = 0;
    while crc_offset + 4 <= body_len {
        total = total.wrapping_add(u32::from_le_bytes([
            out[crc_offset],
            out[crc_offset + 1],
            out[crc_offset + 2],
            out[crc_offset + 3],
        ]));
        crc_offset += 4;
    }
    if (total & 0xFF) as u8 != header[4] {
        return Err(CryptoError::ChecksumMismatch);
    }

    Ok((body_len, by_flag))
}

/// 服务端 → 客户端：`CStreamEncrypter(FALSE)` 弱加密，无 DES 头、无 CRC、不圆整。
pub const fn encrypt_server_body(body: &[u8], out: &mut [u8]) -> Result<usize, CryptoError> {
    if out.len() < body.len() {
        return Err(CryptoError::BufferTooSmall);
    }
    let key_value = u32::from_le_bytes(STREAM_KEY_SERVER_TO_CLIENT);
    let length = body.len();
    let mut offset = 0;
    let mut flag = 0;
    while offset + 4 <= length {
        let word = u32::from_le_bytes([
            body[offset],
            body[offset + 1],
            body[offset + 2],
            body[offset + 3],
        ]);
        let bytes = stream_word(
            word,
            key_value,
            STREAM_KEY_SERVER_TO_CLIENT[flag] as u32,
            false,
        )
        .to_le_bytes();
        out[offset] = bytes[0];
        out[offset + 1] = bytes[1];
        out[offset + 2] = bytes[2];
        out[offset + 3] = bytes[3];
        offset += 4;
        flag = (flag + 1) & 3;
    }
    let tail_start = offset;
    while offset < length {
        out[offset] = stream_byte(
            body[offset],
            STREAM_KEY_SERVER_TO_CLIENT[offset - tail_start],
            false,
        );
        offset += 1;
    }
    Ok(length)
}

// ---------------------------------------------------------------------------
// 编译期验证（向量全部由 temp/verify_stream.py、temp/verify_packet.py 独立算出）
// ---------------------------------------------------------------------------

const TEST_SCHEDULE: [u32; 32] = crate::crypt::des_key_schedule(&crate::crypt::DES_KEY_HX2);

const S2C_16: [u8; 16] = stream_crypt(
    [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F],
    STREAM_KEY_SERVER_TO_CLIENT,
    false,
);
const _: () = assert!(
    S2C_16[0] == 0x22 && S2C_16[1] == 0x57 && S2C_16[2] == 0x01 && S2C_16[3] == 0x31
        && S2C_16[4] == 0x2E && S2C_16[5] == 0x55 && S2C_16[6] == 0x01 && S2C_16[7] == 0x3F
        && S2C_16[8] == 0x76 && S2C_16[9] == 0x07 && S2C_16[10] == 0x4D && S2C_16[11] == 0x79
        && S2C_16[12] == 0xA1 && S2C_16[13] == 0x58 && S2C_16[14] == 0x8B && S2C_16[15] == 0x37,
    "流层 16 字节加密向量不匹配"
);

const S2C_10: [u8; 10] = stream_crypt(
    [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19],
    STREAM_KEY_SERVER_TO_CLIENT,
    false,
);
const _: () = assert!(
    S2C_10[0] == 0x62 && S2C_10[1] == 0x17 && S2C_10[2] == 0x41 && S2C_10[3] == 0x71
        && S2C_10[4] == 0x0E && S2C_10[5] == 0x75 && S2C_10[6] == 0x21 && S2C_10[7] == 0x1F
        && S2C_10[8] == 0x46 && S2C_10[9] == 0x6D,
    "流层 10 字节加密向量不匹配（尾部单字节分支）"
);

const S2C_3: [u8; 3] = stream_crypt([0xAA, 0xBB, 0xCC], STREAM_KEY_SERVER_TO_CLIENT, false);
const _: () = assert!(
    S2C_3[0] == 0x8C && S2C_3[1] == 0x28 && S2C_3[2] == 0x6B,
    "流层 3 字节加密向量不匹配（纯尾部单字节）"
);

const S2C_10_ROUND_TRIP: [u8; 10] = stream_crypt(S2C_10, STREAM_KEY_SERVER_TO_CLIENT, true);
const _: () = assert!(
    S2C_10_ROUND_TRIP[0] == 0x10 && S2C_10_ROUND_TRIP[1] == 0x11
        && S2C_10_ROUND_TRIP[2] == 0x12 && S2C_10_ROUND_TRIP[3] == 0x13
        && S2C_10_ROUND_TRIP[4] == 0x14 && S2C_10_ROUND_TRIP[5] == 0x15
        && S2C_10_ROUND_TRIP[6] == 0x16 && S2C_10_ROUND_TRIP[7] == 0x17
        && S2C_10_ROUND_TRIP[8] == 0x18 && S2C_10_ROUND_TRIP[9] == 0x19,
    "流层解密未还原明文"
);

const _: () = assert!(calculate_crc(&[]) == 0x00, "空输入 CRC 应为 0");
const _: () = assert!(calculate_crc(&[1, 2, 3]) == 0x00, "不足 4 字节 CRC 应为 0");
const _: () = assert!(calculate_crc(&[1, 2, 3, 4]) == 0x01, "4 字节 CRC 不匹配");
const _: () = assert!(calculate_crc(&[1, 2, 3, 4, 5]) == 0x01, "5 字节 CRC 不匹配");

const TEST_BODY: [u8; 10] = [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19];
const TEST_STREAM_KEY: [u8; 4] = [0x2A, 0x7F, 0x01, 0xC3];

const fn build_packet() -> [u8; 20] {
    let mut buffer = [0u8; 20];
    let result = encrypt_client_packet(&TEST_SCHEDULE, &TEST_BODY, TEST_STREAM_KEY, 0x05, &mut buffer);
    match result {
        Ok(20) => buffer,
        _ => [0u8; 20],
    }
}
const TEST_PACKET: [u8; 20] = build_packet();
const _: () = assert!(
    TEST_PACKET[0] == 0x7B && TEST_PACKET[1] == 0xE1 && TEST_PACKET[2] == 0xBB && TEST_PACKET[3] == 0x12
        && TEST_PACKET[4] == 0x7C && TEST_PACKET[5] == 0x3A && TEST_PACKET[6] == 0x62 && TEST_PACKET[7] == 0x90
        && TEST_PACKET[8] == 0xAE && TEST_PACKET[9] == 0xBB && TEST_PACKET[10] == 0x05 && TEST_PACKET[11] == 0x87
        && TEST_PACKET[12] == 0x02 && TEST_PACKET[13] == 0x55 && TEST_PACKET[14] == 0x2D && TEST_PACKET[15] == 0xED
        && TEST_PACKET[16] == 0xA6 && TEST_PACKET[17] == 0x73 && TEST_PACKET[18] == 0x01 && TEST_PACKET[19] == 0xC3,
    "整包加密向量不匹配（DES 头 + 圆整正文）"
);

const fn round_trip_body() -> [u8; 10] {
    let mut buffer = [0u8; 10];
    let result = decrypt_client_packet(&TEST_SCHEDULE, &TEST_PACKET, 0x04, &mut buffer);
    match result {
        Ok((10, 0x05)) => buffer,
        _ => [0u8; 10],
    }
}
const TEST_BODY_BACK: [u8; 10] = round_trip_body();
const _: () = assert!(
    TEST_BODY_BACK[0] == 0x10 && TEST_BODY_BACK[1] == 0x11 && TEST_BODY_BACK[2] == 0x12
        && TEST_BODY_BACK[3] == 0x13 && TEST_BODY_BACK[4] == 0x14 && TEST_BODY_BACK[5] == 0x15
        && TEST_BODY_BACK[6] == 0x16 && TEST_BODY_BACK[7] == 0x17 && TEST_BODY_BACK[8] == 0x18
        && TEST_BODY_BACK[9] == 0x19,
    "整包解密未还原明文或 byFlag 不对"
);

const _: () = {
    let mut buffer = [0u8; 10];
    match decrypt_client_packet(&TEST_SCHEDULE, &TEST_PACKET, 0x03, &mut buffer) {
        Err(CryptoError::FlagNotIncremented) => {}
        _ => panic!("byFlag 不递增时必须报 FlagNotIncremented"),
    }
};

// 注意：CRC 只取累加和的低 8 位，非常弱。实测把密文第 0 字节整字节翻转后，
// 解密出的正文只有高位字节变化，低字节仍是 0x10，CRC 依旧通过（0x24）。
// 必须改到会落到最低字节的位置（这里是密文第 10 字节）才触发校验失败。
const _: () = {
    let mut broken = TEST_PACKET;
    broken[10] ^= 0xFF;
    let mut buffer = [0u8; 10];
    match decrypt_client_packet(&TEST_SCHEDULE, &broken, 0x04, &mut buffer) {
        Err(CryptoError::ChecksumMismatch) => {}
        _ => panic!("正文被篡改时必须报 ChecksumMismatch"),
    }
};

const fn build_server_body() -> [u8; 10] {
    let mut buffer = [0u8; 10];
    let result = encrypt_server_body(&TEST_BODY, &mut buffer);
    match result {
        Ok(10) => buffer,
        _ => [0u8; 10],
    }
}
const TEST_SERVER_BODY: [u8; 10] = build_server_body();
const _: () = assert!(
    TEST_SERVER_BODY[0] == 0x62 && TEST_SERVER_BODY[1] == 0x17 && TEST_SERVER_BODY[2] == 0x41
        && TEST_SERVER_BODY[3] == 0x71 && TEST_SERVER_BODY[4] == 0x0E && TEST_SERVER_BODY[5] == 0x75
        && TEST_SERVER_BODY[6] == 0x21 && TEST_SERVER_BODY[7] == 0x1F && TEST_SERVER_BODY[8] == 0x46
        && TEST_SERVER_BODY[9] == 0x6D,
    "服务端弱加密向量不匹配"
);
