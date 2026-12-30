use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Tells a missing field (`None`) from an explicit `null` (`Some(None)`).
fn nullable<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MetaResponse {
    pub name: String,
    pub version: String,
    pub lan: bool,
    pub pairing: bool,
    pub setup_required: bool,
    /// Compatibility field: true once any user exists (there is no admin role).
    pub has_admin: bool,
    /// Streamable MCP endpoint on this host (for iOS MCP settings).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_url: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
    /// Ignored. Kept so older clients can still POST this field.
    #[serde(default)]
    pub invite_code: Option<String>,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub platform: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserListItem {
    pub id: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    /// Seconds until the access token expires.
    pub expires_in: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AISidecarStatus {
    pub kind: Option<String>,
    pub reachable: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AIConfigResponse {
    /// Always false: OpenLife does not run an LLM.
    pub enabled: bool,
    /// Inference happens on the client (on-device or a vendor key).
    pub inference: String,
    /// GET/PUT `/v1/ai/key` stores an optional provider key.
    pub stores_key: bool,
    pub sidecar: Option<AISidecarStatus>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LlmKeyRequest {
    pub kind: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub api_key: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LlmKeyResponse {
    pub has_key: bool,
    pub kind: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PairStartResponse {
    pub code: String,
    pub expires_in: i64,
    pub qr_payload: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PairCompleteRequest {
    pub code: String,
    pub device_id: String,
    pub device_name: Option<String>,
    pub platform: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ApiKeyCreate {
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiKeyCreated {
    pub id: String,
    pub name: String,
    pub prefix: String,
    pub key: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiKeyListItem {
    pub id: String,
    pub name: String,
    pub prefix: String,
    pub created_at: String,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProjectCreate {
    pub client_id: Option<String>,
    pub name: String,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
}

/// A missing field keeps its value; `null` clears it.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ProjectPatch {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub icon_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub color_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub notes: Option<Option<String>>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectResponse {
    pub id: String,
    pub name: String,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub is_favorite: bool,
    pub sort_order: i64,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GoalCreate {
    pub client_id: Option<String>,
    pub name: String,
    pub notes: Option<String>,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub target_date: Option<String>,
    pub progress_type: Option<String>,
    pub progress_start_value: Option<f64>,
    pub progress_target_value: Option<f64>,
    pub progress_current_value: Option<f64>,
    pub progress_label: Option<String>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
    pub project_client_id: Option<String>,
}

/// A missing field keeps its value; `null` clears it.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct GoalPatch {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub notes: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub icon_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub color_name: Option<Option<String>>,
    pub status: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub target_date: Option<Option<String>>,
    pub progress_type: Option<String>,
    pub progress_start_value: Option<f64>,
    pub progress_target_value: Option<f64>,
    pub progress_current_value: Option<f64>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub progress_label: Option<Option<String>>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
    pub is_archived: Option<bool>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub project_client_id: Option<Option<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoalResponse {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub status: String,
    pub start_date: Option<String>,
    pub target_date: Option<String>,
    pub progress_type: String,
    pub progress_start_value: f64,
    pub progress_target_value: f64,
    pub progress_current_value: f64,
    pub progress_label: Option<String>,
    pub is_favorite: bool,
    pub sort_order: i64,
    pub is_archived: bool,
    pub project_client_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GoalProgressCreate {
    pub client_id: Option<String>,
    pub goal_client_id: Option<String>,
    pub value: f64,
    pub note: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoalProgressResponse {
    pub id: String,
    pub goal_client_id: String,
    pub value: f64,
    pub note: Option<String>,
    pub date: String,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct HabitCreate {
    pub client_id: Option<String>,
    pub name: String,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub frequency_type: Option<String>,
    pub frequency_days: Option<String>,
    pub frequency_month_days: Option<String>,
    pub frequency_interval: Option<i64>,
    pub goal_enabled: Option<bool>,
    pub goal_count: Option<f64>,
    pub goal_unit: Option<String>,
    pub end_condition: Option<String>,
    pub end_date: Option<String>,
    pub end_streak: Option<i64>,
    pub end_total_completions: Option<i64>,
    pub end_total_sum: Option<f64>,
    pub start_date: Option<String>,
    pub reminder_time: Option<String>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct HabitPatch {
    pub name: Option<String>,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub frequency_type: Option<String>,
    pub frequency_days: Option<String>,
    pub frequency_month_days: Option<String>,
    pub frequency_interval: Option<i64>,
    pub goal_enabled: Option<bool>,
    pub goal_count: Option<f64>,
    pub goal_unit: Option<String>,
    pub end_condition: Option<String>,
    pub end_date: Option<String>,
    pub end_streak: Option<i64>,
    pub end_total_completions: Option<i64>,
    pub end_total_sum: Option<f64>,
    pub start_date: Option<String>,
    pub reminder_time: Option<String>,
    pub is_favorite: Option<bool>,
    pub sort_order: Option<i64>,
    pub is_archived: Option<bool>,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HabitResponse {
    pub id: String,
    pub name: String,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub frequency_type: String,
    pub frequency_days: Option<String>,
    pub frequency_month_days: Option<String>,
    pub frequency_interval: i64,
    pub goal_enabled: bool,
    pub goal_count: f64,
    pub goal_unit: String,
    pub end_condition: String,
    pub end_date: Option<String>,
    pub end_streak: Option<i64>,
    pub end_total_completions: Option<i64>,
    pub end_total_sum: Option<f64>,
    pub start_date: Option<String>,
    pub reminder_time: Option<String>,
    pub is_favorite: bool,
    pub sort_order: i64,
    pub is_archived: bool,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct HabitLogCreate {
    pub client_id: Option<String>,
    pub habit_client_id: Option<String>,
    pub date: Option<String>,
    pub is_completed: Option<bool>,
    pub entry_status: Option<String>,
    pub value: Option<f64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HabitEntryResponse {
    pub id: String,
    pub habit_client_id: String,
    pub date: String,
    pub is_completed: bool,
    pub entry_status: String,
    pub value: Option<f64>,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TaskCreate {
    pub client_id: Option<String>,
    pub title: String,
    pub notes: Option<String>,
    pub priority: Option<i64>,
    pub due_date: Option<String>,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub completed_at: Option<String>,
    pub is_inbox: Option<bool>,
    pub sort_order: Option<i64>,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

/// A missing field keeps its value; `null` clears it.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct TaskPatch {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub notes: Option<Option<String>>,
    pub priority: Option<i64>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub scheduled_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub start_time: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub end_time: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub completed_at: Option<Option<String>>,
    pub is_inbox: Option<bool>,
    pub sort_order: Option<i64>,
    pub is_archived: Option<bool>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub project_client_id: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    #[schema(value_type = Option<String>)]
    pub goal_client_id: Option<Option<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TaskResponse {
    pub id: String,
    pub title: String,
    pub notes: Option<String>,
    pub priority: i64,
    pub due_date: Option<String>,
    pub scheduled_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub completed_at: Option<String>,
    pub is_inbox: bool,
    pub sort_order: i64,
    pub is_archived: bool,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChannelMessageCreate {
    pub client_id: Option<String>,
    pub channel_client_id: String,
    pub body: String,
    /// `user` or `assistant`. Missing means user.
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChannelMessagePatch {
    pub body: Option<String>,
    pub channel_client_id: Option<String>,
    pub role: Option<String>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChannelMessageResponse {
    pub id: String,
    pub body: String,
    pub role: String,
    pub channel_client_id: String,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema, Default)]
pub struct FolderSyncPayload {
    pub name: Option<String>,
    pub sort_order: Option<i64>,
    pub is_expanded: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FolderResponse {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub is_expanded: bool,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema, Default)]
pub struct ChannelSyncPayload {
    pub name: Option<String>,
    pub summary: Option<String>,
    pub tint: Option<String>,
    pub symbol: Option<String>,
    pub folder_client_id: Option<String>,
    pub is_inbox: Option<bool>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChannelResponse {
    pub id: String,
    pub name: String,
    pub summary: Option<String>,
    pub tint: String,
    pub symbol: String,
    pub folder_client_id: Option<String>,
    pub is_inbox: bool,
    pub sort_order: i64,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NoteCreate {
    pub client_id: Option<String>,
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NotePatch {
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    pub is_archived: Option<bool>,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NoteResponse {
    pub id: String,
    pub title: String,
    pub content: Option<String>,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub is_archived: bool,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BookCreate {
    pub client_id: Option<String>,
    pub name: String,
    pub is_default: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BookPatch {
    pub name: Option<String>,
    pub is_default: Option<bool>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BookResponse {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountCreate {
    pub client_id: Option<String>,
    pub budget_book_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub currency: Option<String>,
    pub initial_balance: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountPatch {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub account_type: Option<String>,
    pub currency: Option<String>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AccountResponse {
    pub id: String,
    pub budget_book_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub currency: String,
    pub initial_balance: i64,
    pub current_balance: i64,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryCreate {
    pub client_id: Option<String>,
    pub budget_book_id: String,
    pub name: String,
    pub kind: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryPatch {
    pub name: Option<String>,
    pub kind: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryResponse {
    pub id: String,
    pub budget_book_id: String,
    pub name: String,
    pub kind: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TxnCreate {
    pub client_id: Option<String>,
    pub budget_book_id: String,
    pub account_id: String,
    pub category_id: Option<String>,
    #[serde(rename = "type")]
    pub txn_type: String,
    pub amount_minor: i64,
    pub currency: Option<String>,
    pub note: Option<String>,
    pub transaction_date: Option<String>,
    pub transfer_account_id: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TxnPatch {
    pub note: Option<String>,
    pub transaction_date: Option<String>,
    pub category_id: Option<String>,
    pub amount_minor: Option<i64>,
    #[serde(rename = "type")]
    pub txn_type: Option<String>,
    pub account_id: Option<String>,
    pub transfer_account_id: Option<String>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TxnResponse {
    pub id: String,
    pub budget_book_id: String,
    pub account_id: String,
    pub category_id: Option<String>,
    #[serde(rename = "type")]
    pub txn_type: String,
    pub amount_minor: i64,
    pub currency: String,
    pub note: Option<String>,
    pub transaction_date: String,
    pub transfer_account_id: Option<String>,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BudgetCreate {
    pub client_id: Option<String>,
    pub budget_book_id: String,
    pub category_id: String,
    pub name: String,
    pub amount_limit: i64,
    pub period_type: String,
    pub start_date: String,
    pub end_date: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BudgetPatch {
    pub name: Option<String>,
    pub amount_limit: Option<i64>,
    pub period_type: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetResponse {
    pub id: String,
    pub budget_book_id: String,
    pub category_id: String,
    pub name: String,
    pub amount_limit: i64,
    pub period_type: String,
    pub start_date: String,
    pub end_date: Option<String>,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BookSummary {
    pub book: BookResponse,
    pub accounts: Vec<AccountResponse>,
    pub income_minor: i64,
    pub expense_minor: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BackupResponse {
    pub path: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserMeResponse {
    pub id: String,
    pub email: String,
    pub display_name: Option<String>,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserMePatch {
    pub display_name: Option<String>,
}

fn set<T>(value: Option<T>) -> Option<Option<T>> {
    value.map(Some)
}

impl From<ProjectCreate> for ProjectPatch {
    fn from(b: ProjectCreate) -> Self {
        Self {
            name: Some(b.name),
            icon_name: set(b.icon_name),
            color_name: set(b.color_name),
            notes: set(b.notes),
            is_favorite: b.is_favorite,
            sort_order: b.sort_order,
            is_archived: None,
        }
    }
}

impl From<GoalCreate> for GoalPatch {
    fn from(b: GoalCreate) -> Self {
        Self {
            name: Some(b.name),
            notes: set(b.notes),
            icon_name: set(b.icon_name),
            color_name: set(b.color_name),
            status: b.status,
            start_date: set(b.start_date),
            target_date: set(b.target_date),
            progress_type: b.progress_type,
            progress_start_value: b.progress_start_value,
            progress_target_value: b.progress_target_value,
            progress_current_value: b.progress_current_value,
            progress_label: set(b.progress_label),
            is_favorite: b.is_favorite,
            sort_order: b.sort_order,
            is_archived: None,
            project_client_id: set(b.project_client_id),
        }
    }
}

impl From<TaskCreate> for TaskPatch {
    fn from(b: TaskCreate) -> Self {
        Self {
            title: Some(b.title),
            notes: set(b.notes),
            priority: b.priority,
            due_date: set(b.due_date),
            scheduled_date: set(b.scheduled_date),
            start_time: set(b.start_time),
            end_time: set(b.end_time),
            completed_at: set(b.completed_at),
            is_inbox: b.is_inbox,
            sort_order: b.sort_order,
            is_archived: None,
            project_client_id: set(b.project_client_id),
            goal_client_id: set(b.goal_client_id),
        }
    }
}
