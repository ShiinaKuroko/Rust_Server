//! 状态冲突与刷新策略（纯判定逻辑，不碰 IO）。

use hx2_actor::status::{ActiveStatus, LOW_TIME_WARN_MS};

/// 回复药同组刷新阈值（5 秒，不分等级）。
const RESTORE_REFRESH_MS: i32 = 5_000;

/// 血蓝回复状态组：800 生命持续 / 801 生命瞬间 / 802 法术持续 / 803 法术瞬间。
pub(crate) fn is_restore_group(group_id: i32) -> bool {
    (800..=803).contains(&group_id)
}

/// 同组已有更高档 BUFF 时返回该旧状态；回复组（800~803）不受等级限制。
pub(crate) fn higher_level_conflict<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<&'a (i32, i32, String, i32)> {
    incoming.iter().find_map(|status| {
        if is_restore_group(status.group_id) {
            return None;
        }
        existing.iter().find(|(group_id, level, _, _)| {
            *group_id == status.group_id && status.level < *level
        })
    })
}

/// 血蓝回复药同组任意等级剩余超过 5 秒时拦下。
pub(crate) fn restore_refresh_blocked<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<(&'a str, i32)> {
    incoming.iter().find_map(|status| {
        if !is_restore_group(status.group_id) {
            return None;
        }
        existing
            .iter()
            .find(|(group_id, _, _, remaining)| {
                *group_id == status.group_id && *remaining > RESTORE_REFRESH_MS
            })
            .map(|(_, _, name, remaining)| (name.as_str(), *remaining))
    })
}

/// 同组同档剩余超过 5 分钟时拦下，避免重复消耗药水。
pub(crate) fn same_level_refresh_blocked<'a>(
    existing: &'a [(i32, i32, String, i32)],
    incoming: &[ActiveStatus],
) -> Option<(&'a str, i32)> {
    incoming.iter().find_map(|status| {
        existing
            .iter()
            .find(|(group_id, level, _, remaining)| {
                *group_id == status.group_id
                    && *level == status.level
                    && *remaining > LOW_TIME_WARN_MS as i32
            })
            .map(|(_, _, name, remaining)| (name.as_str(), *remaining))
    })
}

/// 毫秒转分钟（向上取整）。
pub(crate) fn minutes_ceil(ms: i32) -> i32 {
    (ms.max(0) + 59_999) / 60_000
}

/// 回复药在目标血/蓝已满时的拒绝提示，返回 `None` 表示允许使用。
pub(crate) fn restore_block_reason(
    wants_hp: bool,
    wants_mp: bool,
    hp: i32,
    hp_max: i32,
    mp: i32,
    mp_max: i32,
) -> Option<&'static str> {
    if !wants_hp && !wants_mp {
        return None;
    }
    let hp_full = !wants_hp || hp >= hp_max;
    let mp_full = !wants_mp || mp >= mp_max;
    if !(hp_full && mp_full) {
        return None;
    }
    Some(if wants_hp && !wants_mp {
        "生命值已满，无需使用"
    } else if wants_mp && !wants_hp {
        "法力值已满，无需使用"
    } else {
        "生命与法力都已满，无需使用"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_status() -> ActiveStatus {
        ActiveStatus {
            status_id: 800_001,
            group_id: 800,
            level: 1,
            name: "生命持续回复".to_string(),
            expires_at_ms: 10_000,
            next_pulse_ms: 1_000,
            hp_per_pulse: 40,
            mp_per_pulse: 0,
            pulse_interval_ms: hx2_actor::status::PULSE_INTERVAL_MS,
            bonuses: hx2_actor::StatusBonuses::default(),
            sent_to_client: true,
            mana_shield_pct: 0,
            is_shape_toggle: false,
            invincible: false,
            invisible: false,
            blocks_attack: false,
            end_start: None,
            total_duration_ms: 10_000,
            low_time_warned: true,
        }
    }

    #[test]
    fn restore_potion_is_refused_only_when_the_matching_bar_is_full() {
        assert_eq!(
            restore_block_reason(true, false, 100, 100, 0, 50),
            Some("生命值已满，无需使用")
        );
        assert_eq!(restore_block_reason(true, false, 99, 100, 0, 50), None);
        assert_eq!(
            restore_block_reason(false, true, 0, 100, 50, 50),
            Some("法力值已满，无需使用")
        );
        assert_eq!(restore_block_reason(false, true, 0, 100, 49, 50), None);
        assert_eq!(
            restore_block_reason(true, true, 100, 100, 50, 50),
            Some("生命与法力都已满，无需使用")
        );
        assert_eq!(restore_block_reason(true, true, 100, 100, 49, 50), None);
        assert_eq!(restore_block_reason(true, true, 99, 100, 50, 50), None);
        assert_eq!(restore_block_reason(false, false, 100, 100, 50, 50), None);
    }

    #[test]
    fn higher_level_buff_blocks_the_lower_one() {
        let mut low = sample_status();
        low.group_id = 807;
        low.level = 3;
        let existing = vec![(807, 4, "法术防御增加".to_string(), 1_800_000)];

        assert!(higher_level_conflict(&existing, &[low.clone()]).is_some());
        low.level = 4;
        assert!(higher_level_conflict(&existing, &[low.clone()]).is_none());
        low.level = 5;
        assert!(higher_level_conflict(&existing, &[low]).is_none());

        assert!(higher_level_conflict(&existing, &[sample_status()]).is_none());
        let two = vec![
            (807, 4, "法防".to_string(), 1_800_000),
            (807, 2, "法防".to_string(), 1_800_000),
        ];
        let mut level5 = sample_status();
        level5.group_id = 807;
        level5.level = 5;
        assert!(higher_level_conflict(&two, &[level5]).is_none());
    }

    #[test]
    fn same_level_refresh_is_blocked_while_more_than_five_minutes_left() {
        let mut incoming = sample_status();
        incoming.group_id = 807;
        incoming.level = 4;
        incoming.name = "法术防御增加".to_string();

        let six_minutes = vec![(807, 4, "法术防御增加".to_string(), 360_000)];
        let blocked =
            same_level_refresh_blocked(&six_minutes, &[incoming.clone()]).expect("还剩 6 分钟要拦");
        assert_eq!(blocked.0, "法术防御增加");
        assert_eq!(blocked.1, 360_000);

        let four_minutes = vec![(807, 4, "法术防御增加".to_string(), 240_000)];
        assert!(same_level_refresh_blocked(&four_minutes, &[incoming.clone()]).is_none());

        let other_level = vec![(807, 5, "法术防御增加".to_string(), 1_800_000)];
        assert!(same_level_refresh_blocked(&other_level, &[incoming]).is_none());
    }

    #[test]
    fn restore_potion_has_five_second_window_and_ignores_level() {
        let mut incoming = sample_status();
        incoming.group_id = 800;
        incoming.level = 3;
        incoming.name = "生命持续回复".to_string();

        let six = vec![(800, 3, "生命持续回复".to_string(), 6_000)];
        let blocked = restore_refresh_blocked(&six, &[incoming.clone()]).expect("剩 6 秒要拦");
        assert_eq!(blocked.0, "生命持续回复");
        assert_eq!(blocked.1, 6_000);
        let four = vec![(800, 3, "生命持续回复".to_string(), 4_000)];
        assert!(restore_refresh_blocked(&four, &[incoming.clone()]).is_none());

        let higher = vec![(800, 5, "生命持续回复".to_string(), 9_000)];
        assert!(restore_refresh_blocked(&higher, &[incoming.clone()]).is_some());
        assert!(higher_level_conflict(&higher, &[incoming.clone()]).is_none());

        let buff = vec![(807, 4, "法术防御增加".to_string(), 6_000)];
        let mut buff_incoming = incoming;
        buff_incoming.group_id = 807;
        buff_incoming.level = 4;
        assert!(restore_refresh_blocked(&buff, &[buff_incoming]).is_none());
    }

    #[test]
    fn minutes_ceil_rounds_up() {
        assert_eq!(minutes_ceil(1_800_000), 30);
        assert_eq!(minutes_ceil(300_000), 5);
        assert_eq!(minutes_ceil(299_999), 5);
        assert_eq!(minutes_ceil(240_000), 4);
        assert_eq!(minutes_ceil(1), 1);
        assert_eq!(minutes_ceil(0), 0);
    }

    #[test]
    fn remaining_time_counts_down() {
        let status = sample_status();
        assert_eq!(status.remaining_ms(0), 10_000);
        assert_eq!(status.remaining_ms(4_000), 6_000);
        assert_eq!(status.remaining_ms(20_000), 0);
    }
}
