//! 耐久结算流程：把「打了几下 / 挨了几下」攒在内存里，存盘节拍统一结算。
//!
//! 为什么不在每次攻击时立刻结算：
//! - 攻击是 3 次/秒量级，每击都做 `load_goods_book` + `replace_all` 两趟 SQL，
//!   6 个客户端就能把 SQLite 压满；
//! - 耐久本身每击 -1，磨损是纯减法、可交换，攒到存盘再算结果完全等价。
//!
//! 所以这里只做两件事：**记数**（一次内存自增）和 **结算**（存盘节拍里批量做）。

use crate::session::domain::item::{CONTAINER_EQUIPMENT};
use crate::session::infra::store::{load_goods_book, persist_goods_book};
use std::sync::Arc;

use hx2_world::{wear_on_attack, wear_on_damage, wear_on_death, Container, SlotWear};

use crate::session::{AppState, WorldState};

/// 一次存盘间隔里攒下的耐久事件。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WearCounter {
    /// 这段时间里攻击了多少下。
    pub attacks: u32,
    /// 这段时间里挨了多少下。
    pub damages: u32,
    /// 这段时间里被怪打死了几次。
    pub deaths: u32,
    /// 死亡磨损要用的等级（只有死亡时才用得上）。
    pub level: u32,
}

impl WearCounter {
    /// 没有任何待结算的事件。
    pub fn is_empty(&self) -> bool {
        self.attacks == 0 && self.damages == 0 && self.deaths == 0
    }
}

/// 单次结算最多处理多少轮，防止异常客户端把服务端拖死。
///
/// 2000 轮 × 8 件 = 16000 次减 1，正常玩家一个存盘周期打不了这么多。
const MAX_WEAR_ROUNDS: u32 = 2_000;

/// 记一次攻击。攻击磨损不区分等级，所以不带 level。
pub fn note_attack(world_state: &mut WorldState, actor_id: i64) {
    let counter = world_state.items.wear_counters.entry(actor_id).or_default();
    counter.attacks = counter.attacks.saturating_add(1);
}

/// 记一次受伤。玩家现在的战斗还没有怪物还手，先留好入口。
#[allow(dead_code)]
pub fn note_damage(world_state: &mut WorldState, actor_id: i64) {
    let counter = world_state.items.wear_counters.entry(actor_id).or_default();
    counter.damages = counter.damages.saturating_add(1);
}

/// 记一次死亡磨损（只有被怪打死才掉，原厂 `CreatureActionBase.cpp:212`）。
#[allow(dead_code)]
pub fn note_death(world_state: &mut WorldState, actor_id: i64, level: u32) {
    let counter = world_state.items.wear_counters.entry(actor_id).or_default();
    counter.deaths = counter.deaths.saturating_add(1);
    counter.level = level;
}

/// 结算所有攒下的耐久事件：磨损、落盘、下发档次变化。
pub fn settle_endure(state: &Arc<AppState>, world_state: &mut WorldState) {
    if world_state.items.wear_counters.is_empty() {
        return;
    }
    let pending: Vec<(i64, WearCounter)> = world_state.items.wear_counters.drain().collect();
    for (actor_id, counter) in pending {
        settle_one(state, actor_id, counter);
    }
}

fn settle_one(state: &Arc<AppState>, actor_id: i64, counter: WearCounter) {
    if counter.is_empty() {
        return;
    }
    let mut book = load_goods_book(&state.database, &state.config.goods, actor_id as i32);
    let Some(container) = book.container_mut(CONTAINER_EQUIPMENT) else {
        return;
    };
    let events = wear_all(container, counter);
    if events.is_empty() {
        return;
    }
    persist_goods_book(&state.database, actor_id as i32, &book);
    notify(state, actor_id, &events);
}

/// 按计数把磨损跑完，返回全部事件。
fn wear_all(container: &mut Container, counter: WearCounter) -> Vec<SlotWear> {
    debug_assert_eq!(
        container.kind,
        hx2_world::CONTAINER_KIND_EQUIP,
        "耐久只对装备容器有意义"
    );
    let mut events = Vec::new();
    for round in 0..counter.attacks.min(MAX_WEAR_ROUNDS) {
        events.extend(wear_on_attack(container, round));
    }
    for round in 0..counter.damages.min(MAX_WEAR_ROUNDS) {
        events.extend(wear_on_damage(container, round));
    }
    for _ in 0..counter.deaths.min(MAX_WEAR_ROUNDS) {
        events.extend(wear_on_death(container, counter.level));
    }
    events
}

/// 把降档事件按格子合并成「该格最终档次」，再逐格下发。
fn notify(state: &Arc<AppState>, actor_id: i64, events: &[SlotWear]) {
    let mut latest: Vec<(u8, u16)> = Vec::new();
    for event in events {
        if !event.rank_change.should_notify() {
            continue;
        }
        match latest.iter_mut().find(|(slot, _)| *slot == event.slot) {
            Some(entry) => entry.1 = event.rank_change.after,
            None => latest.push((event.slot, event.rank_change.after)),
        }
    }
    for (slot, rank) in latest {
        let body = hx2_proto::equipment::encode_endure_change(slot, rank);
        let mut packet =
            vec![0u8; hx2_proto::wire::THING_ACTION_HEAD_LEN + body.len()];
        let Ok(len) = hx2_proto::wire::encode_thing_action(
            actor_id,
            hx2_proto::equipment::ACTION_ENDURE,
            &body,
            &mut packet,
        ) else {
            continue;
        };
        state.registry.send_many(&[actor_id], &packet[..len]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_world::{Container, CONTAINER_KIND_EQUIP, EQUIP_SLOT_COUNT};

    #[test]
    fn 空计数器不算有事件() {
        assert!(WearCounter::default().is_empty());
        let counter = WearCounter {
            attacks: 1,
            ..WearCounter::default()
        };
        assert!(!counter.is_empty());
    }

    #[test]
    fn 计数被上限钳住() {
        // 只验证 wear_all 不会无限跑：空容器上跑也算完
        let mut container = Container::new(1, CONTAINER_KIND_EQUIP, EQUIP_SLOT_COUNT);
        let counter = WearCounter {
            attacks: u32::MAX,
            damages: 0,
            deaths: 0,
            level: 120,
        };
        let events = wear_all(&mut container, counter);
        assert!(events.is_empty());
    }
}
