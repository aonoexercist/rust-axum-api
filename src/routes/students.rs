use axum::{extract::{Path, State}, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, ModelTrait, Set};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::entities::{prelude::Students, students};
use crate::error::AppError;

#[derive(Serialize, ToSchema)]
pub struct StudentResponse {
    pub id: i32,
    pub name: String,
}

impl From<students::Model> for StudentResponse {
    fn from(model: students::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct CreateStudent {
    pub name: String,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateStudent {
    pub name: String,
}

#[utoipa::path(
    get,
    path = "/students",
    responses(
        (status = 200, description = "List all students", body = [StudentResponse])
    )
)]
pub async fn get_students(State(db): State<DatabaseConnection>) -> Result<Json<Vec<StudentResponse>>, AppError> {
    let all_students = Students::find().all(&db).await?;
    Ok(Json(all_students.into_iter().map(StudentResponse::from).collect()))
}

#[utoipa::path(
    get,
    path = "/students/{id}",
    params(("id" = i32, Path, description = "Student ID")),
    responses(
        (status = 200, description = "Student found", body = StudentResponse),
        (status = 404, description = "Student not found")
    )
)]
pub async fn get_student(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<StudentResponse>, AppError> {
    let found = Students::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    Ok(Json(found.into()))
}

#[utoipa::path(
    post,
    path = "/students",
    request_body = CreateStudent,
    responses(
        (status = 200, description = "Student created", body = StudentResponse)
    )
)]
pub async fn create_student(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateStudent>,
) -> Result<Json<StudentResponse>, AppError> {
    let new_student = students::ActiveModel {
        name: Set(payload.name),
        ..Default::default()
    };
    let saved = new_student.insert(&db).await?;
    Ok(Json(saved.into()))
}

#[utoipa::path(
    put,
    path = "/students/{id}",
    params(("id" = i32, Path, description = "Student ID")),
    request_body = UpdateStudent,
    responses(
        (status = 200, description = "Student updated", body = StudentResponse),
        (status = 404, description = "Student not found")
    )
)]
pub async fn update_student(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateStudent>,
) -> Result<Json<StudentResponse>, AppError> {
    let existing = Students::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    let mut active: students::ActiveModel = existing.into();
    active.name = Set(payload.name);
    let updated = active.update(&db).await?;
    Ok(Json(updated.into()))
}

#[utoipa::path(
    delete,
    path = "/students/{id}",
    params(("id" = i32, Path, description = "Student ID")),
    responses(
        (status = 204, description = "Student deleted"),
        (status = 404, description = "Student not found")
    )
)]
pub async fn delete_student(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let existing = Students::find_by_id(id).one(&db).await?.ok_or(AppError::NotFound)?;
    existing.delete(&db).await?;
    Ok(StatusCode::NO_CONTENT)
}