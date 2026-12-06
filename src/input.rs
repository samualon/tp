use std::path::Path;

use anyhow::{Result, anyhow};

use crate::input::RunType::Search;
use crate::run;

const HELP_TEXT: &str = 
"tp - project-scoped cd

Usage:
  tp [OPTIONS] [--] <NAME>
  tp init <SHELL>

Arguments:
  <NAME>  Directory or file name to find inside the current project

Options:
  -h, --help     Print help
  -V, --version  Print version
  --             Treat the next argument as a literal name

Commands:
  init <SHELL>  Print shell integration for bash, zsh, or fish

Examples:
  tp src          Jump to the nearest directory named src
  tp main.rs      Jump to the directory containing main.rs
  tp /            Jump to the project root
  tp -- -h        Search for a name that starts with '-'";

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
    pub fn new(mut args: Vec<String>) -> Result<RunArgs> {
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
                args.remove(1);
                Ok(RunArgs {
                    arg_type: Search,
                    arg_list: args,
                })
            }
            _ => Ok(RunArgs {
                arg_type: RunType::Search,
                arg_list: args,
            }),
        }
    }
}

pub fn handle_input(run_args: &RunArgs, cwd: &Path) -> Result<()> {
    match run_args.arg_type {
        RunType::Init => {
            eprintln!("'init' not implemented yet.");
            Ok(())
        }
        RunType::Search => run(run_args, cwd),
        RunType::Help => {
            eprintln!("{}", HELP_TEXT);
            Ok(())
        }
        RunType::Version => {
            eprintln!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
