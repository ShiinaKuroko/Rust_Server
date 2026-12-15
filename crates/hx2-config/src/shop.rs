//! 商店表（`npc_shop.res`）——「哪个 NPC 卖哪些货」。
//!
//! ## 文法
//!
//! ```text
//! Object 商人 = 1
//! {
//!     Object 北郡一 = 2
//!     {
//!         MapID = 8
//!         Object 杂货店掌柜 = 3
//!         {
//!             NpcID = 6000001
//!             Goods = 2000,2001,...,60260,0,0,0,14028
//!         }
//!     }
//! }
//! ```
//!
//! 三层对象：顶层「商人」→ 地区（带 `MapID`）→ 具体 NPC（带 `NpcID` 和 `Goods`）。
//!
//! ## NpcID 与刷怪表的 template_id 不是一套编号（实测）
//!
//! `npc_shop.res` 是官方原件（SHA-256 与发布包一致），47 个商店条目；`npc_spawns.csv`
//! 是我们从伪服导入的 NPC 站点表（49 个 template_id）。两边的交集只有 3 个
//! （`10149` 高级防具商 / `10151` 首饰商 / `11000022` 材料商人）。
//!
//! 所以这里不假设它们相等，而是提供两级查询：
//!
//! 1. [`ShopTable::by_template`]：`npc_id == template_id`（3 个）；
//! 2. [`ShopTable::by_name`]：同图 + 名字相同（杂货店掌柜 `10015` 在 23 张图上都有，
//!    但表里每张图登记的是 `6000001`~`6000049` 这些编号，只能靠名字对齐）。
//!
//! 调用方用 [`ShopTable::find`] 一次走完两级，对不上就是「不是商人」。
//!
//! `Goods` 里的 `0` 是占位（`...60260,0,0,0,14028` 中间的三个），解析时丢掉。

use crate::res::ResObject;

/// 一个商店（一个商人 NPC 的货架）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShopEntry {
    /// 这张表登记在哪张地图上。同图才允许匹配。
    pub map_id: i32,
    /// `npc_shop.res` 里的 `NpcID`。可能等于刷怪表的 `template_id`，也可能不等于。
    pub npc_id: u32,
    /// `Object <名字>`。用于和刷怪表的 GBK 名字对齐。
    pub name: String,
    /// 货架上的物品 ID，保留 `0` 作为空位占位，下标直接对应客户端商店容器的格位号（0..35）。
    pub goods: Vec<i32>,
}

impl ShopEntry {
    /// 这页商品里有没有这件货（`0` 是空位占位，永不视为可售商品）。
    pub fn sells(&self, goods_id: i32) -> bool {
        goods_id > 0 && self.goods.contains(&goods_id)
    }
}

/// `npc_shop.res` 的强类型视图。
#[derive(Clone, Debug, Default)]
pub struct ShopTable {
    entries: Vec<ShopEntry>,
}

impl ShopTable {
    /// 从对象树根解析。传进来的是 `ScriptTables::objects("npc_shop.res")` 的隐式根。
    ///
    /// 层级不写死：只有「带 `MapID` 的层」才被当作地区，所以顶层叫「商人」还是别的
    /// 名字都不影响；官方表将来多套一层也不会读空。
    pub fn from_script(root: &ResObject) -> Self {
        let mut entries = Vec::new();
        for top in &root.children {
            for region in &top.children {
                let Some(map_id) = region.prop_i32("MapID") else {
                    continue;
                };
                for npc in &region.children {
                    let Some(npc_id) = npc.prop_i64("NpcID") else {
                        continue;
                    };
                    let goods: Vec<i32> = npc
                        .prop_i32_list("Goods")
                        .into_iter()
                        .map(|goods_id| goods_id.max(0))
                        .collect();
                    entries.push(ShopEntry {
                        map_id,
                        npc_id: npc_id as u32,
                        name: npc.name.clone(),
                        goods,
                    });
                }
            }
        }
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &ShopEntry> {
        self.entries.iter()
    }

    /// 按「同图 + NpcID 等于 NPC 模板 ID」找。只有 3 个商人走这条。
    pub fn by_template(&self, map_id: i32, template_id: u32) -> Option<&ShopEntry> {
        self.entries
            .iter()
            .find(|entry| entry.map_id == map_id && entry.npc_id == template_id)
    }

    /// 按「同图 + 名字相同」找。名字必须是 UTF-8 —— 调用方负责把 NPC 的 GBK 名字解码。
    ///
    /// 同一张图上可能有重名 NPC（北郡一的「仓库掌柜」和「杂货店掌柜」不同名，没问题），
    /// 真撞上了就取表里先出现的那个，不报错：商人不影响战斗，错一个货架不影响别的功能。
    pub fn by_name(&self, map_id: i32, name: &str) -> Option<&ShopEntry> {
        self.entries
            .iter()
            .find(|entry| entry.map_id == map_id && entry.name == name)
    }

    /// 两级查询：先 `NpcID == template_id`，再「同图 + 名字」。
    ///
    /// 返回 `None` = 这个 NPC 不是商人，调用方应当走普通对话。
    pub fn find(&self, map_id: i32, template_id: u32, name: &str) -> Option<&ShopEntry> {
        self.by_template(map_id, template_id)
            .or_else(|| self.by_name(map_id, name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn real_table() -> ShopTable {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("Scp");
        let root = crate::scripts::ScriptTables::load_directory(&directory);
        let objects = match root.objects("npc_shop.res") {
            Some(objects) => objects,
            None => return ShopTable::default(),
        };
        ShopTable::from_script(objects)
    }

    /// 官方原件 47 个商店条目 + 我们新增的 1 个北郡一坐骑商人（NpcID 6000056）。
    /// 少于 47 说明层级解析漏了；多出来只应当是我们自己补的条目。
    #[test]
    fn loads_every_shop_of_the_official_table() {
        let table = real_table();
        if table.is_empty() {
            return; // 没有 data/Scp 的独立部署，跳过。
        }
        assert_eq!(table.len(), 48, "官方 47 个商店条目 + 自建坐骑商人 1 条");
        assert!(
            table.by_template(8, 6000056).is_some(),
            "自建的北郡一坐骑商人 6000056 必须能按 NpcID 命中"
        );
    }

    /// 北郡一杂货店掌柜：NpcID 是 6000001（与刷怪表的 10015 不同），只能靠名字命中。
    #[test]
    fn matches_beibei_grocery_by_name_not_by_template() {
        let table = real_table();
        if table.is_empty() {
            return;
        }
        assert!(
            table.by_template(8, 6000001).is_some(),
            "6000001 是表里的 NpcID，按 NpcID 查应当命中"
        );
        assert!(
            table.by_template(8, 10015).is_none(),
            "刷怪表的 10015 不等于表里的 NpcID，按 template 查不到"
        );
        let entry = table.by_name(8, "杂货店掌柜").expect("按名字应当命中");
        assert_eq!(entry.npc_id, 6000001);
        assert_eq!(entry.goods.len(), 25, "含 3 个 0 空位占位共 25 格");
        assert_eq!(entry.goods.iter().filter(|&&id| id > 0).count(), 22, "实际 22 件商品");
    }

    /// 那 3 个编号恰好重合的商人：`NpcID == template_id`。
    #[test]
    fn three_merchants_share_the_spawn_template_numbering() {
        let table = real_table();
        if table.is_empty() {
            return;
        }
        for (map_id, template_id, name) in [
            (10, 10149, "高级防具商"),
            (10, 10151, "首饰商"),
            (10, 11000022, "材料商人"),
        ] {
            let entry = table
                .by_template(map_id, template_id)
                .unwrap_or_else(|| panic!("{template_id} 应当按 NpcID 命中"));
            assert_eq!(entry.name, name);
        }
    }

    /// `Goods` 里的 `0` 空位占位必须原样保留以映射客户端格位，但 `sells(0)` 必须返回 false。
    #[test]
    fn preserves_zero_placeholders_in_goods() {
        let table = real_table();
        if table.is_empty() {
            return;
        }
        let entry = table.by_name(8, "杂货店掌柜").unwrap();
        assert_eq!(entry.goods.last().copied(), Some(14028));
        assert_eq!(entry.goods[21..24], [0, 0, 0], "空位占位必须按原下标保留");
        assert!(!entry.sells(0));
        assert!(entry.sells(2000));
    }

    /// 名字对不上、模板也对不上 ⇒ 不是商人。
    #[test]
    fn unknown_npc_is_not_a_merchant() {
        let table = real_table();
        if table.is_empty() {
            return;
        }
        assert!(table.find(8, 99999, "路人甲").is_none());
        assert!(table.find(99, 10015, "杂货店掌柜").is_none(), "别的图不算");
    }
}
