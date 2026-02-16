use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_database_path")]
    pub database_path: PathBuf,

    #[serde(default)]
    pub hlidac_api_token: Option<String>,

    #[serde(default = "HttpConfig::default")]
    pub http: HttpConfig,

    #[serde(default = "DnsConfig::default")]
    pub dns: DnsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpConfig {
    #[serde(default = "default_user_agent")]
    pub user_agent: String,

    #[serde(default = "default_rate_limit")]
    pub rate_limit_per_second: u32,

    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsConfig {
    #[serde(default = "default_dns_servers")]
    pub servers: Vec<String>,

    #[serde(default = "default_dns_timeout")]
    pub timeout_seconds: u64,
}

fn default_database_path() -> PathBuf {
    data_dir().join("czechpolitinet.db")
}

fn default_user_agent() -> String {
    "CzechPolitiNet/0.1 (OSINT research tool)".to_string()
}

fn default_rate_limit() -> u32 {
    5
}

fn default_timeout() -> u64 {
    30
}

fn default_dns_servers() -> Vec<String> {
    vec!["8.8.8.8".to_string(), "1.1.1.1".to_string()]
}

fn default_dns_timeout() -> u64 {
    10
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            user_agent: default_user_agent(),
            rate_limit_per_second: default_rate_limit(),
            timeout_seconds: default_timeout(),
        }
    }
}

impl Default for DnsConfig {
    fn default() -> Self {
        Self {
            servers: default_dns_servers(),
            timeout_seconds: default_dns_timeout(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database_path: default_database_path(),
            hlidac_api_token: None,
            http: HttpConfig::default(),
            dns: DnsConfig::default(),
        }
    }
}

fn project_dirs() -> ProjectDirs {
    ProjectDirs::from("cz", "czechpolitinet", "czechpolitinet")
        .expect("Could not determine project directories")
}

pub fn config_dir() -> PathBuf {
    project_dirs().config_dir().to_path_buf()
}

pub fn data_dir() -> PathBuf {
    project_dirs().data_dir().to_path_buf()
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = config_path();

        if path.exists() {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config: {}", path.display()))?;
            let config: Config = toml::from_str(&content)
                .with_context(|| format!("Failed to parse config: {}", path.display()))?;
            info!("Loaded config from {}", path.display());
            Ok(config)
        } else {
            info!("No config file found at {}, using defaults", path.display());
            Ok(Config::default())
        }
    }

    pub fn save_default_if_missing(&self) -> Result<()> {
        let path = config_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let content = toml::to_string_pretty(self)?;
            std::fs::write(&path, content)?;
            info!("Created default config at {}", path.display());
        }
        Ok(())
    }
}
