use axum::{Json, http::StatusCode};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: i32,
}

pub async fn handler() -> (StatusCode, Json<HealthResponse>) {
    let response = HealthResponse { status: 200 };
    (StatusCode::OK, Json(response))
}
