use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn health() -> &'static str {
    "ok"
}

pub(crate) async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let router = Router::new().route("/health", get(health));

    let tcp_listener = TcpListener::bind("127.0.0.1:3001").await?;

    axum::serve(tcp_listener, router).await?;

    Ok(())
}
