//! HX2 服务端进程入口。
//!
//! 两个监听：
//! - 5556：登录服 + 选角服（客户端只建一条 TCP，靠 sink 切换，见 Controller.dll sub_10017670）
//! - 6101：场景服（客户端从角色列表里的 szServerIP + wPort 另建一条连接）
//!
//! 端口与库路径可用参数覆盖：`hx2-server [登录端口] [场景端口] [库路径] [调试API地址]`。
//!
//! 调试 API 默认绑 `127.0.0.1:7777`，只有本机能连；协议见 `hx2-gm` crate。

#![deny(unreachable_patterns)]

mod html;
mod session;

use std::io;
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use hx2_db::Database;

use crate::session::AppState;

const DEFAULT_LOGIN_PORT: u16 = 5556;
const DEFAULT_SCENE_PORT: u16 = 6101;
const DEFAULT_DATABASE_PATH: &str = "server/data/hx2.db";
const DEFAULT_DEBUG_ADDRESS: &str = "127.0.0.1:7777";  // 调试 API 的默认监听地址。绑 loopback：这是开发期用的后门，不该让它连得进局域网。
/// 配置表目录（官方 .cse/.res 解密成的明文，由 tools/rustgen/import_script.py 产出）。
///
/// ponytail: 用编译期清单目录定位，这样从 server/ 或仓库根启动都能找到；
/// 真正要发布时改成「exe 同级 data/Scp」即可，现在不必。
const CONFIG_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/Scp");
const SCENE_HOST: &str = "127.0.0.1";  // 下发给客户端的场景服地址。客户端拿它去建第二条 TCP，所以必须是它真能连上的地址。
/// 登录/选角服监听地址。
///
/// 客户端启动器里有一个中继：它自己监听 127.1.170.60:5556，把连接转发到
/// 它内嵌 base64 解出来的目标。本工作区的客户端副本把那串改成了 `127.0.0.1:5556`，
/// 而原版指向公网 118.24.173.122:5556。所以这里必须绑 127.0.0.1 —— 早期写死
/// 127.100.170.60 只接受那一个 loopback 别名的连接，中继连 127.0.0.1 会超时。
const LOGIN_HOST: &str = "0.0.0.0";  // 绑 0.0.0.0 是为了同时容纳这两种别名，局域网的其它机器也能连（用户要求就是本机 + 局域网）。

fn main() -> io::Result<()> {
    let mut arguments = std::env::args().skip(1);
    let login_port = arguments
        .next()
        .and_then(|text| text.parse().ok())
        .unwrap_or(DEFAULT_LOGIN_PORT);
    let scene_port = arguments
        .next()
        .and_then(|text| text.parse().ok())
        .unwrap_or(DEFAULT_SCENE_PORT);
    let database_path = arguments
        .next()
        .unwrap_or_else(|| DEFAULT_DATABASE_PATH.to_string());
    let debug_address = arguments
        .next()
        .unwrap_or_else(|| DEFAULT_DEBUG_ADDRESS.to_string());

    if let Some(parent) = std::path::Path::new(&database_path).parent() {
        std::fs::create_dir_all(parent)?;
    }
    let database = Database::open(&database_path)
        .map_err(|error| io::Error::other(format!("打开数据库 {database_path} 失败: {error}")))?;
    // 默认库路径是相对 cwd 的，启动目录不对就会静默连上一个空库（2026-11-19 踩过），
    // 所以这里把解析后的绝对路径一起打出来，一眼能看出连的是哪个文件。
    println!(
        "[hx2-server] 数据库 {database_path}（绝对路径 {}）",
        std::fs::canonicalize(&database_path)
            .map(|path| path.display().to_string())
            .unwrap_or_else(|_| "<解析失败>".to_string())
    );

    // 配置表：地图尺寸、怪物模板。解密后的明文放在 server/data/Scp。
    let config = hx2_config::Config::load(CONFIG_DIRECTORY)
        .map_err(|error| io::Error::other(format!("加载配置表 {CONFIG_DIRECTORY} 失败: {error}")))?;
    println!(
        "[hx2-server] 配置表：{} 张地图、{} 个怪物模板",
        config.map_infor.len(),
        config.monster.len()
    );

    // 世界循环的请求通道。必须在 `AppState` 之前建：GM 调试 API 要通过它投递
    // 「重发主角上下文」这类只能由世界循环执行的请求（世界状态是它独占的）。
    let (command_sender, command_receiver) =
        std::sync::mpsc::channel::<session::ClientCommand>();
    // 面板模板：启动时把 server/data/html/ 全编译一遍，语法错直接退出，
    // 不带病上线；运行期改文件存盘就热重载（见 html 模块头注释）。
    let html = html::Engine::load_default()?;
    println!("[html] 模板已加载：{:?}", html.names());
    let state = Arc::new(AppState::new(
        database,
        config,
        SCENE_HOST.to_string(),
        scene_port,
        command_sender.clone(),
        html,
    ));

    // 调试 API：改库 + 立刻推给在线客户端。监听线程自己跑，句柄留着只为看清返回的地址。
    let _debug_listener = hx2_gm::spawn_listener(
        &debug_address,
        Arc::new(session::contract::gm::DebugHandler::new(Arc::clone(&state))),
    )?;

    let login_listener = TcpListener::bind((LOGIN_HOST, login_port))?;
    println!("[hx2-server] 登录/选角服监听 {LOGIN_HOST}:{login_port}");
    let scene_listener = TcpListener::bind(("127.0.0.1", scene_port))?;
    println!("[hx2-server] 场景服监听 127.0.0.1:{scene_port}");

    // 世界循环：全部游戏状态都存在这一条线程里，业务函数直接借 `&mut WorldState`，
    // 不经过任何锁。登录/选角线程只碰数据库，场景服读线程只做 IO 和拆包。
    let loop_state = Arc::clone(&state);
    thread::spawn(move || {
        session::WorldLoop::new(loop_state).run(command_receiver);
    });

    // 场景服：每条连接一个读线程 + 一个写线程，读线程把上行包翻译成命令投给世界循环。
    //
    // 这里不用 `accept_loop`：它的 handler 要求 `Sync`，而 `mpsc::Sender` 不是 Sync。
    // 场景服本来就是「每条连接各自拷一份 Sender」，直接写循环更直白。
    let scene_commands = command_sender.clone();
    thread::spawn(move || {
        let mut connection_id = 0u64;
        for incoming in scene_listener.incoming() {
            match incoming {
                Ok(stream) => {
                    connection_id += 1;
                    let commands = scene_commands.clone();
                    thread::spawn(move || {
                        if let Err(error) = session::domain::world::scene::handle_scene(stream, connection_id, &commands) {
                            println!("[场景服] 连接结束: {error}");
                        }
                    });
                }
                Err(error) => eprintln!("[场景服] accept 失败: {error}"),
            }
        }
    });

    accept_loop(login_listener, "登录服", session::contract::login::handle_login, state)
}

fn accept_loop<H>(
    listener: TcpListener,
    label: &'static str,
    handler: H,
    state: Arc<AppState>,
) -> io::Result<()>
where
    H: Fn(TcpStream, Arc<AppState>) -> io::Result<()> + Send + Sync + 'static,
{
    let handler = Arc::new(handler);
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                // ponytail: 一连接一线程。目标就是 ≤6 个客户端，线程模型够用，
                // 上 async 运行时属于没被要求的抽象。
                let state = Arc::clone(&state);
                let handler = Arc::clone(&handler);
                thread::spawn(move || {
                    if let Err(error) = handler(stream, state) {
                        println!("[{label}] 连接结束: {error}");
                    }
                });
            }
            Err(error) => eprintln!("[{label}] accept 失败: {error}"),
        }
    }
    Ok(())
}
