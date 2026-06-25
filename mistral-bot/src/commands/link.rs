use chrono::Utc;
use poise::CreateReply;
use tracing::warn;

use crate::{Context, Error, services::db::Database};

#[poise::command(slash_command)]
pub async fn link(ctx: Context<'_>) -> Result<(), Error> {
    let discord_id = ctx.author().id.get();
    let code = rand::random_range(100000..999999);
    let expires = Utc::now().timestamp() + 300;

    let db = &ctx.data().db;

    if Database::linked(db, discord_id).await? {
        return Err("Аккаунт уже привязан. Повторная привязка невозможна".into());
    }

    Database::create_pending_link(db, discord_id, code, expires).await?;

    let content =
        format!("Код: **{code}**. Введи его в игре в течение 5 минут. /mistral link {code}");
    ctx.send(CreateReply::default().content(content).ephemeral(true))
        .await?;

    warn!(
        "Попытка привязки аккаунта: {discord_id}/{}",
        ctx.author().name
    );

    Ok(())
}
