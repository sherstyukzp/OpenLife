use crate::http::AppError;
use crate::util::now;
use openlife_core::SyncEventType;
use serde_json::Value;
use sqlx::{Sqlite, Transaction};

pub async fn record(
    tx: &mut Transaction<'_, Sqlite>,
    user_id: &str,
    device_id: Option<&str>,
    entity_type: &str,
    client_id: &str,
    event_type: SyncEventType,
    version: i64,
    payload: &Value,
    mutation_id: &str,
) -> Result<i64, AppError> {
    let ts = now();
    let res = sqlx::query(
        "INSERT INTO sync_events
         (user_id, device_id, entity_type, entity_client_id, event_type, entity_version, payload, mutation_id, occurred_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(device_id.unwrap_or(""))
    .bind(entity_type)
    .bind(client_id)
    .bind(event_type.as_str())
    .bind(version)
    .bind(payload.to_string())
    .bind(mutation_id)
    .bind(&ts)
    .execute(&mut **tx)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn record_pool(
    pool: &sqlx::SqlitePool,
    user_id: &str,
    device_id: Option<&str>,
    entity_type: &str,
    client_id: &str,
    event_type: SyncEventType,
    version: i64,
    payload: &Value,
    mutation_id: &str,
) -> Result<i64, AppError> {
    let mut tx = pool.begin().await?;
    let id = record(
        &mut tx,
        user_id,
        device_id,
        entity_type,
        client_id,
        event_type,
        version,
        payload,
        mutation_id,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
