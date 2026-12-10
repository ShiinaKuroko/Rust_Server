//! HX2 连接层：把 TCP 字节流变成可直接处理的协议包，并把包路由到订阅者。
//!
//! 三个模块各自对应一份 C 源码，逐行对齐：
//!
//! | 模块 | 对应源码 | 职责 |
//! |---|---|---|
//! | [`frame`] | `SrcServer/SocketSystem/SingleRecver.cpp:128-255` | `[u16 长度][密文包]` 切帧、半包缓存 |
//! | [`dispatch`] | `SrcServer/GameServer/MessageDispatch.cpp:70-225` | 4 张订阅表的注册与派发顺序 |
//! | [`session`] | `SrcServer/GameServer/{Connect,Login,Run,Logout}StateSink.cpp` | 连接状态机：登录态 / 运行态 / 退出态 |
//!
//! 刻意**不含**的部分（留给上层或 P4）：
//!
//! - socket 读写、线程、IOCP：原厂用 `WSARecv` + 完成端口 + 4 个线程
//!   （`RecvThread`/`SendThread`/`ListenThread`/`LogicThread`）。本机最多 6 个客户端，
//!   单进程 + 每个连接一个任务就够，不需要 IOCP。
//! - 解析函数：解密之后要交给 `hx2-proto::crypt_stream` 的 `decrypt_client_packet`，
//!   这一步需要逐连接维护 `byFlag`，所以状态放在 [`session::Session`] 上。
//! - 发方向的加密：S→C 是 `CStreamEncrypter(FALSE)` 弱加密、无包体头，
//!   由 `hx2-proto::crypt_stream::encrypt_server_body` 完成。</

pub mod dispatch;
pub mod frame;
pub mod session;
