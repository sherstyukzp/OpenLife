//! Domain types for OpenLife. No HTTP, no SQLite.

pub mod error;
pub mod ids;
pub mod money;
pub mod sync;
pub mod tools;

pub use error::{ErrorBody, ErrorCode, ErrorPayload};
pub use ids::{ClientId, DeviceId, UserId};
pub use money::{Currency, MinorUnits};
pub use sync::{
    Conflict, MutationStatus, PullResponse, PushRecord, PushRequest, PushResponse, PushResult,
    SyncEventType, MAX_PAYLOAD_SIZE_BYTES, MAX_PULL_RECORDS, MAX_RECORDS_PER_BATCH,
};
pub use tools::{all_tools, tool_names, ToolSpec};

/// Release version: `YYYY.MM.DD.HHMM` (OpenLife convention).
pub const VERSION: &str = "2026.12.28.2320";

pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_MEMBER: &str = "member";

pub const SERVICE_NAME: &str = "openlife";
pub const MDNS_TYPE: &str = "_openlife._tcp.local.";
pub const DEFAULT_BIND: &str = "0.0.0.0:8787";
pub const DEFAULT_PORT: u16 = 8787;
