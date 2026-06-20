use std::{
    env::var,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use poise::{CreateReply, Framework, FrameworkError, FrameworkOptions, serenity_prelude};
use serenity::{
    all::prelude::GatewayIntents,
    client::{ClientBuilder, FullEvent},
    gateway::ActivityData,
    model::id::GuildId,
};
use tokio::sync::RwLock;
use tokio_rusqlite::Connection;
use tracing::info;

use crate::{
    Data, Error, MistralResult,
    commands::{bot::settings, online::last_seen},
    config::BotConfig,
    events::guild,
    features::screenshots::ScreenshotValidator,
    logger::errors::MistralError,
    services::db::Database,
};

static MC_UPDATE: AtomicBool = AtomicBool::new(false);

pub struct MistralClient;

impl MistralClient {
    pub async fn start_bot(db_conn: Connection) -> MistralResult<()> {
        let intents = GatewayIntents::GUILD_MESSAGES
            | GatewayIntents::MESSAGE_CONTENT
            | GatewayIntents::GUILDS
            | GatewayIntents::DIRECT_MESSAGES
            | GatewayIntents::GUILD_MEMBERS;

        let bot_token = var("BOT_TOKEN")?;

        let framework = Self::setup_framework(db_conn);

        let mut client = ClientBuilder::new(bot_token, intents)
            .framework(framework)
            .await
            .map_err(|e| MistralError::CreateClient(e.to_string()))?;

        client
            .start()
            .await
            .map_err(|e| MistralError::StartClient(e.to_string()))?;

        Ok(())
    }

    fn setup_framework(
        db_conn: Connection,
    ) -> Framework<Data, Box<dyn std::error::Error + Send + Sync + 'static>> {
        let f_options = FrameworkOptions {
            on_error: |error| {
                Box::pin(async move {
                    Self::error_handler(error).await;
                })
            },
            commands: vec![last_seen(), settings()],
            event_handler: |ctx, event, _, data| Box::pin(Self::event_handler(ctx, event, data)),
            ..Default::default()
        };

        Framework::builder()
            .options(f_options)
            .setup(|ctx, _, framework| {
                Box::pin(async move {
                    poise::builtins::register_in_guild(
                        &ctx.http,
                        &framework.options().commands,
                        GuildId::new(
                            var("GUILD_ID")
                                .expect("Переменная GUILD_ID не найдена")
                                .parse::<u64>()
                                .unwrap(),
                        ),
                    )
                    .await?;

                    ctx.set_activity(Some(ActivityData::playing("Мистраль топ!")));

                    let settings = Database::get_all_settings(&db_conn).await?;
                    let config = BotConfig::from_db(&settings);

                    Ok(Data {
                        config: Arc::new(RwLock::new(config)),
                        db: db_conn,
                    })
                })
            })
            .build()
    }

    async fn event_handler(
        ctx: &serenity_prelude::Context,
        event: &FullEvent,
        data: &Data,
    ) -> MistralResult<()> {
        match event {
            FullEvent::Ready { data_about_bot } => {
                info!(
                    "Бот запущен! {};{}",
                    data_about_bot.version, data_about_bot.session_id
                );

                if !MC_UPDATE.load(Ordering::SeqCst) {
                    guild::update_mc_status(&ctx.http, data.config.clone()).await?;
                    MC_UPDATE.store(true, Ordering::SeqCst);
                };
            }
            FullEvent::Message { new_message } => {
                ScreenshotValidator::run(ctx, new_message, data).await?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn error_handler(error: FrameworkError<'_, Data, Error>) {
        match error {
            FrameworkError::Command { error, ctx, .. } => {
                let _ = ctx
                    .send(
                        CreateReply::default()
                            .content(error.to_string())
                            .ephemeral(true),
                    )
                    .await;
            }
            other => {
                if let Err(e) = poise::builtins::on_error(other).await {
                    println!("{e}");
                }
            }
        }
    }
}
