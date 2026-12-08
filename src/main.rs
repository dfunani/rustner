use std::time::Duration;

use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database};
use tokio;

mod api;
mod models;

const PORT: u16 = 8080;
const HOST: &str = "127.0.0.1";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut options = ConnectOptions::new("sqlite://./db.sqlite?mode=rwc");
    options
        .max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true) // disable SQLx logging
        .sqlx_logging_level(log::LevelFilter::Info)
        .set_schema_search_path("my_schema"); // set default Postgres schema

    let db = Database::connect(options).await?;
    match db.ping().await {
        Ok(_) => println!("Database connected successfully"),
        Err(e) => println!("Database connection failed: {}", e),
    }

    Migrator::up(&db, None).await?;

    let app_state = models::api::AppState { db };

    let app = api::APIBuilder::new()
        .root_routes()
        .health_routes()
        .v1_routes()
        .short_routes()
        .redirect_routes()
        .build()
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", HOST, PORT)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
