use axum::{Json, extract::State, http::StatusCode};
use tracing::info;

use crate::{
    api::models::{ApiState, LinkRequest},
    db::Database,
    errors::ApiError,
};

pub async fn handle_link_account(
    State(state): State<ApiState>,
    Json(payload): Json<LinkRequest>,
) -> Result<StatusCode, ApiError> {
    info!("Попытка привязки аккаунта: {}", payload.uuid);

    if payload.uuid.len() < 32 {
        return Err(ApiError::Validation("Неверный формат UUID".into()));
    }
    let linked = Database::verify_link(&state.db, payload.code, payload.uuid).await?;

    if linked {
        Ok(StatusCode::OK)
    } else {
        Err(ApiError::Validation("Код неверный или истек".into()))
    }
}
