use crate::dto::InviteResponse;
use crate::http::AppError;
use crate::state::AppState;
use crate::util::{new_id, now};
use chrono::{Duration, Utc};
use rand::Rng;
use sqlx::{Sqlite, Transaction};

pub const INVITE_TTL_SECS: i64 = 300;

const CODE_CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub fn random_code() -> String {
    let mut rng = rand::thread_rng();
    (0..8)
        .map(|_| {
            let idx = rng.gen_range(0..CODE_CHARS.len());
            CODE_CHARS[idx] as char
        })
        .collect()
}

pub async fn start(state: &AppState, admin_id: &str) -> Result<InviteResponse, AppError> {
    let code = random_code();
    let id = new_id();
    let expires = (Utc::now() + Duration::seconds(INVITE_TTL_SECS)).to_rfc3339();
    sqlx::query(
        "INSERT INTO invites (id, created_by_user_id, code, expires_at, consumed_at, consumed_by_user_id)
         VALUES (?, ?, ?, ?, NULL, NULL)",
    )
    .bind(&id)
    .bind(admin_id)
    .bind(&code)
    .bind(&expires)
    .execute(&state.pool)
    .await?;
    let qr_payload = serde_json::json!({
        "url": format!("http://openlife.local:{}", state.config.port()),
        "invite_code": code,
        "version": openlife_core::VERSION,
    })
    .to_string();
    Ok(InviteResponse {
        code,
        expires_in: INVITE_TTL_SECS,
        qr_payload,
    })
}

pub async fn revoke(state: &AppState, code: &str) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM invites WHERE code = ? AND consumed_at IS NULL")
        .bind(code)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Не знайдено".into()));
    }
    Ok(())
}

pub async fn require_open(tx: &mut Transaction<'_, Sqlite>, code: &str) -> Result<(), AppError> {
    let row = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT expires_at, consumed_at FROM invites WHERE code = ?",
    )
    .bind(code)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| {
        AppError::Unauthorized("Невалідний або протермінований код запрошення".into())
    })?;
    if row.1.is_some() {
        return Err(AppError::Unauthorized(
            "Код запрошення уже використано".into(),
        ));
    }
    if row.0 < now() {
        return Err(AppError::Unauthorized(
            "Код запрошення протерміновано".into(),
        ));
    }
    Ok(())
}

pub async fn consume(
    tx: &mut Transaction<'_, Sqlite>,
    code: &str,
    user_id: &str,
) -> Result<(), AppError> {
    let ts = now();
    let res = sqlx::query(
        "UPDATE invites
         SET consumed_at = ?, consumed_by_user_id = ?
         WHERE code = ? AND consumed_at IS NULL AND expires_at >= ?",
    )
    .bind(&ts)
    .bind(user_id)
    .bind(code)
    .bind(&ts)
    .execute(&mut **tx)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::Unauthorized(
            "Невалідний або протермінований код запрошення".into(),
        ));
    }
    Ok(())
}
