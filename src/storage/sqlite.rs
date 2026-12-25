//! SQLite storage backend.
//!
//! Gated behind the `sqlite` feature because `rusqlite` compiles the SQLite C
//! amalgamation and therefore requires a C toolchain (MSVC on Windows). This
//! backend is the planned production storage for SentinelFS; the default
//! `JsonFileStorage` is used when the feature is disabled.

use crate::error::{Result, SentinelError};
use crate::scanner::FileEntry;
use crate::storage::{ChangeKind, Snapshot};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

/// SQLite-backed storage for snapshots.
pub struct SqliteStorage {
    db_path: PathBuf,
}

impl SqliteStorage {
    pub fn new(db_path: impl Into<PathBuf>) -> Self {
        Self { db_path: db_path.into() }
    }

    fn conn(&self) -> Result<Connection> {
        if let Some(parent) = self.db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| SentinelError::io(format!("creating directory {parent:?}"), e))?;
        }
        Connection::open(&self.db_path)
            .map_err(|e| SentinelError::io(format!("opening SQLite database {:?}", self.db_path), e))
    }

    fn ensure_schema(conn: &Connection) -> Result<()> {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS snapshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                directory TEXT NOT NULL,
                created_at TEXT NOT NULL,
                algorithm TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                snapshot_id INTEGER NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                path TEXT NOT NULL,
                hash TEXT NOT NULL,
                size INTEGER NOT NULL,
                modified_at INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_files_snapshot ON files(snapshot_id);
            CREATE INDEX IF NOT EXISTS idx_files_path ON files(path);
        ",
        )
        .map_err(|e| SentinelError::storage(format!("creating schema: {e}")))?;
        Ok(())
    }
}

impl super::Storage for SqliteStorage {
    fn save_snapshot(&self, snapshot: &Snapshot) -> Result<()> {
        let conn = self.conn()?;
        Self::ensure_schema(&conn)?;

        let tx = conn
            .transaction()
            .map_err(|e| SentinelError::storage(format!("beginning transaction: {e}")))?;

        tx.execute(
            "INSERT INTO snapshots (directory, created_at, algorithm) VALUES (?1, ?2, ?3)",
            params![
                snapshot.directory,
                snapshot.created_at.to_rfc3339(),
                snapshot.algorithm,
            ],
        )
        .map_err(|e| SentinelError::storage(format!("inserting snapshot: {e}")))?;

        let snapshot_id: i64 = tx
            .last_insert_rowid();

        for file in &snapshot.files {
            tx.execute(
                "INSERT INTO files (snapshot_id, path, hash, size, modified_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    snapshot_id,
                    file.path,
                    file.hash,
                    file.size,
                    file.modified_at.map(|v| v as i64),
                ],
            )
            .map_err(|e| SentinelError::storage(format!("inserting file: {e}")))?;
        }

        tx.commit()
            .map_err(|e| SentinelError::storage(format!("committing transaction: {e}")))?;
        Ok(())
    }

    fn load_latest_snapshot(&self, directory: &Path) -> Result<Option<Snapshot>> {
        let conn = self.conn()?;
        Self::ensure_schema(&conn)?;

        let directory = directory.to_string_lossy().to_string();
        let row = conn.query_row(
            "SELECT id, created_at, algorithm FROM snapshots WHERE directory = ?1 ORDER BY id DESC LIMIT 1",
            params![directory],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
        );

        let (id, created_at, algorithm) = match row {
            Ok(r) => r,
            Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
            Err(e) => return Err(SentinelError::storage(format!("querying snapshot: {e}"))),
        };

        let mut files = Vec::new();
        let mut stmt = conn.prepare(
            "SELECT path, hash, size, modified_at FROM files WHERE snapshot_id = ?1 ORDER BY path",
        )
        .map_err(|e| SentinelError::storage(format!("preparing file query: {e}")))?;
        let rows = stmt.query_map(params![id], |row| {
            Ok(FileEntry {
                path: row.get::<_, String>(0)?,
                hash: row.get::<_, String>(1)?,
                size: row.get::<_, u64>(2)?,
                modified_at: row.get::<_, Option<i64>>(3)?.map(|v| v as u64),
            })
        })
        .map_err(|e| SentinelError::storage(format!("querying files: {e}")))?;

        for row in rows {
            files.push(row.map_err(|e| SentinelError::storage(format!("reading file row: {e}")))?);
        }

        let created_at = chrono::DateTime::parse_from_rfc3339(&created_at)
            .map_err(|e| SentinelError::storage(format!("parsing created_at: {e}")))?
            .with_timezone(&Utc);

        Ok(Some(Snapshot {
            directory,
            files,
            created_at,
            algorithm,
        }))
    }

    fn snapshot_path(&self, directory: &Path) -> PathBuf {
        self.db_path.clone()
    }
}
