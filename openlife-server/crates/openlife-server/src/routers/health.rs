use crate::auth;
use crate::dto::{HealthResponse, MetaResponse};
use crate::http::AppError;
use crate::state::AppState;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use openlife_core::{SERVICE_NAME, VERSION};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/readyz", get(readyz))
        .route("/v1/meta", get(meta))
}

#[utoipa::path(get, path = "/health", responses((status = 200, body = HealthResponse)))]
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        version: VERSION.into(),
    })
}

async fn readyz(State(state): State<AppState>) -> Result<Json<HealthResponse>, AppError> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    let marker = state.config.data_dir.join(".readyz");
    tokio::fs::write(&marker, b"ok")
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(HealthResponse {
        status: "ok".into(),
        version: VERSION.into(),
    }))
}

async fn meta(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MetaResponse>, AppError> {
    let has_house = auth::user_count(&state).await? > 0;
    Ok(Json(MetaResponse {
        name: SERVICE_NAME.into(),
        version: VERSION.into(),
        lan: true,
        pairing: true,
        setup_required: !has_house,
        // Kept for existing clients: true once the house has any user.
        has_admin: has_house,
        mcp_url: mcp_url_from_headers(&headers),
    }))
}

fn mcp_url_from_headers(headers: &HeaderMap) -> Option<String> {
    let host = headers.get("host")?.to_str().ok()?;
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    Some(format!("{proto}://{host}/v1/mcp"))
}
