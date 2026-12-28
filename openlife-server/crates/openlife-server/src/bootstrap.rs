use crate::auth;
use crate::http::AppError;
use crate::state::AppState;

pub async fn maybe_bootstrap(state: &AppState) -> Result<(), AppError> {
    if auth::user_count(state).await? == 0 {
        tracing::warn!("немає користувачів — зареєструйте першого з телефону");
    }
    Ok(())
}
