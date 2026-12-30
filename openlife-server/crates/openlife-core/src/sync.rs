use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_RECORDS_PER_BATCH: usize = 500;
pub const MAX_PAYLOAD_SIZE_BYTES: usize = 5 * 1024 * 1024;
/// Voice and command artifacts on disk; uploads stream to `DATA_DIR/models`.
pub const MAX_MODEL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MAX_PULL_RECORDS: i64 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncEventType {
    Created,
    Updated,
    Archived,
    Deleted,
}

impl SyncEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Archived => "archived",
            Self::Deleted => "deleted",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MutationStatus {
    Accepted,
    /// Someone else changed or deleted the entity after `base_version`.
    Conflicted,
    /// The record itself is invalid; the rest of the batch still applies. See `PushResult::error`.
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushRecord {
    pub entity_type: String,
    pub client_id: String,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub is_archived: bool,
    pub payload: Value,
    #[serde(default = "default_version")]
    pub version: i64,
    #[serde(default)]
    pub base_version: i64,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub mutation_id: String,
}

fn default_version() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushRequest {
    pub records: Vec<PushRecord>,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub mutation_id: String,
    /// The client's pull cursor before this push. With it `PushResponse::sync_version` never skips
    /// changes of other devices that the client has not pulled yet.
    #[serde(default)]
    pub since_version: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushResult {
    pub client_id: String,
    pub status: MutationStatus,
    pub server_version: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushResponse {
    /// Same order as the pushed records.
    pub results: Vec<PushResult>,
    /// Safe pull cursor: every change after it that the client may not have seen comes with the next pull.
    pub sync_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullResponse {
    pub records: Vec<PushRecord>,
    pub sync_version: i64,
    pub server_timestamp: DateTime<Utc>,
    #[serde(default)]
    pub full_resync_required: bool,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_cursor: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Conflict {
    pub client_id: String,
    pub server_version: i64,
}
