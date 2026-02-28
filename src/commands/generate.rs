use crate::cli::GenerateArgs;

#[allow(clippy::needless_pass_by_value)]
pub fn run(args: GenerateArgs) -> anyhow::Result<()> {
    if args.goal.trim().is_empty() {
        anyhow::bail!("goal must not be empty");
    }

    if let Some(output) = &args.output {
        let parent = output.parent().filter(|path| !path.as_os_str().is_empty());
        if let Some(parent_dir) = parent {
            if std::fs::metadata(parent_dir).is_err() {
                anyhow::bail!("output directory does not exist: {}", parent_dir.display());
            }
        }
    }

    println!("generate: received goal \"{}\"", args.goal);
    Ok(())
}
