use crate::state::AppState;
use axum::response::Html;
use axum::routing::get;
use axum::Router;

const MODELS_PAGE: &str = include_str!("web/models.html");

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(models_page))
        .route("/models", get(models_page))
}

async fn models_page() -> Html<&'static str> {
    Html(MODELS_PAGE)
}
