//! 线格式封装：契约结构体 + 变长载荷的组包/拆包。
//!
//! 源码依据：
//!   - 动作包封装：`SrcServer/ThingServer/ActorBroadcast.cpp:1035-1054`
//!   - 移动广播编码：`SrcServer/ThingServer/CrtCommand.cpp:200-243`
//!   - 移动请求解码：`SrcServer/ThingServer/CrtCommand.cpp:43-113`
//!   - 八方向：`SrcServer/GameServer/GameServerFacade.cpp:224-271`
//!
//! 这一层只做「字节怎么摆」，不含任何世界逻辑；世界逻辑在 hx2-world。

use crate::contracts_msg::{SC_CrtMove, SC_THING_ACTION_HEAD, SC_THING_PUBLIC_HEAD};
use crate::types::{read_struct, struct_bytes, POINTS};

/// 公共现场包头：SC_THING_HEAD(4) + uid(8) + class(2) + reserved(2) = 16 字节。
/// 注意 SC_THING_PUBLIC_HEAD 比 SC_THING_ACTION_HEAD 多一个 m_wReserved；
pub const THING_PUBLIC_HEAD_LEN: usize = 16;  // 源码里常说的「14 字节公共头」是旧口径，以 Common/DMsgFormat.h:239-243 为准。
pub const THING_ACTION_HEAD_LEN: usize = 14;  // 动作包头：SC_THING_HEAD(4) + uid(8) + sub_msgid(2)
pub const CRT_MOVE_HEAD_LEN: usize = 6;  // 移动广播头：chType(1) + nCtrID(4) + chLen(1)
pub const MOVE_REQUEST_PREFIX_LEN: usize = 16;  // 移动请求固定前缀：actionTick(4) + validateCode(4) + validateCode2(4) + pathLen(4)
/// 一条移动路径最多多少个点。C 侧 MAX_PATH_LEN 是 200（CrtPartPathMgr.h），
/// chLen 是 u8，所以这里取两者更小的一侧当上限。
pub const MAX_PATH_POINTS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireError {
    BufferTooSmall,  // 输出缓冲区装不下
    Truncated,  // 载荷长度不够解析
    BadPathLength,  // 路径点数为 0 / 超过 MAX_PATH_POINTS / 与 payload 长度对不上
    TooManyActors,  // 角色数超过客户端上限（`sub_10001420` 里 n3 > 3 直接走报错分支）
}

/// 组一个「公共现场包」：`SC_THING_PUBLIC_HEAD` + body。
///
/// 对应 `CActorBroadcast::OnGetPublicContext` 里 `dataarchive.Write(&thingpublichead, ...)`
/// 紧接着 `Write(pszContext, nContextLen)`。
pub fn encode_thing_public(
    uid: i64,
    class_id: u16,
    body: &[u8],
    out: &mut [u8],
) -> Result<usize, WireError> {
    let mut head = SC_THING_PUBLIC_HEAD::default();
    head.base_.m_wKeyRoot = crate::thing::CMD_ROOT_THING;
    head.base_.m_wKeyMain = crate::thing::THING_MAIN_PUBLIC_CONTEXT;
    head.m_uidThing = uid;
    head.m_wThingClassID = class_id;
    // 最后一个 u16 不是保留位，是 body 字节数（伪服 npc.py:1856 实证）。
    head.m_wReserved = body.len() as u16;
    let head_bytes = struct_bytes(&head);
    if out.len() < head_bytes.len() + body.len() {
        return Err(WireError::BufferTooSmall);
    }
    out[..head_bytes.len()].copy_from_slice(head_bytes);
    out[head_bytes.len()..head_bytes.len() + body.len()].copy_from_slice(body);
    Ok(head_bytes.len() + body.len())
}

/// 组一个「动作包」：`SC_THING_ACTION_HEAD` + body。
///
pub fn encode_thing_action(  // `sub_msgid` 是 `MAKE_MSGID(circultype, actionid)` 的结果，不是单独的 actionid。
    uid: i64,
    sub_msgid: u16,
    body: &[u8],
    out: &mut [u8],
) -> Result<usize, WireError> {
    let mut head = SC_THING_ACTION_HEAD::default();
    head.base_.m_wKeyRoot = crate::thing::CMD_ROOT_THING;
    head.base_.m_wKeyMain = crate::thing::THING_MAIN_ACTION;
    head.m_uidThing = uid;
    head.m_wKeySub = sub_msgid;
    let head_bytes = struct_bytes(&head);
    if out.len() < head_bytes.len() + body.len() {
        return Err(WireError::BufferTooSmall);
    }
    out[..head_bytes.len()].copy_from_slice(head_bytes);
    out[head_bytes.len()..head_bytes.len() + body.len()].copy_from_slice(body);
    Ok(head_bytes.len() + body.len())
}

/// 动作号：实体销毁。客户端收到后把该 uid 的 Thing 从世界和管理器里摘掉。
///
/// 依据：伪服 `hx2server/thing_lifecycle.py` 与官方 `ThingClient.dll` 的证据文件
/// `generated/hx2_thing_destroy_evidence.json`（sha256 1E949EC7…）一致 ——
pub const ACTION_DESTROY: u16 = 0x1002;  // 动作号 0x1002、context_size = 0，也就是只有 14 字节动作头、没有上下文。

/// 动作号：移动。`ThingClient!0x10017C80`（ActionCSCManager::Build）注册的第 0 项，
/// 对应 `CCreatureAction_Creature_Move_CSC` / `CCreatureAction_Actor_Move_CC`。
///
/// **不是**原厂的 `MAKE_MSGID(BCM, MOVE) = 0x0217`：那个走的是广播通道，
/// version.1 客户端实际注册并解析的是这个 0x1003 动作，连下行也是它。
pub const ACTION_MOVE: u16 = 0x1003;
/// 客户端移动请求在 action 之后的固定前缀：u32 附加字段 + u32 点数 = 8 字节。
///
/// 附加字段来自 `ThingClient!0x1001B8C0`（`vtable[12](obj) - *(n2+664)`），语义未定，
/// 疑似 tick 或移动序号；服务端原样忽略即可，但**必须跳过 4 字节**再读点数。
pub const CLIENT_MOVE_PREFIX_LEN: usize = 8;
pub const CLIENT_MAX_PATH_POINTS: usize = 256;  // 一条移动路径最多多少个点（客户端 `0x10016360` 的检查是 `n256 <= 256`）。

/// 动作号：客户端施法/攻击请求（上行）。伪服 `hx2server/actor_combat.py` 的
/// `SKILL_CAST_ACTION`，body 是 24 字节 `SUseSkillContext`。
pub const ACTION_SKILL_CAST: u16 = 0x1008;
/// 动作号：伤害受击与飘字反馈（下发）。
///
/// 依据 `ThingClient.dll` PE 虚表 `off_10047040` 与 `sub_10017430` 实证：
/// - `0x1010`（`0x100173E0`）是 0 字节停止攻击，不读伤害；
/// - **`0x1012`**（`0x10017430`）才是严格 **20 字节**伤害受击包：
///   `+0..8 attacker_uid` / `+8..10 skill_id` / `+10..14 0` / `+14..16 hit_flag` / `+16..20 damage`。
/// 客户端把 `-damage` 传给 `BasicSys!0x1001D890` 飘血并触发受击动作。
pub const ACTION_DAMAGE: u16 = 0x1012;
/// `0x1012` 伤害包 `hit_flag`（`BasicSys!0x1001D890`）：0 普通 / 1 暴击 / 2 闪避 / 3 抵抗。
pub const DAMAGE_FLAG_NORMAL: u16 = 0;
pub const DAMAGE_FLAG_CRIT: u16 = 1;
pub const DAMAGE_FLAG_DODGE: u16 = 2;
pub const DAMAGE_FLAG_RESIST: u16 = 3;
/// 动作号：实体死亡（下发）。依据 `ThingClient.dll` 虚表 `0x102D -> 0x10017650`。
pub const ACTION_DIE: u16 = 0x102D;
/// 动作号：切换移动模式（上下行同号）。
///
/// 上行只有 6 字节（`[u16 root][u16 main][u16 0x102C]`，**没有 mode**）：客户端只表示
/// 「我按了切换键」，新状态由服务端决定；下行是 10 字节，末尾追加 `u32 mode`。
pub const ACTION_MOVE_MODE: u16 = 0x102C;  // 依据：前人脚本 `hx2_movement_mode_hotfix.py` 的两条正则。
/// 动作号：单属性同步（下发，22 字节）。body = `u32 1 + u32 property_id + u32 value`，
/// 动作头的 uid 是要改的那个实体。依据：伪服 `actor_sync.py` 的 `build_actor_property_sync_action`。
pub const ACTION_SYNC_PROP: u16 = 0x1030;
pub const MOVE_MODE_RUN: u32 = 0;  // 移动模式：跑。
pub const MOVE_MODE_WALK: u32 = 1;  // 移动模式：走。
pub const MOVE_MODE_SIT: u32 = 2;  // 移动模式：坐。
pub const SKILL_CONTEXT_LEN: usize = 24;  // 旧版/SkillClient 24 字节施法上下文长度。
/// 客户端 version.1 实测上行 `0x1008/0x100A/0x100B/0x100C` 施法上下文长度（6 头 + 32 body = 38 字节）。
pub const CLIENT_SKILL_CONTEXT_LEN: usize = 32;

// ---------------------------------------------------------------- 骑乘（坐骑部件）
//
// 三个动作都由客户端 `CActorPart_Ride::Create`（ThingClient 0x10001f70）注册，
// 处理器分别在 `0x1001dcf2` / `0x1001dd82` / `0x1001dda2`（2014 版 DLL 地址；
// version.1 的地址不同但逻辑一致，见旧服务端 `equipment_ride.py` 的逆向记录）。
//
// **第二个 dword 是「坐骑外观组索引」，不是资源 ID。** 客户端拿它去坐骑外观表
// 查键，查不到就 `return` —— 不报错、不打日志，表现是「人物摆出骑乘姿态、
// 脚下空无一物」。version.1 客户端没有 `horseavatar.cse`，唯一能查的是
// `Horse.cse` 的 12 条职业坐骑，所以组索引只能是 1..12。

/// 动作号：骑乘配置表（下发）。body = `u32 当前骑乘ID + u32 条数 + n×(u32 坐骑ID, u32 外观组)`。
///
/// 客户端处理器开头有一句「旧 cur 非 0 就只更新表、不触发上骑」，
/// 所以想让它真的骑上去，要么 `current` 传 0 且紧跟一条 0x105f，
/// 要么先发一条 0x1060 把 cur 清 0。
pub const ACTION_RIDE_TABLE: u16 = 0x1061;
/// 动作号：上骑 / 切换坐骑（下发）。body **必须严格 8 字节** = `u32 坐骑ID + u32 外观组`，
/// 长度不对客户端整包丢弃。
pub const ACTION_RIDE_MOUNT: u16 = 0x105F;
/// 动作号：下骑（下发）。body 可为空（客户端处理器不检查长度）。
pub const ACTION_RIDE_CLEAR: u16 = 0x1060;

/// 组一条 0x1061 骑乘配置表。`entries` 是 `(坐骑ID, 外观组)` 列表。
///
/// version.1 只需下发一条（当前角色该骑的那只），不要下发整张 12 条表 ——
/// 客户端会为每一条建记录，多余条目没有副作用但会白占内存。
pub fn encode_ride_table_action(
    uid: i64,
    current_ride_id: u32,
    entries: &[(u32, u32)],
    out: &mut [u8],
) -> Result<usize, WireError> {
    let body_len = 8 + entries.len() * 8;
    if out.len() < THING_ACTION_HEAD_LEN + body_len {
        return Err(WireError::BufferTooSmall);
    }
    let mut body = Vec::with_capacity(body_len);
    body.extend_from_slice(&current_ride_id.to_le_bytes());
    body.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (ride_id, group) in entries {
        body.extend_from_slice(&ride_id.to_le_bytes());
        body.extend_from_slice(&group.to_le_bytes());
    }
    encode_thing_action(uid, ACTION_RIDE_TABLE, &body, out)
}

/// 组一条 0x105f 上骑。`ride_id` 与 `appearance_group` 在 version.1 下同值（1..12）。
pub fn encode_ride_mount_action(
    uid: i64,
    ride_id: u32,
    appearance_group: u32,
    out: &mut [u8],
) -> Result<usize, WireError> {
    let mut body = [0u8; 8];
    body[0..4].copy_from_slice(&ride_id.to_le_bytes());
    body[4..8].copy_from_slice(&appearance_group.to_le_bytes());
    encode_thing_action(uid, ACTION_RIDE_MOUNT, &body, out)
}

/// 组一条 0x1060 下骑（14 字节动作头、无正文）。
pub fn encode_ride_clear_action(uid: i64, out: &mut [u8]) -> Result<usize, WireError> {
    encode_thing_action(uid, ACTION_RIDE_CLEAR, &[], out)
}

/// 客户端一次施法/攻击请求（version.1 32 字节 `SUseSkillContext`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCast {
    pub skill_id: u16,
    pub level: u16,
    pub target_uid: i64,
    pub x: i16,
    pub y: i16,
    pub check_id: u16,
}

/// 解客户端上行施法包（`body` 从 action 之后开始，即 `packet[6..]`）。
///
/// version.1 实测布局（6 头 + 32 body = 38 字节，MSVC 对 `u64` 8 字节对齐）：
/// - `+0..2`   `u16 skill_id`
/// - `+2..4`   `u16 level`
/// - `+4..8`   4 字节 ABI 对齐填充（未初始化栈垃圾，必须跳过）
/// - `+8..16`  `u64 target_uid`（0 表示地面/无目标施法）
/// - `+16..18` `i16 x`
/// - `+18..20` `i16 y`
/// - `+20..22` `u16 check_id`
pub fn decode_client_skill_cast(body: &[u8]) -> Result<SkillCast, WireError> {
    if body.len() < CLIENT_SKILL_CONTEXT_LEN {
        return Err(WireError::BufferTooSmall);
    }
    let skill_id = u16::from_le_bytes([body[0], body[1]]);
    let level = u16::from_le_bytes([body[2], body[3]]);
    let target_uid = i64::from_le_bytes(body[8..16].try_into().unwrap());
    let x = i16::from_le_bytes([body[16], body[17]]);
    let y = i16::from_le_bytes([body[18], body[19]]);
    let check_id = u16::from_le_bytes([body[20], body[21]]);
    Ok(SkillCast {
        skill_id,
        level,
        target_uid,
        x,
        y,
        check_id,
    })
}

/// 组一个 `0x1012` 伤害受击包（14 头 + 20 body = 34 字节；动作头 uid = **挨打的那一方**）。
pub fn encode_damage_action(
    target_uid: i64,
    attacker_uid: i64,
    skill_id: u16,
    hit_flag: u16,
    damage: i32,
    out: &mut [u8],
) -> Result<usize, WireError> {
    let mut hit = [0u8; 20];
    hit[0..8].copy_from_slice(&(attacker_uid as u64).to_le_bytes());
    hit[8..10].copy_from_slice(&skill_id.to_le_bytes());
    hit[14..16].copy_from_slice(&hit_flag.to_le_bytes());
    hit[16..20].copy_from_slice(&damage.max(0).to_le_bytes());
    encode_thing_action(target_uid, ACTION_DAMAGE, &hit, out)
}

/// 解客户端上行移动包（`body` 从 action 之后开始，即 `packet[6..]`）。
///
/// 布局：`u32 附加字段` + `u32 点数 n` + `n × { i16 x; i16 y }`。
/// 客户端只发终点序列，中间点由它自己插值，所以这里原样返回整条路径。
pub fn decode_client_move(body: &[u8]) -> Result<(u32, Vec<POINTS>), WireError> {
    if body.len() < CLIENT_MOVE_PREFIX_LEN {
        return Err(WireError::Truncated);
    }
    let field = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let count = u32::from_le_bytes([body[4], body[5], body[6], body[7]]) as usize;
    if count == 0 || count > CLIENT_MAX_PATH_POINTS {
        return Err(WireError::BadPathLength);
    }
    let needed = CLIENT_MOVE_PREFIX_LEN + count * 4;
    if body.len() < needed {
        return Err(WireError::Truncated);
    }
    let mut path = Vec::with_capacity(count);
    for index in 0..count {
        let offset = CLIENT_MOVE_PREFIX_LEN + index * 4;
        let x = i16::from_le_bytes([body[offset], body[offset + 1]]);
        let y = i16::from_le_bytes([body[offset + 2], body[offset + 3]]);
        path.push(POINTS::new(x, y));
    }
    Ok((field, path))
}

/// 组「销毁实体」包：14 字节动作头 + 空 body。
///
/// `uid` 是完整的 64 位 ThingId；伪服把这个动作叫做 generic destroy，
/// 玩家下线、怪死亡、离开九宫格都用它。
pub fn encode_thing_destroy(uid: i64, out: &mut [u8]) -> Result<usize, WireError> {
    encode_thing_action(uid, ACTION_DESTROY, &[], out)
}

/// 组一个下行移动包：`SC_THING_ACTION_HEAD` + `u32 点数` + 点数组。
///
/// **下行与上行不对称，不要照抄上行的布局**（2026-11-27 实测修正）：
/// 客户端 `ThingClient!0x10016CE0` 拿到 body 后，第一个 u32 直接当点数用 ——
/// `n256_1 = *(_DWORD *)v9; v9 += 4; v6 = v9; if (n256_1 == 1) 单点 else if (n256_1 < 256) 路径`。
/// 上行（`decode_client_move`）才是 `u32 附加字段 + u32 点数` 的顺序；
/// 下行早期照抄上行多写了 4 字节附加字段，客户端把附加字段读成点数（恒 0），
/// 两个分支都不进、整个包被丢弃 —— 表现就是「服务端一直在走，客户端画面里一动不动」。
pub fn encode_move_action(  // 点数按原样全写，不做「超过 2 个点只写首末」的压缩：客户端自己按路径插值。
    uid: i64,
    path: &[POINTS],
    out: &mut [u8],
) -> Result<usize, WireError> {
    if path.is_empty() || path.len() > CLIENT_MAX_PATH_POINTS {
        return Err(WireError::BadPathLength);
    }
    let mut body = Vec::with_capacity(4 + path.len() * 4);
    body.extend_from_slice(&(path.len() as u32).to_le_bytes());
    for point in path {
        // POINTS 是 repr(C, packed)，字段不能取引用。
        let (x, y) = (point.x, point.y);
        body.extend_from_slice(&x.to_le_bytes());
        body.extend_from_slice(&y.to_le_bytes());
    }
    encode_thing_action(uid, ACTION_MOVE, &body, out)
}

/// 计算 8 方向，逐分支照抄 `CGameServerFacade::CalcDirection8_tile`。
///
/// 注意源码的注释与返回值是错位的（`dx > 0, dy > 0` 返回 2 却注释成 East），
/// 因为它的 y 轴向下。这里只照抄数值，不相信注释。
pub fn calc_direction8_tile(from: POINTS, to: POINTS) -> u8 {
    let delta_x = to.x as i32 - from.x as i32;
    let delta_y = to.y as i32 - from.y as i32;
    if delta_x > 0 {
        if delta_y > 0 {
            2
        } else if delta_y < 0 {
            4
        } else {
            3
        }
    } else if delta_x < 0 {
        if delta_y > 0 {
            0
        } else if delta_y < 0 {
            6
        } else {
            7
        }
    } else if delta_y > 0 {
        1
    } else {
        5
    }
}

/// 组一个移动广播包体（不含 `SC_THING_ACTION_HEAD`），照抄 `CrtCommand.cpp:200-243`。
///
/// 编码规则（与源码一致，别「优化」）：
///   - `chLen` 存的是**路径点数**，不是字节数；
///   - 点数 <= 2：把每个点都写下去；
///   - 点数 > 2：只写 `方向(1B) + 首点(4B) + 末点(4B)`，中间点由客户端自己插值。
///
/// `class_id` 是 `enThing_Class_*`（0 = 玩家角色，1 = NPC），
/// `ctr_id` 对玩家是 `GetActorDBID()`、对 NPC 是 `GetFastID()`。
pub fn encode_bcm_move(
    class_id: u8,
    ctr_id: i32,
    path: &[POINTS],
    out: &mut [u8],
) -> Result<usize, WireError> {
    if path.is_empty() || path.len() > MAX_PATH_POINTS {
        return Err(WireError::BadPathLength);
    }

    let mut head = SC_CrtMove::default();
    head.base_.chType = class_id;
    head.base_.nCtrID = ctr_id;
    head.chLen = path.len() as u8;
    let head_bytes = struct_bytes(&head);

    let body_len = if path.len() <= 2 {
        core::mem::size_of::<POINTS>() * path.len()
    } else {
        // 方向 1 字节 + 首点 4 字节 + 末点 4 字节
        1 + core::mem::size_of::<POINTS>() * 2
    };

    if out.len() < head_bytes.len() + body_len {
        return Err(WireError::BufferTooSmall);
    }

    let mut offset = head_bytes.len();
    out[..offset].copy_from_slice(head_bytes);

    if path.len() <= 2 {
        for point in path {
            offset += write_point(*point, &mut out[offset..])?;
        }
    } else {
        out[offset] = calc_direction8_tile(path[path.len() - 2], path[path.len() - 1]);
        offset += 1;
        offset += write_point(path[0], &mut out[offset..])?;
        offset += write_point(path[path.len() - 1], &mut out[offset..])?;
    }

    Ok(offset)
}

/// 把 `SC_THING_ACTION_HEAD` + 移动广播体 组到一起。
///
pub fn encode_move_broadcast(  // 广播用 `MAKE_MSGID(BCM, MOVE)` = 0x0217（CrtCommand.cpp:241）。
    uid: i64,
    class_id: u8,
    ctr_id: i32,
    path: &[POINTS],
    out: &mut [u8],
) -> Result<usize, WireError> {
    let mut body = [0u8; 64];
    let body_len = encode_bcm_move(class_id, ctr_id, path, &mut body)?;
    encode_thing_action(uid, crate::msgid::msgid::BCM_MOVE, &body[..body_len], out)
}

/// 客户端移动请求（CSC_MOVE 解密后的载荷）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveRequest<'a> {
    pub action_tick: u32,  // 客户端操作时间，服务端用做速度校验（P3.5 只透传，不校验）
    pub validate_code: u32,  // 客户端的位置校验码 1
    pub validate_code2: u32,  // 客户端的位置校验码 2
    pub path: &'a [POINTS],  // 路径点，第一个点必须等于角色当前所在地
}

/// 解析客户端移动请求，照抄 `CCrtCommand_Move::OnCommand/DoMove`（CrtCommand.cpp:43-113）。
///
/// 入参是**已经解密**的载荷，起点是 `m_dwTimeTick`（不含 `CS_ACTION_HEAD`）。
/// 加密参数见 `simple_crypt::MOVE_XOR_START/ADD`。
pub fn decode_move_request(payload: &[u8]) -> Result<MoveRequest<'_>, WireError> {
    if payload.len() < MOVE_REQUEST_PREFIX_LEN {
        return Err(WireError::Truncated);
    }

    let action_tick = read_u32(payload, 0)?;
    let validate_code = read_u32(payload, 4)?;
    let validate_code2 = read_u32(payload, 8)?;
    let path_len = read_u32(payload, 12)? as usize;
    let path_bytes = &payload[MOVE_REQUEST_PREFIX_LEN..];

    // C 侧：nPathLen <= 0 || nLen != nPathLen * sizeof(POINTS) -> FALSE
    if path_len == 0 || path_len > MAX_PATH_POINTS || path_bytes.len() != path_len * 4 {
        return Err(WireError::BadPathLength);
    }

    let path = parse_points(path_bytes)?;
    Ok(MoveRequest {
        action_tick,
        validate_code,
        validate_code2,
        path,
    })
}

fn write_point(point: POINTS, out: &mut [u8]) -> Result<usize, WireError> {
    let bytes = struct_bytes(&point);
    if out.len() < bytes.len() {
        return Err(WireError::BufferTooSmall);
    }
    out[..bytes.len()].copy_from_slice(bytes);
    Ok(bytes.len())
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, WireError> {
    let four = bytes
        .get(offset..offset + 4)
        .ok_or(WireError::Truncated)?;
    Ok(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
}

/// 把连续 4 字节点数组转成 POINTS 切片。
///
/// 这里没用 `read_struct` 一把梭：`POINTS` 是 packed 且 `&[POINTS]` 要求对齐，
/// 客户端发来的缓冲区不保证 4 字节对齐，因此逐点 `read_unaligned`。
fn parse_points(bytes: &[u8]) -> Result<&[POINTS], WireError> {
    if bytes.len() % 4 != 0 {
        return Err(WireError::BadPathLength);
    }
    // SAFETY: POINTS 是 repr(C, packed) 且内部只有 i16，任何 bit 模式都合法；
    // 4 字节一块刚好是 POINTS 的大小，按指针读出即等价于逐点 read_unaligned。
    let points = unsafe { core::slice::from_raw_parts(bytes.as_ptr() as *const POINTS, bytes.len() / 4) };
    // 借一次 read_struct 保证 read_unaligned 的语义在测试里也被覆盖
    debug_assert!(read_struct::<POINTS>(bytes).is_some() || bytes.is_empty());
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_client_move_single_point() {
        // 客户端 0x10016360 发出来的单点移动：总长 18 字节，body 从 action 之后是 12 字节。
        let mut body = Vec::new();
        body.extend_from_slice(&0x1122_3344u32.to_le_bytes()); // 附加字段
        body.extend_from_slice(&1u32.to_le_bytes());
        body.extend_from_slice(&150i16.to_le_bytes());
        body.extend_from_slice(&285i16.to_le_bytes());
        assert_eq!(body.len(), 12);

        let (field, path) = decode_client_move(&body).expect("应当解出来");
        assert_eq!(field, 0x1122_3344);
        assert_eq!(path.len(), 1);
        assert_eq!((path[0].x, path[0].y), (150, 285));
    }

    #[test]
    fn decodes_client_move_multi_point() {
        let mut body = Vec::new();
        body.extend_from_slice(&7u32.to_le_bytes());
        body.extend_from_slice(&3u32.to_le_bytes());
        for (x, y) in [(10i16, 20i16), (30, 40), (50, 60)] {
            body.extend_from_slice(&x.to_le_bytes());
            body.extend_from_slice(&y.to_le_bytes());
        }
        let (field, path) = decode_client_move(&body).expect("应当解出来");
        assert_eq!(field, 7);
        assert_eq!(path.len(), 3);
        assert_eq!((path[2].x, path[2].y), (50, 60));
    }

    #[test]
    fn rejects_bad_move_requests() {
        assert_eq!(decode_client_move(&[0u8; 7]), Err(WireError::Truncated));

        let mut zero = Vec::new();
        zero.extend_from_slice(&0u32.to_le_bytes());
        zero.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(decode_client_move(&zero), Err(WireError::BadPathLength));

        let mut huge = Vec::new();
        huge.extend_from_slice(&0u32.to_le_bytes());
        huge.extend_from_slice(&257u32.to_le_bytes());
        assert_eq!(decode_client_move(&huge), Err(WireError::BadPathLength));

        let mut short = Vec::new();
        short.extend_from_slice(&0u32.to_le_bytes());
        short.extend_from_slice(&2u32.to_le_bytes());
        short.extend_from_slice(&1i16.to_le_bytes());
        short.extend_from_slice(&2i16.to_le_bytes());
        assert_eq!(decode_client_move(&short), Err(WireError::Truncated));
    }

    #[test]
    fn move_action_body_starts_with_point_count() {
        let path = [POINTS::new(150, 285), POINTS::new(152, 287)];
        let mut out = [0u8; 128];
        let len = encode_move_action(42, &path, &mut out).expect("编码失败");
        // 14 字节动作头 + 4 点数 + 2×4 点。
        // 客户端 `ThingClient!0x10016CE0` 把 body 第一个 u32 当点数，所以这里一个
        // 附加字段都不能多写；多写 4 字节会让客户端读到点数 0 而丢弃整包。
        assert_eq!(len, THING_ACTION_HEAD_LEN + 4 + 8);
        assert_eq!(&out[0..2], &[5, 0]);
        assert_eq!(&out[2..4], &[5, 0]);
        assert_eq!(&out[4..8], &[42, 0, 0, 0]);
        assert_eq!(u16::from_le_bytes([out[12], out[13]]), ACTION_MOVE);
        assert_eq!(u32::from_le_bytes(out[14..18].try_into().unwrap()), 2);
        assert_eq!(i16::from_le_bytes([out[18], out[19]]), 150);
        assert_eq!(i16::from_le_bytes([out[20], out[21]]), 285);
        assert_eq!(i16::from_le_bytes([out[22], out[23]]), 152);
        assert_eq!(i16::from_le_bytes([out[24], out[25]]), 287);
    }

    #[test]
    fn destroy_action_is_header_only() {
        let mut out = [0u8; 32];
        let len = encode_thing_destroy(0x0202_0000, &mut out).expect("编码失败");
        assert_eq!(len, THING_ACTION_HEAD_LEN);
        assert_eq!(&out[0..2], &[5, 0]);
        assert_eq!(&out[2..4], &[5, 0]);
        assert_eq!(u32::from_le_bytes(out[4..8].try_into().unwrap()), 0x0202_0000);
        assert_eq!(u32::from_le_bytes(out[8..12].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes([out[12], out[13]]), ACTION_DESTROY);
    }

    #[test]
    fn move_action_rejects_empty_and_oversized_paths() {
        let mut out = [0u8; 4096];
        assert_eq!(encode_move_action(1, &[], &mut out), Err(WireError::BadPathLength));
        let too_many = vec![POINTS::new(1, 1); CLIENT_MAX_PATH_POINTS + 1];
        assert_eq!(
            encode_move_action(1, &too_many, &mut out),
            Err(WireError::BadPathLength)
        );
    }

    #[test]
    fn direction_matches_server_switch() {
        let origin = POINTS::new(10, 10);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(11, 11)), 2);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(11, 9)), 4);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(11, 10)), 3);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(9, 11)), 0);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(9, 9)), 6);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(9, 10)), 7);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(10, 11)), 1);
        assert_eq!(calc_direction8_tile(origin, POINTS::new(10, 9)), 5);
        assert_eq!(calc_direction8_tile(origin, origin), 5);
    }

    #[test]
    fn short_path_writes_every_point() {
        let path = [POINTS::new(1, 2), POINTS::new(3, 4)];
        let mut out = [0u8; 32];
        let len = encode_bcm_move(0, 7, &path, &mut out).unwrap();
        assert_eq!(len, 6 + 8);
        assert_eq!(out[0], 0); // chType
        assert_eq!(&out[1..5], &[7u8, 0, 0, 0][..]); // nCtrID
        assert_eq!(out[5], 2); // chLen = 点数
        assert_eq!(&out[6..14], &[1u8, 0, 2, 0, 3, 0, 4, 0][..]);
    }

    #[test]
    fn long_path_writes_direction_and_two_endpoints() {
        let path = [POINTS::new(1, 1), POINTS::new(2, 2), POINTS::new(3, 3)];
        let mut out = [0u8; 32];
        let len = encode_bcm_move(1, -1, &path, &mut out).unwrap();
        assert_eq!(len, 6 + 9);
        assert_eq!(out[5], 3);
        assert_eq!(out[6], 2); // 从 (2,2) 到 (3,3) 的方向
        assert_eq!(&out[7..11], &[1u8, 0, 1, 0][..]); // 首点
        assert_eq!(&out[11..15], &[3u8, 0, 3, 0][..]); // 末点
    }

    #[test]
    fn move_broadcast_wraps_action_head() {
        let path = [POINTS::new(5, 6)];
        let mut out = [0u8; 64];
        let len = encode_move_broadcast(0x0102_0304_0506_0708, 0, 42, &path, &mut out).unwrap();
        assert_eq!(len, THING_ACTION_HEAD_LEN + CRT_MOVE_HEAD_LEN + 4);
        assert_eq!(&out[0..2], &[5u8, 0][..]); // root = CMD_ROOT_THING
        assert_eq!(&out[2..4], &[5u8, 0][..]); // main = THING_MAIN_ACTION（version.1 用 5）
        assert_eq!(&out[4..12], &[0x08u8, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01][..]);
        assert_eq!(&out[12..14], &[0x17u8, 0x02][..]); // BCM_MOVE
    }

    #[test]
    fn public_packet_is_head_plus_body() {
        let mut out = [0u8; 64];
        let len = encode_thing_public(9, 0, &[0xAA, 0xBB], &mut out).unwrap();
        assert_eq!(len, THING_PUBLIC_HEAD_LEN + 2);
        // 头必须自带 root=5 / main=2，否则客户端直接丢弃
        assert_eq!(&out[0..2], &[5u8, 0][..]);
        assert_eq!(&out[2..4], &[2u8, 0][..]);
        // 尾部 u16 是 body 字节数，不是保留位（伪服 npc.py:1856 实证）
        assert_eq!(&out[14..16], &[2u8, 0][..]);
        assert_eq!(&out[16..18], &[0xAAu8, 0xBB][..]);
    }

    #[test]
    fn rejects_bad_path_lengths() {
        let mut out = [0u8; 512];
        assert_eq!(encode_bcm_move(0, 0, &[], &mut out), Err(WireError::BadPathLength));
        let too_long = vec![POINTS::new(0, 0); MAX_PATH_POINTS + 1];
        assert_eq!(encode_bcm_move(0, 0, &too_long, &mut out), Err(WireError::BadPathLength));
    }

    #[test]
    fn rejects_small_output_buffer() {
        let path = [POINTS::new(1, 2)];
        let mut out = [0u8; 8];
        assert_eq!(encode_bcm_move(0, 0, &path, &mut out), Err(WireError::BufferTooSmall));
    }

    #[test]
    fn decodes_move_request_and_validates_length() {
        let mut payload = Vec::new();
        payload.extend_from_slice(&0x1122_3344u32.to_le_bytes());
        payload.extend_from_slice(&0x5566_7788u32.to_le_bytes());
        payload.extend_from_slice(&0x99AA_BBCCu32.to_le_bytes());
        payload.extend_from_slice(&2u32.to_le_bytes());
        payload.extend_from_slice(&[10, 0, 20, 0]);
        payload.extend_from_slice(&[30, 0, 40, 0]);

        let request = decode_move_request(&payload).unwrap();
        assert_eq!(request.action_tick, 0x1122_3344);
        assert_eq!(request.validate_code, 0x5566_7788);
        assert_eq!(request.validate_code2, 0x99AA_BBCC);
        assert_eq!(request.path.len(), 2);
        assert_eq!(request.path[0], POINTS::new(10, 20));
        assert_eq!(request.path[1], POINTS::new(30, 40));

        // 声明的点数与载荷不符时必须拒绝（C 侧同样判 nLen != nPathLen * sizeof(POINTS)）
        let mut bad = payload.clone();
        bad[12] = 3;
        assert_eq!(decode_move_request(&bad), Err(WireError::BadPathLength));

        // 点数 0 拒绝
        let mut zero = payload.clone();
        zero[12] = 0;
        assert_eq!(decode_move_request(&zero), Err(WireError::BadPathLength));

        // 载荷不足固定前缀拒绝
        assert_eq!(decode_move_request(&payload[..15]), Err(WireError::Truncated));
    }

    #[test]
    fn move_request_round_trips_through_encoder() {
        // 用自己组出来的广播包当输入太长，这里只验「编码器写出的点能被解码器读回」
        let path = [POINTS::new(-7, 13)];
        let mut out = [0u8; 32];
        let len = encode_bcm_move(0, 0, &path, &mut out).unwrap();
        let body = &out[CRT_MOVE_HEAD_LEN..len];
        let points = parse_points(body).unwrap();
        assert_eq!(points, &path[..]);
    }

    #[test]
    fn decodes_client_skill_cast_32_byte_with_msvc_padding() {
        // 实测 0x100C 的 32B body：+4..8 是栈上未初始化垃圾，target_uid 在 +8..16。
        let mut body = [0u8; CLIENT_SKILL_CONTEXT_LEN];
        body[0..2].copy_from_slice(&1u16.to_le_bytes());
        body[2..4].copy_from_slice(&12u16.to_le_bytes());
        body[4..8].copy_from_slice(&[0x80, 0x4A, 0x00, 0x0C]); // 垃圾填充
        body[8..16].copy_from_slice(&0x0201_0045u64.to_le_bytes());
        body[16..18].copy_from_slice(&170i16.to_le_bytes());
        body[18..20].copy_from_slice(&350i16.to_le_bytes());
        body[20..22].copy_from_slice(&7u16.to_le_bytes());

        let cast = decode_client_skill_cast(&body).expect("应当解出 32B 施法上下文");
        assert_eq!(cast.skill_id, 1);
        assert_eq!(cast.level, 12);
        assert_eq!(cast.target_uid, 0x0201_0045);
        assert_eq!((cast.x, cast.y), (170, 350));
        assert_eq!(cast.check_id, 7);

        assert_eq!(decode_client_skill_cast(&body[..24]), Err(WireError::BufferTooSmall));
    }

    #[test]
    fn damage_action_is_34_bytes_with_action_1012_and_hit_flag() {
        let mut out = [0u8; 64];
        let len = encode_damage_action(0x0201_0045, 7, 1, DAMAGE_FLAG_CRIT, 420, &mut out).unwrap();
        assert_eq!(len, THING_ACTION_HEAD_LEN + 20);
        assert_eq!(len, 34);
        assert_eq!(u16::from_le_bytes([out[12], out[13]]), ACTION_DAMAGE);
        assert_eq!(ACTION_DAMAGE, 0x1012);
        let body = &out[THING_ACTION_HEAD_LEN..len];
        assert_eq!(u64::from_le_bytes(body[0..8].try_into().unwrap()), 7);
        assert_eq!(u16::from_le_bytes([body[8], body[9]]), 1);
        assert_eq!(u16::from_le_bytes([body[14], body[15]]), DAMAGE_FLAG_CRIT);
        assert_eq!(i32::from_le_bytes(body[16..20].try_into().unwrap()), 420);
    }
}
