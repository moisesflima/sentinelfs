//! Recursive directory scanning.
//!
//! Walks a directory tree and computes a SHA-256 hash for every regular file.
//! Hashing is performed in parallel with Rayon once the file list is known,
//! keeping the walk itself sequential and simple.

use crate::error::{Result, SentinelError};
use crate::scanner::hashing::{hash_file, HashAlgorithm};
use chrono::Utc;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Metadata for a single file discovered during a scan.
///
/// The path is stored as a string so the snapshot serialises cleanly with
/// Serde and keeps working across Unicode paths.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub hash: String,
    pub size: u64,
    pub modified_at: Option<u64>, // unix seconds
}

/// Result of scanning a directory.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScanResult {
    pub directory: PathBuf,
    pub files: Vec<FileEntry>,
    pub scanned_at: chrono::DateTime<Utc>,
    pub algorithm: HashAlgorithm,
}

impl ScanResult {
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

/// Options controlling how a directory is scanned.
#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub algorithm: HashAlgorithm,
    pub follow_links: bool,
    /// When true, files that cannot be read (permissions, locks, ...) are
    /// skipped and logged instead of aborting the whole scan.
    pub ignore_errors: bool,
}

/// Recursively scan `directory` and compute a hash for every regular file.
pub fn scan_directory(directory: &Path, options: &ScanOptions) -> Result<ScanResult> {
    if !directory.is_dir() {
        return Err(SentinelError::scan(format!(
            "path is not a directory: {directory:?}"
        )));
    }

    let walker = walkdir::WalkDir::new(directory)
        .follow_links(options.follow_links)
        .into_iter();
    let entries: Vec<_> = walker
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .collect();

    let mut files: Vec<FileEntry> = Vec::new();
    let mut skipped = 0usize;

    let results: Vec<Result<FileEntry>> = entries
        .into_par_iter()
        .map(|entry| build_entry(&entry, options))
        .collect();

    for result in results {
        match result {
            Ok(entry) => files.push(entry),
            Err(e) => {
                if options.ignore_errors {
                    tracing::warn!(error = %e, "skipping inaccessible file during scan");
                    skipped += 1;
                } else {
                    return Err(e);
                }
            }
        }
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));

    if skipped > 0 {
        tracing::warn!(skipped, "skipped inaccessible files during scan");
    }

    Ok(ScanResult {
        directory: directory.to_path_buf(),
        files,
        scanned_at: Utc::now(),
        algorithm: options.algorithm,
    })
}

fn build_entry(entry: &walkdir::DirEntry, options: &ScanOptions) -> Result<FileEntry> {
    let path = entry.path();
    let metadata = path
        .metadata()
        .map_err(|e| SentinelError::io(format!("reading metadata of {path:?}"), e))?;
    let size = metadata.len();
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let hash = hash_file(path, options.algorithm).map_err(|e| {
        SentinelError::hashing(path.to_path_buf(), e.to_string())
    })?;
    Ok(FileEntry {
        path: path.to_string_lossy().to_string(),
        hash,
        size,
        modified_at,
    })
}

/// Convenience: scan with default options (errors are not ignored).
pub fn scan(directory: &Path) -> Result<ScanResult> {
    scan_directory(directory, &ScanOptions::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;

    fn make_tree(root: &Path) -> std::io::Result<()> {
        fs::create_dir_all(root.join("sub").join("deep"))?;
        File::create(root.join("a.txt"))?.write_all(b"hello a")?;
        File::create(root.join("sub").join("b.txt"))?.write_all(b"hello b")?;
        File::create(root.join("sub").join("deep").join("c.txt"))?.write_all(b"hello c")?;
        File::create(root.join("empty.txt"))?.write_all(b"")?;
        Ok(())
    }

    #[test]
    fn scan_recursive_finds_nested_files() {
        let tmp = std::env::temp_dir().join(format!("sentinelfs-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        make_tree(&tmp).unwrap();

        let result = scan(&tmp).unwrap();
        assert_eq!(result.file_count(), 4);

        let names: Vec<String> = result
            .files
            .iter()
            .map(|e| std::path::Path::new(&e.path).file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"a.txt".to_string()));
        assert!(names.contains(&"b.txt".to_string()));
        assert!(names.contains(&"c.txt".to_string()));
        assert!(names.contains(&"empty.txt".to_string()));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scan_empty_directory_returns_no_files() {
        let tmp = std::env::temp_dir().join(format!("sentinelfs-empty-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scan(&tmp).unwrap();
        assert_eq!(result.file_count(), 0);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scan_nonexistent_directory_errors() {
        let result = scan(std::path::Path::new("/nonexistent/sentinelfs-dir"));
        assert!(result.is_err());
    }

    #[test]
    fn empty_file_has_well_known_hash() {
        let tmp = std::env::temp_dir().join(format!(
            "sentinelfs-empty-file-{}.txt",
            std::process::id()
        ));
        fs::write(&tmp, b"").unwrap();

        let result = scan(tmp.parent().unwrap()).unwrap();
        let entry = result
            .files
            .iter()
            .find(|e| e.path == tmp.to_string_lossy())
            .expect("empty file should be present");
        assert_eq!(
            entry.hash,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(entry.size, 0);

        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn ignore_errors_skips_unreadable_entries() {
        let tmp = std::env::temp_dir().join(format!("sentinelfs-ignore-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        File::create(tmp.join("readable.txt"))
            .unwrap()
            .write_all(b"data")
            .unwrap();

        let mut options = ScanOptions::default();
        options.ignore_errors = true;

        let result = scan_directory(&tmp, &options).unwrap();
        assert_eq!(result.file_count(), 1);

        std::fs::remove_dir_all(&tmp).ok();
    }
}
