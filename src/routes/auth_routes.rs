use axum::{extract::State, Json};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde::Deserialize;

use crate::{
    auth::{google::GoogleTokenVerifier, session::create_jwt},
    entities::users::{self, Entity as UserEntity, Column},
    error::AppError,
    config::Config,
};
use std::sync::Arc;

#[derive(Deserialize)]
pub struct GoogleIdTokenPayload {
    pub id_token: String,
}

pub async fn verify_google_token(
    State(config): State<Arc<Config>>,
    State(db): State<DatabaseConnection>,
    Json(payload): Json<GoogleIdTokenPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let verifier = GoogleTokenVerifier::new(&config.google_client_id);

    let claims = verifier
        .verify(&payload.id_token)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    let existing = UserEntity::find()
        .filter(Column::GoogleId.eq(claims.sub.clone()))
        .one(&db)
        .await?;

    let saved_user = match existing {
        Some(u) => u,
        None => {
            let new_user = users::ActiveModel {
                name: Set(claims.name.clone().unwrap_or_default()),
                email: Set(Some(claims.email.clone())),
                google_id: Set(Some(claims.sub.clone())),
                ..Default::default()
            };
            new_user.insert(&db).await?
        }
    };

    let jwt = create_jwt(&config.jwt_secret, &saved_user.id.to_string(), &claims.email);

    Ok(Json(serde_json::json!({ "token": jwt })))
}