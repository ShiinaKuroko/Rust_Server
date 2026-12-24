//! HX2 契约层：协议结构体 + 数据库契约结构体 + 生物属性结构体 + 消息键 + 加密 + 线格式。
//!
//! contracts_* 与 msgid 由 tools/rustgen/gen_contracts.py 从 Common/DMsgFormat.h、
//! Common/DBStruct.h、Common/DCreatureProp.h、Common/DMsgSubAction.h 生成；
//! crypt_tables 由 gen_crypt_tables.py 生成；types / wire / crypt / crypt_stream /
//! simple_crypt 是手写模块。
//!
//! 布局规则：VC6 的 #pragma pack(1) -> Rust 的 #[repr(C, packed)]，逐字节一致。

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

pub mod action;
pub mod chat;
pub mod contracts_creature;
pub mod contracts_db;
pub mod contracts_msg;
pub mod crypt;
pub mod crypt_stream;
pub mod crypt_tables;
pub mod equipment;
pub mod goods;
pub mod movement;
pub mod msgid;
pub mod selection;
pub mod shop;
pub mod skill;
pub mod simple_crypt;
pub mod thing;
pub mod types;
pub mod wire;
