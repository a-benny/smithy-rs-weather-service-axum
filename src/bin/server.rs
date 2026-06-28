use anyhow::Context;
use std::net::SocketAddr;

#[path = "server/routes.rs"]
mod routes;
#[path = "server/weather.rs"]
mod weather;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "weather_server=info,tower_http=info".into()),
        )
        .init();

    let addr: SocketAddr = std::env::var("WEATHER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string())
        .parse()
        .context("WEATHER_ADDR must be host:port")?;

    println!("weather server listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, routes::router()).await?;
    Ok(())
}
