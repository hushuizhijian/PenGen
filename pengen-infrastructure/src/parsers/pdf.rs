/// PDF 解析器 — 从文件字节提取纯文本内容
pub async fn parse_pdf_from_bytes(bytes: &[u8]) -> anyhow::Result<String> {
    let tmp_dir = std::env::temp_dir().join(format!("pengen_pdf_{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&tmp_dir).await?;
    let tmp_path = tmp_dir.join("upload.pdf");
    tokio::fs::write(&tmp_path, bytes).await?;

    let text = tokio::task::spawn_blocking({
        let path = tmp_path.clone();
        move || pdf_extract::extract_text(path)
    })
    .await??;

    let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
    Ok(text)
}