mod config;
mod db;
mod error;
mod entities;
mod auth;
mod routes;

use axum::{routing::{get, post}, Router};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use routes::users::{CreateUser, UpdateUser, UserResponse};
use routes::students::{CreateStudent, UpdateStudent, StudentResponse};
use tower_cookies::CookieManagerLayer;
use axum::middleware;

use config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Arc<Config>,
}

// Implement FromRef so individual State<T> extractors can pull sub-fields out of AppState
impl axum::extract::FromRef<AppState> for DatabaseConnection {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}
impl axum::extract::FromRef<AppState> for Arc<Config> {
    fn from_ref(state: &AppState) -> Self {
        state.config.clone()
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::users::get_users,
        routes::users::get_user,
        routes::users::create_user,
        routes::users::update_user,
        routes::users::delete_user,
        routes::students::get_students,
        routes::students::get_student,
        routes::students::create_student,
        routes::students::update_student,
        routes::students::delete_student,
    ),
    components(schemas(
        CreateUser, UpdateUser, UserResponse,
        CreateStudent, UpdateStudent, StudentResponse
    ))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let db = db::init_db(&config.database_url).await;

    let state = AppState {
        db,
        config: Arc::new(config),
    };

    let protected_routes = Router::new()
        .route("/users", get(routes::users::get_users).post(routes::users::create_user))
        .route("/users/:id", get(routes::users::get_user).put(routes::users::update_user).delete(routes::users::delete_user))
        .route("/students", get(routes::students::get_students).post(routes::students::create_student))
        .route("/students/:id", get(routes::students::get_student).put(routes::students::update_student).delete(routes::students::delete_student))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth::middleware::require_auth));

    let public_routes = Router::new()
        .route("/auth/google/verify", post(routes::auth_routes::verify_google_token))
        .route("/auth/logout", post(routes::auth_routes::logout))
        .route("/auth/session", get(routes::auth_routes::get_session));



    let app = Router::new()
        .merge(protected_routes)
        .merge(public_routes)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(CookieManagerLayer::new())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    println!("Swagger UI at http://localhost:3000/swagger-ui");
    axum::serve(listener, app).await.unwrap();
}