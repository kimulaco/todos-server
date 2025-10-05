use crate::presentation::handlers::health;
use axum::Router;
use axum::routing::get;

pub fn create_routes() -> Router {
    let api_routes = Router::new().route("/health", get(health::handler));

    Router::new().nest("/api", api_routes)
}
