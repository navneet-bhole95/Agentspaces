mod commands;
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
