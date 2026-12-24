//! 效果表（`client/06af63ab_effect.res`）—— 装备词条的唯一数据源。
//!
//! 客户端 `EffectClient.dll` 读的就是这张表（`Data/Pke` 里那 41 个 `.pkg` 之一，
//! 哈希 `06af63ab`）。装备的 13 个效果槽（`OssEquip::effect`）存的是表里的 `ID`，
//! 客户端按 ID 取本地同表拿文案与图标，服务端按 ID 取 `TypeID` 与 `Params` 算属性。
//!
//! 文法（顶层是组，组里有 `TypeID`；条目是组的子对象，带 `ID` / `Params` / `Des`）：
//!
//! ```text
//! Object 增加力量点数 = 2
//! {
//!     TypeID = 1
//!     Object 力量 = 3
//!     {
//!         Des    =  力量＋1
//!         ID     = 100
//!         Params = 1
//!     }
//! }
//! ```
//!
//! 效果 ID 的构造规律是 `TypeID * 100 + 序号`（同一组内递增），但**不能只靠算**：
//! 表里 3051 条存在跳号与重复段，一律以 `ID` 字段为准。

use std::collections::HashMap;

use crate::res::ResObject;

/// 一条效果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectEntry {
    /// 表的 `ID` 字段。装备效果槽里存的就是它。
    pub effect_id: i32,
    /// 所属组的 `TypeID`，决定是哪一类属性（映射见 `hx2_actor::AffixKind::from_type_id`）。
    pub type_id: i32,
    /// 数值。`Params = 1` 表示 +1；逗号列表 `506,1000` 时取第一项 `506`。
    pub params: i32,
    /// `Params` 的完整整数数组（如持续回复药的 `[506, 1000]` 表示每秒回复 506、间隔 1000ms）。
    pub param_list: Vec<i32>,
    /// 条目名（`Object 力量 = 3` 里的「力量」）。
    pub name: String,
    /// `Des` 文案，客户端 tooltip 用的同一句。
    pub description: String,
}

impl EffectEntry {
    /// 逗号列表第二个参数（如 `506,1000` 中的 `1000`ms 结算间隔）。
    pub fn pulse_interval_ms(&self) -> Option<u32> {
        self.param_list
            .get(1)
            .copied()
            .filter(|&ms| ms > 0)
            .and_then(|ms| u32::try_from(ms).ok())
    }
}

/// 效果表：按效果 ID 查。
#[derive(Clone, Debug, Default)]
pub struct EffectTable {
    by_id: HashMap<i32, EffectEntry>,
}

impl EffectTable {
    /// 从对象树里抽出全部条目。组没有 `TypeID`、条目没有 `ID` 的直接跳过。
    pub fn from_res(root: &ResObject) -> Self {
        let mut by_id = HashMap::new();
        for group in &root.children {
            let Some(type_id) = group.prop_i32("TypeID") else {
                continue;
            };
            for entry in &group.children {
                let Some(effect_id) = entry.prop_i32("ID") else {
                    continue;
                };
                let param_list = entry.prop_i32_list("Params");
                let params = param_list.first().copied().unwrap_or(0);
                let description = entry.prop("Des").unwrap_or_default().trim().to_string();
                by_id.insert(
                    effect_id,
                    EffectEntry {
                        effect_id,
                        type_id,
                        params,
                        param_list,
                        name: entry.name.clone(),
                        description,
                    },
                );
            }
        }
        Self { by_id }
    }

    /// 按效果 ID 查一条。
    pub fn get(&self, effect_id: i32) -> Option<&EffectEntry> {
        self.by_id.get(&effect_id)
    }

    /// 按 `TypeID` + 数值反查效果 ID：同类型同数值往往有多条（表里重复段很多），取 ID 最小的。
    ///
    /// 生成词条时只有一个「想要多大」的数值，客户端却只认效果 ID（还决定 tooltip 文案），
    /// 所以必须先翻译成 ID 再写槽。
    pub fn find_id(&self, type_id: u16, value: i32) -> Option<u16> {
        let type_id = i32::from(type_id);
        self.by_id
            .values()
            .filter(|entry| entry.type_id == type_id && entry.params == value)
            .filter_map(|entry| u16::try_from(entry.effect_id).ok())
            .min()
    }

    /// 条目总数。
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::res;

    const SAMPLE: &str = r#"
Object 增加力量点数 = 2
{
	TypeID = 1

	Object 力量 = 3
	{
		Des =  力量＋1
		ID = 100
		Params = 1
	}

	Object 力量 = 5
	{
		Des =  力量＋2
		ID = 102
		Params = 2
	}
}

Object 最大生命值点数 = 42
{
	TypeID = 42

	Object 生命 = 4
	{
		Des =  生命上限＋30
		ID = 4201
		Params = 30
	}
}
"#;

    #[test]
    fn parses_groups_and_entries() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = EffectTable::from_res(&root);
        assert_eq!(table.len(), 3);

        let strength = table.get(100).expect("100 应当存在");
        assert_eq!(strength.type_id, 1);
        assert_eq!(strength.params, 1);
        assert_eq!(strength.name, "力量");
        assert_eq!(strength.description, "力量＋1");

        let hp = table.get(4201).expect("4201 应当存在");
        assert_eq!(hp.type_id, 42);
        assert_eq!(hp.params, 30);

        assert!(table.get(101).is_none(), "样本里没有 101");
    }

    #[test]
    fn skips_groups_without_type_id_and_entries_without_id() {
        let text = r#"
Object 没有类型 = 1
{
	Object 条目 = 2
	{
		Params = 5
	}
}
Object 有类型 = 2
{
	TypeID = 7
	Object 缺 ID = 3
	{
		Params = 9
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        let table = EffectTable::from_res(&root);
        assert!(table.is_empty(), "两个条目都缺关键字段");
    }

    #[test]
    fn find_id_matches_type_and_value() {
        let root = res::parse(SAMPLE).expect("样本应当能解析");
        let table = EffectTable::from_res(&root);
        assert_eq!(table.find_id(1, 1), Some(100), "TypeID 1 的 +1 是 100");
        assert_eq!(table.find_id(1, 2), Some(102), "TypeID 1 的 +2 是 102");
        assert_eq!(table.find_id(42, 30), Some(4201));
        assert_eq!(table.find_id(1, 99), None, "没有这个数值");
        assert_eq!(table.find_id(7, 1), None, "没有这个类型");
    }

    #[test]
    fn find_id_prefers_the_smallest_id_on_duplicates() {
        // 效果表里的重复段很常见（同一个百分比有好几个 ID），生成时必须稳定取最小。
        let text = r#"
Object 增加物理防御百分比 = 25
{
	TypeID = 25
	Object 物理防御 = 1
	{
		Des = 物理防御＋5%
		ID = 2520
		Params = 5
	}
	Object 物理防御 = 2
	{
		Des = 物理防御＋5%
		ID = 2519
		Params = 5
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        let table = EffectTable::from_res(&root);
        assert_eq!(table.find_id(25, 5), Some(2519), "两条同值，取 ID 小的");
    }

    #[test]
    fn parses_comma_separated_params_for_potions() {
        let text = r#"
Object 法力恢复 = 35
{
	TypeID = 35
	Object 持续补魔蓝瓶6 = 1933
	{
		Des = 每秒回复506点法术值
		ID = 3535
		Params =  506,1000
	}
}"#;
        let root = res::parse(text).expect("样本应当能解析");
        let table = EffectTable::from_res(&root);
        let entry = table.get(3535).expect("3535 应当存在");
        assert_eq!(entry.type_id, 35);
        assert_eq!(entry.params, 506);
        assert_eq!(entry.param_list, vec![506, 1000]);
        assert_eq!(entry.pulse_interval_ms(), Some(1000));
    }
}
