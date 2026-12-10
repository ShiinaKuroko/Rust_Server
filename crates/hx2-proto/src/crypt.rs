//! HX2 通讯加密：Gladman DES 与流加密。
//!
//! 依据（客户端是唯一契约）：
//!   SrcClient/SocketDll/ClientLink.cpp:246 SetEncryptStrategy()
//!     - :251 / :259 / :263  客户端发送 = MEncrypter（强加密），DES key 0x0621906902715035
//!     - :266 / :276-279 / :282  客户端接收 = CStreamEncrypter(FALSE)（弱加密），key [38,95,13,49]
//!   SrcServer/SocketSystem/EncryptHelper.cpp:30 / :54-57 同两把密钥
//!   SrcServer/SocketSystem/STREAMENCRYPT/{des.c,key.c,des.h}  Gladman DES 实现
//!
//! 本模块当前只包含 DES 分组运算（可被 pycryptodome 与 FIPS 向量双重验证）；
//! 流层（CStreamEncrypter / MEncrypter 封包头）与封包层在后续提交补齐。
//!
//! 全部函数都是 `const fn`：表与算法正确性由本文件末尾的编译期断言保证，
//! 即使运行环境缺少链接器（不能 `cargo test`）也能在 `cargo build` 时验证。

use crate::crypt_tables::{KS, P2, SX};

/// 强加密（客户端发送 / 服务端接收）用的 DES 密钥。
/// 源码：MEncrypter::DES_KEY des_key = 0x0621906902715035（小端字节序）。
pub const DES_KEY_HX2: [u8; 8] = [0x35, 0x50, 0x71, 0x02, 0x69, 0x90, 0x21, 0x06];

/// 弱加密（客户端接收 / 服务端发送）用的 4 字节流密钥。
/// 源码：key.mFlag[0]=38; [1]=95; [2]=13; [3]=49。
pub const STREAM_KEY_HX2: [u8; 4] = [0x26, 0x5F, 0x0D, 0x31];

#[inline]
const fn rotr(value: u32, bits: u32) -> u32 {
    value.rotate_right(bits)
}

#[inline]
const fn rotl(value: u32, bits: u32) -> u32 {
    value.rotate_left(bits)
}

/// 取第 index 个字节（0 是最低字节，对应 `byte(x,n)` 宏）。
#[inline]
const fn byte_at(value: u32, index: u32) -> usize {
    ((value >> (8 * index)) & 0xFF) as usize
}

/// `bit_swap(a,b,n,m)`：交换两个字的指定位段。
const fn bit_swap(left: &mut u32, right: &mut u32, bits: u32, mask: u32) {
    let delta = ((*left >> bits) ^ *right) & mask;
    *right ^= delta;
    *left ^= delta << bits;
}

/// `bit_swap(x,x,n,m)`：C 宏里 a 与 b 同址，两次异或落在同一变量上。
const fn bit_swap_self(value: &mut u32, bits: u32, mask: u32) {
    let delta = ((*value >> bits) ^ *value) & mask;
    *value ^= delta;
    *value ^= delta << bits;
}

/// des.h 的 `ip(x,y)` 宏：初始置换。
const fn ip(x: &mut u32, y: &mut u32) {
    *x = rotr(*x, 4);
    let mut delta = (*x ^ *y) & 0x0F0F0F0F;
    *y ^= delta;
    *x = rotr(*x ^ delta, 12);
    delta = (*y ^ *x) & 0xFFFF0000;
    *y ^= delta;
    *x = rotr(*x ^ delta, 18);
    delta = (*x ^ *y) & 0x33333333;
    *y ^= delta;
    *x = rotr(*x ^ delta, 22);
    delta = (*y ^ *x) & 0xFF00FF00;
    *y ^= delta;
    *x = rotr(*x ^ delta, 9);
    delta = (*x ^ *y) & 0x55555555;
    *x = rotl(*x ^ delta, 2);
    *y = rotl(*y ^ delta, 1);
}

/// des.h 的 `fp(x,y)` 宏：末置换。
const fn fp(x: &mut u32, y: &mut u32) {
    *y = rotr(*y, 1);
    *x = rotr(*x, 2);
    let mut delta = (*x ^ *y) & 0x55555555;
    *y ^= delta;
    *x = rotl(*x ^ delta, 9);
    delta = (*y ^ *x) & 0xFF00FF00;
    *y ^= delta;
    *x = rotl(*x ^ delta, 22);
    delta = (*x ^ *y) & 0x33333333;
    *y ^= delta;
    *x = rotl(*x ^ delta, 18);
    delta = (*y ^ *x) & 0xFFFF0000;
    *y ^= delta;
    *x = rotl(*x ^ delta, 12);
    delta = (*x ^ *y) & 0x0F0F0F0F;
    *y ^= delta;
    *x = rotl(*x ^ delta, 4);
}

/// des.h 的 `round(x0,x1,ki)` 宏（BIG_TABLES 版本，无 0x3f3f3f3f 掩码）。
const fn round(x0: &mut u32, x1: u32, schedule: &[u32; 32], key_index: usize) {
    let l1 = rotr(x1, 4) ^ schedule[key_index + 1];
    let l0 = x1 ^ schedule[key_index];
    *x0 ^= SX[0][byte_at(l0, 0)]
        | SX[1][byte_at(l1, 0)]
        | SX[2][byte_at(l0, 1)]
        | SX[3][byte_at(l1, 1)]
        | SX[4][byte_at(l0, 2)]
        | SX[5][byte_at(l1, 2)]
        | SX[6][byte_at(l0, 3)]
        | SX[7][byte_at(l1, 3)];
}

/// key.c 的 `des_ky`：把 8 字节密钥展开成 32 个 u32 的轮密钥。
pub const fn des_key_schedule(key_bytes: &[u8; 8]) -> [u32; 32] {
    let mut l0 = u32::from_le_bytes([key_bytes[0], key_bytes[1], key_bytes[2], key_bytes[3]]);
    let mut l1 = u32::from_le_bytes([key_bytes[4], key_bytes[5], key_bytes[6], key_bytes[7]]);

    bit_swap(&mut l1, &mut l0, 4, 0x0F0F0F0F);
    bit_swap(&mut l0, &mut l1, 4, 0x01010101);
    bit_swap_self(&mut l0, 9, 0x00550055);
    bit_swap_self(&mut l1, 9, 0x00550055);
    bit_swap_self(&mut l0, 18, 0x00003333);
    bit_swap_self(&mut l1, 18, 0x00003333);
    bit_swap_self(&mut l1, 16, 0x000000FF);

    let mut schedule = [0u32; 32];
    let mut index = 0;
    while index < 16 {
        l0 &= 0x0FFF_FFFF;
        l1 &= 0x0FFF_FFFF;
        if KS[index] != 0 {
            l0 = (l0 >> 2) | (l0 << 26);
            l1 = (l1 >> 2) | (l1 << 26);
        } else {
            l0 = (l0 >> 1) | (l0 << 27);
            l1 = (l1 >> 1) | (l1 << 27);
        }

        let first = P2[0][byte_at(l0, 0) & 0x3F]
            | P2[1][(byte_at(l0, 1) >> 1) & 0x3F]
            | P2[2][(byte_at(l0, 2) & 0x1D)
                | ((byte_at(l0, 2) >> 1) & 0x20)
                | ((byte_at(l0, 2) >> 6) & 0x02)]
            | P2[3][((byte_at(l0, 0) >> 2) & 0x30)
                | ((byte_at(l0, 1) >> 7) & 0x01)
                | (byte_at(l0, 3) & 0x0E)];

        let second = P2[4][byte_at(l1, 0) & 0x3F]
            | P2[5][(byte_at(l1, 1) & 0x3D) | ((byte_at(l1, 1) >> 6) & 0x02)]
            | P2[6][byte_at(l1, 2) & 0x3F]
            | P2[7][((byte_at(l1, 0) >> 6) & 0x02)
                | ((byte_at(l1, 2) >> 2) & 0x30)
                | (byte_at(l1, 3) & 0x0D)];

        schedule[2 * index] = (first & 0x0000_FFFF) | (second << 16);
        schedule[2 * index + 1] = (second & 0xFFFF_0000) | (first >> 16);
        index += 1;
    }
    schedule
}

/// des.c 的 `des_ec`：加密一个 8 字节分组。
pub const fn des_encrypt_block(schedule: &[u32; 32], input: &[u8; 8]) -> [u8; 8] {
    let mut q0 = u32::from_le_bytes([input[4], input[5], input[6], input[7]]);
    let mut q1 = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);

    ip(&mut q0, &mut q1);

    round(&mut q0, q1, schedule, 0);
    round(&mut q1, q0, schedule, 2);
    round(&mut q0, q1, schedule, 4);
    round(&mut q1, q0, schedule, 6);
    round(&mut q0, q1, schedule, 8);
    round(&mut q1, q0, schedule, 10);
    round(&mut q0, q1, schedule, 12);
    round(&mut q1, q0, schedule, 14);
    round(&mut q0, q1, schedule, 16);
    round(&mut q1, q0, schedule, 18);
    round(&mut q0, q1, schedule, 20);
    round(&mut q1, q0, schedule, 22);
    round(&mut q0, q1, schedule, 24);
    round(&mut q1, q0, schedule, 26);
    round(&mut q0, q1, schedule, 28);
    round(&mut q1, q0, schedule, 30);

    fp(&mut q1, &mut q0);

    let high = q0.to_le_bytes();
    let low = q1.to_le_bytes();
    [
        high[0], high[1], high[2], high[3], low[0], low[1], low[2], low[3],
    ]
}

/// des.c 的 `des_dc`：解密一个 8 字节分组。
pub const fn des_decrypt_block(schedule: &[u32; 32], input: &[u8; 8]) -> [u8; 8] {
    let mut q0 = u32::from_le_bytes([input[4], input[5], input[6], input[7]]);
    let mut q1 = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);

    ip(&mut q0, &mut q1);

    round(&mut q0, q1, schedule, 30);
    round(&mut q1, q0, schedule, 28);
    round(&mut q0, q1, schedule, 26);
    round(&mut q1, q0, schedule, 24);
    round(&mut q0, q1, schedule, 22);
    round(&mut q1, q0, schedule, 20);
    round(&mut q0, q1, schedule, 18);
    round(&mut q1, q0, schedule, 16);
    round(&mut q0, q1, schedule, 14);
    round(&mut q1, q0, schedule, 12);
    round(&mut q0, q1, schedule, 10);
    round(&mut q1, q0, schedule, 8);
    round(&mut q0, q1, schedule, 6);
    round(&mut q1, q0, schedule, 4);
    round(&mut q0, q1, schedule, 2);
    round(&mut q1, q0, schedule, 0);

    fp(&mut q1, &mut q0);

    let high = q0.to_le_bytes();
    let low = q1.to_le_bytes();
    [
        high[0], high[1], high[2], high[3], low[0], low[1], low[2], low[3],
    ]
}

// ---------------------------------------------------------------------------
// 编译期验证（无需链接器，cargo build 即执行）
// ---------------------------------------------------------------------------

/// FIPS 81 / 经典 DES 测试向量：key=0123456789ABCDEF, plaintext="Now is t"。
const FIPS_SCHEDULE: [u32; 32] = des_key_schedule(&[
    0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF,
]);
const FIPS_CIPHER: [u8; 8] = des_encrypt_block(&FIPS_SCHEDULE, b"Now is t");
const FIPS_ROUND_TRIP: [u8; 8] = des_decrypt_block(&FIPS_SCHEDULE, &FIPS_CIPHER);

const _: () = assert!(
    FIPS_CIPHER[0] == 0x3F
        && FIPS_CIPHER[1] == 0xA4
        && FIPS_CIPHER[2] == 0x0E
        && FIPS_CIPHER[3] == 0x8A
        && FIPS_CIPHER[4] == 0x98
        && FIPS_CIPHER[5] == 0x4D
        && FIPS_CIPHER[6] == 0x48
        && FIPS_CIPHER[7] == 0x15,
    "FIPS 标准 DES 向量不匹配：Gladman 实现移植有误"
);

const _: () = assert!(
    FIPS_ROUND_TRIP[0] == b'N'
        && FIPS_ROUND_TRIP[1] == b'o'
        && FIPS_ROUND_TRIP[2] == b'w'
        && FIPS_ROUND_TRIP[3] == b' '
        && FIPS_ROUND_TRIP[4] == b'i'
        && FIPS_ROUND_TRIP[5] == b's'
        && FIPS_ROUND_TRIP[6] == b' '
        && FIPS_ROUND_TRIP[7] == b't',
    "DES 解密未能还原明文"
);

/// HX2 真实 DES 密钥上的分组向量（由 pycryptodome 独立算出）。
const HX2_SCHEDULE: [u32; 32] = des_key_schedule(&DES_KEY_HX2);

const HX2_SAMPLE_CIPHER: [u8; 8] = des_encrypt_block(
    &HX2_SCHEDULE,
    &[0x2A, 0x7F, 0x01, 0xC3, 0x9E, 0x05, 0x40, 0x01],
);
const _: () = assert!(
    HX2_SAMPLE_CIPHER[0] == 0xE8
        && HX2_SAMPLE_CIPHER[1] == 0x7B
        && HX2_SAMPLE_CIPHER[2] == 0x91
        && HX2_SAMPLE_CIPHER[3] == 0x79
        && HX2_SAMPLE_CIPHER[4] == 0x52
        && HX2_SAMPLE_CIPHER[5] == 0xF2
        && HX2_SAMPLE_CIPHER[6] == 0x12
        && HX2_SAMPLE_CIPHER[7] == 0x29,
    "HX2 DES 密钥的样例分组向量不匹配"
);

const HX2_ZERO_CIPHER: [u8; 8] = des_encrypt_block(&HX2_SCHEDULE, &[0u8; 8]);
const _: () = assert!(
    HX2_ZERO_CIPHER[0] == 0x9C
        && HX2_ZERO_CIPHER[1] == 0xD5
        && HX2_ZERO_CIPHER[2] == 0x9F
        && HX2_ZERO_CIPHER[3] == 0x65
        && HX2_ZERO_CIPHER[4] == 0x09
        && HX2_ZERO_CIPHER[5] == 0xD1
        && HX2_ZERO_CIPHER[6] == 0xE3
        && HX2_ZERO_CIPHER[7] == 0xF4,
    "HX2 DES 密钥的全零分组向量不匹配"
);

const HX2_FF_CIPHER: [u8; 8] = des_encrypt_block(&HX2_SCHEDULE, &[0xFFu8; 8]);
const _: () = assert!(
    HX2_FF_CIPHER[0] == 0x13
        && HX2_FF_CIPHER[1] == 0x10
        && HX2_FF_CIPHER[2] == 0xFC
        && HX2_FF_CIPHER[3] == 0x9B
        && HX2_FF_CIPHER[4] == 0xFF
        && HX2_FF_CIPHER[5] == 0x92
        && HX2_FF_CIPHER[6] == 0x0C
        && HX2_FF_CIPHER[7] == 0x86,
    "HX2 DES 密钥的全 FF 分组向量不匹配"
);
