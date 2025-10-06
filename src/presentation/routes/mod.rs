use crate::presentation::handlers::{health, list};
use axum::Router;
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub fn create_routes() -> Router {
    let api_routes = Router::new()
        .route("/health", get(health::handler))
        .route("/list", get(list::get_enabled_lists))
        .route("/list/{id}", get(list::get_enabled_list));

    Router::new()
        .nest("/api", api_routes)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
}
