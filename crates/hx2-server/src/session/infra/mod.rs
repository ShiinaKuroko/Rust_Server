//! 基建层：不含业务规则、任何模块都可用的原子技术能力。
//!
//! 只依赖 `hx2_*` 下层 crate 与标准库，不认识 `domain` / `contract`。

pub(crate) mod codec;
pub(crate) mod conn;
pub(crate) mod frame;
pub(crate) mod registry;
pub(crate) mod store;
pub(crate) mod wire;

pub(crate) use codec::{encode_gbk, payload_to_command};
pub(crate) use frame::{ascii_preview, hex_preview, read_c_string, read_u32, split_head};
pub(crate) use wire::send_via;

/// 客户端补丁上报窗口状态时用的哨兵值。
///
/// 原版客户端右键背包物品会额外发一条 `0x1042`，把 body 里某个字段写成 `0xDEAD`；
/// 服务端据此识别「这是补丁补充包」而不是正常的二次使用。字段位置随补丁版本不同，
/// 值本身固定。
pub(crate) const PATCH_REPORT_MAGIC: u32 = 0xDEAD;
