pub mod writer;

use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::SyncEventRow;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use openlife_core::{
    MutationStatus, PullResponse, PushRecord, PushRequest, PushResponse, PushResult,
    MAX_PAYLOAD_SIZE_BYTES, MAX_PULL_RECORDS, MAX_RECORDS_PER_BATCH,
};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sync/push", post(push))
        .route("/sync/pull", get(pull))
}

#[derive(Debug, Deserialize)]
struct PullQuery {
    #[serde(default)]
    since_version: i64,
    cursor: Option<i64>,
}

async fn push(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<PushRequest>,
) -> Result<Json<PushResponse>, AppError> {
    if !body.mutation_id.is_empty() {
        if let Some(cached) = load_idempotency(&state, &user.id, &body.mutation_id).await? {
            return Ok(Json(cached));
        }
    }
    if body.records.len() > MAX_RECORDS_PER_BATCH {
        return Err(AppError::Validation(
            "Занадто багато записів у batch".into(),
        ));
    }
    let mut results = Vec::new();
    let mut latest: i64 = 0;
    for rec in &body.records {
        let payload_size = rec.payload.to_string().len();
        if payload_size > MAX_PAYLOAD_SIZE_BYTES {
            return Err(AppError::Validation("Payload too large".into()));
        }
        let (status, version, cursor) = apply_record(&state, &user, rec, &body.device_id).await?;
        latest = latest.max(cursor);
        results.push(PushResult {
            client_id: rec.client_id.clone(),
            status,
            server_version: version,
        });
    }
    if latest == 0 {
        latest = current_cursor(&state, &user.id).await?;
    }
    let resp = PushResponse {
        results,
        sync_version: latest,
    };
    if !body.mutation_id.is_empty() {
        save_idempotency(&state, &user.id, &body.mutation_id, &resp).await?;
    }
    Ok(Json(resp))
}

async fn apply_record(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    batch_device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    let device = if rec.device_id.is_empty() {
        batch_device
    } else {
        rec.device_id.as_str()
    };
    let existing = load_version(state, user, &rec.entity_type, &rec.client_id).await?;
    if let Some(server_version) = existing {
        if rec.base_version != 0 && rec.base_version != server_version {
            return Ok((MutationStatus::Conflicted, server_version, 0));
        }
    }
    match rec.entity_type.as_str() {
        "task" => crate::routers::tasks::upsert_from_sync(state, user, rec, device).await,
        "project" => crate::routers::projects::upsert_from_sync(state, user, rec, device).await,
        "goal" => crate::routers::goals::upsert_from_sync(state, user, rec, device).await,
        "habit" => crate::routers::habits::upsert_from_sync(state, user, rec, device).await,
        "note" => crate::routers::notes::upsert_from_sync(state, user, rec, device).await,
        "channel_message" => {
            crate::routers::channel_messages::upsert_from_sync(state, user, rec, device).await
        }
        "budget_book" | "account" | "category" | "transaction" | "budget" => {
            crate::finance::upsert_from_sync(state, user, rec, device).await
        }
        other => Err(AppError::Validation(format!(
            "Невідомий entity_type: {other}"
        ))),
    }
}

async fn load_version(
    state: &AppState,
    user: &AuthUser,
    entity_type: &str,
    client_id: &str,
) -> Result<Option<i64>, AppError> {
    let table = match entity_type {
        "task" => "tasks",
        "project" => "projects",
        "goal" => "goals",
        "habit" => "habits",
        "note" => "notes",
        "channel_message" => "channel_messages",
        "budget_book" => "budget_books",
        "account" => "accounts",
        "category" => "categories",
        "transaction" => "transactions",
        "budget" => "budgets",
        "habit_entry" => "habit_entries",
        "goal_progress_entry" => "goal_progress_entries",
        _ => return Ok(None),
    };
    // table is a whitelist literal
    let sql = format!("SELECT version FROM {table} WHERE user_id = ? AND client_id = ?");
    let row: Option<(i64,)> = sqlx::query_as(&sql)
        .bind(&user.id)
        .bind(client_id)
        .fetch_optional(&state.pool)
        .await?;
    Ok(row.map(|r| r.0))
}

async fn pull(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<PullQuery>,
) -> Result<Json<PullResponse>, AppError> {
    let since = q.cursor.unwrap_or(q.since_version);
    let rows = sqlx::query_as::<_, SyncEventRow>(
        "SELECT id, user_id, device_id, entity_type, entity_client_id, event_type, entity_version, payload, mutation_id, occurred_at
         FROM sync_events
         WHERE user_id = ? AND id > ?
         ORDER BY id ASC
         LIMIT ?",
    )
    .bind(&user.id)
    .bind(since)
    .bind(MAX_PULL_RECORDS + 1)
    .fetch_all(&state.pool)
    .await?;
    let has_more = rows.len() as i64 > MAX_PULL_RECORDS;
    let mut rows = rows;
    if has_more {
        rows.truncate(MAX_PULL_RECORDS as usize);
    }
    let next = rows.last().map(|r| r.id);
    let sync_version = next.unwrap_or(since);
    let records = rows
        .into_iter()
        .map(|r| PushRecord {
            entity_type: r.entity_type,
            client_id: r.entity_client_id,
            updated_at: r
                .occurred_at
                .parse::<chrono::DateTime<Utc>>()
                .unwrap_or_else(|_| Utc::now()),
            is_archived: r.event_type == "archived" || r.event_type == "deleted",
            payload: r
                .payload
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or(Value::Null),
            version: r.entity_version,
            base_version: r.entity_version,
            device_id: r.device_id,
            mutation_id: r.mutation_id,
        })
        .collect();
    Ok(Json(PullResponse {
        records,
        sync_version,
        server_timestamp: Utc::now(),
        full_resync_required: false,
        has_more,
        next_cursor: if has_more { next } else { None },
    }))
}

async fn current_cursor(state: &AppState, user_id: &str) -> Result<i64, AppError> {
    let (n,): (i64,) =
        sqlx::query_as("SELECT COALESCE(MAX(id), 0) FROM sync_events WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&state.pool)
            .await?;
    Ok(n)
}

async fn load_idempotency(
    state: &AppState,
    user_id: &str,
    mutation_id: &str,
) -> Result<Option<PushResponse>, AppError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT cached_response FROM idempotency_keys WHERE user_id = ? AND mutation_id = ?",
    )
    .bind(user_id)
    .bind(mutation_id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(row.and_then(|r| serde_json::from_str(&r.0).ok()))
}

async fn save_idempotency(
    state: &AppState,
    user_id: &str,
    mutation_id: &str,
    resp: &PushResponse,
) -> Result<(), AppError> {
    let body = serde_json::to_string(resp).unwrap_or_else(|_| "{}".into());
    sqlx::query(
        "INSERT OR IGNORE INTO idempotency_keys (id, user_id, mutation_id, cached_response, created_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(user_id)
    .bind(mutation_id)
    .bind(body)
    .bind(crate::util::now())
    .execute(&state.pool)
    .await?;
    Ok(())
}
