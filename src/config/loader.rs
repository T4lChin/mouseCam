//! Configuration file loading and saving.

use super::schema::Config;
use anyhow::Result;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn};

/// Get the configuration directory path
pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("com", "handflow", "HandFlow")
        .map(|dirs| dirs.config_dir().to_path_buf())
}

/// Get the configuration file path
pub fn config_file_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("config.toml"))
}

/// Load configuration from file
pub fn load_config() -> Result<Config> {
    let path = config_file_path()
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;

    if !path.exists() {
        anyhow::bail!("Config file not found: {:?}", path);
    }

    let content = fs::read_to_string(&path)?;
    let config: Config = toml::from_str(&content)?;

    info!("Loaded configuration from {:?}", path);
    Ok(config)
}

/// Load configuration, creating default if not exists
pub fn load_or_create_default() -> Result<Config> {
    match load_config() {
        Ok(config) => Ok(config),
        Err(_) => {
            warn!("Config not found, creating default");

            // Create config directory if needed
            if let Some(dir) = config_dir() {
                fs::create_dir_all(&dir)?;

                // Write default config
                let config = Config::default();
                let content = toml::to_string_pretty(&config)?;

                let path = dir.join("config.toml");
                fs::write(&path, content)?;

                info!("Created default configuration at {:?}", path);
            }

            Ok(Config::default())
        }
    }
}

/// Save configuration to file
pub fn save_config(config: &Config) -> Result<()> {
    let path = config_file_path()
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;

    // Ensure directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = toml::to_string_pretty(config)?;
    fs::write(&path, content)?;

    info!("Saved configuration to {:?}", path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_serialization() {
        let config = Config::default();
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();

        assert_eq!(parsed.tracking.detection_confidence, config.tracking.detection_confidence);
    }
}
