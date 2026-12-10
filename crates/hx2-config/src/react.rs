//! 作用表（`client/7c250ea6_medicament_react.res`）—— 物品效果的入口表。
//!
//! 一条链路：物品 `Medicament.cse` 的「作用id」列 → 本表的 `reactid` → 本表的
//! `reacttype` + `reactstate`。三类的分派由 `reacttype` 决定：
//!
//! | reacttype | 含义 | 数量 | 我们做不做 |
//! |---|---|---|---|
//! | 0 | 纯挂状态，靠 `reactstate` | 70 | 做（一期红蓝药） |
//! | 2 | 调 Lua，靠 `luafunname` | 138 | 不做，各自是独立系统 |
//! | 3 | 配方，名字是「配方：xxx」 | 42 | 不做，属合成系统 |
//!
//! `reactstate` 是**成对**的「状态组 ID, 等级」，可以挂多个：
//! `800,1` = 组 800 第 1 级；`1101,1,1102,1` = 同时挂两组。
//!
//! 文法：
//!
//! ```text
//! Object 所有作用 = 1
//! {
//!     Object 持续补血红瓶1 = 2
//!     {
//!         reactid   = 2
//!         reactstate =  800,1
//!         reacttype = 0
//!     }
//! }
//! ```
//!
//! 条目可以嵌在任意层（顶层那个 `所有作用` 是包一层的习惯写法），所以按
//! 「凡是带 `reactid` 属性的节点就是一条作用」递归收集，不依赖层级。

use std::collections::HashMap;

use crate::res::ResObject;

/// `reacttype` 的取值。
pub const REACT_TYPE_STATUS: u8 = 0;  // 纯挂状态
pub const REACT_TYPE_LUA: u8 = 2;  // 调 Lua
pub const REACT_TYPE_RECIPE: u8 = 3;  // 配方

/// 一条作用。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactEntry {
    /// 表的 `reactid`，就是物品表「作用id」列的值。
    pub react_id: i32,
    /// 条目名（`Object 持续补血红瓶1 = 2` 里的「持续补血红瓶1」）。
    pub name: String,
    /// 0 挂状态 / 2 调 Lua / 3 配方。
    pub react_type: u8,
    /// 要挂的状态：`(状态组 ID, 等级)`，等级 1 基。`reacttype != 0` 时为空。
    pub states: Vec<(i32, i32)>,
    /// `reacttype = 2` 时要调的 Lua 函数名。
    pub lua_function: String,
}

/// 作用表：按 `reactid` 查。
#[derive(Clone, Debug, Default)]
pub struct ReactTable {
    by_id: HashMap<i32, ReactEntry>,
}

impl ReactTable {
    /// 从对象树里抽出全部作用。没有 `reactid` 的节点跳过。
    pub fn from_res(root: &ResObject) -> Self {
        let mut by_id = HashMap::new();
        collect(root, &mut by_id);
        Self { by_id }
    }

    /// 按 `reactid` 查一条。
    pub fn get(&self, react_id: i32) -> Option<&ReactEntry> {
        self.by_id.get(&react_id)
    }

    /// 作用条目总数。
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

fn collect(node: &ResObject, out: &mut HashMap<i32, ReactEntry>) {
    if let Some(react_id) = node.prop_i32("reactid") {
        let states = parse_states(node.prop("reactstate").unwrap_or(""));
        out.insert(
            react_id,
            ReactEntry {
                react_id,
                name: node.name.clone(),
                react_type: node.prop_i32("reacttype").unwrap_or(0).clamp(0, 255) as u8,
                states,
                lua_function: node.prop("luafunname").unwrap_or("").trim().to_string(),
            },
        );
    }
    for child in &node.children {
        collect(child, out);
    }
}

/// `800,1` → `[(800, 1)]`；`1101,1,1102,1` → `[(1101,1),(1102,1)]`。
///
/// 落单的末尾项直接丢掉（真表里没有，但脏数据不该让整张表解析失败）。
fn parse_states(raw: &str) -> Vec<(i32, i32)> {
    let numbers: Vec<i32> = raw
        .split(',')
        .filter_map(|piece| piece.trim().parse().ok())
        .collect();
    numbers
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    const SAMPLE: &str = r#"
Object 所有作用 = 1
{
	Object 持续补血红瓶1 = 2
	{
		reactid = 2
		reactstate =  800,1
		reacttype = 0
	}

	Object 年糕 = 3
	{
		reactid = 30001
		reactstate =  1101,1,1102,1
		reacttype = 0
	}

	Object 回城卷 = 4
	{
		luafunname =  HY_UseGoods_CityReturn
		reactid = 13000
		reacttype = 2
	}
}"#;

    #[test]
    fn parses_single_and_multiple_states() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = ReactTable::from_res(&root);
        assert_eq!(table.len(), 3);

        let red = table.get(2).expect("2 应当存在");
        assert_eq!(red.name, "持续补血红瓶1");
        assert_eq!(red.react_type, REACT_TYPE_STATUS);
        assert_eq!(red.states, vec![(800, 1)]);

        let rice_cake = table.get(30001).expect("30001 应当存在");
        assert_eq!(rice_cake.states, vec![(1101, 1), (1102, 1)], "可以挂两组");
    }

    #[test]
    fn keeps_lua_function_for_type_two() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = ReactTable::from_res(&root);
        let scroll = table.get(13000).expect("13000 应当存在");
        assert_eq!(scroll.react_type, REACT_TYPE_LUA);
        assert_eq!(scroll.lua_function, "HY_UseGoods_CityReturn");
        assert!(scroll.states.is_empty(), "Lua 类不挂状态");
    }

    #[test]
    fn skips_nodes_without_react_id() {
        let text = r#"
Object 包一层 = 1
{
	Object 什么都没有 = 2
	{
		reacttype = 0
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        assert!(ReactTable::from_res(&root).is_empty());
    }
}
