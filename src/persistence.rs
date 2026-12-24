use std::path::Path;

use log::info;
use rusqlite::{Connection, OptionalExtension, Result};

/// Remembers what FileBot called a file, so it is only asked once.
pub struct RenameStore {
    connection: Connection,
}

impl RenameStore {
    pub fn open(path: &Path) -> Result<Self> {
        let connection = Connection::open(path)?;
        // Same schema as the Java version's Flyway migration, so its databases carry over as is.
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS file_renamed (
                file_name TEXT PRIMARY KEY,
                renamed_path TEXT NOT NULL,
                renamed_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );",
        )?;
        info!("Opened database: {}", path.display());
        Ok(Self { connection })
    }

    pub fn find(&self, file_name: &str) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT renamed_path FROM file_renamed WHERE file_name = ?1",
                [file_name],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn save(&self, file_name: &str, renamed_path: &str) -> Result<()> {
        self.connection.execute(
            "INSERT OR REPLACE INTO file_renamed (file_name, renamed_path) VALUES (?1, ?2)",
            [file_name, renamed_path],
        )?;
        Ok(())
    }
}
