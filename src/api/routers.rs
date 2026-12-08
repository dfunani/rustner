use axum::{
    Router,
    routing::{get, post},
};

use crate::api::controllers;
use crate::models::api::AppState;

pub fn register_health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(controllers::health))
        .route("/version", get(controllers::version))
}

pub fn register_v1_routes() -> Router<AppState> {
    Router::new().route("/shorten", post(controllers::shorten))
}

pub fn register_short_routes() -> Router<AppState> {
    Router::new().route("/{code}", get(controllers::short_code))
}

pub fn register_redirect_routes() -> Router<AppState> {
    Router::new().route("/pages/{id}", get(controllers::redirect_page))
}
