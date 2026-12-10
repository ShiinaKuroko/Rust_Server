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

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use hx2_actor::status::{ActiveStatus, StatusBonuses};
use hx2_config::{ride_group_for_character, RIDE_GROUP_MAX};
use hx2_db::actor;
use hx2_proto::wire;
use hx2_world::ThingId;

use super::movement::{send_move_mode, WALK_STYLE_RUN};
use super::scene::send_via;
use super::world_state::WorldState;
use super::AppState;

/// 一条连接当前的骑乘状态。
///
/// ride_id 与 appearance_group 在 version.1 下同值（都是 1..12）：
/// 客户端 0x105F 的 lookup(id) 在只有 Horse.cse 的档案里查的就是这张表，
/// 所以「坐骑 ID」直接用外观组号，不会查空。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RidingState {
    pub ride_id: u32,
    pub appearance_group: u32,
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

/// 当前下发的乘骑变速档位（1 基，send_status 内部会减 1 写包）。
pub const RIDE_SPEED_STATUS_LEVEL: i32 = 3;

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

/// 上骑：按「职业 + 等级」选外观组，发三条动作，记内存态。
///
/// 返回新的骑乘状态。config.horse 为空（Horse.cse 缺失）时直接报错 ——
/// 宁可不上骑，也不要下发一个客户端查不到的外观组。
pub(crate) fn ride_up(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    thing_id: ThingId,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<RidingState> {
    if state.config.horse.is_empty() {
        return Err(io::Error::other("Horse.cse 未加载，骑乘系统关闭"));
    }

    // 吹笛前先确认「已经拥有骑乘灵兽」——灵笛 14026 的物品说明写死了这个前提：
    // 「右键点击，吹响灵笛来召唤骑乘灵兽 / 在已经拥有骑乘灵兽的情况下才能成功召唤」。
    let owns_mount = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount::load(&database, actor_id as i32)
            .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?
            .is_some()
    };
    if !owns_mount {
        super::item_effect::push_system_message(
            writer,
            actor_id as i32,
            super::item_effect::NOTICE_TYPE_FLOAT,
            "你还没有骑乘灵兽，先用灵珠解封一只。",
        )?;
        return Err(io::Error::other("玩家还没有坐骑"));
    }

    let (occupation, level) = character_occupation_level(state, actor_id)?;
    let appearance_group = ride_group_for_character(occupation, level);
    if !(1..=RIDE_GROUP_MAX).contains(&appearance_group) {
        return Err(io::Error::other(format!(
            "外观组 {appearance_group} 越界（客户端只认 1..{RIDE_GROUP_MAX}）"
        )));
    }
    // version.1 下坐骑 ID 与外观组同值，见 RidingState 的文档。
    let ride_id = appearance_group;
    let uid = thing_id.0;

    // ① 0x1060 把客户端内部的「当前骑乘」清 0。
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_clear_action(uid, &mut packet)
        .map_err(|error| io::Error::other(format!("下骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    // ② 0x1061 建表：下发当前角色该骑的这一条，current 写当前坐骑 ID。
    //
    // `current` 不能留 0：客户端 0x1061 处理器把它存进 this+0x14 当「当前骑乘」
    // （msg_route 里 4193 的记录），右下角骑灵图像 / 骑灵菜单都按这个值判断「有没有骑」。
    // 而「旧 cur==0 且新 cur!=0 自动上骑」这条路径也正好被 ① 的 0x1060 触发，
    // 所以 ③ 的 0x105F 只是兜底，不冲突。
    let mut packet = [0u8; 64];
    let length =
        wire::encode_ride_table_action(uid, ride_id, &[(ride_id, appearance_group)], &mut packet)
            .map_err(|error| io::Error::other(format!("骑乘配置表编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    // ③ 0x105F 真正上骑。body 严格 8 字节，长度不对客户端整包丢弃。
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_mount_action(uid, ride_id, appearance_group, &mut packet)
        .map_err(|error| io::Error::other(format!("上骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;

    let riding = RidingState {
        ride_id,
        appearance_group,
    };
    world_state.riding.insert(uid, riding);

    // ④ 挂两条状态：客户端右下角的骑灵图像靠 1465，移动速度档靠 1456。
    //    不发的话骑上了也看不见图标、点不出「喂养骑灵」菜单。
    let now_ms = crate::actor_runtime::now_ms();
    let mount_status = build_ride_status(RIDE_STATUS_GROUP_ID, 1, "骑马状态", now_ms);
    let speed_status = build_ride_status(
        RIDE_SPEED_STATUS_GROUP_ID,
        RIDE_SPEED_STATUS_LEVEL,
        "乘骑变速",
        now_ms,
    );
    for status in [&mount_status, &speed_status] {
        super::item_effect::send_status(
            writer,
            actor_id as i32,
            status,
            now_ms,
            super::item_effect::STATUS_ADD,
        )?;
    }
    let list = world_state.statuses.entry(uid).or_default();
    list.retain(|existing| !is_ride_status(existing.group_id));
    list.push(mount_status);
    list.push(speed_status);
    // 移速档位只改服务端实体，不往客户端发帧（见 RIDE_SPEED_LEVEL 的注释）。
    if let Err(error) = world_state.world.set_speed_level(thing_id, RIDE_SPEED_LEVEL) {
        println!("[{peer}]   骑乘提速失败: {error:?}");
    }
    println!(
        "[{peer}]   上骑：职业={occupation} 等级={level} 外观组={appearance_group} 移速档={RIDE_SPEED_LEVEL}"
    );
    Ok(riding)
}

/// 下骑：发 0x1060 清掉客户端状态，再把移动状态刷新回去。
///
/// 不刷新移动状态的话，服务端移速档位还停在骑乘档，客户端会「下马了还在飞」。
pub(crate) fn ride_down(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    thing_id: ThingId,
    actor_id: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let uid = thing_id.0;
    // 先摘状态：1465 一撤，客户端右下角的骑灵图像才会消失。
    let now_ms = crate::actor_runtime::now_ms();
    if let Some(list) = world_state.statuses.get_mut(&uid) {
        for status in list
            .iter()
            .filter(|existing| is_ride_status(existing.group_id))
        {
            if status.sent_to_client {
                let _ = super::item_effect::send_status(
                    writer,
                    actor_id as i32,
                    status,
                    now_ms,
                    super::item_effect::STATUS_REMOVE,
                );
            }
        }
        list.retain(|existing| !is_ride_status(existing.group_id));
    }
    // 记下骑的是哪只，0x1061 要用它保留记录条目。
    let previous = world_state.riding.get(&uid).copied();
    let mut packet = [0u8; 32];
    let length = wire::encode_ride_clear_action(uid, &mut packet)
        .map_err(|error| io::Error::other(format!("下骑包编码失败: {error:?}")))?;
    send_via(writer, &packet[..length])?;
    // 0x1060 只清 vtable[15]，不动 this+0x14（当前骑乘 ID）。不补这一条的话
    // 客户端仍认为「骑着」，右下角骑灵图像不会消失。
    if let Some(riding) = previous {
        let mut packet = [0u8; 64];
        let length = wire::encode_ride_table_action(
            uid,
            0,
            &[(riding.ride_id, riding.appearance_group)],
            &mut packet,
        )
        .map_err(|error| io::Error::other(format!("下骑配置表编码失败: {error:?}")))?;
        send_via(writer, &packet[..length])?;
    }
    world_state.riding.remove(&uid);

    // 恢复默认跑档（档 4 = 234ms），再把移动状态整体重发一遍。
    if let Err(error) = world_state.world.set_speed_level(thing_id, 4) {
        println!("[{peer}]   下骑恢复移速失败: {error:?}");
    }
    let tile = world_state
        .world
        .current_tile(thing_id)
        .map(|point| (point.x, point.y))
        .unwrap_or((0, 0));
    let mode = world_state
        .move_modes
        .get(&uid)
        .copied()
        .unwrap_or(WALK_STYLE_RUN);
    send_move_mode(
        world_state,
        state,
        writer,
        peer,
        thing_id,
        Some(actor_id as i32),
        mode,
        tile.0,
        tile.1,
        0,
    )?;
    println!("[{peer}]   下骑：已清空骑乘状态并刷新移动模式 {mode}");
    Ok(())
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

/// 解封一颗灵珠，成功后立刻上骑。
///
/// 返回 true 表示坐骑已落库、调用方该把灵珠扣掉 1 个；
/// 返回 false 表示没解封（职业不符 / 等级不够 / 已有坐骑），灵珠留着。
///
/// 为什么失败不扣数量：玩家会拿错职业、等级不够就点，扣了等于白扔，
/// 客户端也没有二次确认窗口可以拦住他。
pub(crate) fn unseal_mount(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: u32,
    template_id: i64,
    writer: &Sender<Vec<u8>>,
) -> io::Result<bool> {
    let Some(spec) = parse_orb(template_id) else {
        return Ok(false);
    };
    let (occupation, level) = character_occupation_level(state, actor_id)?;

    // ① 职业必须对得上：灵珠是职业专属的，别的职业用不了。
    if occupation != spec.occupation {
        let text = format!(
            "只有{}才能使用这颗灵珠。",
            occupation_name(spec.occupation)
        );
        super::item_effect::push_system_message(
            writer,
            actor_id as i32,
            super::item_effect::NOTICE_TYPE_FLOAT,
            &text,
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：职业 {occupation} != {}", spec.occupation);
        return Ok(false);
    }

    // ② 等级门槛。
    if level < spec.need_level {
        let text = format!("需要等级 {} 级以上才能使用这颗灵珠。", spec.need_level);
        super::item_effect::push_system_message(
            writer,
            actor_id as i32,
            super::item_effect::NOTICE_TYPE_FLOAT,
            &text,
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：等级 {level} < {}", spec.need_level);
        return Ok(false);
    }

    // ③ 一个人只能带一只。
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let existing = hx2_db::mount::load(&database, actor_id as i32)
        .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?;
    if existing.is_some() {
        drop(database);
        super::item_effect::push_system_message(
            writer,
            actor_id as i32,
            super::item_effect::NOTICE_TYPE_FLOAT,
            "你已经拥有骑乘灵兽，这颗灵珠不能再用。",
        )?;
        println!("[{peer}]   解封灵珠 {template_id} 失败：已有坐骑");
        return Ok(false);
    }

    let record = hx2_db::mount::MountRecord {
        occupation: spec.occupation,
        ride_level: spec.ride_level,
        lifespan: spec.lifespan,
        hunger: 100,
        exp: 0,
        intimacy: 0,
        skills: Vec::new(),
        unsealed_at: crate::actor_runtime::now_ms() as i64,
        orb_template: template_id,
    };
    hx2_db::mount::save(&database, actor_id as i32, &record)
        .map_err(|error| io::Error::other(format!("存坐骑失败: {error}")))?;
    drop(database);

    // ④ 只绑定坐骑，**不自动上骑**。
    //
    // 这是两个动作，物品说明（Medicament.cse）把分工写得很清楚：
    //   灵珠 14071：「封印着一只神骏的逐日兽之灵 / 骑灵等级：5，骑灵剩余寿命：50」
    //                 → 解封 = 获得坐骑，道具消失
    //   灵笛 14026：「右键点击，吹响灵笛来召唤骑乘灵兽 /
    //                 在已经拥有骑乘灵兽的情况下才能成功召唤」
    //                 → 召唤 = 上骑，再点一次 = 收回
    let text = format!(
        "你解封了{}{}兽之灵（骑灵等级 {}，剩余寿命 {}）。吹响灵笛就能召唤它。",
        ride_level_name(spec.ride_level),
        beast_name(spec.occupation),
        spec.ride_level,
        spec.lifespan
    );
    super::item_effect::push_system_message(
        writer,
        actor_id as i32,
        super::item_effect::NOTICE_TYPE_FLOAT,
        &text,
    )?;
    println!(
        "[{peer}]   解封灵珠 {template_id}：职业={} 骑灵等级={} 寿命={}",
        spec.occupation, spec.ride_level, spec.lifespan
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whistle_and_orbs_are_ride_items() {
        assert_eq!(classify_ride_item(14026), Some(RideItemKind::Whistle));
        assert_eq!(classify_ride_item(14031), Some(RideItemKind::Orb));
        assert_eq!(classify_ride_item(14051), Some(RideItemKind::Orb));
        assert_eq!(classify_ride_item(14150), Some(RideItemKind::Orb));
    }

    #[test]
    fn ordinary_goods_are_not_ride_items() {
        assert_eq!(classify_ride_item(24002), None); // 大豆
        assert_eq!(classify_ride_item(14025), None); // 紧邻灵笛但不是
        assert_eq!(classify_ride_item(14151), None);
        assert_eq!(classify_ride_item(0), None);
    }
}
