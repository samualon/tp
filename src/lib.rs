use anyhow::{Result, anyhow};
use dialoguer::Select;
use std::path::{Path, PathBuf};

mod config;
mod search;

pub use config::Config;

const CONFIG_NAME: &str = "tp.toml";

fn display_path(root: &Path, target: &Path) -> PathBuf {
    let Some(base) = root.parent() else {
        return target.to_path_buf();
    };

    target.strip_prefix(base).unwrap_or(target).to_path_buf()
}

/// Outputs the target directory path with a 'wooosh'.
fn output_target(target: &Path) {
    eprintln!("\n == Wooosh ==>");
    println!("{}", target.display());
}

/// Runs the program's logic.
pub fn run(cfg: &Config) -> Result<()> {
    // Assign the *tp.toml* location to root.
    let root = search::find_root(&cfg.cwd, CONFIG_NAME)?;

    // Define the tp target based on the input argument.
    let mut targets = match cfg.query.as_str() {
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

    if targets.len() == 1 {
        output_target(&targets[0].1);
    } else {
        let mut menu_entries: Vec<String> = Vec::new();

        for (name, path, entry_type) in &targets {
            match entry_type {
                search::DirEntryType::File => menu_entries.push(format!(
                    "{}\t(file '{}')",
                    display_path(&root, path).display(),
                    name
                )),
                search::DirEntryType::Directory => {
                    menu_entries.push(format!("{}", display_path(&root, path).display()))
                }
            };
        }

        let selection = Select::new()
            .with_prompt(format!(
                "Select a match for '{}' ({} found, q/ESC to cancel)",
                cfg.query,
                targets.len()
            ))
            .items(&menu_entries)
            .interact_opt()?;

        if let Some(x) = selection {
            output_target(
                &targets
                    .get(x)
                    .ok_or_else(|| anyhow!("Invalid item selected."))?
                    .1,
            );
        };
    }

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

    #[test]
    fn display_path_keeps_project_root_name() {
        let root = PathBuf::from("/home/user/project");
        let target = root.join("src").join("lexer");

        assert_eq!(
            display_path(&root, &target),
            PathBuf::from("project").join("src").join("lexer")
        );
        assert_eq!(display_path(&root, &root), PathBuf::from("project"));
    }

    #[test]
    fn display_path_falls_back_to_full_path() {
        let root = PathBuf::from("/");
        let target = PathBuf::from("/tmp/file");

        assert_eq!(display_path(&root, &target), target);

        let root = PathBuf::from("/home/user/project");
        let target = PathBuf::from("/elsewhere/file");

        assert_eq!(display_path(&root, &target), target);
    }
}
