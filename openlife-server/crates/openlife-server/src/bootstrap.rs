use crate::http::AppError;
use crate::state::AppState;

pub async fn maybe_bootstrap(state: &AppState) -> Result<(), AppError> {
    let Some(email) = state.config.bootstrap_email.as_deref() else {
        return Ok(());
    };
    let Some(password) = state.config.bootstrap_password.as_deref() else {
        return Ok(());
    };
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await?;
    if n > 0 {
        return Ok(());
    }
    crate::auth::create_user(
        state,
        email,
        password,
        state.config.bootstrap_name.as_deref(),
    )
    .await?;
    tracing::info!(email, "bootstrapped first household user");
    Ok(())
}
