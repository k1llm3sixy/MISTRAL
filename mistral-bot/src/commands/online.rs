use poise::CreateReply;

use crate::{Context, MistralResult, logger::errors::MistralError, services::db::Database};

#[poise::command(
    slash_command,
    description_localized("ru", "Узнать последний онлайн игрока на пиксель крафт")
)]
pub async fn last_seen(
    ctx: Context<'_>,
    #[description = "Ник игрока"] nickname: String,
) -> MistralResult<()> {
    let db = &ctx.data().db;

    let timestamp = Database::get_last_seen(db, &nickname)
        .await?
        .ok_or_else(|| MistralError::UserNotExist(nickname.clone()))?;

    let time = format!("<t:{}:R>", &timestamp);
    let reply = CreateReply::default()
        .content(format!(
            "👤 Последний вход **{}** на pixel-craft: {}",
            nickname, time
        ))
        .ephemeral(true);
    ctx.send(reply).await?;

    Ok(())
}
