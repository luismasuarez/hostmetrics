//! Hostmetrics agent binary: CLI, configuration and process wiring.

#![forbid(unsafe_code)]

mod admin;
mod app;
mod bootstrap;
mod cli;
mod config;
mod paths;
mod telemetry;

use std::process::ExitCode;

use clap::Parser;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = cli::Cli::parse();

    match cli::execute(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
