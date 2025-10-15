use crate::domain::errors::app_error::AppError;
use axum::{
    extract::{FromRequestParts, Path},
    http::request::Parts,
};
use uuid::Uuid;

pub struct ListIdPath(pub Uuid);

impl<S> FromRequestParts<S> for ListIdPath
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(id) = Path::<Uuid>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::ListNotFound)?;

        Ok(ListIdPath(id))
    }
}
