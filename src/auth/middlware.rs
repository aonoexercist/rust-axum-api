use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use tower_cookies::Cookies;
use std::sync::Arc;

use crate::{auth::session::verify_jwt, config::Config, error::AppError};

pub async fn require_auth(
    State(config): State<Arc<Config>>,
    cookies: Cookies,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = cookies
        .get("auth_token")
        .map(|c| c.value().to_string())
        .ok_or(AppError::Unauthorized)?;

    let _claims = verify_jwt(&config.jwt_secret, &token)
        .map_err(|_| AppError::Unauthorized)?;

    Ok(next.run(request).await)
}