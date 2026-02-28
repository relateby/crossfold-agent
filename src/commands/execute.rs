use crate::cli::ExecuteArgs;

#[allow(clippy::needless_pass_by_value)]
pub fn run(args: ExecuteArgs) -> anyhow::Result<()> {
    if !args.input.try_exists()? {
        anyhow::bail!("no such file: {}", args.input.display());
    }
    if !args.input.is_file() {
        anyhow::bail!("expected a file, got a directory: {}", args.input.display());
    }

    println!("execute: received input \"{}\"", args.input.display());
    Ok(())
}
