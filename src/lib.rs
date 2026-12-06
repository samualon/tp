use std::path::Path;

use anyhow::{Result, anyhow};

mod input;
mod output;
mod search;

pub use input::{RunArgs, handle_input};

const CONFIG_NAME: &str = "tp.toml";

/// Runs the program's logic.
pub fn run(runargs: &RunArgs, cwd: &Path) -> Result<()> {
    // Assign the *tp.toml* location to root.
    let root = search::find_root(cwd, CONFIG_NAME)?;
    let query = runargs.arg_list.get(1).ok_or_else(|| anyhow!("invalid search argument"))?;

    // Define the tp target based on the input argument.
    let mut targets: Vec<(String, std::path::PathBuf, search::DirEntryType)> =
        match query.as_str() {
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

        let config = config::Config {
            query: "nope".to_string(),
            cwd: start,
        };

        assert!(run(&config).is_err());
    }
}
