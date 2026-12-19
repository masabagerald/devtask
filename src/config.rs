use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;

use devtask::priority::Priority;
use serde::Deserialize;
use tracing::{debug, info};

/// Settings from ~/.config/devtask/config.toml. Every setting is optional.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Priority for new tasks when --priority isn't given.
    pub default_priority: Priority,
    /// Database file, instead of the standard data folder.
    pub database: Option<PathBuf>,
}

/// Where the config file lives: $DEVTASK_CONFIG if set, otherwise the standard config folder.
pub fn config_path() -> Option<PathBuf> {
    if let Ok(path) = env::var("DEVTASK_CONFIG") {
        return Some(PathBuf::from(path));
    }
    dirs::config_dir().map(|dir| dir.join("devtask").join("config.toml"))
}

/// Parse config text. Separate from `load` so it can be tested without files.
pub fn parse(text: &str) -> Result<Config, toml::de::Error> {
    toml::from_str(text)
}

/// Load the config file. A missing file means "use the defaults".
pub fn load() -> Result<Config, Box<dyn Error>> {
    let Some(path) = config_path() else {
        debug!("no config folder on this system; using defaults");
        return Ok(Config::default());
    };

    match fs::read_to_string(&path) {
        Ok(text) => {
            info!(path = %path.display(), "loaded config");
            parse(&text)
                .map_err(|e| format!("invalid config file {}: {e}", path.display()).into())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            debug!(path = %path.display(), "no config file; using defaults");
            Ok(Config::default())
        }
        Err(e) => Err(format!("could not read {}: {e}", path.display()).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_config_uses_defaults() {
        let config = parse("").unwrap();
        assert_eq!(config.default_priority, Priority::Medium);
        assert_eq!(config.database, None);
    }

    #[test]
    fn full_config_is_read() {
        let text = r#"
default_priority = "high"
database = "/tmp/tasks.db"
"#;
        let config = parse(text).unwrap();
        assert_eq!(config.default_priority, Priority::High);
        assert_eq!(config.database, Some(PathBuf::from("/tmp/tasks.db")));
    }

    #[test]
    fn unknown_setting_is_rejected() {
        assert!(parse(r#"default_priorty = "high""#).is_err());
    }

    #[test]
    fn invalid_priority_is_rejected() {
        assert!(parse(r#"default_priority = "urgent""#).is_err());
    }
}