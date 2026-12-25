//! Integrity reporting (text and JSON).

use crate::error::{Result, SentinelError};
use crate::scanner::FileEntry;
use crate::storage::{ChangeKind, Snapshot};
use chrono::Utc;
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;

/// The result of an integrity verification.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub directory: String,
    pub scanned_at: String,
    pub algorithm: String,
    pub files_scanned: usize,
    pub unchanged: usize,
    pub modified: usize,
    pub deleted: usize,
    pub created: usize,
    pub status: IntegrityStatus,
    pub changes: Vec<ChangeSummary>,
}

/// Overall integrity status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum IntegrityStatus {
    Ok,
    ChangesDetected,
}

impl std::fmt::Display for IntegrityStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrityStatus::Ok => write!(f, "OK"),
            IntegrityStatus::ChangesDetected => write!(f, "CHANGES DETECTED"),
        }
    }
}

/// A summarized change for reporting.
#[derive(Debug, Clone, Serialize)]
pub struct ChangeSummary {
    pub kind: String,
    pub path: String,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
}

/// Output format for the report command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "text" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            other => Err(SentinelError::config(format!(
                "unsupported output format '{other}'"
            ))),
        }
    }
}

/// Build a report comparing a stored snapshot against a fresh scan of the
/// directory.
pub fn generate_report(
    directory: &str,
    snapshot: &Snapshot,
    current: &[FileEntry],
) -> Report {
    let changes = crate::storage::diff_snapshot(snapshot, current);

    let mut created = 0usize;
    let mut modified = 0usize;
    let mut deleted = 0usize;
    let mut change_summaries = Vec::with_capacity(changes.len());

    for change in &changes {
        match change.kind {
            ChangeKind::Created => created += 1,
            ChangeKind::Modified => modified += 1,
            ChangeKind::Deleted => deleted += 1,
        }
        change_summaries.push(ChangeSummary {
            kind: format!("{:?}", change.kind),
            path: change.path.clone(),
            old_hash: change.old_hash.clone(),
            new_hash: change.new_hash.clone(),
        });
    }

    let unchanged = current.len().saturating_sub(created + modified);
    let status = if changes.is_empty() {
        IntegrityStatus::Ok
    } else {
        IntegrityStatus::ChangesDetected
    };

    Report {
        directory: directory.to_string(),
        scanned_at: Utc::now().to_rfc3339(),
        algorithm: snapshot.algorithm.clone(),
        files_scanned: current.len(),
        unchanged,
        modified,
        deleted,
        created,
        status,
        changes: change_summaries,
    }
}

/// Render a report as human readable text.
pub fn format_text(report: &Report) -> String {
    let mut lines = Vec::new();
    lines.push("SentinelFS Integrity Report".to_string());
    lines.push(String::new());
    lines.push(format!("Directory: {}", report.directory));
    lines.push(String::new());
    lines.push(format!("Files scanned: {}", report.files_scanned));
    lines.push(format!("Unchanged:     {}", report.unchanged));
    lines.push(format!("Modified:      {}", report.modified));
    lines.push(format!("Deleted:       {}", report.deleted));
    lines.push(format!("Created:       {}", report.created));
    lines.push(String::new());
    lines.push(format!("Integrity status: {}", report.status));
    lines.push(String::new());
    if !report.changes.is_empty() {
        lines.push("Changes:".to_string());
        for change in &report.changes {
            lines.push(format!("  - {}: {}", change.kind, change.path));
        }
    }
    lines.join("\n")
}

/// Render a report as JSON.
pub fn format_json(report: &Report) -> Result<String> {
    serde_json::to_string_pretty(report)
        .map_err(|e| SentinelError::report(format!("serializing report: {e}")))
}

/// Print a report to stdout in the requested format.
pub fn print_report(report: &Report, format: OutputFormat) -> Result<()> {
    let out = match format {
        OutputFormat::Text => format_text(report),
        OutputFormat::Json => format_json(report)?,
    };
    let mut handle = std::io::stdout().lock();
    handle
        .write_all(out.as_bytes())
        .map_err(|e| SentinelError::io("writing report to stdout", e))?;
    handle
        .write_all(b"\n")
        .map_err(|e| SentinelError::io("writing report newline", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::FileEntry;
    use std::path::PathBuf;

    fn entry(path: &str, hash: &str) -> FileEntry {
        FileEntry {
            path: path.to_string(),
            hash: hash.to_string(),
            size: 0,
            modified_at: None,
        }
    }

    #[test]
    fn report_counts_created_modified_and_unchanged() {
        let snapshot = Snapshot::new(
            PathBuf::from("/dir"),
            vec![
                entry("/dir/a.txt", "aaa"),
                entry("/dir/b.txt", "bbb-old"),
            ],
            "SHA-256",
        );
        let current = vec![
            entry("/dir/a.txt", "aaa"),
            entry("/dir/b.txt", "bbb-new"),
            entry("/dir/c.txt", "ccc"),
        ];
        let report = generate_report("/dir", &snapshot, &current);

        assert_eq!(report.created, 1);
        assert_eq!(report.modified, 1);
        assert_eq!(report.deleted, 0);
        assert_eq!(report.unchanged, 1);
        assert_eq!(report.files_scanned, 3);
        assert_eq!(report.status, IntegrityStatus::ChangesDetected);
        assert_eq!(report.changes.len(), 2);
    }

    #[test]
    fn report_is_ok_when_nothing_changed() {
        let snapshot = Snapshot::new(
            PathBuf::from("/dir"),
            vec![entry("/dir/a.txt", "aaa")],
            "SHA-256",
        );
        let current = vec![entry("/dir/a.txt", "aaa")];
        let report = generate_report("/dir", &snapshot, &current);

        assert_eq!(report.status, IntegrityStatus::Ok);
        assert_eq!(report.changes.len(), 0);
        assert_eq!(report.unchanged, 1);
    }

    #[test]
    fn json_report_serializes_status_and_counts() {
        let snapshot = Snapshot::new(PathBuf::from("/dir"), vec![], "SHA-256");
        let current: Vec<FileEntry> = vec![];
        let report = generate_report("/dir", &snapshot, &current);
        let json = format_json(&report).unwrap();
        assert!(json.contains("\"files_scanned\""));
        assert!(json.contains("\"unchanged\""));
        assert!(json.contains("\"modified\""));
        assert!(json.contains("\"deleted\""));
        assert!(json.contains("\"created\""));
        assert!(json.contains("\"status\""));
    }
}
