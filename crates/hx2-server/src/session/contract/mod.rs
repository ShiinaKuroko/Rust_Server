//! 契约层：客户端与服务端之间的唯一交互入口。
//!
//! 上行按根消息分流到各域，下行由各域自己组包；这里做解析、路由、错误兜底，
//! 另外承载 GM 调试 API —— 发放物品、改属性、词条演示这类只对开发期开放的旁路入口。

mod api;
pub(crate) mod gm;
pub(crate) mod container;
pub(crate) mod dispatch;
pub(crate) mod interact;
pub(crate) mod login;
pub(crate) mod select;

pub(crate) use api::{interact_reply, npc_meet};
