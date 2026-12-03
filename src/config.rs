use anyhow::{Result, anyhow};
use std::path::PathBuf;

/// Contains the config relevant to the current tp execution.
pub struct Config {
    pub(crate) query: String,
    pub(crate) cwd: PathBuf,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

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
}
