pub mod writer;

use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::SyncEventRow;
use crate::routers::crud::{self, Origin};
use crate::routers::{channel_messages, goals, habits, notes, projects, tasks, workspace};
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use openlife_core::{
    MutationStatus, PullResponse, PushRecord, PushRequest, PushResponse, PushResult,
    MAX_PAYLOAD_SIZE_BYTES, MAX_PULL_RECORDS, MAX_RECORDS_PER_BATCH,
};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use sqlx::SqliteConnection;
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
    let device = batch_device(&body);
    let seen = match body.since_version {
        Some(cursor) => cursor.max(0),
        None => last_own_event(&state, &user.id, &device).await?,
    };
    let mut results: Vec<Option<PushResult>> = body.records.iter().map(|_| None).collect();
    let mut order: Vec<usize> = (0..body.records.len()).collect();
    // Links are checked, so a project comes before its goals and a goal before its tasks.
    order.sort_by_key(|&i| match body.records[i].entity_type.as_str() {
        "folder" => 0,
        "channel" => 1,
        "project" => 2,
        "goal" => 3,
        _ => 4,
    });
    for i in order {
        let rec = &body.records[i];
        let device = if rec.device_id.is_empty() {
            &device
        } else {
            &rec.device_id
        };
        let (status, server_version, error) = match apply_record(&state, &user, rec, device).await {
            Ok((status, version)) => (status, version, None),
            // The record is bad, not the server: report it and go on with the others.
            Err(
                e @ (AppError::Validation(_) | AppError::NotFound(_) | AppError::Conflict { .. }),
            ) => {
                let version = load_version(&state, &user, &rec.entity_type, &rec.client_id)
                    .await?
                    .unwrap_or(0);
                (MutationStatus::Rejected, version, Some(e.to_string()))
            }
            Err(e) => return Err(e),
        };
        results[i] = Some(PushResult {
            client_id: rec.client_id.clone(),
            status,
            server_version,
            error,
        });
    }
    let resp = PushResponse {
        results: results.into_iter().flatten().collect(),
        sync_version: safe_cursor(&state, &user.id, &device, seen).await?,
    };
    if !body.mutation_id.is_empty() {
        save_idempotency(&state, &user.id, &body.mutation_id, &resp).await?;
    }
    Ok(Json(resp))
}

fn batch_device(body: &PushRequest) -> String {
    if !body.device_id.is_empty() {
        return body.device_id.clone();
    }
    body.records
        .first()
        .map(|r| r.device_id.clone())
        .unwrap_or_default()
}

/// Where a client that does not send `since_version` can have pulled up to, at the least: these clients
/// always pull right after a push, so they have seen everything before their previous push.
async fn last_own_event(state: &AppState, user_id: &str, device: &str) -> Result<i64, AppError> {
    if device.is_empty() {
        return Ok(0);
    }
    let (id,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(MAX(id), 0) FROM sync_events WHERE user_id = ? AND device_id = ?",
    )
    .bind(user_id)
    .bind(device)
    .fetch_one(&state.pool)
    .await?;
    Ok(id)
}

/// The newest cursor that does not skip a change the phone did not make itself. That is a change made
/// elsewhere after `seen`, or a side effect of its own push: such events carry no mutation id.
async fn safe_cursor(
    state: &AppState,
    user_id: &str,
    device: &str,
    seen: i64,
) -> Result<i64, AppError> {
    let (cursor,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(
            (SELECT MIN(id) - 1 FROM sync_events
             WHERE user_id = ?1 AND id > ?2 AND (device_id <> ?3 OR mutation_id = '')),
            (SELECT MAX(id) FROM sync_events WHERE user_id = ?1),
            0)",
    )
    .bind(user_id)
    .bind(seen)
    .bind(device)
    .fetch_one(&state.pool)
    .await?;
    Ok(cursor)
}

async fn apply_record(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    device: &str,
) -> Result<(MutationStatus, i64), AppError> {
    if rec.client_id.trim().is_empty() {
        return Err(AppError::Validation("client_id порожній".into()));
    }
    if rec.payload.to_string().len() > MAX_PAYLOAD_SIZE_BYTES {
        return Err(AppError::Validation("Payload too large".into()));
    }
    if table(&rec.entity_type).is_none() {
        return Err(AppError::Validation(format!(
            "Невідомий entity_type: {}",
            rec.entity_type
        )));
    }
    match rec.entity_type.as_str() {
        "task" | "goal" | "project" => {
            let mut tx = crud::begin(&state.pool).await?;
            let version = match precheck(&mut tx, &user.id, rec, device).await? {
                Precheck::Done(status, version) => return Ok((status, version)),
                Precheck::Apply(version) => version,
            };
            let exists = version.is_some();
            let origin = Origin::sync(device, &rec.mutation_id);
            let body = (!rec.is_archived).then(|| rec.payload.clone());
            let (uid, id) = (&user.id, &rec.client_id);
            let version = match rec.entity_type.as_str() {
                "task" => tasks::apply_sync(&mut tx, uid, id, exists, body, origin).await?,
                "goal" => goals::apply_sync(&mut tx, uid, id, exists, body, origin).await?,
                _ => projects::apply_sync(&mut tx, uid, id, exists, body, origin).await?,
            };
            tx.commit().await?;
            Ok((MutationStatus::Accepted, version))
        }
        _ => {
            let mut conn = state.pool.acquire().await?;
            let checked = precheck(&mut conn, &user.id, rec, device).await?;
            drop(conn);
            if let Precheck::Done(status, version) = checked {
                return Ok((status, version));
            }
            // Attribute the change to the pushing phone, not to the token.
            let user = AuthUser {
                device_id: Some(device.to_string()),
                ..user.clone()
            };
            let rec = PushRecord {
                payload: normalize(rec.payload.clone()),
                ..rec.clone()
            };
            let (status, version, _) = match rec.entity_type.as_str() {
                "habit" => habits::upsert_from_sync(state, &user, &rec, device).await?,
                "note" => notes::upsert_from_sync(state, &user, &rec, device).await?,
                "channel_message" => {
                    channel_messages::upsert_from_sync(state, &user, &rec, device).await?
                }
                "folder" => workspace::upsert_folder_from_sync(state, &user, &rec, device).await?,
                "channel" => {
                    workspace::upsert_channel_from_sync(state, &user, &rec, device).await?
                }
                "budget_book" | "account" | "category" | "transaction" | "budget" => {
                    crate::finance::upsert_from_sync(state, &user, &rec, device).await?
                }
                other => {
                    return Err(AppError::Validation(format!(
                        "{other} не приймається через sync"
                    )))
                }
            };
            sqlx::query(
                "UPDATE sync_events SET mutation_id = ?
                 WHERE user_id = ? AND entity_type = ? AND entity_client_id = ?
                   AND entity_version = ? AND device_id = ? AND mutation_id = ''",
            )
            .bind(&rec.mutation_id)
            .bind(&user.id)
            .bind(&rec.entity_type)
            .bind(&rec.client_id)
            .bind(version)
            .bind(device)
            .execute(&state.pool)
            .await?;
            Ok((status, version))
        }
    }
}

enum Precheck {
    /// Nothing to write: already applied, already deleted, or a conflict.
    Done(MutationStatus, i64),
    /// Write it; the version is `None` for a new entity.
    Apply(Option<i64>),
}

async fn precheck(
    conn: &mut SqliteConnection,
    user_id: &str,
    rec: &PushRecord,
    device: &str,
) -> Result<Precheck, AppError> {
    let current = version_of(conn, user_id, &rec.entity_type, &rec.client_id).await?;
    if !rec.mutation_id.is_empty() {
        let applied: Option<(i64,)> = sqlx::query_as(
            "SELECT entity_version FROM sync_events
             WHERE user_id = ? AND mutation_id = ? AND entity_type = ? AND entity_client_id = ?
             LIMIT 1",
        )
        .bind(user_id)
        .bind(&rec.mutation_id)
        .bind(&rec.entity_type)
        .bind(&rec.client_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((version,)) = applied {
            return Ok(Precheck::Done(
                MutationStatus::Accepted,
                current.unwrap_or(version),
            ));
        }
    }
    let Some(version) = current else {
        if rec.is_archived {
            return Ok(Precheck::Done(MutationStatus::Accepted, rec.version));
        }
        // An edit of something that was deleted elsewhere must not bring it back.
        let deleted: Option<(i64,)> = sqlx::query_as(
            "SELECT entity_version FROM sync_events
             WHERE user_id = ? AND entity_type = ? AND entity_client_id = ? AND event_type = 'deleted'
             ORDER BY id DESC LIMIT 1",
        )
        .bind(user_id)
        .bind(&rec.entity_type)
        .bind(&rec.client_id)
        .fetch_optional(&mut *conn)
        .await?;
        return Ok(match deleted {
            Some((version,)) if rec.base_version != 0 => {
                Precheck::Done(MutationStatus::Conflicted, version)
            }
            _ => Precheck::Apply(None),
        });
    };
    if rec.is_archived && is_archived(conn, user_id, &rec.entity_type, &rec.client_id).await? {
        return Ok(Precheck::Done(MutationStatus::Accepted, version));
    }
    if rec.base_version == 0 || rec.base_version == version {
        return Ok(Precheck::Apply(Some(version)));
    }
    // Several offline edits of one entity carry the same base. That is no conflict as long as
    // every version since the base came from this very device.
    if rec.base_version < version && !device.is_empty() {
        let (own,): (i64,) = sqlx::query_as(
            "SELECT COUNT(DISTINCT entity_version) FROM sync_events
             WHERE user_id = ? AND entity_type = ? AND entity_client_id = ?
               AND entity_version > ? AND entity_version <= ? AND device_id = ?",
        )
        .bind(user_id)
        .bind(&rec.entity_type)
        .bind(&rec.client_id)
        .bind(rec.base_version)
        .bind(version)
        .bind(device)
        .fetch_one(&mut *conn)
        .await?;
        if own == version - rec.base_version {
            return Ok(Precheck::Apply(Some(version)));
        }
    }
    Ok(Precheck::Done(MutationStatus::Conflicted, version))
}

/// Reads a pushed payload into the entity's patch.
pub(crate) fn decode<T: DeserializeOwned>(payload: Value) -> Result<T, AppError> {
    serde_json::from_value(normalize(payload)).map_err(|e| AppError::Validation(e.to_string()))
}

/// The iOS client rebuilds payloads from strings: `true` comes back as `1` and the name «2027» as a number.
/// Restore the types, so an edit is not refused because of that.
fn normalize(mut payload: Value) -> Value {
    const FLAGS: &[&str] = &[
        "is_favorite",
        "is_inbox",
        "is_pinned",
        "goal_enabled",
        "is_expanded",
    ];
    const TEXTS: &[&str] = &[
        "name",
        "title",
        "notes",
        "content",
        "body",
        "icon_name",
        "color_name",
        "progress_label",
        "goal_unit",
    ];
    const NUMBERS: &[&str] = &[
        "progress_start_value",
        "progress_target_value",
        "progress_current_value",
        "goal_count",
        "end_total_sum",
    ];
    let Some(map) = payload.as_object_mut() else {
        return payload;
    };
    for (key, value) in map.iter_mut() {
        let key = key.as_str();
        let fixed = match value {
            Value::Number(n) if FLAGS.contains(&key) => match n.as_i64() {
                Some(0) => Some(Value::Bool(false)),
                Some(1) => Some(Value::Bool(true)),
                _ => None,
            },
            Value::Number(n) if TEXTS.contains(&key) => Some(Value::String(n.to_string())),
            Value::Bool(b) if TEXTS.contains(&key) => Some(Value::String(b.to_string())),
            Value::String(s) if NUMBERS.contains(&key) => s.parse::<f64>().ok().map(Value::from),
            _ => None,
        };
        if let Some(fixed) = fixed {
            *value = fixed;
        }
    }
    payload
}

fn table(entity_type: &str) -> Option<&'static str> {
    Some(match entity_type {
        "task" => "tasks",
        "project" => "projects",
        "goal" => "goals",
        "habit" => "habits",
        "note" => "notes",
        "channel_message" => "channel_messages",
        "folder" => "workspace_folders",
        "channel" => "workspace_channels",
        "budget_book" => "budget_books",
        "account" => "accounts",
        "category" => "categories",
        "transaction" => "transactions",
        "budget" => "budgets",
        "habit_entry" => "habit_entries",
        "goal_progress_entry" => "goal_progress_entries",
        _ => return None,
    })
}

async fn version_of(
    conn: &mut SqliteConnection,
    user_id: &str,
    entity_type: &str,
    client_id: &str,
) -> Result<Option<i64>, AppError> {
    let Some(table) = table(entity_type) else {
        return Ok(None);
    };
    // table is a whitelist literal
    let sql = format!("SELECT version FROM {table} WHERE user_id = ? AND client_id = ?");
    let row: Option<(i64,)> = sqlx::query_as(&sql)
        .bind(user_id)
        .bind(client_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.map(|r| r.0))
}

async fn is_archived(
    conn: &mut SqliteConnection,
    user_id: &str,
    entity_type: &str,
    client_id: &str,
) -> Result<bool, AppError> {
    let Some(table) = table(entity_type) else {
        return Ok(false);
    };
    let sql = format!("SELECT is_archived FROM {table} WHERE user_id = ? AND client_id = ?");
    let row: Option<(bool,)> = sqlx::query_as(&sql)
        .bind(user_id)
        .bind(client_id)
        .fetch_optional(conn)
        .await?;
    Ok(row.is_some_and(|r| r.0))
}

async fn load_version(
    state: &AppState,
    user: &AuthUser,
    entity_type: &str,
    client_id: &str,
) -> Result<Option<i64>, AppError> {
    let mut conn = state.pool.acquire().await?;
    version_of(&mut conn, &user.id, entity_type, client_id).await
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
        .map(|r| {
            let payload: Value = r
                .payload
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or(Value::Null);
            PushRecord {
                entity_type: r.entity_type,
                client_id: r.entity_client_id,
                updated_at: r
                    .occurred_at
                    .parse::<chrono::DateTime<Utc>>()
                    .unwrap_or_else(|_| Utc::now()),
                is_archived: r.event_type == "archived"
                    || r.event_type == "deleted"
                    || payload["is_archived"] == true,
                payload,
                version: r.entity_version,
                base_version: r.entity_version,
                device_id: r.device_id,
                mutation_id: r.mutation_id,
            }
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
