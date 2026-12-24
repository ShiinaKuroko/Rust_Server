//! 世界里的实体（Thing）与它的公共现场编码。
//!
//! 源码依据：
//!   - 分类枚举：`Common/DThingGlobal.h:21-32` THING_CLASS
//!   - 玩家公共快照：`Common/DCreatureProp.h:1382-1444` SACTOR_PROP_PUBLIC_Client（73 B）
//!   - 组装与变长尾巴：`SrcServer/ThingServer/Actor.cpp:241-340`

use hx2_proto::contracts_creature::SACTOR_PROP_PUBLIC_Client;
use hx2_proto::types::{struct_bytes, POINTS};

pub const THING_CLASS_ACTOR: u8 = 0;  // `enThing_Class_Actor`：玩家角色
pub const THING_CLASS_NPC: u8 = 1;  // `enThing_Class_NPC`：怪物 / NPC
pub const THING_CLASS_GOODS: u8 = 2;  // `enThing_Class_Goods`：地上的物品
pub const THING_CLASS_BOX: u8 = 3;  // `enThing_Class_Box`：盒子
pub const THING_CLASS_RES_BOX: u8 = 4;  // `enThing_Class_ResBox`：资源盒子
pub const THING_CLASS_CHUNNEL: u8 = 5;  // `enThing_Class_Chunnel`：地图通道
pub const THING_CLASS_STALL: u8 = 6;  // `enThing_Class_Stall`：摊位
pub const THING_CLASS_TRAP: u8 = 7;  // `enThing_Class_Trap`：陷阱
/// 怪物 / NPC 的公共现场分类。**version.1 实测 = 2**，与 2009 参考源码的
/// `enThing_Class_NPC = 1` 不同 —— 客户端发布前改过这张表。
///
/// 证据（客户端自己写的 Log/trace.txt，2026-11-18 22:50 与 22:52 两次会话）：
/// ```text
/// CActor::OnSetPrivateContext Failed! [nLen != sizeof(SACTOR_PROPERTY_PUBLIC)]
/// CreateThing() : dwThingClassID = 1 Failed!
/// Error : CPublicContextDataReceiver::OnReceived() : can not create uid = ..., ThingClassID = 1
/// ```
/// class 1 的工厂（ThingClient 0x1000D0E0）调 0x10014300 建 544 字节对象，
/// 该构造函数里明写 `*this = &CHero::`vftable'` —— **class 1 是 CHero（玩家）**，
/// 它的公共上下文要求 97 字节（0x100093C0 的 `if (n97 == 97)`），不是我们的 68 字节。
///
/// class 2 的工厂（0x1000EF40）建 224 字节对象再 `vtable[36](obj, data, len)` 设上下文；
/// 全份 trace 里 class 2 只失败过 1 次，而改回 class 2 时用户能在游戏里看到 NPC 与血条。
pub const THING_CLASS_MONSTER: u8 = THING_CLASS_GOODS;

/// 地面掉落盒（CBox）在 version.1 客户端的公共现场分类。
///
/// **不是 2009 参考源码的 `enThing_Class_Box = 3`** —— version.1 改过这张表：
/// `ThingClient.dll` 公共工厂表 `DAT_10047020` 实测为
/// `[0]=0 [1]=0x1000E500(CHero) [2]=0x1000EF40(CMonster) [3]=0 [4]=0x1000F7E0(物品)
/// [5]=0x1000FD50 [6]=0x1000FE50(CBox) [7]=0x1000FF50`，
/// 而 `sub_1000FE50` 里 `new 112 → sub_1000BB70`（`CBox::CBox`，写 `&CBox::vftable`）。
pub const THING_CLASS_BOX_CLIENT: u8 = 6;

/// `CBox` 公共上下文的最小长度（= 72 字节结构 + 4 字节件数，件数为 0 时）。
/// `CBox::OnSetPublicContext`（ThingClient!0x1000B2B0）先读 72 字节结构，
/// 再读 4 字节「附带 ID 个数」；次数读不到就整包返回 0，工厂跟着返回 0。
/// 件数后面紧跟「每件 4 字节物品 ID」，所以实际 body 可能更长。
pub const BOX_PUBLIC_CONTEXT_LEN: usize = 76;
/// 72 字节结构之后、「附带 ID 个数」这个 u32 的偏移。
pub const BOX_CONTENT_COUNT_OFFSET: usize = 72;
/// 72 字节结构里坐标（打包 POINTS：x 低 u16、y 高 u16）的偏移。
/// 依据 `sub_1000BC50` 的 `sub_100193E0(*(this + 48))`，数据区从 `this+16` 起 → 32。
/// 贴图资源 ID 偏移。参考源码 SBOX_PROP_PUBLIC 的 dwResID 在 +4。
pub const BOX_RES_ID_OFFSET: usize = 0x04;
pub const BOX_X_OFFSET: usize = 0x20;
pub const BOX_Y_OFFSET: usize = 0x22;  // 与 BOX_X_OFFSET 合起来是一整个 POINTS
/// 地上那张图的资源 ID —— 8 字节 `SBoxResID { dwResIDBox; dwResIDStar; }` 的前 4 字节。
///
/// **勘误（2026-11-24）**：这里原写成「盒内物品的 8 字节 uid」是**错的**。
/// 参考源码 `SrcClient/ThingClient/Box.cpp:363-424` 与 `.1` 客户端 `sub_1000BC50`
/// 逐句对得上：
/// ```cpp
/// struct SBoxResID { DWORD dwResIDBox; DWORD dwResIDStar; };   // 正好 8 字节
/// resid.dwResIDBox  = m_BoxProp.dwResID;        // 地上那张图
/// resid.dwResIDStar = ClientPara.lStartResID;   // 星星光效，可填 0
/// m_pMapItemView = CreateItem(miStaticObj_Article, (LPCSTR)&resid, 8);
/// ```
/// 客户端拿 dwResIDBox 去 `bmp.fsp` 里找条目 `{id}.sfp`。
/// 之前这里填的是物品 uid，客户端就把 uid 当图 ID 去查 —— trace 里那对
/// `magic image(524292) not exist!` / `static image(...) not exist!` 正是它
/// （524292 = 0x80004 = 物品 uid 的高 32 位，被当成了 star 的 ani ID）。
pub const BOX_RES_ID_BOX_OFFSET: usize = 0x24;
/// 星星光效资源 ID（`SBoxResID.dwResIDStar`），没有就填 0。
pub const BOX_RES_ID_STAR_OFFSET: usize = 0x28;
/// 名字区起始偏移（`CBox::GetName` = `*(this+7)` = 数据区 +12）。
pub const BOX_NAME_OFFSET: usize = 0x0C;

pub const MONSTER_PUBLIC_CONTEXT_LEN: usize = 0x44;  // `CMonster` 公共上下文长度（伪服 npc.py:8 MONSTER_PUBLIC_CONTEXT_SIZE）。
pub const MONSTER_NAME_OFFSET: usize = 0x00;  // 名字区（GBK 原样字节，最多 31 字节 + NUL）。
pub const MONSTER_NAME_MAX: usize = 0x1F;
pub const MONSTER_X_OFFSET: usize = 0x20;
pub const MONSTER_Y_OFFSET: usize = 0x22;
pub const MONSTER_HP_OFFSET: usize = 0x24;
pub const MONSTER_MP_OFFSET: usize = 0x28;
pub const MONSTER_TEMPLATE_OFFSET: usize = 0x2C;
/// 移动模式（客户端属性 39）：0 走 / 1 跑 / 2 坐。
///
/// 2026-11-30 用 IDA 查 `ThingClient!sub_10015580`（`CMonster::SetPropNum`）确认：
/// `case 0x27`（39）写对象 `+64`，即上下文 `+0x30`。客户端 `CMonsterView` 的
/// `SetMoveType`（`BasicSys!sub_1001B870`）按这个值选三套步长/帧时长表 ——
/// 走/跑/坐的真正开关在这里，不是速度数值。
///
/// 勘误：2026-11-28 曾把 `move_speed` 写在这里，客户端读到 350 当移动模式，
/// 属于无效值；速度数值客户端根本不从这个字段取。
pub const MONSTER_SPEED_OFFSET: usize = 0x30;
/// 移速等级（客户端属性 40）：0~8，客户端 clamp。
///
/// 同一函数 `case 40` 写对象 `+68`（上下文 `+0x34`），`sub_10015120`
/// （`CMonster::OnSetPrivateContext`）也只 clamp 这一处。客户端拿它查帧时长表
/// （`BasicSys!sub_1003A1F0` 一族），决定动画快慢。
///
/// 勘误：这里原来写的是 `direction`。服务端把朝向写进 `+0x34` 后，客户端一律
/// 读成移速等级（四个测速 NPC 都是 direction=4 → 等级 4），所以动画速度完全一样。
/// 朝向实际位于 `+0x3C`（见 `MONSTER_DIR_OFFSET`）。
pub const MONSTER_SPEED_LEVEL_OFFSET: usize = 0x34;
/// 阵营/氏族属性（`prop 2005`，4 字节 u32 小端）。
///
/// 实证：`ThingClient!sub_10015580`（`CMonster::SetPropNum`）与 `sub_100156D0`
/// （`CMonster::GetPropNum`）均将 `prop 2005` 映射到 `this+20`（即上下文 `+0x40`）。
/// 怪物等级（`prop 4`）由客户端从本地 `monster.cse` 模板表读取，不走 `+0x40`。
pub const MONSTER_CAMP_OFFSET: usize = 0x40;
/// 朝向（`nDir`，4 字节 u32 小端，0..=7）。
///
/// 实证：`ThingClient!sub_10015C50`（`CMonster::CreateView`）读取 `this_1[19]`
/// （即公共上下文 `+0x3C`，对应 `CMonster::GetPropNum(59)` / `case 0x3Bu`），
/// 传给 `sub_10019950` -> `BasicSys!sub_1001B980` 写入 `m_nDir`（`*(this + 33880)`）。
/// 阵营 `camp` 由客户端从本地 `monster.cse` 模板表读取（`dst[15]`），不走 `+0x3C`。
pub const MONSTER_DIR_OFFSET: usize = 0x3C;

/// 移速等级 → 每格动画时长（毫秒）。索引就是等级 0..8。
///
/// 已知点（2026-12-02 用户实测定稿）：
/// - 3 = 890ms（NPC 走路，守卫）
/// - 4 = 306ms（NPC 跑 / 怪物 / 玩家正常奔跑）
///
/// 其余等级是 0（未标定），用 [`speed_level_step_ms`] 取，未标定会回退到 890。
/// 客户端属性 40 的 clamp 上限是 8，所以表长 9。
pub const SPEED_LEVEL_STEP_MS: [u32; 9] = [0, 0, 0, 890, 306, 0, 0, 0, 0];

/// 玩家移速等级 → 每格毫秒。
///
/// 公式形式来自客户端 SrcClient/BasicSys/GlobalFunc.cpp:51-58 的 Fun_GetFrame：
///
/// ```text
/// 每格帧数 = 100000 × fStep / (32 × 等级)
/// 每格毫秒 = 每格帧数 × fStep × 1000 = 100000 × fStep² / (32 × 等级)
/// ```
///
/// 等级在分母，所以同一动作内「时长 ∝ 1/等级」，不是线性。
/// fStep 由动作类型决定（走路和跑步是两个动作，fStep 不同），
/// 因此走、跑各有一条曲线，各自只需一个实测点定常数：
///
/// - 走：2026-12-08 实测 等级 3 = 619ms（两次独立采样 625 / 613）→ K_walk = 1857
/// - 跑：2026-12-08 实测 等级 4 = 234ms（两次 235 / 233.5）→ K_run = 936
///
/// 表值 = K / 等级 四舍五入。等级 0 在公式里会除零（客户端走保护分支，
/// 表现为「乌龟爬」），先填 2000 兜底，等实测再定。
pub const HERO_WALK_STEP_MS: [u32; 9] = [2000, 1857, 929, 619, 464, 371, 310, 265, 232];

/// 跑步档的每格毫秒，见 HERO_WALK_STEP_MS 的公式说明。
pub const HERO_RUN_STEP_MS: [u32; 9] = [2000, 936, 468, 312, 234, 187, 156, 134, 117];

/// 玩家每格毫秒。running = true 取跑步曲线，否则走路曲线。
/// 等级越界按走 LV3 兜底。
pub fn hero_step_ms(running: bool, level: u8) -> u32 {
    let table = if running {
        &HERO_RUN_STEP_MS
    } else {
        &HERO_WALK_STEP_MS
    };
    table.get(level as usize).copied().unwrap_or(HERO_WALK_STEP_MS[3])
}

/// 取某个移速等级对应的每格毫秒数，未标定的等级回退到 890（走路档）。
///
/// **只用于 NPC / 怪物**：它们的动画帧数和玩家不同，890（走）/ 306（跑）是
/// 2026-12-02 对守卫和怪物实测定稿的。玩家走自己的 `HERO_STEP_MS_BY_LEVEL`，
/// 见 [`hero_step_ms`]。
pub fn speed_level_step_ms(level: u8) -> u32 {
    SPEED_LEVEL_STEP_MS
        .get(level as usize)
        .copied()
        .filter(|milliseconds| *milliseconds > 0)
        .unwrap_or(890)
}

/// 每格毫秒数 → 等价的 `nMoveSpeed`（100~1000 量纲），供后端插值用。
///
/// 关系是 `step_ms = 100000 / nMoveSpeed`，反过来 `nMoveSpeed = 100000 / step_ms`。
/// 例：306ms → 326，890ms → 112。
pub fn step_ms_to_move_speed(step_ms: u32) -> i16 {
    let step_ms = step_ms.max(1) as u64;
    (100_000 / step_ms).clamp(100, 1000) as i16
}

/// 实体唯一 ID。C 侧是 `UID`（`typedef __int64 UID`，Common/DHardGlobal.h:21）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThingId(pub i64);

/// 一个存在于某个地图上的实体。
///
/// P3.5 只建模玩家角色（`SACTOR_PROP_PUBLIC_Client`）。其它 Thing 类型的公共现场
/// 各有各的部件（NPC/Monster 走 `CMonster::OnGetPublicContext`，物品走 `CGoods` 那一套），
/// 需要时再加字段，不在这里提前抽象。
#[derive(Debug, Clone)]
pub struct Thing {
    pub id: ThingId,
    pub class_id: u8,  // `enThing_Class_*`
    pub actor_dbid: i32,  // 广播里用的 `nCtrID`：玩家是 `GetActorDBID()`，NPC 是 `GetFastID()`
    pub map_id: i32,
    pub tile: POINTS,
    pub snapshot: SACTOR_PROP_PUBLIC_Client,  // 73 字节公共快照（位置/方向/血量/外观……）
    pub name: Vec<u8>,  // 名字，GBK 原样字节（不转 UTF-8）
    pub clan_name: Vec<u8>,  // 帮派名，GBK 原样字节
    pub monster: Option<MonsterState>,  // 怪物额外字段；玩家为 None。
    pub ground_box: Option<BoxState>,  // 地面掉落盒；非盒子为 None。
    /// 移速等级 0~8（客户端属性 40）。玩家和怪物都用这一格。
    ///
    /// 2026-12-02 从 `MonsterState` 提到 `Thing` 级：玩家也需要它
    /// （走 3 / 跑 4），而且后续坐骑、加速药水、加速技能都改这一个值。
    /// 客户端拿它查帧时长表决定动画快慢，服务端拿它算插值节奏，
    /// 两边用同一个数才能前后端对齐。
    pub speed_level: u8,
    /// 走/跑/坐三态（0 走 · 1 跑 · 2 坐）。只对玩家有意义。
    ///
    /// 玩家的走跑模式存在 `WorldState::move_modes`（因为要跨 tick 保留、还要落库
    /// `actor_move_mode` 表），但插值时长要在这里查表，所以同步一份到实体上。
    /// NPC/怪物的走跑在 `MonsterState::move_mode`，这里恒为 0。
    pub walk_style: u8,
}

/// 地面掉落盒（CBox）里除坐标外的字段。
///
/// 客户端建盒子时拿这 8 字节去 `CreateItem(miStaticObj_Article, &resid, 8)`
/// 建一个静态图片对象当地上那堆东西 —— 传什么图 ID 就画什么图（勘误见
/// `BOX_RES_ID_BOX_OFFSET` 的注释：这里原来是当成「物品 uid」是错的）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxState {
    /// 地上那张图的资源 ID（`SBoxResID.dwResIDBox`），对应 `bmp.fsp` 里的 `{id}.sfp`。
    pub res_id_box: i32,
    /// 星星光效资源 ID（`SBoxResID.dwResIDStar`），没有就 0。
    pub res_id_star: i32,
    /// 盒内物品的 uid 低 32 位；None 表示空盒子。
    ///
    /// 这是 CBox::OnSetPublicContext（ThingClient!sub_1000B2B0）里
    /// 「72 字节结构 + 4 字节件数 + 每件 4 字节」那段变长尾巴的内容：客户端
    /// 拿到它调 sub_10004FA0(&unk_100487A8, uid_low, uid_high, id) 把物品登记到
    /// 「这个盒子里有什么」的全局表。之前件数一直填 0，所以 4x6 拾取列表永远空。
    pub item_uid_low: Option<u32>,
    /// 诊断开关：只发 8 字节 body（正常是 76 字节起）。定位完删掉。
    pub short_body: bool,
}

/// 怪物的行为模式。对应原厂 AI_State_MstNor_Patrol.cpp 的三种巡逻类型。
///
/// 服务端只说"这个实体怎么动"，协议层完全无感：客户端收到的字节一模一样。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Behavior {
    /// 原地不动。功能 NPC 用这个 —— 原厂是 PATROLTYPE_UNKNOWN
    /// （既没有巡逻点、lPatrolRadius 也是 0，AI_State_MstNor_Patrol 直接不走）。
    Idle,
    /// 在出生点周围随机踱步。普通怪用这个 —— 原厂是 PATROLTYPE_RANDOM，
    /// 每轮 Fun_FindRandTile 在半径内选点，到了停 6 秒。
    #[default]
    Wander,
    /// 绕出生点方形巡逻。守卫用这个 —— 原厂是 PATROLTYPE_FIXED，
    /// 按固定巡逻点序走，每点停 pStayTime。我们还没有巡逻点表，
    /// 先用"绕正方形 4 个角"的简化版，行为上是同一种东西。
    Patrol,
}

/// 怪物公共上下文里除名字/坐标外的几个字段。
#[derive(Debug, Clone, Default)]
pub struct MonsterState {
    pub template_id: u32,
    pub hp: u32,
    pub mp: u32,
    pub direction: u32,
    pub camp: u8,
    /// 出生点。AI 只在它周围一小圈里游荡，跑远了就往回走 —— 否则怪会
    /// 一路漂出玩家的九宫格，在别人屏幕上留下一个再也收不掉的影子。
    pub home_x: i16,
    pub home_y: i16,
    /// 功能 NPC 标志。
    ///
    /// NPC 与怪物共用 `CMonster` 公共现场（`THING_CLASS_MONSTER`），客户端只按
    /// `template_id` 查本地表区分模型和名字，协议层没有区别。**但行为层必须分开**：
    /// 原厂 `CNPCBuild::AddParts` 不建 `enThingPart_Actor_Equip`、也没有
    /// `MOVESTATE_PATROL`（`AI_State_MstNor_Patrol.cpp` 的 `PATROLTYPE_UNKNOWN`
    /// 分支原地不动），所以 NPC 永远不会自己走。
    ///
    /// 之前 `tick_monsters` 只判 `thing.monster.is_some()`，把 NPC 一起收进游荡
    /// 循环，导致每 3 秒在出生点 ±4 格随机挪一格 —— 玩家每次登录看到的 NPC
    /// 位置都不一样，这就是 2026-11-26 报的「NPC 偏移」。
    pub is_npc: bool,
    /// 行为模式。`mark_as_npc()` 会把它设成 `Idle`，普通怪默认 `Wander`。
    pub behavior: Behavior,
    /// 巡逻半径（格）。只有 `Patrol` 用；0 时按 `DEFAULT_PATROL_RADIUS`。
    pub patrol_radius: i16,
    /// `Patrol` 走到第几个角（0..=3）。其他模式不用。
    pub patrol_step: u8,
    /// 对角线巡逻的另一个端点。None = 原来的「半径正方形」模式。
    ///
    /// 2026-12-01 加：用户要「出生点 → 对角点」沿对角线来回走，不要绕矩形。
    /// 两个端点就是 (home_x, home_y) 与这个点。
    pub patrol_corner: Option<POINTS>,
    /// 对角线巡逻当前走向：true = 去对角点，false = 回出生点。
    pub patrol_forward: bool,
    /// 多点巡逻的目标序列（按顺序循环）。空 = 不用多点巡逻。
    pub patrol_points: Vec<POINTS>,
    /// 面板等级（1 基）。0 = 用模板 `monster.cse` 的 `level + 1`。
    ///
    /// 客户端不显示怪物等级数字（2009 版 `CMonster::Create` 把等级只用于爵位后缀），
    /// 这个值只参与服务端战斗数值（`combat.rs` 的 `defender_level`）。
    pub level: i32,
    /// 下次允许移动的时间戳（毫秒）。`Patrol` 到角后停一会儿用；
    /// 0 表示随时可动。
    pub stay_until_ms: u64,
    /// 当前巡逻路径（A* 结果，从当前位置的下一格到目标角）。
    ///
    /// 每走一格弹掉队首；走空或目标角变了就重算。缓存是为了避免每格都跑一次 A*
    /// —— 241 个 NPC × 每 900ms 一次，不缓存会把 CPU 吃满。
    pub path: Vec<POINTS>,
    /// 游荡范围模式下当前要走到的格子（编辑器涂出来的区域里的一个边缘格）。
    /// None = 还没选目标，或者已经到达、正在停留。
    pub wander_target: Option<POINTS>,
    /// 这一段是从哪个格子出发的。到达后要用来算「来向」——
    /// 下一个目标选在「来向的反方向 ±75°」的扇形里，不能原地折返。
    pub wander_from: Option<POINTS>,
    /// 移动速度（100~1000），与玩家 `enPROP_Move_Speed` 同一量纲。
    ///
    /// 客户端拿它算「一格走多久」：`nSpeed = 100000 / nMoveSpeed` 毫秒
    /// （`Common/DHardGlobal.h:62 SPEED_DIVIDEND`，`CrtCommand.cpp:274`）。
    /// 界面快照里是 `nMoveSpeed`（`SACTOR_PROP_PUBLIC_Client` 的 i16 字段），
    /// 服务端不填就是 0，客户端会把怪物当「几乎不走」—— 2026-11-27 用户报的
    /// 「速度像乌龟」就是这个原因。
    pub move_speed: i16,
    /// 移动模式：0 走 / 1 跑 / 2 坐 / 3 骑乘（CMonster 骑乘态，客户端属性 39，公共上下文 `+0x30`）。
    ///
    /// 客户端按它选步长/帧时长表，是「走/跑/坐/骑乘」的真正开关。
    pub move_mode: u8,
    /// 移速等级 0~8（客户端属性 40，公共上下文 `+0x34`）。
    ///
    /// 客户端按它查帧时长表，决定动画快慢；与 `move_speed`（服务端发包间隔）配对。
    pub speed_level: u8,
    /// 诊断用：把 `move_speed` 写到 68 字节上下文的哪个偏移（4 字节 i32）。
    ///
    /// 0 = 不写。2026-12-01 用户坚持「怪物曾经慢过」，说明客户端确实从这 68 字节
    /// 里读速度；`0x30` 已确认是属性 39（移动模式），不是速度。
    /// 剩下的候选偏移用这个字段逐个扫描，哪个让动画变慢就锁定哪个。
    pub nms_offset: i32,
    /// 每格发包间隔（毫秒）。0 = 回退到 `100000 / move_speed`。
    ///
    /// 2026-12-01 拆分：客户端动画帧时长是**写死的**（怪物不走属性同步，
    /// `m_nMoveSpeed` 永远是构造默认 1000），服务端改不了渲染速度；
    /// 能控的只有「多久发下一格」。所以发包间隔必须独立成字段，
    /// 否则它和 `move_mode`（公共上下文 `+0x30`）抢同一个 int，两个都错。
    pub step_ms: u32,
    /// 下一次允许挪步的时间戳（毫秒）。按 `move_speed` 算出的每格耗时推进，
    /// 不再用全局固定节拍 —— 否则走路会「一步一停」。
    pub next_move_ms: u64,
    /// 随机踱步当前朝向，0..=3 对应东 / 南 / 西 / 北四个正交方向。
    ///
    /// 为什么必须只走正交、且记着方向：客户端收到两点移动包后会用
    /// `FindPath` 自己补路线（`SrcClient/ThingClient/CreatureActionCSC.cpp:88`），
    /// 斜向相邻两格不一定直达，它会绕出一条自己的路，和服务端位置分叉，
    /// 表现就是「走着走着瞬移回来」。所以服务端只发正交一步，
    /// 并在撞墙/越界时换下一个方向重试，而不是每拍重新摇一次。
    pub wander_dir: u8,
}

/// `patrol_radius` 填 0 时的默认巡逻半径（格）。
pub const DEFAULT_PATROL_RADIUS: i16 = 4;

impl Thing {
    pub fn actor(id: ThingId, actor_dbid: i32, map_id: i32, tile: POINTS, name: &[u8]) -> Self {  // 造一个玩家角色实体；位置/方向写进快照，其余字段留 0。
        let mut snapshot = SACTOR_PROP_PUBLIC_Client::default();
        snapshot.ptLoc = tile;
        snapshot.nActorDBID = actor_dbid;
        // 玩家默认「走」档（等级 3 = 890ms/格）。这个值同时驱动两件事：
        // 服务端 `current_tile()` 的插值节奏、客户端动画帧时长。
        // 以前这里没填，`nMoveSpeed` 是 0 → clamp 到 100 → 后端按 1000ms/格
        // 插值，而客户端按自己的速度走，两边永远差一截。
        let default_level = 3u8;
        snapshot.nMoveSpeed = step_ms_to_move_speed(speed_level_step_ms(default_level));
        Self {
            id,
            class_id: THING_CLASS_ACTOR,
            actor_dbid,
            map_id,
            tile,
            snapshot,
            name: name.to_vec(),
            clan_name: Vec::new(),
            monster: None,
            ground_box: None,
            speed_level: default_level,
            walk_style: 0,
        }
    }

    pub fn monster(  // 造一个怪物实体。分类是 THING_CLASS_MONSTER，公共现场走 68 字节 CMonster 布局。
        id: ThingId,
        template_id: u32,
        map_id: i32,
        tile: POINTS,
        name: &[u8],
        hp: u32,
        mp: u32,
        direction: u32,
        camp: u8,
    ) -> Self {
        let mut snapshot = SACTOR_PROP_PUBLIC_Client::default();
        snapshot.ptLoc = tile;
        Self {
            id,
            class_id: THING_CLASS_MONSTER,
            // 怪物的 nCtrID 用模板 ID：原厂 CMonster 走 GetFastID()，
            // 而我们还没有 FastID 分配器，先用模板 ID 保证非 0。
            actor_dbid: template_id as i32,
            map_id,
            tile,
            snapshot,
            name: name.to_vec(),
            clan_name: Vec::new(),
            monster: Some(MonsterState {
                template_id,
                hp,
                mp,
                direction,
                camp,
                home_x: tile.x,
                home_y: tile.y,
                is_npc: false,
                // 普通怪默认随机踱步；NPC 由 mark_as_npc() 改成 Idle，
                // 守卫由 set_behavior(Patrol) 改成巡逻。
                behavior: Behavior::Wander,
                patrol_radius: 0,
                patrol_step: 0,
                patrol_corner: None,
                patrol_forward: true,
                patrol_points: Vec::new(),
                level: 0,
                stay_until_ms: 0,
                path: Vec::new(),
                move_speed: 0,
                nms_offset: 0,
                move_mode: 0,
                speed_level: 3,
                step_ms: 0,
                next_move_ms: 0,
                wander_dir: 0,
                wander_target: None,
                wander_from: None,
            }),
            ground_box: None,
            speed_level: 3,
            walk_style: 0,
        }
    }

    /// 把已经建好的怪物实体标记成功能 NPC。
    ///
    /// 为什么不在 `Thing::monster` 上加参数：那边已经有 9 个位置参数，再加一个
    /// 布尔会让三处调用点都得跟着改，而只有刷 NPC 那一处需要 true。
    /// 标记只影响行为层（游荡/AI），不动协议编码 —— 客户端收到的字节完全一样。
    pub fn mark_as_npc(&mut self) {
        if let Some(monster) = self.monster.as_mut() {
            monster.is_npc = true;
            // 原厂 NPC 是 PATROLTYPE_UNKNOWN，原地不动。
            monster.behavior = Behavior::Idle;
        }
    }

    /// 设移动速度（100~1000，与玩家移速同量纲），同时写进界面快照。
    ///
    /// 客户端「一格走多久」= `100000 / nMoveSpeed` 毫秒；服务端按同一个值
    /// 排下一步，两边节拍对齐，走起来就是连续移动而不是「走一格停一会儿」。
    pub fn set_move_speed(&mut self, speed: i16) {
        let speed = speed.clamp(0, 1000);
        self.snapshot.nMoveSpeed = speed;
        if let Some(monster) = self.monster.as_mut() {
            monster.move_speed = speed;
            monster.next_move_ms = 0;
        }
    }

    /// 设移动模式：0 走 / 1 跑 / 2 坐（客户端属性 39）。
    pub fn set_move_mode(&mut self, mode: u8) {
        if let Some(monster) = self.monster.as_mut() {
            monster.move_mode = mode.min(3);
        }
    }

    /// 设每格发包间隔（毫秒）。0 = 回退到 `100000 / move_speed`。
    ///
    /// 这是服务端**唯一**能控制怪物移动节奏的旋钮：客户端渲染多快由模型
    /// 的 fStep 写死（`m_nMoveSpeed` 恒为 1000），服务端只决定「隔多久
    /// 发下一条坐标包」。填得比客户端动画时长短 → 动画没播完就被摆走（抽搐）；
    /// 填得长 → 走完停住（跑停跑停）。
    pub fn set_step_ms(&mut self, step_ms: u32) {
        if let Some(monster) = self.monster.as_mut() {
            monster.step_ms = step_ms;
            monster.next_move_ms = 0;
        }
    }


    /// 设移速等级（0~8），同时把等价的 `nMoveSpeed` 和每格毫秒数算好。
    ///
    /// 这是「动态速度」的唯一入口：坐骑、加速药水、加速技能、GM 调试都调它。
    /// 改完之后调用方还要做两件事才算真正生效：
    /// 1. 重发主角私有上下文（客户端 329 字节的 `+0x35`）；
    /// 2. 销毁重建模型 —— 客户端 `CHero::OnSetPrivateContext` 只 memcpy + clamp，
    ///    不重算动画帧，不重建的话下一次移动还是旧节奏。
    pub fn set_speed_level(&mut self, level: u8) {
        let level = level.min(8);
        self.speed_level = level;
        // 玩家走 `HERO_STEP_MS_BY_LEVEL`（由客户端动画表 A[1][等级] × 3.5224 反算）；
        // 怪物/NPC 仍用 890/306 的标定表。
        let step_ms = if self.monster.is_some() {
            speed_level_step_ms(level)
        } else {
            hero_step_ms(self.walk_style == 1, level)
        };
        self.snapshot.nMoveSpeed = step_ms_to_move_speed(step_ms);
        if let Some(monster) = self.monster.as_mut() {
            monster.speed_level = level;
            monster.step_ms = step_ms;
            monster.next_move_ms = 0;
        }
    }

    /// 设玩家的走/跑/坐三态（0 走 · 1 跑 · 2 坐），并按新档重算插值步长。
    ///
    /// 只改服务端这一侧的节奏；客户端动画由属性 39（走跑 icons）和
    /// 0x1035 动作包（重算动画帧）刷新。怪物/NPC 的走跑走 `MonsterState::move_mode`，
    /// 这里对它们不做任何事。
    pub fn set_walk_style(&mut self, style: u8) {
        self.walk_style = style.min(2);
        if self.monster.is_none() {
            let step_ms = hero_step_ms(self.walk_style == 1, self.speed_level);
            self.snapshot.nMoveSpeed = step_ms_to_move_speed(step_ms);
        }
    }

    /// 当前移速等级对应的每格毫秒数（玩家插值专用）。
    ///
    /// 与下面那个 `step_interval_ms` 的区别：那个是 NPC/怪物的发包节奏，
    /// 会优先用 `monster.step_ms`；这个是玩家用的，只看 `speed_level`。
    pub fn actor_step_ms(&self) -> u64 {
        u64::from(hero_step_ms(self.walk_style == 1, self.speed_level))
    }

    /// 每格耗时（毫秒）—— NPC / 怪物 / 玩家移动的共用基准。
    ///
    /// 服务端：`100_000 / nMoveSpeed`，公式见
    /// `SrcServer/ThingServer/CrtCommand.cpp:274`。
    ///
    /// 客户端：同一格的动画时长也是 `100000 * fStep / (32 * nMoveSpeed)`
    /// （`SrcClient/BasicSys/GlobalFunc.cpp:51 Fun_GetFrame`）。fStep 是每帧位移像素，
    /// 一格 32 像素 = `32 / fStep` 帧，乘起来 fStep 正好约掉，结果同样是
    /// `100000 / nMoveSpeed` —— 所以这个公式跟模型无关，是全局基准。
    ///
    /// 两边用同一个值排期，客户端走完这一格时下一条包正好到，才是连续移动。
    /// 速度为 0 时按最慢的 1 秒算。
    pub fn step_interval_ms(&self) -> u64 {
        if let Some(monster) = &self.monster {
            if monster.step_ms > 0 {
                return u64::from(monster.step_ms).clamp(50, 5_000);
            }
        }
        let speed = self
            .monster
            .as_ref()
            .map(|monster| monster.move_speed)
            .unwrap_or(0)
            .max(1) as u64;
        (100_000 / speed).clamp(50, 2_000)
    }

    /// 设行为模式。守卫刷出来时调 `set_behavior(Behavior::Patrol)`；
    /// 要改巡逻半径就再调 `set_patrol_radius`。
    pub fn set_behavior(&mut self, behavior: Behavior) {
        if let Some(monster) = self.monster.as_mut() {
            monster.behavior = behavior;
            // 从别的模式切进 Patrol 时从第一个角开始，别接着上次的进度。
            if behavior == Behavior::Patrol {
                monster.patrol_step = 0;
                monster.stay_until_ms = 0;
            }
        }
    }

    /// 设巡逻半径（格）。传 0 表示用 `DEFAULT_PATROL_RADIUS`。
    pub fn set_patrol_radius(&mut self, radius: i16) {
        if let Some(monster) = self.monster.as_mut() {
            monster.patrol_radius = radius.max(0);
        }
    }

    /// 设置多点巡逻路线；空 vec 表示不用多点巡逻。
    pub fn set_patrol_points(&mut self, points: Vec<POINTS>) {
        if let Some(monster) = self.monster.as_mut() {
            monster.patrol_points = points;
            monster.patrol_step = 0;
            monster.path.clear();
        }
    }

    /// 造一个地面掉落盒。分类走 version.1 的 6（`CBox`），不是参考源码的 3。
    ///
    /// `res_id_box` 是地上那张图的资源 ID（`bmp.fsp` 里的 `{id}.sfp`），
    /// `res_id_star` 是星星光效（没有就 0）。两者一起构成 8 字节 `SBoxResID`。
    pub fn ground_box(
        id: ThingId,
        map_id: i32,
        tile: POINTS,
        res_id_box: i32,
        res_id_star: i32,
        item_uid_low: Option<u32>,
        short_body: bool,
    ) -> Self {
        let mut snapshot = SACTOR_PROP_PUBLIC_Client::default();
        snapshot.ptLoc = tile;
        Self {
            id,
            class_id: THING_CLASS_BOX_CLIENT,
            // 盒子的 `nCtrID` 用低 32 位 uid：客户端不拿它做业务判断，只要非 0。
            actor_dbid: (id.0 & 0xFFFF_FFFF) as i32,
            map_id,
            tile,
            snapshot,
            name: Vec::new(),
            clan_name: Vec::new(),
            monster: None,
            ground_box: Some(BoxState { res_id_box, res_id_star, item_uid_low, short_body }),
            // 盒子不移动；档位只用于客户端查帧表，和怪物默认档保持一致。
            speed_level: 3,
            walk_style: 0,
        }
    }

    pub fn set_direction(&mut self, direction: u8) {  // 设置方向（写入快照；怪物同步写进公共上下文 `+0x3C`）
        self.snapshot.nDir = direction as u8;
        if let Some(monster) = self.monster.as_mut() {
            monster.direction = u32::from(direction & 7);
        }
    }

    pub fn set_action_state(&mut self, state: u8) {  // 设置当前动作状态（`enCrt_State_*`，写入快照）
        self.snapshot.nCurActState = state;
    }

    /// 编码公共现场 body（不含 `SC_THING_PUBLIC_HEAD`），照抄 `Actor.cpp:241-340`：
    ///
    /// ```text
    /// [ SACTOR_PROP_PUBLIC_Client 73B ][ name ][ clan_name ]
    ///                ^ nNameLen / nClanNameLen 记录长度
    /// ```
    ///
    /// 源码还会依次追加 名字特效 / 兄弟会名 / 睡觉信息；本实现把它们的长度都留 0，
    /// 客户端按 len=0 跳过即可（这三块的编码格式属 P4 范围）。
    pub fn public_body(&mut self) -> Vec<u8> {
        if let Some(ground_box) = self.ground_box {
            return self.box_body(ground_box);
        }
        if let Some(monster) = self.monster.clone() {
            return self.monster_body(monster);
        }
        let name_len = self.name.len().min(u8::MAX as usize);
        let clan_len = self.clan_name.len().min(u8::MAX as usize);

        self.snapshot.nNameLen = name_len as u8;
        self.snapshot.nClanNameLen = clan_len as u8;
        self.snapshot.nNameEffcetLen = 0;
        self.snapshot.nBrotherHoodNameLen = 0;
        self.snapshot.nSleepInfoLen = 0;
        // 位置与方向以 Thing 字段为准，避免两处不一致
        self.snapshot.ptLoc = self.tile;

        let snapshot_bytes = struct_bytes(&self.snapshot);
        let mut body = Vec::with_capacity(snapshot_bytes.len() + name_len + clan_len);
        body.extend_from_slice(snapshot_bytes);
        body.extend_from_slice(&self.name[..name_len]);
        body.extend_from_slice(&self.clan_name[..clan_len]);
        body
    }

    /// `CBox` 公共上下文：72 字节结构 + 4 字节「附带 ID 个数」+ 每件 4 字节 ID。
    ///
    /// 布局只填了这几处（其余留 0）：
    ///   - +0x0C 名字区（客户端 `GetName` 读这里，留空即无名）
    ///   - +0x20 打包 POINTS（x 低 u16、y 高 u16）
    ///   - +0x24 `SBoxResID`：地上那张图的资源 ID + 星星光效 ID
    ///   - +0x48（72）件数，之后紧跟每件 4 字节物品 ID
    fn box_body(&self, ground_box: BoxState) -> Vec<u8> {
        let content_count = usize::from(ground_box.item_uid_low.is_some());
        let mut body = vec![0u8; BOX_CONTENT_COUNT_OFFSET + 4 + content_count * 4];
        // +0x04 是参考源码 `SBOX_PROP_PUBLIC.dwResID`，与 +0x24 的 dwResIDBox 同源，
        // 两处都填同一个值最安全（客户端哪个版本读哪个都能拿到）。
        body[BOX_RES_ID_OFFSET..BOX_RES_ID_OFFSET + 4]
            .copy_from_slice(&ground_box.res_id_box.to_le_bytes());
        body[BOX_X_OFFSET..BOX_X_OFFSET + 2].copy_from_slice(&self.tile.x.to_le_bytes());
        body[BOX_Y_OFFSET..BOX_Y_OFFSET + 2].copy_from_slice(&self.tile.y.to_le_bytes());
        body[BOX_RES_ID_BOX_OFFSET..BOX_RES_ID_BOX_OFFSET + 4]
            .copy_from_slice(&ground_box.res_id_box.to_le_bytes());
        body[BOX_RES_ID_STAR_OFFSET..BOX_RES_ID_STAR_OFFSET + 4]
            .copy_from_slice(&ground_box.res_id_star.to_le_bytes());
        body[BOX_CONTENT_COUNT_OFFSET..BOX_CONTENT_COUNT_OFFSET + 4]
            .copy_from_slice(&(content_count as u32).to_le_bytes());
        if let Some(uid_low) = ground_box.item_uid_low {
            body[BOX_CONTENT_COUNT_OFFSET + 4..BOX_CONTENT_COUNT_OFFSET + 8]
                .copy_from_slice(&uid_low.to_le_bytes());
        }
        if ground_box.short_body {
            // 诊断用：故意截短，逼客户端把「创建失败」打在 trace 里。
            body.truncate(8);
        }
        body
    }

    /// 68 字节 `CMonster` 公共上下文：
    /// name[32] / x u16 / y u16 / hp u32 / mp u32 / template_id u32 / move_mode u32 / speed_level u32 / 空 4B / dir u32 / level u32。
    fn monster_body(&self, monster: MonsterState) -> Vec<u8> {
        let (tile_x, tile_y) = (self.tile.x, self.tile.y);
        let mut body = vec![0u8; MONSTER_PUBLIC_CONTEXT_LEN];
        let name_len = self.name.len().min(MONSTER_NAME_MAX);
        body[MONSTER_NAME_OFFSET..MONSTER_NAME_OFFSET + name_len]
            .copy_from_slice(&self.name[..name_len]);
        body[MONSTER_X_OFFSET..MONSTER_X_OFFSET + 2].copy_from_slice(&tile_x.to_le_bytes());
        body[MONSTER_Y_OFFSET..MONSTER_Y_OFFSET + 2].copy_from_slice(&tile_y.to_le_bytes());
        body[MONSTER_HP_OFFSET..MONSTER_HP_OFFSET + 4].copy_from_slice(&monster.hp.to_le_bytes());
        body[MONSTER_MP_OFFSET..MONSTER_MP_OFFSET + 4].copy_from_slice(&monster.mp.to_le_bytes());
        body[MONSTER_TEMPLATE_OFFSET..MONSTER_TEMPLATE_OFFSET + 4]
            .copy_from_slice(&monster.template_id.to_le_bytes());
        // `+0x30` 是客户端属性 39「移动模式」（0 走 / 1 跑 / 2 坐），不是速度。
        //
        // 2026-12-01 用户实测：填 0/1 时客户端播**真正的走路动画**，填 340 这类
        // 大值是无效模式、客户端回退到跑帧。此前把速度数值写进来，等于让
        // 客户端读到一个荒唐的「模式号」，走帧永远出不来。
        //
        // 服务端发包节奏改由 `step_ms` 独立控制（见 `step_interval_ms`），
        // 两个语义不再抢同一个 int。
        body[MONSTER_SPEED_OFFSET..MONSTER_SPEED_OFFSET + 4]
            .copy_from_slice(&(i32::from(monster.move_mode)).to_le_bytes());
        body[MONSTER_SPEED_LEVEL_OFFSET..MONSTER_SPEED_LEVEL_OFFSET + 4]
            .copy_from_slice(&(monster.speed_level as i32).to_le_bytes());
        // `+0x40` 是 prop 2005（阵营/氏族），野外怪和敌对木桩必须写 camp=0，不能被 level 覆盖。
        body[MONSTER_CAMP_OFFSET..MONSTER_CAMP_OFFSET + 4]
            .copy_from_slice(&u32::from(monster.camp).to_le_bytes());
        // 速度字段扫描：把 move_speed 写到指定偏移，用来反查客户端真正读的那一格。
        let offset = monster.nms_offset as usize;
        if monster.nms_offset > 0 && offset + 4 <= MONSTER_PUBLIC_CONTEXT_LEN {
            body[offset..offset + 4].copy_from_slice(&i32::from(monster.move_speed).to_le_bytes());
        }
        let dir = monster.direction % 8;
        body[MONSTER_DIR_OFFSET..MONSTER_DIR_OFFSET + 4].copy_from_slice(&dir.to_le_bytes());
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actor_thing_keeps_position_in_both_places() {
        let mut thing = Thing::actor(ThingId(5), 77, 1, POINTS::new(100, 200), b"abc");
        thing.tile = POINTS::new(300, 400);
        let body = thing.public_body();
        assert_eq!(body.len(), 73 + 3);
        assert_eq!(&body[0..4], &[44, 1, 144, 1][..]); // 300, 400 小端
        assert_eq!(body[73], b'a');
        assert_eq!(&body[68..71], &[3, 0, 0][..]); // nNameLen=3, nClanNameLen=0, nNameEffcetLen=0
    }

    /// 盒子的公共上下文必须是 76 字节：72 字节结构 + 4 字节「附带 ID 个数 = 0」。
    /// 少这 4 字节，客户端 `CBox::OnSetPublicContext` 读次数失败、工厂返回 0，
    /// 地面什么都看不到（见任务书 .planning/2026-11-24-drop-goods）。
    #[test]
    fn ground_box_body_is_76_bytes_at_documented_offsets() {
        // 2005 = 米黄带红花纹的布袋，选它当地面掉落物的默认图。
        let mut thing = Thing::ground_box(
            ThingId(0x0600_0001),
            8,
            POINTS::new(154, 344),
            2005,
            0,
            None,
            false,
        );
        assert_eq!(thing.class_id, THING_CLASS_BOX_CLIENT);
        let body = thing.public_body();
        assert_eq!(body.len(), BOX_PUBLIC_CONTEXT_LEN);
        assert_eq!(body.len(), 76);
        // +0x04 与 +0x24 都写 dwResIDBox，客户端两处都能读到图 ID。
        assert_eq!(&body[BOX_RES_ID_OFFSET..BOX_RES_ID_OFFSET + 4], &2005i32.to_le_bytes()[..]);
        assert_eq!(
            &body[BOX_RES_ID_BOX_OFFSET..BOX_RES_ID_BOX_OFFSET + 4],
            &2005i32.to_le_bytes()[..]
        );
        // +0x28 是星星光效，填 0。
        assert_eq!(
            &body[BOX_RES_ID_STAR_OFFSET..BOX_RES_ID_STAR_OFFSET + 4],
            &0i32.to_le_bytes()[..]
        );
        // +0x20 打包 POINTS：x 低 u16、y 高 u16
        assert_eq!(&body[BOX_X_OFFSET..BOX_X_OFFSET + 2], &154u16.to_le_bytes()[..]);
        assert_eq!(&body[BOX_Y_OFFSET..BOX_Y_OFFSET + 2], &344u16.to_le_bytes()[..]);
        // 末尾 4 字节是「附带 ID 个数 = 0」
        assert_eq!(&body[72..76], &[0, 0, 0, 0][..]);
    }

    /// 盒子里装了东西时，body 必须在件数后跟一件 4 字节物品 ID。
    /// 客户端 `CBox::OnSetPublicContext` 就是按这个循环
    /// `sub_10004FA0(&unk_100487A8, uid_low, uid_high, id)` 登记盒内物品的。
    #[test]
    fn ground_box_body_lists_contents_after_count() {
        let mut thing = Thing::ground_box(
            ThingId(0x0600_0001),
            8,
            POINTS::new(154, 344),
            2005,
            0,
            Some(0xDEAD_BEEF),
            false,
        );
        let body = thing.public_body();
        assert_eq!(body.len(), BOX_CONTENT_COUNT_OFFSET + 8);
        assert_eq!(&body[BOX_CONTENT_COUNT_OFFSET..BOX_CONTENT_COUNT_OFFSET + 4], &1u32.to_le_bytes()[..]);
        assert_eq!(
            &body[BOX_CONTENT_COUNT_OFFSET + 4..BOX_CONTENT_COUNT_OFFSET + 8],
            &0xDEAD_BEEFu32.to_le_bytes()[..]
        );
    }

    #[test]
    fn clan_name_follows_name() {
        let mut thing = Thing::actor(ThingId(1), 1, 1, POINTS::new(0, 0), b"hero");
        thing.clan_name = b"clan".to_vec();
        let body = thing.public_body();
        assert_eq!(body.len(), 73 + 4 + 4);
        assert_eq!(&body[73..77], b"hero");
        assert_eq!(&body[77..81], b"clan");
    }

    #[test]
    fn monster_public_body_is_68_bytes_at_documented_offsets() {
        let mut thing = Thing::monster(
            ThingId(9),
            7,
            1,
            POINTS::new(140, 270),
            b"\xD0\xDC\xB9\xD6",
            1265,
            30,
            6,
            2,
        );
        let body = thing.public_body();
        assert_eq!(body.len(), MONSTER_PUBLIC_CONTEXT_LEN);
        assert_eq!(body[0..4], [0xD0, 0xDC, 0xB9, 0xD6]);
        assert_eq!(u16::from_le_bytes([body[0x20], body[0x21]]), 140);
        assert_eq!(u16::from_le_bytes([body[0x22], body[0x23]]), 270);
        assert_eq!(u32::from_le_bytes(body[0x24..0x28].try_into().unwrap()), 1265);
        assert_eq!(u32::from_le_bytes(body[0x28..0x2C].try_into().unwrap()), 30);
        assert_eq!(u32::from_le_bytes(body[0x2C..0x30].try_into().unwrap()), 7);
        // 0x30 = 移动模式（默认 0 = 走）；0x34 = 移速等级（默认 3）；0x3C = 朝向（direction=6）。
        assert_eq!(&body[0x30..0x34], &[0, 0, 0, 0]);
        assert_eq!(u32::from_le_bytes(body[0x34..0x38].try_into().unwrap()), 3);
        assert_eq!(u32::from_le_bytes(body[0x3C..0x40].try_into().unwrap()), 6);
    }

    /// 0x30 放移动模式、0x34 放移速等级；发包间隔走独立的 `step_ms`。
    ///
    /// 2026-12-01 语义更正：`+0x30` 是客户端属性 39「移动模式」（0 走 / 1 跑 / 2 坐），
    /// 不是速度数值。此前把速度写进去，客户端读到一个荒唐的模式号，走帧永远出不来。
    #[test]
    fn monster_move_mode_and_level_land_on_the_wire() {
        let mut thing = Thing::monster(
            ThingId(9),
            7,
            1,
            POINTS::new(140, 270),
            b"abc",
            1265,
            30,
            3,
            2,
        );
        thing.set_move_mode(1);
        thing.set_speed_level(6);
        let body = thing.public_body();
        assert_eq!(
            i32::from_le_bytes(
                body[MONSTER_SPEED_OFFSET..MONSTER_SPEED_OFFSET + 4].try_into().unwrap()
            ),
            1,
            "+0x30 必须是移动模式，不是速度"
        );
        assert_eq!(
            i32::from_le_bytes(
                body[MONSTER_SPEED_LEVEL_OFFSET..MONSTER_SPEED_LEVEL_OFFSET + 4].try_into().unwrap()
            ),
            6
        );
        // 模式 3（CMonster 骑乘态）原样写入 +0x30。
        thing.set_move_mode(3);
        let body = thing.public_body();
        assert_eq!(
            i32::from_le_bytes(
                body[MONSTER_SPEED_OFFSET..MONSTER_SPEED_OFFSET + 4].try_into().unwrap()
            ),
            3
        );
        // 模式超过 3 截到 3，等级超过 8 截到 8。
        thing.set_move_mode(99);
        thing.set_speed_level(99);
        let body = thing.public_body();
        assert_eq!(
            i32::from_le_bytes(
                body[MONSTER_SPEED_OFFSET..MONSTER_SPEED_OFFSET + 4].try_into().unwrap()
            ),
            3
        );
        assert_eq!(
            i32::from_le_bytes(
                body[MONSTER_SPEED_LEVEL_OFFSET..MONSTER_SPEED_LEVEL_OFFSET + 4].try_into().unwrap()
            ),
            8
        );
    }

    /// `step_ms` 优先于 `100000 / move_speed`，0 时回退。
    #[test]
    fn step_ms_overrides_speed_derived_interval() {
        let mut thing = Thing::monster(
            ThingId(9),
            7,
            1,
            POINTS::new(140, 270),
            b"abc",
            1265,
            30,
            3,
            2,
        );
        thing.set_move_speed(350);
        assert_eq!(thing.step_interval_ms(), 285); // 100000/350
        thing.set_step_ms(294);
        assert_eq!(thing.step_interval_ms(), 294);
        thing.set_step_ms(0);
        assert_eq!(thing.step_interval_ms(), 285);
    }

    #[test]
    fn monster_name_is_truncated_to_31_bytes() {
        let long_name = vec![b'A'; 40];
        let mut thing = Thing::monster(ThingId(1), 1, 1, POINTS::new(1, 1), &long_name, 1, 0, 0, 0);
        let body = thing.public_body();
        assert_eq!(body[MONSTER_NAME_OFFSET + MONSTER_NAME_MAX], 0);
        assert_eq!(body[0..MONSTER_NAME_MAX], long_name[..MONSTER_NAME_MAX]);
    }

    /// 功能 NPC 与怪物共用 `CMonster` 公共现场，标志位只在行为层生效。
    ///
    /// 这条测试钉住两件事：
    /// 移动速度必须同时落到两处：界面快照（客户端算每格耗时）和
    /// `MonsterState`（服务端排下一步）。少写哪一处都会出毛病 ——
    /// 不写快照就是「走路像乌龟」，不写状态就是「一步一停」。
    #[test]
    fn set_move_speed_reaches_snapshot_and_drives_step_interval() {
        let mut thing = Thing::monster(
            ThingId(1),
            100,
            1,
            POINTS::new(10, 10),
            b"mob",
            100,
            0,
            0,
            0,
        );
        // 快照是 packed 结构，字段要先拷出来再断言（直接取引用过不了编译器）。
        let speed = thing.snapshot.nMoveSpeed;
        assert_eq!(speed, 0, "默认没填移速");
        assert_eq!(thing.step_interval_ms(), 2_000, "速度 0 按最慢 2 秒一格兜底");

        // 400 = 玩家基准（actorbaseprop.csv 的 Speed_B），250ms 一格。
        thing.set_move_speed(400);
        let speed = thing.snapshot.nMoveSpeed;
        assert_eq!(speed, 400, "速度要进快照");
        assert_eq!(thing.step_interval_ms(), 250, "100000 / 400 = 250ms");

        // monster.cse 的 movespeed 档位 2 → 200，走一格 500ms（玩家的一半）。
        thing.set_move_speed(200);
        let speed = thing.snapshot.nMoveSpeed;
        assert_eq!(speed, 200);
        assert_eq!(thing.step_interval_ms(), 500);

        // 设速度要清掉「下一次移动时间」，否则换速度后第一拍会等旧节拍。
        if let Some(monster) = thing.monster.as_mut() {
            monster.next_move_ms = 12_345;
        }
        thing.set_move_speed(300);
        assert_eq!(thing.monster.clone().map(|m| m.next_move_ms), Some(0));
    }

    /// 1. 默认建出来的是怪物（`is_npc == false`），只有显式 `mark_as_npc` 才是 NPC；
    /// 2. 打标志**不改变公共现场任何一个字节** —— 客户端收到的 68 字节完全一样，
    ///    区别只在服务端 `tick_monsters` 会不会让它游荡。
    #[test]
    fn mark_as_npc_sets_flag_without_touching_public_body() {
        let build = || {
            Thing::monster(
                ThingId(0x0203_0001),
                10155,
                10,
                POINTS::new(152, 345),
                b"\xE6\xE4\xD5\xBE\xB3\xB5\xB7\xF2",
                100,
                0,
                0,
                0,
            )
        };

        let plain = build();
        assert_eq!(plain.monster.clone().map(|m| m.is_npc), Some(false), "默认是怪物");

        let mut npc = build();
        let before = npc.public_body();
        npc.mark_as_npc();
        assert_eq!(npc.monster.clone().map(|m| m.is_npc), Some(true), "标记后是 NPC");

        let after = npc.public_body();
        assert_eq!(before, after, "标志位不能出现在协议字节里");
        assert_eq!(after.len(), MONSTER_PUBLIC_CONTEXT_LEN);
    }

    #[test]
    fn direction_and_state_are_written_into_snapshot() {
        let mut thing = Thing::actor(ThingId(1), 1, 1, POINTS::new(0, 0), b"x");
        thing.set_direction(6);
        thing.set_action_state(3);
        let body = thing.public_body();
        assert_eq!(body[4], 6);
        assert_eq!(body[5], 3);
    }

    #[test]
    fn monster_direction_lands_at_0x3c() {
        let mut thing = Thing::monster(
            ThingId(42),
            10051,
            8,
            POINTS::new(54, 372),
            b"test",
            100,
            100,
            5,
            4,
        );
        let body = thing.public_body();
        assert_eq!(
            &body[MONSTER_DIR_OFFSET..MONSTER_DIR_OFFSET + 4],
            &5u32.to_le_bytes(),
            "+0x3C 必须写入朝向 direction，而不是 camp"
        );

        thing.set_direction(3);
        let body = thing.public_body();
        assert_eq!(
            &body[MONSTER_DIR_OFFSET..MONSTER_DIR_OFFSET + 4],
            &3u32.to_le_bytes()
        );
    }
}
