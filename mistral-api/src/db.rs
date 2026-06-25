use chrono::Utc;
use tokio_rusqlite::{Connection, OptionalExtension};
use tracing::info;
pub struct Database;

impl Database {
    pub async fn init(db_path: &str) -> Result<Connection, tokio_rusqlite::Error> {
        let db_conn = Connection::open(db_path).await?;

        db_conn
            .call(|conn| {
                conn.pragma_update(None, "journal_mode", "WAL")?;
                conn.pragma_update(None, "synchronous", "NORMAL")?;
                Ok(())
            })
            .await?;

        Ok(db_conn)
    }

    pub async fn save_last_seen(
        db_conn: &Connection,
        nickname: String,
        timestamp: i64,
    ) -> Result<(), tokio_rusqlite::Error> {
        let nickname_clone = nickname.clone();

        db_conn
            .call(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO last_seen (nickname, timestamp) VALUES (?1, ?2)",
                    (nickname_clone, timestamp),
                )
            })
            .await?;

        info!("Последний выход игрока <{}> сохранен", nickname);

        Ok(())
    }

    pub async fn verify_link(
        db_conn: &Connection,
        code: i32,
        uuid: String,
    ) -> Result<bool, tokio_rusqlite::Error> {
        let result = db_conn
            .call(move |conn| {
                let tx = conn.transaction()?;
                let now = Utc::now().timestamp();

                let discord_id: Option<i64> = tx
                    .query_row(
                        "SELECT discord_id FROM pending_links WHERE code = ?1 AND expires_at > ?2",
                        (code, now),
                        |row| row.get(0),
                    )
                    .optional()?;

                if let Some(id) = discord_id {
                    tx.execute(
                        "INSERT OR REPLACE INTO linked_accounts (discord_id, minecraft_uuid)
                         VALUES (?1, ?2)
                         ",
                        (id, uuid),
                    )?;

                    tx.execute("DELETE FROM pending_links WHERE code = ?1", [code])?;
                    tx.commit()?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            })
            .await?;

        Ok(result)
    }
}
