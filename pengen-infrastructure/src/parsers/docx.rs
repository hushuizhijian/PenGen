use anyhow::Context;
use std::io::Cursor;
use std::io::Read;

/// DOCX 解析器 — 从文件字节提取纯文本内容
pub async fn parse_docx_from_bytes(bytes: &[u8]) -> anyhow::Result<String> {
    let owned = bytes.to_vec();
    let text = tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
        extract_docx_text(owned)
    })
    .await
    .context("DOCX 解析线程执行失败")??;

    Ok(text)
}

/// 从 DOCX（ZIP 格式）中提取 word/document.xml 的纯文本
fn extract_docx_text(data: Vec<u8>) -> anyhow::Result<String> {
    let cursor = Cursor::new(data);
    let mut archive =
        zip::ZipArchive::new(cursor).context("无法打开 DOCX 文件 — ZIP 格式无效或已损坏")?;

    let mut doc_xml = String::new();
    {
        let mut file = archive
            .by_name("word/document.xml")
            .context("DOCX 未找到 word/document.xml — 文件结构异常")?;
        file.read_to_string(&mut doc_xml)
            .context("读取 word/document.xml 失败")?;
    }

    let mut result = String::new();
    let mut in_tag = false;
    let mut tag_content = String::new();
    let mut in_wt = false;
    let mut prev_was_space = false;

    for ch in doc_xml.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
            if tag_content == "w:t" || tag_content.starts_with("w:t ") {
                in_wt = true;
            } else if tag_content == "/w:t" {
                in_wt = false;
            } else if tag_content.ends_with('/') && tag_content.contains("w:br") {
                result.push('\n');
            } else if tag_content == "w:p" || tag_content.starts_with("w:p ") || tag_content == "/w:p" {
                if !result.ends_with('\n') {
                    result.push('\n');
                }
            } else if tag_content == "w:tab" || tag_content.starts_with("w:tab ") {
                result.push('\t');
            }
            tag_content.clear();
        } else if in_tag {
            tag_content.push(ch);
        } else if in_wt {
            if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' {
                if !prev_was_space {
                    result.push(' ');
                    prev_was_space = true;
                }
            } else {
                result.push(ch);
                prev_was_space = false;
            }
        }
    }

    while result.ends_with('\n') {
        result.pop();
    }

    Ok(result)
}