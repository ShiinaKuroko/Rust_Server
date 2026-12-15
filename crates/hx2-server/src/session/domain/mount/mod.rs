//! 骑乘（坐骑）系统。
//!
//! 客户端侧链路（ThingClient 的 CActorPart_Ride）：
//!
//! ```text
//! 建主角 sub_1000E500 → 7 个部件里第 5 个是 CHeroPart_Ride（无条件创建）
//!   CActorPart_Ride::Create 只做三件事：取 vtable、存 master、注册三条消息
//!     0x105F 上骑/切换   0x1060 下骑   0x1061 骑乘配置表
//! ```
//!
//! **它自己不设置动作号**：上骑处理器只把实体挂进全局表，动作由
//! CHeroPart_Ride 的槽回调 sub_1001f050 决定 ——
//! GetPropNum(39)（移动模式）== 2 时 DoCommand(3)（坐），否则 DoCommand(2)（走）。
//!
//! 所以服务端只需要下发三条动作，**不要顺手补 0x102C / 属性帧**：
//! 实测那样会把刚建好的坐骑模型顶掉（人物只剩骑乘姿态、脚下空）。
//!
//! ## 外观组索引（最容易踩的坑）
//!
//! 0x105F 第二个 dword 是**外观组索引**，不是资源 ID。客户端拿它去坐骑外观表
//! 查键，查不到就静默 return —— 不报错、不打日志，表现是「人物摆出骑乘姿态、
//! 脚下空无一物」。version.1 客户端没有 horseavatar.cse，唯一能查的是
//! Horse.cse 的 12 条职业坐骑，所以组索引只能是 1..12。
//!
//! 组号 = RIDE_TIER_BASE_GROUP[档位] + (职业 - 1)，见
//! hx2_config::ride_group_for_character。
//!
//! ## 上下骑的完整序列
//!
//! ```text
//! 上骑：0x1060（清 cur）→ 0x1061（建表，current=当前坐骑）→ 0x105F（兜底上骑）
//! 下骑：0x1060 → 0x1061（current=0，保留记录）→ 刷新移动状态（send_move_mode）
//! ```
//!
//! `current` 必须跟着真实骑乘状态走：客户端 0x1061 处理器把它存进 this+0x14，
//! 右下角骑灵图像与骑灵菜单全按这个值判断有没有骑。留 0 会出现
//! 「人物骑上了、BUFF 也有、右下角图标不出」的现象。
//!
//! 为什么上骑要先发 0x1060：客户端 0x1061 处理器开头有「旧 cur 非 0 就只更新表、
//! 不触发上骑」，而它启动时 cur 已被坐骑表设成默认值 —— 不清 0 就永远骑不上去。
//!
//! 为什么下骑要补移动状态：只发 0x1060 客户端会「下马了还在飞」（服务端移速档位
//! 还停在骑乘档）。

mod panel;

mod cast;
mod command;
mod ride;
mod orb;
mod seal;
mod skill;
mod tick;

pub(crate) use cast::{start_cast, teleport_with_broadcast, tick_casts};
pub(crate) use command::{forget_waypoint, load_slot, map_name_of, record_waypoint};
pub(crate) use ride::{ride_down, ride_up};
pub(crate) use orb::unseal_mount;
pub(crate) use tick::{persist_intimacy_remainder, tick_riding};
pub(crate) use panel::{
    build_html, build_seal_confirm_html, build_seal_result_html, build_skills_html,
    build_waypoints_html,
};
pub(crate) use seal::{seal_mount, SealOutcome, SEAL_LIFESPAN_COST};
/// 坐骑域运行时状态：在线角色当前的骑乘表现（坐骑外观组 + 坐骑 ID）。
///
/// 不落库：骑乘是「下线即失效」的表现态，进图时客户端自己站着。
pub(crate) struct MountState {
    pub(crate) riding: std::collections::HashMap<i64, RidingState>,
    /// 坐骑技能的读条队列，见 `cast.rs`。
    pub(crate) casts: Vec<cast::PendingCast>,
    /// 「无影神行已发动、等玩家点地面」的角色集合。
    pub(crate) ground_teleport: std::collections::HashSet<i64>,
}

impl MountState {
    pub(crate) fn new() -> Self {
        Self {
            riding: std::collections::HashMap::new(),
            casts: Vec::new(),
            ground_teleport: std::collections::HashSet::new(),
        }
    }
}

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{ActiveStatus, StatusBonuses};
use hx2_config::{ride_group_for_character, RIDE_GROUP_MAX};
use hx2_db::actor;
use hx2_proto::wire;
use hx2_world::ThingId;

use crate::session::domain::world::movement::{send_move_mode, WALK_STYLE_RUN};
use crate::session::infra::send_via;
use crate::session::world_state::WorldState;
use crate::session::AppState;

/// 一条连接当前的骑乘状态。
///
/// ride_id 与 appearance_group 在 version.1 下同值（都是 1..12）：
/// 客户端 0x105F 的 lookup(id) 在只有 Horse.cse 的档案里查的就是这张表，
/// 所以「坐骑 ID」直接用外观组号，不会查空。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RidingState {
    pub ride_id: u32,
    pub appearance_group: u32,
    /// 骑乘者 actor_id。世界 tick 只拿得到 thing id（= map 的 key），
    /// 结算坐骑表要的是 actor_id，所以在建状态时一起存下来。
    pub actor_id: i32,
    /// **本次骑乘**的起点（毫秒），`None` = 还没被世界 tick 认领。
    ///
    /// 饥饿度就按「从这一点到现在的时长」结算，下马时随整个状态一起丢弃 ——
    /// 这是「饥饿度只算本次骑乘、下马清零」的实现方式（用户 2026-12-13 定）。
    ///
    /// **不要在上骑时直接用 `runtime::now_ms()` 填**：世界 tick 的时钟是
    /// `WorldLoop::run` 里的 `Instant::now()`，而 `runtime::now_ms()` 用的是
    /// 自己的 `OnceLock<Instant>`，两者起点不同。混用会让首拍算出巨额欠账
    /// （或永远算 0，一次都不结算）。所以起点由 tick 第一次看到时用**它自己的时钟**填。
    pub started_ms: Option<u64>,
    /// 本次骑乘已经处理到的相对毫秒（从 `started_ms` 起算）。
    ///
    /// 亲密度按「累计时长」涨，必须知道上一拍处理到哪；没有它，
    /// 每拍都会把整段骑乘时长重算一遍，亲密度会暴涨。
    pub processed_ms: u64,
    /// 本次骑乘已经发过的饥饿格数，避免同一格重复加。
    pub hunger_units: u64,
    /// 亲密度零头（毫秒，0 <= intimacy_ms < 5 分钟）。
    ///
    /// 上马时从 `actor_mounts.riding_ms` 读出来，下马时写回去 ——
    /// 这就是「亲密度跨上下马累计」与「饥饿度下马作废」的区别所在。
    pub intimacy_ms: u32,
}

/// 骑乘时使用的移速档位。
///
/// HERO_RUN_STEP_MS 是 9 档表（2000 / 936 / 468 / 312 / 234 / 187 / 156 / 134 / 117 毫秒），
/// 档 4 = 234ms 是默认跑速。骑乘坐骑后提到档 8（117ms，正好 2 倍），
/// 对应 EffectClient.res 里 TypeID 52 的「坐骑 200%」档。
///
/// **只改服务端实体，不下发移速帧**：实测下发会把刚建好的坐骑模型顶掉。
/// 客户端靠服务端位置插值跟上，视觉上仍然是连续的。
pub const RIDE_SPEED_LEVEL: u8 = 8;

/// 骑马状态组（StatusClient.res 里的 `Object 骑马状态 = 1465`，单档，PicID 6096）。
///
/// 客户端右下角那颗「骑灵图像」就是它画出来的：召唤后出现，点击弹「喂养骑灵」菜单，
/// 解除召唤后消失。字符串证据在 Warrant.txt —— 所有骑灵喂食物品（乾坤混元丹 50011、
/// 桂花糕 50017、饱食丹 51165 等 10 条）的描述都写着「用灵笛召唤骑灵后，点击右下角的
/// 骑灵图像即可在喂养骑灵选项里喂食」。
///
/// **下发的必须是 `ID` 属性（1000），不是对象序号（1465）**：客户端
/// `StatusClient!0x10002F60` 解析 res 时用第一个属性 `ID` 做 `unordered_map` 的键
/// （StatusClient.dll 属性名表：`ID` / `PicID` / `LightEffect` / `Time` / `Des` / `Effect`），
/// 而 `CStatus::Create`（0x100011F0）直接拿消息里的 group_id 查这张表。
/// 发 1465 查不到 → `0x100011F0` 返回 0 → 整条状态被丢弃，图标和 BUFF 都不出现。
pub const RIDE_STATUS_GROUP_ID: i32 = 1000;

/// 乘骑变速组（StatusClient.res 里的 `Object 乘骑变速 = 1456`，8 档，PicID 6097）。
///
/// 1 档 50% / 2 档 80% / 3 档 160% / 4 档 170% / 5 档 180% / 6 档 190% / 7 档 200% / 8 档 210%。
/// 骑术系统还没做，先固定 3 档（最基础的骑乘速度）。
///
/// 同上，`ID = 517` 才是客户端查表的键，对象序号 1456 查不到。
pub const RIDE_SPEED_STATUS_GROUP_ID: i32 = 517;

/// 坐骑最高骑灵等级（1..=5 级，对应移速上限 160%/170%/180%/190%/200%）。
pub const MOUNT_MAX_RIDE_LEVEL: u32 = 5;

/// 骑灵升级所需经验：下标 0..4 分别对应 1→2、2→3、3→4、4→5 级（升级后经验清零）。
pub const MOUNT_EXP_TO_NEXT: [u32; 4] = [1000, 2000, 4000, 6000];

/// 人物骑术经验累计门槛（跟人物走，换坐骑/封印不掉）：
/// 0级(160%) / 1000→1级(170%) / 3000→2级(180%) / 7000→3级(190%) / 9000→4级(200%) / 11000→5级(210%需人宠合一)。
pub const RIDE_SKILL_TIERS: [u32; 5] = [1000, 3000, 7000, 9000, 11000];

/// 当前骑灵等级升到下一级所需经验，满级（>=5）返回 None。
pub fn mount_exp_required(ride_level: u32) -> Option<u32> {
    if !(1..MOUNT_MAX_RIDE_LEVEL).contains(&ride_level) {
        return None;
    }
    Some(MOUNT_EXP_TO_NEXT[(ride_level - 1) as usize])
}

/// 根据人物累计骑术经验计算骑术等级（0..=5）。
pub fn ride_skill_level_of(ride_skill_exp: u32) -> u32 {
    RIDE_SKILL_TIERS
        .iter()
        .filter(|&&threshold| ride_skill_exp >= threshold)
        .count() as u32
}

/// 计算当前实际生效的乘骑变速状态档位（StatusClient.res 组 517 的 1 基档位）：
/// - 档 3=160% / 档 4=170% / 档 5=180% / 档 6=190% / 档 7=200% / 档 8=210%；
/// - 常规移速取 `min(骑术档位, 骑灵等级上限)`（最高 200%）；
/// - 仅当骑灵 5 级 + 骑术达到 5 级（>=11000）+ 已领悟被动「人宠合一」时解锁档 8（210%）。
pub fn effective_ride_speed_status_level(
    record: &hx2_db::mount::MountRecord,
    ride_skill_exp: u32,
) -> i32 {
    let ride_level = record.ride_level.clamp(1, MOUNT_MAX_RIDE_LEVEL);
    let skill_level = ride_skill_level_of(ride_skill_exp);
    if ride_level >= MOUNT_MAX_RIDE_LEVEL
        && skill_level >= 5
        && skill::has_skill(record, "人宠合一")
    {
        return 8;
    }
    let level_cap = 2 + ride_level as i32; // 1级→3(160%) .. 5级→7(200%)
    let skill_target = 3 + skill_level.min(4) as i32; // 0级→3(160%) .. 4级→7(200%)
    skill_target.min(level_cap)
}

/// 将乘骑变速档位（3..=8）换算为可读百分比（160..=210）。
pub fn ride_speed_percent(status_level: i32) -> u32 {
    let steps = (status_level - 3).clamp(0, 5) as u32;
    160 + steps * 10
}

/// 将乘骑变速状态档位（3..=8）映射为服务端实体 `HERO_RUN_STEP_MS` 档位（6..=8）。
pub fn world_speed_level_for_ride(status_level: i32) -> u8 {
    match status_level {
        ..=3 => 6,
        4 | 5 => 7,
        _ => 8,
    }
}

/// 若角色正在骑乘中且移速档位发生变化，先移除旧的乘骑变速状态再挂新档位，
/// 并同步服务端实体移速档，使升级/领悟后的移速加成无需下马即刻生效。
pub(crate) fn refresh_ride_speed_if_riding(
    world_state: &mut WorldState,
    actor_id: i32,
    new_status_level: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let uid = i64::from(actor_id);
    if !world_state.mount.riding.contains_key(&uid) {
        return Ok(());
    }
    let old_status = world_state
        .status
        .lists
        .get(&uid)
        .and_then(|list| {
            list.iter()
                .find(|s| s.group_id == RIDE_SPEED_STATUS_GROUP_ID)
                .cloned()
        });
    if old_status.as_ref().map(|s| s.level) == Some(new_status_level) {
        return Ok(());
    }
    let now_ms = crate::session::domain::actor::runtime::now_ms();
    // 客户端 StatusClient 收到同组 STATUS_ADD 时不覆盖已存在的旧档位，
    // 必须先发 STATUS_REMOVE 卸载旧档位，再发 STATUS_ADD 挂载新档位。
    if let Some(ref old) = old_status {
        crate::session::domain::status::send_status(
            writer,
            actor_id,
            old,
            now_ms,
            crate::session::domain::status::STATUS_REMOVE,
        )?;
    }
    let speed_status = build_ride_status(
        RIDE_SPEED_STATUS_GROUP_ID,
        new_status_level,
        "乘骑变速",
        now_ms,
    );
    crate::session::domain::status::send_status(
        writer,
        actor_id,
        &speed_status,
        now_ms,
        crate::session::domain::status::STATUS_ADD,
    )?;
    let list = world_state.status.lists.entry(uid).or_default();
    list.retain(|existing| existing.group_id != RIDE_SPEED_STATUS_GROUP_ID);
    list.push(speed_status);
    let world_level = world_speed_level_for_ride(new_status_level);
    let _ = world_state.world.set_speed_level(ThingId(uid), world_level);
    Ok(())
}

/// 坐骑饥饿度上限：**100 = 饿昏**（0 = 饱腹）。到顶强制下骑。
pub const MOUNT_HUNGER_MAX: u32 = 100;

/// 每次召唤给坐骑加多少饥饿度（用户 2026-12-12 定：5）。
pub const MOUNT_SUMMON_HUNGER_GAIN: u32 = 5;

/// 饥饿度到这个值就不许再召唤（要先喂食降下来）。
pub const MOUNT_HUNGER_REFUSE_SUMMON: u32 = 90;

/// 饥饿度「一半」的推送点（用户 m39637：涨到一半时推一条）。
pub const MOUNT_HUNGER_HALF: u32 = 50;

/// 骑乘时长的结算粒度：**每满 5 分钟**结算一次（用户 2026-12-13 定）。
pub const MOUNT_RIDING_SETTLE_MS: u64 = 5 * 60 * 1000;

/// 每满一个结算周期，坐骑饥饿度 +1。
///
/// **只按本次骑乘的时长算**：上马起算，下马时这次没凑满的部分直接作废。
pub const MOUNT_RIDING_HUNGER_GAIN: u32 = 1;

/// 每满一个结算周期，坐骑亲密度 +2。
///
/// **跨上下马累计**：本次没凑满一个周期的零头会写回 `actor_mounts.riding_ms`，
/// 下次上马接着攒。
pub const MOUNT_RIDING_INTIMACY_GAIN: u32 = 2;

/// 右侧图标栏里「坐骑兽头」这一格的 scrollID。
///
/// scrollID 是服务端自己定的句柄，客户端只拿它做过删除时的匹配，不参与显示。
/// 0 留给 GM 图标（见 interact 里的常驻图标），1 给坐骑。
pub const SCROLL_ID_MOUNT: u32 = 1;

/// 点兽头时客户端回传的 callback 文本（服务端按它回坐骑面板）。
pub const SCROLL_CALLBACK_MOUNT: &str = "ride";

/// 坐骑兽头的图标编号。
///
/// 客户端资源是 `Data/Pic/DropScroll/%03d.tga`，用户 m39305 给出的对应关系：
/// 101 战士普通 / 102 战士高级 / 103 法师普通 / 104 法师高级 /
/// 105 幻师普通 / 106 幻师高级 / 107 暗巫普通 / 108 暗巫高级。
///
/// 「高级」的判据是灵珠来源：神灵珠（14031..=14050，20 级那档）用高级图，
/// 骑灵珠（14051..=14150）用普通图 —— 这是用户 m39373 明确的对齐方式。
pub fn mount_icon_id(occupation: u32, high_grade: bool) -> u32 {
    let index = occupation.saturating_sub(1).min(3);
    101 + index * 2 + u32::from(high_grade)
}

/// 坐骑饲料的模板 ID 判定。
///
/// 大豆 24002 / 晖明丹 24003 在 **Warrant.cse（凭证类）**，那张表只有 27 列、
/// 没有「作用id / reactid」，所以客户端拿到它们时只知道自己是个道具，
/// 右键发 0x1042 上行后**效果完全由服务端按模板 ID 认**。
///
/// 物品说明原文（Warrant.cse 第 17 列）：
/// - 24002「饲料 / 用于恢复骑乘的饥饿度，一个恢复一点 / 可以去先牧[天圣原祭台(231，150)]处购买」
/// - 24003「用来饲养骑乘的丹药 / 用于恢复骑乘的饥饿度，一次恢复全部饥饿」
pub fn is_mount_feed(goods_id: i32) -> bool {
    matches!(
        goods_id,
        MOUNT_FEED_SOYBEAN
            | MOUNT_FEED_HUIMING
            | MOUNT_FEED_DAN_DING_HONG
            | MOUNT_FEED_GUI_HUA_GAO
            | MOUNT_FEED_QIAN_KUN_DAN
            | MOUNT_FEED_TAI_JI_DAN
    )
}

/// 大豆：一次降 1 点饥饿度。
pub const MOUNT_FEED_SOYBEAN: i32 = 24002;

/// 晖明丹：一次清零饥饿度。
pub const MOUNT_FEED_HUIMING: i32 = 24003;

/// 丹顶红：把亲密度压回上一档的上界，用于重掷技能领悟。
pub const MOUNT_FEED_DAN_DING_HONG: i32 = 50018;

/// 桂花糕：一次增加 200 点骑灵亲密度并触发跨档技能领悟。
pub const MOUNT_FEED_GUI_HUA_GAO: i32 = 50017;
pub const MOUNT_GUI_HUA_GAO_INTIMACY: u32 = 200;

/// 乾坤混元丹：一次增加 100 点骑灵经验。
pub const MOUNT_FEED_QIAN_KUN_DAN: i32 = 50011;
pub const MOUNT_QIAN_KUN_DAN_EXP: u32 = 100;

/// 太极五龙丹：一次增加 100 点人物骑术经验。
pub const MOUNT_FEED_TAI_JI_DAN: i32 = 50012;
pub const MOUNT_TAI_JI_DAN_EXP: u32 = 100;

/// 喂食：把坐骑的饥饿度降下来，并把结果飘字给玩家。
///
/// 返回 `true` 表示「这次使用已经生效」，调用方据此扣掉道具数量；
/// 返回 `false` 时道具必须原样保留（没有坐骑 / 已经不饿 / 读库失败）。
///
/// 饥饿度方向：**0 = 饱腹，100 = 饿昏**（用户 2026-12-12 定稿）。
/// 客户端骑乘数据请求（C→S 0x103F 子类型 3/4）的回显。
///
/// 旧服务端 hx2stub 3.0 的 2026-10-28 官方服实测：客户端主动发 C2S 0x103F，
/// sub=03/04 请求骑乘数据、sub=05 是 PK 模式、sub=06 是喂养；
/// S2C 响应是**回显该 sub + 0x00 0x00**（3 字节 body）。
/// 不回这一条，客户端骑乘面板拿不到初始状态。
pub(crate) fn reply_ride_request(
    peer: &str,
    writer: &Sender<Vec<u8>>,
    uid: i64,
    subtype: u16,
) -> io::Result<()> {
    let body = [subtype as u8, 0, 0];
    let mut packet = [0u8; 32];
    let length = wire::encode_thing_action(uid, crate::session::ACTION_PK_MODE, &body, &mut packet)
        .map_err(|error| io::Error::other(format!("0x103F 回显编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;
    println!("[{peer}]   0x103F 子类型 {subtype} → 回显 3 字节（骑乘系统请求）");
    Ok(())
}

pub(crate) fn feed_mount(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    goods_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let Some(mut record) = hx2_db::mount::load(&database, actor_id as i32)
        .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?
    else {
        drop(database);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "当前没有骑乘灵兽",
        )?;
        return Ok(false);
    };
    let ride_skill_exp = hx2_db::mount::load_ride_skill_exp(&database, actor_id as i32)
        .unwrap_or(0);

    // 1. 丹顶红：压亲密度，不动饥饿度。
    if goods_id == MOUNT_FEED_DAN_DING_HONG {
        let before = record.intimacy;
        let tier = skill::tier_of(record.intimacy);
        if tier == 0 {
            drop(database);
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                "亲密度已在最低档，无需回落",
            )?;
            return Ok(false);
        }
        record.intimacy = skill::demoted_intimacy(tier);
        // 已结算档位跟着退回去，否则再涨上来时不会重掷。
        let settled = skill::tier_of(record.intimacy);
        if record.intimacy_tier > settled {
            record.intimacy_tier = settled;
        }
        hx2_db::mount::save(&database, actor_id as i32, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
        drop(database);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!("亲密度 {before} → {}，再次达到门槛可重新领悟", record.intimacy),
        )?;
        println!(
            "[{peer}]   丹顶红：亲密度 {before} → {}（回落到第 {settled} 档）",
            record.intimacy
        );
        return Ok(true);
    }

    // 2. 桂花糕：增加 200 点亲密度，立刻触发跨档领悟判定。
    if goods_id == MOUNT_FEED_GUI_HUA_GAO {
        let before = record.intimacy;
        record.intimacy = record.intimacy.saturating_add(MOUNT_GUI_HUA_GAO_INTIMACY);
        let now_ms = crate::session::domain::actor::runtime::now_ms();
        let mut dice = skill::Dice::seeded(now_ms, actor_id as i32, record.intimacy);
        let learned = skill::settle_learning(&mut record, &mut dice);
        hx2_db::mount::save(&database, actor_id as i32, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
        drop(database);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵亲密度 +{MOUNT_GUI_HUA_GAO_INTIMACY}（{before} → {}）",
                record.intimacy
            ),
        )?;
        for name in &learned {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!("骑灵领悟了新技能：{name}"),
            )?;
        }
        let speed_level = effective_ride_speed_status_level(&record, ride_skill_exp);
        refresh_ride_speed_if_riding(world_state, actor_id as i32, speed_level, writer)?;
        println!(
            "[{peer}]   桂花糕：亲密度 {before} → {}，新领悟={learned:?}",
            record.intimacy
        );
        return Ok(true);
    }

    // 3. 乾坤混元丹：增加 100 点骑灵经验，达标升级并清空经验。
    if goods_id == MOUNT_FEED_QIAN_KUN_DAN {
        let Some(need) = mount_exp_required(record.ride_level) else {
            drop(database);
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!("骑灵已达最高等级（{MOUNT_MAX_RIDE_LEVEL}级）"),
            )?;
            return Ok(false);
        };
        record.exp = record.exp.saturating_add(MOUNT_QIAN_KUN_DAN_EXP);
        let leveled_up = if record.exp >= need {
            record.ride_level = (record.ride_level + 1).min(MOUNT_MAX_RIDE_LEVEL);
            record.exp = 0;
            true
        } else {
            false
        };
        hx2_db::mount::save(&database, actor_id as i32, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
        drop(database);
        let speed_level = effective_ride_speed_status_level(&record, ride_skill_exp);
        refresh_ride_speed_if_riding(world_state, actor_id as i32, speed_level, writer)?;
        if leveled_up {
            let cap_percent = ride_speed_percent(2 + record.ride_level as i32);
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!(
                    "骑灵升至 {} 级，最高移速上限提升至 {}%",
                    record.ride_level, cap_percent
                ),
            )?;
        } else {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!("骑灵经验 +{MOUNT_QIAN_KUN_DAN_EXP}（{}/{need}）", record.exp),
            )?;
        }
        println!(
            "[{peer}]   乾坤混元丹：骑灵等级={} 经验={} 生效移速={}%",
            record.ride_level,
            record.exp,
            ride_speed_percent(speed_level)
        );
        return Ok(true);
    }

    // 4. 太极五龙丹：增加 100 点人物骑术经验（跟人物走，换坐骑/封印不掉）。
    if goods_id == MOUNT_FEED_TAI_JI_DAN {
        let before_exp = ride_skill_exp;
        let before_level = ride_skill_level_of(before_exp);
        let after_exp = before_exp.saturating_add(MOUNT_TAI_JI_DAN_EXP);
        let after_level = ride_skill_level_of(after_exp);
        hx2_db::mount::save_ride_skill_exp(&database, actor_id as i32, after_exp)
            .map_err(|error| io::Error::other(format!("写骑术经验失败: {error}")))?;
        drop(database);
        let speed_level = effective_ride_speed_status_level(&record, after_exp);
        refresh_ride_speed_if_riding(world_state, actor_id as i32, speed_level, writer)?;
        if after_level > before_level {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!(
                    "骑术提升至 {} 级（经验 {}），当前骑乘速度 {}%",
                    after_level,
                    after_exp,
                    ride_speed_percent(speed_level)
                ),
            )?;
        } else {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!("骑术经验 +{MOUNT_TAI_JI_DAN_EXP}（当前 {after_exp}）"),
            )?;
        }
        println!(
            "[{peer}]   太极五龙丹：骑术经验 {before_exp} → {after_exp}（{before_level} → {after_level}级），生效移速={}%",
            ride_speed_percent(speed_level)
        );
        return Ok(true);
    }

    // 0 = 最饱：这时候再喂没有任何意义，也不该扣玩家的豆子。
    if record.hunger == 0 {
        drop(database);
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id as i32,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "坐骑饥饿度为 0，无法喂食",
        )?;
        return Ok(false);
    }
    let before = record.hunger;
    record.hunger = if goods_id == MOUNT_FEED_HUIMING {
        0
    } else {
        record.hunger.saturating_sub(1)
    };
    hx2_db::mount::save(&database, actor_id as i32, &record)
        .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
    drop(database);

    crate::session::domain::notice::push_system_message(
        writer,
        actor_id as i32,
        crate::session::domain::notice::NOTICE_TYPE_FLOAT,
        &format!(
            "当前坐骑饥饿度 {:02}/{MOUNT_HUNGER_MAX}",
            record.hunger
        ),
    )?;
    println!(
        "[{peer}]   喂食：道具 {goods_id} 饥饿度 {before} → {}",
        record.hunger
    );
    Ok(true)
}

/// 骑乘道具分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RideItemKind {
    /// 灵笛（14026）：吹响后召唤「当前职业 + 等级」该骑的那只。
    Whistle,
    /// 骑灵珠（14031..=14150）：同样按职业 + 等级选，道具只是「已拥有坐骑」的凭证。
    Orb,
}

impl RideItemKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Whistle => "灵笛",
            Self::Orb => "骑灵珠",
        }
    }
}

/// 判断一个物品模板 ID 是不是骑乘道具。
///
/// 依据 server/data/Scp/Medicament.cse：灵笛 14026 与 121 行灵珠
/// （14031..14050 神灵珠 / 14051..14150 骑灵珠）的「作用id」列都是 50008 / 50009，
/// 客户端右键时发的就是普通 0x1042，所以服务端按模板 ID 认最快、最稳。
pub fn classify_ride_item(template_id: i64) -> Option<RideItemKind> {
    match template_id {
        14026 => Some(RideItemKind::Whistle),
        14031..=14150 => Some(RideItemKind::Orb),
        _ => None,
    }
}

/// 读角色的职业与等级（外观组换算的两个输入）。
fn character_occupation_level(state: &Arc<AppState>, actor_id: u32) -> io::Result<(u32, u32)> {
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let record = actor::load(&database, actor_id as i32)
        .map_err(|error| io::Error::other(format!("读角色失败: {error}")))?
        .ok_or_else(|| io::Error::other(format!("actor_id={actor_id} 不存在")))?;
    // 职业存在 lCampID（建角色时写的就是 1~4），等级是 lExploitLevel。
    Ok((
        (record.lCampID as u32).max(1),
        (record.lExploitLevel as u32).max(1),
    ))
}

/// 构造一条骑乘状态。
///
/// 服务端配置表（server/data/Scp/client/c1cc1110_status.res）里有这两组：
/// `Object 骑马状态 = 1465`（`ID = 1000`）与 `Object 乘骑变速 = 1456`（`ID = 517`）。
/// 客户端拿 `ID` 属性查表，所以 group_id 传的是 1000 / 517，不是 1465 / 1456。
fn build_ride_status(group_id: i32, level: i32, name: &str, now_ms: u64) -> ActiveStatus {
    ActiveStatus {
        status_id: group_id * 1000 + level,
        group_id,
        level,
        name: name.to_string(),
        // 永久：和 ActiveStatus::new 对 Time = -1 的处理一致。
        expires_at_ms: now_ms.saturating_add(u32::MAX as u64 * 1000),
        next_pulse_ms: 0,
        hp_per_pulse: 0,
        mp_per_pulse: 0,
        bonuses: StatusBonuses::default(),
        sent_to_client: true,
        low_time_warned: false,
    }
}

/// 是不是骑乘挂的两条状态。
fn is_ride_status(group_id: i32) -> bool {
    group_id == RIDE_STATUS_GROUP_ID || group_id == RIDE_SPEED_STATUS_GROUP_ID
}

/// 一颗灵珠解封出来的是什么坐骑（纯数据，不碰 IO）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrbSpec {
    /// 职业：1=逐日（战士）2=水云（法师）3=灵犀（幻师）4=遁血（暗巫）。
    pub occupation: u32,
    /// 骑灵等级 1..5；神灵珠固定 1。
    pub ride_level: u32,
    /// 寿命。
    pub lifespan: u32,
    /// 解封需要的角色等级。
    pub need_level: u32,
}

/// 灵珠的寿命抽签（每 5 颗一轮），顺序照 Medicament.cse 的寿命列。
const ORB_LIFESPANS: [u32; 5] = [50, 40, 30, 20, 10];

/// 骑灵珠 1..5 级的入门等级（Medicament.cse 的「需要等级」列）。
const ORB_NEED_LEVELS: [u32; 5] = [40, 40, 50, 60, 70];

/// 把灵珠模板 ID 拆成「哪一职业、第几级、多长寿命、要多少级才能解封」。
///
/// 编码来自 server/data/Scp/Medicament.cse（121 行灵珠）：
///   - 神灵珠 14031..14050（4 职业 × 5 寿命）等级固定 1，入门 20 级
///   - 骑灵珠 14051..14150（4 职业 × 5 骑灵等级 × 5 寿命）入门 40/40/50/60/70
/// 职业 25 个一组、寿命 5 个一轮 —— 两张表的行序都是「职业大循环、寿命小循环」。
pub fn parse_orb(template_id: i64) -> Option<OrbSpec> {
    if (14031..=14050).contains(&template_id) {
        let index = (template_id - 14031) as u32;
        return Some(OrbSpec {
            occupation: index / 5 + 1,
            ride_level: 1,
            lifespan: ORB_LIFESPANS[(index % 5) as usize],
            need_level: 20,
        });
    }
    if (14051..=14150).contains(&template_id) {
        let index = (template_id - 14051) as u32;
        let ride_level = (index % 25) / 5 + 1;
        return Some(OrbSpec {
            occupation: index / 25 + 1,
            ride_level,
            lifespan: ORB_LIFESPANS[(index % 5) as usize],
            need_level: ORB_NEED_LEVELS[(ride_level - 1) as usize],
        });
    }
    None
}

/// 按「原灵珠类别 + 职业 + 等级 + 新寿命」反查灵珠模板 ID。
///
/// 封印产出的灵珠**保留等级和寿命档**（docs/HX2/骑乘系统.md 12.1）：坐骑当前寿命
/// 50/40/30/20/10 封印后分别变成 40/30/20/10/0，灵珠也按新寿命档产出。
/// 原珠是哪张表（神灵珠 14031..14050 / 骑灵珠 14051..14150）就退回哪张表，
/// 不把 20 级的神灵珠「升级」成骑灵珠。
///
/// `lifespan` 必须正好是 50/40/30/20/10 之一，否则返回 None（表里没有那一档）。
pub fn orb_template_for(
    occupation: u32,
    ride_level: u32,
    lifespan: u32,
    original_template: i64,
) -> Option<i64> {
    let lifespan_index = ORB_LIFESPANS.iter().position(|&value| value == lifespan)? as i64;
    if (14031..=14050).contains(&original_template) {
        // 神灵珠：14031 + (职业-1)*5 + 寿命档。
        return Some(14031 + (occupation as i64 - 1) * 5 + lifespan_index);
    }
    if (14051..=14150).contains(&original_template) {
        // 骑灵珠：14051 + (职业-1)*25 + (等级-1)*5 + 寿命档。
        return Some(
            14051 + (occupation as i64 - 1) * 25 + (ride_level as i64 - 1) * 5 + lifespan_index,
        );
    }
    None
}

/// 玩家职业名（提示「只有 X 才能使用」时要说职业，不是灵兽名）。
///
/// 逐日/水云/灵犀/遁血 是灵兽的名字，玩家看到的职业是 战士/法师/幻师/暗巫。
pub(crate) fn occupation_name(occupation: u32) -> &'static str {
    match occupation {
        1 => "战士",
        2 => "法师",
        3 => "幻师",
        4 => "暗巫",
        _ => "未知",
    }
}

/// 灵兽名（解封成功文案里「逐日兽之灵」用）。
pub(crate) fn beast_name(occupation: u32) -> &'static str {
    match occupation {
        1 => "逐日",
        2 => "水云",
        3 => "灵犀",
        4 => "遁血",
        _ => "未知",
    }
}

/// 骑灵等级名（提示文案用）。
pub(crate) fn ride_level_name(ride_level: u32) -> &'static str {
    match ride_level {
        1 => "初生",
        2 => "幼小",
        3 => "高大",
        4 => "健壮",
        5 => "神骏",
        _ => "未知",
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    /// 神灵珠封回后必须落回神灵珠表（等级固定 1），不能变成骑灵珠。
    #[test]
    fn god_orb_seals_back_to_god_orb_table() {
        // 14031 = 逐日神灵珠（寿命 50）。封一次变成寿命 40。
        let orb = orb_template_for(1, 1, 40, 14031).expect("神灵珠五档寿命必须能反查");
        assert!(
            (14031..=14050).contains(&orb),
            "神灵珠封回后必须还在神灵珠表里，实际 {orb}"
        );
        let spec = parse_orb(orb).unwrap();
        assert_eq!(spec.ride_level, 1);
        assert_eq!(spec.lifespan, 40);
    }

    /// 骑灵珠封回后保留骑灵等级（用户 2026-12-13 确认：骑灵珠保留、神灵珠回 1 级）。
    #[test]
    fn riding_orb_seals_back_keeping_ride_level() {
        // 14074 = 逐日骑灵珠（等级 5 · 神骏，寿命 20）。封一次变成寿命 10。
        let before = parse_orb(14074).unwrap();
        assert_eq!(before.ride_level, 5);
        assert_eq!(before.lifespan, 20);

        let orb = orb_template_for(before.occupation, before.ride_level, 10, 14074)
            .expect("骑灵珠五档寿命必须能反查");
        let after = parse_orb(orb).unwrap();
        assert_eq!(after.ride_level, 5, "骑灵珠封印后必须保留等级");
        assert_eq!(after.occupation, before.occupation, "职业不能变");
        assert_eq!(after.lifespan, 10, "寿命必须落到新档");
    }

    /// 五档寿命都能反查到模板；非五档（如 45）必须拒绝。
    #[test]
    fn lifespan_outside_the_five_steps_is_rejected() {
        for lifespan in ORB_LIFESPANS {
            assert!(
                orb_template_for(1, 1, lifespan, 14031).is_some(),
                "寿命 {lifespan} 应该在五档里"
            );
        }
        assert!(orb_template_for(1, 1, 45, 14031).is_none());
    }

    /// 灵珠模板 ID 解析回来再拼回去必须还是同一个 ID（编解码自洽）。
    #[test]
    fn orb_roundtrip_is_stable() {
        for template in [14031i64, 14034, 14050, 14051, 14074, 14100, 14150] {
            let spec = parse_orb(template).unwrap();
            let back = orb_template_for(spec.occupation, spec.ride_level, spec.lifespan, template)
                .expect("解析出来的灵珠必须能反查回去");
            assert_eq!(back, template, "灵珠 {template} 编解码不自洽");
        }
    }

    #[test]
    fn ride_speed_caps_by_mount_level_and_unlocks_210_with_passive() {
        assert_eq!(mount_exp_required(1), Some(1000));
        assert_eq!(mount_exp_required(2), Some(2000));
        assert_eq!(mount_exp_required(3), Some(4000));
        assert_eq!(mount_exp_required(4), Some(6000));
        assert_eq!(mount_exp_required(5), None);

        assert_eq!(ride_skill_level_of(0), 0);
        assert_eq!(ride_skill_level_of(1000), 1);
        assert_eq!(ride_skill_level_of(3000), 2);
        assert_eq!(ride_skill_level_of(7000), 3);
        assert_eq!(ride_skill_level_of(9000), 4);
        assert_eq!(ride_skill_level_of(11000), 5);

        let mut mount = hx2_db::mount::MountRecord::default();
        mount.ride_level = 1;
        // 骑术经验已满 11000，但骑灵才 1 级 → 被卡在 160%（档 3）
        assert_eq!(effective_ride_speed_status_level(&mount, 11000), 3);
        assert_eq!(ride_speed_percent(3), 160);

        // 骑灵升到 3 级 → 上限解锁到 180%（档 5）
        mount.ride_level = 3;
        assert_eq!(effective_ride_speed_status_level(&mount, 11000), 5);
        assert_eq!(ride_speed_percent(5), 180);

        // 骑灵满 5 级 + 骑术 11000，但未领悟人宠合一 → 上限 200%（档 7）
        mount.ride_level = 5;
        assert_eq!(effective_ride_speed_status_level(&mount, 11000), 7);
        assert_eq!(ride_speed_percent(7), 200);

        // 领悟人宠合一后解锁 210%（档 8）
        mount.skills = crate::session::infra::encode_gbk("人宠合一");
        assert_eq!(effective_ride_speed_status_level(&mount, 11000), 8);
        assert_eq!(ride_speed_percent(8), 210);
        // 若骑术还不到 11000（如 9000），即使有人宠合一也只到 200%
        assert_eq!(effective_ride_speed_status_level(&mount, 9000), 7);
    }
}
