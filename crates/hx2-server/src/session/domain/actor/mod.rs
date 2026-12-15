//! 人物系统：属性计算与下发。
//!
//! 属性同步包（`0x0F`）的唯一出口；数值来源是 `hx2_actor` 的属性模型，
//! 本模块只负责组包与寻址。

pub(crate) mod panel;
pub(crate) mod runtime;

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::session::AppState;

use hx2_actor::sync::{encode_single_prop, SYNC_CTRL_TYPE_ACTOR};

use crate::session::infra::send_via;

/// 单属性同步（`root = 0x0F`，13 字节）。血蓝可能超过 65535，必须走单属性包。
pub(crate) fn push_sync_prop(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    prop_id: u8,
    value: i32,
) -> io::Result<()> {
    let packet = encode_single_prop(SYNC_CTRL_TYPE_ACTOR, actor_id as u32, prop_id, value);
    send_via(writer, &packet)
}

/// 动作号：属性刷新（下行 THING 动作 0x1035）。
///
/// 客户端 `CreatureActionCSCManager::Create`（`ThingClient!0x10017C80`）注册的第 12 项，
/// 动作号 4149 = 0x1035，执行函数 `ThingClient!0x10017720`，RTTI 名
/// `.?AVCCreatureAction_Creature_OpenBox_CSC@@`（类名叫 OpenBox，但实参语义是属性刷新）。
///
/// body 解析（伪 C 实证）：
/// ```c
/// n3 = *v19++;                              // body[0..4] = 类型
/// if (n3 == 1) { propId = *v19++; value = *v19;
///                SetPropNum(propId, value); }   // 单属性 → 12 字节
/// …
/// v4 = GetPropNum(40);  sub_10019F20(&v4);  // ★ 按当前移速等级重算动画帧
/// ```
///
/// **这条是动态改移速表现唯一验证过的候选**：root 0x0F 的 `SC_SyncProp` 只写属性值、
/// 不重算动画（2026-12-03 实测连发 40=8 / 40=4，客户端走动速度不变）。
pub(crate) const ACTION_BRUSH_PROP: u16 = 0x1035;

/// 下发「属性刷新」动作：`[u32 1][u32 propId][u32 value]`。
///
/// 动作头的 uid 是**要刷新的那个实体**（玩家自己 = actor_id）。
pub(crate) fn send_brush_prop(
    writer: &Sender<Vec<u8>>,
    actor_id: i32,
    prop_id: u32,
    value: u32,
) -> io::Result<()> {
    let mut body = Vec::with_capacity(12);
    body.extend_from_slice(&1u32.to_le_bytes());
    body.extend_from_slice(&prop_id.to_le_bytes());
    body.extend_from_slice(&value.to_le_bytes());
    let mut packet = vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN + body.len()];
    let len = hx2_proto::wire::encode_thing_action(
        i64::from(actor_id),
        ACTION_BRUSH_PROP,
        &body,
        &mut packet,
    )
    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?;
    packet.truncate(len);
    send_via(writer, &packet)
}

/// 改身上的钱并落盘，返回改完的数额。没钱/没角色时返回原值。
pub(crate) fn add_held_money(state: &Arc<AppState>, actor_id: i32, delta: i64) -> i64 {
    let Ok(database) = state.database.lock() else {
        return 0;
    };
    let Ok(Some(record)) = hx2_db::actor::load(&database, actor_id) else {
        return 0;
    };
    let mut data = hx2_actor::ActorData::from_record(record);
    data.add_held_money(delta, &state.levels);
    let held_after = data.held_money();
    if let Err(error) = hx2_db::actor::save(&database, data.record()) {
        println!("[goods] actor {actor_id} 改钱失败: {error}");
    }
    held_after
}

/// 角色再收入 `amount` 文是否仍不超过等级上限；读不到角色时按不可收入处理。
pub(crate) fn can_receive_held_money(state: &Arc<AppState>, actor_id: i32, amount: i64) -> bool {
    let Ok(database) = state.database.lock() else {
        return false;
    };
    let Ok(Some(record)) = hx2_db::actor::load(&database, actor_id) else {
        return false;
    };
    hx2_actor::ActorData::from_record(record).can_receive_held_money(amount, &state.levels)
}
