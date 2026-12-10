//! 属性同步包：`CMD_ROOT_SYNC_PROP = 0x000F`。
//!
//! ## 证据来源（不是猜的）
//!
//! 这套格式来自 `version.1` 客户端二进制，不是原厂源码：
//!
//! - root 常量：`Common/DMsgKeyRoot.h` 原文 `#define CMD_ROOT_SYNC_PROP 0x000F`，注释「同步生物某个属性的消息码，
//!   专门提出来，减少服务器和客户端之间的数据流量」。
//! - 没有 main/action：`Controller.dll!sub_10013AD0`（`CRunClientLinkSink::Dispatch`）里只有 `root == 5` 才读 action，
//!   其余 `root < 0x10` 直接按 `root` 索引 handler 链，handler 收到的是 `pkt + 2` 起、`len - 2` 的 body。
//! - body 布局：`SrcClient/Game/MsgReceiver.cpp:564` 的 `CSyncPropReceiver::OnReceived` 先判 `nLen < sizeof(SC_SyncMultiProp)`（6），
//!   再按 `byNum == 1` 分流到 `SYNC_SINGLE_PROP` / `SYNC_MULTI_PROP`。
//! - 字段落点：`ThingClient!sub_10013270`（`CHero::SetCrtPropNum`）是**硬编码偏移的 switch**，反出了完整 selector 表。
//!
//! ## ⚠ selector 编号与参考服务端源码**不一致**
//!
//! 参考服务端 `Common/DCreatureProp.h` 的 `ECRT_PROP` 里 `HP = 2`、`HP_Max = 3`、`MP = 4`、`MP_Max = 5`，
//! 还有 `150..232` 的玩家专属区。但 `version.1` 客户端的 switch **没有 2、没有 14、没有 150..232**，
//! 而且 `3` 写的是对象 `+37`（私有上下文 `0x15` = **性别**）、`7` 写 `+49`（= **当前 HP**）。
//!
//! 两套编号完全不同，**必须以客户端 switch 为准**（客户端是唯一契约）。
//! 服务端源码版 `CHero::SetCrtPropNum`（`SrcClient/ThingClient/Hero.cpp:184`）用的是 `m_pBasePropPtr[enPropID]` 指针数组，
//! 与 version.1 的 switch 实现不是一个分支 —— 说明 version.1 更早。
//!
//! ## 客户端不认的 selector
//!
//! 下发 `2` / `150..232` / `175` / `176` / `177` / `179` 会触发客户端错误串
//! `"error : CHero::SetPropNum : Invalid Propertiy ID[ %d ]!"`（VA `0x100357D0`）并整条丢弃。
//! 所以「经验值」**不走** SYNC_PROP（走哪条还没确定，见文档 §6.4）。

use crate::attributes::ActorAttributes;

/// 属性同步的根消息码：`CMD_ROOT_SYNC_PROP`。
///
pub const CMD_ROOT_SYNC_PROP: u16 = 0x000F;  // 这个包**没有 main/action**，只有 `[u16 root][body]`。

pub const SYNC_CTRL_TYPE_ACTOR: u8 = 0;  // `chType`：玩家（`enThing_Class_Actor`）。
pub const SYNC_CTRL_TYPE_MONSTER: u8 = 1;  // `chType`：怪物 / NPC（`enThing_Class_NPC`）。

pub const SYNC_HEADER_LEN: usize = 6;  // 包头长度：`chType(1) + nCtrID(4) + byNum(1)`。
pub const SYNC_SINGLE_BODY_LEN: usize = SYNC_HEADER_LEN + 5;  // 单属性包 body 长度：包头 6 + `byPropID(1)` + `nValue(i32 4)`。
pub const SYNC_PAIR_LEN: usize = 3;  // 多属性包里一对的长度：`byPropID(1) + wValue(u16 2)`。
pub const SYNC_MAX_PAIRS: usize = 255;  // 一个多属性包最多带多少对（`byNum` 是 1 字节）。

// ---- selector（来自 `ThingClient!sub_10013270` 的 switch，不是 ECRT_PROP）----

pub const PROP_NAME: u8 = 1;  // 名字：**走字符串通道，不走 SYNC_PROP**（`ThingClient!sub_10013D90` slot 26）。
pub const PROP_SEX: u8 = 3;  // 性别（对象 `+37`，上下文 `0x15`）。
pub const PROP_LEVEL: u8 = 4;  // 等级：**0 基**，数值 = 真实等级 − 1（`WndMgr!sub_10062EA0` 里 `sprintf("%d", get(4) + 1)`）。
pub const PROP_PROFESSION: u8 = 6;  // 职业 / 门派（对象 `+45`，上下文 `0x1D`）。
pub const PROP_HP: u8 = 7;  // 当前 HP（对象 `+49`，上下文 `0x21`）。
pub const PROP_HP_MAX: u8 = 8;  // HP 上限（对象 `+53`，上下文 `0x25`）。
pub const PROP_MP: u8 = 9;  // 当前 MP（对象 `+57`，上下文 `0x29`）。
pub const PROP_MP_MAX: u8 = 10;  // MP 上限（对象 `+61`，上下文 `0x2D`）。
pub const PROP_MOVEMENT_MODE: u8 = 39;  // 移动模式：0 跑 / 1 走 / 2 坐（对象 `+65`，上下文 `0x31`）。
pub const PROP_MOVE_SPEED_LEVEL: u8 = 40;  // 移动速度等级：客户端 clamp 到 0..8（对象 `+69`，上下文 `0x35`）。
// 脸型与携带金钱**不走 SYNC_PROP**，因此这里没有对应常量。
//
// `ThingClient!sub_10013270`（`CHero::SetCrtPropNum`）的完整 selector 表里确实有它们：
// `case 0x426 (1062)` → `this+85`（减 16 字节头 = 上下文 `0x45` 脸型）；
// `case 0x3F6 (1014)` → `this+125`（= 上下文 `0x6D` 携带金钱）。
// 但 SYNC_PROP 的 `byPropID` 只有 **1 字节**，1062 / 1014 装不进去——
// 1003..1073 这一批走的是 `SetCrtPropNum(unsigned int, int)` 的宽通道，不是同步包。
// 这两个字段随主角私有上下文 `(5,1)` 一次下发即可。
pub const PROP_ATTRIBUTE_SLOT_FIRST: u8 = 11;  // 属性数组第一个槽（对象 `+137`，上下文 `0x79`），共 24 槽：11..=34。
pub const PROP_ATTRIBUTE_SLOT_LAST: u8 = 34;  // 属性数组最后一个槽（对象 `+229`，上下文 `0xD5`）。
pub const PROP_ATTRIBUTE_SLOT_COUNT: usize = 24;  // 属性数组的槽数。

/// 一次属性变化需要通知客户端的字段集合。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttributeDelta {
    pub hp: i32,
    pub hp_max: i32,
    pub mp: i32,
    pub mp_max: i32,
}

impl AttributeDelta {
    pub fn between(before: ActorAttributes, after: ActorAttributes, hp: i32, mp: i32) -> Option<Self> {  // 对比前后两份快照，算出要下发的差异；没有变化返回 `None`。
        if before == after {
            return None;
        }
        Some(Self {
            hp,
            hp_max: after.hp_max,
            mp,
            mp_max: after.mp_max,
        })
    }
}

/// 解出来的一条属性。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyncPropEntry {
    pub prop_id: u8,
    pub value: i32,  // 单属性包的 `int` 值，或多属性包里的 `WORD` 值。
}

/// 解出来的一个同步包。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncPropPacket {
    pub control_type: u8,  // 0 = 玩家，1 = 怪物。
    pub control_id: u32,  // 玩家的 ActorDBID，或怪物的 FastID。
    pub entries: Vec<SyncPropEntry>,
}

/// 组一条**单属性**同步包（客户端总长 13 字节：root 2 + body 11）。
///
/// `control_id`：玩家传 `ActorDBID`，怪物传 `FastID`。
/// `prop_id` 用本模块的 `PROP_*` 常量。
pub fn encode_single_prop(control_type: u8, control_id: u32, prop_id: u8, value: i32) -> Vec<u8> {
    let mut packet = Vec::with_capacity(2 + SYNC_SINGLE_BODY_LEN);
    packet.extend_from_slice(&CMD_ROOT_SYNC_PROP.to_le_bytes());
    packet.push(control_type);
    packet.extend_from_slice(&control_id.to_le_bytes());
    packet.push(1);
    packet.push(prop_id);
    packet.extend_from_slice(&value.to_le_bytes());
    packet
}

/// 组一条**多属性**同步包（`byNum > 1`，每对 3 字节）。
///
/// ⚠ 多属性包的值域是 **`WORD`（0..=65535）**，超过会被客户端截断。
/// 血蓝上限这类可能超过 65535 的值，用 [`encode_single_prop`] 单独发。
///
pub fn encode_multi_prop(  // `pairs` 为空或超过 [`SYNC_MAX_PAIRS`] 返回 `None`。
    control_type: u8,
    control_id: u32,
    pairs: &[(u8, u16)],
) -> Option<Vec<u8>> {
    if pairs.is_empty() || pairs.len() > SYNC_MAX_PAIRS {
        return None;
    }
    let mut packet = Vec::with_capacity(2 + SYNC_HEADER_LEN + pairs.len() * SYNC_PAIR_LEN);
    packet.extend_from_slice(&CMD_ROOT_SYNC_PROP.to_le_bytes());
    packet.push(control_type);
    packet.extend_from_slice(&control_id.to_le_bytes());
    packet.push(pairs.len() as u8);
    for (prop_id, value) in pairs {
        packet.push(*prop_id);
        packet.extend_from_slice(&value.to_le_bytes());
    }
    Some(packet)
}

/// 解析一个同步包（用于自测与日志）。
///
pub fn decode_sync_prop(packet: &[u8]) -> Option<SyncPropPacket> {  // 输入是**完整包**（含 2 字节 root）。
    if packet.len() < 2 + SYNC_HEADER_LEN {
        return None;
    }
    let root = u16::from_le_bytes([packet[0], packet[1]]);
    if root != CMD_ROOT_SYNC_PROP {
        return None;
    }
    let body = &packet[2..];
    let control_type = body[0];
    let control_id = u32::from_le_bytes([body[1], body[2], body[3], body[4]]);
    let count = body[5] as usize;
    if count == 0 {
        return None;
    }
    let mut entries = Vec::with_capacity(count);
    if count == 1 {
        // 单属性：byPropID(1) + nValue(i32 4)
        if body.len() < SYNC_SINGLE_BODY_LEN {
            return None;
        }
        let prop_id = body[SYNC_HEADER_LEN];
        let value = i32::from_le_bytes([
            body[SYNC_HEADER_LEN + 1],
            body[SYNC_HEADER_LEN + 2],
            body[SYNC_HEADER_LEN + 3],
            body[SYNC_HEADER_LEN + 4],
        ]);
        entries.push(SyncPropEntry { prop_id, value });
    } else {
        // 多属性：byNum × { byPropID(1) + wValue(u16 2) }
        let need = SYNC_HEADER_LEN + count * SYNC_PAIR_LEN;
        if body.len() < need {
            return None;
        }
        for index in 0..count {
            let start = SYNC_HEADER_LEN + index * SYNC_PAIR_LEN;
            let prop_id = body[start];
            let value = u16::from_le_bytes([body[start + 1], body[start + 2]]) as i32;
            entries.push(SyncPropEntry { prop_id, value });
        }
    }
    Some(SyncPropPacket {
        control_type,
        control_id,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_snapshots_produce_no_delta() {
        let attributes = ActorAttributes {
            hp_max: 100,
            mp_max: 50,
        };
        assert!(AttributeDelta::between(attributes, attributes, 80, 40).is_none());
    }

    #[test]
    fn changed_limits_produce_delta() {
        let before = ActorAttributes {
            hp_max: 100,
            mp_max: 50,
        };
        let after = ActorAttributes {
            hp_max: 140,
            mp_max: 70,
        };
        let delta = AttributeDelta::between(before, after, 120, 60).expect("应当有差异");
        assert_eq!(delta.hp_max, 140);
        assert_eq!(delta.mp_max, 70);
        assert_eq!(delta.hp, 120);
    }

    #[test]
    fn single_prop_packet_is_thirteen_bytes() {
        let packet = encode_single_prop(SYNC_CTRL_TYPE_ACTOR, 42, PROP_HP, 1580);
        assert_eq!(packet.len(), 13, "root 2 + body 11");
        assert_eq!(&packet[0..2], &[0x0F, 0x00], "root 必须是 0x000F");
        assert_eq!(packet[2], 0, "chType = 玩家");
        assert_eq!(&packet[3..7], &42u32.to_le_bytes(), "nCtrID");
        assert_eq!(packet[7], 1, "byNum = 1");
        assert_eq!(packet[8], PROP_HP);
        assert_eq!(&packet[9..13], &1580i32.to_le_bytes());
    }

    #[test]
    fn single_prop_round_trips() {
        let packet = encode_single_prop(SYNC_CTRL_TYPE_MONSTER, 33685504, PROP_HP_MAX, 999);
        let decoded = decode_sync_prop(&packet).expect("应当能解");
        assert_eq!(decoded.control_type, SYNC_CTRL_TYPE_MONSTER);
        assert_eq!(decoded.control_id, 33685504);
        assert_eq!(decoded.entries.len(), 1);
        assert_eq!(decoded.entries[0].prop_id, PROP_HP_MAX);
        assert_eq!(decoded.entries[0].value, 999);
    }

    #[test]
    fn multi_prop_packet_is_header_plus_pairs() {
        let packet = encode_multi_prop(SYNC_CTRL_TYPE_ACTOR, 1, &[(PROP_HP, 800), (PROP_MP, 300)])
            .expect("应当能组包");
        assert_eq!(packet.len(), 2 + SYNC_HEADER_LEN + 2 * SYNC_PAIR_LEN);
        assert_eq!(packet[7], 2, "byNum = 2");
        assert_eq!(packet[8], PROP_HP);
        assert_eq!(&packet[9..11], &800u16.to_le_bytes());
        assert_eq!(packet[11], PROP_MP);
        assert_eq!(&packet[12..14], &300u16.to_le_bytes());

        let decoded = decode_sync_prop(&packet).expect("应当能解");
        assert_eq!(decoded.entries.len(), 2);
        assert_eq!(decoded.entries[1].prop_id, PROP_MP);
        assert_eq!(decoded.entries[1].value, 300);
    }

    #[test]
    fn multi_prop_rejects_empty_and_oversized() {
        assert!(encode_multi_prop(SYNC_CTRL_TYPE_ACTOR, 1, &[]).is_none());
        let too_many: Vec<(u8, u16)> = (0..256).map(|index| (index as u8, 1)).collect();
        assert!(encode_multi_prop(SYNC_CTRL_TYPE_ACTOR, 1, &too_many).is_none());
    }

    #[test]
    fn decode_rejects_wrong_root_and_short_body() {
        let mut packet = encode_single_prop(SYNC_CTRL_TYPE_ACTOR, 1, PROP_HP, 1);
        packet[0] = 0x10;
        assert!(decode_sync_prop(&packet).is_none(), "root 不对要拒");
        let good = encode_single_prop(SYNC_CTRL_TYPE_ACTOR, 1, PROP_HP, 1);
        assert!(decode_sync_prop(&good[..6]).is_none(), "短包要拒");
    }
}