use anyhow::{Context, Result};
use openlife_server::{backup, bootstrap, config::Config, db, mdns, router, AppState};
use tokio::net::TcpListener;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let cfg = Config::from_env()?;
    std::fs::create_dir_all(&cfg.data_dir).context("create data dir")?;
    std::fs::create_dir_all(cfg.backup_dir()).context("create backup dir")?;

    let pool = db::connect(&cfg.database_path()).await?;
    db::migrate(&pool).await?;

    let state = AppState {
        pool: pool.clone(),
        config: cfg.clone(),
    };
    bootstrap::maybe_bootstrap(&state).await?;

    let app = router(state.clone());
    let listener = TcpListener::bind(&cfg.bind_addr)
        .await
        .with_context(|| format!("bind {}", cfg.bind_addr))?;
    tracing::info!(
        addr = %cfg.bind_addr,
        version = openlife_core::VERSION,
        db = %cfg.database_path().display(),
        "OpenLife listening"
    );

    if cfg.mdns {
        mdns::announce(&cfg);
    }

    backup::spawn_daily(state.clone());

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutting down");
}
