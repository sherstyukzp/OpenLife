use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Labels {
    pub intents: Vec<String>,
    pub tags: Vec<String>,
    #[serde(default)]
    pub terms: Vec<String>,
}

impl Labels {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        serde_json::from_str(&raw).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn tag_count(&self) -> usize {
        self.tags.len()
    }
}