use askama::Template;
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ShortenResponse {
    short_url: String,
}

#[derive(Template)]
#[template(path = "index.html")] // Looks in templates/profile.html
pub struct ProfileTemplate {
    pub short_code: String,
}

#[derive(Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

#[derive(Serialize)]
pub struct RootResponse {
    pub service: String,
    pub description: String,
    pub version: String,
    pub features: Vec<String>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: ServiceStatus,
    pub service: String,
    pub version: String,
    pub database: DatabaseStatus,
}

#[derive(Serialize)]
pub struct VersionResponse {
    pub service: String,
    pub version: String,
}

#[derive(Serialize)]
pub enum DatabaseStatus {
    CONNECTED,
    DISCONNECTED,
}

#[derive(Serialize)]
pub enum ServiceStatus {
    ACTIVE,
    INACTIVE,
}

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}
