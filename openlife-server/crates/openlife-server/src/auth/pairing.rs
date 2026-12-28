use crate::dto::{PairCompleteRequest, PairStartResponse, TokenResponse};
use crate::http::AppError;
use crate::state::AppState;
use crate::util::{new_id, now};
use chrono::{Duration, Utc};
use rand::Rng;

pub async fn start(state: &AppState, user_id: &str) -> Result<PairStartResponse, AppError> {
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    let id = new_id();
    let expires = (Utc::now() + Duration::minutes(5)).to_rfc3339();
    sqlx::query(
        "INSERT INTO pairing_sessions (id, user_id, code, expires_at, consumed_at)
         VALUES (?, ?, ?, ?, NULL)",
    )
    .bind(&id)
    .bind(user_id)
    .bind(&code)
    .bind(&expires)
    .execute(&state.pool)
    .await?;
    let qr_payload = serde_json::json!({
        "url": format!("http://openlife.local:{}", state.config.port()),
        "code": code,
        "version": openlife_core::VERSION,
    })
    .to_string();
    Ok(PairStartResponse {
        code,
        expires_in: 300,
        qr_payload,
    })
}

pub async fn complete(
    state: &AppState,
    body: PairCompleteRequest,
) -> Result<TokenResponse, AppError> {
    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT id, user_id, expires_at, consumed_at FROM pairing_sessions WHERE code = ?",
    )
    .bind(&body.code)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Невалідний код pairing".into()))?;
    let (sid, user_id, expires_at, consumed) = row;
    if consumed.is_some() {
        return Err(AppError::Unauthorized("Код pairing уже використано".into()));
    }
    if expires_at < now() {
        return Err(AppError::Unauthorized("Код pairing протерміновано".into()));
    }
    let ts = now();
    let did = new_id();
    sqlx::query("UPDATE pairing_sessions SET consumed_at = ? WHERE id = ?")
        .bind(&ts)
        .bind(&sid)
        .execute(&state.pool)
        .await?;
    sqlx::query(
        "INSERT INTO devices (id, user_id, device_id, name, platform, paired_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT(user_id, device_id) DO UPDATE SET name = excluded.name, platform = excluded.platform, paired_at = excluded.paired_at",
    )
    .bind(&did)
    .bind(&user_id)
    .bind(&body.device_id)
    .bind(&body.device_name)
    .bind(&body.platform)
    .bind(&ts)
    .execute(&state.pool)
    .await?;
    crate::auth::jwt::issue_pair(&state.config.secret_key, &user_id, Some(body.device_id))
}
