//! 世界域的运行时开关。
//!
//! 这些状态跟着世界循环一起改，**不进存档**：移动模式是客户端动作选择，
//! gap 面板是联调用的位置对比面板，两者都在角色下线时自然失效。

use std::collections::HashMap;

/// 世界域的瞬时开关，由 crate::session::WorldState 持有。
#[derive(Default)]
pub struct WorldRuntime {
    /// 每个在线角色的移动模式：0 走 / 1 跑 / 2 坐。
    ///
    /// 客户端按切换键只发一个**空体** 0x102C，由服务端轮换状态再回包它才换动作；
    /// 依据前人脚本 hx2_movement_mode_hotfix.py 的上行 body_length=6。
    pub move_modes: HashMap<i64, u8>,
    /// 开了「移动 gap 面板」的角色，value 是上次推送的 tick 毫秒数。
    ///
    /// 面板走系统消息通道 4（SMT_HELP，屏幕上方固定公告位），每 GAP_PANEL_INTERVAL_MS
    /// 推一条，内容是「跑了多久 / 应该走过几格 / 服务端插值位置 / 目的地」。用户拿它跟
    /// 画面上人物实际位置对比，就能量出客户端动画和服务端插值的差。
    pub gap_panels: HashMap<i64, u64>,
}

impl WorldRuntime {
    pub fn new() -> Self {
        Self::default()
    }
}
