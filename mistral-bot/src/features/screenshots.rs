use std::time::Duration;

use serenity::{
    all::prelude::Context,
    builder::{CreateEmbed, CreateMessage, CreateThread},
    model::channel::{AutoArchiveDuration, Message},
};
use tokio::time::sleep;
use tracing::info;

use crate::{
    Data, MistralResult,
    config::{Channel, ChannelWrapper},
    logger::errors::MistralError,
};

pub struct ScreenshotValidator;

impl ScreenshotValidator {
    pub async fn run(ctx: &Context, msg: &Message, data: &Data) -> MistralResult<()> {
        let config = data.config.read().await;

        if config.channels.screenshots == 0 {
            return Ok(());
        }

        let channel_id = ChannelWrapper(config.channels.screenshots).id();

        if msg.channel_id != channel_id {
            return Ok(());
        }

        if msg.author.id == ctx.cache.current_user().id {
            return Ok(());
        }

        if msg.thread.is_some() {
            return Ok(());
        }

        sleep(Duration::from_millis(500)).await;

        let new_msg = ctx.http.get_message(msg.channel_id, msg.id).await?;

        if !Self::has_media(&new_msg) {
            return Self::handle_invalid_message(ctx, new_msg).await;
        }

        if new_msg.thread.is_some() {
            return Ok(());
        }

        Self::create_thread(ctx, &new_msg).await?;

        Ok(())
    }

    fn has_media(msg: &Message) -> bool {
        let has_attachment = !msg.attachments.is_empty();
        let has_embed_image = msg.embeds.iter().any(|e| e.image.is_some());

        has_attachment || has_embed_image
    }

    async fn handle_invalid_message(ctx: &Context, msg: Message) -> MistralResult<()> {
        msg.delete(&ctx.http).await?;

        let embed = CreateEmbed::new()
            .title("Ваше сообщение было удалено")
            .description(
                "В канале **скриншоты** разрешено отправлять только медиа-файлы или фотографии. \
                Для обсуждения используйте ветку под фотографией",
            )
            .color(0xFF0000);

        let builder = CreateMessage::new().embed(embed);

        msg.author
            .direct_message(&ctx.http, builder)
            .await
            .map_err(|e| MistralError::NotifyUserMessageDeleted(e.to_string()))?;

        Ok(())
    }

    async fn create_thread(ctx: &Context, msg: &Message) -> MistralResult<()> {
        let thread_name = format!("💬 Обсуждение фото {}", msg.author.name);
        let thread_builder = CreateThread::new(thread_name)
            .auto_archive_duration(AutoArchiveDuration::OneWeek)
            .audit_log_reason("Обсуждение фотографии");

        msg.channel_id
            .create_thread_from_message(&ctx.http, msg.id, thread_builder)
            .await?;

        info!("Ветка для скриншота создана");

        Ok(())
    }
}
