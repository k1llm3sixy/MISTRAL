use std::collections::HashMap;

use serde::Deserialize;
use serde_json::json;
use serenity::model::id::ChannelId;

pub trait Channel {
    fn id(&self) -> ChannelId;
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ChannelConfig {
    pub screenshots: u64,
    pub schematics: u64,
    pub mc_status: u64,
    pub mc_players: u64,
}

pub struct ChannelWrapper(pub u64);

#[derive(Debug, Deserialize, Clone, Default)]
pub struct BotConfig {
    pub status_online: String,
    pub status_offline: String,
    pub players_online: String,
    pub channels: ChannelConfig,
}

impl Channel for ChannelWrapper {
    fn id(&self) -> ChannelId {
        ChannelId::new(self.0)
    }
}

impl BotConfig {
    pub fn from_db(map: &HashMap<String, String>) -> Self {
        Self {
            status_online: map
                .get("server_online")
                .cloned()
                .unwrap_or_else(|| "Онлайн".to_string()),
            status_offline: map
                .get("server_offline")
                .cloned()
                .unwrap_or_else(|| "Оффлайн".to_string()),
            players_online: map
                .get("players_online")
                .cloned()
                .unwrap_or_else(|| "Игроки: {current}/{max}".to_string()),
            channels: ChannelConfig {
                screenshots: map
                    .get("screenshots_id")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
                schematics: map
                    .get("schematics_id")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
                mc_status: map
                    .get("status_id")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
                mc_players: map
                    .get("players_id")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
            },
        }
    }

    pub fn format_players(&self, current: u16, max: u32) -> String {
        self.players_online
            .replace("{current}", &current.to_string())
            .replace("{max}", &max.to_string())
    }

    pub fn from_map(map: &std::collections::HashMap<String, String>) -> Self {
        let json_data = json!({
            "status_online": map.get("server_online"),
            "status_offline": map.get("server_offline"),
            "players_online": map.get("players_online"),
            "channels": {
                "screenshots": map.get("screenshots_id").and_then(|v| v.parse::<u64>().ok()),
                "schematics": map.get("schematics_id").and_then(|v| v.parse::<u64>().ok()),
                "mc_status": map.get("status_id").and_then(|v| v.parse::<u64>().ok()),
                "mc_players": map.get("players_id").and_then(|v| v.parse::<u64>().ok()),
            }
        });

        serde_json::from_value(json_data).unwrap_or_default()
    }
}
