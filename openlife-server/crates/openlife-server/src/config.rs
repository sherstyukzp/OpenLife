use anyhow::{bail, Result};
use openlife_core::DEFAULT_BIND;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: String,
    pub data_dir: PathBuf,
    pub secret_key: String,
    pub mdns: bool,
    pub bootstrap_email: Option<String>,
    pub bootstrap_password: Option<String>,
    pub bootstrap_name: Option<String>,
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
            bootstrap_email: std::env::var("BOOTSTRAP_EMAIL").ok(),
            bootstrap_password: std::env::var("BOOTSTRAP_PASSWORD").ok(),
            bootstrap_name: std::env::var("BOOTSTRAP_NAME").ok(),
        })
    }

    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join("openlife.sqlite3")
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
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
            bootstrap_email: None,
            bootstrap_password: None,
            bootstrap_name: None,
        }
    }
}
