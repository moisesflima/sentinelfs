//! Integration tests for directory scanning.
//!
//! These tests exercise the public library API through temporary
//! directories, reproducing real-world scenarios: empty directories,
//! nested files, Unicode paths and zero-byte files.

use sentinelfs::{scanner, storage};
use std::fs::{self, File};
use std::io::Write;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let tmp = std::env::temp_dir().join(format!("sentinelfs-it-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    tmp
}

#[test]
fn scan_nested_files_are_all_collected() {
    let dir = temp_dir("scan_nested");
    fs::create_dir_all(dir.join("sub").join("deep")).unwrap();
    File::create(dir.join("a.txt")).unwrap().write_all(b"hello a").unwrap();
    File::create(dir.join("sub").join("b.txt")).unwrap().write_all(b"hello b").unwrap();
    File::create(dir.join("sub").join("deep").join("c.txt")).unwrap().write_all(b"hello c").unwrap();
    File::create(dir.join("empty.txt")).unwrap().write_all(b"").unwrap();

    let result = scanner::scan(&dir).unwrap();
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
}

#[test]
fn scan_empty_directory_yields_no_files() {
    let dir = temp_dir("scan_empty");
    let result = scanner::scan(&dir).unwrap();
    assert_eq!(result.file_count(), 0);
}

#[test]
fn zero_byte_file_has_well_known_hash() {
    let dir = temp_dir("scan_zero");
    File::create(dir.join("empty.txt")).unwrap().write_all(b"").unwrap();

    let result = scanner::scan(&dir).unwrap();
    let entry = result
        .files
        .iter()
        .find(|e| e.path.ends_with("empty.txt"))
        .expect("empty file should be present");
    assert_eq!(
        entry.hash,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(entry.size, 0);
}

#[test]
fn snapshot_persists_and_loads() {
    let dir = temp_dir("snapshot");
    File::create(dir.join("a.txt")).unwrap().write_all(b"data").unwrap();

    let result = scanner::scan(&dir).unwrap();
    let snapshot = storage::Snapshot::new(&dir, result.files, "SHA-256");

    let storage = storage::JsonFileStorage::new();
    storage.save_snapshot(&snapshot).unwrap();

    let loaded = storage.load_latest_snapshot(&dir).unwrap().unwrap();
    assert_eq!(loaded.file_count(), 1);
    assert_eq!(loaded.files[0].path, dir.join("a.txt").to_string_lossy());
}

#[test]
fn scan_nonexistent_directory_errors() {
    let result = scanner::scan(std::path::Path::new("/nonexistent/sentinelfs-dir"));
    assert!(result.is_err());
}
