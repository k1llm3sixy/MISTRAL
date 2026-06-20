use poise::CreateReply;

use crate::{
    Context, Error, config::BotConfig, logger::errors::MistralError, services::db::Database,
};

#[derive(poise::ChoiceParameter, Debug, PartialEq)]
pub enum SettingKey {
    #[name = "ID канала скриншотов"]
    ScreenshotsId,
    #[name = "ID канала схем"]
    SchematicsId,
    #[name = "ID канала со статусом сервера"]
    StatusId,
    #[name = "ID канала с кол-вом игроков"]
    PlayersId,
    #[name = "Текст, когда сервер онлайн"]
    ServerOnline,
    #[name = "Текст, когда сервер оффлайн"]
    ServerOffline,
    #[name = "Текст кол-ва игроков. {current} - сейчас. {total} - всего"]
    PlayersOnline,
}

impl SettingKey {
    pub fn key(&self) -> &'static str {
        match self {
            SettingKey::ScreenshotsId => "screenshots_id",
            SettingKey::SchematicsId => "schematics_id",
            SettingKey::StatusId => "status_id",
            SettingKey::PlayersId => "players_id",
            SettingKey::ServerOnline => "server_online",
            SettingKey::ServerOffline => "server_offline",
            SettingKey::PlayersOnline => "players_online",
        }
    }

    pub fn update(&self, config: &mut BotConfig, value: &str) {
        match self {
            SettingKey::ScreenshotsId => config.channels.screenshots = value.parse().unwrap_or(0),
            SettingKey::SchematicsId => config.channels.schematics = value.parse().unwrap_or(0),
            SettingKey::StatusId => config.channels.mc_status = value.parse().unwrap_or(0),
            SettingKey::PlayersId => config.channels.mc_players = value.parse().unwrap_or(0),
            SettingKey::ServerOnline => config.status_online = value.to_string(),
            SettingKey::ServerOffline => config.status_offline = value.to_string(),
            SettingKey::PlayersOnline => config.players_online = value.to_string(),
        }
    }
}

#[poise::command(slash_command)]
pub async fn settings(
    ctx: Context<'_>,
    #[description = "Что меняем?"] key: SettingKey,
    #[description = "На что меняем?"] value: String,
) -> Result<(), Error> {
    let db = &ctx.data().db;
    let db_key = key.key();

    if key == SettingKey::PlayersOnline
        && (!value.contains("{total}") || !value.contains("{current}"))
    {
        return Err(MistralError::InvalidFormat(
            "В строке обязательно должны быть {current} и {total}.\nПример: `Игроки: {current}/{total}`".to_string()
        )
        .into());
    }

    Database::update_setting(db, db_key, &value).await?;

    key.update(&mut *ctx.data().config.write().await, &value);

    ctx.send(
        CreateReply::default()
            .content(format!(
                "✅ Настройка **{key:?}** обновлена на **{value}**!"
            ))
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
