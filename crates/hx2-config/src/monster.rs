//! 怪物表（`scp/monster.cse`）。
//!
//! 46 列的宽表，服务端只取进图/战斗用得上的那几列。按**列名**取而不是按列号：
//! 官方新版表与 2009 源码的列顺序并不一致（`ConfigActorProp` 那类按列号读的代码
//! 是历史包袱），列名才是稳定的。

use crate::table::Table;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MonsterTemplate {
    pub id: i32,
    pub name: String,
    pub level: i32,
    pub hp: i32,
    pub mp: i32,
    pub exp: i32,
    pub move_speed: i32,
    pub attack_speed: i32,
    pub min_damage: i32,
    pub max_damage: i32,
    pub min_defend: i32,
    pub max_defend: i32,
    /// `minmagdam` / `maxmagdam`：法术攻击。
    pub min_magic_damage: i32,
    pub max_magic_damage: i32,
    /// `minmagdefend` / `maxmagdefend`：法术防御。
    pub min_magic_defend: i32,
    pub max_magic_defend: i32,
    /// `fireresist` / `frozenresist` / `lightresist` / `poisonresist`：火 / 冰 / 电 / 暗防御。
    ///
    /// 全表 4,125 只怪里只有 136 只填了（元素怪），其余为 0 —— 0 表示「没单独配」，
    /// 法术伤害回落到 `maxmagdefend`。填了值的怪里 `20000` 是「几乎免疫该系」。
    pub fire_defense: i32,
    pub ice_defense: i32,
    pub lightning_defense: i32,
    pub dark_defense: i32,
    pub phyle: i32,
    pub camp: i32,
    /// `eyeshot`：视野（格）。
    ///
    /// 全表主流是 4 / 6 / 8，功能 NPC（技能导师、驿站车夫、杂货店掌柜）清一色 6，
    /// 北郡训练官是 4。这是服务端判定「能不能交互」的距离，客户端不读它 ——
    /// 之前 NPC 对话硬编码 16 格，玩家隔着半个屏幕也能点开，就是缺这一列
    /// （2026-11-27 用户报「从屏幕左下角都能和右上角的NPC对话」）。
    pub eyeshot: i32,
    /// `Resid`：客户端用来画模型的资源号。
    pub res_id: i32,
}

impl MonsterTemplate {
    /// 按技能属性取守方该用哪一列防御。
    ///
    /// `dam_type` 用技能表的 `Base_DamType`：0 无属性 / 1 物理 / 2 火 / 3 冰 / 4 电 / 5 暗。
    /// 四系里该系为 0 时回落到法术防御；物理与未知识别码走物理防御。
    pub fn defense_against(&self, dam_type: i32) -> i32 {
        match dam_type {
            2 => self.element_or_magic(self.fire_defense),
            3 => self.element_or_magic(self.ice_defense),
            4 => self.element_or_magic(self.lightning_defense),
            5 => self.element_or_magic(self.dark_defense),
            _ => self.max_defend,
        }
    }

    /// 该系没配（0）就用法术防御；配了就用该系自己那一列。
    fn element_or_magic(&self, element: i32) -> i32 {
        if element > 0 {
            element
        } else {
            self.max_magic_defend
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct MonsterTable {
    entries: Vec<MonsterTemplate>,
    by_id: HashMap<i32, usize>,
}

impl MonsterTable {
    pub fn from_table(table: &Table) -> Self {
        let mut entries: Vec<MonsterTemplate> = Vec::with_capacity(table.row_count());
        let mut by_id: HashMap<i32, usize> = HashMap::with_capacity(table.row_count());
        for index in 0..table.row_count() {
            // 没有 ID 的行不要 —— 官方表尾部有空行。
            let Some(id) = table.numeric(index, "ID").and_then(|value| i32::try_from(value).ok())
            else {
                continue;
            };
            // 同 ID 只留第一行：官方表里 5,000,037–5,000,040 这四只「信仰之柱」各重复了一次。
            if by_id.contains_key(&id) {
                continue;
            }
            by_id.insert(id, entries.len());
            entries.push(MonsterTemplate {
                id,
                name: table.cell(index, "Name").unwrap_or_default().to_string(),
                level: numeric(table, index, "level"),
                hp: numeric(table, index, "hp"),
                mp: numeric(table, index, "mp"),
                exp: numeric(table, index, "exp"),
                move_speed: numeric(table, index, "movespeed"),
                attack_speed: numeric(table, index, "attackspeed"),
                min_damage: numeric(table, index, "mindam"),
                max_damage: numeric(table, index, "maxdam"),
                min_defend: numeric(table, index, "mindefend"),
                max_defend: numeric(table, index, "maxdefend"),
                min_magic_damage: numeric(table, index, "minmagdam"),
                max_magic_damage: numeric(table, index, "maxmagdam"),
                min_magic_defend: numeric(table, index, "minmagdefend"),
                max_magic_defend: numeric(table, index, "maxmagdefend"),
                fire_defense: numeric(table, index, "fireresist"),
                ice_defense: numeric(table, index, "frozenresist"),
                lightning_defense: numeric(table, index, "lightresist"),
                dark_defense: numeric(table, index, "poisonresist"),
                phyle: numeric(table, index, "phyle"),
                camp: numeric(table, index, "camp"),
                eyeshot: numeric(table, index, "eyeshot"),
                res_id: numeric(table, index, "Resid"),
            });
        }

        Self { entries, by_id }
    }

    pub fn get(&self, id: i32) -> Option<&MonsterTemplate> {
        self.by_id
            .get(&id)
            .and_then(|index| self.entries.get(*index))
    }

    pub fn iter(&self) -> impl Iterator<Item = &MonsterTemplate> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn numeric(table: &Table, row: usize, column: &str) -> i32 {
    table
        .numeric(row, column)
        .and_then(|value| i32::try_from(value).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;

    #[test]
    fn reads_rows_by_column_name() {
        let text = "Name,ID,level,hp,mp,exp,movespeed,attackspeed,view,Resid\n\
                   名称,编号,等级,生命值,魔法值,经验值,移动速度,攻击速度,视野,怪物图包\n\
                   干枯树妖,1,21,1111,405,79,2,4,4,11496\n\
                   熊怪,2,21,1111,405,79,2,4,4,28745\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);

        assert_eq!(monsters.len(), 2);
        let tree = monsters.get(1).expect("id=1 应当存在");
        assert_eq!(tree.name, "干枯树妖");
        assert_eq!(tree.level, 21);
        assert_eq!(tree.hp, 1111);
        assert_eq!(tree.exp, 79);
        assert_eq!(tree.move_speed, 2);
        assert_eq!(tree.res_id, 11496);
    }

    #[test]
    fn row_without_id_is_skipped() {
        let text = "Name,ID,hp\n名称,编号,生命值\n无编号,,100\n有编号,7,200\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);
        assert_eq!(monsters.len(), 1);
        assert_eq!(monsters.get(7).map(|monster| monster.hp), Some(200));
    }

    #[test]
    fn reads_magic_attack_and_defense() {
        let text = "Name,ID,level,hp,mindam,maxdam,minmagdam,maxmagdam,mindefend,maxdefend,minmagdefend,maxmagdefend\n                   名称,编号,等级,生命值,最小攻击,最大攻击,最小法攻,最大法攻,最小防御,最大防御,最小法防,最大法防\n                   炎灵兽,20022,115,11496,1797,1797,1797,1797,3652,3652,3652,3652\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);
        let beast = monsters.get(20022).expect("炎灵兽");
        assert_eq!(beast.min_magic_damage, 1797);
        assert_eq!(beast.max_magic_defend, 3652);
    }

    #[test]
    fn reads_elemental_defenses() {
        let text = "Name,ID,level,maxdefend,maxmagdefend,fireresist,frozenresist,lightresist,poisonresist\n\
                   名称,编号,等级,最大防御,最大法防,火防御,冰防御,电防御,暗防御\n\
                   翎羽,1,96,3167,1150,1754,20000,20000,1754\n\
                   干枯树妖,2,21,538,544,0,0,0,0\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);
        let feather = monsters.get(1).expect("翎羽");
        assert_eq!(feather.fire_defense, 1754);
        assert_eq!(feather.lightning_defense, 20000);
        assert_eq!(feather.defense_against(2), 1754);
        assert_eq!(feather.defense_against(4), 20000);
        assert_eq!(feather.defense_against(1), 3167);
    }

    #[test]
    fn zero_element_falls_back_to_magic_defense() {
        let text = "Name,ID,level,maxdefend,maxmagdefend,fireresist\n\
                   名称,编号,等级,最大防御,最大法防,火防御\n\
                   干枯树妖,2,21,538,544,0\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);
        let tree = monsters.get(2).expect("干枯树妖");
        assert_eq!(tree.defense_against(2), 544);
        assert_eq!(tree.defense_against(5), 544);
    }

    #[test]
    fn blank_numeric_cells_become_zero() {
        let text = "Name,ID,hp\n名称,编号,生命值\n空血,3,\n";
        let parsed = table::parse(text).expect("解析失败");
        let monsters = MonsterTable::from_table(&parsed);
        assert_eq!(monsters.get(3).map(|monster| monster.hp), Some(0));
    }
}
