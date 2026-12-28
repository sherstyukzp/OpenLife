use crate::auth;
use crate::http::AppError;
use crate::state::AppState;

pub async fn maybe_bootstrap(state: &AppState) -> Result<(), AppError> {
    if auth::admin_count(state).await? == 0 {
        tracing::warn!("немає адміна — зареєструйте першого користувача з телефону");
    }
    Ok(())
}
