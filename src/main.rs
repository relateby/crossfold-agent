#![deny(clippy::all)]
#![warn(clippy::pedantic)]

mod cli;
mod commands;
mod error;

use clap::{Parser, Subcommand};
use cli::{AnalyzeArgs, ExecuteArgs, GenerateArgs};

#[derive(Parser, Debug)]
#[command(name = "crossfold")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Generate(GenerateArgs),
    Analyze(AnalyzeArgs),
    Execute(ExecuteArgs),
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Generate(args) => commands::run_generate(args),
        Command::Analyze(args) => commands::run_analyze(args),
        Command::Execute(args) => commands::run_execute(args),
    }
}
