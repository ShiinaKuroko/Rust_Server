# Rust_Server

单进程 Rust 游戏服务端：网络接入、世界模拟、数据持久化、调试 GM API 一体，单机/局域网小规模使用。

## 部署

依赖：Rust 稳定工具链（cargo）；SQLite 源码随 crate 编译，无需单独安装。

    cargo build -p hx2-server

运行需要三份数据（仓库不含，自备）：

1. **SQLite 数据库** `hx2.db`，建表 SQL 在 `crates/hx2-db/schema.sql`。
2. **配置表目录**：一组 .cse/.res/.csv 游戏配置表（地图、怪物、物品、技能等）。
3. 路径说明：数据库路径默认 `server/data/hx2.db`（相对启动时的工作目录），命令行第一个参数可覆盖；配置表目录由 `crates/hx2-server/src/main.rs` 的 `CONFIG_DIRECTORY` 常量指定，部署时按需修改。

监听端口：登录 5556 / 场景 6101 / 调试 GM 7777（仅本机回环）。

## 开发

    crates/
    ├── hx2-proto    协议层：报文结构（repr(C, packed)）、消息号、字段编解码
    ├── hx2-config   配置表加载与强类型视图
    ├── hx2-actor    角色数值：属性、成长、技能、词条
    ├── hx2-world    世界状态：地图、刷怪、地面物品
    ├── hx2-db       SQLite 持久化
    ├── hx2-net      TCP 接入与帧编解码
    ├── hx2-gm       调试 API 服务（HTTP，7777）
    └── hx2-server   会话/业务/世界循环，组装以上各层

约定：

- 单进程单库，无微服务拆分，按小规模连接数设计。
- 数值判定全部在服务端，客户端只做表现。
- 协议结构用 #[repr(C, packed)] 复刻定长字段，改结构必须核对字段偏移。

    cargo test -p hx2-config      # 配置表解析测试（需要自备数据目录）
    cargo build -p hx2-server     # 服务端主程序
