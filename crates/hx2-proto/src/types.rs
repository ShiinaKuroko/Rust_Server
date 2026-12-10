//! 基础类型与 packed 结构体的字节视图。
//!
//! 为什么把这些集中在一个文件：契约结构体全部是 `#[repr(C, packed)]`，如果每个模块
//! 都逐字段手写序列化，就要一遍遍抄字段名与顺序，抄错一次就是一个只有联调才发现的
//! 线上 bug。这里直接拿「结构体在内存里的真实字节」当线格式，并用本文件的测试证明
//! 它与逐字段赋值完全一致（项目规范：reinterpret 集中到一个模块 + 布局测试）。
//!
//! 这两个函数是本次重写里唯一的 unsafe 入口（测试里另有对照实现）。

use core::mem::size_of;
use core::slice;

/// Win32 POINT: { LONG x; LONG y; } = 8 字节
#[repr(C, packed)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

impl POINT {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Win32 POINTS: { SHORT x; SHORT y; } = 4 字节
#[repr(C, packed)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct POINTS {
    pub x: i16,
    pub y: i16,
}

impl POINTS {
    pub const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }
}

/// 取一个 packed 结构体的内存字节。
///
/// 安全性：`#[repr(C, packed)]` 结构体没有内部填充，任何 bit 模式都合法，按 u8 读不会
/// 触发未定义行为。调用方必须保证 `T` 确实是包络线格式的结构体（即协议契约）。
pub fn struct_bytes<T>(value: &T) -> &[u8] {
    // SAFETY: 见函数文档；长度取 size_of::<T>()，指针与生命周期都来自 value。
    unsafe { slice::from_raw_parts(value as *const T as *const u8, size_of::<T>()) }
}

/// 把一个 packed 结构体追加到输出缓冲区，返回写入的字节数。
///
/// 返回 None 表示缓冲区剩余空间不足（不写任何字节）。
pub fn write_struct<T>(value: &T, out: &mut [u8]) -> Option<usize> {
    let bytes = struct_bytes(value);
    if out.len() < bytes.len() {
        return None;
    }
    out[..bytes.len()].copy_from_slice(bytes);
    Some(bytes.len())
}

/// 从字节里读一个 packed 结构体；长度不足返回 None。
///
/// 用 `read_unaligned`：调用方给的切片不保证对齐，packed 结构体本身也不要求对齐。
pub fn read_struct<T: Copy>(bytes: &[u8]) -> Option<T> {
    if bytes.len() < size_of::<T>() {
        return None;
    }
    // SAFETY: 已检查长度；packed 结构体对任意 bit 模式都合法，read_unaligned 允许未对齐。
    Some(unsafe { (bytes.as_ptr() as *const T).read_unaligned() })
}

/// 把一段字节按小端写成一个 u16。
pub fn write_u16_le(value: u16, out: &mut [u8]) -> Option<usize> {
    if out.len() < 2 {
        return None;
    }
    out[..2].copy_from_slice(&value.to_le_bytes());
    Some(2)
}

/// 把一段字节按小端读成一个 u16。
pub fn read_u16_le(bytes: &[u8]) -> Option<u16> {
    let two = bytes.get(..2)?;
    Some(u16::from_le_bytes([two[0], two[1]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts_creature::SACTOR_PROP_PUBLIC_Client;
    use crate::contracts_msg::{SC_CrtMove, SC_THING_ACTION_HEAD, SC_THING_PUBLIC_HEAD};

    /// POINTS 的线格式必须是 {x: i16 LE, y: i16 LE}，这是所有路径包的基础。
    #[test]
    fn points_wire_layout_is_two_little_endian_i16() {
        let value = POINTS::new(-2, 300);
        assert_eq!(struct_bytes(&value), &[0xFEu8, 0xFF, 0x2C, 0x01][..]);
        assert_eq!(size_of::<POINTS>(), 4);
    }

    /// 字节视图必须与逐字段手写的结果完全一致：这是 unsafe 唯一被允许的理由。
    #[test]
    fn thing_public_head_bytes_match_manual_field_writes() {
        let mut head = SC_THING_PUBLIC_HEAD::default();
        head.m_uidThing = 0x0102_0304_0506_0708;
        head.m_wThingClassID = 0x0001;
        head.base_.m_wKeyRoot = 0x1234;
        head.base_.m_wKeyMain = 0x5678;

        let manual = [
            0x34, 0x12, 0x78, 0x56, // m_wKeyRoot, m_wKeyMain（继承自 SC_THING_HEAD）
            0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, // m_uidThing（i64 LE）
            0x01, 0x00, // m_wThingClassID
            0x00, 0x00, // m_wReserved
        ];
        assert_eq!(struct_bytes(&head), &manual[..]);
        assert_eq!(size_of::<SC_THING_PUBLIC_HEAD>(), 16);
    }

    /// 动作头 = 公共头(4) + uid(8) + 子消息码(2) = 14 字节。
    #[test]
    fn thing_action_head_is_fourteen_bytes() {
        assert_eq!(size_of::<SC_THING_ACTION_HEAD>(), 14);
        let mut head = SC_THING_ACTION_HEAD::default();
        head.m_uidThing = 7;
        head.m_wKeySub = 0x0317;
        assert_eq!(&struct_bytes(&head)[12..], &[0x17u8, 0x03][..]);
    }

    /// 移动广播头 = SC_CrtInfo{chType, nCtrID} + chLen = 6 字节。
    #[test]
    fn crt_move_header_is_six_bytes() {
        assert_eq!(size_of::<SC_CrtMove>(), 6);
        let mut value = SC_CrtMove::default();
        value.base_.nCtrID = 0x0102_0304;
        value.chLen = 5;
        assert_eq!(struct_bytes(&value), &[0x00u8, 0x04, 0x03, 0x02, 0x01, 0x05][..]);
    }

    /// 角色公共快照 = 73 字节（POINTS 是 4 字节），首字段就是坐标。
    #[test]
    fn actor_public_snapshot_layout() {
        assert_eq!(size_of::<SACTOR_PROP_PUBLIC_Client>(), 73);
        let mut snapshot = SACTOR_PROP_PUBLIC_Client::default();
        snapshot.ptLoc = POINTS::new(100, 200);
        snapshot.nDir = 3;
        snapshot.nHPCur = 0x1234;
        let bytes = struct_bytes(&snapshot);
        assert_eq!(&bytes[0..4], &[100u8, 0, 200, 0][..]);
        assert_eq!(bytes[4], 3);
        assert_eq!(&bytes[6..8], &[0x34u8, 0x12][..]); // nHPCur 在 6
    }

    /// read_struct 必须拒绝过短的切片，并正确还原 packed 结构体。
    #[test]
    fn read_struct_round_trips_and_rejects_short_input() {
        let mut value = POINTS::new(-1, 2);
        value.x = -3;
        let bytes = struct_bytes(&value).to_vec();
        assert_eq!(read_struct::<POINTS>(&bytes), Some(value));
        assert_eq!(read_struct::<POINTS>(&bytes[..3]), None);
    }

    /// 越界写入不能悄悄截断。
    #[test]
    fn write_struct_refuses_short_output_buffer() {
        let value = POINTS::new(1, 2);
        let mut small = [0u8; 3];
        assert_eq!(write_struct(&value, &mut small), None);
        let mut exact = [0u8; 4];
        assert_eq!(write_struct(&value, &mut exact), Some(4));
        assert_eq!(exact, [1, 0, 2, 0]);
    }

    #[test]
    fn u16_helpers_are_little_endian() {
        let mut buffer = [0u8; 2];
        assert_eq!(write_u16_le(0x1234, &mut buffer), Some(2));
        assert_eq!(buffer, [0x34, 0x12]);
        assert_eq!(read_u16_le(&buffer), Some(0x1234));
        assert_eq!(read_u16_le(&buffer[..1]), None);
    }
}
