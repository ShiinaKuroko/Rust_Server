//! 简单异或级联加密（Common/SimpleEncrypt.h:353-384）。
//!
//! 每字节 `b ^= xor; b ^= key; xor = xor.wrapping_add(add)`。两个函数只差异或顺序，
//! 而异或可交换，所以同一个实现既能加密也能解密（保留两个名字只为和源码对照）。
//!
//! 三个必须照抄的点：①形参全是 `char`，调用方把 `DWORD enter_code` 截成低 8 位；
//! ②`xor += add` 按 8 位回绕（`wrapping_add`），不饱和也不报错；③MAC 段魔数 0x74 / 0x23。

/// 按 C 源码的语义做一遍异或级联（原地）。
///
pub fn xor_cascade(bytes: &mut [u8], key: u8, xor_start: u8, xor_add: u8) {  // `key` 每字节固定异或；`xor_start` 从首字节开始，每字节加 `xor_add`（8 位回绕）。
    let mut xor = xor_start;
    for byte in bytes.iter_mut() {
        *byte ^= xor;
        *byte ^= key;
        xor = xor.wrapping_add(xor_add);
    }
}

pub fn encrypt_single_xor(bytes: &mut [u8], key: u8, xor_start: u8, xor_add: u8) {  // 对应 `CSimpleEncrypt::EncryptSingle_Xor`（异或顺序不同，结果相同）。
    xor_cascade(bytes, key, xor_start, xor_add);
}

pub fn decrypt_single_xor(bytes: &mut [u8], key: u8, xor_start: u8, xor_add: u8) {  // 对应 `CSimpleEncrypt::UnEncryptSingle_Xor`（异或顺序不同，结果相同）。
    xor_cascade(bytes, key, xor_start, xor_add);
}

/// 登录包 MAC 段使用的两个魔数（CLoginStateSink.cpp:318 调用处）。
///
/// `UnEncryptSingle_Xor((char*)Buf + sizeof(CS_SELECTACTOR_HEAD), nLen - sizeof(CS_SELECTACTOR_HEAD),
///  m_dwEnterCode, 0x74, 0x23)`
pub const LOGIN_MAC_XOR_START: u8 = 0x74;
pub const LOGIN_MAC_XOR_ADD: u8 = 0x23;

#[cfg(test)]
mod tests {
    use super::*;

    /// 手算向量：key=0x74, xor=0x23, add=0x23。
    ///   0x10 ^ 0x23 = 0x33, ^ 0x74 = 0x47, xor -> 0x46
    ///   0x20 ^ 0x46 = 0x66, ^ 0x74 = 0x12, xor -> 0x69
    ///   0x30 ^ 0x69 = 0x59, ^ 0x74 = 0x2D, xor -> 0x8C
    #[test]
    fn matches_hand_computed_vector() {
        let mut data = [0x10u8, 0x20, 0x30];
        xor_cascade(&mut data, 0x74, 0x23, 0x23);
        assert_eq!(data, [0x47, 0x12, 0x2D]);
    }

    #[test]
    fn is_self_inverse() {
        let original = [0x10u8, 0x20, 0x30];
        let mut data = original;
        encrypt_single_xor(&mut data, 0x74, 0x23, 0x23);
        assert_ne!(data, original);
        decrypt_single_xor(&mut data, 0x74, 0x23, 0x23);
        assert_eq!(data, original);
    }

    #[test]
    fn encrypt_and_decrypt_are_the_same_operation() {
        let mut a = [1u8, 2, 3, 4, 5];
        let mut b = a;
        encrypt_single_xor(&mut a, 0x55, 0x7F, 0x11);
        decrypt_single_xor(&mut b, 0x55, 0x7F, 0x11);
        assert_eq!(a, b);
    }

    #[test]
    fn xor_accumulator_wraps_at_8_bits() {
        // 起始 0xF0，加 0x20 回绕成 0x10，不能溢出成 u16。
        let mut data = [0u8; 3];
        xor_cascade(&mut data, 0x00, 0xF0, 0x20);
        assert_eq!(data, [0xF0, 0x10, 0x30]);
    }

    #[test]
    fn empty_input_is_noop() {
        let mut data: [u8; 0] = [];
        xor_cascade(&mut data, 0x74, 0x23, 0x23);
        assert_eq!(data, []);
    }
}
