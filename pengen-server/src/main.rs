use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();

    let app = pengen_server::build_app().await?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8006").await?;
    tracing::info!("PenGen server starting on http://127.0.0.1:8006");

    axum::serve(listener, app).await?;
    Ok(())
}