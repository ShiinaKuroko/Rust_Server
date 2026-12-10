//! 静态资产仓库：把 `server/data/Scp/` 下所有明文脚本一次装进内存。
//!
//! 官方表只有两种文法（`.cse` / `.csv` 表格、`.res` / `.scp` 对象树），但语义散在几十张表里。
//! 服务端只对少数几张（地图、怪物、刷怪点）需要强类型视图，其余按需现查更划算 ——
//! 所以这里存通用表示，业务侧按文件名取，再自己走 [`Table`] / [`ResObject`] 的查询接口。
//!
//! 单个文件加载失败只记进 [`ScriptTables::failures`]，不阻塞启动：官方表里确实有
//! 格式不规整的（只有一行中文表头的 `Head.cse`、纯二进制的 `Framesort.dat` 之类），
//! 一张坏表不该让整个服务端起不来。

use std::collections::BTreeMap;
use std::path::Path;

use crate::res::{self, ResObject};
use crate::table::{self, Table};

/// 一份脚本文件解析出来的东西。
#[derive(Debug)]
pub enum ScriptFile {
    /// `.cse` 表格。
    Table(Table),
    /// `.res` / `.scp` 对象树。
    Objects(ResObject),
}

impl ScriptFile {
    pub fn as_table(&self) -> Option<&Table> {
        match self {
            ScriptFile::Table(table) => Some(table),
            ScriptFile::Objects(_) => None,
        }
    }

    pub fn as_objects(&self) -> Option<&ResObject> {
        match self {
            ScriptFile::Objects(objects) => Some(objects),
            ScriptFile::Table(_) => None,
        }
    }
}

/// 按扩展名分派解析器：`.cse` / `.csv` 走表格，`.res` 走对象树。
fn parse_by_extension(path: &Path, text: &str) -> Result<ScriptFile, String> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension == "cse" || extension == "csv" {
        table::parse(text)
            .map(ScriptFile::Table)
            .map_err(|error| error.to_string())
    } else {
        res::parse(text)
            .map(ScriptFile::Objects)
            .map_err(|error| error.to_string())
    }
}

/// 一个目录里的全部静态资产。
#[derive(Debug, Default)]
pub struct ScriptTables {
    files: BTreeMap<String, ScriptFile>,
    failures: Vec<(String, String)>,
}

impl ScriptTables {
    /// 扫目录：`.cse` / `.csv` 按表格解析，`.res` 按对象树解析，其余扩展名忽略。
    ///
    /// 目录读不到时返回空表（服务端可以没有静态资产启动，只是没内容可发）。
    pub fn load_directory(directory: &Path) -> Self {
        let mut tables = Self::default();
        tables.absorb(directory, u64::MAX, false);
        tables
    }

    /// 追加一个目录里的脚本，不覆盖已装的文件。
    ///
    /// 顶层 `server/data/Scp/` 是官方表；客户端独有、服务端原来没有的 56 张放在
    /// `server/data/Scp/client/`，用这个入口装进来。
    ///
    /// `max_bytes` 之上的文件**跳过不装**，跳过的文件名从返回值交给调用方打日志。
    /// 目前唯一被跳过的是 `2bf9c166_xiuyan_goods.cse`（12 MB / 38,500 行修验配方）：
    /// 装进内存只为了让服务端能查一张还没实现的表，不值得占启动时间和常驻内存；
    /// 要用时走 `ScriptTables::load_file` 单独读。
    pub fn load_extra(&mut self, directory: &Path, max_bytes: u64) -> Vec<String> {
        self.absorb(directory, max_bytes, true)
    }

    /// 按路径单独读一张脚本，装不进仓库（大表按需读，读完由调用方持有）。
    pub fn load_file(path: &Path) -> Result<ScriptFile, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        parse_by_extension(path, &text)
    }

    fn absorb(&mut self, directory: &Path, max_bytes: u64, collect_skipped: bool) -> Vec<String> {
        let mut skipped = Vec::new();
        let entries = match std::fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(_) => return skipped,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let extension = path
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            // `.csv` 与 `.cse` 同一文法（两行表头 + 分隔符），只是我们自己导入的表用了 csv 后缀。
            let is_table = extension == "cse" || extension == "csv";
            let is_objects = extension == "res";
            if !is_table && !is_objects {
                continue;
            }
            if path
                .metadata()
                .map(|metadata| metadata.len() > max_bytes)
                .unwrap_or(false)
            {
                if collect_skipped {
                    skipped.push(name.to_string());
                }
                continue;
            }
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    self.failures.push((name.to_string(), error.to_string()));
                    continue;
                }
            };
            match parse_by_extension(&path, &text) {
                Ok(file) => {
                    self.files.insert(name.to_string(), file);
                }
                Err(message) => self.failures.push((name.to_string(), message)),
            }
        }

        skipped
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// 按文件名取一份脚本（含扩展名，区分大小写，名字就是磁盘上的名字）。
    pub fn get(&self, name: &str) -> Option<&ScriptFile> {
        self.files.get(name)
    }

    /// 按文件名取表格（`.cse` / `.csv`）。
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.get(name)?.as_table()
    }

    /// 按文件名取对象树（`.res` / `.scp`）。
    pub fn objects(&self, name: &str) -> Option<&ResObject> {
        self.get(name)?.as_objects()
    }

    /// 已加载的文件名，字典序。
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// 解析失败的文件与原因，用来在启动日志里提示「哪张表没读进来」。
    pub fn failures(&self) -> &[(String, String)] {
        &self.failures
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_directory_is_an_empty_registry() {
        let tables = ScriptTables::load_directory(Path::new("C:/definitely/not/here"));
        assert!(tables.is_empty());
        assert_eq!(tables.len(), 0);
        assert!(tables.failures().is_empty());
    }
}
