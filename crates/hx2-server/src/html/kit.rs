//! 客户端 HTML 排版规则（2026-12-13 实测标定，**改模板前必读**）。
//!
//! ## 客户端到底是什么
//!
//! 它不是浏览器。`InteractClient.dll` 只认五个标签：`text` / `a` / `br` / `img` / `div`，
//! 其中 `text` 只有六个属性：`b` 粗体、`c` 颜色、`f` 字体名、`i` 斜体、`s` 字号、`u` 下划线。
//!
//! **没有 left / top / align / center / width / height。文字不能定位，不能对齐，不能做表格。**
//!
//! ## 它怎么排
//!
//! 每段文字是一个独立的小方块（`XItemText`，宽度由 `ITTFont` 量出来），
//! 容器 `XListCtrl` 从左往右累加宽度，遇到 `<br>` 另起一行。**每行都从同一个左边缘开始。**
//!
//! 所以唯一的排版手段是：**换行** + **行首空格**。
//!
//! ## 宽度怎么算（实测）
//!
//! 全角字符（汉字、`【】`、`。，、`、U+3000）的像素宽 = 字号；
//! ASCII 数字字母、半角空格约等于半个字号；制表符 `─` 在中文等宽字体里是一整格。
//! 窗口内容区左右各有 30px 内边距，可用宽 = 窗口宽 - 60。
//!
//! 实测标定（423×494 截图，缩放 1.176，窗口 350 宽）：
//!
//! | 行 | 手写前导 | 字号 | 实测左边缘 | 公式值 |
//! |---|---|---|---|---|
//! | 标题 4 全角 | 4 | 18 | 126 | 125.5 |
//! | 副标题 3 全角 | 3 | 12 | 83 | 83 |
//!
//! ## 怎么排才对（这个模块的做法）
//!
//! 面板是**一个左对齐的列表**，不是每一行各自居中 —— 每行各自居中会让标签列参差。
//! 正确做法是：**所有行缩进同一段距离，整块在可用宽里居中。**
//!
//! 缩进量 = (可用宽 - 最宽那一行的内容宽) / 2，然后按每行自己的字号换算成全角空格个数。
//!
//! 模板只写「这一行是什么颜色、什么内容」，**缩进不用管**。渲染后调 [`apply_layout`]。
//!
//! ## 长句怎么办
//!
//! 封印结果这类可变文案会超出可用宽。客户端自己会折行，但续行从容器左边缘
//! 重新开始，和加了缩进的前几行对不上，看着就是歪的。所以 [`apply_layout`] 会先
//! 把长句按「可用宽 - 实际缩进」主动折断，断点优先落在标点之后，再统一加缩进。
//! 折行后的行不参与「最宽行」统计，否则缩进会被压成 0、整块贴左。

/// 内容区左右内边距（像素）。实测：350 宽窗口里文字能用的只有中间 290px。
pub const CONTENT_PADDING: i32 = 30;

/// 正文默认字号。模板没写 `size` 时按它算。
pub const BODY_SIZE: u32 = 14;

/// 标题字号。
pub const TITLE_SIZE: u32 = 18;

/// 一个字符占几个「全角格」。全角 = 1.0，半角 = 0.5。
fn char_cells(ch: char) -> f32 {
    let code = ch as u32;
    let full = (0x4E00..=0x9FFF).contains(&code)      // CJK 统一表意
        || (0x3400..=0x4DBF).contains(&code)          // CJK 扩展 A
        || (0x3000..=0x303F).contains(&code)          // 中文标点【】。，、
        || (0xFF00..=0xFFEF).contains(&code)          // 全角 ASCII / 全角标点
        || (0xFE30..=0xFE4F).contains(&code)          // 中文竖排标点
        || (0x2500..=0x257F).contains(&code);         // 制表符 ─：中文等宽字体里也是一整格
    if full {
        1.0
    } else {
        0.5
    }
}

/// 一段文字在给定字号下占多少像素。
pub fn measure(text: &str, size: u32) -> f32 {
    let cells: f32 = text.chars().map(char_cells).sum();
    cells * size as f32
}

/// 行首缩进字符串（全角空格）。
pub fn pad_text(cells: usize) -> String {
    "\u{3000}".repeat(cells)
}

/// 从模板里第一个 `<div ... width="N"` 读窗口宽，读不到按 350。
fn panel_width_of(html: &str) -> u32 {
    let Some(div_at) = html.find("<div") else {
        return 350;
    };
    let tail = &html[div_at..];
    let Some(width_at) = tail.find("width=\"") else {
        return 350;
    };
    let digits: String = tail[width_at + 7..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    digits.parse().unwrap_or(350)
}

/// 取一行里所有文本节点（`<text>` 与 `<a>`）的内容，以及第一个字号。
fn strip_tags(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_tag = false;
    for ch in line.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

/// 去掉行首由本模块自己加的空格缩进块（全是全角空格的 `<text>`），
/// 保证 apply_layout 跑第二遍不会叠一层。
fn strip_leading_indent(line: &str) -> &str {
    let mut rest = line.trim_start();
    loop {
        if !rest.starts_with("<text") {
            return rest;
        }
        let Some(tag_end) = rest.find('>') else {
            return rest;
        };
        let after_tag = &rest[tag_end + 1..];
        let Some(body_end) = after_tag.find("</text>") else {
            return rest;
        };
        // 只有「整块都是全角空格」才是排版加的前缀。
        if !after_tag[..body_end].chars().all(|c| c == '\u{3000}') {
            return rest;
        }
        let after = after_tag[body_end + "</text>".len()..].trim_start();
        // 整行只剩这个空白块（外加 <br>）时，它是模板故意留的空白行，不能剥。
        if after.trim_start_matches("<br>").trim().is_empty() {
            return rest;
        }
        rest = after;
    }
}

/// 取一行玩家看得见的文字（去掉标签、去掉行首缩进）与第一个字号。
fn line_content(line: &str) -> (String, u32) {
    let content = strip_tags(strip_leading_indent(line));
    let mut size = BODY_SIZE;
    if let Some(size_tag) = line.find("size=\"") {
        let digits: String = line[size_tag + 6..]
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        if let Ok(parsed) = digits.parse::<u32>() {
            size = parsed;
        }
    }
    (content, size)
}

/// 一行里只装一个 `<text>` 块、内容又超过给定宽度时，按字数拆成多行。
///
/// 客户端自己会折行，但续行从容器左边缘重新开始，和加了缩进的前几行对不上，
/// 看着就是「歪的」。这里先主动断句，让每一行都能连缩进一起塞进窗口。
fn wrapped_lines(line: &str, limit: f32) -> Option<Vec<String>> {
    let trimmed = line.trim();
    let body = trimmed.strip_suffix("<br>").unwrap_or(trimmed).trim_end();
    if !body.starts_with("<text") || body.matches("<text").count() != 1 {
        return None;
    }
    let tag_end = body.find('>')?;
    let open = &body[..=tag_end];
    let rest = &body[tag_end + 1..];
    let close_at = rest.find("</text>")?;
    if !rest[close_at + "</text>".len()..].trim().is_empty() {
        return None;
    }
    let content = &rest[..close_at];
    let size = open
        .split("size=\"")
        .nth(1)
        .and_then(|tail| tail.split('"').next())
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(BODY_SIZE);
    if measure(content, size) <= limit {
        return None;
    }

    // 断行优先落在标点之后，「已经」被劈成「已」/「经」看着很别扭。
    const BREAK_AFTER: &[char] = &['，', '。', '、', '；', '：', '！', '？', ' '];
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut width = 0.0_f32;
    for ch in content.chars() {
        let advance = char_cells(ch) * size as f32;
        if width + advance > limit && !current.is_empty() {
            match current.rfind(|candidate: char| BREAK_AFTER.contains(&candidate)) {
                Some(at) => {
                    // rfind 给的是字节下标，断点字符本身可能占 3 字节（中文标点）。
                    let cut = at
                        + current[at..]
                            .chars()
                            .next()
                            .map(|candidate| candidate.len_utf8())
                            .unwrap_or(1);
                    let tail = current.split_off(cut);
                    chunks.push(std::mem::take(&mut current));
                    width = measure(&tail, size);
                    current = tail;
                }
                None => {
                    chunks.push(std::mem::take(&mut current));
                    width = 0.0;
                }
            }
        }
        current.push(ch);
        width += advance;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    Some(
        chunks
            .into_iter()
            .map(|chunk| format!("{open}{chunk}</text><br>"))
            .collect(),
    )
}

/// 给整份 HTML 的每一行加上统一缩进，让整块内容在窗口里居中。
///
/// 幂等：以「全角空格 text 块」开头的行会被跳过，重复调用不会叠加。
pub fn apply_layout(html: &str) -> String {
    let panel_width = panel_width_of(html);
    let usable = panel_width as f32 - 2.0 * CONTENT_PADDING as f32;

    // 第一遍：量宽找最宽一行。超过可用宽的长句不参与统计 —— 它注定要折行，
    // 拿它算缩进会把缩进压成 0，整块内容就贴到左边，也就是用户说的「歪」。
    let mut rows: Vec<(&str, String, u32)> = Vec::new();
    let mut widest = 0.0_f32;
    for line in html.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with("<div") || trimmed.starts_with("</div") {
            rows.push((line, String::new(), BODY_SIZE));
            continue;
        }
        let (content, size) = line_content(line);
        if content.trim().is_empty() {
            rows.push((line, String::new(), size));
            continue;
        }
        let width = measure(&content, size);
        if width <= usable {
            widest = widest.max(width);
        }
        rows.push((line, content, size));
    }

    // 整块缩进：用最宽一行算，所有行共用同一个像素缩进。
    // 再把缩进对齐到标题字号的整数倍 —— 同一段像素换成不同字号时取整误差是半格，
    // 对齐到最大字号能把各行左边缘的偏差压到最小。
    let raw_indent = ((usable - widest) / 2.0).max(0.0);
    let indent_px = (raw_indent / TITLE_SIZE as f32).round() * TITLE_SIZE as f32;
    // 折行后每一行还要让出实际缩进。缩进按整格取整发出去，比 indent_px 略大
    // （36px 取整成 3 个 14 号全角格 = 42px），折行宽度必须按取整后的值算，
    // 否则折好的行加上缩进又会顶出右边界。
    let body_cells = (indent_px / BODY_SIZE as f32).round() as usize;
    let body_indent_px = body_cells as f32 * BODY_SIZE as f32;
    let wrap_limit = (usable - body_indent_px).max(BODY_SIZE as f32 * 4.0);

    let mut out = String::with_capacity(html.len() + html.len() / 4);
    for (line, content, size) in rows {
        if content.trim().is_empty() {
            out.push_str(strip_leading_indent(line));
            out.push('\n');
            continue;
        }
        // 标题、副标题这类非正文字号的行各自居中；14 号正文行共用整块缩进，
        // 保证「标签 : 值」这一列在所有属性行上严格对齐。
        let row_indent_px = if size == BODY_SIZE {
            indent_px
        } else {
            ((usable - measure(&content, size)) / 2.0).max(0.0)
        };
        let cells = (row_indent_px / size as f32).round() as usize;
        let prefix = if cells == 0 {
            String::new()
        } else {
            format!("<text size=\"{size}\">{}</text>", pad_text(cells))
        };

        match wrapped_lines(line, wrap_limit) {
            Some(parts) => {
                for part in parts {
                    out.push_str(&prefix);
                    out.push_str(&part);
                    out.push('\n');
                }
            }
            None => {
                out.push_str(&prefix);
                out.push_str(strip_leading_indent(line));
                out.push('\n');
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全角 1 格、半角 0.5 格。
    #[test]
    fn measure_full_and_half() {
        assert_eq!(measure("神骏", 14), 28.0);
        assert_eq!(measure("15/100", 14), 42.0);
        assert_eq!(measure("神骏 水云兽之灵", 18), 135.0);
    }

    /// 实测回归：标题 290 可用宽、内容 144 → 缩进 (290-144)/2 = 73px → 18 号字 4 格，
    /// 与截图反推的左边缘 126 吻合。
    #[test]
    fn title_indent_matches_screenshot() {
        let indent_px: f32 = (290.0 - 144.0) / 2.0;
        assert_eq!((indent_px / 18.0).round() as usize, 4);
    }

    /// 人工验收用：cargo test -p hx2-server print_mount_panel_layout -- --ignored --nocapture
    #[test]
    #[ignore]
    fn print_mount_panel_layout() {
        let engine = crate::html::Engine::load_default().expect("模板目录");
        let vars = crate::html::Vars::new()
            .text("level_name", "神骏")
            .text("beast_name", "水云")
            .text("occupation_name", "法师")
            .text("ride_level", "35")
            .text("orb_kind", "骑灵珠")
            .text("hunger_hint", "微饿")
            .text("hunger_color", "220,200,140")
            .text("hunger", "45")
            .text("hunger_max", "100")
            .text("intimacy_hint", "亲近")
            .text("intimacy", "40")
            .text("exp", "12345")
            .text("lifespan", "50");
        let html = engine.render("mount/panel", &vars).expect("渲染");
        println!("{}", apply_layout(&html));
    }

    /// 人工验收用：cargo test -p hx2-server print_seal_result_layout -- --ignored --nocapture
    #[test]
    #[ignore]
    fn print_seal_result_layout() {
        let html = [
            "<div width=\"350\" height=\"420\" left=\"652\" top=\"256\">",
            "<text size=\"14\">\u{3000}</text><br>",
            "<text size=\"18\" color=\"255,232,150\">封印结果</text><br>",
            "<text size=\"14\" color=\"96,86,68\">───────────────</text><br>",
            "<br>",
            "<text size=\"14\" color=\"150,230,150\">封印完成。这颗灵珠的寿命是 50，已经放进背包。</text><br>",
            "<br>",
            "<text size=\"14\" color=\"96,86,68\">───────────────</text><br>",
            "<br>",
            "<a href=\"mount:close\" size=\"14\" closewindow=\"1\">【关闭】</a><br>",
            "</div>",
        ]
        .join("\n");
        let out = apply_layout(&html);
        println!("{out}");
        for line in out.lines() {
            let (content, size) = line_content(line);
            if !content.trim().is_empty() {
                println!("{width:>5.0}px  size={size}  {content}", width = measure(&content, size));
            }
        }
    }

    /// 幂等：跑两遍结果一样。
    #[test]
    fn apply_layout_is_idempotent() {
        let html = "<div width=\"350\">\n<text size=\"14\" color=\"255,255,255\">饥饿度　15/100</text><br>\n</div>";
        let once = apply_layout(html);
        let twice = apply_layout(&once);
        assert_eq!(once, twice);
    }

    /// 结构行不动。
    #[test]
    fn structural_lines_untouched() {
        let html = "<div width=\"350\" height=\"420\">\n</div>";
        assert_eq!(
            apply_layout(html),
            "<div width=\"350\" height=\"420\">\n</div>\n"
        );
    }

    /// 整块缩进：最宽行决定缩进量，窄行不额外加空格。
    #[test]
    fn uses_widest_line_for_indent() {
        let html = "<div width=\"350\">\n<text size=\"14\">短</text><br>\n<text size=\"14\">这是一个很长很长很长的行</text><br>\n</div>";
        let out = apply_layout(html);
        let first = out.lines().nth(1).unwrap();
        let second = out.lines().nth(2).unwrap();
        // 两行前缀格数相同（都按最宽行算出的 indent_px）。
        let first_cells = first.matches('\u{3000}').count();
        let second_cells = second.matches('\u{3000}').count();
        assert_eq!(first_cells, second_cells);
    }

    /// 超宽长句（封印结果这类可变文案）要主动折行，且折行后仍按缩进对齐，
    /// 不能把最宽行撑到超出可用宽、把整块缩进压成 0。
    #[test]
    fn long_line_wraps_within_usable_width() {
        let html = "<div width=\"350\" height=\"420\">\n\
<text size=\"18\" color=\"255,232,150\">封印结果</text><br>\n\
<text size=\"14\" color=\"96,86,68\">───────────────</text><br>\n\
<text size=\"14\" color=\"255,255,255\">封印完成。这颗灵珠的寿命是 50，已经放进背包。</text><br>\n\
</div>";
        let out = apply_layout(html);
        let mut wrapped = 0;
        for line in out.lines() {
            let (content, size) = line_content(line);
            assert!(
                measure(&content, size) <= 290.0,
                "折行后仍然超宽：{content:?} = {}px",
                measure(&content, size)
            );
            if content.contains("封印完成") || content.contains("放进背包") {
                wrapped += 1;
            }
        }
        // 364px 的长句至少被拆成两行。
        assert!(wrapped >= 2, "长句没有折行，实际行数 {wrapped}");
    }

    /// 折行后每一行都要有同样的缩进（分割线撑住最宽行，缩进不该归零）。
    #[test]
    fn wrapped_lines_share_indent() {
        let html = "<div width=\"350\" height=\"420\">\n\
<text size=\"14\" color=\"96,86,68\">───────────────</text><br>\n\
<text size=\"14\" color=\"255,255,255\">封印完成。这颗灵珠的寿命是 50，已经放进背包。</text><br>\n\
</div>";
        let out = apply_layout(html);
        let body: Vec<&str> = out
            .lines()
            .filter(|line| line.contains("<text"))
            .collect();
        let first_cells = body[0].matches('\u{3000}').count();
        for line in &body {
            assert_eq!(
                line.matches('\u{3000}').count(),
                first_cells,
                "缩进不一致：{line}"
            );
        }
        assert!(first_cells > 0, "缩进被长句压成了 0");
    }

    /// 长句断行优先落在标点之后，不能在「已经」这种词中间硬劈。
    #[test]
    fn wrap_breaks_after_punctuation() {
        let html = "<div width=\"350\" height=\"420\">\n\
<text size=\"14\" color=\"96,86,68\">───────────────</text><br>\n\
<text size=\"14\" color=\"255,255,255\">封印完成。这颗灵珠的寿命是 50，已经放进背包。</text><br>\n\
</div>";
        let out = apply_layout(html);
        let has_comma_break = out
            .lines()
            .map(|line| line_content(line).0)
            .any(|content| content.ends_with('，'));
        assert!(has_comma_break, "没有在逗号处断行，输出：\n{out}");
    }

    /// 模板开头故意留的空白行必须活过 apply_layout —— 它会被客户端当成一行字高。
    #[test]
    fn template_top_blank_line_survives() {
        let html = "<div width=\"350\">\n<text size=\"14\">\u{3000}</text><br>\n<text size=\"14\">正文</text><br>\n</div>";
        let out = apply_layout(html);
        let second = out.lines().nth(1).unwrap();
        assert!(
            second.contains("\u{3000}") && second.ends_with("<br>"),
            "顶部留白行被剥掉了：{second}"
        );
    }
}
