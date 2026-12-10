//! 物品属性配置表：Equipment.cse / Medicament.cse / Valuables.cse / Warrant.cse。
//!
//! 源码侧是 SrcServer/GameServer/ConfigGoodsProp.cpp（52 KB）：把四张表读进
//! GOODS_PROP_BASE 家族，物品工厂创建物品时按 lGoodsID 取一份配置。
//!
//! 表结构（实测，UTF-8 明文）：
//!
//! - 四张表的前 27 列同名同序，装备表在后面追加 59 列外观 / 战斗数值；
//! - 第 1 行英文列名、第 2 行是说明行（装备表也是说明，不是中文列名），
//!   所以按列名取列时只能查第 1 行 —— Table::column_index 已经两个都查；
//! - 数据行：Equipment 490、Medicament 921（其中 51002 / 51003 神兵符各有两行重复，
//!   后行覆盖前行，所以装进表里是 919 条）、Valuables 5、Warrant 764。
//!   四张表合并去重后共 2178 条。
//!
//! 只建模服务端会算的列：数量、叠放、绑定、价格、装备战斗数值、药品作用。
//!
//! 外观那一大块（4 组部件 ID + 男女性外形 + 7 组精炼色板）只取 3 列进 `EquipProp`：
//! `部件ID` / `AniID1_m_show` / `AniID1_w_show`。服务端仍然不解析资源、不读包里的
//! 模型，但这 3 列是**选角界面拼预览模型**的唯一输入 —— 客户端拿服务端下发的 32 个
//! u32 直接当模型 ID 用，见 `hx2_proto::selection::APPEARANCE_OFFSET`。
//! 精炼色板不进这里，客户端按自己的规则叠色。

use std::collections::BTreeMap;

use hx2_proto::goods::{
    GOODS_CLASS_EQUIPMENT, GOODS_CLASS_MATERIEL, GOODS_CLASS_MEDICAMENT, GOODS_CONFIG_EBIND,
    GOODS_CONFIG_HBIND,
};

use crate::scripts::ScriptTables;
use crate::table::Table;

/// 物品的静态配置（一行）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GoodsProp {
    pub goods_id: i32,
    /// 名字。表是 UTF-8，客户端要 GBK 时在下发边界转一次。
    pub name: String,
    /// 大类：1 装备 / 2 药品 / 3 物资 / 4 背包。
    pub class: u8,
    /// 小类。含义随大类变（装备是 EquipSub，药品是 MedicaSub，物资是 MaterielSub）。
    pub sub_class: u16,
    pub level: u16,
    pub weight: i32,
    /// 叠放上限；0 或 1 表示不可叠放。
    pub pile_max: i32,
    pub buy_price: i32,
    pub sell_price: i32,
    /// 拥有最多个数；0 表示无限。
    pub max_count: i32,
    pub grade: i32,
    pub shortcut_ok: bool,
    /// EBIND 位（能不能交易 / 卖店 / 换图消失）。
    pub bind_flags: u8,
    /// EGoods_Config 位：从「获取绑定」「使用绑定」两列合成。
    pub config_flags: u32,
    pub desc: String,
    pub icon_normal: i32,
    /// 装备专属。
    pub equip: Option<EquipProp>,
    /// 药品专属。
    pub medica: Option<MedicaProp>,
}

/// 装备的战斗与耐久数值（Equipment.cse 第 28 列之后）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EquipProp {
    /// EQUIP_KIND_*。
    pub kind: u8,
    /// 可装备位置 1/2/3，-1 表示空位。
    pub positions: [i8; 3],
    pub attack_action: i32,
    pub attack_speed: i32,
    pub damage_min: i32,
    pub damage_max: i32,
    pub defense_min: i32,
    pub defense_max: i32,
    pub magic_attack_min: i32,
    pub magic_attack_max: i32,
    pub magic_defense_min: i32,
    pub magic_defense_max: i32,
    /// 最大耐久上限。实测取值 3072~12800（1024 的整数倍），源码的
    /// EQUIPMENT_WARE_MAX = 50000 是硬上限，不是表里的典型值。
    pub durability_max: i32,
    pub identify_cost: i32,
    /// 套装 ID；0 表示不属任何套装。实测 490 行里 64 行有套装。
    pub suit_id: i32,
    /// 外观部件槽位号（0..32）。-1 表示这件装备不上身（首饰、材料那 144 件）。
    pub part_id: i32,
    /// 男性角色穿上后的展示模型 ID（表里第 2 行说明叫 `AniID1_m_show`）。
    pub male_show_model: i32,
    /// 女性角色穿上后的展示模型 ID（表里第 2 行说明叫 `AniID1_w_show`）。
    pub female_show_model: i32,
    /// 「使用职业」：0 = 通用（45 件），1~4 = 战士 / 法师 / 幻师 / 暗巫，5 = 全表仅 1 件（109 级神器）。
    ///
    /// 「使用种族」整列为空，不做校验。
    pub required_job: u8,
}

impl EquipProp {
    /// 这个职业能不能穿。
    ///
    /// 0（通用）和 5（那件神器，语义未定）一律放行；1~4 必须与角色职业相同。
    pub fn job_allowed(&self, job: u32) -> bool {
        self.required_job == 0 || self.required_job == 5 || u32::from(self.required_job) == job
    }
}

/// 药品的作用数值（Medicament.cse 第 28 列之后）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MedicaProp {
    /// 使用次数；0 表示无限。
    pub use_count: i32,
    /// 作用 ID（reactid），药品子类的具体效果索引。
    pub react_id: i32,
    /// 配方 ID。
    pub recipe_id: i32,
}

/// 四张表合并后的物品总表，按 goods_id 索引。
#[derive(Debug, Default)]
pub struct GoodsTable {
    props: BTreeMap<i32, GoodsProp>,
}

/// 四张表各自的文件名与它承载的大类。
const SOURCES: [(&str, u8); 4] = [
    ("Equipment.cse", GOODS_CLASS_EQUIPMENT),
    ("Medicament.cse", GOODS_CLASS_MEDICAMENT),
    ("Valuables.cse", GOODS_CLASS_MATERIEL),
    // Warrant.cse 的「物品类」列实测填的是 3（凭证 = 物资），所以要按列取值，
    // expected_class 只在缺列时兜底。
    ("Warrant.cse", GOODS_CLASS_MATERIEL),
];

impl GoodsTable {
    /// 从已加载的脚本仓库建表。缺表不算错误，只是少一批物品。
    pub fn from_scripts(scripts: &ScriptTables) -> Self {
        let mut table = Self::default();
        for (file_name, expected_class) in SOURCES {
            if let Some(parsed) = scripts.table(file_name) {
                table.load(file_name, parsed, expected_class);
            }
        }
        table
    }

    /// 装入一张表。goods_id 重复时后装的覆盖先装的（原厂也是后配置生效）。
    pub fn load(&mut self, file_name: &str, table: &Table, expected_class: u8) {
        let _ = file_name;
        for row in 0..table.row_count() {
            let Some(goods_id) = table.numeric(row, "物品ID") else {
                continue;
            };
            if goods_id <= 0 {
                continue;
            }
            let mut prop = GoodsProp {
                goods_id: goods_id as i32,
                name: text(table, row, "名字"),
                class: number(table, row, "物品类").unwrap_or(expected_class as i64) as u8,
                sub_class: number(table, row, "物品小类").unwrap_or(0) as u16,
                level: number(table, row, "使用等级").unwrap_or(0) as u16,
                weight: number(table, row, "物品重量").unwrap_or(0) as i32,
                pile_max: number(table, row, "叠放数量").unwrap_or(0) as i32,
                buy_price: number(table, row, "买入基础价格").unwrap_or(0) as i32,
                sell_price: number(table, row, "卖出基础价格").unwrap_or(0) as i32,
                max_count: number(table, row, "拥有最多个数").unwrap_or(0) as i32,
                grade: number(table, row, "基础物品档次").unwrap_or(0) as i32,
                shortcut_ok: number(table, row, "能否放快捷栏").unwrap_or(0) != 0,
                bind_flags: number(table, row, "绑定标志位").unwrap_or(0) as u8,
                config_flags: config_flags(table, row),
                desc: text(table, row, "描述"),
                icon_normal: number(table, row, "物品栏图片_正常").unwrap_or(0) as i32,
                equip: None,
                medica: None,
            };
            if prop.class == GOODS_CLASS_EQUIPMENT {
                prop.equip = Some(equip_prop(table, row));
            } else if prop.class == GOODS_CLASS_MEDICAMENT {
                prop.medica = Some(medica_prop(table, row));
            }
            self.props.insert(prop.goods_id, prop);
        }
    }

    /// 直接塞一条（测试与 GM 调试用）。同 `goods_id` 已存在时覆盖。
    pub fn insert(&mut self, prop: GoodsProp) {
        self.props.insert(prop.goods_id, prop);
    }

    pub fn get(&self, goods_id: i32) -> Option<&GoodsProp> {
        self.props.get(&goods_id)
    }

    /// 掉落用：按使用等级区间取候选装备 ID（只取真正的装备，跳过「使用等级 0」的占位行）。
    ///
    /// 返回顺序按 `goods_id` 升序，调用方自己掷点挑一个。
    pub fn equipment_ids_in_level_range(&self, low_level: i32, high_level: i32) -> Vec<i32> {
        self.props
            .values()
            .filter(|prop| prop.class == GOODS_CLASS_EQUIPMENT)
            .filter(|prop| {
                let level = i32::from(prop.level);
                level > 0 && level >= low_level && level <= high_level
            })
            .map(|prop| prop.goods_id)
            .collect()
    }

    pub fn len(&self) -> usize {
        self.props.len()
    }

    pub fn is_empty(&self) -> bool {
        self.props.is_empty()
    }

    /// 按大类统计，启动日志用。
    pub fn count_by_class(&self) -> [usize; 5] {
        let mut counts = [0usize; 5];
        for prop in self.props.values() {
            let index = prop.class as usize;
            if index < counts.len() {
                counts[index] += 1;
            }
        }
        counts
    }
}

fn text(table: &Table, row: usize, column: &str) -> String {
    table.cell(row, column).unwrap_or_default().trim().to_string()
}

fn number(table: &Table, row: usize, column: &str) -> Option<i64> {
    let cell = table.cell(row, column)?.trim();
    if cell.is_empty() {
        return Some(0);
    }
    cell.parse().ok()
}

/// 「获取绑定」「使用绑定」两列合成 EGoods_Config 位。
///
/// 原厂这两列是 0/1 开关，分别对应「获得后不可交易」与「装备后不可交易」。
fn config_flags(table: &Table, row: usize) -> u32 {
    let mut flags = 0u32;
    if number(table, row, "获取绑定").unwrap_or(0) != 0 {
        flags |= GOODS_CONFIG_HBIND;
    }
    if number(table, row, "使用绑定").unwrap_or(0) != 0 {
        flags |= GOODS_CONFIG_EBIND;
    }
    flags
}

fn equip_prop(table: &Table, row: usize) -> EquipProp {
    // 「可装备位置1/2/3」三列，空值与 -1 都表示无效位。
    let positions = [
        position(table, row, "可装备位置1"),
        position(table, row, "可装备位置2"),
        position(table, row, "可装备位置3"),
    ];
    EquipProp {
        kind: number(table, row, "装备种类").unwrap_or(0) as u8,
        positions,
        attack_action: number(table, row, "攻击动作").unwrap_or(0) as i32,
        attack_speed: number(table, row, "攻击速度").unwrap_or(0) as i32,
        damage_min: number(table, row, "增加攻击力最小值").unwrap_or(0) as i32,
        damage_max: number(table, row, "增加攻击力最大值").unwrap_or(0) as i32,
        defense_min: number(table, row, "增加防御力最小值").unwrap_or(0) as i32,
        defense_max: number(table, row, "增加防御力最大值").unwrap_or(0) as i32,
        magic_attack_min: number(table, row, "增加法术攻击力最小值").unwrap_or(0) as i32,
        magic_attack_max: number(table, row, "增加法术攻击力最大值").unwrap_or(0) as i32,
        magic_defense_min: number(table, row, "增加法术防御力最小值").unwrap_or(0) as i32,
        magic_defense_max: number(table, row, "增加法术防御力最大值").unwrap_or(0) as i32,
        durability_max: number(table, row, "最大耐久上限").unwrap_or(0) as i32,
        identify_cost: number(table, row, "鉴定费用").unwrap_or(0) as i32,
        suit_id: number(table, row, "套装ID").unwrap_or(0) as i32,
        // 「部件ID」在表头出现 5 次，第一个（第 47 列）就是上身槽位号，
        // column_index 取第一个正合用。
        part_id: number(table, row, "部件ID").unwrap_or(-1) as i32,
        // 「男外形1」「女外形1」也各出现 2 次：第 48/49 列是动画用的 AniID1_m/AniID1_w，
        // 第 60/61 列才是展示用的 AniID1_m_show/AniID1_w_show。列名重名没法区分，
        // 改用第 2 行说明行的英文名定位 —— column_index 在第一行查不到时会退到第二行。
        male_show_model: number(table, row, "AniID1_m_show").unwrap_or(0) as i32,
        female_show_model: number(table, row, "AniID1_w_show").unwrap_or(0) as i32,
        required_job: number(table, row, "使用职业").unwrap_or(0) as u8,
    }
}

fn medica_prop(table: &Table, row: usize) -> MedicaProp {
    MedicaProp {
        use_count: number(table, row, "使用次数").unwrap_or(0) as i32,
        react_id: number(table, row, "作用id").unwrap_or(0) as i32,
        recipe_id: number(table, row, "配方ID").unwrap_or(0) as i32,
    }
}

/// 读一个装备位：空串和 -1 都归一成 -1。
fn position(table: &Table, row: usize, column: &str) -> i8 {
    match number(table, row, column) {
        Some(value) if (0..=127).contains(&value) => value as i8,
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hx2_proto::goods::{equip_kind_purpose, EQUIP_PURPOSE_ARMOUR};
    use std::path::Path;

    fn real_scripts() -> Option<ScriptTables> {
        let directory = Path::new("../../data/Scp");
        if !directory.is_dir() {
            return None;
        }
        Some(ScriptTables::load_directory(directory))
    }

    #[test]
    fn loads_four_item_tables_from_the_real_data_directory() {
        let Some(scripts) = real_scripts() else {
            eprintln!("跳过：找不到 ../../data/Scp");
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        assert!(!table.is_empty(), "四张物品表应当至少装进一批");

        // 期望值是「四张表按物品ID 去重后的条数」，由同一批脚本现算。
        // 客户端换表时这个数字必然跟着变，所以不能写死；这里要验证的是
        // GoodsTable::load 没丢行、没把同一个 ID 当成两条。
        let expected = ["Equipment.cse", "Medicament.cse", "Warrant.cse", "Valuables.cse"]
            .iter()
            .filter_map(|name| scripts.table(name))
            .flat_map(|parsed| {
                (0..parsed.row_count())
                    .filter_map(move |row| parsed.numeric(row, "物品ID"))
            })
            .filter(|goods_id| *goods_id > 0)
            .collect::<std::collections::BTreeSet<i64>>()
            .len();
        assert_eq!(table.len(), expected, "物品总数与四张表去重后的行数要对上");

        let counts = table.count_by_class();
        assert_eq!(
            counts[1] + counts[2] + counts[3] + counts[4],
            table.len(),
            "装备/药品/物资/元宝四类之和必须等于总数，不等说明「物品类」列有脏值"
        );
        assert!(
            counts[1] > 0 && counts[2] > 0 && counts[3] > 0 && counts[4] > 0,
            "四张表都要装进内容：{counts:?}"
        );
    }

    #[test]
    fn first_equipment_row_matches_the_raw_table() {
        let Some(scripts) = real_scripts() else {
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        let helmet = table.get(1).expect("1 号物品异兽盔应当存在");
        assert_eq!(helmet.name, "异兽盔");
        assert_eq!(helmet.class, GOODS_CLASS_EQUIPMENT);
        assert_eq!(helmet.sub_class, 1);
        assert_eq!(helmet.level, 11);
        assert_eq!(helmet.pile_max, 1);
        assert_eq!(helmet.buy_price, 650);
        assert_eq!(helmet.sell_price, 490);
        assert!(helmet.shortcut_ok);
        assert_eq!(
            helmet.config_flags & (GOODS_CONFIG_HBIND | GOODS_CONFIG_EBIND),
            0
        );

        let equip = helmet.equip.as_ref().expect("装备行必须带 equip 视图");
        assert_eq!(equip.kind, 1, "异兽盔的装备种类");
        // 位置列：0 / -1 / -1（头部）
        assert_eq!(equip.positions, [0, -1, -1]);
        // 列对齐验证：「增加防御力最小/最大」15/20、「最大耐久上限」3584。
        assert_eq!(equip.defense_min, 15);
        assert_eq!(equip.defense_max, 20);
        assert_eq!(equip.magic_defense_min, 11);
        assert_eq!(equip.magic_defense_max, 15);
        assert_eq!(equip.durability_max, 3584);
        assert_eq!(equip.suit_id, 0, "异兽盔不属于套装");
        // 外观三列：部件槽 0（头部）、AniID1_m_show 3318、AniID1_w_show 3583。
        assert_eq!(equip.part_id, 0, "异兽盔的部件槽位");
        assert_eq!(equip.male_show_model, 3318);
        assert_eq!(equip.female_show_model, 3583);
        // 头盔（kind 1）按 ST_Equip_Purpose_Table 归到防具（purpose 2）。
        assert_eq!(equip_kind_purpose(equip.kind), Some(EQUIP_PURPOSE_ARMOUR));
    }

    /// 选角界面裸体那件事的回归测试：新手装三件必须带出正确的槽位与模型 ID。
    ///
    /// 部件槽 2 衣服 / 4 裙 / 18 武器，正好是客户端 32 个外观 u32 里三个不同的格子。
    #[test]
    fn starter_equipment_carries_appearance_models() {
        let Some(scripts) = real_scripts() else {
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        let cases = [
            (1900, "皮褂", 2, 3352, 3617),
            (1901, "皮裙", 4, 3386, 3651),
            (1902, "石刀", 18, 5005, 5041),
        ];
        for (goods_id, name, part_id, male, female) in cases {
            let prop = table.get(goods_id).expect("新手装应当存在");
            assert_eq!(prop.name, name);
            let equip = prop.equip.as_ref().expect("新手装都是装备");
            assert_eq!(equip.part_id, part_id, "{goods_id} 的部件槽");
            assert_eq!(equip.male_show_model, male, "{goods_id} 的男外形");
            assert_eq!(equip.female_show_model, female, "{goods_id} 的女外形");
        }

        // 首饰那 144 件部件槽是 -1，拼外观时必须被跳过，否则会写进 appearance[-1]。
        let part_ids = (1..=10000)
            .filter_map(|goods_id| table.get(goods_id))
            .filter_map(|prop| prop.equip.as_ref())
            .map(|equip| equip.part_id)
            .collect::<Vec<_>>();
        assert!(
            part_ids.iter().any(|part| *part == -1),
            "应当存在不上身的装备"
        );
        assert!(
            part_ids.iter().all(|part| (-1..32).contains(part)),
            "部件槽必须落在 -1..32，越界会写坏 appearance 数组"
        );
    }

    #[test]
    fn medicament_row_keeps_react_and_recipe_ids() {
        let Some(scripts) = real_scripts() else {
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        let gold = table.get(3004).expect("3004 金元宝");
        assert_eq!(gold.name, "金元宝");
        assert_eq!(gold.class, GOODS_CLASS_MEDICAMENT);
        let medica = gold.medica.as_ref().expect("药品行必须带 medica 视图");
        assert_eq!(medica.use_count, 1);
        assert_eq!(medica.react_id, 3004);
    }

    #[test]
    fn valuables_are_classed_by_their_own_column() {
        let Some(scripts) = real_scripts() else {
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        // 3000 金币：物品类列写的是 4（元宝），不是文件名的估值类
        let coin = table.get(3000).expect("3000 金币");
        assert_eq!(coin.class, 4);
        assert_eq!(coin.name, "金币");
        // 1912 锄头：物品类 3（凭证），来源 Warrant.cse
        let hoe = table.get(1912).expect("1912 锄头");
        assert_eq!(hoe.class, GOODS_CLASS_MATERIEL);
    }

    #[test]
    fn missing_tables_yield_an_empty_registry() {
        let scripts = ScriptTables::load_directory(Path::new("C:/definitely/not/here"));
        let table = GoodsTable::from_scripts(&scripts);
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
        assert!(table.get(1).is_none());
    }

    #[test]
    fn equipment_level_range_skips_placeholder_rows() {
        let Some(scripts) = real_scripts() else {
            return;
        };
        let table = GoodsTable::from_scripts(&scripts);
        let low = 18;
        let high = 22;
        let candidates = table.equipment_ids_in_level_range(low, high);
        assert!(!candidates.is_empty(), "18~22 级应当有装备可掉");
        for goods_id in &candidates {
            let prop = table.get(*goods_id).expect("候选 ID 必须能在表里查到");
            assert_eq!(prop.class, GOODS_CLASS_EQUIPMENT);
            let level = i32::from(prop.level);
            assert!(
                (low..=high).contains(&level),
                "{} 的使用等级 {level} 不在 {low}~{high}",
                prop.name
            );
        }

        // 「使用等级 0」是表里的占位行（7 档有 66 行），掉落不能把它们当候选。
        // 取真表里最低的非空等级，确认候选的等级都等于它（没有 0 级占位行混进来）。
        let lowest_level = (1..=119)
            .find(|level| !table.equipment_ids_in_level_range(*level, *level).is_empty())
            .expect("真装备表里应当至少有一个可掉落等级");
        let lowest = table.equipment_ids_in_level_range(lowest_level, lowest_level);
        assert!(!lowest.is_empty());
        for goods_id in &lowest {
            assert_eq!(i32::from(table.get(*goods_id).unwrap().level), lowest_level);
        }
    }
}
