use kb_server::api;
use kb_server::config::Config;
use kb_server::error::AppError;
use kb_server::state;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    info!("收到退出信号，开始优雅关停");
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    init_tracing();
    let config = Config::from_env().map_err(AppError::Config)?;
    let state = Arc::new(state::build(config)?);
    let listener = TcpListener::bind(&state.config.addr).await?;
    info!(addr = %state.config.addr, "kb-server 已启动（唯一公网入口；dsh 只允许回环地址）");
    axum::serve(listener, api::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
