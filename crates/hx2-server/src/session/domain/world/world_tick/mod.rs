//! 世界节拍：刷怪、怪物游荡、定时存盘。

use hx2_world::thing::ThingId;
use std::sync::Arc;
use crate::session::{AppState, Config, POINTS, Thing, World, WorldState, actor};
use crate::session::domain::status::{tick_statuses};
use crate::session::domain::mount::{tick_casts, tick_riding};
use crate::session::domain::item::dropchest::tick_drop_chests;

use hx2_world::Behavior;

mod spawn;
mod monster;
mod panel;
mod save;


use monster::tick_monsters;
use panel::tick_gap_panels;
use save::save_online_players;

pub(crate) use spawn::spawn_map_things;
pub(crate) use save::save_actor_position;
/// 怪物实体 ID 的起点 = **0x0201_0000**。
///
/// 这个段号是客户端硬约定，有两条实证：
/// 1. 伪服 `hx2stub/.../hx2server/world.py:223` 里 `next_uid = 0x02010000`，怪物 uid 从这里分配；
/// 2. 伪服运行日志里客户端打怪回传的攻击目标 `target=33558529` = `0x0201_0001`
///    （`hx2stub/run/hx2_protocol_probe.log`），说明客户端认 0x0201 段是「可攻击的怪」。
///
/// 之前这里写成 `0x0202_0000`（伪服日志里 `unknown world spawn uid=33685504` 那个段），
/// 客户端能靠公共上下文 class 2 工厂把东西画出来，但**不把它当怪**，
/// 于是右键点上去连攻击包都不发 —— 这就是「怪物看得见却打不着」的根因。
const MONSTER_THING_ID_BASE: i64 = 0x0201_0000;

/// NPC 实体 ID 的起点。跟怪物一样用 high 段，避免和玩家 actor_id 撞；
/// 另起一段是为了以后怪物死亡/重生时不会把 NPC 的 uid 也搅进去。
const NPC_THING_ID_BASE: i64 = 0x0203_0000;

/// NPC 默认发包间隔（走路）：**900 毫秒一格**。
///
/// 2026-12-01 用户逐档实测定下来的基准：900 连续不断，905 还有点抖，906 更明显。
///
/// 动画快慢由 `speed_level`（客户端属性 40，公共上下文 `+0x34`）决定，
/// 服务端控的是「隔多久发下一格」：间隔短于动画时长会瞬移，长于动画时长会走一格停一下。
/// 两个参数必须配对，走路模式（+0x30 = 0）配 LV3 + 900。
const NPC_WALK_STEP_MS: u32 = 900;

/// 怪物默认发包间隔（跑步）：**306 毫秒一格**，配 `speed_level = 4`。
///
/// 2026-12-01 用 NPC 跑步的实测值先套进来试：LV4 的动画在 300~312ms 之间最顺，
/// 取中点 306。怪物和 NPC 走同一套客户端动画代码，先按同一组数值验证。
const MONSTER_RUN_STEP_MS: u32 = 306;

/// 怪物默认移速等级（客户端属性 40）：4 = 正常跑步速度。
///
/// 实测 0 像乌龟爬、2 更快、4 正常、8 快到像脱离战斗复原的动作。
const MONSTER_RUN_SPEED_LEVEL: u8 = 4;

/// NPC 速度快照值，只用于 nMoveSpeed 快照和 100000/speed 的回退口径。
///
/// 公共上下文 +0x30 现在写移动模式（属性 39），不再是速度数值。
const NPC_RUN_SPEED: i16 = 350;

/// 一个 64ms 定时器轮（对齐原版 GameServer 的 tick 间隔 15.625 Hz）。
///
/// 一轮做四件事：结算生效中的状态（喝药 / 卷轴）、每 AUTO_SAVE_INTERVAL_MS 把在线
/// 玩家的位置写回库、同一节拍结算装备耐久、让怪物在出生点附近踱步。
/// 击杀后的尸体清理、真正追人的怪物 AI 还没接。
pub fn tick(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    // 状态排在最前：药品每秒回复要尽量贴着自己的 cadence 结算，
    // 不能被存盘 / 耐久这些「每隔几十秒才一次」的活挡在后面。
    tick_statuses(state, world_state, now_ms);
    // 骑乘时长结算：每满 5 分钟喂一次「饥饿度 +1 / 亲密度 +2」。
    // 放在状态结算后面：它只碰坐骑表，和药品/卷轴的 cadence 无耦合。
    tick_riding(state, world_state, now_ms);
    // 坐骑技能读条：1.5 秒到期就执行。和骑乘结算同频，都是坐骑子系统的事。
    tick_casts(state, world_state, now_ms);
    let save_due = if now_ms.saturating_sub(world_state.last_save_ms)
        >= hx2_net::session::AUTO_SAVE_INTERVAL_MS as u64
    {
        world_state.last_save_ms = now_ms;
        true
    } else {
        false
    };
    if save_due {
        save_online_players(state, world_state, now_ms);
        // 耐久与存盘同节拍：磨损结果本来就要落盘，合成一次 IO。
        crate::session::domain::item::endure::settle_endure(state, world_state);
    }
    tick_drop_chests(state, world_state);
    tick_monsters(state, world_state, now_ms);
    tick_gap_panels(state, world_state, now_ms);
}

/// 「移动 gap 面板」的推送间隔（毫秒）。
///
/// 200ms 是折中：更密（64ms 一拍）会把系统消息通道刷爆，客户端提示窗
/// 每帧重排一次会闪；更稀（500ms）则跑起来看不出数字连续变化。
const GAP_PANEL_INTERVAL_MS: u64 = 200;

/// 怪物行为轮询间隔。
///
/// 只决定「服务端多久看一次谁该动了」，不再等于「走一格的间隔」——
/// 每格耗时由实体自己的 `MonsterState::next_move_ms` 控制，按移速算：
/// `100000 / nMoveSpeed` 毫秒（`SPEED_DIVIDEND / nMoveSpeed`，与原厂一致）。
/// 之前这里固定 3 秒一步，客户端走完一格就站着等下一条包，所以「一步一停」。
///
/// **2026-11-27 改成 0（每拍都查）**：主循环一拍 64ms，这里再压一个 100ms 门限
/// 会让怪物实际每 128ms 才被看一次，而 `next_move_ms` 又是按拍对齐算的，
/// 于是 333ms 那一档被顶成 384ms（慢 15%）、250ms 那档成 256ms（+2.4%）——
/// 不同速度档误差不一样，走起来就是「忽快忽慢」。去掉门限后粒度等于主循环
/// 的 64ms，任何档位的误差都不超过一拍。
const MONSTER_TICK_INTERVAL_MS: u64 = 0;

/// 怪物离出生点最远能走多少格。超出就往回走，避免漂出玩家视野。
const MONSTER_WANDER_RADIUS: i16 = 4;

/// 巡逻到角落后停多久（毫秒）。
///
/// 原厂 `PATROLTYPE_FIXED` 每到一个巡逻点等 `pStayTime`（由巡逻点表给），
/// 我们还没有巡逻点表，用一个固定值顶着 —— 站着东张西望一下再走，
/// 比一刻不停地绕圈自然。怪物停久一点（2 秒），NPC 守卫停短一点（1 秒）。
const MONSTER_PATROL_STAY_MS: u64 = 2_000;
const NPC_PATROL_STAY_MS: u64 = 1_000;

/// 随机踱步：每 tick 在出生点 ±`MONSTER_WANDER_RADIUS` 内随机挪一格。
/// 游荡可走的四个方向：东 / 南 / 西 / 北。
///
/// 只走正交的理由见 `MonsterState::wander_dir` 的注释：斜向一步客户端会用
/// `FindPath` 自己补路线（`CreatureActionCSC.cpp:88`），补出来的路和服务端
/// 以为的那一格可能不一样，两边位置一分叉用户就看到「瞬移」。
const WANDER_DIRECTIONS: [(i16, i16); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// 涂过游荡范围的怪：到达边缘后停多久（毫秒）。用户 2026-12-13 要求 3 秒。
const WANDER_AREA_STAY_MS: u64 = 3_000;
