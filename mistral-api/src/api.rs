use std::{env::var, net::SocketAddr};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio_rusqlite::Connection;
use tracing::info;

use crate::db::Database;

#[derive(Deserialize, Debug)]
pub struct LogoutRequest {
    pub nickname: String,
    pub timestamp: u64,
}

#[derive(Clone)]
pub struct ApiState {
    pub db: Connection,
}

pub struct ApiService {
    addr: SocketAddr,
    state: ApiState,
}

#[derive(Serialize)]
struct ClientConfig {
    pub screenshots_webhook: String,
    pub schematics_webhook: String,
}

impl ClientConfig {
    pub fn new(screenshots_webhook: String, schematics_webhook: String) -> Self {
        Self {
            screenshots_webhook,
            schematics_webhook,
        }
    }
}

impl ApiService {
    pub fn new(db_conn: Connection) -> Self {
        let addr = "0.0.0.0:8080".parse::<SocketAddr>().unwrap();

        Self {
            addr,
            state: ApiState { db: db_conn },
        }
    }

    pub async fn start_server(self) -> Result<(), Box<dyn std::error::Error>> {
        let app = Router::new()
            .route("/api/v1/logout", post(handle_logout))
            .route("/api/v1/config", get(get_config))
            .with_state(self.state);

        info!("Сервер запускается...");

        let listener = TcpListener::bind(self.addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }
}

async fn handle_logout(
    State(state): State<ApiState>,
    Json(payload): Json<LogoutRequest>,
) -> StatusCode {
    let timestamp = payload.timestamp as i64;

    if let Err(e) = Database::save_last_seen(&state.db, payload.nickname, timestamp).await {
        eprintln!("{e}")
    }

    StatusCode::OK
}

async fn get_config() -> Json<ClientConfig> {
    Json(ClientConfig::new(
        var("SCREENSHOTS_WEBHOOK_URL").unwrap_or_default(),
        var("SCHEMATICS_WEBHOOK_URL").unwrap_or_default(),
    ))
}
