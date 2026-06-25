use tokio_rusqlite::{Connection, OptionalExtension};
use tracing::info;

use crate::{
    MistralResult,
    commands::settings::SettingKey,
    config::{BotConfig, ChannelConfig},
    logger::errors::MistralError,
};
pub struct Database;

impl Database {
    pub async fn init(db_path: &str) -> MistralResult<Connection> {
        let db_conn = Connection::open(db_path).await?;

        db_conn
            .call(|conn| {
                conn.pragma_update(None, "journal_mode", "WAL")?;
                conn.pragma_update(None, "synchronous", "NORMAL")?;
                Ok(())
            })
            .await
            .map_err(MistralError::Database)?;

        Self::run_migrations(&db_conn).await?;

        Ok(db_conn)
    }

    async fn run_migrations(db_conn: &Connection) -> MistralResult<()> {
        db_conn
            .call(|conn| {
                conn.execute(
                    "CREATE TABLE IF NOT EXISTS bot_config (
                                id INTEGER PRIMARY KEY CHECK (id = 1),
                                screenshots_id INTEGER NOT NULL,
                                schematics_id INTEGER NOT NULL
                            )",
                    [],
                )?;

                conn.execute(
                    "CREATE TABLE IF NOT EXISTS linked_accounts (
                    discord_id INTEGER PRIMARY KEY,
                    minecraft_uuid TEXT NOT NULL UNIQUE,
                    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
                )",
                    [],
                )?;

                conn.execute(
                    "CREATE TABLE IF NOT EXISTS pending_links (
                    code INTEGER PRIMARY KEY,
                    discord_id INTEGER NOT NULL UNIQUE,
                    expires_at INTEGER NOT NULL
                )",
                    [],
                )?;

                conn.execute(
                    "CREATE TABLE IF NOT EXISTS last_seen (
                    nickname TEXT PRIMARY KEY,
                    timestamp INTEGER NOT NULL
                    )",
                    [],
                )?;

                conn.execute(
                    "INSERT OR IGNORE INTO bot_config (id, screenshots_id, schematics_id)
                             VALUES (?1, ?2, ?3)",
                    (1, 0, 0),
                )?;

                Ok(())
            })
            .await
            .map_err(MistralError::Database)?;

        info!("Миграции выполнены");

        Ok(())
    }

    pub async fn get_config(db_conn: &Connection) -> MistralResult<BotConfig> {
        let config = db_conn
            .call(|conn| {
                conn.query_row(
                    "SELECT screenshots_id, schematics_id FROM bot_config WHERE id = ?1",
                    [1],
                    |row| {
                        Ok(BotConfig {
                            channels: ChannelConfig {
                                screenshots: row.get(0)?,
                                schematics: row.get(1)?,
                            },
                        })
                    },
                )
            })
            .await
            .map_err(MistralError::Database)?;

        Ok(config)
    }

    pub async fn update_config(
        db_conn: &Connection,
        key: &SettingKey,
        value: i64,
    ) -> MistralResult<()> {
        let column = match key {
            SettingKey::ScreenshotsId => "screenshots_id",
            SettingKey::SchematicsId => "schematics_id",
        };

        let query = format!("UPDATE bot_config SET {} = ?1 WHERE id = ?2", column);

        db_conn
            .call(move |conn| {
                conn.execute(&query, (value, 1))?;
                Ok(())
            })
            .await
            .map_err(MistralError::Database)?;

        info!("Конфигурация обновлена");

        Ok(())
    }

    pub async fn get_last_seen(db_conn: &Connection, nickname: &str) -> MistralResult<Option<i64>> {
        let nickname = nickname.to_owned();
        let result = db_conn
            .call(move |conn| {
                let mut stmt =
                    conn.prepare("SELECT timestamp FROM last_seen WHERE nickname = ?1")?;

                stmt.query_row([nickname], |row| row.get::<_, i64>(0))
                    .optional()
            })
            .await?;

        Ok(result)
    }

    pub async fn create_pending_link(
        db_conn: &Connection,
        discord_id: u64,
        code: i32,
        expires: i64,
    ) -> MistralResult<()> {
        db_conn
            .call(move |conn| {
                conn.execute(
                    "
                    INSERT OR REPLACE INTO pending_links (code, discord_id, expires_at)
                    VALUES (?1, ?2, ?3)",
                    (code, discord_id, expires),
                )?;

                Ok(())
            })
            .await
            .map_err(MistralError::Database)?;

        info!("Код привязки создан для: {discord_id}");

        Ok(())
    }

    pub async fn linked(db_conn: &Connection, discord_id: u64) -> MistralResult<bool> {
        let result = db_conn
            .call(move |conn| {
                let exists: bool = conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM linked_accounts WHERE discord_id = ?1)",
                    [discord_id as i64],
                    |row| row.get(0),
                )?;

                Ok(exists)
            })
            .await
            .map_err(MistralError::Database)?;

        Ok(result)
    }
}
