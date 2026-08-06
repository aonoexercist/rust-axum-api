use axum::{extract::{Path, State}, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, ModelTrait, Set};
use crate::entities::{prelude::Users, users};
use crate::error::AppError;
use utoipa::ToSchema;
use serde::Serialize;


#[derive(Serialize, ToSchema)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub email: Option<String>,
    pub google_id: Option<String>,
}

impl From<users::Model> for UserResponse {
    fn from(model: users::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            email: model.email,
            google_id: model.google_id,
        }
    }
}


#[utoipa::path(
    get,
    path = "/users",
    responses(
        (status = 200, description = "List all users", body = [UserResponse])
    )
)]
pub async fn get_users(State(db): State<DatabaseConnection>) -> Result<Json<Vec<UserResponse>>, AppError> {
    let all_users = Users::find().all(&db).await?;
    Ok(Json(all_users.into_iter().map(UserResponse::from).collect()))
}

#[utoipa::path(
    get,
    path = "/users/{id}",
    params(("id" = i32, Path, description = "User ID")),
    responses(
        (status = 200, description = "User found", body = UserResponse),
        (status = 404, description = "User not found")
    )
)]
pub async fn get_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<UserResponse>, AppError> {
    let found = Users::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    Ok(Json(UserResponse::from(found)))
}

#[derive(serde::Deserialize, ToSchema)]
pub struct CreateUser {
    pub name: String,
}

#[utoipa::path(
    post,
    path = "/users",
    request_body = CreateUser,
    responses(
        (status = 200, description = "User created", body = UserResponse)
    )
)]
pub async fn create_user(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<UserResponse>, AppError> {
    let new_user = users::ActiveModel {
        name: Set(payload.name),
        ..Default::default()
    };
    let saved = new_user.insert(&db).await?;
    Ok(Json(UserResponse::from(saved)))
}

#[derive(serde::Deserialize, ToSchema)]
pub struct UpdateUser {
    pub name: String,
}

#[utoipa::path(
    put,
    path = "/users/{id}",
    params(("id" = i32, Path, description = "User ID")),
    request_body = UpdateUser,
    responses(
        (status = 200, description = "User updated", body = UserResponse),
        (status = 404, description = "User not found")
    )
)]
pub async fn update_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateUser>,
) -> Result<Json<UserResponse>, AppError> {
    let existing = Users::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    let mut active: users::ActiveModel = existing.into();
    active.name = Set(payload.name);
    let updated = active.update(&db).await?;
    Ok(Json(UserResponse::from(updated)))
}

#[utoipa::path(
    delete,
    path = "/users/{id}",
    params(("id" = i32, Path, description = "User ID")),
    responses(
        (status = 204, description = "User deleted"),
        (status = 404, description = "User not found")
    )
)]
pub async fn delete_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let existing = Users::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    existing.delete(&db).await?;
    Ok(StatusCode::NO_CONTENT)
}