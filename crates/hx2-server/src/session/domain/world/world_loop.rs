//! 世界循环 —— 进程里唯一有权改游戏状态的线程。
//!
//! 为什么不用锁：原厂 GameServer 就是单逻辑线程（ThingServer / AttackServer /
//! ContainerServer / SkillServer 全模块零临界区），状态天然有序。照这个形状写，
//! 比给每个 HashMap 配一把锁再想办法排加锁顺序简单得多，也不会出现
//! 「A 线程刚看到半改完状态」这类问题。
//!
//! 数据流：
//! ```text
//! 读线程 --(ClientCommand)--> 世界循环 --(Sender<Vec<u8>>)--> 各连接写线程
//! ```
//! 读线程只拆包；改状态、发包、定时全在这里。
//!
//! 时钟：`recv_timeout(到下次 tick 的剩余时间)`。没有命令时每 64ms 醒一次做 tick，
//! 有命令就立刻处理且不推迟下一次 tick，所以不需要额外的定时线程。
//!
//! 唯一还需要加锁的是 `Database`（`AppState::database`）：登录/选角线程也在用它，
//! 而且 SQLite 连接本身不是 `Sync` 的。它是外部资源锁，不是游戏状态锁。

use crate::session::{AppState, ClientCommand, LOGOUT_COUNTDOWN_ACTION, LOGOUT_QUIT_ACTION, LOGOUT_SAVING_ACTION, SessionState, WorldState};
use crate::session::domain::world::movement::send_logout_countdown;
use crate::session::domain::world::scene::send_change_map;
use crate::session::domain::world::scene::sync_view;
use crate::session::domain::world::scene_enter::leave_world;
use crate::session::domain::world::world_tick::tick;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;


/// 一个定时器轮的长度（毫秒）。
///
/// 原版 GameServer 是 15.625 Hz（64ms），但客户端「走一格」的时长是
/// `100000 / nMoveSpeed`（`SrcClient/BasicSys/GlobalFunc.cpp:51 Fun_GetFrame`），
/// 这个值几乎不可能是 64 的整数倍。64ms 的轮询粒度会让发包时刻在 ±64ms 内
/// 抖动，一旦提前于客户端动画时长，上一格动画就被打断 —— 表现就是「跑停跑停」。
/// 降到 16ms 后抖动收敛到 ±16ms，落在动画末尾的容差内。
/// 6 个客户端的量级下这个频率没有压力。
pub const TICK_INTERVAL_MS: u64 = 16;

/// MAC 通过后等多久才发 change-map。
///
/// 客户端收到 (5,4) 才开始读地图，而 Controller.dll 要把 socket receiver 从
/// `CMapChangingLinkSink` 换到 `CRunClientLinkSink`，中间需要几百毫秒（伪服同款时序）。
/// 原来是读线程自己 sleep 250ms——单线程化后会卡住整个世界，改成延时任务。
pub(crate) const CHANGE_MAP_DELAY_MS: u64 = 250;

/// 给所有在线玩家做视野差分的间隔（毫秒）。见 `WorldLoop::tick`。
const VIEW_SYNC_INTERVAL_MS: u64 = 500;

pub(crate) struct Delayed {
    pub(crate) due_ms: u64,
    pub(crate) connection_id: u64,
    pub(crate) action: DelayedAction,
}

pub(crate) enum DelayedAction {
    /// MAC 通过后补发 (5,4) change-map —— 客户端读地图的唯一触发源。
    SendChangeMap { actor_id: u32 },
    /// 退出倒计时每秒一条：窗口 245 显示「您将在 N 秒后退出游戏」。
    ///
    /// 客户端窗口自己没有定时器，递增递减全靠服务端一条条喂，见 `handle_command`
    /// 里 `ClientCommand::Logout` 的注释。
    SendLogoutTick { seconds_left: u32 },
    /// 退出倒计时到点：下发动作 2，窗口 245 显示「正在保存人物数据」。
    SendLogoutSaving,
    /// 退出倒计时再 1 秒收尾。
    ///
    /// - `return_to_select == false`（大退/离开游戏）：下发动作 3，客户端
    ///   `sub_10074D80` 收到后 `PostMessage(WM_CLOSE)` + `PostQuitMessage(0)` 关掉整个游戏。
    /// - `return_to_select == true`（小退/返回人物选择）：**不能发动作 3**，
    ///   那个动作在客户端就是关进程；只断掉场景服连接，让客户端回选人页。
    SendLogoutQuit { return_to_select: bool },
    /// 小退包发出后的兜底：客户端不认 (5,9) 也要把会话收掉，否则读线程永远卡在 read 上。
    ForceCloseLogout,
    /// 读条蓄气完成，下发 `0x1008` 通知客户端进入正式释放。
    SkillPrepareOver {
        attacker: crate::session::ThingId,
        seq: u64,
        skill_id: u16,
        level: u16,
        target_uid: Option<u64>,
        target_x: i16,
        target_y: i16,
        check_id: u16,
    },
    /// 技能命中延迟结算（按 `Base_TimeHit` 触发，让飘字和刀光命中帧对齐）。
    SkillHit {
        attacker: crate::session::ThingId,
        skill_id: u16,
        effective_level: u16,
        target_uid: i64,
        cast_x: i16,
        cast_y: i16,
    },
    /// 怪物死亡倒地动画播完后清理实体并广播 `0x1002` 销毁包。
    RemoveCorpse { target_uid: i64 },
}

pub(crate) struct WorldLoop {
    pub(crate) state: Arc<AppState>,
    /// 游戏状态本体。独占，没有任何锁包着它。
    pub(crate) world_state: WorldState,
    /// 每条连接的会话状态，key 是 `connection_id`。
    pub(crate) sessions: HashMap<u64, SessionState>,
    /// 延时任务（目前只有 MAC 之后的 change-map）。每轮循环都查一次到期。
    pub(crate) delayed: Vec<Delayed>,
    /// 上一次给所有在线玩家做视野差分的时间戳（毫秒）。
    pub(crate) last_view_sync_ms: u64,
}

impl WorldLoop {
    pub fn new(state: Arc<AppState>) -> Self {
        Self {
            state,
            world_state: WorldState::new(),
            sessions: HashMap::new(),
            delayed: Vec::new(),
            last_view_sync_ms: 0,
        }
    }

    /// 跑起来，直到命令通道关闭（所有连接线程都退出）。
    ///
    /// 每轮的业务处理都包在 `catch_unwind` 里：一个畸形上行包触发的 panic
    /// 不能带走整条世界循环——线程死了进程和端口还在，玩家看到的是
    /// 「连上了但什么都不动」，比直接崩掉更难查（审查 P1-2）。
    pub fn run(mut self, commands: Receiver<ClientCommand>) {
        let mut next_tick_ms =
            crate::session::domain::actor::runtime::now_ms() + TICK_INTERVAL_MS;
        loop {
            // 数据库锁一旦毒化，全 crate 那 20 处 `.lock().ok()` / `let Ok(..) else { return }`
            // 就全部静默失败：世界照跑、客户端照动，但下线不存盘、GM 接口失效，
            // 不重启根本发现不了。用户 2026-11-22 拍板选「宁可当场退出」（审查 S1）。
            // 检查放在每轮开头，是为了不管谁毒化的（读线程、登录线程、世界循环自己）都能兜住。
            if self.state.database.is_poisoned() {
                eprintln!(
                    "[世界循环] 数据库锁已毒化：之后的存档都不会写入，进程立即退出。重启后从上次存档恢复。"
                );
                std::process::abort();
            }

            let now_ms = crate::session::domain::actor::runtime::now_ms();
            // 睡到下一次 tick；期间有命令就会提前醒来。
            let wait_ms = next_tick_ms.saturating_sub(now_ms).max(1);
            let mut command = match commands.recv_timeout(Duration::from_millis(wait_ms)) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };

            // 必须重取时钟：`recv_timeout` 可能睡掉几十毫秒，拿睡前的 now 算延时任务
            // 的到期时间会把 change-map 推到 MAC 之后 186~314ms（审查 P2-1）。
            let now_ms = crate::session::domain::actor::runtime::now_ms();
            // 命令处理与 tick 分两个 panic 域（审查 B1）：
            //   - 命令 panic 不能饿死 tick（否则怪物不动、在线位置永不存盘）；
            //   - tick panic 不能阻断节拍推进（否则 next_tick_ms 永不前进，
            //     wait_ms 恒为 1ms，退化成每秒近千次 recv_timeout + 世界静默停摆）。
            let handled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if let Some(command) = command.take() {
                    self.handle_command(command, now_ms);
                }
                // 延时动作每轮都查，别等 tick：change-map 早 64ms 发出去只会更好。
                self.fire_due_delays(now_ms);
            }));
            if handled.is_err() {
                // 默认 panic hook 已经把栈打到 stderr 了，这里只补一句「还活着」。
                eprintln!(  // ponytail: 只报警不重建会话，panic 后这一轮的半截状态留到下一轮自然覆盖。
                    "[世界循环] 第 {now_ms}ms 处理命令时 panic，跳过本轮继续运行（游戏状态可能不完整）"
                );
            }

            if now_ms >= next_tick_ms {
                // 节拍推进必须在 tick 的闭包**外**：tick 自己 panic 也要进入下一拍。
                let ticked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.tick(now_ms);
                }));
                if ticked.is_err() {
                    eprintln!("[世界循环] 第 {now_ms}ms tick panic，本拍作废（游戏状态可能不完整）");
                }
                // 用 now 重新起算而不是累加：万一某一轮被慢操作拖住，不会连续补跑多次 tick。
                next_tick_ms = now_ms + TICK_INTERVAL_MS;
            }
        }
    }

    fn fire_due_delays(&mut self, now_ms: u64) {
        let pending = std::mem::take(&mut self.delayed);
        self.delayed = Vec::with_capacity(pending.len());
        for delayed in pending {
            if delayed.due_ms <= now_ms {
                self.run_delayed(delayed);
            } else {
                self.delayed.push(delayed);
            }
        }
    }

    fn run_delayed(&mut self, delayed: Delayed) {
        let connection_id = delayed.connection_id;
        // action 会被 match 移走，到期时间要提前拷出来。
        let due_ms = delayed.due_ms;
        // 清理尸体不依赖击杀者是否还在线，放在 session 查找之前。
        if let DelayedAction::RemoveCorpse { target_uid } = delayed.action {
            let broadcasts = self
                .world_state
                .world
                .leave(crate::session::ThingId(target_uid))
                .unwrap_or_default();
            for broadcast in &broadcasts {
                let ids: Vec<i64> = broadcast.recipients.iter().map(|id| id.0).collect();
                self.state.registry.send_many(&ids, &broadcast.packet);
            }
            return;
        }
        // 先把要用的东西拷出来：下面改 world_state / sessions 时不能再借这条会话。
        let (peer, writer, my_thing) = {
            let Some(session) = self.sessions.get(&connection_id) else {
                // 连接在延时期间断了，没什么可发的。
                return;
            };
            (session.peer.clone(), session.writer.clone(), session.my_thing)
        };
        match delayed.action {
            DelayedAction::SendChangeMap { actor_id } => {
                if let Err(error) = send_change_map(&self.state, &peer, actor_id, &writer) {
                    println!("[{peer}] change-map 发送失败: {error}");
                }
            }
            DelayedAction::SendLogoutTick { seconds_left } => {
                // 窗口 245 的 action 3：显示「您将在 N 秒后退出游戏」。
                if let Some(thing_id) = my_thing {
                    if let Err(error) = send_logout_countdown(
                        &writer,
                        thing_id,
                        LOGOUT_COUNTDOWN_ACTION,
                        seconds_left * 1000,
                    ) {
                        println!("[{peer}] 倒计时包发送失败: {error}");
                    }
                }
                println!("[{peer}]   倒计时 {seconds_left} 秒");
            }
            DelayedAction::SendLogoutSaving => {
                // 窗口 245 的 action 4：显示「正在保存人物数据」。
                if let Some(thing_id) = my_thing {
                    let _ = send_logout_countdown(&writer, thing_id, LOGOUT_SAVING_ACTION, 0);
                }
                println!("[{peer}]   倒计时到点 → 下发「正在保存人物数据」");
            }
            DelayedAction::ForceCloseLogout => {
                println!("[{peer}]   小退兜底：客户端 3 秒内没断，服务端主动收会话");
                let Self {
                    state,
                    world_state,
                    sessions,
                    ..
                } = self;
                if let Some(session) = sessions.get(&connection_id) {
                    leave_world(&*state, world_state, &session.peer, session.my_thing);
                    session.shutdown.store(true, Ordering::Relaxed);
                    session.close_socket();
                }
            }
            DelayedAction::RemoveCorpse { .. } => unreachable!("RemoveCorpse 已在 session 查找前处理"),
            DelayedAction::SkillPrepareOver {
                attacker,
                seq,
                skill_id,
                level,
                target_uid,
                target_x,
                target_y,
                check_id,
            } => {
                crate::session::domain::combat::finish_skill_prepare(
                    &mut self.world_state,
                    &peer,
                    attacker,
                    seq,
                    skill_id,
                    level,
                    target_uid,
                    target_x,
                    target_y,
                    check_id,
                    &writer,
                );
            }
            DelayedAction::SkillHit {
                attacker,
                skill_id,
                effective_level,
                target_uid,
                cast_x,
                cast_y,
            } => {
                let Self {
                    state,
                    world_state,
                    delayed,
                    ..
                } = self;
                if let Err(error) = crate::session::domain::combat::resolve_skill_hit(
                    state,
                    world_state,
                    delayed,
                    connection_id,
                    &peer,
                    attacker,
                    skill_id,
                    effective_level,
                    target_uid,
                    cast_x,
                    cast_y,
                    due_ms,
                    &writer,
                ) {
                    println!("[{peer}]   技能命中结算失败: {error}");
                }
            }
            DelayedAction::SendLogoutQuit { return_to_select } => {
                // 动作 3 是客户端唯一「清场景 UI + 回登录窗」的入口，大小退都靠它：
                // 小退注册的是 CReSelectActorProcess（sub_10070230 case 3 →
                // sub_10070010 关掉所有窗口、末尾 (50,16) 把登录窗显示出来）；
                // 大退注册的是 CExitGameConfirmBox（sub_10074D80 case 3 →
                // PostMessage(WM_CLOSE) + PostQuitMessage(0) 关掉整个进程）。
                // 之前小退改发 (5,9) 完全没反应：version.1 的 main 9 是 InteractClient，
                // 不是参考源码 2009 版那个 ROOTTHING_SC_MAIN_SELECT。
                if let Some(thing_id) = my_thing {
                    let _ = send_logout_countdown(&writer, thing_id, LOGOUT_QUIT_ACTION, 0);
                }
                if return_to_select {
                    // 小退：动作 3 之后客户端还要把登录窗摆出来，立刻断会抢在它前面。
                    // 留 1.5 秒再收会话，客户端那边会自己弹「连接服务器(S)失败,请重新登陆」。
                    println!(
                        "[{peer}]   倒计时结束 → 下发退出动作（返回人物选择），1.5 秒后断开场景服"
                    );
                    self.delayed.push(Delayed {
                        due_ms: due_ms + 1500,
                        connection_id,
                        action: DelayedAction::ForceCloseLogout,
                    });
                    return;
                }
                println!("[{peer}]   倒计时结束 → 下发退出动作（客户端自己关窗退出）");
                // 大退：客户端收到动作 3 就 PostQuitMessage，这里立刻收会话，
                // 否则九宫格里会留一个幽灵玩家、读线程永远卡在无超时的 read 上。
                let Self {
                    state,
                    world_state,
                    sessions,
                    ..
                } = self;
                if let Some(session) = sessions.get(&connection_id) {
                    leave_world(&*state, world_state, &session.peer, session.my_thing);
                    session.shutdown.store(true, Ordering::Relaxed);
                    session.close_socket();
                }
            }
        }
    }

    fn tick(&mut self, now_ms: u64) {
        let Self {
            state, world_state, ..
        } = self;
        tick(state, world_state, now_ms);

        // 视野兜底：玩家自己走动时会 sync_view，但站着不动时，怪物/NPC 在他
        // 九宫格里进进出出没人管 —— 走远的模型会一直挂着，走近的又不会出现。
        // 每 500ms 给所有在线玩家做一次差分，代价是每人一次快照比较。
        if now_ms.saturating_sub(self.last_view_sync_ms) < VIEW_SYNC_INTERVAL_MS {
            return;
        }
        self.last_view_sync_ms = now_ms;
        let Self {
            world_state,
            sessions,
            ..
        } = self;
        for session in sessions.values_mut() {
            let Some(thing_id) = session.my_thing else {
                continue;
            };
            let _ = sync_view(
                world_state,
                &session.peer,
                thing_id,
                &mut session.published,
                &session.writer,
            );
        }
    }
}
