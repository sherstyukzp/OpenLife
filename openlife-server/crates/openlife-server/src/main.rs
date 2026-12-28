use anyhow::{bail, Context, Result};
use openlife_server::{auth, backup, bootstrap, config::Config, db, mdns, router, AppState};
use tokio::net::TcpListener;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let cmd = std::env::args().nth(1);
    match cmd.as_deref() {
        Some("invite") => run_invite().await,
        Some("serve") | None => run_serve().await,
        Some(other) => bail!("unknown command {other} (expected serve|invite)"),
    }
}

async fn load_state() -> Result<AppState> {
    let cfg = Config::from_env()?;
    std::fs::create_dir_all(&cfg.data_dir).context("create data dir")?;
    std::fs::create_dir_all(cfg.backup_dir()).context("create backup dir")?;
    let pool = db::connect(&cfg.database_path()).await?;
    db::migrate(&pool).await?;
    Ok(AppState { pool, config: cfg })
}

async fn run_invite() -> Result<()> {
    let state = load_state().await?;
    let row = sqlx::query_as::<_, (String,)>(
        "SELECT id FROM users WHERE role = 'admin' ORDER BY created_at ASC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await?;
    let Some((admin_id,)) = row else {
        bail!("немає адміна — зареєструйте першого користувача з телефону");
    };
    let invite = auth::invite::start(&state, &admin_id).await?;
    println!("{}", invite.code);
    println!("{}", invite.qr_payload);
    tracing::info!(code = %invite.code, "invite created");
    Ok(())
}

async fn run_serve() -> Result<()> {
    let state = load_state().await?;
    bootstrap::maybe_bootstrap(&state).await?;

    let cfg = state.config.clone();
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

    backup::spawn_daily(state);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutting down");
}
