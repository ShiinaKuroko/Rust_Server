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

use hx2_world::World;

use crate::session::domain::actor::runtime::ActorRuntime;
use crate::session::domain::chat::ChatState;
use crate::session::domain::item::ItemState;
use crate::session::domain::mount::MountState;
use crate::session::domain::status::StatusState;
use crate::session::domain::world::runtime::WorldRuntime;

/// 世界本身 + 全部「跟着世界一起改」的运行时状态。
///
/// 这些字段放在一起是因为改动要「同时可见」：进图同时改 `world` 和 `actors`，
/// 存盘节拍同时改 last_save_ms 和 items.wear_counters
/// 不加锁、不拆开。
///
/// key 域约定：runtime.move_modes / items.wear_counters / actors 的 key 都是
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
    /// 每个在线角色的瞬时状态：当前血量/法力、技能冷却。
    ///
    /// 不落库：这三是「下线即失效」的量，进图按面板满血满蓝重建。
    pub actors: HashMap<i64, ActorRuntime>,
    /// 状态域自持的运行时状态（喝药 / 卷轴挂上的 BUFF）。
    pub status: StatusState,
    /// 坐骑域自持的运行时状态（谁正骑着、骑的哪只）。
    pub mount: MountState,
    /// 物品域自持的运行时状态（地面掉落箱、开箱节流、耐久计数）。
    pub items: ItemState,
    /// 世界域自持的运行时开关（移动模式、gap 面板）。
    pub runtime: WorldRuntime,
    /// 聊天域运行时状态（发言冷却与重复刷屏检测）。
    pub chat: ChatState,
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
            actors: HashMap::new(),
            status: StatusState::new(),
            mount: MountState::new(),
            items: ItemState::new(),
            runtime: WorldRuntime::new(),
            chat: ChatState::new(),
        }
    }
}
