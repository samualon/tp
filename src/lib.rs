use anyhow::{Result, anyhow};
use dialoguer::Select;
use std::fs::read_dir;
use std::path::{Path, PathBuf};

const CONFIG_NAME: &str = "tp.toml";

/// Navigates up through directories from cwd to find the project root
/// identified by the *tp.toml* file.
///
/// Returns an Result<PathBuf> of this location.
fn find_root(start: &Path, config_name: &str) -> Result<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(config_name).is_file())
        .map(|dir| dir.to_path_buf())
        .ok_or_else(|| anyhow!("no {} found at or above {}", config_name, start.display()))
}

/// Takes in the root &Path and the search query &str to find
/// recursively search through directories and files under the
/// root that match the query by name.
///
/// Returns an Option of a vec with matches of this file's or folder's location.
fn find_matches(root: &Path, query: &str) -> Option<Vec<(String, PathBuf, DirEntryType)>> {
    let mut matches: Vec<(String, PathBuf, DirEntryType)> = Vec::new();

    // For each DirEntry in the given directory.
    for entry in read_dir(root).ok()? {
        // Extract the DirEntry if valid.
        let Ok(entry) = entry else {
            continue;
        };

        // Extract the path of the current entry.
        let path = entry.path();
        // Extract the target name of the current entry.
        let Ok(target_name) = entry.file_name().into_string() else {
            continue;
        };

        // If a directory matches the query by name, return its path.
        // If a file matches the query by name, return its path.
        if target_name == query {
            if path.is_dir() {
                matches.push((target_name, path.clone(), DirEntryType::Directory));
            } else {
                matches.push((target_name, root.to_path_buf(), DirEntryType::File));
            };
        };

        // If a directory doesn't match, search it recursively too.
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir()
            && let Some(x) = find_matches(&path, query)
        {
            matches.extend(x);
        };
    }

    if matches.is_empty() {
        None
    } else {
        Some(matches)
    }
}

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
    let root = find_root(&cfg.cwd, CONFIG_NAME)?;

    // Define the tp target based on the input argument.
    let mut targets = match cfg.query.as_str() {
        "/" => Some(vec![(
            "/".to_string(),
            root.clone(),
            DirEntryType::Directory,
        )]),
        _ => find_matches(&root, &cfg.query),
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
                DirEntryType::File => menu_entries.push(format!(
                    "{}\t(file '{}')",
                    display_path(&root, path).display(),
                    name
                )),
                DirEntryType::Directory => {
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

/// Contains the config relevant to the current tp execution.
pub struct Config {
    query: String,
    cwd: PathBuf,
}

impl Config {
    /// Constructor for the Config struct.
    pub fn new(arg_list: &[String], cwd: PathBuf) -> Result<Config> {
        let conf = Config {
            query: arg_list
                .get(1)
                .ok_or_else(|| anyhow!("usage: tp <name>"))?
                .clone(),
            cwd,
        };

        Ok(conf)
    }
}

enum DirEntryType {
    File,
    Directory,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn config_stores_parameters() {
        let arg_list = vec!["tp".to_string(), "src".to_string()];
        let cwd = PathBuf::from("/tmp/project");

        let config = Config::new(&arg_list, cwd.clone()).unwrap();

        assert_eq!(config.query, "src");
        assert_eq!(config.cwd, cwd);
    }

    #[test]
    fn config_fails_without_query() {
        let arg_list = vec!["tp".to_string()];
        let cwd = PathBuf::from("/tmp/project");

        assert!(Config::new(&arg_list, cwd).is_err())
    }

    #[test]
    fn find_project_root() {
        let project = tempdir().unwrap();
        fs::write(project.path().join("tp.toml"), "").unwrap();

        let found = find_root(project.path(), "tp.toml").unwrap();

        assert_eq!(found, project.path().to_path_buf());
    }

    #[test]
    fn find_project_root_above() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let start = project.join("src").join("parser").join("nested");

        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();
        fs::write(project.join("tp.toml"), "").unwrap();

        let found = find_root(&start, "tp.toml").unwrap();

        assert_eq!(found, project);
    }

    #[test]
    fn detect_no_root() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let start = project.join("src").join("parser").join("nested");

        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();

        assert!(find_root(&project, "tp.toml").is_err());
    }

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

        let config = Config {
            query: "nope".to_string(),
            cwd: start,
        };

        assert!(run(&config).is_err());
    }

    #[test]
    fn finds_matching_dir() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();

        let found = find_matches(&project, "lexer").unwrap();

        assert_eq!(found.len(), 1);

        let (name, path, kind) = found.into_iter().next().unwrap();

        assert_eq!(name, "lexer");
        assert_eq!(path, project.join("src").join("lexer"));
        assert!(matches!(kind, DirEntryType::Directory));
    }

    #[test]
    fn finds_matching_file() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let parent = project.join("src").join("lexer");
        fs::create_dir_all(&parent).unwrap();
        fs::write(parent.join("test.txt"), "test content").unwrap();

        let found = find_matches(&project, "test.txt").unwrap();

        assert_eq!(found.len(), 1);

        let (name, path, kind) = found.into_iter().next().unwrap();

        assert_eq!(name, "test.txt");
        assert_eq!(path, parent);
        assert!(matches!(kind, DirEntryType::File));
    }

    #[test]
    fn finds_multiple_matches() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();
        fs::create_dir_all(project.join("tests").join("lexer")).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::write(project.join("docs").join("lexer"), "").unwrap();

        let found = find_matches(&project, "lexer").unwrap();

        assert_eq!(found.len(), 3);

        let mut directory_targets = Vec::new();
        let mut file_targets = Vec::new();

        for (name, path, kind) in found {
            assert_eq!(name, "lexer");

            match kind {
                DirEntryType::Directory => directory_targets.push(path),
                DirEntryType::File => file_targets.push(path),
            }
        }

        directory_targets.sort();
        file_targets.sort();

        assert_eq!(
            directory_targets,
            vec![
                project.join("src").join("lexer"),
                project.join("tests").join("lexer"),
            ]
        );
        assert_eq!(file_targets, vec![project.join("docs")]);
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
