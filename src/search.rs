use std::path::{Path, PathBuf};

use crate::config;

/// Navigates up through directories from cwd to find the project root
/// identified by the *tp.toml* file.
///
/// Returns an Option<PathBuf> of this location.
pub(crate) fn find_root(start: &Path, config_name: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(config_name).is_file())
        .map(|dir| dir.to_path_buf())
}

/// Takes in the root &Path and the search query &str to find
/// recursively search through directories and files under the
/// root that match the query by name.
///
/// Returns an Option of a vec with matches of this file's or folder's location.
pub(crate) fn find_matches(
    root: &Path,
    query: &str,
    cfg: &config::Config
) -> Option<Vec<(String, PathBuf, DirEntryType)>> {
    let mut matches: Vec<(String, PathBuf, DirEntryType)> = Vec::new();

    let min_sd: Option<usize> = if cfg.min_search_depth == 0 { None } else { Some(cfg.min_search_depth)};
    let max_sd: Option<usize> = if cfg.max_search_depth == 0 { None } else { Some(cfg.min_search_depth)};

    // For each DirEntry in the given directory.
    for entry in ignore::WalkBuilder::new(root)
        .min_depth(min_sd)
        .max_depth(max_sd)
        .ignore(cfg.use_ignore_files)
        .git_ignore(cfg.use_ignore_files)
        .hidden(!cfg.ignore_hidden)
        .ignore_case_insensitive(!cfg.case_sensitive)
        .build() 
        {
        // Extract the DirEntry if valid.
        let Ok(entry) = entry else {
            continue;
        };

        // Extract the path of the current entry.
        let path = entry.path();
        // Extract the target name of the current entry.
        let Some(target_name) = entry.file_name().to_str() else {
            continue;
        };

        // If a directory matches the query by name, return its path.
        // If a file matches the query by name, return its containing directory
        if compare_target_with_query(&target_name, query, cfg.case_sensitive) {
            if path.is_dir() {
                matches.push((
                    target_name.to_string(),
                    PathBuf::from(path),
                    DirEntryType::Directory,
                ));
            } else {
                let Some(p) = path.parent() else {
                    continue;
                };

                matches.push((
                    target_name.to_string(),
                    PathBuf::from(p),
                    DirEntryType::File,
                ));
            };
        };
    }
    if matches.is_empty() {
        None
    } else {
        Some(matches)
    }
}

fn compare_target_with_query(tg: &str, query: &str, case_sensitive: bool) -> bool {
    if case_sensitive {
        tg == query
    } else {
        tg.to_ascii_lowercase() == query.to_ascii_lowercase()
    }
}

pub(crate) enum DirEntryType {
    File,
    Directory,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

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

        assert!(find_root(&project, "tp.toml").is_none());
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
    fn ignores_directory_from_ignore_file() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        fs::create_dir_all(project.join("ignored").join("lexer")).unwrap();
        fs::create_dir_all(project.join("src").join("lexer")).unwrap();
        fs::write(project.join(".ignore"), "ignored\n").unwrap();

        let found = find_matches(&project, "lexer").unwrap();

        assert_eq!(found.len(), 1);

        let (_, path, kind) = found.into_iter().next().unwrap();

        assert_eq!(path, project.join("src").join("lexer"));
        assert!(matches!(kind, DirEntryType::Directory));
    }

    #[test]
    fn ignores_file_from_ignore_file() {
        let sandbox = tempdir().unwrap();

        let project = sandbox.path().join("project");
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join("docs").join("secret.txt"), "").unwrap();
        fs::write(project.join("src").join("secret.txt"), "").unwrap();
        fs::write(project.join(".ignore"), "docs/secret.txt\n").unwrap();

        let found = find_matches(&project, "secret.txt").unwrap();

        assert_eq!(found.len(), 1);

        let (_, path, kind) = found.into_iter().next().unwrap();

        assert_eq!(path, project.join("src"));
        assert!(matches!(kind, DirEntryType::File));
    }
}
