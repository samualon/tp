use anyhow::{Result, anyhow};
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
        .ok_or_else(|| anyhow!("No '{}' file found.", config_name))
}

/// Takes in the root &Path and the search query &str to find
/// recursively search through directories and files under the
/// root that match the query by name.
///
/// Returns an Option<PathBuf> of this file's or folder's location.
fn find_match(root: &Path, query: &str) -> Option<PathBuf> {
    // For each DirEntry in the given directory.
    for entry in read_dir(root).ok()? {
        // Extract the DirEntry if valid.
        let Ok(entry) = entry else {
            continue;
        };

        // Extract the path of the current entry.
        let path = entry.path();
        // Extract the file name of the current entry.
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };

        // If a directory matches the query by name, return its path.
        // If a file matches the query by name, return its path.
        if file_name == query {
            if path.is_dir() {
                return Some(path);
            } else {
                return Some(root.to_path_buf());
            };
        };

        // If a directory doesn't match, search it recursively too.
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir()
            && let Some(x) = find_match(&path, query)
        {
            return Some(x);
        };
    }

    None
}

/// Outputs the target directory path with a 'wooosh'.
fn output_target(target: &Path) {
    eprintln!("== Wooosh ==>");
    println!("{}", target.display());
}

/// Runs the program's logic.
pub fn run(cfg: &Config) -> Result<()> {
    // Assign the *tp.toml* location to root.
    let root = find_root(&cfg.cwd, CONFIG_NAME)?;

    // Define the tp target based on the input argument.
    let target = match cfg.query.as_str() {
        "/" => Some(root),
        _ => find_match(&root, &cfg.query),
    }
    .ok_or_else(|| anyhow!("File '{}' not found in project directory.", cfg.query))?;

    output_target(&target);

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
                .ok_or_else(|| anyhow!("Usage: tp <name>"))?
                .clone(),
            cwd,
        };

        Ok(conf)
    }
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
        let start = project.join("src").join("parser").join("nested");

        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();

        let found = find_match(&project, "lexer");

        assert_eq!(found, Some(project.join("src").join("lexer")));
    }

    #[test]
    fn finds_matching_file() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        let start = project.join("src").join("parser").join("nested");

        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();
        fs::write(
            project.join("src").join("lexer").join("test.txt"),
            "test content",
        )
        .unwrap();

        let found = find_match(&project, "test.txt");

        assert_eq!(found, Some(project.join("src").join("lexer")));
    }
}
