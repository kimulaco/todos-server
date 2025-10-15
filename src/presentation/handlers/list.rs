use crate::domain::entities::list::List;
use crate::domain::errors::app_error::AppError;
use crate::domain::value_objects::pagination::PaginationQuery;
use crate::presentation::extractors::list_id_path::ListIdPath;
use crate::presentation::extractors::validated_json::ValidatedJson;
use axum::{
    Extension, Json,
    extract::Query,
    http::{HeaderMap, StatusCode},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tracing::error;
use uuid::Uuid;
use validator::Validate;

#[derive(Serialize)]
pub struct ListResponse {
    pub id: Uuid,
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

#[derive(Deserialize, Validate)]
pub struct CreateListRequest {
    #[validate(required(message = "タイトルは必須です"))]
    #[validate(length(
        min = 1,
        max = 255,
        message = "タイトルは1文字以上255文字以下で入力してください"
    ))]
    pub title: Option<String>,

    #[validate(required(message = "説明は必須です"))]
    #[validate(length(max = 1000, message = "説明は1000文字以下で入力してください"))]
    pub description: Option<String>,

    #[validate(required(message = "公開設定の選択は必須です"))]
    pub is_public: Option<bool>,
}

#[derive(Serialize)]
pub struct CreateListResponse {
    pub id: Uuid,
}

#[derive(Deserialize, Validate)]
pub struct UpdateListRequest {
    #[validate(required(message = "タイトルは必須です"))]
    #[validate(length(
        min = 1,
        max = 255,
        message = "タイトルは1文字以上255文字以下で入力してください"
    ))]
    pub title: Option<String>,

    #[validate(required(message = "説明は必須です"))]
    #[validate(length(max = 1000, message = "説明は1000文字以下で入力してください"))]
    pub description: Option<String>,

    #[validate(required(message = "公開設定の選択は必須です"))]
    pub is_public: Option<bool>,
}

#[derive(Serialize)]
pub struct UpdateListResponse {
    pub id: Uuid,
}

pub async fn get_enabled_list(
    Extension(pool): Extension<PgPool>,
    ListIdPath(id): ListIdPath,
) -> Result<Json<ListResponse>, AppError> {
    let list: List = sqlx::query_as::<_, List>(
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
         WHERE id = $1
            AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AppError::NotFound,
        _ => {
            error!("Database error in get_enabled_list: {:?}", e);
            AppError::InternalServerError
        }
    })?;

    Ok(Json(ListResponse::from(list)))
}

pub async fn add_list(
    Extension(pool): Extension<PgPool>,
    ValidatedJson(req): ValidatedJson<CreateListRequest>,
) -> Result<(StatusCode, HeaderMap, Json<CreateListResponse>), AppError> {
    let created_id: (Uuid,) = sqlx::query_as(
        "INSERT INTO lists (title, description, is_public) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(req.title.unwrap())
    .bind(req.description.unwrap())
    .bind(req.is_public.unwrap())
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        error!("Database error in add_list: {:?}", e);
        AppError::InternalServerError
    })?;

    let mut headers = HeaderMap::new();
    headers.insert(
        "Location",
        format!("/api/lists/{}", created_id.0).parse().unwrap(),
    );

    Ok((
        StatusCode::CREATED,
        headers,
        Json(CreateListResponse { id: created_id.0 }),
    ))
}

pub async fn update_list(
    Extension(pool): Extension<PgPool>,
    ListIdPath(id): ListIdPath,
    ValidatedJson(req): ValidatedJson<UpdateListRequest>,
) -> Result<(StatusCode, HeaderMap, Json<UpdateListResponse>), AppError> {
    let now = Utc::now();

    let updated_id: (Uuid,) = sqlx::query_as(
        "UPDATE lists
         SET title = $1, description = $2, is_public = $3, last_edited_at = $4
         WHERE id = $5 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(req.title.unwrap())
    .bind(req.description.unwrap())
    .bind(req.is_public.unwrap())
    .bind(now)
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => AppError::NotFound,
        _ => {
            error!("Database error in update_list: {:?}", e);
            AppError::InternalServerError
        }
    })?;

    let mut headers = HeaderMap::new();
    headers.insert(
        "Location",
        format!("/api/lists/{}", updated_id.0).parse().unwrap(),
    );

    Ok((
        StatusCode::OK,
        headers,
        Json(UpdateListResponse { id: updated_id.0 }),
    ))
}

pub async fn delete_list(
    Extension(pool): Extension<PgPool>,
    ListIdPath(id): ListIdPath,
) -> Result<StatusCode, AppError> {
    let now = Utc::now();

    sqlx::query(
        "UPDATE lists
         SET deleted_at = $1
         WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(now)
    .bind(id)
    .execute(&pool)
    .await
    .map_err(|e| {
        error!("Database error in delete_list: {:?}", e);
        AppError::InternalServerError
    })
    .and_then(|result| {
        if result.rows_affected() == 0 {
            Err(AppError::NotFound)
        } else {
            Ok(StatusCode::NO_CONTENT)
        }
    })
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
