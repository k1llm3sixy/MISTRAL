use std::{sync::Arc, time::Duration};

use serenity::{builder::EditChannel, http::Http};
use tokio::sync::RwLock;

use crate::{
    MistralResult,
    config::{BotConfig, Channel, ChannelWrapper},
    logger::errors::MistralError,
    services::minecraft::ServerStatus,
};

pub async fn update_mc_status(
    http: &Arc<Http>,
    config: Arc<RwLock<BotConfig>>,
) -> MistralResult<()> {
    let http_clone = http.clone();

    tokio::spawn(async move {
        let mut last_status: Option<bool> = None;
        let mut last_players: Option<(u16, u32)> = None;

        loop {
            let cfg = config.read().await;

            match ServerStatus::fetch().await {
                Ok(status) => {
                    let current_players_tuple = (status.current_players, status.max_players);

                    if last_status == Some(true) && last_players == Some(current_players_tuple) {
                        drop(cfg);
                        tokio::time::sleep(Duration::from_mins(10)).await;
                        continue;
                    }

                    let status_text = &cfg.status_online;
                    let players_text =
                        cfg.format_players(status.current_players, status.max_players);

                    if let Err(e) =
                        update_channel_status(&http_clone, status_text, &players_text, &cfg).await
                    {
                        eprintln!("{e}")
                    } else {
                        last_status = Some(true);
                        last_players = Some(current_players_tuple);
                    }
                }
                Err(_) => {
                    if last_status == Some(false) {
                        drop(cfg);
                        tokio::time::sleep(Duration::from_mins(10)).await;
                        continue;
                    }

                    let status_text = &cfg.status_offline;

                    if let Err(e) =
                        update_channel_status(&http_clone, status_text, status_text, &cfg).await
                    {
                        eprintln!("{e}")
                    } else {
                        last_status = Some(false);
                        last_players = None;
                    }
                }
            }

            drop(cfg);
            tokio::time::sleep(Duration::from_mins(10)).await;
        }
    });
    Ok(())
}

async fn update_channel_status(
    http: &Arc<Http>,
    status_text: &str,
    players_text: &str,
    config: &BotConfig,
) -> MistralResult<()> {
    ChannelWrapper(config.channels.mc_status)
        .id()
        .edit(&http, EditChannel::new().name(status_text))
        .await
        .map_err(|e| MistralError::UpdateStatusChannel(e.to_string()))?;

    ChannelWrapper(config.channels.mc_players)
        .id()
        .edit(&http, EditChannel::new().name(players_text))
        .await
        .map_err(|e| MistralError::UpdatePlayersChannel(e.to_string()))?;

    Ok(())
}
