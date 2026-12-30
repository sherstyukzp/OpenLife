use anyhow::{bail, Result};
use openlife_core::DEFAULT_BIND;
use std::path::{Path, PathBuf};

/// Same ballpark as tacticmap-server access TTL (30 days).
pub const DEFAULT_ACCESS_TOKEN_SECS: u64 = 60 * 60 * 24 * 30;
/// Same ballpark as tacticmap-server refresh TTL (90 days). Refresh is rotated on use.
pub const DEFAULT_REFRESH_TOKEN_SECS: u64 = 60 * 60 * 24 * 90;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: String,
    pub data_dir: PathBuf,
    pub secret_key: String,
    pub mdns: bool,
    pub access_token_secs: u64,
    pub refresh_token_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let secret_key = std::env::var("SECRET_KEY").unwrap_or_default();
        if secret_key.len() < 32 {
            bail!("SECRET_KEY must be at least 32 characters (openssl rand -hex 32)");
        }
        if secret_key.contains("change-me") || secret_key == "secret" {
            bail!("SECRET_KEY rejects default/insecure values");
        }
        let data_dir = PathBuf::from(std::env::var("DATA_DIR").unwrap_or_else(|_| "./data".into()));
        let mdns = std::env::var("MDNS")
            .map(|v| v != "0" && v.to_lowercase() != "false")
            .unwrap_or(true);
        Ok(Self {
            bind_addr: std::env::var("BIND_ADDR").unwrap_or_else(|_| DEFAULT_BIND.into()),
            data_dir,
            secret_key,
            mdns,
            access_token_secs: env_secs("ACCESS_TOKEN_SECS", DEFAULT_ACCESS_TOKEN_SECS),
            refresh_token_secs: env_secs("REFRESH_TOKEN_SECS", DEFAULT_REFRESH_TOKEN_SECS),
        })
    }

    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join("openlife.sqlite3")
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }

    pub fn models_dir(&self) -> PathBuf {
        self.data_dir.join("models")
    }

    pub fn port(&self) -> u16 {
        self.bind_addr
            .rsplit(':')
            .next()
            .and_then(|p| p.parse().ok())
            .unwrap_or(openlife_core::DEFAULT_PORT)
    }
}

impl Config {
    pub fn for_test(dir: &Path, secret: &str) -> Self {
        Self {
            bind_addr: "127.0.0.1:0".into(),
            data_dir: dir.to_path_buf(),
            secret_key: secret.into(),
            mdns: false,
            access_token_secs: DEFAULT_ACCESS_TOKEN_SECS,
            refresh_token_secs: DEFAULT_REFRESH_TOKEN_SECS,
        }
    }
}

fn env_secs(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(default)
}
