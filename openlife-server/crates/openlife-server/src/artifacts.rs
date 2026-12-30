//! On-disk voice and command/NLU artifacts. The server stores and serves files;
//! it does not train or run them.

use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::state::AppState;
use crate::util::now;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, ETAG};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use http_body_util::BodyExt;
use openlife_core::MAX_MODEL_BYTES;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::{Path as FsPath, PathBuf};
use tokio::io::AsyncWriteExt;

const CATALOG_FILE: &str = "catalog.json";
const LINEAGE_FILE: &str = "lineage.json";
const OPENLIFE_APP: &str = "openlife";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/models", get(list_models))
        .route("/models/{kind}/{version}", delete(delete_model_version))
        .route(
            "/models/{kind}/{version}/{filename}",
            get(download_model)
                .put(upload_model)
                .delete(delete_model_file),
        )
        .layer(DefaultBodyLimit::max(MAX_MODEL_BYTES as usize))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCatalog {
    pub models: Vec<ModelRelease>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRelease {
    pub kind: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_memory_mb: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    pub updated_at: String,
    pub files: Vec<ModelFile>,
    #[serde(default)]
    pub latest: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelFile {
    pub name: String,
    pub bytes: i64,
    pub sha256: String,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModelKind {
    Command,
    Voice,
}

impl ModelKind {
    fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "command" | "commands" => Ok(Self::Command),
            "voice" => Ok(Self::Voice),
            _ => Err(AppError::Validation(
                "kind має бути command або voice".into(),
            )),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Voice => "voice",
        }
    }
}

async fn list_models(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<ModelCatalog>, AppError> {
    let _guard = state.artifacts.lock().await;
    let root = state.config.models_dir();
    let mut catalog = load_catalog(&root).await?;
    filter_client_command_releases(&root, &mut catalog).await?;
    mark_latest(&mut catalog);
    Ok(Json(catalog))
}

async fn download_model(
    State(state): State<AppState>,
    _user: AuthUser,
    Path((kind, version, filename)): Path<(String, String, String)>,
) -> Result<Response, AppError> {
    let kind = ModelKind::parse(&kind)?;
    validate_segment(&version)?;
    validate_segment(&filename)?;
    let path = file_path(&state.config.models_dir(), kind, &version, &filename);
    if !path.is_file() {
        return Err(AppError::NotFound("модель не знайдено".into()));
    }
    let data = tokio::fs::read(&path)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let sha = hex::encode(Sha256::digest(&data));
    let mut headers = HeaderMap::new();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(CONTENT_DISPOSITION, value);
    }
    if let Ok(value) = HeaderValue::from_str(&format!("\"{sha}\"")) {
        headers.insert(ETAG, value);
    }
    if let Ok(value) = HeaderValue::from_str(&sha) {
        headers.insert(HeaderName::from_static("x-openlife-sha256"), value);
    }
    Ok((headers, data).into_response())
}

async fn upload_model(
    State(state): State<AppState>,
    _user: AuthUser,
    Path((kind, version, filename)): Path<(String, String, String)>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<ModelRelease>, AppError> {
    let kind = ModelKind::parse(&kind)?;
    validate_segment(&version)?;
    validate_segment(&filename)?;
    let format = parse_i32_header(&headers, "x-openlife-format")?;
    let level = parse_i32_header(&headers, "x-openlife-level")?;
    let role = header_str(&headers, "x-openlife-role");
    if let Some(role) = role.as_deref() {
        if role != "recognition" && role != "synthesis" {
            return Err(AppError::Validation(
                "role має бути recognition або synthesis".into(),
            ));
        }
    }

    let root = state.config.models_dir();
    let dest_dir = root.join(kind.as_str()).join(&version);
    tokio::fs::create_dir_all(&dest_dir)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let dest = dest_dir.join(&filename);
    let tmp = dest_dir.join(format!(".{filename}.part"));

    let _guard = state.artifacts.lock().await;
    let (bytes, sha256) = write_body_hashed(body, &tmp).await?;
    if bytes == 0 {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(AppError::Validation("порожній файл".into()));
    }
    tokio::fs::rename(&tmp, &dest)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut catalog = load_catalog(&root).await?;
    upsert_file(
        &mut catalog,
        kind,
        &version,
        ModelFile {
            name: filename.clone(),
            bytes: bytes as i64,
            sha256,
            path: download_path(kind, &version, &filename),
        },
        format,
        level,
        role,
    );
    save_catalog(&root, &catalog).await?;
    mark_latest(&mut catalog);
    let release = catalog
        .models
        .into_iter()
        .find(|m| m.kind == kind.as_str() && m.version == version)
        .ok_or_else(|| AppError::Internal("каталог не оновився".into()))?;
    Ok(Json(release))
}

async fn delete_model_file(
    State(state): State<AppState>,
    _user: AuthUser,
    Path((kind, version, filename)): Path<(String, String, String)>,
) -> Result<StatusCode, AppError> {
    let kind = ModelKind::parse(&kind)?;
    validate_segment(&version)?;
    validate_segment(&filename)?;
    let root = state.config.models_dir();
    let path = file_path(&root, kind, &version, &filename);
    let _guard = state.artifacts.lock().await;
    if !path.is_file() {
        return Err(AppError::NotFound("модель не знайдено".into()));
    }
    tokio::fs::remove_file(&path)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    maybe_remove_empty_version_dir(&root.join(kind.as_str()).join(&version)).await?;
    persist_catalog_from_disk(&root).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_model_version(
    State(state): State<AppState>,
    _user: AuthUser,
    Path((kind, version)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let kind = ModelKind::parse(&kind)?;
    validate_segment(&version)?;
    let root = state.config.models_dir();
    let dest_dir = root.join(kind.as_str()).join(&version);
    let _guard = state.artifacts.lock().await;
    let mut catalog = load_catalog(&root).await?;
    let in_catalog = catalog
        .models
        .iter()
        .any(|m| m.kind == kind.as_str() && m.version == version);
    let on_disk = dest_dir.is_dir();
    if !in_catalog && !on_disk {
        return Err(AppError::NotFound("модель не знайдено".into()));
    }
    if on_disk {
        tokio::fs::remove_dir_all(&dest_dir)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    catalog
        .models
        .retain(|m| !(m.kind == kind.as_str() && m.version == version));
    save_catalog(&root, &catalog).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn persist_catalog_from_disk(root: &FsPath) -> Result<(), AppError> {
    let catalog = load_catalog(root).await?;
    save_catalog(root, &catalog).await
}

async fn maybe_remove_empty_version_dir(dir: &FsPath) -> Result<(), AppError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries = tokio::fs::read_dir(dir)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || validate_segment(&name).is_err() {
            continue;
        }
        let meta = entry
            .metadata()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        if meta.is_file() {
            return Ok(());
        }
    }
    tokio::fs::remove_dir_all(dir)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

async fn write_body_hashed(mut body: Body, dest: &FsPath) -> Result<(u64, String), AppError> {
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    loop {
        match body.frame().await {
            None => break,
            Some(Err(_)) => {
                drop(file);
                let _ = tokio::fs::remove_file(dest).await;
                return Err(AppError::Validation("не вдалося прочитати файл".into()));
            }
            Some(Ok(frame)) => {
                let Ok(chunk) = frame.into_data() else {
                    continue;
                };
                written += chunk.len() as u64;
                if written > MAX_MODEL_BYTES {
                    drop(file);
                    let _ = tokio::fs::remove_file(dest).await;
                    return Err(AppError::Validation("файл завеликий".into()));
                }
                hasher.update(&chunk);
                if let Err(err) = file.write_all(&chunk).await {
                    drop(file);
                    let _ = tokio::fs::remove_file(dest).await;
                    return Err(AppError::Internal(err.to_string()));
                }
            }
        }
    }
    file.flush()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok((written, hex::encode(hasher.finalize())))
}

async fn load_catalog(root: &FsPath) -> Result<ModelCatalog, AppError> {
    tokio::fs::create_dir_all(root)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let path = root.join(CATALOG_FILE);
    let mut catalog = if path.is_file() {
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        serde_json::from_slice(&bytes).unwrap_or(ModelCatalog { models: vec![] })
    } else {
        ModelCatalog { models: vec![] }
    };
    merge_disk_files(root, &mut catalog).await?;
    Ok(catalog)
}

async fn save_catalog(root: &FsPath, catalog: &ModelCatalog) -> Result<(), AppError> {
    let stored = ModelCatalog {
        models: catalog
            .models
            .iter()
            .cloned()
            .map(|mut release| {
                release.latest = false;
                release
            })
            .collect(),
    };
    let bytes =
        serde_json::to_vec_pretty(&stored).map_err(|e| AppError::Internal(e.to_string()))?;
    tokio::fs::write(root.join(CATALOG_FILE), bytes)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

async fn merge_disk_files(root: &FsPath, catalog: &mut ModelCatalog) -> Result<(), AppError> {
    for kind in [ModelKind::Command, ModelKind::Voice] {
        let kind_dir = root.join(kind.as_str());
        let Ok(mut versions) = tokio::fs::read_dir(&kind_dir).await else {
            continue;
        };
        while let Some(entry) = versions
            .next_entry()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
        {
            let version = entry.file_name().to_string_lossy().into_owned();
            if validate_segment(&version).is_err() {
                continue;
            }
            let meta = entry
                .metadata()
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?;
            if !meta.is_dir() {
                continue;
            }
            let mut files = Vec::new();
            let mut dir = tokio::fs::read_dir(entry.path())
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?;
            while let Some(file) = dir
                .next_entry()
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?
            {
                let name = file.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') || validate_segment(&name).is_err() {
                    continue;
                }
                let meta = file
                    .metadata()
                    .await
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                if !meta.is_file() {
                    continue;
                }
                let existing = catalog
                    .models
                    .iter()
                    .find(|m| m.kind == kind.as_str() && m.version == version)
                    .and_then(|m| m.files.iter().find(|f| f.name == name));
                let (bytes, sha256) = if let Some(known) = existing {
                    if known.bytes == meta.len() as i64 {
                        (known.bytes, known.sha256.clone())
                    } else {
                        hash_file(&file.path()).await?
                    }
                } else {
                    hash_file(&file.path()).await?
                };
                files.push(ModelFile {
                    name: name.clone(),
                    bytes,
                    sha256,
                    path: download_path(kind, &version, &name),
                });
            }
            if files.is_empty() {
                continue;
            }
            files.sort_by(|a, b| a.name.cmp(&b.name));
            if let Some(release) = catalog
                .models
                .iter_mut()
                .find(|m| m.kind == kind.as_str() && m.version == version)
            {
                release.files = files;
                for file in &mut release.files {
                    file.path = download_path(kind, &version, &file.name);
                }
            } else {
                catalog.models.push(ModelRelease {
                    kind: kind.as_str().into(),
                    version,
                    format: None,
                    level: None,
                    min_memory_mb: None,
                    role: None,
                    updated_at: now(),
                    files,
                    latest: false,
                });
            }
        }
    }
    catalog.models.retain_mut(|release| {
        let dir = root.join(&release.kind).join(&release.version);
        release.files.retain(|file| dir.join(&file.name).is_file());
        !release.files.is_empty()
    });
    catalog
        .models
        .sort_by(|a, b| a.kind.cmp(&b.kind).then(a.version.cmp(&b.version)));
    Ok(())
}

async fn hash_file(path: &FsPath) -> Result<(i64, String), AppError> {
    let data = tokio::fs::read(path)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok((data.len() as i64, hex::encode(Sha256::digest(&data))))
}

fn upsert_file(
    catalog: &mut ModelCatalog,
    kind: ModelKind,
    version: &str,
    file: ModelFile,
    format: Option<i32>,
    level: Option<i32>,
    role: Option<String>,
) {
    if let Some(release) = catalog
        .models
        .iter_mut()
        .find(|m| m.kind == kind.as_str() && m.version == version)
    {
        if let Some(existing) = release.files.iter_mut().find(|f| f.name == file.name) {
            *existing = file;
        } else {
            release.files.push(file);
        }
        release.files.sort_by(|a, b| a.name.cmp(&b.name));
        release.updated_at = now();
        if format.is_some() {
            release.format = format;
        }
        if level.is_some() {
            release.level = level;
        }
        if role.is_some() {
            release.role = role;
        }
    } else {
        catalog.models.push(ModelRelease {
            kind: kind.as_str().into(),
            version: version.into(),
            format,
            level,
            min_memory_mb: None,
            role,
            updated_at: now(),
            files: vec![file],
            latest: false,
        });
    }
}

fn mark_latest(catalog: &mut ModelCatalog) {
    let mut best: HashMap<String, usize> = HashMap::new();
    for (idx, release) in catalog.models.iter().enumerate() {
        let slot = slot_key(release);
        let replace = match best.get(&slot) {
            None => true,
            Some(&prev_idx) => release_is_newer(&catalog.models[prev_idx], release),
        };
        if replace {
            best.insert(slot, idx);
        }
    }
    for release in &mut catalog.models {
        release.latest = false;
    }
    for idx in best.values() {
        catalog.models[*idx].latest = true;
    }
}

/// One latest command release for clients; voice still splits by role.
fn slot_key(release: &ModelRelease) -> String {
    if release.kind == ModelKind::Command.as_str() {
        return ModelKind::Command.as_str().into();
    }
    if let Some(role) = &release.role {
        format!("{}:role:{role}", release.kind)
    } else {
        release.kind.clone()
    }
}

/// Prefer newer OpenLife version ids (`light_…`, `parakeet_…`), then `updated_at`.
fn release_is_newer(current: &ModelRelease, candidate: &ModelRelease) -> bool {
    match version_sort_key(&current.version).cmp(&version_sort_key(&candidate.version)) {
        Ordering::Less => true,
        Ordering::Greater => false,
        Ordering::Equal => current.updated_at < candidate.updated_at,
    }
}

fn version_sort_key(version: &str) -> &str {
    version
}

#[derive(Debug, Deserialize)]
struct LineageMeta {
    app: Option<String>,
}

async fn filter_client_command_releases(
    root: &FsPath,
    catalog: &mut ModelCatalog,
) -> Result<(), AppError> {
    let mut keep = Vec::with_capacity(catalog.models.len());
    for release in catalog.models.drain(..) {
        if release.kind != ModelKind::Command.as_str() {
            keep.push(release);
            continue;
        }
        if command_release_visible(root, &release).await? {
            keep.push(release);
        }
    }
    catalog.models = keep;
    Ok(())
}

async fn command_release_visible(root: &FsPath, release: &ModelRelease) -> Result<bool, AppError> {
    let lineage = root
        .join(ModelKind::Command.as_str())
        .join(&release.version)
        .join(LINEAGE_FILE);
    if !lineage.is_file() {
        return Ok(true);
    }
    let bytes = tokio::fs::read(&lineage)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let parsed: LineageMeta = serde_json::from_slice(&bytes)
        .map_err(|e| AppError::Internal(format!("lineage.json: {e}")))?;
    Ok(parsed
        .app
        .as_deref()
        .map(|app| app == OPENLIFE_APP)
        .unwrap_or(true))
}

fn file_path(root: &FsPath, kind: ModelKind, version: &str, filename: &str) -> PathBuf {
    root.join(kind.as_str()).join(version).join(filename)
}

fn download_path(kind: ModelKind, version: &str, filename: &str) -> String {
    format!("/v1/models/{}/{version}/{filename}", kind.as_str())
}

fn validate_segment(value: &str) -> Result<(), AppError> {
    if value.is_empty()
        || value.len() > 128
        || value.starts_with('.')
        || value.contains("..")
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        return Err(AppError::Validation("невалідне ім'я файлу".into()));
    }
    Ok(())
}

fn parse_i32_header(headers: &HeaderMap, name: &str) -> Result<Option<i32>, AppError> {
    let Some(raw) = headers.get(name).and_then(|v| v.to_str().ok()) else {
        return Ok(None);
    };
    raw.parse()
        .map(Some)
        .map_err(|_| AppError::Validation(format!("невалідний {name}")))
}

fn header_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
