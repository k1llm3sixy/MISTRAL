use std::collections::HashMap;

use tokio_rusqlite::{Connection, OptionalExtension};

use crate::{MistralResult, logger::errors::MistralError};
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
                    "CREATE TABLE IF NOT EXISTS last_seen (
                    nickname TEXT PRIMARY KEY,
                    timestamp INTEGER NOT NULL
                    )",
                    [],
                    )?;

                conn.execute("CREATE TABLE IF NOT EXISTS bot_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)", [])?;

                conn.execute(
                    "INSERT OR IGNORE INTO bot_settings (key, value) VALUES
                     ('screenshots_id', '1516766045732343938'),
                     ('schematics_id', '1516766102569357383'),
                     ('status_id', '1516768311600349265'),
                     ('players_id', '1516768356991238184'),
                     ('server_online', 'Статус: Онлайн'),
                     ('server_offline', 'Статус: Оффлайн'),
                     ('players_online', 'Игроки: {current} / {max}')",
                    [],
                )?;

                Ok(())
            })
            .await
            .map_err(MistralError::Database)?;

        Ok(())
    }

    pub async fn get_all_settings(db_conn: &Connection) -> MistralResult<HashMap<String, String>> {
        let map = db_conn
            .call(|conn| {
                let mut stmt = conn.prepare("SELECT key, value FROM bot_settings")?;

                stmt.query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<Result<HashMap<String, String>, _>>()
            })
            .await?;

        Ok(map)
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

    pub async fn get_setting(db_conn: &Connection, key: &str) -> MistralResult<String> {
        let key = key.to_owned();

        let val = db_conn
            .call(move |conn| {
                conn.query_row(
                    "SELECT value FROM bot_settings WHERE key = ?1",
                    [key],
                    |r| r.get::<_, String>(0),
                )
            })
            .await?;

        Ok(val)
    }

    pub async fn update_setting(db_conn: &Connection, key: &str, value: &str) -> MistralResult<()> {
        let key = key.to_owned();
        let value = value.to_owned();

        db_conn
            .call(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO bot_settings (key, value) VALUES (?1, ?2)",
                    (key, value),
                )
            })
            .await?;

        Ok(())
    }
}
