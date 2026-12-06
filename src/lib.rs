use anyhow::{Result, anyhow};

mod config;
mod input;
mod output;
mod search;

pub use config::Config;
pub use input::{RunArgs, handle_input};

const CONFIG_NAME: &str = "tp.toml";

/// Runs the program's logic.
pub fn run(cfg: &config::Config) -> Result<()> {
    // Assign the *tp.toml* location to root.
    let root = search::find_root(&cfg.cwd, CONFIG_NAME)?;

    // Define the tp target based on the input argument.
    let mut targets: Vec<(String, std::path::PathBuf, search::DirEntryType)> =
        match cfg.query.as_str() {
            "/" => Some(vec![(
                "/".to_string(),
                root.clone(),
                search::DirEntryType::Directory,
            )]),
            _ => search::find_matches(&root, &cfg.query),
        }
        .ok_or_else(|| anyhow!("no match for '{}' in {}", cfg.query, root.display()))?;

    // DirEntryType doesn't implement Ord traits. Force sort on Name and Path only.
    targets.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    output::handle_ui(&cfg.query, targets, root)?;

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

        let config = config::Config {
            query: "nope".to_string(),
            cwd: start,
        };

        assert!(run(&config).is_err());
    }
}
