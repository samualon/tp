use anyhow::{Result, anyhow};
use dialoguer::Select;
use std::path::{Path, PathBuf};

use crate::search;

fn display_path(root: &Path, target: &Path) -> PathBuf {
    let Some(base) = root.parent() else {
        return target.to_path_buf();
    };

    target.strip_prefix(base).unwrap_or(target).to_path_buf()
}

/// Outputs the target directory path with a 'wooosh'.
fn output_target(target: &Path, disable_wooosh: bool) {
    if !disable_wooosh {
        eprintln!("\n »»»  Wooosh  »»»");
    };

    println!("{}", target.display());
}

pub(crate) fn handle_ui(
    query: &str,
    targets: Vec<(String, std::path::PathBuf, search::DirEntryType)>,
    root: PathBuf,
    disable_wooosh: bool,
) -> Result<()> {
    if targets.len() == 1 {
        output_target(&targets[0].1, disable_wooosh);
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

        eprintln!();
        let selection = Select::new()
            .with_prompt(format!(
                "Select a match for '{}' ({} found, q/ESC to cancel)",
                query,
                targets.len()
            ))
            .items(&menu_entries)
            .default(0)
            .max_length(5)
            .interact_opt()?;

        if let Some(x) = selection {
            output_target(
                &targets
                    .get(x)
                    .ok_or_else(|| anyhow!("Invalid item selected."))?
                    .1,
                disable_wooosh,
            );
        };
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
