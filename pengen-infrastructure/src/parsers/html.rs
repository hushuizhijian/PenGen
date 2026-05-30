/// HTML 解析器 — 去除标签提取纯文本
pub async fn parse_html_from_bytes(bytes: &[u8]) -> anyhow::Result<String> {
    let html = String::from_utf8_lossy(bytes).to_string();
    Ok(strip_html_tags(&html))
}

fn strip_html_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    let mut in_script_or_style = false;
    let mut tag_name = String::new();
    let mut prev_was_newline = false;
    let mut prev_was_space = false;

    for ch in html.chars() {
        if ch == '<' {
            in_tag = true;
            tag_name.clear();
        } else if in_tag && ch == '>' {
            in_tag = false;
            let lower = tag_name.to_lowercase();
            if lower == "script" || lower == "style" {
                in_script_or_style = true;
            } else if lower == "/script" || lower == "/style" {
                in_script_or_style = false;
            }
            if lower.starts_with("br") || lower == "/p" || lower == "/div"
                || lower == "/h1" || lower == "/h2" || lower == "/h3"
                || lower == "/h4" || lower == "/h5" || lower == "/h6"
                || lower == "/li" || lower == "/tr"
            {
                if !prev_was_newline {
                    result.push('\n');
                    prev_was_newline = true;
                }
            }
            tag_name.clear();
        } else if in_tag {
            tag_name.push(ch);
        } else if !in_script_or_style {
            if ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' {
                if ch == '\n' && !prev_was_newline {
                    result.push('\n');
                    prev_was_newline = true;
                } else if !prev_was_space && !prev_was_newline {
                    result.push(' ');
                    prev_was_space = true;
                }
            } else {
                result.push(ch);
                prev_was_newline = false;
                prev_was_space = false;
            }
        }
    }

    // 清理多余空行
    let lines: Vec<&str> = result
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() || prev_was_newline)
        .collect();

    let mut out = String::new();
    let mut last_empty = false;
    for line in lines.iter() {
        if line.is_empty() {
            if !last_empty {
                out.insert_str(0, "\n");
                last_empty = true;
            }
        } else {
            out.insert_str(0, line);
            out.insert_str(0, "\n");
            last_empty = false;
        }
    }

    // 去掉开头的换行
    out.trim().to_string()
}