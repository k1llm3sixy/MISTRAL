use poise::CreateReply;

use crate::{Context, Error, config::BotConfig, services::db::Database};

#[derive(poise::ChoiceParameter, Debug, PartialEq)]
pub enum SettingKey {
    #[name = "ID канала скриншотов"]
    ScreenshotsId,
    #[name = "ID канала схем"]
    SchematicsId,
}

impl SettingKey {
    pub fn update(&self, config: &mut BotConfig, value: i64) {
        match self {
            SettingKey::ScreenshotsId => config.channels.screenshots = value,
            SettingKey::SchematicsId => config.channels.schematics = value,
        }
    }
}

#[poise::command(slash_command)]
pub async fn settings(
    ctx: Context<'_>,
    #[description = "Что меняем?"] key: SettingKey,
    #[description = "Новый ID"] value: String,
) -> Result<(), Error> {
    let db = &ctx.data().db;
    let id_value = value.parse::<i64>()?;

    Database::update_config(db, &key, id_value).await?;

    let mut config = ctx.data().config.write().await;
    key.update(&mut config, id_value);

    ctx.send(
        CreateReply::default()
            .content(format!("✅ Настройка успешно обновлена на **{value}**!"))
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
