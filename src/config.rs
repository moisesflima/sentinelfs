//! Application configuration.
//!
//! v0.1.0 uses a JSON configuration file stored next to the snapshot inside a
//! `.sentinelfs` directory. TOML configuration is planned for v0.2.0.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const SENTINELFS_DIR: &str = ".sentinelfs";
const CONFIG_FILE_NAME: &str = "config.json";
const SNAPSHOT_FILE_NAME: &str = "snapshot.json";

/// Application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub db_path: PathBuf,
    pub snapshot_file: PathBuf,
}

impl Config {
    pub fn sentinel_dir(directory: &Path) -> PathBuf {
        directory.join(SENTINELFS_DIR)
    }

    pub fn config_path(directory: &Path) -> PathBuf {
        Self::sentinel_dir(directory).join(CONFIG_FILE_NAME)
    }

    pub fn snapshot_path(directory: &Path) -> PathBuf {
        Self::sentinel_dir(directory).join(SNAPSHOT_FILE_NAME)
    }

    /// Load configuration from disk, falling back to defaults when it is
    /// missing or malformed.
    pub fn load_or_default(directory: &Path) -> Self {
        let path = Self::config_path(directory);
        match std::fs::read_to_string(&path) {
            Ok(contents) => match serde_json::from_str::<Config>(&contents) {
                Ok(config) => return config,
                Err(_) => {}
            },
            Err(_) => {}
        }
        Self::default_for(directory)
    }

    pub fn default_for(directory: &Path) -> Self {
        Config {
            db_path: Self::sentinel_dir(directory),
            snapshot_file: Self::snapshot_path(directory),
        }
    }

    /// Persist configuration to disk.
    pub fn save(&self, directory: &Path) -> crate::error::Result<()> {
        let sentinel_dir = Self::sentinel_dir(directory);
        std::fs::create_dir_all(&sentinel_dir).map_err(|e| {
            crate::error::SentinelError::io("creating sentinel directory", e)
        })?;
        let path = Self::config_path(directory);
        let contents = serde_json::to_string_pretty(self)
            .map_err(|e| crate::error::SentinelError::config(e.to_string()))?;
        std::fs::write(&path, contents)
            .map_err(|e| crate::error::SentinelError::io("writing config file", e))?;
        Ok(())
    }

    /// Create the `.sentinelfs` directory and write the initial config.
    pub fn ensure_initialized(directory: &Path) -> crate::error::Result<Self> {
        let sentinel_dir = Self::sentinel_dir(directory);
        std::fs::create_dir_all(&sentinel_dir).map_err(|e| {
            crate::error::SentinelError::io("creating sentinel directory", e)
        })?;
        let config = Self::default_for(directory);
        config.save(directory)?;
        Ok(config)
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            db_path: PathBuf::from(".sentinelfs"),
            snapshot_file: PathBuf::from(".sentinelfs/snapshot.json"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn default_config_points_to_sentinel_dir() {
        let config = Config::default();
        assert!(config.db_path.ends_with(".sentinelfs"));
        assert!(config
            .snapshot_file
            .ends_with(".sentinelfs/snapshot.json"));
    }

    #[test]
    fn save_and_load_config_roundtrip() -> crate::error::Result<()> {
        let tmp = env::temp_dir().join(format!("sentinelfs-config-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp)?;

        let config = Config::default_for(&tmp);
        config.save(&tmp)?;

        let loaded = Config::load_or_default(&tmp);
        assert_eq!(loaded.db_path, config.db_path);
        assert_eq!(loaded.snapshot_file, config.snapshot_file);

        std::fs::remove_dir_all(&tmp).ok();
        Ok(())
    }
}
