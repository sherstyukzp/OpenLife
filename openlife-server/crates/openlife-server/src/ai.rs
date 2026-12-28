use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use axum::routing::{get, post};
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/chat/completions", post(not_implemented))
        .route("/speech", post(not_implemented))
        .route("/conversations", get(not_implemented))
}

async fn not_implemented(_user: AuthUser) -> Result<(), AppError> {
    Err(AppError::NotImplemented)
}
