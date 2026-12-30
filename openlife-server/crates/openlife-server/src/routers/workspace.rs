use crate::dto::{ChannelResponse, ChannelSyncPayload, FolderResponse, FolderSyncPayload};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::{WorkspaceChannelRow, WorkspaceFolderRow};
use crate::state::AppState;
use crate::util::{new_id, now};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde_json::json;
use sqlx::SqlitePool;

const FOLDER_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, sort_order, is_expanded";
const CHANNEL_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, summary, tint, symbol, folder_client_id, is_inbox, sort_order";

fn folder_resp(r: WorkspaceFolderRow) -> FolderResponse {
    FolderResponse {
        id: r.client_id,
        name: r.name,
        sort_order: r.sort_order,
        is_expanded: r.is_expanded,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn channel_resp(r: WorkspaceChannelRow) -> ChannelResponse {
    ChannelResponse {
        id: r.client_id,
        name: r.name,
        summary: r.summary,
        tint: r.tint,
        symbol: r.symbol,
        folder_client_id: r.folder_client_id,
        is_inbox: r.is_inbox,
        sort_order: r.sort_order,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

pub async fn upsert_folder_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    if rec.client_id == "use-inbox" {
        return Ok((MutationStatus::Accepted, rec.version.max(1), 0));
    }
    let body: FolderSyncPayload = crate::sync::decode(rec.payload.clone())?;
    let name = super::crud::require_name(body.name)?;
    let ts = now();
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM workspace_folders WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if rec.is_archived {
        if exists == 0 {
            return Ok((MutationStatus::Accepted, rec.version.max(1), 0));
        }
        sqlx::query(
            "UPDATE workspace_folders SET is_archived = 1, archived_at = ?, version = version + 1,
             updated_at = ?, updated_by_device_id = ? WHERE user_id = ? AND client_id = ?",
        )
        .bind(&ts)
        .bind(&ts)
        .bind(device)
        .bind(&user.id)
        .bind(&rec.client_id)
        .execute(&state.pool)
        .await?;
    } else if exists == 0 {
        sqlx::query(
            "INSERT INTO workspace_folders
             (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
              name, sort_order, is_expanded)
             VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(&rec.client_id)
        .bind(&user.id)
        .bind(&ts)
        .bind(&ts)
        .bind(device)
        .bind(&name)
        .bind(body.sort_order.unwrap_or(0))
        .bind(body.is_expanded.unwrap_or(true))
        .execute(&state.pool)
        .await?;
    } else {
        sqlx::query(
            "UPDATE workspace_folders SET name = ?, sort_order = COALESCE(?, sort_order),
             is_expanded = COALESCE(?, is_expanded), is_archived = 0, archived_at = NULL,
             version = version + 1, updated_at = ?, updated_by_device_id = ?
             WHERE user_id = ? AND client_id = ?",
        )
        .bind(&name)
        .bind(body.sort_order)
        .bind(body.is_expanded)
        .bind(&ts)
        .bind(device)
        .bind(&user.id)
        .bind(&rec.client_id)
        .execute(&state.pool)
        .await?;
    }
    let row = fetch_folder(&state.pool, &user.id, &rec.client_id).await?;
    record_event(
        state,
        user,
        device,
        "folder",
        &rec.client_id,
        rec.mutation_id.as_str(),
        if rec.is_archived {
            SyncEventType::Archived
        } else if exists == 0 {
            SyncEventType::Created
        } else {
            SyncEventType::Updated
        },
        row.version,
        serde_json::to_value(folder_resp(row.clone())).unwrap_or(json!({})),
    )
    .await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}

pub async fn upsert_channel_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    if rec.client_id == "use-inbox" {
        return Ok((MutationStatus::Accepted, rec.version.max(1), 0));
    }
    let body: ChannelSyncPayload = crate::sync::decode(rec.payload.clone())?;
    if body.is_inbox == Some(true) {
        return Ok((MutationStatus::Accepted, rec.version.max(1), 0));
    }
    let name = super::crud::require_name(body.name)?;
    let ts = now();
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM workspace_channels WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if rec.is_archived {
        if exists == 0 {
            return Ok((MutationStatus::Accepted, rec.version.max(1), 0));
        }
        sqlx::query(
            "UPDATE workspace_channels SET is_archived = 1, archived_at = ?, version = version + 1,
             updated_at = ?, updated_by_device_id = ? WHERE user_id = ? AND client_id = ?",
        )
        .bind(&ts)
        .bind(&ts)
        .bind(device)
        .bind(&user.id)
        .bind(&rec.client_id)
        .execute(&state.pool)
        .await?;
    } else if exists == 0 {
        sqlx::query(
            "INSERT INTO workspace_channels
             (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
              name, summary, tint, symbol, folder_client_id, is_inbox, sort_order)
             VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, 0, ?)",
        )
        .bind(new_id())
        .bind(&rec.client_id)
        .bind(&user.id)
        .bind(&ts)
        .bind(&ts)
        .bind(device)
        .bind(&name)
        .bind(empty_to_none(body.summary))
        .bind(body.tint.unwrap_or_else(|| "green".into()))
        .bind(body.symbol.unwrap_or_else(|| "check".into()))
        .bind(empty_to_none(body.folder_client_id))
        .bind(body.sort_order.unwrap_or(0))
        .execute(&state.pool)
        .await?;
    } else {
        sqlx::query(
            "UPDATE workspace_channels SET name = ?,
             summary = ?,
             tint = COALESCE(?, tint),
             symbol = COALESCE(?, symbol),
             folder_client_id = ?,
             sort_order = COALESCE(?, sort_order),
             is_archived = 0, archived_at = NULL,
             version = version + 1, updated_at = ?, updated_by_device_id = ?
             WHERE user_id = ? AND client_id = ?",
        )
        .bind(&name)
        .bind(empty_to_none(body.summary))
        .bind(body.tint)
        .bind(body.symbol)
        .bind(empty_to_none(body.folder_client_id))
        .bind(body.sort_order)
        .bind(&ts)
        .bind(device)
        .bind(&user.id)
        .bind(&rec.client_id)
        .execute(&state.pool)
        .await?;
    }
    let row = fetch_channel(&state.pool, &user.id, &rec.client_id).await?;
    record_event(
        state,
        user,
        device,
        "channel",
        &rec.client_id,
        rec.mutation_id.as_str(),
        if rec.is_archived {
            SyncEventType::Archived
        } else if exists == 0 {
            SyncEventType::Created
        } else {
            SyncEventType::Updated
        },
        row.version,
        serde_json::to_value(channel_resp(row.clone())).unwrap_or(json!({})),
    )
    .await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}

fn empty_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|s| {
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

async fn fetch_folder(
    pool: &SqlitePool,
    user_id: &str,
    client_id: &str,
) -> Result<WorkspaceFolderRow, AppError> {
    sqlx::query_as::<_, WorkspaceFolderRow>(&format!(
        "SELECT {FOLDER_COLS} FROM workspace_folders WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

async fn fetch_channel(
    pool: &SqlitePool,
    user_id: &str,
    client_id: &str,
) -> Result<WorkspaceChannelRow, AppError> {
    sqlx::query_as::<_, WorkspaceChannelRow>(&format!(
        "SELECT {CHANNEL_COLS} FROM workspace_channels WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

async fn record_event(
    state: &AppState,
    user: &AuthUser,
    device: &str,
    entity_type: &str,
    client_id: &str,
    mutation_id: &str,
    event: SyncEventType,
    version: i64,
    payload: serde_json::Value,
) -> Result<(), AppError> {
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        if device.is_empty() {
            None
        } else {
            Some(device)
        },
        entity_type,
        client_id,
        event,
        version,
        &payload,
        mutation_id,
    )
    .await?;
    Ok(())
}
