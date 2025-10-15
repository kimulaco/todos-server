use crate::domain::errors::app_error::AppError;
use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;
use validator::Validate;

pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(data) = Json::<T>::from_request(req, state)
            .await
            .map_err(|e| AppError::ValidationError(e.to_string()))?;

        data.validate().map_err(|e| {
            let messages: Vec<String> = e
                .field_errors()
                .values()
                .flat_map(|errors| {
                    errors
                        .iter()
                        .map(|e| e.message.clone().unwrap().to_string())
                })
                .collect();
            AppError::ValidationError(messages.join(", "))
        })?;

        Ok(ValidatedJson(data))
    }
}
