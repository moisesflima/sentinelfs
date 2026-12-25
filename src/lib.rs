//! SentinelFS - Fast, Secure & Observable File Integrity Monitor.
//!
//! Library crate. The binary entry point lives in `src/main.rs` and simply
//! delegates to [`crate::cli::run`].
//!
//! Design decision (v0.1.0): processing is synchronous by design. Concurrency
//! (rayon/tokio/notify) is introduced only after tests and metrics are
//! established, to avoid premature complexity.

pub mod cli;
pub mod config;
pub mod error;
pub mod monitor;
pub mod report;
pub mod scanner;
pub mod storage;

pub use cli::run;
