use tracing::Level;

use crate::{api::ApiService, db::Database};

pub mod api;
pub mod db;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi_sanitization(false)
        .init();
    dotenvy::dotenv().ok();

    let db_conn = Database::init("/app/data/mistral.db").await?;

    let api_service = ApiService::new(db_conn);
    api_service.start_server().await?;

    Ok(())
}
