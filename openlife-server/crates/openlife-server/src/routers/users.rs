use crate::dto::UserMeResponse;
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::UserRow;
use crate::state::AppState;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

pub fn router() -> Router<AppState> {
    Router::new().route("/users/me", get(me))
}

async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<UserMeResponse>, AppError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, hashed_password, display_name, created_at, updated_at, role FROM users WHERE id = ?",
    )
    .bind(&user.id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    Ok(Json(UserMeResponse {
        id: row.id,
        email: row.email,
        display_name: row.display_name,
        role: row.role,
        created_at: row.created_at,
    }))
}
