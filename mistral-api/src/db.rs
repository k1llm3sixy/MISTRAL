use tokio_rusqlite::Connection;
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
    ) -> Result<(), Box<dyn std::error::Error>> {
        db_conn
            .call(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO last_seen (nickname, timestamp) VALUES (?1, ?2)",
                    (nickname, timestamp),
                )
            })
            .await?;

        Ok(())
    }
}
