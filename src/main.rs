use anyhow::Result;
use std::env::args;

use tp::{RunArg, handle_input, parse_runargs};

fn main() -> Result<()> {
    // Parse input
    let run_args: RunArg = parse_runargs(args().collect())?;
    handle_input(&run_args)?;

    Ok(())
}
