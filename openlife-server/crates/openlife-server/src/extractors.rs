use crate::http::AppError;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::{HeaderName, AUTHORIZATION};
use axum::http::request::Parts;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: String,
    pub device_id: Option<String>,
    /// Kept on the JWT claim for existing tokens; unused for authorization.
    pub role: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = if let Some(api_key) = parts
            .headers
            .get(HeaderName::from_static("x-api-key"))
            .and_then(|v| v.to_str().ok())
        {
            resolve_api_key(state, api_key).await?
        } else {
            let header = parts
                .headers
                .get(AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| AppError::Unauthorized("Відсутні дані для автентифікації".into()))?;
            let token = header
                .strip_prefix("Bearer ")
                .ok_or_else(|| AppError::Unauthorized("Невалідний токен".into()))?;
            crate::auth::jwt::decode_access(&state.config.secret_key, token)?
        };
        ensure_user(state, &user.id).await?;
        Ok(user)
    }
}

async fn ensure_user(state: &AppState, user_id: &str) -> Result<(), AppError> {
    let row = sqlx::query_as::<_, (i64,)>("SELECT 1 FROM users WHERE id = ? LIMIT 1")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    row.map(|_| ())
        .ok_or_else(|| AppError::Unauthorized("Невалідний токен".into()))
}

async fn resolve_api_key(state: &AppState, raw: &str) -> Result<AuthUser, AppError> {
    let rest = raw
        .strip_prefix("ol_")
        .ok_or_else(|| AppError::Unauthorized("Невалідний API-ключ".into()))?;
    let (prefix, secret) = rest
        .split_once('_')
        .ok_or_else(|| AppError::Unauthorized("Невалідний API-ключ".into()))?;
    let hash = hex::encode(Sha256::digest(secret.as_bytes()));
    let row = sqlx::query_as::<_, (String,)>(
        "SELECT user_id FROM api_keys
         WHERE key_prefix = ? AND secret_hash = ? AND revoked_at IS NULL",
    )
    .bind(prefix)
    .bind(hash)
    .fetch_optional(&state.pool)
    .await?;
    let user_id = row
        .map(|r| r.0)
        .ok_or_else(|| AppError::Unauthorized("Невалідний API-ключ".into()))?;
    Ok(AuthUser {
        id: user_id,
        device_id: None,
        role: String::new(),
    })
}
