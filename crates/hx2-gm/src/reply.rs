//! 响应编码：`OK <行数>` + 正文行；或 `ERR <码> <人话>`。
//!
//! 正文行必须是可以塞进一行的文本。编码时会把 `\n`/`\r` 换成空格，
//! 保证「头里声明的行数」和「实际发的行数」永远一致 —— 客户端读到
//! `OK 3` 就老实读三行，不会因为某行带了换行而错位。

/// 一条响应。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// 成功。允许零行（比如 `del` 成功但没有可回显的内容）。
    Ok(Vec<String>),
    /// 失败。`code` 是给脚本判断的稳定短码，`message` 是给人看的。
    Err { code: String, message: String },
}

impl Reply {
    /// 成功且只有一行。
    pub fn ok_line(line: impl Into<String>) -> Self {
        Reply::Ok(vec![line.into()])
    }

    /// 成功但没有内容。
    pub fn ok_empty() -> Self {
        Reply::Ok(Vec::new())
    }

    /// 失败。
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Reply::Err {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// 把响应编成可以写进 socket 的字节串（UTF-8）。
pub fn encode_reply(reply: &Reply) -> String {
    match reply {
        Reply::Ok(lines) => {
            let mut text = format!("OK {}\n", lines.len());
            for line in lines {
                text.push_str(&sanitize(line));
                text.push('\n');
            }
            text
        }
        Reply::Err { code, message } => {
            format!("ERR {} {}\n", sanitize(code), sanitize(message))
        }
    }
}

/// 把可能破坏「一行一条」的字符换成空格。
fn sanitize(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_empty_ok() {
        assert_eq!(encode_reply(&Reply::ok_empty()), "OK 0\n");
    }

    #[test]
    fn encodes_multiline_ok_with_declared_count() {
        let reply = Reply::Ok(vec!["first".to_string(), "second".to_string()]);
        assert_eq!(encode_reply(&reply), "OK 2\nfirst\nsecond\n");
    }

    #[test]
    fn encodes_error() {
        let reply = Reply::error("no_actor", "actor 99 不存在");
        assert_eq!(encode_reply(&reply), "ERR no_actor actor 99 不存在\n");
    }

    #[test]
    fn flattens_newlines_so_count_stays_honest() {
        let reply = Reply::ok_line("a\nb");
        assert_eq!(encode_reply(&reply), "OK 1\na b\n");
    }
}
