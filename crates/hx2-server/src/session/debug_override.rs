//! GM 调试用的「下发值覆盖」。
//!
//! 面板数值是 `hx2_actor` 按「职业 + 等级」算出来的纯函数结果，改不了单个人。
//! 调试时要验「某个 selector 落在面板哪一格」，就必须能任意灌值，所以这里存一份
//! **只影响下发、不写库、不参与战斗判定** 的覆盖表：纯进程内内存，重启即失效。
//!
//! 谁用它：`scene_enter::send_hero_context` 在算完真实面板之后逐项套用。
//! 套完之后照常走 `(5,1)` / `(5,2)` 下发，客户端看到的就是覆盖值。

use std::collections::BTreeMap;

/// 一个角色的下发覆盖。所有字段都是 `Option`：`None` 表示「这一项不覆盖，用真实值」。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugOverride {
    /// 等级。只改下发值；五维仍按库里的真实等级查表（要改真实等级用 `level` 命令）。
    pub level: Option<u32>,
    /// 五维，顺序 **力 / 体 / 智 / 精 / 敏**（与 `thing::FIVE_ATTR_OFFSETS` 一致）。
    pub five: Option<[i32; 5]>,
    /// 24 个属性槽的部分覆盖：槽号（0..23）→ 值。没列出的槽用面板算出来的值。
    pub slots: BTreeMap<u8, u32>,
    /// 当前生命值。
    pub hp: Option<u32>,
    /// 生命值上限。
    pub hp_max: Option<u32>,
    /// 当前法术值。
    pub mp: Option<u32>,
    /// 法术值上限。
    pub mp_max: Option<u32>,
    /// 身上金钱（单位：铜板，1 金 = 10000 铜）。
    pub gold: Option<u32>,
    /// 仓库金钱（单位：铜板）。
    pub depot_money: Option<u32>,
    /// 累计经验。
    pub experience: Option<u32>,
    /// 移速等级（客户端属性 40，数据区 +0x35，客户端 clamp 0..8）。
    ///
    /// 2026-12-02 加：玩家动画/位移速度的开关。真实值由行走模式决定
    /// （走 3 / 跑 4），这里只覆盖下发值，不改行走模式本身。
    pub speed_level: Option<u32>,
}

impl DebugOverride {
    /// 一条覆盖都没设，等价于「没有这份覆盖」。
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// 把 `other` 里**设了的**字段盖到 `self` 上，没设的保持原样。
    ///
    /// 用于「名字带 GM 的角色先拿到一组默认探针值，GM 命令再精确改其中几项」：
    /// 这样 `attr` 只改五维，等级/血蓝/金钱仍然是探针那一组，不会被一起清掉。
    pub fn overlay(&mut self, other: &Self) {
        if let Some(value) = other.level {
            self.level = Some(value);
        }
        if let Some(value) = other.five {
            self.five = Some(value);
        }
        if let Some(value) = other.hp {
            self.hp = Some(value);
        }
        if let Some(value) = other.hp_max {
            self.hp_max = Some(value);
        }
        if let Some(value) = other.mp {
            self.mp = Some(value);
        }
        if let Some(value) = other.mp_max {
            self.mp_max = Some(value);
        }
        if let Some(value) = other.gold {
            self.gold = Some(value);
        }
        if let Some(value) = other.depot_money {
            self.depot_money = Some(value);
        }
        if let Some(value) = other.experience {
            self.experience = Some(value);
        }
        if let Some(value) = other.speed_level {
            self.speed_level = Some(value);
        }
        for (slot, value) in &other.slots {
            self.slots.insert(*slot, *value);
        }
    }
}

/// 覆盖表的增删改。挂在 `AppState` 上，GM 命令写、`send_hero_context` 读。
#[derive(Debug, Default)]
pub struct DebugOverrides {
    by_actor: std::collections::HashMap<i32, DebugOverride>,
}

impl DebugOverrides {
    pub fn new() -> Self {
        Self::default()
    }

    /// 取一份克隆。调用方拿的是快照，后续再加锁写不会影响已经开始的这次下发。
    pub fn get(&self, actor_id: i32) -> Option<DebugOverride> {
        self.by_actor
            .get(&actor_id)
            .filter(|entry| !entry.is_empty())
            .cloned()
    }

    /// 改一份，交给 `edit` 回调就地修改。改完如果变成空表就从 map 里摘掉，避免无限增长。
    pub fn edit<F: FnOnce(&mut DebugOverride)>(&mut self, actor_id: i32, edit: F) {
        let entry = self.by_actor.entry(actor_id).or_default();
        edit(entry);
        if entry.is_empty() {
            self.by_actor.remove(&actor_id);
        }
    }

    /// 清掉一个角色的全部覆盖，回到真实值。
    pub fn clear(&mut self, actor_id: i32) {
        self.by_actor.remove(&actor_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_actor_has_no_override() {
        let table = DebugOverrides::new();
        assert!(table.get(7).is_none());
    }

    #[test]
    fn edit_accumulates_and_get_returns_a_copy() {
        let mut table = DebugOverrides::new();
        table.edit(7, |entry| entry.hp = Some(1201));
        table.edit(7, |entry| {
            entry.five = Some([111, 222, 333, 444, 555]);
            entry.slots.insert(0, 1000);
        });
        let snapshot = table.get(7).expect("应当有覆盖");
        assert_eq!(snapshot.hp, Some(1201));
        assert_eq!(snapshot.five, Some([111, 222, 333, 444, 555]));
        assert_eq!(snapshot.slots.get(&0), Some(&1000));
        // 拿到的是快照：之后再改表不该影响它。
        table.edit(7, |entry| entry.hp = Some(1));
        assert_eq!(snapshot.hp, Some(1201));
    }

    #[test]
    fn clearing_every_field_removes_the_entry() {
        let mut table = DebugOverrides::new();
        table.edit(7, |entry| entry.gold = Some(30201));
        assert!(table.get(7).is_some());
        table.edit(7, |entry| entry.gold = None);
        assert!(table.get(7).is_none(), "空覆盖不该留在表里");
    }

    #[test]
    fn overlay_only_touches_fields_the_other_side_set() {
        let mut base = DebugOverride {
            level: Some(42),
            hp: Some(1201),
            gold: Some(30201),
            ..DebugOverride::default()
        };
        base.slots.insert(0, 1000);
        let patch = DebugOverride {
            five: Some([601, 602, 603, 604, 605]),
            ..DebugOverride::default()
        };
        base.overlay(&patch);
        // patch 里没设的字段保持基底。
        assert_eq!(base.level, Some(42));
        assert_eq!(base.hp, Some(1201));
        assert_eq!(base.gold, Some(30201));
        assert_eq!(base.slots.get(&0), Some(&1000));
        // patch 里设了的字段盖上去。
        assert_eq!(base.five, Some([601, 602, 603, 604, 605]));
    }

    #[test]
    fn overlay_merges_slots_instead_of_replacing_them() {
        let mut base = DebugOverride::default();
        base.slots.insert(0, 1000);
        base.slots.insert(16, 1016);
        let mut patch = DebugOverride::default();
        patch.slots.insert(16, 777);
        base.overlay(&patch);
        assert_eq!(base.slots.get(&0), Some(&1000), "没被 patch 提到的槽要留着");
        assert_eq!(base.slots.get(&16), Some(&777), "被 patch 提到的槽要盖掉");
    }

    #[test]
    fn clear_drops_the_whole_entry() {
        let mut table = DebugOverrides::new();
        table.edit(9, |entry| {
            entry.hp = Some(5);
            entry.experience = Some(6);
        });
        table.clear(9);
        assert!(table.get(9).is_none());
        // 清不存在的角色不该 panic。
        table.clear(404);
    }
}
