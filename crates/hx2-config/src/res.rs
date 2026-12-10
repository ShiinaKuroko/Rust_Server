//! 对象树脚本解析（`.res` / `.scp`）。
//!
//! 对应 `SrcKernel/ResMgr/ResDecoder.cpp:107-294`。文法就四条：
//!
//! ```text
//! // 整行注释
//! Object 名字:类型 = ID     // 类型与 ID 都可以省略
//! {   }                     // 层
//! key = value               // 值取整行剩余，业务侧自己解释
//! ```
//!
//! 刻意不支持的部分：`#define` 宏（`ResDecoder.cpp:143-169`）。官方 80 张表抽查
//! 未见使用，等真的碰到再加，免得为没出现过的语法写一堆代码。

use std::fmt;

/// 一个对象。根是隐式的，名字为空。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ResObject {
    pub name: String,
    /// `Object 断壁谷:map` 里的 `map`。
    pub kind: Option<String>,
    /// `= 2` 里的 2。
    pub id: Option<i64>,
    /// 属性按出现顺序保留。
    pub props: Vec<(String, String)>,
    pub children: Vec<ResObject>,
}

impl ResObject {
    /// 按名字找直接子对象（区分大小写，与原版 `_stricmp` 的差异见 `find_child_ignore_case`）。
    pub fn child(&self, name: &str) -> Option<&ResObject> {
        self.children.iter().find(|child| child.name == name)
    }

    /// 原版属性名比较用 `_stricmp`（`ResObject.cpp:620`），这里保持一致。
    pub fn prop(&self, key: &str) -> Option<&str> {
        self.props
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value.as_str())
    }

    pub fn prop_i64(&self, key: &str) -> Option<i64> {
        self.prop(key)?.trim().parse().ok()
    }

    pub fn prop_i32(&self, key: &str) -> Option<i32> {
        self.prop_i64(key).and_then(|value| i32::try_from(value).ok())
    }

    /// `mapsizetile = 251,380` 这种逗号分隔的整数数组。
    pub fn prop_i32_list(&self, key: &str) -> Vec<i32> {
        let Some(raw) = self.prop(key) else {
            return Vec::new();
        };
        raw.split(',')
            .filter_map(|piece| piece.trim().parse().ok())
            .collect()
    }

    /// 深度优先找第一个同名对象。
    pub fn find_descendant(&self, name: &str) -> Option<&ResObject> {
        if self.name == name {
            return Some(self);
        }
        self.children
            .iter()
            .find_map(|child| child.find_descendant(name))
    }
}

/// 解析整份脚本，返回隐式根对象。
pub fn parse(text: &str) -> Result<ResObject, ResError> {
    let mut stack: Vec<ResObject> = vec![ResObject::default()];
    // 刚读到 Object 头、还没遇到它的 "{" 时为 true。
    let mut entering = false;

    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        if let Some(header) = parse_object_header(line) {
            let parent = stack.last_mut().expect("根对象永远在栈底");
            parent.children.push(ResObject {
                name: header.name,
                kind: header.kind,
                id: header.id,
                ..ResObject::default()
            });
            entering = true;
            continue;
        }

        match line {
            "{" => {
                if entering {
                    // Object 头先挂在父节点上，遇到 "{" 才真正进入它的作用域。
                    let opened = stack
                        .last_mut()
                        .expect("根对象永远在栈底")
                        .children
                        .pop()
                        .expect("entering 时父节点必有刚挂上的对象");
                    stack.push(opened);
                    entering = false;
                }
                continue;
            }
            "}" => {
                if stack.len() == 1 {
                    return Err(ResError::UnbalancedBrace { line: index + 1 });
                }
                let finished = stack.pop().expect("栈深已判定");
                stack
                    .last_mut()
                    .expect("弹出一层后仍有根")
                    .children
                    .push(finished);
                entering = false;
                continue;
            }
            _ => {}
        }

        if let Some((key, value)) = parse_property(line) {
            stack
                .last_mut()
                .expect("根对象永远在栈底")
                .props
                .push((key, value));
            continue;
        }

        return Err(ResError::UnrecognizedLine {
            line: index + 1,
            content: line.to_string(),
        });
    }

    if stack.len() != 1 {
        return Err(ResError::UnclosedObject {
            remaining: stack.len() - 1,
        });
    }
    Ok(stack.pop().expect("栈底是根"))
}

struct ObjectHeader {
    name: String,
    kind: Option<String>,
    id: Option<i64>,
}

/// `Object 断壁谷:map = 2` / `Object 所有地图 = 1` / `Object 名字`
fn parse_object_header(line: &str) -> Option<ObjectHeader> {
    let rest = line.strip_prefix("Object ")?;
    let (title, id) = match rest.rsplit_once('=') {
        Some((title, value)) => (title.trim(), value.trim().parse().ok()),
        None => (rest.trim(), None),
    };
    let (name, kind) = match title.split_once(':') {
        Some((name, kind)) => (name.trim().to_string(), Some(kind.trim().to_string())),
        None => (title.to_string(), None),
    };
    if name.is_empty() {
        return None;
    }
    Some(ObjectHeader { name, kind, id })
}

/// `key = value`，值取第一个等号之后的整行剩余。
fn parse_property(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some((key.to_string(), value.trim().to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResError {
    UnbalancedBrace { line: usize },
    UnrecognizedLine { line: usize, content: String },
    UnclosedObject { remaining: usize },
}

impl fmt::Display for ResError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResError::UnbalancedBrace { line } => write!(formatter, "第 {line} 行出现多余的 }}"),
            ResError::UnrecognizedLine { line, content } => {
                write!(formatter, "第 {line} 行无法识别：{content}")
            }
            ResError::UnclosedObject { remaining } => {
                write!(formatter, "文件结束还有 {remaining} 层对象没有闭合")
            }
        }
    }
}

impl std::error::Error for ResError {}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"///////////////////////////////
// 资源脚本

MaxID = 175
ver = 1.5.0.0

Object 所有地图 = 1
{

	Object 断壁谷:map = 2
	{
		applyserver = 1
		mapid = 1
		mapname = 断壁谷
		mapsizetile = 251,380
		landfallpoint = 180, 238
		monstercreater = scp\db.res
	}

	Object 昆仑:map = 3
	{
		mapid = 2
		mapsizetile = 401,605
		landfallpoint = 835, 517
	}
}
"#;

    #[test]
    fn parses_top_level_properties_and_nested_objects() {
        let root = parse(SAMPLE).expect("样例应当解析成功");
        assert_eq!(root.prop("MaxID"), Some("175"));
        assert_eq!(root.prop("ver"), Some("1.5.0.0"));
        assert_eq!(root.children.len(), 1);

        let all_maps = &root.children[0];
        assert_eq!(all_maps.name, "所有地图");
        assert_eq!(all_maps.id, Some(1));
        assert_eq!(all_maps.children.len(), 2);

        let valley = all_maps.child("断壁谷").expect("断壁谷应当存在");
        assert_eq!(valley.kind.as_deref(), Some("map"));
        assert_eq!(valley.id, Some(2));
        assert_eq!(valley.prop_i32("mapid"), Some(1));
        assert_eq!(valley.prop_i32_list("mapsizetile"), vec![251, 380]);
        assert_eq!(valley.prop_i32_list("landfallpoint"), vec![180, 238]);
        // 属性值里的反斜杠原样保留，不在解析层解释。
        assert_eq!(valley.prop("monstercreater"), Some(r"scp\db.res"));
    }

    #[test]
    fn property_lookup_ignores_case() {
        let root = parse("Object X\n{\n\tMapID = 7\n}\n").expect("解析失败");
        let child = root.child("X").expect("X 不存在");
        assert_eq!(child.prop_i32("mapid"), Some(7));
        assert_eq!(child.prop_i32("MAPID"), Some(7));
    }

    #[test]
    fn object_without_braces_stays_a_leaf() {
        let root = parse("Object 甲 = 1\nObject 乙 = 2\n").expect("解析失败");
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.children[1].id, Some(2));
    }

    #[test]
    fn unbalanced_brace_is_an_error() {
        let error = parse("Object X\n{\n}\n}\n").expect_err("多余右括号应当报错");
        assert!(matches!(error, ResError::UnbalancedBrace { line: 4 }));
    }

    #[test]
    fn unclosed_object_is_an_error() {
        let error = parse("Object X\n{\n\ta = 1\n").expect_err("未闭合应当报错");
        assert!(matches!(error, ResError::UnclosedObject { remaining: 1 }));
    }

    #[test]
    fn find_descendant_searches_depth_first() {
        let root = parse(SAMPLE).unwrap();
        let valley = root.find_descendant("断壁谷").expect("应当找到");
        assert_eq!(valley.prop_i32("mapid"), Some(1));
    }
}
