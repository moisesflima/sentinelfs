//! Shared error types for SentinelFS.
//!
//! All modules return [`crate::error::Result`], which is
//! `Result<T, SentinelError>`. This keeps error handling idiomatic and
//! centralised (see the "refactor: introduce shared error types" quality
//! phase).

use std::path::PathBuf;
use thiserror::Error;

/// Result type used throughout SentinelFS.
pub type Result<T> = std::result::Result<T, SentinelError>;

/// All errors produced by SentinelFS.
#[derive(Debug, Error)]
pub enum SentinelError {
    #[error("I/O error while {operation}: {source}")]
    Io {
        operation: String,
        #[source]
        source: std::io::Error,
    },
    #[error("filesystem scan error: {message}")]
    Scan { message: String },
    #[error("hashing error for path {path:?}: {message}")]
    Hashing { path: PathBuf, message: String },
    #[error("storage error: {message}")]
    Storage { message: String },
    #[error("configuration error: {message}")]
    Config { message: String },
    #[error("report error: {message}")]
    Report { message: String },
    #[error("integrity verification error: {message}")]
    Integrity { message: String },
    #[error("monitoring not initialized for directory {path:?}: {message}")]
    NotInitialized { path: PathBuf, message: String },
    #[error("monitoring is not yet implemented: {message}")]
    NotImplemented { message: String },
    #[error("unexpected error: {message}")]
    Unexpected { message: String },
}

impl SentinelError {
    pub fn io(operation: impl Into<String>, source: std::io::Error) -> Self {
        SentinelError::Io {
            operation: operation.into(),
            source,
        }
    }

    pub fn scan(message: impl Into<String>) -> Self {
        SentinelError::Scan {
            message: message.into(),
        }
    }

    pub fn hashing(path: impl Into<PathBuf>, message: impl Into<String>) -> Self {
        SentinelError::Hashing {
            path: path.into(),
            message: message.into(),
        }
    }

    pub fn storage(message: impl Into<String>) -> Self {
        SentinelError::Storage {
            message: message.into(),
        }
    }

    pub fn config(message: impl Into<String>) -> Self {
        SentinelError::Config {
            message: message.into(),
        }
    }

    pub fn report(message: impl Into<String>) -> Self {
        SentinelError::Report {
            message: message.into(),
        }
    }

    pub fn integrity(message: impl Into<String>) -> Self {
        SentinelError::Integrity {
            message: message.into(),
        }
    }

    pub fn not_initialized(path: impl Into<PathBuf>, message: impl Into<String>) -> Self {
        SentinelError::NotInitialized {
            path: path.into(),
            message: message.into(),
        }
    }

    pub fn not_implemented(message: impl Into<String>) -> Self {
        SentinelError::NotImplemented {
            message: message.into(),
        }
    }

    /// Exit code to use when this error surfaces through the CLI.
    pub fn exit_code(&self) -> i32 {
        match self {
            SentinelError::NotImplemented { .. } => 3,
            _ => 1,
        }
    }
}
