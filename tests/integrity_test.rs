//! Integration tests for integrity verification.
//!
//! These tests reproduce real integrity scenarios: files created,
//! modified and deleted between a snapshot and a verification run.

use sentinelfs::{report, scanner, storage};
use std::fs::{self, File};
use std::io::Write;

fn entry(path: &str, hash: &str) -> scanner::FileEntry {
    scanner::FileEntry {
        path: path.to_string(),
        hash: hash.to_string(),
        size: 0,
        modified_at: None,
    }
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let tmp = std::env::temp_dir().join(format!("sentinelfs-it-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    tmp
}

#[test]
fn verify_detects_created_modified_and_deleted() {
    let dir = temp_dir("integrity");
    let snapshot = storage::Snapshot::new(
        &dir,
        vec![
            entry(&dir.join("a.txt").to_string_lossy(), "aaa"),
            entry(&dir.join("b.txt").to_string_lossy(), "bbb-old"),
            entry(&dir.join("c.txt").to_string_lossy(), "ccc"),
        ],
        "SHA-256",
    );
    let current = vec![
        entry(&dir.join("a.txt").to_string_lossy(), "aaa"),
        entry(&dir.join("b.txt").to_string_lossy(), "bbb-new"),
        entry(&dir.join("d.txt").to_string_lossy(), "ddd"),
    ];

    let report = report::generate_report(&dir.to_string_lossy(), &snapshot, &current);

    assert_eq!(report.created, 1);
    assert_eq!(report.modified, 1);
    assert_eq!(report.deleted, 1);
    assert_eq!(report.unchanged, 1);
    assert_eq!(report.files_scanned, 3);
    assert_eq!(report.status, report::IntegrityStatus::ChangesDetected);
    assert_eq!(report.changes.len(), 3);

    let kinds: Vec<_> = report
        .changes
        .iter()
        .map(|c| c.kind.clone())
        .collect();
    assert!(kinds.contains(&storage::ChangeKind::Created));
    assert!(kinds.contains(&storage::ChangeKind::Modified));
    assert!(kinds.contains(&storage::ChangeKind::Deleted));
}

#[test]
fn verify_ok_when_nothing_changed() {
    let dir = temp_dir("integrity_ok");
    let snapshot = storage::Snapshot::new(
        &dir,
        vec![entry(&dir.join("a.txt").to_string_lossy(), "aaa")],
        "SHA-256",
    );
    let current = vec![entry(&dir.join("a.txt").to_string_lossy(), "aaa")];

    let report = report::generate_report(&dir.to_string_lossy(), &snapshot, &current);
    assert_eq!(report.status, report::IntegrityStatus::Ok);
    assert_eq!(report.changes.len(), 0);
    assert_eq!(report.unchanged, 1);
}

#[test]
fn json_report_serializes_counts_and_status() {
    let dir = temp_dir("integrity_json");
    File::create(dir.join("a.txt")).unwrap().write_all(b"data").unwrap();

    let result = scanner::scan(&dir).unwrap();
    let snapshot = storage::Snapshot::new(&dir, result.files, "SHA-256");
    let report = report::generate_report(&dir.to_string_lossy(), &snapshot, &result.files);

    let json = report::format_json(&report).unwrap();
    assert!(json.contains("\"files_scanned\""));
    assert!(json.contains("\"unchanged\""));
    assert!(json.contains("\"modified\""));
    assert!(json.contains("\"deleted\""));
    assert!(json.contains("\"created\""));
    assert!(json.contains("\"status\""));
    assert!(json.contains("OK"));
}

#[test]
fn verify_errors_when_no_snapshot_exists() {
    let dir = temp_dir("no_snapshot");
    let storage = storage::JsonFileStorage::new();
    let loaded = storage.load_latest_snapshot(&dir).unwrap();
    assert!(loaded.is_none());
}
