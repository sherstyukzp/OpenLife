pub mod ai;
pub mod artifacts;
pub mod auth;
pub mod backup;
pub mod bootstrap;
pub mod config;
pub mod db;
pub mod dto;
pub mod extractors;
pub mod finance;
pub mod http;
pub mod mcp;
pub mod mdns;
pub mod models;
pub mod openapi;
pub mod routers;
pub mod services;
pub mod state;
pub mod sync;
pub mod util;
pub mod web;

pub use config::Config;
pub use http::{AppError, ListQuery};
pub use state::AppState;

use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(web::router())
        .merge(routers::health::router())
        .merge(openapi::router())
        .nest("/v1", v1_router())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn v1_router() -> Router<AppState> {
    Router::new()
        .merge(
            Router::new()
                .merge(auth::router())
                .merge(routers::users::router())
                .merge(routers::projects::router())
                .merge(routers::goals::router())
                .merge(routers::habits::router())
                .merge(routers::tasks::router())
                .merge(routers::notes::router())
                .merge(routers::channel_messages::router())
                .merge(sync::router())
                .merge(finance::router())
                .merge(ai::router())
                .merge(backup::router())
                .merge(mcp::router())
                .layer(RequestBodyLimitLayer::new(
                    openlife_core::MAX_PAYLOAD_SIZE_BYTES + 64 * 1024,
                )),
        )
        .merge(artifacts::router())
}
