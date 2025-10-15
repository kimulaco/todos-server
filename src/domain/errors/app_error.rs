use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tracing::error;

#[derive(Debug)]
pub enum AppError {
    DatabaseError(sqlx::Error),
    ValidationError(String),
    NotFound,
    ListNotFound,
    InternalServerError,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message, user_message) = match self {
            AppError::DatabaseError(e) => {
                error!("Database error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Database error".to_string(),
                    "An internal error occurred".to_string(),
                )
            }
            AppError::ValidationError(msg) => {
                (StatusCode::BAD_REQUEST, "Validation error".to_string(), msg)
            }
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "Not found".to_string(),
                "The requested resource was not found".to_string(),
            ),
            AppError::ListNotFound => (
                StatusCode::NOT_FOUND,
                "Not found".to_string(),
                "リストが見つかりませんでした".to_string(),
            ),
            AppError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
                "An internal error occurred".to_string(),
            ),
        };

        let body = Json(ErrorResponse {
            error: error_message,
            message: user_message,
        });

        (status, body).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err)
    }
}
