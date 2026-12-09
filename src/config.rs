use std::path::{Path, PathBuf};
use std::fs;
use dialoguer::Confirm;

use anyhow::{Result, anyhow};
use serde::Serialize;

pub(crate) const CONFIG_NAME: &str = "tp.toml";

pub(crate) fn provide_shell_command(shell: &str) -> Result<()> {
    match shell {
        "bash" | "zsh" => {
            println!(
                "tp() {{
                    local dir
                    dir=\"$(command tp \"$@\")\" || return
                    [ -n \"$dir\" ] && cd -- \"$dir\"
                }}
                "
            );
            Ok(())
        }
        "fish" => {
            println!(
                "function tp
                    set -l dir (command tp $argv)
                    or return
                    test -n \"$dir\"; and cd -- $dir
                end"
            );
            Ok(())
        }
        _ => Err(anyhow!("tp: unknown shell in shell config: {}", shell)),
    }
}

pub(crate) fn handle_missing_config(r: &PathBuf) -> Result<Option<PathBuf>> {
    eprintln!();
    let confirmation = Confirm::new()
        .with_prompt(format!(
            "No '{}' found. Initialize in the current directory? {}",
            CONFIG_NAME,
            r.display()
        ))
        .interact()?;

    if confirmation {
        let default_config = Confirm::new()
        .with_prompt("Use default settings for the new config?")
        .interact()?;

        if default_config {
            create_default_config(r)?;
        } else {
            create_custom_config(r);
        }
        
        Ok(Some(r.clone()))
    } else {
        return Ok(None);
    }
}

fn create_default_config(p: &PathBuf) -> Result<()> {
    fs::write(
        p.join(CONFIG_NAME), 
        toml::to_string(&Config::default())?
    )?;

    eprintln!("'{}' created.", CONFIG_NAME);
    eprintln!();

    Ok(())
}

fn create_custom_config(p: &PathBuf) {

}


#[derive(Serialize)]
pub(crate) struct Config {
    max_search_depth: u8,
    min_search_depth: u8,
    use_ignore_files: bool,
    ignore_hidden: bool,
    disable_woosh: bool,
    case_sensitive: bool,
}

impl Config {
    pub(crate) fn default() -> Config {
        Config {
            max_search_depth: 0,
            min_search_depth: 0,
            use_ignore_files: true,
            ignore_hidden: false,
            disable_woosh: false,
            case_sensitive: true,
        }
    }
}
