//! 请求解析：`verb arg1 arg2 ...`，参数可以用双引号包裹（里面能带空格）。
//!
//! 解析器刻意不认识任何具体命令：它只把一行拆成「动词 + 参数列表」，
//! 新命令只要在 `GmHandler` 里加一个分支就能用，协议层不需要改。

/// 一条已经拆好的请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// 动词，统一转小写（`LIST` 和 `list` 等价）。
    pub verb: String,
    /// 参数，已去掉引号、保留顺序。
    pub args: Vec<String>,
}

impl Request {
    /// 取第 `index` 个参数；缺了就返回 `None`（由调用方决定报什么错）。
    pub fn arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(String::as_str)
    }
}

/// 解析失败的原因。都是「这条请求本身不成立」，不涉及游戏语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    /// 超过长度上限。
    TooLong { length: usize, limit: usize },
    /// 双引号没有闭合。
    UnterminatedQuote,
}

impl std::fmt::Display for RequestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RequestError::TooLong { length, limit } => {
                write!(formatter, "请求过长：{length} 字节，上限 {limit}")
            }
            RequestError::UnterminatedQuote => write!(formatter, "双引号没有闭合"),
        }
    }
}

/// 解析一行请求。
///
/// 返回 `Ok(None)` 表示「这一行不用处理」（空行或 `#` 注释），
/// 读循环直接跳过即可。
pub fn parse_request(line: &str, limit: usize) -> Result<Option<Request>, RequestError> {
    if line.len() > limit {
        return Err(RequestError::TooLong {
            length: line.len(),
            limit,
        });
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }

    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut has_token = false;
    for character in trimmed.chars() {
        match character {
            '"' => {
                in_quote = !in_quote;
                has_token = true;
            }
            whitespace if whitespace.is_whitespace() && !in_quote => {
                if has_token {
                    tokens.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            other => {
                current.push(other);
                has_token = true;
            }
        }
    }
    if in_quote {
        return Err(RequestError::UnterminatedQuote);
    }
    if has_token {
        tokens.push(current);
    }

    let mut tokens = tokens.into_iter();
    let Some(verb) = tokens.next() else {
        return Ok(None);
    };
    Ok(Some(Request {
        verb: verb.to_ascii_lowercase(),
        args: tokens.collect(),
    }))
}

/// 把请求还原成便于打日志的一行（参数带空格时补引号）。
pub fn format_request(request: &Request) -> String {
    let mut text = request.verb.clone();
    for argument in &request.args {
        text.push(' ');
        if argument.is_empty() || argument.chars().any(char::is_whitespace) {
            text.push('"');
            text.push_str(argument);
            text.push('"');
        } else {
            text.push_str(argument);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MAX_LINE_LEN;

    fn parse(line: &str) -> Option<Request> {
        parse_request(line, MAX_LINE_LEN).expect("不该解析失败")
    }

    #[test]
    fn parses_verb_only() {
        assert_eq!(
            parse("list"),
            Some(Request {
                verb: "list".to_string(),
                args: Vec::new(),
            })
        );
    }

    #[test]
    fn lowercases_verb_and_keeps_argument_order() {
        let request = parse("ADD 1 1900 1").expect("应有请求");
        assert_eq!(request.verb, "add");
        assert_eq!(request.args, vec!["1", "1900", "1"]);
    }

    #[test]
    fn collapses_repeated_whitespace() {
        let request = parse("  add   Probe    1900  ").expect("应有请求");
        assert_eq!(request.verb, "add");
        assert_eq!(request.args, vec!["Probe", "1900"]);
    }

    #[test]
    fn keeps_spaces_inside_quotes() {
        let request = parse("add \"断壁谷 剑客\" 1900").expect("应有请求");
        assert_eq!(request.args, vec!["断壁谷 剑客", "1900"]);
    }

    #[test]
    fn ignores_blank_and_comment_lines() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("   "), None);
        assert_eq!(parse("# 这是注释"), None);
    }

    #[test]
    fn rejects_unterminated_quote() {
        assert_eq!(
            parse_request("add \"Probe 1900", MAX_LINE_LEN),
            Err(RequestError::UnterminatedQuote)
        );
    }

    #[test]
    fn rejects_overlong_line() {
        let line = "a".repeat(16);
        assert_eq!(
            parse_request(&line, 8),
            Err(RequestError::TooLong {
                length: 16,
                limit: 8
            })
        );
    }

    #[test]
    fn format_requotes_arguments_with_spaces() {
        let request = Request {
            verb: "add".to_string(),
            args: vec!["断壁谷 剑客".to_string(), "1900".to_string()],
        };
        assert_eq!(format_request(&request), "add \"断壁谷 剑客\" 1900");
    }
}
