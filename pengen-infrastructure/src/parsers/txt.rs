/// 纯文本解析器 — 标准化换行和编码
pub async fn parse_txt(content: &str) -> anyhow::Result<String> {
    // 统一换行符为 \n
    // 保留原样，不做额外处理
    Ok(content.replace("\r\n", "\n"))
}

/// 解析纯文本文件
pub async fn parse_txt_file(file_path: &str) -> anyhow::Result<String> {
    let content = tokio::fs::read_to_string(file_path).await?;
    parse_txt(&content).await
}