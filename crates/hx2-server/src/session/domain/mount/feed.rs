//! 坐骑喂养与养成道具（大豆 / 晖明丹 / 丹顶红 / 桂花糕 / 乾坤混元丹 / 太极五龙丹）。

use std::io;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::session::domain::mount::{
    effective_ride_speed_status_level, mount_exp_required, panel, refresh_ride_speed_if_riding,
    ride_skill_level_of, ride_skill_next_threshold, ride_speed_percent, skill, MOUNT_HUNGER_MAX,
    MOUNT_MAX_RIDE_LEVEL,
};
use crate::session::world_state::WorldState;
use crate::session::AppState;

/// 大豆：降 1 点饥饿度。
pub const MOUNT_FEED_SOYBEAN: i32 = 24002;

/// 晖明丹：清零饥饿度。
pub const MOUNT_FEED_HUIMING: i32 = 24003;

/// 丹顶红：亲密度回落至上一档上界。
pub const MOUNT_FEED_DAN_DING_HONG: i32 = 50018;

/// 桂花糕：骑灵亲密度 +200 并触发跨档领悟。
pub const MOUNT_FEED_GUI_HUA_GAO: i32 = 50017;
pub const MOUNT_GUI_HUA_GAO_INTIMACY: u32 = 200;

/// 乾坤混元丹：骑灵经验 +100。
pub const MOUNT_FEED_QIAN_KUN_DAN: i32 = 50011;
pub const MOUNT_QIAN_KUN_DAN_EXP: u32 = 100;

/// 太极五龙丹：人物骑术经验 +100。
pub const MOUNT_FEED_TAI_JI_DAN: i32 = 50012;
pub const MOUNT_TAI_JI_DAN_EXP: u32 = 100;

/// 判断模板 ID 是否为坐骑喂养/养成道具（Warrant.cse 无 reactid，按模板 ID 识别）。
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

/// 检查使用一颗桂花糕是否会跨过至少一个尚未领悟的技能门槛。
pub(crate) fn guihuagao_pending_unlearned_skill(
    record: &hx2_db::mount::MountRecord,
) -> Option<(u32, &'static str)> {
    let before = record.intimacy;
    let after = before.saturating_add(MOUNT_GUI_HUA_GAO_INTIMACY);
    for (index, &threshold) in skill::INTIMACY_TIERS.iter().enumerate() {
        if threshold > before && threshold <= after {
            let name = skill::MOUNT_SKILLS[index].name;
            if !skill::has_skill(record, name) {
                return Some((threshold, name));
            }
        }
    }
    None
}

fn apply_guihuagao_effect(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: u32,
    mut record: hx2_db::mount::MountRecord,
    ride_skill_exp: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let before = record.intimacy;
    record.intimacy = record.intimacy.saturating_add(MOUNT_GUI_HUA_GAO_INTIMACY);
    let now_ms = crate::session::domain::actor::runtime::now_ms();
    let mut dice = skill::Dice::seeded(now_ms, actor_id as i32, record.intimacy);
    let learned = skill::settle_learning(&mut record, &mut dice);
    {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount::save(&database, actor_id as i32, &record)
            .map_err(|error| io::Error::other(format!("写坐骑失败: {error}")))?;
    }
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
    Ok(())
}

/// 玩家在桂花糕领悟节点确认窗点击「确认使用」后扣道具并结算。
pub(crate) fn confirm_use_guihuagao(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let (record, ride_skill_exp) = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        let mount = hx2_db::mount::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?;
        let rse = hx2_db::mount::load_ride_skill_exp(&database, actor_id).unwrap_or(0);
        (mount, rse)
    };
    let Some(record) = record else {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "当前没有骑乘灵兽",
        )?;
        return Ok(());
    };
    let mut book =
        crate::session::infra::store::load_goods_book(&state.database, &state.config.goods, actor_id);
    let bag_place = book
        .container(crate::session::domain::item::CONTAINER_INVENTORY)
        .and_then(|c| {
            c.iter()
                .find(|(_, item)| item.goods_id == MOUNT_FEED_GUI_HUA_GAO && item.number > 0)
                .map(|(slot, _)| slot)
        });
    let Some(place) = bag_place else {
        crate::session::domain::notice::push_system_message(
            writer,
            actor_id,
            crate::session::domain::notice::NOTICE_TYPE_FLOAT,
            "背包里没有桂花糕",
        )?;
        return Ok(());
    };
    let remaining = book
        .container(crate::session::domain::item::CONTAINER_INVENTORY)
        .and_then(|c| c.get(place))
        .map(|g| g.number - 1)
        .unwrap_or(0);
    if remaining > 0 {
        if let Some(item) = book
            .container_mut(crate::session::domain::item::CONTAINER_INVENTORY)
            .and_then(|c| c.get_mut(place))
        {
            item.set_number(remaining);
        }
    } else {
        book.take(crate::session::domain::item::CONTAINER_INVENTORY, place);
    }
    crate::session::infra::store::persist_goods_book(&state.database, actor_id, &book);
    let refreshed =
        crate::session::infra::store::load_goods_book(&state.database, &state.config.goods, actor_id);
    let uid_high = crate::session::domain::item::goods_uid_high(
        crate::session::domain::item::current_map_id(state, actor_id),
    );
    crate::session::domain::item::send_slots_after_drag(
        &state.config,
        peer,
        &refreshed,
        uid_high,
        crate::session::domain::item::CONTAINER_INVENTORY,
        &[place],
        writer,
    )?;
    apply_guihuagao_effect(
        state,
        world_state,
        peer,
        actor_id as u32,
        record,
        ride_skill_exp,
        writer,
    )
}

/// 结算坐骑喂养/养成道具使用；返回 `true` 表示生效并需扣减数量。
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
    let ride_skill_exp =
        hx2_db::mount::load_ride_skill_exp(&database, actor_id as i32).unwrap_or(0);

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

    if goods_id == MOUNT_FEED_GUI_HUA_GAO {
        if let Some((threshold, skill_name)) = guihuagao_pending_unlearned_skill(&record) {
            let intimacy = record.intimacy;
            let after_intimacy = intimacy.saturating_add(MOUNT_GUI_HUA_GAO_INTIMACY);
            drop(database);
            let html = panel::build_guihuagao_confirm_html(
                state,
                intimacy,
                after_intimacy,
                threshold,
                skill_name,
            );
            crate::session::domain::notice::send_interact_html(
                peer,
                "使用桂花糕",
                &html,
                writer,
            )?;
            println!(
                "[{peer}]   桂花糕即将跨过技能门槛 {threshold}（{skill_name}），弹出确认窗"
            );
            return Ok(false);
        }
        drop(database);
        apply_guihuagao_effect(
            state,
            world_state,
            peer,
            actor_id,
            record,
            ride_skill_exp,
            writer,
        )?;
        return Ok(true);
    }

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
        let progress = match ride_skill_next_threshold(after_exp) {
            Some(next) => format!("{after_exp}/{next}"),
            None => format!("已满级 {after_exp}"),
        };
        if after_level > before_level {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!(
                    "骑术提升至 {} 级（{progress}），当前骑乘速度 {}%",
                    after_level,
                    ride_speed_percent(speed_level)
                ),
            )?;
        } else {
            crate::session::domain::notice::push_system_message(
                writer,
                actor_id as i32,
                crate::session::domain::notice::NOTICE_TYPE_FLOAT,
                &format!("骑术经验 +{MOUNT_TAI_JI_DAN_EXP}（{progress}）"),
            )?;
        }
        println!(
            "[{peer}]   太极五龙丹：骑术经验 {before_exp} → {after_exp}（{before_level} → {after_level}级），生效移速={}%",
            ride_speed_percent(speed_level)
        );
        return Ok(true);
    }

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

    let hunger_text = if record.hunger == 0 {
        format!("坐骑已饱腹（0/{MOUNT_HUNGER_MAX}）")
    } else {
        format!("当前坐骑饥饿度 {}/{MOUNT_HUNGER_MAX}", record.hunger)
    };
    crate::session::domain::notice::push_system_message(
        writer,
        actor_id as i32,
        crate::session::domain::notice::NOTICE_TYPE_FLOAT,
        &hunger_text,
    )?;
    println!(
        "[{peer}]   喂食：道具 {goods_id} 饥饿度 {before} → {}",
        record.hunger
    );
    Ok(true)
}
