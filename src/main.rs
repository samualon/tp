use std::env::{args, current_dir};
use std::fs::read_dir;
use std::path::{Path, PathBuf};

const CONFIG_NAME: &str = "tp.toml";

fn find_root(start: &Path, config_name: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(config_name).is_file())
        .map(|dir| dir.to_path_buf())
}

fn find_match(root: &Path, query: &str) -> Option<PathBuf> {
    for entry in read_dir(root).ok()? {
        let Ok(entry) = entry else {
            continue;
        };

        let path = entry.path();
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };

        if file_name == query {
            if path.is_dir() {
                return Some(path);
            } else {
                return Some(root.to_path_buf());
            };
        };

        if path.is_dir()
            && let Some(x) = find_match(&path, query)
        {
            return Some(x);
        };
    }

    None
}

fn output_target(target: &Path) {
    eprintln!("== Wooosh ==>");
    println!("{}", target.display());
}

fn main() {
    let arg_list: Vec<String> = args().collect();
    let config = Config::new(&arg_list);

    let cwd = current_dir().unwrap();

    let root = find_root(&cwd, CONFIG_NAME).expect("Project root not found, no tp.toml");

    let target = match config.query.as_str() {
        "/" => Some(root),
        _ => find_match(&root, &config.query)
    };
    
    match target {
        Some(path) => output_target(&path),
        None => eprintln!("File '{}' not found in project directory.", config.query)
    };
}

struct Config {
    query: String,
}

impl Config {
    fn new(query: &[String]) -> Config {
        Config {
            query: query.get(1).expect("Incorrect query argument!").clone(),
        }
    }
}
