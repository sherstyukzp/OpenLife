use crate::dto::{AIConfigResponse, AISidecarStatus, LlmKeyRequest, LlmKeyResponse};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use crate::util::now;
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use sqlx::FromRow;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/chat/completions", post(not_implemented))
        .route("/speech", post(not_implemented))
        .route("/conversations", get(not_implemented))
        .route("/ai/config", get(ai_config))
        .route("/ai/key", get(get_key).put(put_key).delete(delete_key))
}

async fn not_implemented(_user: AuthUser) -> Result<(), AppError> {
    Err(AppError::NotImplemented)
}

/// Clients infer on-device or at a cloud vendor. Axum only stores an optional API key.
async fn ai_config(_user: AuthUser) -> Json<AIConfigResponse> {
    Json(AIConfigResponse {
        enabled: false,
        inference: "client".into(),
        stores_key: true,
        sidecar: Some(AISidecarStatus {
            kind: Some("none".into()),
            reachable: Some(false),
        }),
    })
}

async fn get_key(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<LlmKeyResponse>, AppError> {
    Ok(Json(load_key(&state, &user.id).await?))
}

async fn put_key(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<LlmKeyRequest>,
) -> Result<Json<LlmKeyResponse>, AppError> {
    let key = body.api_key.trim();
    if key.is_empty() {
        return Err(AppError::Validation("API-ключ порожній".into()));
    }
    let kind = body
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("openai");
    let ts = now();
    sqlx::query(
        r#"
        INSERT INTO llm_keys (user_id, kind, base_url, model, api_key, updated_at)
        VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(user_id) DO UPDATE SET
            kind = excluded.kind,
            base_url = excluded.base_url,
            model = excluded.model,
            api_key = excluded.api_key,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(&user.id)
    .bind(kind)
    .bind(empty_to_none(body.base_url.as_deref()))
    .bind(empty_to_none(body.model.as_deref()))
    .bind(key)
    .bind(&ts)
    .execute(&state.pool)
    .await?;
    Ok(Json(load_key(&state, &user.id).await?))
}

async fn delete_key(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<LlmKeyResponse>, AppError> {
    sqlx::query("DELETE FROM llm_keys WHERE user_id = ?")
        .bind(&user.id)
        .execute(&state.pool)
        .await?;
    Ok(Json(LlmKeyResponse {
        has_key: false,
        kind: None,
        base_url: None,
        model: None,
        api_key: None,
    }))
}

#[derive(Debug, FromRow)]
struct LlmKeyRow {
    kind: String,
    base_url: Option<String>,
    model: Option<String>,
    api_key: String,
}

async fn load_key(state: &AppState, user_id: &str) -> Result<LlmKeyResponse, AppError> {
    let row = sqlx::query_as::<_, LlmKeyRow>(
        "SELECT kind, base_url, model, api_key FROM llm_keys WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(match row {
        Some(row) => LlmKeyResponse {
            has_key: true,
            kind: Some(row.kind),
            base_url: row.base_url,
            model: row.model,
            api_key: Some(row.api_key),
        },
        None => LlmKeyResponse {
            has_key: false,
            kind: None,
            base_url: None,
            model: None,
            api_key: None,
        },
    })
}

fn empty_to_none(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}
