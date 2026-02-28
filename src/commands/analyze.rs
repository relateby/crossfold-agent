use crate::cli::AnalyzeArgs;

#[allow(clippy::needless_pass_by_value)]
pub fn run(args: AnalyzeArgs) -> anyhow::Result<()> {
    if !args.input.try_exists()? {
        anyhow::bail!("no such file: {}", args.input.display());
    }
    if !args.input.is_file() {
        anyhow::bail!("expected a file, got a directory: {}", args.input.display());
    }

    println!("analyze: received input \"{}\"", args.input.display());
    Ok(())
}
