use std::path::PathBuf;

use clap::Args;

#[derive(Args, Debug)]
pub struct GenerateArgs {
    #[arg(long)]
    pub goal: String,
    #[arg(long)]
    pub output: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct AnalyzeArgs {
    pub input: PathBuf,
}

#[derive(Args, Debug)]
pub struct ExecuteArgs {
    pub input: PathBuf,
}
