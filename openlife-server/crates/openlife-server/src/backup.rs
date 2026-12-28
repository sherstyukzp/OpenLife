use crate::dto::BackupResponse;
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use crate::util::now;
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use chrono::{Duration, Utc};
use std::path::PathBuf;

pub fn router() -> Router<AppState> {
    Router::new().route("/backup", post(backup_now))
}

pub async fn backup_now(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<BackupResponse>, AppError> {
    let path = run_backup(&state).await?;
    Ok(Json(BackupResponse {
        path: path.display().to_string(),
    }))
}

pub async fn run_backup(state: &AppState) -> Result<PathBuf, AppError> {
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&state.pool)
        .await?;
    let src = state.config.database_path();
    let dir = state.config.backup_dir();
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let stamp = now().replace(':', "").replace('+', "");
    let dest = dir.join(format!("openlife-{stamp}.sqlite3"));
    tokio::fs::copy(&src, &dest)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(dest)
}

pub fn spawn_daily(state: AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60 * 60 * 24)).await;
            if let Err(err) = run_backup(&state).await {
                tracing::warn!(error = %err, "daily backup failed");
            }
            prune(&state);
        }
    });
}

fn prune(state: &AppState) {
    let dir = state.config.backup_dir();
    let keep_after = Utc::now() - Duration::days(7);
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    if chrono::DateTime::<Utc>::from(modified) < keep_after {
                        let _ = std::fs::remove_file(entry.path());
                    }
                }
            }
        }
    }
}
