use crate::dto::{UserMePatch, UserMeResponse};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::UserRow;
use crate::state::AppState;
use crate::util::now;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

const USER_COLS: &str = "id, email, hashed_password, display_name, created_at, updated_at, role";

pub fn router() -> Router<AppState> {
    Router::new().route("/users/me", get(me).patch(patch_me))
}

async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<UserMeResponse>, AppError> {
    let row = fetch_me(&state, &user.id).await?;
    Ok(Json(to_resp(row)))
}

async fn patch_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<UserMePatch>,
) -> Result<Json<UserMeResponse>, AppError> {
    let Some(raw) = body.display_name else {
        return Err(AppError::Validation("Потрібне поле display_name".into()));
    };
    let display_name = {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    let ts = now();
    sqlx::query("UPDATE users SET display_name = ?, updated_at = ? WHERE id = ?")
        .bind(&display_name)
        .bind(&ts)
        .bind(&user.id)
        .execute(&state.pool)
        .await?;
    let row = fetch_me(&state, &user.id).await?;
    Ok(Json(to_resp(row)))
}

async fn fetch_me(state: &AppState, user_id: &str) -> Result<UserRow, AppError> {
    sqlx::query_as::<_, UserRow>(&format!("SELECT {USER_COLS} FROM users WHERE id = ?"))
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

fn to_resp(row: UserRow) -> UserMeResponse {
    UserMeResponse {
        id: row.id,
        email: row.email,
        display_name: row.display_name,
        role: row.role,
        created_at: row.created_at,
    }
}
