mod domain;
mod presentation;
mod usecase;

use axum::Extension;
use dotenv::dotenv;
use presentation::routes;
use sqlx::PgPool;
use std::env;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    dotenv().ok();

    let database_url =
        env::var("DATABASE_URL").map_err(|_| "DATABASE_URL environment variable must be set")?;

    info!("Connecting to database...");
    let pool = PgPool::connect(&database_url).await.map_err(|e| {
        error!("Failed to connect to database: {}", e);
        e
    })?;

    let app = routes::create_routes().layer(Extension(pool));

    let port = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);

    info!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.map_err(|e| {
        error!("Failed to bind to address {}: {}", addr, e);
        e
    })?;

    info!("Server running on http://{}", addr);
    axum::serve(listener, app).await.map_err(|e| {
        error!("Server error: {}", e);
        e
    })?;

    Ok(())
}
