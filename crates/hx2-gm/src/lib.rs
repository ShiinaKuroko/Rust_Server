//! HX2 调试/管理 API 的传输与协议层。
//!
//! 这一层只回答三件事：**请求怎么念、响应怎么写、连接怎么接**，
//! 完全不认识「物品」「角色」「地图」这些游戏概念。
//! 具体能力由 `hx2-server` 实现 `GmHandler` 提供 —— 这样以后换 HTTP、
//! 换 Lua 入口、换本地 socket，或者加一百条新命令，这一层都不用动。
//!
//! # 协议
//!
//! TCP，一行一条请求；响应是「一行头 + 可选 N 行体」。
//!
//! ```text
//! 客户端 → 服务端：  list
//! 服务端 → 客户端：  OK 2
//!                    1\tProbe\t8\t(175,337)\t在线
//!                    2\tAlpha\t8\t(175,337)\t离线
//!
//! 客户端 → 服务端：  add 1 1900 1
//! 服务端 → 客户端：  OK 1
//!                    container=2 place=5 uid=00020005
//! ```
//!
//! 用 `OK <行数>` 而不是「读到空行」来定界，是为了让客户端可以
//! 一次性把整段响应读完，不必依赖连接半关闭。正文里不允许出现换行
//! （编码时会把换行替换成空格），所以行数一定等于实际读到的行数。

mod command;
mod reply;
mod server;

pub use command::{parse_request, Request, RequestError};
pub use reply::{encode_reply, Reply};
pub use server::{spawn_listener, GmHandler, GmListener, MAX_LINE_LEN};
