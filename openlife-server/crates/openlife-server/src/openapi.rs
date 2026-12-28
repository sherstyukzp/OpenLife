use crate::dto::{
    AccountCreate, AccountResponse, HealthResponse, InviteResponse, MetaResponse, RegisterRequest,
    TaskCreate, TaskResponse, TokenResponse, TxnCreate, TxnResponse,
};
use crate::routers::health::health;
use crate::routers::tasks::create as create_task;
use crate::state::AppState;
use axum::Router;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(crate::routers::health::health, crate::routers::tasks::create, crate::finance::create_txn),
    components(schemas(
        HealthResponse,
        MetaResponse,
        RegisterRequest,
        InviteResponse,
        TokenResponse,
        TaskCreate,
        TaskResponse,
        AccountCreate,
        AccountResponse,
        TxnCreate,
        TxnResponse
    )),
    info(title = "OpenLife LAN API", version = openlife_core::VERSION)
)]
struct ApiDoc;

pub fn router() -> Router<AppState> {
    let _ = health;
    let _ = create_task;
    SwaggerUi::new("/docs")
        .url("/openapi.json", ApiDoc::openapi())
        .into()
}
