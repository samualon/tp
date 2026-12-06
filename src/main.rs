use anyhow::Result;
use std::env::{args, current_dir};

use tp::{RunArgs, handle_input};

fn main() -> Result<()> {
    // Parse input
    let run_args: RunArgs = RunArgs::new(args().collect())?;
    let cwd = current_dir()?;

    // Execute run with config.
    handle_input(&run_args, &cwd)?;

    Ok(())
}
