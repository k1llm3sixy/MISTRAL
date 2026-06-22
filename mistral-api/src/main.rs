use std::env::var;

use tracing::Level;

use crate::{api::models::ApiService, db::Database};

pub mod api;
pub mod db;
pub mod errors;
pub mod handlers;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi_sanitization(false)
        .init();
    dotenvy::dotenv().ok();

    let db_conn = Database::init(&var("DB_PATH")?).await?;

    let api_service = ApiService::new(db_conn);

    if let Err(e) = api_service.start_server().await {
        eprintln!("{e:?}")
    }

    Ok(())
}
