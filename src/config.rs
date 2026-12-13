use dialoguer::{Confirm, Input};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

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

pub(crate) fn handle_missing_config(r: &Path) -> Result<Option<PathBuf>> {
    eprintln!();
    let confirmation = Confirm::new()
        .with_prompt(format!(
            "No '{}' found. Initialize in the current directory? {}",
            CONFIG_NAME,
            r.display()
        ))
        .default(true)
        .interact()?;

    if confirmation {
        eprintln!();
        let default_config = Confirm::new()
            .with_prompt("Use default settings for the new config?")
            .default(true)
            .interact()?;

        if default_config {
            create_default_config(r)?;
        } else {
            create_custom_config(r)?;
        }

        eprintln!();
        eprintln!("'{}' created.", CONFIG_NAME);
        eprintln!();

        Ok(Some(r.to_path_buf()))
    } else {
        Ok(None)
    }
}

fn create_default_config(p: &Path) -> Result<()> {
    fs::write(p.join(CONFIG_NAME), toml::to_string(&Config::default())?)?;

    Ok(())
}

fn create_custom_config(p: &Path) -> Result<()> {
    // Max search depth
    let min_sd: usize = Input::new()
        .with_prompt("Min. search depth")
        .default(0)
        .allow_empty(true)
        .interact_text()?;

    let max_sd: usize = Input::new()
        .with_prompt("Max. search depth")
        .default(0)
        .allow_empty(true)
        .validate_with(|input: &usize| -> Result<(), &str> {
            if input >= &min_sd {
                Ok(())
            } else {
                Err("max. search depth must be greater or equal to min. serach depth.")
            }
        })
        .interact_text()?;

    let use_ignore: bool = Confirm::new()
        .with_prompt("Use ignore files?")
        .default(true)
        .interact()?;

    let ignore_hidden: bool = Confirm::new()
        .with_prompt("Ignore hidden folders and files?")
        .default(false)
        .interact()?;

    let disable_banner: bool = Confirm::new()
        .with_prompt("Disable the 'wooosh' banner?")
        .default(false)
        .interact()?;

    let case_sens: bool = Confirm::new()
        .with_prompt("Enable case sensitivity?")
        .default(false)
        .interact()?;
    /*
        Zie https://docs.rs/dialoguer/0.12.0/dialoguer/struct.Input.html#method.with_theme
        Te bekijken welke methods nog mogelijk zijn bij eerdere implementatie van Dialoguer, mss nog tweaks.

        Voor sd:
        - default (0)
        - show default
        - validation (method op Input)
        - interact_text
        - (with prompt)
    */

    let custom_config = Config {
        max_search_depth: max_sd,
        min_search_depth: min_sd,
        use_ignore_files: use_ignore,
        ignore_hidden,
        disable_woosh: disable_banner,
        case_sensitive: case_sens,
    };

    fs::write(p.join(CONFIG_NAME), toml::to_string(&custom_config)?)?;

    Ok(())
}

pub(crate) fn read_config(path: &Path) -> Result<Config> {
    let cfg_path = path.join(CONFIG_NAME);
    let cfg_text = &fs::read_to_string(&cfg_path)?;

    Ok(toml::from_str(cfg_text)?)
}

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Config {
    pub(crate) max_search_depth: usize,
    pub(crate) min_search_depth: usize,
    pub(crate) use_ignore_files: bool,
    pub(crate) ignore_hidden: bool,
    pub(crate) disable_woosh: bool,
    pub(crate) case_sensitive: bool,
}

impl Config {
    pub(crate) fn default() -> Config {
        Config {
            max_search_depth: 0,
            min_search_depth: 0,
            use_ignore_files: true,
            ignore_hidden: false,
            disable_woosh: false,
            case_sensitive: false,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_search_depth: 0,
            min_search_depth: 0,
            use_ignore_files: true,
            ignore_hidden: false,
            disable_woosh: false,
            case_sensitive: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn empty_config_uses_defaults() {
        let project = tempdir().unwrap();
        fs::write(project.path().join(CONFIG_NAME), "").unwrap();

        let cfg = read_config(project.path()).unwrap();

        assert_eq!(cfg.max_search_depth, 0);
        assert_eq!(cfg.min_search_depth, 0);
        assert!(cfg.use_ignore_files);
        assert!(!cfg.ignore_hidden);
        assert!(!cfg.disable_woosh);
        assert!(!cfg.case_sensitive);
    }

    #[test]
    fn partial_config_uses_defaults_for_missing_fields() {
        let project = tempdir().unwrap();
        fs::write(project.path().join(CONFIG_NAME), "max_search_depth = 4\n").unwrap();

        let cfg = read_config(project.path()).unwrap();

        assert_eq!(cfg.max_search_depth, 4);
        assert_eq!(cfg.min_search_depth, 0);
        assert!(cfg.use_ignore_files);
        assert!(!cfg.ignore_hidden);
        assert!(!cfg.disable_woosh);
        assert!(!cfg.case_sensitive);
    }

    #[test]
    fn full_config_reads_all_fields() {
        let project = tempdir().unwrap();
        fs::write(
            project.path().join(CONFIG_NAME),
            concat!(
                "max_search_depth = 3\n",
                "min_search_depth = 1\n",
                "use_ignore_files = false\n",
                "ignore_hidden = true\n",
                "disable_woosh = true\n",
                "case_sensitive = true\n",
            ),
        )
        .unwrap();

        let cfg = read_config(project.path()).unwrap();

        assert_eq!(cfg.max_search_depth, 3);
        assert_eq!(cfg.min_search_depth, 1);
        assert!(!cfg.use_ignore_files);
        assert!(cfg.ignore_hidden);
        assert!(cfg.disable_woosh);
        assert!(cfg.case_sensitive);
    }

    #[test]
    fn invalid_config_returns_error() {
        let project = tempdir().unwrap();
        fs::write(
            project.path().join(CONFIG_NAME),
            "max_search_depth = \"deep\"\n",
        )
        .unwrap();

        assert!(read_config(project.path()).is_err());
    }
}
