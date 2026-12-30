use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: String,
    pub email: String,
    pub hashed_password: String,
    pub display_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub role: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct SettingsRow {
    pub user_id: String,
    pub time_format: String,
    pub week_start: i64,
    pub weekend_days: String,
    pub timezone: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProjectRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub name: String,
    pub icon_name: Option<String>,
    pub color_name: Option<String>,
    pub notes: Option<String>,
    pub is_favorite: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct GoalRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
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
    pub project_client_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct GoalProgressRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub goal_client_id: String,
    pub date: String,
    pub value: f64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct HabitRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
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
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct HabitEntryRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub habit_client_id: String,
    pub date: String,
    pub day: String,
    pub is_completed: bool,
    pub entry_status: String,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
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
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct NoteRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub title: String,
    pub content: Option<String>,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub project_client_id: Option<String>,
    pub goal_client_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct BookRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct AccountRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub budget_book_id: String,
    pub name: String,
    #[sqlx(rename = "type")]
    pub account_type: String,
    pub currency: String,
    pub initial_balance: i64,
    pub current_balance: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct CategoryRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub budget_book_id: String,
    pub name: String,
    pub kind: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TxnRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub budget_book_id: String,
    pub account_id: String,
    pub category_id: Option<String>,
    #[sqlx(rename = "type")]
    pub txn_type: String,
    pub amount_minor: i64,
    pub currency: String,
    pub note: Option<String>,
    pub transaction_date: String,
    pub transfer_account_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct BudgetRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub budget_book_id: String,
    pub category_id: String,
    pub name: String,
    pub amount_limit: i64,
    pub period_type: String,
    pub start_date: String,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct WorkspaceFolderRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub name: String,
    pub sort_order: i64,
    pub is_expanded: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct WorkspaceChannelRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub name: String,
    pub summary: Option<String>,
    pub tint: String,
    pub symbol: String,
    pub folder_client_id: Option<String>,
    pub is_inbox: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct ChannelMessageRow {
    pub id: String,
    pub client_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_archived: bool,
    pub archived_at: Option<String>,
    pub version: i64,
    pub updated_by_device_id: Option<String>,
    pub channel_client_id: String,
    pub role: String,
    pub body: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct SyncEventRow {
    pub id: i64,
    pub user_id: String,
    pub device_id: String,
    pub entity_type: String,
    pub entity_client_id: String,
    pub event_type: String,
    pub entity_version: i64,
    pub payload: Option<String>,
    pub mutation_id: String,
    pub occurred_at: String,
}
