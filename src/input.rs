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

    match arg {
        "init" => {
            if args.len() > 3 {
                return Err(anyhow!("usage: tp init <shell>"));
            };

            Ok(RunArg::Init(
                args.get(2)
                    .ok_or_else(|| anyhow!("no shell type given."))?
                    .to_string(),
            ))
        }
        "-h" | "--help" => Ok(RunArg::Help),
        "-V" | "--version" => Ok(RunArg::Version),
        "--" => {
            if args.len() > 3 {
                return Err(anyhow!("usage: tp -- <literal name>"));
            };
            Ok(RunArg::Search(
                args.get(2)
                    .ok_or_else(|| anyhow!("usage: tp -- <literal name>"))?
                    .to_string(),
            ))
        }
        _ if arg.starts_with('-') => Err(anyhow!("unknown option '{}'", arg)),
        _ => {
            if args.len() > 2 {
                return Err(anyhow!("usage: tp <name>"));
            };

            Ok(RunArg::Search(arg.to_string()))
        }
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
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parse_fails_without_command() {
        assert!(parse_runargs(args(&["tp"])).is_err());
    }

    #[test]
    fn parses_search_name() {
        let parsed = parse_runargs(args(&["tp", "src"])).unwrap();

        let RunArg::Search(query) = parsed else {
            panic!("expected Search");
        };

        assert_eq!(query, "src");
    }

    #[test]
    fn parses_help_flags() {
        for flag in ["-h", "--help"] {
            let parsed = parse_runargs(args(&["tp", flag])).unwrap();

            assert!(matches!(parsed, RunArg::Help));
        }
    }

    #[test]
    fn parses_version_flags() {
        for flag in ["-V", "--version"] {
            let parsed = parse_runargs(args(&["tp", flag])).unwrap();

            assert!(matches!(parsed, RunArg::Version));
        }
    }

    #[test]
    fn parses_init_shell() {
        let parsed = parse_runargs(args(&["tp", "init", "bash"])).unwrap();

        let RunArg::Init(shell) = parsed else {
            panic!("expected Init");
        };

        assert_eq!(shell, "bash");
    }

    #[test]
    fn init_requires_shell() {
        assert!(parse_runargs(args(&["tp", "init"])).is_err());
    }

    #[test]
    fn double_dash_parses_literal_name() {
        for literal in ["init", "--help", "-h"] {
            let parsed = parse_runargs(args(&["tp", "--", literal])).unwrap();

            let RunArg::Search(query) = parsed else {
                panic!("expected Search");
            };

            assert_eq!(query, literal);
        }
    }

    #[test]
    fn double_dash_requires_name() {
        assert!(parse_runargs(args(&["tp", "--"])).is_err());
    }

    #[test]
    fn rejects_unknown_flags() {
        for flag in ["-x", "--unknown"] {
            assert!(parse_runargs(args(&["tp", flag])).is_err());
        }
    }

    #[test]
    fn search_rejects_extra_argument() {
        assert!(parse_runargs(args(&["tp", "src", "extra"])).is_err());
    }

    #[test]
    fn init_rejects_extra_argument() {
        assert!(parse_runargs(args(&["tp", "init", "bash", "extra"])).is_err());
    }

    #[test]
    fn double_dash_rejects_extra_argument() {
        assert!(parse_runargs(args(&["tp", "--", "src", "extra"])).is_err());
    }
}
