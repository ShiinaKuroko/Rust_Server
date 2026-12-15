//! 极简 HTML 模板引擎 + 热重载。
//!
//! 游戏内所有面板（坐骑、GM、NPC 对话）的 HTML 都从 `server/data/html/` 读，
//! 不在 Rust 里拼字符串。改文案 / 调布局只改文件，不用重新编译；文件改了存盘就生效。
//!
//! ## 目录怎么放（**必须遵守**）
//!
//! 一个面板一个子目录，**不许平铺在根下**。模板会长到几十个，根下堆 `mount_panel`、
//! `gm_panel`、`npc_dialog` 这种前缀文件，过两个月没人分得清哪些是一伙的。
//!
//!     server/data/html/
//!       mount/            骑乘面板：panel / no_mount / skills / seal_confirm / seal_result
//!       gm/               GM 面板
//!       npc/              NPC 对话窗口
//!       common/           多个面板共用的小片段
//!
//! 模板名 = 相对路径去掉 `.html`，用 `/` 分隔：`mount/panel`、`gm/panel`。
//! 目录可以再嵌套（`a/b/c`），引擎递归加载。
//!
//! 新增一个玩家能点开的东西 = 新建一个子目录 + 写页面，再在 Rust 里
//! `state.html.render("你的目录/你的页面", &vars)`。不要往根目录丢文件。
//!
//! ## 语法（只有三种）
//!
//! - `{{名字}}` 插入变量，**自动 HTML 转义**
//! - `{{{名字}}}` 插入变量，不转义（只给确实需要原文的地方用）
//! - `{{if 名字}} … {{else}} … {{endif}}`，`{{ifnot 名字}} … {{endif}}`
//! - `{{for 项 in 列表}} … {{endfor}}`，循环体内用 `{{项.字段}}` 取这一行的字段
//!
//! **条件只认「有没有」**：变量是非空字符串或 true 就算真。不做 `==`、`>`、`&&` 这些，
//! 否则这玩意迟早变成一门没人会写的语言。复杂判断在 Rust 里算成布尔传进来就行。
//!
//! ## 为什么不用 minijinja
//!
//! `hx2-server` 的依赖只有 `encoding_rs` 一个（GBK 编码），项目刻意维持零第三方依赖。
//! 这里需要的能力就是「替换 + 条件 + 循环」，一百多行写完，不值得为它破例。
//!
//! ## 编码
//!
//! 模板文件存 UTF-8（编辑器友好、git diff 可读）。渲染结果是 UTF-8 的 `String`，
//! 由调用方在下发边界用 `encode_gbk` 转一次。模板引擎本身不碰 GBK。
//!
//! ## 出错怎么办
//!
//! 启动时会把目录里所有模板编译一遍，语法错直接 `io::Error`（`main` 里会退出）。
//! 运行期热重载时如果文件被改坏，**保留上一次编译成功的版本**并打一行警告，
//! 不让一个手滑的编辑把线上面板干成白屏。

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::SystemTime;

/// 客户端 HTML 排版规则（实测标定）。面板渲染完必须过一遍 kit::apply_layout，
/// 否则每行缩进只能手写，字号一混就必然对不齐。
pub mod kit;

/// 模板目录。和配置表一样用编译期清单目录定位，从 server/ 或仓库根启动都能找到。
pub const TEMPLATE_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/html");

/// 传给模板的一组变量。
#[derive(Debug, Default, Clone)]
pub struct Vars {
    values: HashMap<String, Value>,
}

#[derive(Debug, Clone)]
enum Value {
    /// 一段文本，`{{}}` 输出时自动转义。
    Text(String),
    /// 布尔开关，只用于 `{{if}}`。
    Flag(bool),
    /// 一个列表，每项是一组字段，给 `{{for}}` 用。
    Rows(Vec<HashMap<String, String>>),
}

impl Vars {
    pub fn new() -> Self {
        Self::default()
    }

    /// 文本变量。数字、名字都走这个。
    pub fn text(mut self, name: &str, value: impl Into<String>) -> Self {
        self.values
            .insert(name.to_string(), Value::Text(value.into()));
        self
    }

    /// 布尔开关。
    pub fn flag(mut self, name: &str, value: bool) -> Self {
        self.values.insert(name.to_string(), Value::Flag(value));
        self
    }

    /// 列表变量，配合 `{{for 项 in 名单}}` 使用。
    pub fn rows(mut self, name: &str, rows: Vec<HashMap<String, String>>) -> Self {
        self.values.insert(name.to_string(), Value::Rows(rows));
        self
    }
}

/// 编译后的节点。
#[derive(Debug, Clone)]
enum Node {
    /// 原样输出的模板文本。
    Literal(String),
    /// `{{名字}}` / `{{{名字}}}`。
    Lookup { name: String, escape: bool },
    /// `{{if}} … {{else}} … {{endif}}`。
    If {
        name: String,
        negate: bool,
        then_body: Vec<Node>,
        else_body: Vec<Node>,
    },
    /// `{{for}} … {{endfor}}`。
    For {
        item: String,
        list: String,
        body: Vec<Node>,
    },
}

/// 一个编译好的模板。
#[derive(Debug, Clone)]
struct Template {
    nodes: Vec<Node>,
}

impl Template {
    fn parse(source: &str) -> Result<Self, String> {
        // 栈帧：每一层分别是根 / if / for。
        struct Frame {
            kind: FrameKind,
            body: Vec<Node>,
        }
        enum FrameKind {
            Root,
            If {
                name: String,
                negate: bool,
                else_body: Option<Vec<Node>>,
            },
            For {
                item: String,
                list: String,
            },
        }

        let mut stack = vec![Frame {
            kind: FrameKind::Root,
            body: Vec::new(),
        }];
        let mut rest = source;
        let mut line = 1usize;

        while let Some(start) = rest.find("{{") {
            let literal = &rest[..start];
            if !literal.is_empty() {
                line += literal.matches('\n').count();
                stack
                    .last_mut()
                    .expect("栈底永远是 Root")
                    .body
                    .push(Node::Literal(literal.to_string()));
            }
            // 三花括号 = 不转义。
            let (tag_start, escape) = if rest[start..].starts_with("{{{") {
                (start + 3, false)
            } else {
                (start + 2, true)
            };
            let closing = if escape { "}}" } else { "}}}" };
            let Some(end) = rest[tag_start..].find(closing) else {
                return Err(format!("第 {line} 行的 {{ 没有闭合"));
            };
            let tag = rest[tag_start..tag_start + end].trim().to_string();
            let consumed = tag_start + end + closing.len();
            line += rest[..consumed].matches('\n').count();
            rest = &rest[consumed..];

            if let Some(name) = tag.strip_prefix("ifnot ") {
                stack.push(Frame {
                    kind: FrameKind::If {
                        name: name.trim().to_string(),
                        negate: true,
                        else_body: None,
                    },
                    body: Vec::new(),
                });
            } else if let Some(name) = tag.strip_prefix("if ") {
                stack.push(Frame {
                    kind: FrameKind::If {
                        name: name.trim().to_string(),
                        negate: false,
                        else_body: None,
                    },
                    body: Vec::new(),
                });
            } else if tag == "else" {
                let frame = stack
                    .last_mut()
                    .ok_or_else(|| format!("第 {line} 行：{{else}} 没有对应的 {{if}}"))?;
                match &mut frame.kind {
                    FrameKind::If { else_body, .. } => {
                        else_body.replace(std::mem::take(&mut frame.body));
                    }
                    _ => return Err(format!("第 {line} 行：{{else}} 只能出现在 {{if}} 里")),
                }
            } else if tag == "endif" {
                let frame = stack.pop().ok_or_else(|| format!("第 {line} 行：多余的 {{endif}}"))?;
                let FrameKind::If {
                    name,
                    negate,
                    else_body,
                } = frame.kind
                else {
                    return Err(format!("第 {line} 行：{{endif}} 没有对应的 {{if}}"));
                };
                // 有 {{else}} 时，frame.body 装的是 else 之后的内容，
                // 真正的 then 分支在 else_body 里（{else} 处理时把那时攒的 body 挪了进去）。
                let (then_body, else_body) = match else_body {
                    Some(first_branch) => (first_branch, frame.body),
                    None => (frame.body, Vec::new()),
                };
                let node = Node::If {
                    name,
                    negate,
                    then_body,
                    else_body,
                };
                stack
                    .last_mut()
                    .expect("栈底永远是 Root")
                    .body
                    .push(node);
            } else if let Some(rest_of_tag) = tag.strip_prefix("for ") {
                let Some((item, list)) = rest_of_tag.split_once(" in ") else {
                    return Err(format!("第 {line} 行：{{{{for}}}} 要写成 {{{{for 项 in 列表}}}}"));
                };
                stack.push(Frame {
                    kind: FrameKind::For {
                        item: item.trim().to_string(),
                        list: list.trim().to_string(),
                    },
                    body: Vec::new(),
                });
            } else if tag == "endfor" {
                let frame = stack.pop().ok_or_else(|| format!("第 {line} 行：多余的 {{endfor}}"))?;
                let FrameKind::For { item, list } = frame.kind else {
                    return Err(format!("第 {line} 行：{{endfor}} 没有对应的 {{for}}"));
                };
                let node = Node::For {
                    item,
                    list,
                    body: frame.body,
                };
                stack
                    .last_mut()
                    .expect("栈底永远是 Root")
                    .body
                    .push(node);
            } else if tag.is_empty() {
                return Err(format!("第 {line} 行：空的 {{{{ }}}}"));
            } else {
                stack
                    .last_mut()
                    .expect("栈底永远是 Root")
                    .body
                    .push(Node::Lookup {
                        name: tag,
                        escape,
                    });
            }
        }

        if !rest.is_empty() {
            stack
                .last_mut()
                .expect("栈底永远是 Root")
                .body
                .push(Node::Literal(rest.to_string()));
        }

        if stack.len() != 1 {
            return Err(format!(
                "模板结束处还有 {} 个没闭合的块（{{{{if}}}} 或 {{{{for}}}}）",
                stack.len() - 1
            ));
        }
        Ok(Self {
            nodes: stack.pop().expect("至少 Root 一帧").body,
        })
    }

    fn render(&self, vars: &Vars, out: &mut String) {
        let scope = Scope {
            vars,
            row_name: None,
            row: None,
        };
        render_nodes(&self.nodes, &scope, out);
    }
}

/// 渲染时的作用域：外层变量 + 当前 `{{for}}` 的行。
struct Scope<'a> {
    vars: &'a Vars,
    row_name: Option<&'a str>,
    row: Option<&'a HashMap<String, String>>,
}

impl<'a> Scope<'a> {
    /// 取一个名字的值：先看是不是 `{{当前项.字段}}`，再看外层变量。
    fn lookup(&self, name: &str) -> Option<&str> {
        if let (Some(row_name), Some(row)) = (self.row_name, self.row) {
            if let Some(field) = name
                .strip_prefix(row_name)
                .and_then(|rest| rest.strip_prefix('.'))
            {
                return row.get(field).map(String::as_str);
            }
        }
        match self.vars.values.get(name) {
            Some(Value::Text(text)) => Some(text.as_str()),
            _ => None,
        }
    }

    /// `{{if}}` 的真假：非空文本、或者 true 的开关都算真。
    fn truthy(&self, name: &str) -> bool {
        if let Some(text) = self.lookup(name) {
            return !text.is_empty();
        }
        matches!(self.vars.values.get(name), Some(Value::Flag(true)))
    }
}

fn render_nodes(nodes: &[Node], scope: &Scope, out: &mut String) {
    for node in nodes {
        match node {
            Node::Literal(text) => out.push_str(text),
            Node::Lookup { name, escape } => {
                if let Some(text) = scope.lookup(name) {
                    if *escape {
                        out.push_str(&escape_html(text));
                    } else {
                        out.push_str(text);
                    }
                }
                // 变量没传就当空串，不报错：面板少一个字段不该让整页白屏。
            }
            Node::If {
                name,
                negate,
                then_body,
                else_body,
            } => {
                let truth = scope.truthy(name) != *negate;
                render_nodes(if truth { then_body } else { else_body }, scope, out);
            }
            Node::For { item, list, body } => {
                let Some(Value::Rows(rows)) = scope.vars.values.get(list) else {
                    continue;
                };
                for row in rows {
                    let inner = Scope {
                        vars: scope.vars,
                        row_name: Some(item),
                        row: Some(row),
                    };
                    render_nodes(body, &inner, out);
                }
            }
        }
    }
}

/// 最小 HTML 转义：客户端只认 GBK 文本，能造成标签注入的就是这几个字符。
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(character),
        }
    }
    out
}

/// 缓存里的一项。
struct Cached {
    modified: Option<SystemTime>,
    template: Template,
}

/// 模板引擎。线程安全，放 `AppState` 里共享。
pub struct Engine {
    directory: PathBuf,
    /// 每次渲染要不要看一眼文件修改时间。关掉就没有热重载，读盘为零。
    reload: bool,
    cache: RwLock<HashMap<String, Cached>>,
}

impl Engine {
    /// 建引擎并把目录里所有模板预编译一遍：语法错在这里就暴露，不带到运行期。
    pub fn load(directory: impl AsRef<Path>, reload: bool) -> io::Result<Self> {
        let directory = directory.as_ref().to_path_buf();
        let engine = Self {
            directory,
            reload,
            cache: RwLock::new(HashMap::new()),
        };
        engine.compile_all()?;
        Ok(engine)
    }

    /// 用默认目录（`server/data/html`）建引擎，热重载打开。
    pub fn load_default() -> io::Result<Self> {
        Self::load(TEMPLATE_DIRECTORY, true)
    }

    fn compile_all(&self) -> io::Result<()> {
        let mut cache = self
            .cache
            .write()
            .map_err(|_| io::Error::other("模板缓存锁被毒化"))?;
        Self::collect(&self.directory, "", &mut cache)
    }

    /// 递归收集一个目录下的全部模板。
    ///
    /// 模板名 = 相对模板目录的路径去掉 .html，用 `/` 分隔：`mount/panel`、`gm/panel`。
    /// 目录可以再嵌套，名字跟着变（`a/b/c`）。
    fn collect(
        directory: &Path,
        prefix: &str,
        cache: &mut HashMap<String, Cached>,
    ) -> io::Result<()> {
        let entries = std::fs::read_dir(directory).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("读模板目录 {} 失败: {error}", directory.display()),
            )
        })?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|text| text.to_str()) else {
                continue;
            };
            if path.is_dir() {
                let nested = if prefix.is_empty() {
                    file_name.to_string()
                } else {
                    format!("{prefix}/{file_name}")
                };
                Self::collect(&path, &nested, cache)?;
                continue;
            }
            if path.extension().and_then(|text| text.to_str()) != Some("html") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|text| text.to_str()) else {
                continue;
            };
            let name = if prefix.is_empty() {
                stem.to_string()
            } else {
                format!("{prefix}/{stem}")
            };
            let (template, modified) = Self::compile_file(&path)?;
            cache.insert(
                name,
                Cached {
                    modified,
                    template,
                },
            );
        }
        Ok(())
    }

    /// 模板名 → 文件路径。名字是相对路径，逐段拼进去，顺手挡住空段与 `..`——
    /// 名字虽然是代码常量，也犯不着留一个能跳出模板目录的口子。
    fn template_path(&self, name: &str) -> io::Result<PathBuf> {
        let mut path = self.directory.clone();
        for segment in name.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("模板名不合法：{name}"),
                ));
            }
            path.push(segment);
        }
        path.set_extension("html");
        Ok(path)
    }

    fn compile_file(path: &Path) -> io::Result<(Template, Option<SystemTime>)> {
        let source = std::fs::read_to_string(path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("读模板 {} 失败: {error}", path.display()),
            )
        })?;
        let modified = std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok();
        let template = Template::parse(&source).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("模板 {} 语法错：{error}", path.display()),
            )
        })?;
        Ok((template, modified))
    }

    /// 渲染一个模板。名字是相对路径去扩展名，如 `mount/panel`。
    ///
    /// 返回 UTF-8 的 HTML，调用方在下发前转 GBK。
    pub fn render(&self, name: &str, vars: &Vars) -> io::Result<String> {
        let path = self.template_path(name)?;

        // 需要热重载时先看文件有没有变。变了就重编译；编译失败保留旧版本。
        if self.reload {
            let modified = std::fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .ok();
            let stale = {
                let cache = self
                    .cache
                    .read()
                    .map_err(|_| io::Error::other("模板缓存锁被毒化"))?;
                match cache.get(name) {
                    Some(cached) => cached.modified != modified,
                    None => true,
                }
            };
            if stale {
                match Self::compile_file(&path) {
                    Ok((template, modified)) => {
                        let mut cache = self
                            .cache
                            .write()
                            .map_err(|_| io::Error::other("模板缓存锁被毒化"))?;
                        cache.insert(
                            name.to_string(),
                            Cached {
                                modified,
                                template,
                            },
                        );
                        println!("[html] 已重载模板 {name}.html");
                    }
                    Err(error) => {
                        println!("[html] 模板 {name}.html 重载失败，继续用上一版：{error}");
                    }
                }
            }
        }

        let cache = self
            .cache
            .read()
            .map_err(|_| io::Error::other("模板缓存锁被毒化"))?;
        let Some(cached) = cache.get(name) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("没有模板 {name}.html（找的是 {}）", path.display()),
            ));
        };
        let mut html = String::new();
        cached.template.render(vars, &mut html);
        Ok(html)
    }

    /// 已经预编译好的模板名（启动日志用）。
    pub fn names(&self) -> Vec<String> {
        self.cache
            .read()
            .map(|cache| {
                let mut names: Vec<String> = cache.keys().cloned().collect();
                names.sort();
                names
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(source: &str, vars: &Vars) -> String {
        let template = Template::parse(source).expect("模板应该能编译");
        let mut out = String::new();
        template.render(vars, &mut out);
        out
    }

    #[test]
    fn substitutes_and_escapes() {
        let vars = Vars::new().text("name", "逐日<兽>");
        assert_eq!(render("{{name}}", &vars), "逐日&lt;兽&gt;");
        assert_eq!(render("{{{name}}}", &vars), "逐日<兽>");
    }

    #[test]
    fn missing_variable_renders_empty() {
        assert_eq!(render("[{{nobody}}]", &Vars::new()), "[]");
    }

    #[test]
    fn if_and_else_pick_branches() {
        let vars = Vars::new().text("has", "1");
        assert_eq!(render("{{if has}}有{{else}}无{{endif}}", &vars), "有");
        let empty = Vars::new().text("has", "");
        assert_eq!(render("{{if has}}有{{else}}无{{endif}}", &empty), "无");
        assert_eq!(render("{{ifnot has}}无{{endif}}", &empty), "无");
        let flag = Vars::new().flag("on", true);
        assert_eq!(render("{{if on}}开{{endif}}", &flag), "开");
    }

    #[test]
    fn for_walks_rows_and_reads_fields() {
        let mut first = HashMap::new();
        first.insert("name".to_string(), "疾行".to_string());
        let mut second = HashMap::new();
        second.insert("name".to_string(), "负重".to_string());
        let vars = Vars::new().rows("skills", vec![first, second]);
        assert_eq!(
            render("{{for skill in skills}}[{{skill.name}}]{{endfor}}", &vars),
            "[疾行][负重]"
        );
    }

    #[test]
    fn empty_list_renders_nothing() {
        let vars = Vars::new().rows("skills", Vec::new());
        assert_eq!(
            render("{{for skill in skills}}有{{endfor}}空", &vars),
            "空"
        );
    }

    #[test]
    fn unclosed_block_is_rejected() {
        assert!(Template::parse("{{if a}}").is_err());
        assert!(Template::parse("{{for a in b}}").is_err());
        assert!(Template::parse("{{endif}}").is_err());
    }

    #[test]
    fn real_template_files_compile() {
        // 仓库里所有模板都必须能编译，这条会把语法错误挡在提交之前。
        let engine = Engine::load(TEMPLATE_DIRECTORY, false).expect("模板目录必须存在");
        let names = engine.names();
        assert!(!names.is_empty(), "data/html 下至少要有一个模板");
        println!("已加载模板：{names:?}");
    }
}
