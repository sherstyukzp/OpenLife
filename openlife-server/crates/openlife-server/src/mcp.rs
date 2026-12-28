use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use axum::routing::get;
use axum::Router;

/// HTTP Streamable MCP is a v1 placeholder. Stdio (`openlife mcp`) is the v1 path.
pub fn router() -> Router<AppState> {
    Router::new().route("/mcp", get(not_implemented).post(not_implemented))
}

async fn not_implemented(_user: AuthUser) -> Result<(), AppError> {
    Err(AppError::NotImplemented)
}
