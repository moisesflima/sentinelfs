//! Persistence of file snapshots.
//!
//! Defines the domain types (`Snapshot`, `Change`) and the [`Storage`] trait.
//! The default backend is [`JsonFileStorage`] (pure Rust, compiles everywhere).
//! A [`crate::storage::sqlite::SqliteStorage`] backend backed by `rusqlite`
//! is available behind the `sqlite` feature (requires a C toolchain).

#[cfg(feature = "sqlite")]
mod sqlite;
#[cfg(feature = "sqlite")]
pub use sqlite::SqliteStorage;

use crate::error::{Result, SentinelError};
use crate::scanner::FileEntry;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A stored snapshot of a directory's files at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub directory: String,
    pub files: Vec<FileEntry>,
    pub created_at: chrono::DateTime<Utc>,
    pub algorithm: String,
}

impl Snapshot {
    pub fn new(directory: &Path, files: Vec<FileEntry>, algorithm: &str) -> Self {
        Snapshot {
            directory: directory.to_string_lossy().to_string(),
            files,
            created_at: Utc::now(),
            algorithm: algorithm.to_string(),
        }
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

/// Kind of change detected between a snapshot and the current filesystem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeKind {
    Created,
    Modified,
    Deleted,
}

/// A single detected change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub kind: ChangeKind,
    pub path: String,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
}

/// Abstract storage backend for snapshots.
pub trait Storage: Send + Sync {
    fn save_snapshot(&self, snapshot: &Snapshot) -> Result<()>;
    fn load_latest_snapshot(&self, directory: &Path) -> Result<Option<Snapshot>>;
    fn snapshot_path(&self, directory: &Path) -> PathBuf;
}

/// JSON file based storage backend.
#[derive(Debug, Clone, Default)]
pub struct JsonFileStorage;

impl JsonFileStorage {
    pub fn new() -> Self {
        Self
    }
}

impl Storage for JsonFileStorage {
    fn save_snapshot(&self, snapshot: &Snapshot) -> Result<()> {
        let path = self.snapshot_path(&Path::new(&snapshot.directory));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| SentinelError::io(format!("creating directory {parent:?}"), e))?;
        }
        let contents = serde_json::to_string_pretty(snapshot)
            .map_err(|e| SentinelError::storage(format!("serializing snapshot: {e}")))?;
        std::fs::write(&path, contents)
            .map_err(|e| SentinelError::io(format!("writing snapshot {path:?}"), e))?;
        Ok(())
    }

    fn load_from_path(path: &Path) -> Result<Snapshot> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| SentinelError::io(format!("reading snapshot {path:?}"), e))?;
        serde_json::from_str(&contents)
            .map_err(|e| SentinelError::storage(format!("deserializing snapshot: {e}")))
    }

    fn load_latest_from_dir(directory: &Path, path: &Path) -> Result<Option<Snapshot>> {
        if !path.exists() {
            return Ok(None);
        }
        match Self::load_from_path(path) {
            Ok(snapshot) => Ok(Some(snapshot)),
            Err(e) => {
                // Missing or unreadable snapshot file means "no snapshot yet".
                if matches!(e, SentinelError::Io { .. }) {
                    return Ok(None);
                }
                Err(e)
            }
        }
    }

    fn load_latest_snapshot(&self, directory: &Path) -> Result<Option<Snapshot>> {
        let path = self.snapshot_path(directory);
        Self::load_latest_from_dir(directory, &path)
    }

    fn snapshot_path(&self, directory: &Path) -> PathBuf {
        crate::config::Config::snapshot_path(directory)
    }
}

/// Compare a stored snapshot against current entries and produce the list of
/// changes (created, modified, deleted).
pub fn diff_snapshot(snapshot: &Snapshot, current: &[FileEntry]) -> Vec<Change> {
    use std::collections::HashMap;

    let current_by_path: HashMap<&String, &FileEntry> =
        current.iter().map(|e| (&e.path, e)).collect();

    let mut changes: Vec<Change> = Vec::new();

    // Created or modified.
    for current_entry in current {
        match snapshot.files.iter().find(|f| f.path == current_entry.path) {
            None => changes.push(Change {
                kind: ChangeKind::Created,
                path: current_entry.path.clone(),
                old_hash: None,
                new_hash: Some(current_entry.hash.clone()),
            }),
            Some(previous) if previous.hash != current_entry.hash => {
                changes.push(Change {
                    kind: ChangeKind::Modified,
                    path: current_entry.path.clone(),
                    old_hash: Some(previous.hash.clone()),
                    new_hash: Some(current_entry.hash.clone()),
                });
            }
            Some(_) => {}
        }
    }

    // Deleted.
    for previous in &snapshot.files {
        if !current_by_path.contains_key(&previous.path) {
            changes.push(Change {
                kind: ChangeKind::Deleted,
                path: previous.path.clone(),
                old_hash: Some(previous.hash.clone()),
                new_hash: None,
            });
        }
    }

    changes.sort_by(|a, b| a.path.cmp(&b.path));
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn entry(path: &str, hash: &str) -> FileEntry {
        FileEntry {
            path: path.to_string(),
            hash: hash.to_string(),
            size: 0,
            modified_at: None,
        }
    }

    #[test]
    fn diff_detects_created_modified_and_deleted() {
        let snapshot = Snapshot::new(
            std::path::Path::new("/dir"),
            vec![
                entry("/dir/a.txt", "aaa"),
                entry("/dir/b.txt", "bbb-old"),
                entry("/dir/c.txt", "ccc"),
            ],
            "SHA-256",
        );
        let current = vec![
            entry("/dir/a.txt", "aaa"),
            entry("/dir/b.txt", "bbb-new"),
            entry("/dir/d.txt", "ddd"),
        ];
        let changes = diff_snapshot(&snapshot, &current);

        let labelled: Vec<(ChangeKind, String)> = changes
            .iter()
            .map(|c| (c.kind.clone(), std::path::Path::new(&c.path).file_name().unwrap().to_string_lossy().to_string()))
            .collect();
        assert!(labelled.contains(&(ChangeKind::Modified, "b.txt".to_string())));
        assert!(labelled.contains(&(ChangeKind::Created, "d.txt".to_string())));
        assert!(labelled.contains(&(ChangeKind::Deleted, "c.txt".to_string())));
        assert_eq!(changes.len(), 3);
    }

    #[test]
    fn diff_no_changes_when_identical() {
        let snapshot = Snapshot::new(
            std::path::Path::new("/dir"),
            vec![entry("/dir/a.txt", "aaa")],
            "SHA-256",
        );
        let current = vec![entry("/dir/a.txt", "aaa")];
        assert!(diff_snapshot(&snapshot, &current).is_empty());
    }

    #[test]
    fn json_storage_roundtrip() -> Result<()> {
        let tmp = env::temp_dir().join(format!("sentinelfs-storage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let storage = JsonFileStorage::new();
        let snapshot = Snapshot::new(
            &tmp,
            vec![entry("/dir/a.txt", "aaa")],
            "SHA-256",
        );
        storage.save_snapshot(&snapshot)?;

        let loaded = storage.load_latest_snapshot(&tmp)?.expect("snapshot should exist");
        assert_eq!(loaded.file_count(), 1);
        assert_eq!(loaded.files[0].hash, "aaa");

        std::fs::remove_dir_all(&tmp).ok();
        Ok(())
    }
}
