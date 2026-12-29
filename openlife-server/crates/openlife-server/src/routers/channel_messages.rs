use crate::dto::{ChannelMessageCreate, ChannelMessagePatch, ChannelMessageResponse};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::ChannelMessageRow;
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde::Deserialize;
use serde_json::json;

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, channel_client_id, role, body";

#[derive(Debug, Deserialize)]
struct MessageListQuery {
    #[serde(default)]
    skip: i64,
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    archived: bool,
    channel_client_id: Option<String>,
}

fn default_limit() -> i64 {
    100
}

impl MessageListQuery {
    fn skip(&self) -> i64 {
        self.skip.max(0)
    }

    fn limit(&self) -> i64 {
        self.limit.clamp(1, 1000)
    }

    fn include_archived(&self) -> i64 {
        i64::from(self.archived)
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/channel-messages", axum::routing::get(list).post(create))
        .route(
            "/channel-messages/{id}",
            axum::routing::get(get_one).patch(patch).delete(delete),
        )
}

fn to_resp(r: ChannelMessageRow) -> ChannelMessageResponse {
    ChannelMessageResponse {
        id: r.client_id,
        body: r.body,
        role: r.role,
        channel_client_id: r.channel_client_id,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn parse_role(raw: Option<&str>) -> Result<String, AppError> {
    match raw.unwrap_or("user").trim().to_ascii_lowercase().as_str() {
        "" | "user" => Ok("user".into()),
        "assistant" | "ai" => Ok("assistant".into()),
        _ => Err(AppError::Validation(
            "Роль має бути user або assistant".into(),
        )),
    }
}

fn require_body(body: &str) -> Result<String, AppError> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Повідомлення порожнє".into()));
    }
    Ok(trimmed.to_string())
}

fn require_channel_id(id: &str) -> Result<String, AppError> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Канал не вказано".into()));
    }
    Ok(trimmed.to_string())
}

async fn fetch(
    state: &AppState,
    user_id: &str,
    client_id: &str,
) -> Result<ChannelMessageRow, AppError> {
    sqlx::query_as::<_, ChannelMessageRow>(&format!(
        "SELECT {COLS} FROM channel_messages WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<MessageListQuery>,
) -> Result<Json<Vec<ChannelMessageResponse>>, AppError> {
    let rows = if let Some(channel_id) = q.channel_client_id.as_deref() {
        sqlx::query_as::<_, ChannelMessageRow>(&format!(
            "SELECT {COLS} FROM channel_messages
             WHERE user_id = ? AND channel_client_id = ? AND (? = 1 OR is_archived = 0)
             ORDER BY created_at ASC LIMIT ? OFFSET ?"
        ))
        .bind(&user.id)
        .bind(channel_id)
        .bind(q.include_archived())
        .bind(q.limit())
        .bind(q.skip())
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, ChannelMessageRow>(&format!(
            "SELECT {COLS} FROM channel_messages
             WHERE user_id = ? AND (? = 1 OR is_archived = 0)
             ORDER BY created_at ASC LIMIT ? OFFSET ?"
        ))
        .bind(&user.id)
        .bind(q.include_archived())
        .bind(q.limit())
        .bind(q.skip())
        .fetch_all(&state.pool)
        .await?
    };
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<ChannelMessageCreate>,
) -> Result<Json<ChannelMessageResponse>, AppError> {
    let text = require_body(&body.body)?;
    let channel_id = require_channel_id(&body.channel_client_id)?;
    let role = parse_role(body.role.as_deref())?;
    let client_id = super::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO channel_messages
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          channel_client_id, role, body)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&channel_id)
    .bind(&role)
    .bind(&text)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "channel_message",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(to_resp(row)))
}

async fn get_one(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<ChannelMessageResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<ChannelMessagePatch>,
) -> Result<Json<ChannelMessageResponse>, AppError> {
    let existing = fetch(&state, &user.id, &id).await?;
    let text = match &body.body {
        Some(raw) => require_body(raw)?,
        None => existing.body,
    };
    let channel_id = match &body.channel_client_id {
        Some(raw) => require_channel_id(raw)?,
        None => existing.channel_client_id,
    };
    let role = match &body.role {
        Some(raw) => parse_role(Some(raw))?,
        None => existing.role,
    };
    let ts = now();
    sqlx::query(
        "UPDATE channel_messages SET
            body = ?,
            channel_client_id = ?,
            role = ?,
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&text)
    .bind(&channel_id)
    .bind(&role)
    .bind(body.is_archived)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "channel_message",
        &id,
        SyncEventType::Updated,
        row.version,
        &serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(to_resp(row)))
}

async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let v = super::crud::archive(&state.pool, "channel_messages", &user.id, &id, false).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "channel_message",
        &id,
        SyncEventType::Archived,
        v,
        &json!({ "id": id }),
        "",
    )
    .await?;
    Ok(Json(json!({ "archived": true })))
}

pub async fn upsert_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    _device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    let body: ChannelMessageCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM channel_messages WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if exists == 0 {
        let _ = create(
            State(state.clone()),
            user.clone(),
            Json(ChannelMessageCreate {
                client_id: Some(rec.client_id.clone()),
                ..body
            }),
        )
        .await?;
    } else {
        let _ = patch(
            State(state.clone()),
            user.clone(),
            Path(rec.client_id.clone()),
            Json(ChannelMessagePatch {
                body: Some(body.body),
                channel_client_id: Some(body.channel_client_id),
                role: body.role,
                is_archived: Some(rec.is_archived),
            }),
        )
        .await?;
    }
    let row = fetch(state, &user.id, &rec.client_id).await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}
