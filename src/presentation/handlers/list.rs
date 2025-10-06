use crate::domain::entities::list::List;
use crate::domain::errors::app_error::AppError;
use crate::domain::value_objects::pagination::PaginationQuery;
use axum::{Extension, Json, extract::Query};
use serde::Serialize;
use sqlx::PgPool;
use tracing::error;

#[derive(Serialize)]
pub struct ListResponse {
    pub id: uuid::Uuid,
    pub title: String,
    pub description: String,
    pub is_public: bool,
    pub last_edited_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<List> for ListResponse {
    fn from(list: List) -> Self {
        Self {
            id: list.id,
            title: list.title,
            description: list.description,
            is_public: list.is_public,
            last_edited_at: list.last_edited_at,
            created_at: list.created_at,
            updated_at: list.updated_at,
        }
    }
}

pub async fn get_enabled_lists(
    Extension(pool): Extension<PgPool>,
    Query(pagination): Query<PaginationQuery>,
) -> Result<Json<Vec<ListResponse>>, AppError> {
    if let Err(e) = pagination.validate() {
        return Err(AppError::ValidationError(e));
    }

    let lists: Vec<List> = sqlx::query_as::<_, List>(
        "SELECT
            id,
            title,
            description,
            deleted_at,
            is_public,
            last_edited_at,
            created_at,
            updated_at
         FROM lists
         WHERE deleted_at IS NULL
         ORDER BY created_at DESC
         LIMIT $1 OFFSET $2",
    )
    .bind(pagination.limit as i64)
    .bind(pagination.offset() as i64)
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        error!("Database error in get_enabled_lists: {:?}", e);
        AppError::InternalServerError
    })?;

    let response: Vec<ListResponse> = lists.into_iter().map(ListResponse::from).collect();
    Ok(Json(response))
}
