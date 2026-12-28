pub mod invite;
pub mod jwt;
pub mod pairing;

use crate::dto::{
    ApiKeyCreate, ApiKeyCreated, ApiKeyListItem, InviteResponse, LoginRequest, PairCompleteRequest,
    PairStartResponse, RefreshRequest, RegisterRequest, TokenResponse, UserListItem,
};
use crate::extractors::{AdminUser, AuthUser};
use crate::http::AppError;
use crate::state::AppState;
use crate::util::{new_id, now};
use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::{Path, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use openlife_core::{ROLE_ADMIN, ROLE_MEMBER};
use rand::Rng;
use sha2::{Digest, Sha256};
use sqlx::{Sqlite, Transaction};

const USER_COLS: &str = "id, email, hashed_password, display_name, created_at, updated_at, role";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/token", post(token))
        .route("/auth/refresh", post(refresh))
        .route("/auth/invite", post(create_invite))
        .route("/auth/invite/{code}", delete(revoke_invite))
        .route("/auth/users", get(list_users))
        .route("/auth/pair/start", post(pair_start))
        .route("/auth/pair/complete", post(pair_complete))
        .route("/auth/api-keys", get(list_keys).post(create_key))
        .route("/auth/api-keys/{id}", delete(revoke_key))
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|_| AppError::Unauthorized("Невалідний email або пароль".into()))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

pub async fn user_count(state: &AppState) -> Result<i64, AppError> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await?;
    Ok(n)
}

pub async fn admin_count(state: &AppState) -> Result<i64, AppError> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE role = ?")
        .bind(ROLE_ADMIN)
        .fetch_one(&state.pool)
        .await?;
    Ok(n)
}

pub async fn issue_for_user(
    state: &AppState,
    user_id: &str,
    device_id: Option<String>,
) -> Result<TokenResponse, AppError> {
    let (role,): (String,) = sqlx::query_as("SELECT role FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Невалідний токен".into()))?;
    jwt::issue_pair(&state.config.secret_key, user_id, &role, device_id)
}

async fn insert_device(
    tx: &mut Transaction<'_, Sqlite>,
    user_id: &str,
    device_id: &str,
    device_name: Option<&str>,
    platform: Option<&str>,
) -> Result<(), AppError> {
    let ts = now();
    let did = new_id();
    sqlx::query(
        "INSERT INTO devices (id, user_id, device_id, name, platform, paired_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT(user_id, device_id) DO UPDATE SET
            name = excluded.name,
            platform = excluded.platform,
            paired_at = excluded.paired_at",
    )
    .bind(&did)
    .bind(user_id)
    .bind(device_id)
    .bind(device_name)
    .bind(platform)
    .bind(&ts)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn register_user(
    state: &AppState,
    body: &RegisterRequest,
) -> Result<TokenResponse, AppError> {
    if body.password.len() < 6 || body.password.len() > 128 {
        return Err(AppError::Validation(
            "Пароль має бути від 6 до 128 символів".into(),
        ));
    }
    let email = body.email.trim().to_lowercase();
    if !email.contains('@') {
        return Err(AppError::Validation("Невалідний email".into()));
    }

    let user_id = new_id();
    let ts = now();
    let hash = hash_password(&body.password)?;
    let mut tx = state.pool.begin().await?;
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await?;
    let invite_code = body
        .invite_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let role = if n == 0 {
        ROLE_ADMIN
    } else {
        let Some(code) = invite_code.as_deref() else {
            return Err(AppError::InviteRequired);
        };
        invite::require_open(&mut tx, code).await?;
        ROLE_MEMBER
    };

    sqlx::query(
        "INSERT INTO users (id, email, hashed_password, display_name, created_at, updated_at, role)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&user_id)
    .bind(&email)
    .bind(&hash)
    .bind(&body.display_name)
    .bind(&ts)
    .bind(&ts)
    .bind(role)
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
    if role == ROLE_MEMBER {
        if let Some(code) = invite_code.as_deref() {
            invite::consume(&mut tx, code, &user_id).await?;
        }
    }

    let device_id = body
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(device_id) = device_id {
        insert_device(
            &mut tx,
            &user_id,
            device_id,
            body.device_name.as_deref(),
            body.platform.as_deref(),
        )
        .await?;
    }

    tx.commit().await?;
    jwt::issue_pair(
        &state.config.secret_key,
        &user_id,
        role,
        device_id.map(ToOwned::to_owned),
    )
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let tokens = register_user(&state, &body).await?;
    Ok(Json(tokens))
}

async fn token(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let email = body.email.trim().to_lowercase();
    let row = sqlx::query_as::<_, crate::models::UserRow>(&format!(
        "SELECT {USER_COLS} FROM users WHERE email = ?"
    ))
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
        &row.role,
        None,
    )?))
}

async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let claims = jwt::decode_refresh(&state.config.secret_key, &body.refresh_token)?;
    Ok(Json(
        issue_for_user(&state, &claims.sub, claims.device_id.clone()).await?,
    ))
}

async fn create_invite(
    State(state): State<AppState>,
    admin: AdminUser,
) -> Result<Json<InviteResponse>, AppError> {
    let resp = invite::start(&state, &admin.0.id).await?;
    Ok(Json(resp))
}

async fn revoke_invite(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(code): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    invite::revoke(&state, &code).await?;
    Ok(Json(serde_json::json!({ "revoked": true })))
}

async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<Json<Vec<UserListItem>>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT id, email, role, created_at FROM users ORDER BY created_at ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, email, role, created_at)| UserListItem {
                id,
                email,
                role,
                created_at,
            })
            .collect(),
    ))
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
    let n: u32 = rand::thread_rng().gen();
    let prefix = format!("{n:08x}")[..8].to_string();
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
