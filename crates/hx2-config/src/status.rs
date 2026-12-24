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
    /// `TimeEx`：对怪物/PvE 的扩展时长（毫秒，0 表示沿用 `time_ms`）。
    /// 如寒冰冻（27）对怪 24/30/36s、催魂摄魄（66）对怪 36/48/60s。
    pub time_ex_ms: i32,
    /// `EndStartID = group,level`：到期后自动衔接的下一个状态（如幻影无形 108 -> 109）。
    pub end_start: Option<(i32, i32)>,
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
    /// - `LightEffect > 0`：有光效必须发；
    /// - `PicID > 0 && (Time <= 0 || Time >= 1000)`：永久状态（`Time = 0` 如磐石形态、`Time = -1`）
    ///   以及短控 debuff（`Time = 2000ms` 如疾风斩）都必须发；
    /// - 瞬补药（`PicID = 0`、`Time = 25`、`LightEffect <= 0`）不发。
    pub fn should_send_to_client(&self, level: &StatusLevel) -> bool {
        self.light_effect > 0
            || (self.pic_id > 0 && (level.time_ms <= 0 || level.time_ms >= 1000))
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
            .map(|(index, child)| {
                let end_start_list = child.prop_i32_list("EndStartID");
                let end_start = match (end_start_list.first().copied(), end_start_list.get(1).copied()) {
                    (Some(g), Some(lv)) if g > 0 && lv > 0 => Some((g, lv)),
                    _ => None,
                };
                StatusLevel {
                    level: index as i32 + 1,
                    time_ms: child.prop_i32("Time").unwrap_or(0),
                    time_ex_ms: child.prop_i32("TimeEx").unwrap_or(0),
                    end_start,
                    effects: child.prop_i32_list("Effect"),
                    description: child.prop("Des").unwrap_or("").trim().to_string(),
                }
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

        let permanent = StatusGroup {
            id: 17,
            name: "磐石形态".to_string(),
            pic_id: 6016,
            light_effect: -1,
            levels: vec![StatusLevel {
                level: 1,
                time_ms: 0,
                time_ex_ms: 0,
                end_start: None,
                effects: vec![20100],
                description: String::new(),
            }],
        };
        assert!(permanent.should_send_to_client(&permanent.levels[0]), "Time=0 永久形态要发");

        let short_root = StatusGroup {
            id: 7,
            name: "疾风斩".to_string(),
            pic_id: 6013,
            light_effect: -1,
            levels: vec![StatusLevel {
                level: 1,
                time_ms: 2000,
                time_ex_ms: 0,
                end_start: None,
                effects: vec![10000],
                description: String::new(),
            }],
        };
        assert!(short_root.should_send_to_client(&short_root.levels[0]), "Time=2000 短控要发");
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

    #[test]
    fn parses_time_ex_and_end_start() {
        let text = r#"
Object 隐身 = 715
{
	ID = 108
	LightEffect = 354
	PicID = 6081
	Object 隐身1 = 716
	{
		Des = 隐藏行踪
		Effect = 10800,10300,10608
		EndStartID = 109,1
		Time = 1000
	}
}
Object 催魂摄魄 = 518
{
	ID = 66
	LightEffect = 39
	PicID = 6073
	Object 催魂摄魄3 = 521
	{
		Des = 禁锢
		Effect = 10000
		Time = 10000
		TimeEx = 60000
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        let table = StatusTable::from_res(&root);
        let (_, stealth) = table.level_of(108, 1).expect("108#1");
        assert_eq!(stealth.end_start, Some((109, 1)));
        assert_eq!(stealth.time_ex_ms, 0);
        let (_, imprison) = table.level_of(66, 1).expect("66#1");
        assert_eq!(imprison.time_ms, 10000);
        assert_eq!(imprison.time_ex_ms, 60000);
        assert_eq!(imprison.end_start, None);
    }
}
