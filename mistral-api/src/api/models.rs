use std::net::SocketAddr;

use serde::{Deserialize, Serialize};
use tokio_rusqlite::Connection;

#[derive(Deserialize, Debug)]
pub struct LogoutRequest {
    pub nickname: String,
    pub timestamp: u64,
}

#[derive(Deserialize, Debug)]
pub struct LinkRequest {
    pub code: i32,
    pub uuid: String,
}

#[derive(Clone)]
pub struct ApiState {
    pub db: Connection,
}

pub struct ApiService {
    pub addr: SocketAddr,
    pub state: ApiState,
}

#[derive(Serialize)]
pub struct ClientConfig {
    pub screenshots_webhook: String,
    pub schematics_webhook: String,
    pub logout_url: String,
    pub link_url: String,
}
