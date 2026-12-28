pub mod jwt;
pub mod pairing;

use crate::dto::{
    ApiKeyCreate, ApiKeyCreated, ApiKeyListItem, LoginRequest, PairCompleteRequest,
    PairStartResponse, RefreshRequest, RegisterRequest, TokenResponse,
};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use sha2::{Digest, Sha256};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/token", post(token))
        .route("/auth/refresh", post(refresh))
        .route("/auth/pair/start", post(pair_start))
        .route("/auth/pair/complete", post(pair_complete))
        .route("/auth/api-keys", get(list_keys).post(create_key))
        .route("/auth/api-keys/{id}", delete(revoke_key))
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    use argon2::password_hash::{rand_core::OsRng, SaltString};
    use argon2::{Argon2, PasswordHasher};
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    use argon2::{Argon2, PasswordHash, PasswordVerifier};
    let parsed = PasswordHash::new(hash)
        .map_err(|_| AppError::Unauthorized("Невалідний email або пароль".into()))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

async fn household_count(state: &AppState) -> Result<i64, AppError> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await?;
    Ok(n)
}

pub async fn create_user(
    state: &AppState,
    email: &str,
    password: &str,
    display_name: Option<&str>,
) -> Result<(String, TokenResponse), AppError> {
    if password.len() < 6 || password.len() > 128 {
        return Err(AppError::Validation(
            "Пароль має бути від 6 до 128 символів".into(),
        ));
    }
    if household_count(state).await? > 0 {
        return Err(AppError::HouseholdExists);
    }
    let email = email.trim().to_lowercase();
    if !email.contains('@') {
        return Err(AppError::Validation("Невалідний email".into()));
    }
    let user_id = new_id();
    let ts = now();
    let hash = hash_password(password)?;
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO users (id, email, hashed_password, display_name, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&user_id)
    .bind(&email)
    .bind(&hash)
    .bind(display_name)
    .bind(&ts)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO user_settings (user_id, time_format, week_start, weekend_days, timezone, created_at, updated_at)
         VALUES (?, '24h', 1, '[6,0]', 'Europe/Kyiv', ?, ?)",
    )
    .bind(&user_id)
    .bind(&ts)
    .bind(&ts)
    .execute(&mut *tx)
    .await?;
    crate::finance::insert_default_book(&mut tx, &user_id).await?;
    tx.commit().await?;
    let tokens = jwt::issue_pair(&state.config.secret_key, &user_id, None)?;
    Ok((user_id, tokens))
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let (_id, tokens) = create_user(
        &state,
        &body.email,
        &body.password,
        body.display_name.as_deref(),
    )
    .await?;
    Ok(Json(tokens))
}

async fn token(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let email = body.email.trim().to_lowercase();
    let row = sqlx::query_as::<_, crate::models::UserRow>(
        "SELECT id, email, hashed_password, display_name, created_at, updated_at FROM users WHERE email = ?",
    )
    .bind(&email)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Невалідний email або пароль".into()))?;
    if !verify_password(&body.password, &row.hashed_password)? {
        return Err(AppError::Unauthorized("Невалідний email або пароль".into()));
    }
    Ok(Json(jwt::issue_pair(
        &state.config.secret_key,
        &row.id,
        None,
    )?))
}

async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let claims = jwt::decode_refresh(&state.config.secret_key, &body.refresh_token)?;
    Ok(Json(jwt::issue_pair(
        &state.config.secret_key,
        &claims.sub,
        claims.device_id.clone(),
    )?))
}

async fn pair_start(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<PairStartResponse>, AppError> {
    let resp = pairing::start(&state, &user.id).await?;
    Ok(Json(resp))
}

async fn pair_complete(
    State(state): State<AppState>,
    Json(body): Json<PairCompleteRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let tokens = pairing::complete(&state, body).await?;
    Ok(Json(tokens))
}

async fn list_keys(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<ApiKeyListItem>>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, String, String, Option<String>)>(
        "SELECT id, name, key_prefix, created_at, revoked_at FROM api_keys WHERE user_id = ? ORDER BY created_at DESC",
    )
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(
                |(id, name, prefix, created_at, revoked_at)| ApiKeyListItem {
                    id,
                    name,
                    prefix,
                    created_at,
                    revoked_at,
                },
            )
            .collect(),
    ))
}

async fn create_key(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<ApiKeyCreate>,
) -> Result<Json<ApiKeyCreated>, AppError> {
    let id = new_id();
    let prefix: String = {
        use rand::Rng;
        let n: u32 = rand::thread_rng().gen();
        format!("{n:08x}")[..8].to_string()
    };
    let secret = new_id().replace('-', "");
    let hash = hex::encode(Sha256::digest(secret.as_bytes()));
    let ts = now();
    sqlx::query(
        "INSERT INTO api_keys (id, user_id, name, key_prefix, secret_hash, created_at, revoked_at)
         VALUES (?, ?, ?, ?, ?, ?, NULL)",
    )
    .bind(&id)
    .bind(&user.id)
    .bind(&body.name)
    .bind(&prefix)
    .bind(&hash)
    .bind(&ts)
    .execute(&state.pool)
    .await?;
    Ok(Json(ApiKeyCreated {
        key: format!("ol_{prefix}_{secret}"),
        id,
        name: body.name,
        prefix,
    }))
}

async fn revoke_key(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let ts = now();
    let res = sqlx::query(
        "UPDATE api_keys SET revoked_at = ? WHERE id = ? AND user_id = ? AND revoked_at IS NULL",
    )
    .bind(&ts)
    .bind(&id)
    .bind(&user.id)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Не знайдено".into()));
    }
    Ok(Json(serde_json::json!({ "revoked": true })))
}
