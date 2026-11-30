use anyhow::Result;
use std::env::{args, current_dir};

use tp::Config;
use tp::run;

fn main() -> Result<()> {
    // Construct run config.
    let arg_list: Vec<String> = args().collect();
    let cwd = current_dir()?;
    let config = Config::new(&arg_list, cwd)?;

    // Execute run with config.
    run(&config)
}
