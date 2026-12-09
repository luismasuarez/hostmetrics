//! Hostmetrics agent binary: CLI entry point.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::Parser;
use hostmetrics_daemon::cli::{self, Cli};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli::execute(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
