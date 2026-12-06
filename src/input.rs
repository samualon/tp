use std::env::current_dir;

use anyhow::{Result, anyhow};

use crate::run;

const HELP_TEXT: &str = "tp - project-scoped cd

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

pub enum RunArg {
    Init(String),
    Search(String),
    Help,
    Version,
}

pub fn parse_runargs(args: Vec<String>) -> Result<RunArg> {
    let arg = args
        .get(1)
        .map(String::as_str)
        .ok_or_else(|| anyhow!("usage: tp <name>"))?;

    match arg
    {
        "init" => Ok(RunArg::Init(
            args.get(2)
                .ok_or_else(|| anyhow!("no shell type given."))?
                .to_string(),
        )),
        "-h" | "--help" => Ok(RunArg::Help),
        "-V" | "--version" => Ok(RunArg::Version),
        "--" => Ok(RunArg::Search(
            args.get(2)
                .ok_or_else(|| anyhow!("usage: tp -- <literal name>"))?
                .to_string(),
        )),
        _ => Ok(RunArg::Search(arg.to_string())),
    }
}

pub fn handle_input(run_arg: &RunArg) -> Result<()> {
    match run_arg {
        RunArg::Init(shell) => {
            eprintln!("'init' not implemented yet. {}", shell);
            Ok(())
        }
        RunArg::Search(query) => {
            let cwd = current_dir()?;
            run(query, cwd)
        },
        RunArg::Help => {
            eprintln!("{}", HELP_TEXT);
            Ok(())
        }
        RunArg::Version => {
            eprintln!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
