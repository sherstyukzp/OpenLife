use crate::http::AppError;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::{HeaderName, AUTHORIZATION};
use axum::http::request::Parts;
use openlife_core::ROLE_ADMIN;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: String,
    pub device_id: Option<String>,
    pub role: String,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == ROLE_ADMIN
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let mut user = if let Some(api_key) = parts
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
        user.role = load_role(state, &user.id).await?;
        Ok(user)
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if !user.is_admin() {
            return Err(AppError::Forbidden("Лише адміністратор".into()));
        }
        Ok(AdminUser(user))
    }
}

async fn load_role(state: &AppState, user_id: &str) -> Result<String, AppError> {
    let row = sqlx::query_as::<_, (String,)>("SELECT role FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    row.map(|r| r.0)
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
