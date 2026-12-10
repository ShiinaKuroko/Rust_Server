//! 状态表（`client/c1cc1110_status.res`）—— 状态组的定义表。
//!
//! 客户端 `StatusClient.dll` 读的是同一份（`Data/Pke` 里的明文版），服务端用它算
//! 「这个状态每秒回多少血、持续多久、要不要给客户端画图标」。
//!
//! 文法（组里有 `ID`/`PicID`/`LightEffect`，子状态有 `Des`/`Effect`/`Time`）：
//!
//! ```text
//! Object 生命持续回复 = 2
//! {
//!     Flags      = 192
//!     ID         = 800
//!     LightEffect = 44
//!     PicID      = 6087
//!
//!     Object 持续生命药水1 = 3
//!     {
//!         Des    =  每秒回复40点生命值
//!         Effect = 3450
//!         Time   = 10000
//!     }
//! }
//! ```
//!
//! **组的 `ID` 不是条目序号，是作用表 `reactstate` 引用的那个值**；子状态的 `Time`
//! 与 `Effect` 才是数值。等级按出现顺序从 1 开始（对应 `reactstate = 800,1` 的第 2 个数）。
//!
//! `Effect` 可以是逗号列表（`Effect = 3475,3551`），一个子状态挂多个效果。

use std::collections::HashMap;

use crate::res::ResObject;

/// 状态组的一级（一个子状态）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLevel {
    /// 1 基，按子状态出现顺序编号（对应 `reactstate` 的第二个数）。
    pub level: i32,
    /// 毫秒。`25` 是瞬补药的屏显时长（不是持续时间，瞬时效果靠一次性结算）；
    /// `-1` 表示永久（原厂 `StatusControl.cpp:1052-1053`）。
    pub time_ms: i32,
    /// 效果 ID 列表，去效果表查 `TypeID` 与 `Params`。
    pub effects: Vec<i32>,
    /// `Des` 文案，客户端 tooltip 用的同一句。
    pub description: String,
}

/// 一个状态组。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusGroup {
    /// 表的 `ID` 字段，作用表 `reactstate` 引用的就是它。
    pub id: i32,
    /// 组名（`Object 生命持续回复 = 2` 里的「生命持续回复」）。
    pub name: String,
    /// 客户端画图标用的图片 ID。0 表示不画。
    pub pic_id: i32,
    /// 客户端画光效用的 ID。> 0 表示要发状态包。
    pub light_effect: i32,
    /// 按 `level` 升序。
    pub levels: Vec<StatusLevel>,
}

impl StatusGroup {
    /// 取某一级。`level` 1 基。
    pub fn level(&self, level: i32) -> Option<&StatusLevel> {
        self.levels.iter().find(|candidate| candidate.level == level)
    }

    /// 要不要发状态包让客户端画图标。
    ///
    /// 原厂判据（`SrcServer/StatusServer/StatusManager.cpp:396-414`）：
    /// `LightEffect > 0`，或 `PicID > 0 && (Time >= 3000 || Time == -1)`。
    /// 所以持续回血（PicID 6087 / Light 44）要发，瞬补药（PicID 0 / Time 25）不发
    /// —— 瞬补药只推血量，图标都不该出现。
    pub fn should_send_to_client(&self, level: &StatusLevel) -> bool {
        self.light_effect > 0 || (self.pic_id > 0 && (level.time_ms >= 3000 || level.time_ms == -1))
    }
}

/// 状态表：按组 ID 查。
#[derive(Clone, Debug, Default)]
pub struct StatusTable {
    by_id: HashMap<i32, StatusGroup>,
}

impl StatusTable {
    /// 从对象树里抽出全部状态组。
    ///
    /// 判据是「有 `ID` 属性，且子对象里有带 `Time` 的」——这样 `所有作用` 这类
    /// 纯外层包裹（没有 ID）和普通属性节点都会被自然排除。
    pub fn from_res(root: &ResObject) -> Self {
        let mut by_id = HashMap::new();
        collect(root, &mut by_id);
        Self { by_id }
    }

    /// 按组 ID 查。
    pub fn get(&self, group_id: i32) -> Option<&StatusGroup> {
        self.by_id.get(&group_id)
    }

    /// `reactstate = 800,1` 的两段一次查完。
    pub fn level_of(&self, group_id: i32, level: i32) -> Option<(&StatusGroup, &StatusLevel)> {
        let group = self.get(group_id)?;
        let entry = group.level(level)?;
        Some((group, entry))
    }

    /// 组总数。
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

fn collect(node: &ResObject, out: &mut HashMap<i32, StatusGroup>) {
    let has_time_child = node
        .children
        .iter()
        .any(|child| child.prop("Time").is_some());
    if let (Some(group_id), true) = (node.prop_i32("ID"), has_time_child) {
        let mut levels: Vec<StatusLevel> = node
            .children
            .iter()
            .enumerate()
            .filter(|(_, child)| child.prop("Time").is_some())
            .map(|(index, child)| StatusLevel {
                level: index as i32 + 1,
                time_ms: child.prop_i32("Time").unwrap_or(0),
                effects: child.prop_i32_list("Effect"),
                description: child.prop("Des").unwrap_or("").trim().to_string(),
            })
            .collect();
        levels.sort_by_key(|level| level.level);
        out.insert(
            group_id,
            StatusGroup {
                id: group_id,
                name: node.name.clone(),
                pic_id: node.prop_i32("PicID").unwrap_or(0),
                light_effect: node.prop_i32("LightEffect").unwrap_or(0),
                levels,
            },
        );
    }
    for child in &node.children {
        collect(child, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    const SAMPLE: &str = r#"
Object 生命持续回复 = 2
{
	Flags = 192
	ID = 800
	LightEffect = 44
	PicID = 6087

	Object 持续生命药水1 = 3
	{
		Des    =  每秒回复40点生命值
		Effect = 3450
		Time   = 10000
	}

	Object 持续生命药水2 = 4
	{
		Des    =  每秒回复86点生命值
		Effect = 3451
		Time   = 10000
	}
}

Object 生命瞬间回复 = 5
{
	Flags = 192
	ID = 801
	LightEffect = -1
	PicID = 0

	Object 瞬间生命药水1 = 6
	{
		Des    =  瞬间回复600点生命值
		Effect = 3470
		Time   = 25
	}

	Object 玉泉琼浆 = 7
	{
		Des    =  瞬间回复750生命值和900法术值
		Effect = 3475,3551
		Time   = 25
	}
}"#;

    #[test]
    fn parses_groups_with_levels_in_order() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = StatusTable::from_res(&root);
        assert_eq!(table.len(), 2, "两个组");

        let group = table.get(800).expect("800 应当存在");
        assert_eq!(group.name, "生命持续回复");
        assert_eq!(group.pic_id, 6087);
        assert_eq!(group.light_effect, 44);
        assert_eq!(group.levels.len(), 2);

        let first = group.level(1).expect("1 级");
        assert_eq!(first.time_ms, 10000);
        assert_eq!(first.effects, vec![3450]);
        assert_eq!(first.description, "每秒回复40点生命值");
        assert_eq!(group.level(2).expect("2 级").effects, vec![3451]);
        assert!(group.level(3).is_none());
    }

    #[test]
    fn parses_multi_effect_level() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = StatusTable::from_res(&root);
        let (_, level) = table.level_of(801, 2).expect("801 第 2 级");
        assert_eq!(level.effects, vec![3475, 3551], "一个子状态挂两个效果");
        assert_eq!(level.time_ms, 25);
    }

    #[test]
    fn send_rule_follows_the_original() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = StatusTable::from_res(&root);

        let (sustain, level) = table.level_of(800, 1).expect("800 第 1 级");
        assert!(sustain.should_send_to_client(level), "LightEffect 44 > 0，要发");

        let (instant, level) = table.level_of(801, 1).expect("801 第 1 级");
        assert!(!instant.should_send_to_client(level), "PicID 0 且 Time 25，不发");
    }

    #[test]
    fn skips_nodes_without_id_or_time_children() {
        let text = r#"
Object 外层 = 1
{
	ID = 900
	Object 没有时间 = 2
	{
		Des = 空
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        assert!(StatusTable::from_res(&root).is_empty(), "子对象没有 Time，不算组");
    }
}
