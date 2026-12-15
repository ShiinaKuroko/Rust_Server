//! 表格脚本解析（`.cse` / `.csv`）。
//!
//! 对应 `SrcKernel/ResMgr/ScriptAdapterCSV.cpp`。约定：
//!
//! - 第 1 行英文列名，第 2 行中文列名，第 3 行起数据；
//! - 首行含 `,` 用逗号分隔，否则用空格分隔；
//! - 字段可被双引号包裹，`""` 是字段内的字面双引号，引号内允许真换行。
//!
//! 业务侧按列号取值（`PetServer/ConfigLoader.cpp:48-90`），本模块同时提供按列名查，
//! 因为发布表的列顺序与 2009 源码对不上，按名字更稳。

use std::fmt;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Table {
    pub delimiter: char,
    pub columns: Vec<String>,
    pub localized: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub cells: Vec<String>,
}

impl TableRow {
    pub fn get(&self, index: usize) -> Option<&str> {
        self.cells.get(index).map(String::as_str)
    }
}

impl Table {
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// 按列名找列号（大小写不敏感，忽略首尾空白）。
    ///
    /// 官方表的表头顺序并不统一：monster.cse 是「英文在前、中文在后」，
    /// actorexp.cse / ExpDegression.cse 反过来是「中文在前、英文在后」，
    /// Equipment.cse 那一族则两行都是中文（第二行是列说明）。
    /// 所以两行都要查。
    pub fn column_index(&self, name: &str) -> Option<usize> {
        let wanted = name.trim();
        self.columns
            .iter()
            .position(|column| column.trim().eq_ignore_ascii_case(wanted))
            .or_else(|| {
                self.localized
                    .iter()
                    .position(|column| column.trim().eq_ignore_ascii_case(wanted))
            })
    }

    /// 按列名取某个单元格。
    pub fn cell(&self, row: usize, column: &str) -> Option<&str> {
        let index = self.column_index(column)?;
        self.rows.get(row)?.get(index)
    }

    pub fn numeric(&self, row: usize, column: &str) -> Option<i64> {
        self.cell(row, column)?.trim().parse().ok()
    }

    /// 按某个数值列的值找第一行（官方表几乎都是第一列放 ID）。
    ///
    /// 同一 ID 出现多行时官方语义是「第一行有效」（monster.cse 的四只信仰之柱
    /// 就是重复 ID），所以这里取第一次命中。
    pub fn row_by_numeric(&self, column: &str, value: i64) -> Option<&TableRow> {
        let index = self.column_index(column)?;
        self.rows.iter().find(|row| {
            row.get(index)
                .is_some_and(|cell| cell.trim().parse::<i64>() == Ok(value))
        })
    }
}

/// 解析整份表格文本。
pub fn parse(text: &str) -> Result<Table, TableError> {
    // Excel / Python 的 utf-8-sig 会在文件头留 BOM，它不算空白也 trim 不掉，
    // 会让第一列列名变成 "\ufeffmap_id"，按列名取值整张表读成 0 条。
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let delimiter = detect_delimiter(text);
    let mut records = split_records(text, delimiter);

    // 去掉文件尾的空记录（换行会产生一条全空）。
    while records
        .last()
        .is_some_and(|record| record.len() == 1 && record[0].trim().is_empty())
    {
        records.pop();
    }

    if records.len() < 2 {
        return Err(TableError::MissingHeader {
            records: records.len(),
        });
    }

    let columns = records.remove(0);
    let mut localized = records.remove(0);

    // 第二行只是给人看的说明行，缺列不影响按第一行取列名。
    // 2026-11-23 与客户端对齐后的 Medicament.cse 就是第 1 行 30 列、第 2 行 29 列，
    // 早先这里要求两行等长会整张表判失败（药品表 0 条 → 客户端建不出物品）。
    localized.resize(columns.len(), String::new());

    let rows = records
        .into_iter()
        .map(|cells| TableRow { cells })
        .collect::<Vec<_>>();

    // 列数不齐在官方表里确实存在（尾部补空列），只检查有没有超出的。
    if let Some(row) = rows
        .iter()
        .position(|row| row.cells.len() > columns.len() + 1)
    {
        return Err(TableError::RowTooWide {
            row: row + 3,
            cells: rows[row].cells.len(),
            columns: columns.len(),
        });
    }

    Ok(Table {
        delimiter,
        columns,
        localized,
        rows,
    })
}

fn detect_delimiter(text: &str) -> char {
    let first_line = text.lines().next().unwrap_or("");
    if first_line.contains(',') {
        ','
    } else {
        ' '
    }
}

/// 按分隔符切记录，处理双引号包裹与引号内换行。
fn split_records(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if in_quotes {
            match character {
                '"' => {
                    if characters.peek() == Some(&'"') {
                        characters.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                other => field.push(other),
            }
            continue;
        }

        match character {
            '"' => in_quotes = true,
            '\r' => {}
            '\n' => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            other if other == delimiter => {
                record.push(std::mem::take(&mut field));
            }
            other => field.push(other),
        }
    }

    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    records
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    MissingHeader { records: usize },
    HeaderMismatch { columns: usize, localized: usize },
    RowTooWide { row: usize, cells: usize, columns: usize },
}

impl fmt::Display for TableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::MissingHeader { records } => {
                write!(formatter, "表格至少要有列名和中文列名两行，实际 {records} 行")
            }
            TableError::HeaderMismatch { columns, localized } => write!(
                formatter,
                "英文列名 {columns} 列、中文列名 {localized} 列，对不上"
            ),
            TableError::RowTooWide {
                row,
                cells,
                columns,
            } => write!(
                formatter,
                "第 {row} 行有 {cells} 个字段，超出表头的 {columns} 列"
            ),
        }
    }
}

impl std::error::Error for TableError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_english_and_localized_headers() {
        let text = "Name,ID,level\n名称,编号,等级\n干枯树妖,1,21\n熊怪,2,21\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.delimiter, ',');
        assert_eq!(table.columns, vec!["Name", "ID", "level"]);
        assert_eq!(table.localized, vec!["名称", "编号", "等级"]);
        assert_eq!(table.row_count(), 2);
        assert_eq!(table.cell(0, "Name"), Some("干枯树妖"));
        assert_eq!(table.numeric(1, "level"), Some(21));
    }

    #[test]
    fn detects_space_delimited_tables() {
        let text = "ID Name level\n编号 名称 等级\n1 树妖 21\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.delimiter, ' ');
        assert_eq!(table.cell(0, "Name"), Some("树妖"));
    }

    #[test]
    fn quoted_field_keeps_delimiter_and_quotes() {
        let text = "ID,Text\n编号,文本\n1,\"a,b\"\n2,\"say \"\"hi\"\"\"\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.cell(0, "Text"), Some("a,b"));
        assert_eq!(table.cell(1, "Text"), Some("say \"hi\""));
    }

    #[test]
    fn quoted_field_may_span_lines() {
        let text = "ID,Text\n编号,文本\n1,\"line1\nline2\"\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.row_count(), 1);
        assert_eq!(table.cell(0, "Text"), Some("line1\nline2"));
    }

    #[test]
    fn empty_trailing_fields_are_preserved() {
        let text = "A,B,C\n甲,乙,丙\n1,2,\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.rows[0].cells.len(), 3);
        assert_eq!(table.cell(0, "C"), Some(""));
    }

    #[test]
    fn header_only_table_is_an_error() {
        let error = parse("A,B\n").expect_err("只有一行表头应当报错");
        assert!(matches!(error, TableError::MissingHeader { records: 1 }));
    }

    #[test]
    fn short_localized_header_is_padded_not_rejected() {
        // 真实案例：与客户端对齐后的 Medicament.cse 第 1 行 30 列、第 2 行 29 列。
        let table = parse("A,B,C\n甲,乙\n1,2,3\n").expect("说明行短一列不该整表失败");
        assert_eq!(table.column_count(), 3);
        assert_eq!(table.localized.len(), 3, "说明行要补齐到与第一行等宽");
        assert_eq!(table.cell(0, "A"), Some("1"));
        assert_eq!(table.cell(0, "C"), Some("3"));
    }

    #[test]
    fn long_localized_header_is_truncated_not_rejected() {
        let table = parse("A,B\n甲,乙,丙\n1,2\n").expect("说明行多一列不该整表失败");
        assert_eq!(table.column_count(), 2);
        assert_eq!(table.localized.len(), 2);
        assert_eq!(table.cell(0, "B"), Some("2"));
    }

    #[test]
    fn row_by_numeric_takes_the_first_match() {
        let text = "ID,Name\n编号,名称\n1,甲\n2,乙\n2,丙\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(
            table.row_by_numeric("ID", 2).and_then(|row| row.get(1)),
            Some("乙")
        );
        assert!(table.row_by_numeric("ID", 9).is_none());
    }

    #[test]
    fn column_index_falls_back_to_localized_row() {
        // actorexp.cse 的真实表头顺序：中文在前、英文在后。
        let text = "序号,等级,经验值\nNO,Level,Exp\n1,0,0\n";
        let table = parse(text).expect("解析失败");
        assert_eq!(table.column_index("Level"), Some(1));
        assert_eq!(table.numeric(0, "Exp"), Some(0));
        assert_eq!(table.cell(0, "等级"), Some("0"));
    }
}
