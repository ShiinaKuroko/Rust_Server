//! 移动模式与移动速度的线格式。
//!
//! ## 证据来源
//!
//! - 上行 0x102C：客户端只发 6 字节（[u16 root][u16 main][u16 0x102C]），**没有 mode**，
//!   它只表示「我按了切换键」，新状态由服务端决定（依据：前人脚本
//!   hx2_movement_mode_hotfix.py 的两条正则，以及 generated/hx2_movement_action_evidence.json：
//!   context_size = 4、context_format = <I、receiver_va = 268495069、manager_member_offset = 12）。
//! - 下行 0x102C：10 字节，末尾追加 u32 mode。
//! - 客户端目标字段：selector 39 写对象 +0x41（上下文 0x31）移动模式；
//!   selector 40 写对象 +0x45（上下文 0x35）视图速度等级，**代码里硬 clamp 0..8**。
//!
//! ## 速度等级不是百分比
//!
//! 跑 = 6，走/坐 = 3。百分比（跑 0.05 s/tile、走 0.10 s/tile 的 2:1 关系）
//! 只用于服务端路径计时，不要把它当成下发的等级值。
//!
//! ## 0x1030 不是属性同步
//!
//! 我们已经在真客户端上实测过：把属性同步塞进 THING 动作 0x1030，
//! 客户端会在角色身上放一次「升级」特效，说明 0x1030 撞上了别的语义。
//! 属性同步走的是 root 层 CMD_ROOT_SYNC_PROP = 0x000F（见 hx2-actor 的 sync 模块）。

pub use crate::wire::{ACTION_MOVE_MODE, MOVE_MODE_RUN, MOVE_MODE_SIT, MOVE_MODE_WALK};

pub const MOVE_MODE_DOWNLINK_LEN: usize = 14 + 4;  // 下行移动模式包的总长度：动作头 14 字节 + u32 mode。
pub const MOVE_MODE_UPLINK_LEN: usize = 14;  // 上行移动模式包的总长度：只有动作头，没有 mode。

pub const MOVE_SPEED_LEVEL_MIN: i32 = 0;  // 客户端把速度等级 clamp 到这个区间。
pub const MOVE_SPEED_LEVEL_MAX: i32 = 8;

pub const SPEED_LEVEL_RUN: i32 = 6;  // 跑步时的视图速度等级。
pub const SPEED_LEVEL_WALK: i32 = 2;  // 走路与坐着时的视图速度等级。2026-11-28 用户实测跑步正常、走路快 30%，从 3 降到 2（-33%）。

pub const RUN_MILLIS_PER_TILE: u32 = 50;  // 路径耗时：跑步每格多少毫秒。
pub const WALK_MILLIS_PER_TILE: u32 = 100;  // 路径耗时：走路每格多少毫秒。

pub fn clamp_speed_level(level: i32) -> i32 {  // 把客户端可能传来的任意等级钳到合法区间。
    level.clamp(MOVE_SPEED_LEVEL_MIN, MOVE_SPEED_LEVEL_MAX)
}

pub fn speed_level_for_mode(mode: u32) -> i32 {  // 移动模式对应的视图速度等级。
    match mode {
        MOVE_MODE_RUN => SPEED_LEVEL_RUN,
        _ => SPEED_LEVEL_WALK,
    }
}

pub fn millis_per_tile(mode: u32) -> u32 {  // 每条路径点应该花的毫秒数。
    match mode {
        MOVE_MODE_RUN => RUN_MILLIS_PER_TILE,
        _ => WALK_MILLIS_PER_TILE,
    }
}

pub fn decode_move_mode(body: &[u8]) -> Option<u32> {  // 解析下行的 u32 mode。
    if body.len() < 4 {
        return None;
    }
    Some(u32::from_le_bytes([body[0], body[1], body[2], body[3]]))
}

pub fn is_valid_mode(mode: u32) -> bool {  // 只接受三个合法模式，其余当畸形包。
    matches!(mode, MOVE_MODE_RUN | MOVE_MODE_WALK | MOVE_MODE_SIT)
}

/// 客户端可切换到的下一个模式：跑 <-> 走，坐着时先站起来。
///
/// 这是服务端自己的策略（客户端只报告按键，不报告目标状态），
/// 所以放在这里而不是当作协议常量。
pub fn next_toggle_mode(current: u32) -> u32 {
    match current {
        MOVE_MODE_RUN => MOVE_MODE_WALK,
        MOVE_MODE_WALK => MOVE_MODE_RUN,
        // 坐着按切换 = 站起来走
        _ => MOVE_MODE_WALK,
    }
}

/// 速度值的线格式混淆：actual ^ (user_db_id & 0xFFFF)。
///
pub fn obfuscate_speed(actual_speed: u32, user_db_id: u32) -> u32 {  // 混淆是自反的，编码与解码同一个函数。
    actual_speed ^ (user_db_id & 0xFFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uplink_has_no_mode_and_downlink_has_four_extra_bytes() {
        assert_eq!(MOVE_MODE_UPLINK_LEN, 14);
        assert_eq!(MOVE_MODE_DOWNLINK_LEN, 18);
        assert_eq!(MOVE_MODE_DOWNLINK_LEN - MOVE_MODE_UPLINK_LEN, 4);
    }

    #[test]
    fn modes_are_run_walk_sit() {
        assert_eq!(MOVE_MODE_RUN, 0);
        assert_eq!(MOVE_MODE_WALK, 1);
        assert_eq!(MOVE_MODE_SIT, 2);
        assert!(is_valid_mode(MOVE_MODE_RUN));
        assert!(is_valid_mode(MOVE_MODE_WALK));
        assert!(is_valid_mode(MOVE_MODE_SIT));
        assert!(!is_valid_mode(3));
        assert!(!is_valid_mode(u32::MAX));
    }

    #[test]
    fn run_is_six_and_walk_or_sit_is_two() {
        assert_eq!(speed_level_for_mode(MOVE_MODE_RUN), 6);
        assert_eq!(speed_level_for_mode(MOVE_MODE_WALK), 2);
        assert_eq!(speed_level_for_mode(MOVE_MODE_SIT), 2);
        // 不是 50/100 那种百分比
        assert_ne!(speed_level_for_mode(MOVE_MODE_RUN), 50);
    }

    #[test]
    fn speed_level_is_clamped_to_zero_through_eight() {
        assert_eq!(clamp_speed_level(-5), 0);
        assert_eq!(clamp_speed_level(0), 0);
        assert_eq!(clamp_speed_level(8), 8);
        assert_eq!(clamp_speed_level(9), 8);
        assert_eq!(clamp_speed_level(i32::MAX), 8);
        // 我们自己产出的两个等级必须原样通过
        assert_eq!(clamp_speed_level(SPEED_LEVEL_RUN), SPEED_LEVEL_RUN);
        assert_eq!(clamp_speed_level(SPEED_LEVEL_WALK), SPEED_LEVEL_WALK);
    }

    #[test]
    fn run_is_exactly_twice_as_fast_as_walk() {
        assert_eq!(millis_per_tile(MOVE_MODE_RUN), 50);
        assert_eq!(millis_per_tile(MOVE_MODE_WALK), 100);
        assert_eq!(millis_per_tile(MOVE_MODE_SIT), 100);
        assert_eq!(millis_per_tile(MOVE_MODE_WALK), millis_per_tile(MOVE_MODE_RUN) * 2);
    }

    #[test]
    fn decode_move_mode_needs_four_bytes() {
        assert_eq!(decode_move_mode(&[2, 0, 0, 0]), Some(2));
        assert_eq!(decode_move_mode(&[2, 0, 0]), None);
    }

    #[test]
    fn toggle_cycles_run_and_walk_and_stands_up_from_sit() {
        assert_eq!(next_toggle_mode(MOVE_MODE_RUN), MOVE_MODE_WALK);
        assert_eq!(next_toggle_mode(MOVE_MODE_WALK), MOVE_MODE_RUN);
        assert_eq!(next_toggle_mode(MOVE_MODE_SIT), MOVE_MODE_WALK);
        // 两次切换回到原点
        assert_eq!(next_toggle_mode(next_toggle_mode(MOVE_MODE_RUN)), MOVE_MODE_RUN);
    }

    #[test]
    fn speed_obfuscation_is_self_inverse_and_uses_low_word() {
        let user_id = 0x1234_5678;
        let speed = 6u32;
        let wire = obfuscate_speed(speed, user_id);
        assert_eq!(wire, 6 ^ 0x5678);
        assert_eq!(obfuscate_speed(wire, user_id), speed);
        // 只吃低 16 位：高位不同不应影响结果
        assert_eq!(obfuscate_speed(speed, 0xAAAA_5678), wire);
    }
}
