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

    pub fn solution_path(&self, problem_id: &str, problem_slug: &str, language: &str) -> PathBuf {
        let ext = language_to_extension(language);
        self.solutions_dir()
            .join(problem_id)
            .join(format!("{}.{}", problem_slug, ext))
    }

    pub fn ensure_solution_file(
        &self,
        problem_id: &str,
        problem_slug: &str,
        language: &str,
        code_stub: Option<&str>,
    ) -> Result<PathBuf> {
        let problem_dir = self.solutions_dir().join(problem_id);
        fs::create_dir_all(&problem_dir)
            .with_context(|| format!("Failed to create directory: {}", problem_dir.display()))?;

        let ext = language_to_extension(language);
        let solution_path = problem_dir.join(format!("{}.{}", problem_slug, ext));

        // Only create file if it doesn't exist and we have a stub
        if !solution_path.exists() {
            if let Some(stub) = code_stub {
                fs::write(&solution_path, stub).with_context(|| {
                    format!("Failed to write solution file: {}", solution_path.display())
                })?;
            } else {
                fs::write(&solution_path, "").with_context(|| {
                    format!(
                        "Failed to create solution file: {}",
                        solution_path.display()
                    )
                })?;
            }
        }

        Ok(solution_path)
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

fn language_to_extension(language: &str) -> &'static str {
    match language.to_lowercase().as_str() {
        "rust" => "rs",
        "python" => "py",
        "python3" => "py",
        "java" => "java",
        "cpp" | "c++" => "cpp",
        "c" => "c",
        "javascript" | "js" => "js",
        "typescript" | "ts" => "ts",
        "go" => "go",
        "ruby" => "rb",
        "kotlin" => "kt",
        "swift" => "swift",
        "php" => "php",
        "csharp" | "c#" => "cs",
        "scala" => "scala",
        "r" => "r",
        "dart" => "dart",
        "elixir" => "ex",
        "erlang" => "erl",
        "haskell" => "hs",
        "clojure" => "clj",
        "julia" => "jl",
        "lua" => "lua",
        "perl" => "pl",
        "sql" => "sql",
        "bash" => "sh",
        _ => "txt",
    }
}
