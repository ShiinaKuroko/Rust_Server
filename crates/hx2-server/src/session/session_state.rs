//! 一条场景服连接的完整状态。
//!
//! 读线程只做「读包 → 投命令」，状态全部归世界循环独占；
//! 业务代码看到的一定是同一时刻的快照，不会读到一半被别人改。

use std::collections::{HashMap, HashSet};
use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_world::ThingId;

/// 玩家当前开着的交互窗口。
///
/// 客户端右键背包物品永远发同一条 0x1042，服务端光看包分不出玩家想「使用」
/// 还是「存进仓库 / 卖掉」——只能靠「此刻哪个窗口开着」来判。
///
/// 状态由 handle_npc_meet 打开窗口时写入，客户端发容器关闭（(5,7,6)）时清掉。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpenInteraction {
    /// 个人仓库（仓库掌柜）——右键背包物品改成「存入」。
    Depot,
    /// 商人商店——右键背包物品改成「出售」。
    Shop,
}

/// 当前打开的商店上下文（开窗时记下）。
///
/// 0x1045 上行只带 NPC uid，不带商品表；交易前要求 uid 与开窗一致，
/// 货架与价格一律以这里保存的表项为准，不信任客户端。
#[derive(Clone, Debug)]
pub struct OpenShop {
    pub npc_uid_low: u32,
    pub npc_uid_high: u32,
    pub map_id: i32,
    pub entry: hx2_config::ShopEntry,
}

/// 按角色 id 找在线连接（`sessions` 的键是连接 id，角色 id 在值里）。
pub(crate) fn find_session(sessions: &HashMap<u64, SessionState>, actor_id: i32) -> Option<&SessionState> {
    sessions
        .values()
        .find(|session| session.my_actor_id == Some(actor_id as u32))
}

/// 取在线角色连接的 (peer, writer) 副本；不在线返回 None。
///
/// GM 分支和重发逻辑都要「找到连接 → 发一条包」。直接借 SessionState 会和
/// world_state 的可变借用打架，所以这里只复制日志前缀和写队列句柄。
pub(crate) fn session_endpoint(
    sessions: &HashMap<u64, SessionState>,
    actor_id: i32,
) -> Option<(String, Sender<Vec<u8>>)> {
    find_session(sessions, actor_id).map(|session| (session.peer.clone(), session.writer.clone()))
}

/// 一条连接从 ENTERCODE 到断线的全部可变状态。
pub struct SessionState {
    /// 日志前缀用的对端地址。
    pub peer: String,
    /// 连接本身的一份克隆，只为主动关掉它。
    ///
    /// 读线程平常阻塞在 `stream.read` 上，「置标志」它看不见——必须真的 shutdown
    /// 这条 socket，`read` 才会返回 0 让读线程收尾（审查 P1-1）。
    pub stream: TcpStream,
    /// 这条连接唯一的写队列。业务代码往这里投包，写线程负责真正 write_all。
    pub writer: Sender<Vec<u8>>,
    /// ENTERCODE 下发时给的校验码，客户端解 MAC 包要用它 XOR 回去。
    pub enter_code: u32,
    /// 客户端 MAC 包里带回来的 actor_id。
    ///
    /// 进图要等客户端发 MAP_LOADED（0x1047）之后：之前直接进世界，客户端还在读
    /// 地图就收到 Thing 包，崩在 ThingClient（Errorlog.txt 栈 0x10014F1A）。
    pub pending_actor_id: Option<u32>,
    /// 进世界后的实体句柄。断线时要拿它离场，否则九宫格里留一个删不掉的幽灵。
    pub my_thing: Option<ThingId>,
    /// 我的 actor_id。移动模式 / PK / UI 设置落库都用它当键。
    pub my_actor_id: Option<u32>,
    /// 我屏幕上当前挂着哪些实体。
    ///
    /// 走动后拿它和新的九宫格快照做差分：多出来的补发公有上下文，少了的补发
    /// 0x1002 销毁。顺序必须先删后建，反过来会把刚建好的又删掉。
    pub published: HashSet<i64>,
    /// 读线程退出信号。
    ///
    /// 客户端请求下线时世界循环置位，读线程下一轮主动收尾；否则要干等客户端
    /// 自己关连接（小退时它会重连登录服，那条场景服连接由它单方面关闭）。
    pub shutdown: Arc<AtomicBool>,
    /// 当前开着的交互窗口（仓库 / 商店）。见 OpenInteraction。
    pub open_interaction: Option<OpenInteraction>,
    /// 当前打开商店的 NPC uid 与货架表项；非商店窗口为 None。
    pub open_shop: Option<OpenShop>,
}

impl SessionState {
    pub fn new(
        peer: String,
        stream: TcpStream,
        writer: Sender<Vec<u8>>,
        enter_code: u32,
        shutdown: Arc<AtomicBool>,
    ) -> Self {
        Self {
            peer,
            stream,
            writer,
            enter_code,
            pending_actor_id: None,
            my_thing: None,
            my_actor_id: None,
            published: HashSet::new(),
            shutdown,
            open_interaction: None,
            open_shop: None,
        }
    }

    /// 当前正在操控的角色 id。MAC 阶段就有，进世界后更有。
    pub fn actor_id(&self) -> Option<u32> {
        self.my_actor_id.or(self.pending_actor_id)
    }

    /// 主动断开这条连接。
    ///
    /// 下线请求只置 `shutdown` 标志是没用的：读线程正卡在无超时的 `read` 里，
    /// 看不到标志（审查 P1-1）。关掉 socket 才会让它返回，从而发出 `Detach`
    /// 并释放这条会话；否则每小退一次就漏一个 session + 写线程 + socket。
    pub fn close_socket(&self) {
        // 已经关过 / 对端先断都会返回错误，这里不关心。
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}
