//! Command line interface (stub).
//!
//! Command bodies are implemented in a later commit once the scanner,
//! storage and report modules exist.

use clap::Parser;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(name = "sentinelfs")]
#[command(about = "A fast and reliable file integrity monitoring CLI built with Rust.")]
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

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { directory } => {
            println!("sentinelfs: init '{directory}' (not yet implemented)");
            ExitCode::SUCCESS
        }
        Commands::Scan { directory } => {
            println!("sentinelfs: scan '{directory}' (not yet implemented)");
            ExitCode::SUCCESS
        }
        Commands::Verify { directory } => {
            println!("sentinelfs: verify '{directory}' (not yet implemented)");
            ExitCode::SUCCESS
        }
        Commands::Report { format } => {
            println!("sentinelfs: report format={format} (not yet implemented)");
            ExitCode::SUCCESS
        }
        Commands::Watch { directory } => {
            println!("sentinelfs: watch '{directory}' (planned for v0.2.0)");
            ExitCode::SUCCESS
        }
    }
}
