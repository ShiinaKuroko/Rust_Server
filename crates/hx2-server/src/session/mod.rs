//! 登录/选角服与场景服的会话处理。
//!
//! 客户端只建一条 TCP 走完「登录 + 选角」两段，靠内部 sink 切换（Controller.dll
//! sub_10017670 只换 vtable，不新建连接）；进游戏时它才另建一条连场景服，
//! 地址来自角色记录里的 +0x13C/+0x1BC 两个字段。
//!
//! 协议号见 Common/DMsgKeyMain.h。

use std::net::TcpStream;
use std::sync::Mutex;

use hx2_config::Config;
use hx2_db::{actor, user, Database};
use hx2_proto::types::POINTS;
use hx2_proto::wire::THING_ACTION_HEAD_LEN;
use hx2_world::{Thing, ThingId, World};
use hx2_proto::contracts_db::{SAreaUserAdd_Set, SGoodsGet_GetSet};
use hx2_proto::selection::{
    encode_actor_list, encode_login_failure, ActorRecord, APPEARANCE_PARTS,
};
use hx2_proto::simple_crypt::{LOGIN_MAC_XOR_ADD, LOGIN_MAC_XOR_START};
use hx2_proto::thing::{
    CLIENT_THING_ACTION_OFFSET, THING_MAIN_ACTION,
    THING_MAIN_INTERACT,
};

use std::sync::mpsc::Sender;

use crate::session::infra::conn::Connection;
use crate::session::infra::registry::SessionRegistry;

// 根消息（Common/DMsgKeyRoot.h / DMsgKeyMain.h）。

mod command;
pub(crate) mod contract;
mod debug_override;
pub(crate) mod domain;
pub(crate) mod infra;
mod session_state;
mod world_state;

pub use command::ClientCommand;
pub use debug_override::{DebugOverride, DebugOverrides};
pub use session_state::SessionState;
pub(crate) use session_state::{find_session, session_endpoint};
pub use world_state::WorldState;

// crate 门面：外部只从这里拿会话状态与世界的入口。
pub(crate) use domain::world::world_loop::WorldLoop;

// 协议常量定义在 `hx2_proto::action`；这里显式转发，保持 `crate::session::X` 路径可用。
pub(crate) use hx2_proto::action::{
    CMD_ROOT_SELECTACTOR,
    CMD_ROOT_THING,
    ACTION_OPEN_BOX,
    ACTION_PK_MODE,
    ACTION_PLAYER_LOGOUT,
    ACTION_RIGHT_CLICK_SCENE,
    ACTION_UI_SETTINGS,
    ACTION_USE_ITEM,
    CMD_ROOT_ERROR,
    CMD_ROOT_LOGIN,
    LOGIN_CS_USERLOGIN,
    LOGIN_PACKET_XOR_ADD,
    LOGIN_PACKET_XOR_START,
    LOGIN_SC_ENTERCODE,
    LOGIN_SC_TURNSELECT,
    LOGOUT_COUNTDOWN_ACTION,
    LOGOUT_COUNTDOWN_SECONDS,
    LOGOUT_QUIT_ACTION,
    LOGOUT_SAVING_ACTION,
    SELECTACTOR_CS_CREATEACTOR,
    SELECTACTOR_CS_DELETEACTOR,
    SELECTACTOR_CS_MAC,
    SELECTACTOR_CS_SELECT,
    SELECTACTOR_CS_TURNRUN,
    SELECTACTOR_SC_ENTERCODE,
    SELECTACTOR_SC_JUMP_START,
    SELECTACTOR_SC_SELECT,
    THING_SC_MAIN_CHANGEMAP,
    UI_SETTINGS_BODY_LEN,
};


// USERLOGIN 真实布局（2026-11-17 23:1x 抓到的 1007 字节包实测）：
//   [0,516)  全 0 保留区
//   [516,549) szUserName[33]，实测 "284537831" + NUL
//   [618,682) 64 字节 ASCII hex（疑似 MAC/机器码）
//   [684,687) 3 字节、[690,692) 1 个 u16、[694,716) 22 字节序列号
//   [847,868) CPU 厂商串（"AuthenticAMD" 片段）
// 包体 1007 字节，是 version.1 客户端自己的 CLoginLinkSink 登录上下文，
// 和参考源码里 518 字节的 SSUserLoginContext 不是同一个结构。
const USER_LOGIN_NAME_OFFSET: usize = 516;
const USER_LOGIN_NAME_LEN: usize = 33;

/// 登录服与选角段每次下发角色列表时贴在记录后面的公告。客户端算
/// `n0xC = 450 * 角色数 + 12`，剩下的字节当公告读，所以留空也安全。
const TURN_SELECT_NOTICE: &[u8] = b"";

/// 两个监听共用的状态。
///
/// SQLite 的 `Connection` 不是 Sync，所有访问都过这把锁；
/// 发网络包一律在锁外做，避免一个慢客户端把整服卡住。
/// 世界状态不在 AppState 里：它由世界循环线程独占持有（见 `session::WorldLoop`），
/// 任何业务代码都不加锁访问它。这里只留外部资源与只读配置。
pub struct AppState {
    pub database: Mutex<Database>,
    pub config: Config,  // 地图尺寸和怪物模板，启动时加载一次。
    pub scene_host: String,  // 下发给客户端的场景服地址，直接写进角色记录的 +0x13C / +0x1BC。
    pub scene_port: u16,
    pub registry: SessionRegistry,  // 在线会话的发包通道，广播时按 ThingId 查。
    /// 升级曲线（`actorexp.cse`），启动时建一次。
    ///
    /// 杀怪结算要按累计经验反复推等级，每次重建表格太浪费；
    /// 而这张表运行期不会变，放只读字段最省事。
    pub levels: hx2_actor::LevelTable,
    /// 世界循环的请求通道。GM 调试 API 靠它让世界循环重发主角上下文。
    ///
    /// 包一层 `Mutex` 是因为 `mpsc::Sender` 是 `Send` 但不是 `Sync`，
    /// 而 `AppState` 要跨线程共享（`Arc<AppState>`）。真正发命令的地方只有 GM 命令。
    pub commands: Mutex<Sender<ClientCommand>>,
    /// GM 调试用的下发值覆盖（内存，重启失效）。只有调试命令会写它。
    pub debug_overrides: Mutex<DebugOverrides>,
    /// 面板模板引擎。HTML 全在 `server/data/html/`，改文件存盘即生效。
    pub html: crate::html::Engine,
}

impl AppState {
    pub fn new(
        database: Database,
        config: Config,
        scene_host: String,
        scene_port: u16,
        commands: Sender<ClientCommand>,
        html: crate::html::Engine,
    ) -> Self {
        // 移动模式要跨重启保存：玩家切到「走」以后重开客户端还得是「走」。
        // 角色级 UI 设置（九个显示开关 + 快捷栏，共 80 字节）：客户端只在退出时上报一次，
        // 进图靠私有上下文 +0xF5 那段恢复，服务端不解析内容、只当黑盒搬运。
        // 仓库等级（1..=5）：页数就等于等级，开窗时当 param[48] 发下去。
        // 三张表的 DDL 与 DAO 都在 hx2-db::session_tables。
        hx2_db::session_tables::ensure_tables(database.connection());
        // PK 模式**不建表、不落库**。客户端 CPlayerPKManager 的构造函数
        // （PKClient!sub_1000C350）把模式字段清零，而且全模块没有任何
        // 「收到服务端模式并设置」的路径（唯一的 4159 处理器 sub_1000B4E0
        // 只处理 0/1/2/6/7/8/10 这几个「看别人」的子类型）。
        // 所以存了也送不回去，进游戏必然回到练级模式 —— 用户 2026-11-22 拍板接受重置。
        // 升级曲线：读不到表就是空表，那之后所有加经验都不升级（`LevelTable::apply` 空表直接返回）。
        let levels = config
            .scripts
            .table("actorexp.cse")
            .map(hx2_actor::LevelTable::from_table)
            .unwrap_or_default();
        if levels.is_empty() {
            eprintln!("[hx2-server] 升级曲线：actorexp.cse 缺失或为空，打怪不会升级");
        }

        Self {
            database: Mutex::new(database),
            config,
            scene_host,
            scene_port,
            registry: SessionRegistry::new(),
            levels,
            commands: Mutex::new(commands),
            debug_overrides: Mutex::new(DebugOverrides::new()),
            html,
        }
    }
}

#[cfg(test)]
mod tests;
