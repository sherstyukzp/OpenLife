use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Credentials {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub api_key: Option<String>,
}

pub fn path() -> PathBuf {
    if let Ok(p) = std::env::var("OPENLIFE_CONFIG") {
        return PathBuf::from(p);
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("openlife")
        .join("credentials.json")
}

pub fn load() -> Credentials {
    let p = path();
    let Ok(bytes) = fs::read(&p) else {
        return Credentials::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

pub fn save(creds: &Credentials) -> Result<()> {
    let p = path();
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let json = serde_json::to_vec_pretty(creds)?;
    fs::write(&p, json).with_context(|| format!("write {}", p.display()))?;
    Ok(())
}

pub fn resolve_url(cli_url: Option<&str>, creds: &Credentials) -> String {
    cli_url
        .map(str::to_owned)
        .or_else(|| std::env::var("OPENLIFE_URL").ok())
        .or_else(|| creds.url.clone())
        .unwrap_or_else(|| "http://127.0.0.1:8787".into())
}

pub fn resolve_token(creds: &Credentials) -> Option<String> {
    std::env::var("OPENLIFE_TOKEN")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| creds.access_token.clone())
}

pub fn resolve_api_key(creds: &Credentials) -> Option<String> {
    std::env::var("OPENLIFE_API_KEY")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| creds.api_key.clone())
}
