pub mod client;
pub mod commands;
pub mod config;
pub mod events;
pub mod features;
pub mod logger;
pub mod services;

use std::sync::Arc;

use tokio::sync::RwLock;
use tokio_rusqlite::Connection;
use tracing::Level;

use crate::{client::MistralClient, config::BotConfig, services::db::Database};

pub type MistralResult<T> = Result<T, Error>;
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub struct Data {
    config: Arc<RwLock<BotConfig>>,
    db: Connection,
}
pub type Context<'a> = poise::Context<'a, Data, Error>;

#[tokio::main]
async fn main() -> MistralResult<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi_sanitization(false)
        .init();
    dotenvy::dotenv().ok();

    let db_conn = Database::init("/app/data/mistral.db").await?;

    MistralClient::start_bot(db_conn).await?;

    Ok(())
}
