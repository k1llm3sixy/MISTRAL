pub mod models;

use std::{env::var, net::SocketAddr, time::Duration};

use axum::{
    BoxError, Json, Router,
    error_handling::HandleErrorLayer,
    http::StatusCode,
    routing::{get, post},
};
use models::*;
use tokio::{net::TcpListener, signal};
use tokio_rusqlite::Connection;
use tower::{ServiceBuilder, buffer::BufferLayer, limit::RateLimitLayer};
use tower_http::{limit::RequestBodyLimitLayer, timeout::TimeoutLayer, trace::TraceLayer};
use tracing::info;

use crate::handlers::{link::handle_link_account, logout::handle_logout};

impl ClientConfig {
    pub fn new(
        screenshots_webhook: String,
        schematics_webhook: String,
        logout_url: String,
        link_url: String,
    ) -> Self {
        Self {
            screenshots_webhook,
            schematics_webhook,
            logout_url,
            link_url,
        }
    }
}

impl LogoutRequest {
    pub fn validate(&self) -> Result<(), String> {
        info!("Попытка валидации выхода для игрока: {}", self.nickname);
        
        if self.nickname.is_empty() || self.nickname.len() > 32 {
            return Err("Неверная длина никнейма".into());
        }
        if self.timestamp == 0 {
            return Err("Неверный timestamp".into());
        }

        Ok(())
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
            .route("/api/v1/link", post(handle_link_account))
            .route("/api/v1/config", get(get_config))
            .layer(TraceLayer::new_for_http())
            .layer(RequestBodyLimitLayer::new(32 * 1024))
            .layer(TimeoutLayer::with_status_code(
                StatusCode::SERVICE_UNAVAILABLE,
                Duration::from_secs(10),
            ))
            .layer(
                ServiceBuilder::new()
                    .layer(HandleErrorLayer::new(|err: BoxError| async move {
                        (
                            StatusCode::TOO_MANY_REQUESTS,
                            format!("Ошибка лимита: {}", err),
                        )
                    }))
                    .layer(BufferLayer::new(1024))
                    .layer(RateLimitLayer::new(5, Duration::from_secs(1))),
            )
            .with_state(self.state);

        info!("Сервер запускается...");

        let listener = TcpListener::bind(self.addr).await?;
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                signal::ctrl_c().await.expect("Не удалось послушать ctrl-c");
                info!("Сервер выключается, сохраняем состояние...")
            })
            .await?;

        Ok(())
    }
}

async fn get_config() -> Json<ClientConfig> {
    Json(ClientConfig::new(
        var("SCREENSHOTS_WEBHOOK_URL").unwrap_or_default(),
        var("SCHEMATICS_WEBHOOK_URL").unwrap_or_default(),
        var("LOGOUT_URL").unwrap_or_default(),
        var("LINK_URL").unwrap_or_default(),
    ))
}
