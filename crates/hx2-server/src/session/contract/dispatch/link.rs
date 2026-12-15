//! 连接生命周期：场景服接入与断开。

use crate::session::domain::world::scene_enter::leave_world;
use crate::session::domain::world::world_loop::{Delayed, DelayedAction};
use crate::session::domain::world::world_tick::save_actor_position;
use crate::session::{LOGOUT_COUNTDOWN_SECONDS, SessionState, WorldLoop};
use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::Arc;

impl WorldLoop {
    pub(super) fn cmd_attach(&mut self, connection_id: u64, peer: String, stream: TcpStream, writer: Sender<Vec<u8>>, enter_code: u32, shutdown: Arc<AtomicBool>) {
        let Self { state: _, world_state: _, sessions, delayed: _, .. } = self;
        println!("[{peer}] 场景服接入 connection_id={connection_id}");
        sessions.insert(
            connection_id,
            SessionState::new(peer, stream, writer, enter_code, shutdown),
        );
    }

    pub(super) fn cmd_detach(&mut self, connection_id: u64) {
        let Self { state, world_state, sessions, delayed: _, .. } = self;
        if let Some(session) = sessions.remove(&connection_id) {
            leave_world(&*state, world_state, &session.peer, session.my_thing);
        }
    }

    pub(super) fn cmd_logout(&mut self, connection_id: u64, flag: u32, now_ms: u64) {
        let Self { state, world_state, sessions, delayed, .. } = self;
        let Some(session) = sessions.get(&connection_id) else {
            return;
        };
        let what = if flag == 1 { "返回人物选择" } else { "离开游戏" };
        println!(
            "[{}]   客户端请求{what}（flag={flag}）→ 开始 {LOGOUT_COUNTDOWN_SECONDS} 秒退出倒计时",
            session.peer
        );
        if let Some(actor_id) = session.my_actor_id {
            save_actor_position(&*state, world_state, actor_id);
        }
        // 第一条「您将在 N 秒后退出游戏」也走延时任务（due_ms = now_ms），
        // 这样倒计时只有一个出口，不会出现「立刻发一条 + 延时又发一条」的重复。
        // 不能像以前那样立刻 close_socket：那样倒计时窗一条消息都收不到，
        // 用户看到的就是「点了离开游戏直接掉线、没有倒计时」。
        //
        // **每秒必须重发一条动作 1**：窗口 245 自己没有定时器
        // （`sub_1004E300` 建窗只取子控件 + 设一次初始文本，没有 SetTimer），
        // `sub_1004E410` 也是收一条刷一次文本、不会自己减。
        // 所以「5 4 3 2 1」这个递减完全由服务端驱动：
        // 第 0 秒发 5、第 1 秒发 4 … 第 4 秒发 1，第 5 秒发动作 2、第 6 秒发动作 3。
        // 第一条必须**晚** 500ms：客户端的 (4138,3) 总线注册发生在
        // 它把上行 0x102A 发出去**之后**（sub_10070360 / sub_10074EE0 里
        // 先组包发 4138，再 sub_1006FFA0 / sub_10075270 注册），
        // 服务端如果 0 延迟回第一条，回包会赶在注册完成之前到、被丢掉，
        // 用户看到的就是「窗口弹了但没有数字」。
        const LOGOUT_FIRST_TICK_DELAY_MS: u64 = 500;
        for elapsed in 0..LOGOUT_COUNTDOWN_SECONDS {
            delayed.push(Delayed {
                due_ms: now_ms + LOGOUT_FIRST_TICK_DELAY_MS + elapsed as u64 * 1000,
                connection_id,
                action: DelayedAction::SendLogoutTick {
                    seconds_left: LOGOUT_COUNTDOWN_SECONDS - elapsed,
                },
            });
        }
        let countdown_done_ms = now_ms + LOGOUT_COUNTDOWN_SECONDS as u64 * 1000;
        delayed.push(Delayed {
            due_ms: countdown_done_ms,
            connection_id,
            action: DelayedAction::SendLogoutSaving,
        });
        delayed.push(Delayed {
            due_ms: countdown_done_ms + 1000,
            connection_id,
            action: DelayedAction::SendLogoutQuit {
                // flag=1 返回人物选择（小退）：只断连接，不发动作 3。
                // flag=2 离开游戏（大退）：发动作 3，客户端关进程。
                return_to_select: flag == 1,
            },
        });
    }
}
