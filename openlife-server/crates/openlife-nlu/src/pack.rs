use crate::labels::Labels;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const MODEL_FILE: &str = "nlu.int8.onnx";
pub const LABELS_FILE: &str = "labels.json";
pub const LINEAGE_FILE: &str = "lineage.json";
pub const RELEASE_FILE: &str = "release.json";

#[derive(Debug, Error)]
pub enum PackError {
    #[error("no command pack installed")]
    Missing,
    #[error("unsupported format {0}")]
    UnsupportedFormat(i32),
    #[error("missing file {0}")]
    MissingFile(String),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct CommandPack {
    pub version: String,
    pub format: i32,
    pub dir: PathBuf,
    pub labels: Labels,
}

#[derive(Debug, Deserialize)]
struct Lineage {
    format: Option<i64>,
    app: Option<String>,
}

fn lineage_app_ok(dir: &Path) -> bool {
    let lineage = dir.join(LINEAGE_FILE);
    if !lineage.is_file() {
        return true;
    }
    let Ok(text) = std::fs::read_to_string(&lineage) else {
        return true;
    };
    let Ok(parsed) = serde_json::from_str::<Lineage>(&text) else {
        return true;
    };
    parsed
        .app
        .as_deref()
        .map(|app| app == "openlife")
        .unwrap_or(true)
}

#[derive(Debug, Deserialize)]
struct ReleaseRecord {
    kind: String,
    version: String,
}

/// Scan `root` (Android `filesDir/models`, iOS `Application Support/OpenLife/Models`).
pub fn find_latest_command_pack(root: &Path) -> Result<CommandPack, PackError> {
    let command_root = root.join("command");
    if !command_root.is_dir() {
        return Err(PackError::Missing);
    }
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(&command_root)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir() && lineage_app_ok(p))
        .collect();
    candidates.sort();
    let version_dir = candidates.last().ok_or(PackError::Missing)?;
    load_pack_dir(version_dir)
}

pub fn load_pack_dir(version_dir: &Path) -> Result<CommandPack, PackError> {
    let onnx = version_dir.join(MODEL_FILE);
    let labels_path = version_dir.join(LABELS_FILE);
    if !onnx.is_file() {
        return Err(PackError::MissingFile(MODEL_FILE.into()));
    }
    if !labels_path.is_file() {
        return Err(PackError::MissingFile(LABELS_FILE.into()));
    }
    let format = read_format(version_dir)?;
    if format != 7 {
        return Err(PackError::UnsupportedFormat(format));
    }
    let version = version_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();
    let labels = Labels::load(&labels_path)?;
    Ok(CommandPack {
        version,
        format,
        dir: version_dir.to_path_buf(),
        labels,
    })
}

fn read_format(dir: &Path) -> Result<i32, PackError> {
    let lineage = dir.join(LINEAGE_FILE);
    if lineage.is_file() {
        let parsed: Lineage = serde_json::from_str(&std::fs::read_to_string(&lineage)?)?;
        if let Some(f) = parsed.format {
            return Ok(f as i32);
        }
    }
    Ok(7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_pack_in_fixture_tree() {
        let tmp = std::env::temp_dir().join(format!("openlife-nlu-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let ver = tmp.join("command").join("light_test");
        fs::create_dir_all(&ver).unwrap();
        fs::write(ver.join(MODEL_FILE), b"onnx-stub").unwrap();
        fs::write(
            ver.join(LABELS_FILE),
            r#"{"intents":["goal_create"],"tags":["O","B-NAME"],"terms":[]}"#,
        )
        .unwrap();
        fs::write(
            ver.join(LINEAGE_FILE),
            r#"{"format":7,"app":"openlife"}"#,
        )
        .unwrap();
        let pack = find_latest_command_pack(&tmp).unwrap();
        assert_eq!(pack.format, 7);
        assert_eq!(pack.version, "light_test");
        let _ = fs::remove_dir_all(&tmp);
    }
}