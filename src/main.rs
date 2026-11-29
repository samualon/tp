use std::env::{args, current_dir};
use std::fs::read_dir;
use std::path::{Path, PathBuf};

const CONFIG_NAME: &str = "tp.toml";

/// Navigates up through directories from cwd to find the project root
/// identified by the *tp.toml* file.
/// 
/// Returns an Option<PathBuf> of this location.
fn find_root(start: &Path, config_name: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(config_name).is_file())
        .map(|dir| dir.to_path_buf())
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
        if path.is_dir()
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

fn main() {
    // Load env arguments into a config.
    let arg_list: Vec<String> = args().collect();
    let config = Config::new(&arg_list);

    let cwd = current_dir().unwrap();

    // Assign the *tp.toml* location to root.
    let root = find_root(&cwd, CONFIG_NAME).expect("Project root not found, no tp.toml");

    // Define the tp target based on the input argument.
    let target = match config.query.as_str() {
        "/" => Some(root),
        _ => find_match(&root, &config.query)
    };
    
    // Final output for cd.
    match target {
        Some(path) => output_target(&path),
        None => eprintln!("File '{}' not found in project directory.", config.query)
    };
}

/// Contains the config relevant to the current tp execution.
struct Config {
    query: String,
}

impl Config {
    /// Constructor for the Config struct.
    fn new(query: &[String]) -> Config {
        Config {
            query: query.get(1).expect("Incorrect query argument!").clone(),
        }
    }
}
