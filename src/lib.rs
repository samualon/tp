use anyhow::{Result, anyhow};
use dialoguer::Confirm;
use std::{fs};
use std::path::PathBuf;

mod config;
mod input;
mod output;
mod search;

pub use input::{RunArg, handle_input, parse_runargs};
use config::Config;

const CONFIG_NAME: &str = "tp.toml";

/// Runs the search logic.
pub(crate) fn run(query: &str, cwd: PathBuf) -> Result<()> {
    // Assign the *tp.toml* location to root if it can be found.
    // Else, ask the user to create it.
    // Else return.
    let root;

    match search::find_root(&cwd, CONFIG_NAME) {
        Some(r) => root = r,
        None => {
            eprintln!();
            let confirmation = Confirm::new()
                .with_prompt(format!(
                    "No '{}' found. Initialize in the current directory? {}",
                    CONFIG_NAME,
                    cwd.display()
                ))
                .interact()?;

            if confirmation {
                fs::write(
                    cwd.join(CONFIG_NAME), 
                    toml::to_string(&Config::default())?
                )?;

                root = cwd;

                eprintln!("'{}' created.", CONFIG_NAME);
                eprintln!();
            } else {
                return Ok(());
            }
        }
    }

    // Define the tp target based on the input argument.
    let mut targets: Vec<(String, std::path::PathBuf, search::DirEntryType)> = match query {
        "/" => Some(vec![(
            "/".to_string(),
            root.clone(),
            search::DirEntryType::Directory,
        )]),
        _ => search::find_matches(&root, query),
    }
    .ok_or_else(|| anyhow!("no match for '{}' in {}", query, root.display()))?;

    // DirEntryType doesn't implement Ord traits. Force sort on Name and Path only.
    targets.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    output::handle_ui(query, targets, root)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn query_not_found() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let start = project.join("src").join("parser").join("nested");

        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();
        fs::write(project.join("tp.toml"), "").unwrap();

        assert!(run("nope", start).is_err());
    }

    #[test]
    fn run_searches_from_found_root() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let start = project.join("src").join("nested");
        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::write(project.join(CONFIG_NAME), "").unwrap();

        assert!(run("docs", start).is_ok());
    }
}
