use axum::{Json, extract::State, http::StatusCode};

use crate::{
    api::models::{ApiState, LogoutRequest},
    db::Database,
    errors::ApiError,
};

pub async fn handle_logout(
    State(state): State<ApiState>,
    Json(payload): Json<LogoutRequest>,
) -> Result<StatusCode, ApiError> {
    payload.validate().map_err(ApiError::Validation)?;

    let timestamp = payload.timestamp as i64;
    Database::save_last_seen(&state.db, payload.nickname.clone(), timestamp).await?;

    Ok(StatusCode::OK)
}
