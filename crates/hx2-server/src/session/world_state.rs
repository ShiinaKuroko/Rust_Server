//! 世界状态：世界循环独占的全部可变游戏数据。
//!
//! 这里**没有锁**。原厂整个逻辑跑在一个线程里 —— `SrcServer` 全模块只有 29 处
//! 临界区，ThingServer / AttackServer / ContainerServer / SkillServer 一律 0 锁，
//! 靠「同一条逻辑线程」保证有序。现在照这个形状写：`WorldLoop` 是进程里唯一持有
//! `&mut WorldState` 的地方，读线程只投 `ClientCommand`、不碰这份数据，
//! 所以状态修改天然有序，也不存在加锁顺序。
//!
//! `database` **不在**这里：SQLite 的 `Connection` 不是 Sync，而且登录/选角线程
//! 也在用它——那是外部资源锁，生命周期与世界状态不同。

use std::collections::{HashMap, HashSet};

use hx2_actor::status::ActiveStatus;
use hx2_world::World;

use crate::actor_runtime::ActorRuntime;
use crate::endure_flow::WearCounter;

/// 世界本身 + 全部「跟着世界一起改」的运行时状态。
///
/// 这些字段放在一起是因为改动要「同时可见」：进图同时改 `world` 和 `actors`，
/// 存盘节拍同时改 `last_save_ms` 和 `wear_counters`。由世界循环独占持有，
/// 不加锁、不拆开。
///
/// key 域约定：`move_modes` / `wear_counters` / `actors` 的 key 都是
/// 角色实体 id（`ThingId.0`），即 `actor_id as i64`，三者必须一致。
pub struct WorldState {
    /// 谁在哪张图、看得见谁。单进程单世界。
    pub world: World,
    /// 上一次定时存盘的 tick 毫秒数（`AUTO_SAVE_INTERVAL_MS` 节拍）。
    pub last_save_ms: u64,
    /// 上一次让怪物游荡的 tick 毫秒数。
    pub last_monster_tick_ms: u64,
    /// 已经按刷怪表放过怪的地图。地图只在第一次被加载时刷怪，而且是常驻的。
    ///
    /// 上限：只增不减（没有「地图卸载 / 怪物清空」的概念）。将来要做地图回收，
    /// 必须同时从这里移除，否则那张图再进来时不会补刷。
    pub spawned_maps: HashSet<i32>,
    /// 每个在线角色的移动模式：0 走 / 1 跑 / 2 坐。
    ///
    /// 客户端按切换键只发一个**空体** `0x102C`，由服务端轮换状态再回包它才换动作；
    /// 依据前人脚本 `hx2_movement_mode_hotfix.py` 的上行 `body_length=6`。
    pub move_modes: HashMap<i64, u8>,
    /// 每个在线角色攒下的耐久事件（攻击/受伤/死亡次数），存盘节拍里统一结算。
    /// 每击落库会让 SQLite 成为瓶颈，攒批完全等价（见 `crate::endure_flow`）。
    pub wear_counters: HashMap<i64, WearCounter>,
    /// 每个在线角色的瞬时状态：当前血量/法力、技能冷却。
    ///
    /// 不落库：这三是「下线即失效」的量，进图按面板满血满蓝重建。
    pub actors: HashMap<i64, ActorRuntime>,
    /// 每个在线角色生效中的状态（喝药 / 卷轴挂上的），按到期时刻结算。
    ///
    /// 和 `actors` 同一生命周期，不落库。key 与 `actors` 一致（角色实体 id）。
    pub statuses: HashMap<i64, Vec<ActiveStatus>>,
    /// 开了「移动 gap 面板」的角色，value 是上次推送的 tick 毫秒数。
    ///
    /// 面板走系统消息通道 4（`SMT_HELP`，屏幕上方固定公告位），每
    /// [`GAP_PANEL_INTERVAL_MS`] 推一条，内容是「跑了多久 / 应该走过几格 /
    /// 服务端插值位置 / 目的地」。用户拿它跟画面上人物实际位置对比，
    /// 就能量出客户端动画和服务端插值的差。
    pub gap_panels: HashMap<i64, u64>,
    /// 每个在线角色当前的骑乘状态（坐骑外观组 + 坐骑 ID）。
    ///
    /// key 与 `move_modes` 一致（角色实体 id）。不落库：骑乘是「下线即失效」的
    /// 表现态，进图时客户端自己站着，服务端不需要恢复。
    pub riding: HashMap<i64, super::ride::RidingState>,
}

impl Default for WorldState {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldState {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            last_save_ms: 0,
            last_monster_tick_ms: 0,
            spawned_maps: HashSet::new(),
            move_modes: HashMap::new(),
            wear_counters: HashMap::new(),
            actors: HashMap::new(),
            statuses: HashMap::new(),
            gap_panels: HashMap::new(),
            riding: HashMap::new(),
        }
    }
}
