use axum::{extract::State, response::IntoResponse, Json};
use tower_cookies::{Cookie, Cookies};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde::Deserialize;
use utoipa::ToSchema;
use std::sync::Arc;

use crate::{
    auth::{google::GoogleTokenVerifier, session::create_jwt, session::verify_jwt},
    entities::{prelude::Users, users, users::Column},
    error::AppError,
    config::Config,
};

#[derive(Deserialize, ToSchema)]
pub struct GoogleIdTokenPayload {
    pub id_token: String,
}

#[utoipa::path(
    post,
    path = "/auth/google/verify",
    request_body = GoogleIdTokenPayload,
    responses(
        (status = 200, description = "Login successful, sets auth cookie"),
        (status = 401, description = "Invalid Google token")
    )
)]
pub async fn verify_google_token(
    State(config): State<Arc<Config>>,
    State(db): State<DatabaseConnection>,
    cookies: Cookies,
    Json(payload): Json<GoogleIdTokenPayload>,
) -> Result<impl IntoResponse, AppError> {
    let verifier = GoogleTokenVerifier::new(&config.google_client_id);

    let claims = verifier
        .verify(&payload.id_token)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    let existing = Users::find()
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

    let mut cookie = Cookie::new("auth_token", jwt);
    cookie.set_http_only(true);
    cookie.set_secure(true);           // requires HTTPS in production — see note below
    cookie.set_same_site(tower_cookies::cookie::SameSite::Lax);
    cookie.set_path("/");
    cookie.set_max_age(tower_cookies::cookie::time::Duration::hours(24));

    cookies.add(cookie);

    Ok(Json(serde_json::json!({ "message": "Logged in successfully" })))
}


#[utoipa::path(
    post,
    path = "/auth/logout",
    responses(
        (status = 200, description = "Logged out successfully")
    )
)]
pub async fn logout(cookies: Cookies) -> impl IntoResponse {
    let mut cookie = Cookie::new("auth_token", "");
    cookie.set_path("/");
    cookie.set_http_only(true);
    cookie.set_max_age(tower_cookies::cookie::time::Duration::seconds(0));

    cookies.add(cookie);

    Json(serde_json::json!({ "message": "Logged out successfully" }))
}

#[utoipa::path(
    get,
    path = "/auth/session",
    responses(
        (status = 200, description = "Current logged-in user"),
        (status = 401, description = "Not authenticated")
    )
)]
pub async fn get_session(
    State(config): State<Arc<Config>>,
    State(db): State<DatabaseConnection>,
    cookies: Cookies,
) -> Result<Json<serde_json::Value>, AppError> {
    let token = cookies
        .get("auth_token")
        .map(|c| c.value().to_string())
        .ok_or(AppError::Unauthorized)?;

    let claims = verify_jwt(&config.jwt_secret, &token)
        .map_err(|_| AppError::Unauthorized)?;

    let user_id: i32 = claims.sub.parse().map_err(|_| AppError::Unauthorized)?;

    let user = Users::find_by_id(user_id)
        .one(&db)
        .await?
        .ok_or(AppError::Unauthorized)?;

    Ok(Json(serde_json::json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
    })))
}
