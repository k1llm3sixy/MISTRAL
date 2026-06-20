use std::time::Duration;

use craftping::tokio::ping;
use tokio::net::TcpStream;

use crate::MistralResult;

#[derive(Debug)]
pub struct ServerStatus {
    pub online: bool,
    pub current_players: u16,
    pub max_players: u32,
}

impl ServerStatus {
    fn new(online: bool, current_players: u16, max_players: u32) -> Self {
        Self {
            online,
            current_players,
            max_players,
        }
    }

    pub async fn fetch() -> MistralResult<Self> {
        let server = Self::ping_server().await?;

        Ok(Self::new(
            true,
            server.online_players as u16,
            server.max_players as u32,
        ))
    }

    async fn ping_server() -> MistralResult<craftping::Response> {
        let (host, port) = ("pixel-craft.ru", 25565);
        let stream_future = TcpStream::connect((host, port));
        let mut stream = tokio::time::timeout(Duration::from_secs(5), stream_future).await??;

        let pong = ping(&mut stream, host, port).await?;

        Ok(pong)
    }
}
