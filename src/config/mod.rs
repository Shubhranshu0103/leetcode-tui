#![allow(dead_code)]

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_language: String,
    pub editor: Option<String>,
    pub theme: String,
}

impl Config {
    pub fn default_language() -> String {
        "rust".to_string()
    }

    pub fn default_theme() -> String {
        "default".to_string()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_language: Self::default_language(),
            editor: None,
            theme: Self::default_theme(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Session {
    pub session_cookie: Option<String>,
    pub csrf_token: Option<String>,
}

impl Session {
    pub fn is_authenticated(&self) -> bool {
        self.session_cookie.is_some() && self.csrf_token.is_some()
    }
}

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    pub fn new() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("", "", "leetcode-tui")
            .context("Failed to determine config directory")?;
        let config_dir = proj_dirs.config_dir().to_path_buf();
        fs::create_dir_all(&config_dir).with_context(|| {
            format!(
                "Failed to create config directory: {}",
                config_dir.display()
            )
        })?;
        fs::create_dir_all(config_dir.join("solutions"))?;
        Ok(Self { config_dir })
    }

    pub fn config_path(&self) -> PathBuf {
        self.config_dir.join("config.json")
    }

    pub fn session_path(&self) -> PathBuf {
        self.config_dir.join("session.json")
    }

    pub fn solutions_dir(&self) -> PathBuf {
        self.config_dir.join("solutions")
    }

    pub fn load_config(&self) -> Result<Config> {
        let path = self.config_path();
        if !path.exists() {
            return Ok(Config::default());
        }
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config from {}", path.display()))?;
        let config: Config = serde_json::from_str(&contents)
            .with_context(|| format!("Failed to parse config from {}", path.display()))?;
        Ok(config)
    }

    pub fn save_config(&self, config: &Config) -> Result<()> {
        let path = self.config_path();
        let contents =
            serde_json::to_string_pretty(config).context("Failed to serialize config")?;
        fs::write(&path, contents)
            .with_context(|| format!("Failed to write config to {}", path.display()))?;
        Ok(())
    }

    pub fn load_session(&self) -> Result<Session> {
        let path = self.session_path();
        if !path.exists() {
            return Ok(Session::default());
        }
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read session from {}", path.display()))?;
        let session: Session = serde_json::from_str(&contents)
            .with_context(|| format!("Failed to parse session from {}", path.display()))?;
        Ok(session)
    }

    pub fn save_session(&self, session: &Session) -> Result<()> {
        let path = self.session_path();
        let contents =
            serde_json::to_string_pretty(session).context("Failed to serialize session")?;
        fs::write(&path, contents)
            .with_context(|| format!("Failed to write session to {}", path.display()))?;
        Ok(())
    }
}
