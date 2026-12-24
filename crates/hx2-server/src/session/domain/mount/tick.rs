//! 骑乘时长结算。
//!
//! 两个属性用**两种不同的计时口径**（用户 2026-12-13 明确区分）：
//!
//! | 属性 | 口径 | 下马时 |
//! |---|---|---|
//! | 饥饿度 | 只算**本次骑乘**：上马起算，每满 5 分钟 +1 | 计时作废（没凑满的零头丢掉） |
//! | 亲密度 | **跨上下马累计**：所有骑乘时长加起来，每满 5 分钟 +2 | 零头写回 `actor_mounts.riding_ms` |
//!
//! 所以 `RidingState` 里有两套游标：
//! - `hunger_units` 是「本次骑乘已经发过几格」，下马随状态一起丢；
//! - `intimacy_ms` 是「离下一格还差多少毫秒」，下马时落库，下次接着攒。

use std::io;
use std::sync::Arc;

use crate::session::world_state::WorldState;
use crate::session::AppState;

use super::skill::{settle_learning, Dice};
use super::{
    RidingState, MOUNT_HUNGER_HALF, MOUNT_HUNGER_MAX, MOUNT_HUNGER_REFUSE_SUMMON,
    MOUNT_RIDING_HUNGER_GAIN, MOUNT_RIDING_INTIMACY_GAIN, MOUNT_RIDING_SETTLE_MS,
};

/// 这段时间里能凑满几个结算周期。
///
/// 抽成纯函数是为了能单测边界：正好 5 分钟算 1 格，差 1 毫秒不能算 ——
/// 否则 tick 每拍（64ms）都会多算一格，饥饿度会瞬间涨满。
pub(crate) fn settle_units(elapsed_ms: u64) -> u64 {
    elapsed_ms / MOUNT_RIDING_SETTLE_MS
}

/// 一次要写进库的增量。
struct Settlement {
    uid: i64,
    actor_id: i32,
    /// 本次骑乘应到达的格数（结算成功后写回 `hunger_units`）。
    reached_units: u64,
    /// 本次新增的饥饿格数（0 = 没到整格）。
    hunger_units: u64,
    /// 本次新增的亲密度格数（含跨骑乘补上的零头）。
    intimacy_units: u64,
    /// 结算后的亲密度零头。
    intimacy_ms: u32,
    /// 结算后 `processed_ms` 应推进到的值。
    processed_ms: u64,
}

/// 世界 tick 的骑乘结算入口。
pub(crate) fn tick_riding(state: &Arc<AppState>, world_state: &mut WorldState, now_ms: u64) {
    if world_state.mount.riding.is_empty() {
        return;
    }
    // 刚上骑的先用本拍时钟认领起点，这一拍不结算。
    let mut fresh: Vec<i64> = Vec::new();
    let mut plans: Vec<Settlement> = Vec::new();
    for (uid, riding) in world_state.mount.riding.iter() {
        match plan_for(*uid, riding, now_ms) {
            Some(plan) => plans.push(plan),
            None => fresh.push(*uid),
        }
    }
    for uid in fresh {
        if let Some(riding) = world_state.mount.riding.get_mut(&uid) {
            riding.started_ms = Some(now_ms);
        }
    }

    for plan in plans {
        // 没有整格入账：只把游标往前推（纯内存），不碰数据库。
        if plan.hunger_units == 0 && plan.intimacy_units == 0 {
            if let Some(riding) = world_state.mount.riding.get_mut(&plan.uid) {
                riding.processed_ms = plan.processed_ms;
                riding.intimacy_ms = plan.intimacy_ms;
            }
            continue;
        }
        match settle_one(
            state,
            world_state,
            plan.actor_id,
            plan.hunger_units,
            plan.intimacy_units,
            plan.intimacy_ms,
            now_ms,
        ) {
            Ok(()) => {
                if let Some(riding) = world_state.mount.riding.get_mut(&plan.uid) {
                    riding.hunger_units = plan.reached_units;
                    riding.processed_ms = plan.processed_ms;
                    riding.intimacy_ms = plan.intimacy_ms;
                }
            }
            // 写库失败就不推进游标：下一拍会带着更大的 elapsed 重算同一笔账。
            Err(error) => println!("[骑乘] 时长结算失败 actor={}: {error}", plan.actor_id),
        }
    }
}

/// 单拍增量（纯函数，两种口径都只在这里算，便于单测）。
///
/// - 饥饿度：`elapsed / 周期` 拿到本次骑乘的整格数，减掉已发过的 `hunger_units`；
/// - 亲密度：`零头 + 本拍新增时长` 折成整格，余数继续当零头。
fn plan_for(uid: i64, riding: &RidingState, now_ms: u64) -> Option<Settlement> {
    let started = riding.started_ms?;
    let elapsed = now_ms.saturating_sub(started);

    let reached_units = settle_units(elapsed);
    let hunger_units = reached_units.saturating_sub(riding.hunger_units);

    let delta = elapsed.saturating_sub(riding.processed_ms);
    let total = u64::from(riding.intimacy_ms).saturating_add(delta);
    let intimacy_units = settle_units(total);
    let intimacy_ms = (total % MOUNT_RIDING_SETTLE_MS) as u32;

    Some(Settlement {
        uid,
        actor_id: riding.actor_id,
        reached_units,
        hunger_units,
        intimacy_units,
        intimacy_ms,
        processed_ms: elapsed,
    })
}

/// 按增量读改写坐骑表；跨过提醒线时推一条系统消息。
fn settle_one(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    actor_id: i32,
    hunger_units: u64,
    intimacy_units: u64,
    intimacy_ms: u32,
    now_ms: u64,
) -> io::Result<()> {
    let hunger_gain = u32::try_from(hunger_units)
        .unwrap_or(u32::MAX)
        .saturating_mul(MOUNT_RIDING_HUNGER_GAIN);
    let intimacy_gain = u32::try_from(intimacy_units)
        .unwrap_or(u32::MAX)
        .saturating_mul(MOUNT_RIDING_INTIMACY_GAIN);
    let (record, hunger_before, learned, ride_skill_after) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let Some(mut record) = hx2_db::mount::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?
        else {
            // 骑乘中坐骑被删（例如走了别的封印路径）：这里什么都不做，
            // 交给下骑去收拾内存态与客户端表现。
            return Ok(());
        };
        let hunger_before = record.hunger;
        record.hunger = record
            .hunger
            .saturating_add(hunger_gain)
            .min(MOUNT_HUNGER_MAX);
        record.intimacy = record.intimacy.saturating_add(intimacy_gain);
        // 零头跟着一起落库：进程崩了也只丢最后一拍，不会丢整段骑乘。
        record.riding_ms = intimacy_ms;
        // 亲密度跨过 1000/2000/4000/8000/16000/32000 就掷一次鉴定（33.33%）。
        // 和这一笔一起落库：掷中与否都要记档位，否则下一拍会重复掷。
        let mut dice = Dice::seeded(now_ms, actor_id, record.intimacy);
        let learned = settle_learning(&mut record, &mut dice);
        hx2_db::mount::save(&database, actor_id, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
        // 骑术经验与亲密度同口径累计（每满 5 分钟 +2），跟人物走、换坐骑不掉。
        let ride_skill_before = hx2_db::mount::load_ride_skill_exp(&database, actor_id).unwrap_or(0);
        let ride_skill_after = ride_skill_before.saturating_add(intimacy_gain);
        if intimacy_gain > 0 {
            hx2_db::mount::save_ride_skill_exp(&database, actor_id, ride_skill_after)
                .map_err(|error| io::Error::other(format!("写骑术经验失败: {error}")))?;
        }
        (record, hunger_before, learned, ride_skill_after)
    };

    // 提醒只在跨线那一拍出现：饥饿度 5 分钟才涨 1 点，逐点播报就是刷屏。
    let Some(writer) = state.registry.sender_of(actor_id as i64) else {
        return Ok(());
    };
    let crossed_refuse =
        hunger_before < MOUNT_HUNGER_REFUSE_SUMMON && record.hunger >= MOUNT_HUNGER_REFUSE_SUMMON;
    let crossed_half = hunger_before < MOUNT_HUNGER_HALF && record.hunger >= MOUNT_HUNGER_HALF;
    if record.hunger >= MOUNT_HUNGER_MAX {
        crate::session::domain::notice::push_system_message(
            &writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!("坐骑已极度饥饿（{MOUNT_HUNGER_MAX}/{MOUNT_HUNGER_MAX}），强制解除骑乘"),
        )?;
        if let Err(error) = super::ride_down(
            state,
            world_state,
            "[骑乘]",
            hx2_world::ThingId(i64::from(actor_id)),
            actor_id as u32,
            &writer,
        ) {
            println!("[骑乘] actor={actor_id} 饥饿满强制下骑失败: {error}");
        }
    } else if crossed_refuse {
        crate::session::domain::notice::push_system_message(
            &writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵饥饿度 {}/{MOUNT_HUNGER_MAX}，达到 {} 后无法召唤，需先喂食",
                record.hunger, MOUNT_HUNGER_REFUSE_SUMMON
            ),
        )?;
    } else if crossed_half {
        crate::session::domain::notice::push_system_message(
            &writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!(
                "骑灵饥饿度 {}/{MOUNT_HUNGER_MAX}，达到 {} 后无法召唤",
                record.hunger, MOUNT_HUNGER_REFUSE_SUMMON
            ),
        )?;
    }
    for name in &learned {
        println!("[骑乘] actor={actor_id} 领悟技能：{name}");
        crate::session::domain::notice::push_system_message(
            &writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            &format!("骑灵领悟了新技能：{name}"),
        )?;
    }
    let speed_level = super::effective_ride_speed_status_level(&record, ride_skill_after);
    super::refresh_ride_speed_if_riding(world_state, actor_id, speed_level, &writer)?;
    println!(
        "[骑乘] actor={actor_id} 结算：饥饿度 {hunger_before} → {}（+{hunger_gain}），亲密度 {}（+{intimacy_gain}），骑术经验 {ride_skill_after}，零头 {intimacy_ms}ms",
        record.hunger, record.intimacy
    );
    Ok(())
}

/// 下马时把本次骑乘的亲密度零头写回库（跨上下马累计的那一半）。
///
/// 饥饿度不写：它只算单次骑乘，下马即作废。
pub(crate) fn persist_intimacy_remainder(
    state: &Arc<AppState>,
    actor_id: i32,
    intimacy_ms: u32,
) -> io::Result<()> {
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;
    let Some(mut record) = hx2_db::mount::load(&database, actor_id)
        .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?
    else {
        return Ok(());
    };
    if record.riding_ms == intimacy_ms {
        return Ok(());
    }
    record.riding_ms = intimacy_ms;
    hx2_db::mount::save(&database, actor_id, &record)
        .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_units_requires_full_period() {
        assert_eq!(settle_units(0), 0);
        assert_eq!(settle_units(MOUNT_RIDING_SETTLE_MS - 1), 0);
        assert_eq!(settle_units(MOUNT_RIDING_SETTLE_MS), 1);
        assert_eq!(settle_units(MOUNT_RIDING_SETTLE_MS * 2 - 1), 1);
        assert_eq!(settle_units(MOUNT_RIDING_SETTLE_MS * 2), 2);
        assert_eq!(settle_units(MOUNT_RIDING_SETTLE_MS * 3 + 1234), 3);
    }

    fn riding(started_ms: u64, hunger_units: u64, intimacy_ms: u32) -> RidingState {
        RidingState {
            ride_id: 1,
            appearance_group: 1,
            actor_id: 1,
            started_ms: Some(started_ms),
            processed_ms: 0,
            hunger_units,
            intimacy_ms,
        }
    }

    #[test]
    fn plan_counts_hunger_per_ride_and_intimacy_across_rides() {
        let minute = 60 * 1000;

        // 第一次骑 4 分钟：饥饿一格都没有，4 分钟全进亲密度零头。
        let first = plan_for(1, &riding(1_000, 0, 0), 1_000 + 4 * minute).unwrap();
        assert_eq!(first.hunger_units, 0, "不满 5 分钟不加饥饿度");
        assert_eq!(first.intimacy_ms, 4 * minute as u32, "4 分钟存成零头");

        // 下马：饥饿度那套游标丢了，亲密度零头写回库。
        // 再上马（新起点）只骑 1 分钟：零头 4 分钟 + 1 分钟 = 满一格。
        let second = plan_for(1, &riding(9_000_000, 0, 4 * minute as u32), 9_000_000 + minute)
            .unwrap();
        assert_eq!(second.hunger_units, 0, "新一次骑乘的饥饿度从零起算");
        assert_eq!(second.intimacy_units, 1, "亲密度接着上次的零头攒满一格");
        assert_eq!(second.intimacy_ms, 0, "满格后余数归零");
    }

    #[test]
    fn plan_does_not_double_count_same_elapsed() {
        let minute = 60 * 1000;
        // 第十一分钟时只该补 1 格（第一格在第 5 分钟已经发过）。
        let plan = plan_for(1, &riding(0, 1, 0), 11 * minute).unwrap();
        assert_eq!(plan.reached_units, 2);
        assert_eq!(plan.hunger_units, 1, "只补差额，不重发第一格");
    }

    #[test]
    fn gains_scale_with_units() {
        assert_eq!(MOUNT_RIDING_HUNGER_GAIN * 3, 3);
        assert_eq!(MOUNT_RIDING_INTIMACY_GAIN * 3, 6);
    }
}
