//! Command line interface.
//!
//! MVP (v0.1.0): `init`, `scan`, `verify` and `report`. The `watch` command
//! is a placeholder for continuous monitoring, scheduled for v0.2.0.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::config::Config;
use crate::error::{Result, SentinelError};
use crate::monitor::{self, Monitor};
use crate::report::{self, OutputFormat};
use crate::scanner::{self, HashAlgorithm, ScanOptions};
use crate::storage::{JsonFileStorage, Snapshot, Storage};

/// SentinelFS - Fast, Secure & Observable File Integrity Monitor.
#[derive(Debug, Parser)]
#[command(name = "sentinelfs")]
#[command(about = "A fast and reliable file integrity monitoring CLI built with Rust.")]
#[command(long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, clap::Subcommand)]
pub enum Commands {
    /// Initialize monitoring for a directory.
    Init {
        #[arg(value_name = "DIRECTORY")]
        directory: String,
    },
    /// Scan a directory and persist a snapshot.
    Scan {
        #[arg(value_name = "DIRECTORY")]
        directory: String,
    },
    /// Verify a directory against the stored snapshot.
    Verify {
        #[arg(value_name = "DIRECTORY")]
        directory: String,
    },
    /// Generate an integrity report.
    Report {
        #[arg(long, value_name = "FORMAT", default_value = "text")]
        format: String,
    },
    /// Continuously monitor a directory (planned for v0.2.0).
    Watch {
        #[arg(value_name = "DIRECTORY")]
        directory: String,
    },
}

/// Run the CLI and return the process exit code.
pub fn run() -> ExitCode {
    tracing_subscriber::fmt().with_env_filter("sentinelfs").init();

    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Init { directory } => cmd_init(&directory),
        Commands::Scan { directory } => cmd_scan(&directory),
        Commands::Verify { directory } => cmd_verify(&directory),
        Commands::Report { format } => cmd_report(&format),
        Commands::Watch { directory } => cmd_watch(&directory),
    };

    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(e.exit_code() as u8)
        }
    }
}

fn cmd_init(directory: &str) -> Result<ExitCode> {
    let path = PathBuf::from(directory);
    if !path.is_dir() {
        return Err(SentinelError::scan(format!("not a directory: {directory}")));
    }
    let _config = Config::ensure_initialized(&path)?;
    println!("sentinelfs: initialized monitoring for '{directory}'");
    Ok(ExitCode::SUCCESS)
}

fn cmd_scan(directory: &str) -> Result<ExitCode> {
    let path = PathBuf::from(directory);
    let _ = Config::load_or_default(&path);

    let options = ScanOptions {
        algorithm: HashAlgorithm::Sha256,
        follow_links: false,
        ignore_errors: true,
    };
    let result = scanner::scan_directory(&path, &options)?;
    let snapshot = Snapshot::new(&path, result.files.clone(), result.algorithm.name());
    let storage = JsonFileStorage::new();
    storage.save_snapshot(&snapshot)?;

    println!(
        "sentinelfs: scanned {} file(s) in '{directory}' (algorithm: {})",
        result.file_count(),
        result.algorithm.name()
    );
    Ok(ExitCode::SUCCESS)
}

fn cmd_verify(directory: &str) -> Result<ExitCode> {
    let path = PathBuf::from(directory);
    let _ = Config::load_or_default(&path);
    let storage = JsonFileStorage::new();

    let snapshot = match storage.load_latest_snapshot(&path)? {
        Some(snapshot) => snapshot,
        None => {
            return Err(SentinelError::not_initialized(
                directory,
                "no snapshot found; run `sentinelfs scan` first",
            ));
        }
    };

    let options = ScanOptions {
        algorithm: HashAlgorithm::Sha256,
        follow_links: false,
        ignore_errors: true,
    };
    let current = scanner::scan_directory(&path, &options)?;
    let report = report::generate_report(directory, &snapshot, &current.files);
    report::print_report(&report, OutputFormat::Text)?;

    let code = match report.status {
        report::IntegrityStatus::Ok => ExitCode::SUCCESS,
        report::IntegrityStatus::ChangesDetected => ExitCode::from(1),
    };
    Ok(code)
}

fn cmd_report(format: &str) -> Result<ExitCode> {
    let directory = std::env::current_dir().map_err(|e| {
        SentinelError::io("reading current directory", e)
    })?;
    let directory_str = directory.to_string_lossy().to_string();

    let _ = Config::load_or_default(&directory);
    let storage = JsonFileStorage::new();

    let snapshot = match storage.load_latest_snapshot(&directory)? {
        Some(snapshot) => snapshot,
        None => {
            return Err(SentinelError::not_initialized(
                &directory_str,
                "no snapshot found; run `sentinelfs scan` first",
            ));
        }
    };

    let options = ScanOptions {
        algorithm: HashAlgorithm::Sha256,
        follow_links: false,
        ignore_errors: true,
    };
    let current = scanner::scan_directory(&directory, &options)?;
    let report = report::generate_report(&directory_str, &snapshot, &current.files);
    let format = OutputFormat::from_str(format)?;
    report::print_report(&report, format)?;

    Ok(ExitCode::SUCCESS)
}

fn cmd_watch(directory: &str) -> Result<ExitCode> {
    let monitor = monitor::PlannedMonitor;
    monitor.start(PathBuf::from(directory).as_path())?;
    Ok(ExitCode::SUCCESS)
}
