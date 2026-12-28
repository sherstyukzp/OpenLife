use crate::dto::{TaskCreate, TaskPatch, TaskResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::TaskRow;
use crate::state::AppState;
use crate::util::{new_id, now, today_utc};
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde_json::json;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tasks/filter/today", get(filter_today))
        .route("/tasks/filter/inbox", get(filter_inbox))
        .route("/tasks/{id}/complete", post(complete))
        .route("/tasks/{id}/uncomplete", post(uncomplete))
        .route("/tasks", get(list).post(create))
        .route("/tasks/{id}", get(get_one).patch(patch).delete(delete))
}

fn to_resp(r: TaskRow) -> TaskResponse {
    TaskResponse {
        id: r.client_id,
        title: r.title,
        notes: r.notes,
        priority: r.priority,
        due_date: r.due_date,
        scheduled_date: r.scheduled_date,
        start_time: r.start_time,
        end_time: r.end_time,
        completed_at: r.completed_at,
        is_inbox: r.is_inbox,
        sort_order: r.sort_order,
        is_archived: r.is_archived,
        project_client_id: r.project_client_id,
        goal_client_id: r.goal_client_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, title, notes, priority, due_date, scheduled_date, start_time, end_time, completed_at, is_inbox, sort_order, project_client_id, goal_client_id";

async fn fetch(state: &AppState, user_id: &str, client_id: &str) -> Result<TaskRow, AppError> {
    sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks WHERE user_id = ? AND client_id = ?"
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
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks
         WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY sort_order, created_at
         LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

async fn filter_today(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let day = today_utc();
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks
         WHERE user_id = ? AND is_archived = 0 AND completed_at IS NULL
           AND (substr(COALESCE(scheduled_date, ''), 1, 10) = ? OR substr(COALESCE(due_date, ''), 1, 10) = ?)
         ORDER BY sort_order, created_at"
    ))
    .bind(&user.id)
    .bind(&day)
    .bind(&day)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

async fn filter_inbox(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks
         WHERE user_id = ? AND is_archived = 0 AND completed_at IS NULL
           AND is_inbox = 1 AND project_client_id IS NULL AND goal_client_id IS NULL
         ORDER BY sort_order, created_at"
    ))
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

#[utoipa::path(post, path = "/v1/tasks", request_body = TaskCreate, responses((status = 200, body = TaskResponse)))]
pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<TaskCreate>,
) -> Result<Json<TaskResponse>, AppError> {
    let row = insert_task(&state, &user, body, user.device_id.as_deref()).await?;
    Ok(Json(to_resp(row)))
}

async fn insert_task(
    state: &AppState,
    user: &AuthUser,
    body: TaskCreate,
    device: Option<&str>,
) -> Result<TaskRow, AppError> {
    if body.title.len() > 1000 {
        return Err(AppError::Validation("title too long".into()));
    }
    let client_id = super::crud::client_id(body.client_id);
    let id = new_id();
    let ts = now();
    let inbox = body.is_inbox.unwrap_or(false);
    sqlx::query(
        "INSERT INTO tasks
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          title, notes, priority, due_date, scheduled_date, start_time, end_time, completed_at, is_inbox, sort_order, project_client_id, goal_client_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(device)
    .bind(&body.title)
    .bind(&body.notes)
    .bind(body.priority.unwrap_or(0))
    .bind(&body.due_date)
    .bind(&body.scheduled_date)
    .bind(&body.start_time)
    .bind(&body.end_time)
    .bind(inbox)
    .bind(body.sort_order.unwrap_or(0))
    .bind(&body.project_client_id)
    .bind(&body.goal_client_id)
    .execute(&state.pool)
    .await?;
    let row = fetch(state, &user.id, &client_id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        device,
        "task",
        &client_id,
        SyncEventType::Created,
        1,
        &payload,
        "",
    )
    .await?;
    Ok(row)
}

async fn get_one(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<TaskPatch>,
) -> Result<Json<TaskResponse>, AppError> {
    let current = fetch(&state, &user.id, &id).await?;
    let ts = now();
    sqlx::query(
        "UPDATE tasks SET
            title = COALESCE(?, title),
            notes = COALESCE(?, notes),
            priority = COALESCE(?, priority),
            due_date = COALESCE(?, due_date),
            scheduled_date = COALESCE(?, scheduled_date),
            start_time = COALESCE(?, start_time),
            end_time = COALESCE(?, end_time),
            completed_at = COALESCE(?, completed_at),
            is_inbox = COALESCE(?, is_inbox),
            sort_order = COALESCE(?, sort_order),
            is_archived = COALESCE(?, is_archived),
            project_client_id = COALESCE(?, project_client_id),
            goal_client_id = COALESCE(?, goal_client_id),
            version = version + 1,
            updated_at = ?,
            updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&body.title)
    .bind(&body.notes)
    .bind(body.priority)
    .bind(&body.due_date)
    .bind(&body.scheduled_date)
    .bind(&body.start_time)
    .bind(&body.end_time)
    .bind(&body.completed_at)
    .bind(body.is_inbox)
    .bind(body.sort_order)
    .bind(body.is_archived)
    .bind(&body.project_client_id)
    .bind(&body.goal_client_id)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let _ = current;
    let row = fetch(&state, &user.id, &id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "task",
        &id,
        SyncEventType::Updated,
        row.version,
        &payload,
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
    let row = fetch(&state, &user.id, &id).await?;
    super::crud::archive(&state.pool, "tasks", &user.id, &id, true).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "task",
        &id,
        SyncEventType::Deleted,
        row.version,
        &json!({ "id": id }),
        "",
    )
    .await?;
    Ok(Json(json!({ "deleted": true })))
}

async fn complete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    patch(
        State(state),
        user,
        Path(id),
        Json(TaskPatch {
            title: None,
            notes: None,
            priority: None,
            due_date: None,
            scheduled_date: None,
            start_time: None,
            end_time: None,
            completed_at: Some(now()),
            is_inbox: None,
            sort_order: None,
            is_archived: None,
            project_client_id: None,
            goal_client_id: None,
        }),
    )
    .await
}

async fn uncomplete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let ts = now();
    sqlx::query(
        "UPDATE tasks SET completed_at = NULL, version = version + 1, updated_at = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&ts)
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

pub async fn upsert_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    let mut payload: TaskCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    payload.client_id = Some(rec.client_id.clone());
    if rec.is_archived {
        let _ = super::crud::archive(&state.pool, "tasks", &user.id, &rec.client_id, true).await;
        return Ok((MutationStatus::Accepted, rec.version, 0));
    }
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM tasks WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    let row = if exists == 0 {
        insert_task(state, user, payload, Some(device)).await?
    } else {
        patch(
            State(state.clone()),
            user.clone(),
            Path(rec.client_id.clone()),
            Json(TaskPatch {
                title: Some(payload.title),
                notes: payload.notes,
                priority: payload.priority,
                due_date: payload.due_date,
                scheduled_date: payload.scheduled_date,
                start_time: payload.start_time,
                end_time: payload.end_time,
                completed_at: None,
                is_inbox: payload.is_inbox,
                sort_order: payload.sort_order,
                is_archived: Some(rec.is_archived),
                project_client_id: payload.project_client_id,
                goal_client_id: payload.goal_client_id,
            }),
        )
        .await?
        .0;
        fetch(state, &user.id, &rec.client_id).await?
    };
    let cursor = crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        Some(device),
        "task",
        &rec.client_id,
        SyncEventType::Updated,
        row.version,
        &rec.payload,
        &rec.mutation_id,
    )
    .await?;
    Ok((MutationStatus::Accepted, row.version, cursor))
}
