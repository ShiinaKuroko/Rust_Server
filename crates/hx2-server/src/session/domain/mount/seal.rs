//! 封印骑灵：把坐骑退回成一颗灵珠，直接放进背包。
//!
//! 规则来自 docs/HX2/骑乘系统.md 第十章「封印系统」（用户 m39344 / m39373 定稿）：
//!
//! | 坐骑当前寿命 | 封印后寿命 | 产出 |
//! |---|---|---|
//! | 50 | 40 | 寿命 40 的灵珠 |
//! | 40 | 30 | 寿命 30 的灵珠 |
//! | 30 | 20 | 寿命 20 的灵珠 |
//! | 20 | 10 | 寿命 10 的灵珠 |
//! | 10 | 0 | **不产灵珠，坐骑直接消失** |
//!
//! 封印同时：亲密度清零、遗忘所有已领悟技能、寿命 -10。
//! 产出的灵珠保留等级和寿命（灵珠模板 ID 本身就编码了职业/等级/寿命三档，
//! 所以「保留」= 按新寿命档查一个新的模板 ID）。
//!
//! 为什么先 add_counted 再删记录：背包满的时候必须整笔退回，不能让坐骑没了、
//! 灵珠也没进去（用户 2026-11-27 明确讨厌物品凭空蒸发）。

use super::*;

use crate::session::domain::item::{
    current_map_id, goods_uid_high, send_slots_after_drag, CONTAINER_INVENTORY,
};
use crate::session::infra::store::{load_goods_book, persist_goods_book};

/// 每一次封印扣掉的寿命。
pub(crate) const SEAL_LIFESPAN_COST: u32 = 10;

/// 封印结果。调用方按它决定给玩家哪句提示。
pub(crate) enum SealOutcome {
    /// 封印成功，产出一颗寿命 `lifespan` 的灵珠并已进包。
    Sealed { lifespan: u32 },
    /// 寿命扣到 0，坐骑直接消失，不产灵珠。
    Died,
    /// 没有坐骑。
    NoMount,
    /// 老数据没有灵珠模板号，拒绝封印（避免白丢）。
    NoOrbTemplate,
    /// 背包放不下，整笔退回，坐骑没动。
    BagFull,
}

/// 把当前角色的坐骑封印回灵珠并放进背包。
pub(crate) fn seal_mount(
    state: &Arc<AppState>,
    peer: &str,
    actor_id: i32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<SealOutcome> {
    // ① 读坐骑记录。guard 只在这个块里活着，后面 persist_goods_book 自己会去 lock。
    let record = {
        let database = state
            .database
            .lock()
            .map_err(|_| io::Error::other("数据库锁被毒化"))?;
        hx2_db::mount::load(&database, actor_id)
            .map_err(|error| io::Error::other(format!("读坐骑失败: {error}")))?
    };
    let Some(record) = record else {
        return Ok(SealOutcome::NoMount);
    };

    if record.orb_template <= 0 {
        println!("[{peer}]   封印失败：坐骑记录没有灵珠模板号（orb_template=0）");
        return Ok(SealOutcome::NoOrbTemplate);
    }

    // ② 寿命先扣 10。扣到 0 就坐骑死亡，不产灵珠。
    let new_lifespan = record.lifespan.saturating_sub(SEAL_LIFESPAN_COST);
    if new_lifespan == 0 {
        {
            let database = state
                .database
                .lock()
                .map_err(|_| io::Error::other("数据库锁被毒化"))?;
            hx2_db::mount::remove(&database, actor_id)
                .map_err(|error| io::Error::other(format!("删坐骑失败: {error}")))?;
        }
        println!(
            "[{peer}]   封印骑灵：寿命 {} → 0，坐骑消失，不产灵珠",
            record.lifespan
        );
        return Ok(SealOutcome::Died);
    }

    // ③ 按「原珠类别 + 职业 + 等级 + 新寿命」查新灵珠模板。
    let Some(orb_template) = orb_template_for(
        record.occupation,
        record.ride_level,
        new_lifespan,
        record.orb_template,
    ) else {
        println!(
            "[{peer}]   封印失败：寿命 {} 不在 50/40/30/20/10 五档里，查不到灵珠模板",
            new_lifespan
        );
        return Ok(SealOutcome::NoOrbTemplate);
    };

    // ④ 先往背包里放。放不下就整笔退回，坐骑记录保持不动。
    let sealed_skills_tag = skill::encode_sealed_skills(&record);
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id);
    match book.add_counted(CONTAINER_INVENTORY, orb_template as i32, 1, &state.config.goods) {
        Ok((placed, 0)) => {
            if sealed_skills_tag != 0 {
                if let Some((place, _uid)) = placed.first() {
                    if let Some(item) = book
                        .container_mut(CONTAINER_INVENTORY)
                        .and_then(|container| container.get_mut(*place))
                    {
                        item.stored_time = sealed_skills_tag;
                    }
                }
            }
            {
                let database = state
                    .database
                    .lock()
                    .map_err(|_| io::Error::other("数据库锁被毒化"))?;
                hx2_db::mount::remove(&database, actor_id)
                    .map_err(|error| io::Error::other(format!("删坐骑失败: {error}")))?;
            }
            persist_goods_book(&state.database, actor_id, &book);
            // 落库后重载：add 分出来的是临时 uid，客户端要的是稳定 uid。
            let book = load_goods_book(&state.database, &state.config.goods, actor_id);
            let uid_high = goods_uid_high(current_map_id(state, actor_id));
            for (place, _uid) in &placed {
                send_slots_after_drag(
                    &state.config,
                    peer,
                    &book,
                    uid_high,
                    CONTAINER_INVENTORY,
                    &[*place],
                    writer,
                )?;
            }
            println!(
                "[{peer}]   封印骑灵：职业={} 骑灵等级={} 寿命 {} → {} 灵珠={orb_template} 进包落位={placed:?}",
                record.occupation, record.ride_level, record.lifespan, new_lifespan
            );
            Ok(SealOutcome::Sealed {
                lifespan: new_lifespan,
            })
        }
        Ok((_placed, left)) => {
            println!("[{peer}]   封印失败：背包放不下，还差 {left} 格");
            Ok(SealOutcome::BagFull)
        }
        Err(error) => {
            println!("[{peer}]   封印失败：背包拒绝物品 {orb_template}（{error:?}）");
            Ok(SealOutcome::BagFull)
        }
    }
}
