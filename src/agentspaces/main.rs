mod commands;
mod connection;
#[cfg(windows)]
mod install;
mod mcp;
mod terminal;

use std::process::ExitCode;

use clap::Parser;
use commands::Cli;

fn main() -> ExitCode {
    match Cli::parse().run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("AgentSpaces: {error:#}");
            ExitCode::FAILURE
        }
    }
}
