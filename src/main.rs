use anyhow::Result;
use std::env::{args, current_dir};

use tp::{Config, RunArgs, handle_input};

fn main() -> Result<()> {
    // Parse input
    let run_args: RunArgs = RunArgs::new(args().collect())?;
    let cwd = current_dir()?;

    // Construct run config.
    let config = Config::new(&run_args.arg_list, cwd)?;

    // Execute run with config.
    handle_input(&run_args, &config)?;

    Ok(())
}
