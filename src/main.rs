use std::env::current_dir;
use std::path::{Path, PathBuf};


const CONFIG_NAME: &str = "tester.toml";


fn find_root(start: &Path, config_name: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(config_name).is_file())
        .map(|dir| dir.to_path_buf())
}


fn main() {
    let path = current_dir().unwrap();

    let result = find_root(&path, CONFIG_NAME).expect("Not found");

    println!("Found here: {}", result.display());
}
