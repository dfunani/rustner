use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};

use crate::models::api::{
    AppState, DatabaseStatus, HealthResponse, ProfileTemplate, RootResponse, ServiceStatus,
    ShortenRequest, VersionResponse,
};

use chrono::Utc;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;

use crate::models::database::{ActiveModel, Entity};
use askama::Template;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, Redirect},
};

static DATABASE: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
const DOMAIN: &str = "http://localhost:8080";

pub async fn short_code(State(state): State<AppState>, Path(code): Path<String>) -> Redirect {
    let url = Entity::find_by_id(code)
        .one(&state.db)
        .await
        .unwrap()
        .unwrap();
    Redirect::to(url.redirect_url.as_str())
}

pub async fn shorten(
    State(state): State<AppState>,
    Json(request): Json<HashMap<String, ShortenRequest>>,
) -> Result<Json<HashMap<String, String>>, StatusCode> {
    let mut response = HashMap::new();
    for (id, payload) in request.into_iter() {
        println!("ID: {}, URL: {}", id, payload.url);
        let code = nanoid::nanoid!(8, &nanoid::alphabet::SAFE[2..]);
        response.insert(id.clone(), format!("{}/{}", DOMAIN, code));

        let url = ActiveModel {
            code: Set(code.to_string()),
            redirect_url: Set(payload.url),
            page_id: Set(id),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
        };
        url.insert(&state.db).await.map_err(|e| {
            println!("Error inserting URL: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    }
    Ok(Json(response))
}

pub async fn root() -> Json<RootResponse> {
    Json(RootResponse {
        service: "Rustner - URL Shortener".to_string(),
        description: "URL Shortener Service".to_string(),
        version: "Version Unknown".to_string(),
        features: vec!["URL Shortening".to_string(), "URL Redirecting".to_string()],
    })
}

pub async fn redirect_page(Path(id): Path<String>) -> Html<String> {
    let template = ProfileTemplate {
        short_code: id.to_string(),
    };
    Html(template.render().unwrap())
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: ServiceStatus::ACTIVE,
        service: "Rustner - URL Shortener".to_string(),
        version: "Version Unknown".to_string(),
        database: DatabaseStatus::CONNECTED,
    })
}

pub async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        service: "Rustner - URL Shortener".to_string(),
        version: "Version Unknown".to_string(),
    })
}
