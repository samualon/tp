use anyhow::{Result, anyhow};

use crate::config::Config;
use crate::input::RunType::Search;
use crate::run;

pub struct RunArgs {
    arg_type: RunType,
    pub arg_list: Vec<String>,
}

pub enum RunType {
    Init,
    Search,
    Help,
    Version,
}

impl RunArgs {
    pub fn new(args: Vec<String>) -> Result<RunArgs> {
        match args
            .get(1)
            .map(String::as_str)
            .ok_or_else(|| anyhow!("usage: tp <name>"))?
        {
            "init" => Ok(RunArgs {
                arg_type: RunType::Init,
                arg_list: args,
            }),
            "-h" | "--help" => Ok(RunArgs {
                arg_type: RunType::Help,
                arg_list: args,
            }),
            "-V" | "--version" => Ok(RunArgs {
                arg_type: RunType::Version,
                arg_list: args,
            }),
            "--" => {
                if args
                    .get(2)
                    .map(String::as_str)
                    .ok_or_else(|| anyhow!("usage: tp <name>"))?
                    == "init"
                {
                    let mut new_args = args.clone();
                    new_args.remove(1);
                    Ok(RunArgs {
                        arg_type: Search,
                        arg_list: new_args,
                    })
                } else {
                    Err(anyhow!("usage: tp <name>"))
                }
            }
            _ => Ok(RunArgs {
                arg_type: RunType::Search,
                arg_list: args,
            }),
        }
    }
}

pub fn handle_input(run_args: &RunArgs, cfg: &Config) -> Result<()> {
    match run_args.arg_type {
        RunType::Init => {
            eprintln!("'init' not implemented yet.");
            Ok(())
        }
        RunType::Search => run(cfg),
        RunType::Help => {
            eprintln!("usage: tp <name>");
            Ok(())
        }
        RunType::Version => {
            eprintln!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
