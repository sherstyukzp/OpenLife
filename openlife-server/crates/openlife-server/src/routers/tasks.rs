use crate::dto::{TaskCreate, TaskPatch, TaskResponse};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::TaskRow;
use crate::routers::crud::{self, Origin};
use crate::state::AppState;
use crate::util::{new_id, now, today_utc};
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use openlife_core::SyncEventType;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::SqliteConnection;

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

async fn fetch(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
) -> Result<TaskRow, AppError> {
    sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

/// Version and sync payload of the task as it stands inside a transaction.
pub(super) async fn snapshot(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
) -> Result<(i64, Value), AppError> {
    let row = fetch(conn, user_id, client_id).await?;
    let version = row.version;
    Ok((
        version,
        serde_json::to_value(to_resp(row)).unwrap_or(json!({})),
    ))
}

#[derive(Debug, Deserialize)]
struct TaskListQuery {
    #[serde(default)]
    skip: i64,
    #[serde(default = "crate::http::default_limit")]
    limit: i64,
    #[serde(default)]
    archived: bool,
    project_client_id: Option<String>,
    goal_client_id: Option<String>,
    completed: Option<bool>,
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<TaskListQuery>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT {COLS} FROM tasks
         WHERE user_id = ? AND (? OR is_archived = 0)
           AND (? IS NULL OR project_client_id = ?)
           AND (? IS NULL OR goal_client_id = ?)
           AND (? IS NULL OR (completed_at IS NOT NULL) = ?)
         ORDER BY sort_order, created_at
         LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.archived)
    .bind(&q.project_client_id)
    .bind(&q.project_client_id)
    .bind(&q.goal_client_id)
    .bind(&q.goal_client_id)
    .bind(q.completed)
    .bind(q.completed)
    .bind(q.limit.clamp(1, 1000))
    .bind(q.skip.max(0))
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
    let client_id = crud::client_id(body.client_id.clone());
    let mut tx = crud::begin(&state.pool).await?;
    let origin = Origin::rest(user.device_id.as_deref());
    let row = insert(&mut tx, &user.id, &client_id, body.into(), origin).await?;
    tx.commit().await?;
    Ok(Json(to_resp(row)))
}

async fn get_one(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(to_resp(fetch(&mut conn, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<TaskPatch>,
) -> Result<Json<TaskResponse>, AppError> {
    patch_task(&state, &user, &id, body).await
}

async fn patch_task(
    state: &AppState,
    user: &AuthUser,
    id: &str,
    body: TaskPatch,
) -> Result<Json<TaskResponse>, AppError> {
    let mut tx = crud::begin(&state.pool).await?;
    let origin = Origin::rest(user.device_id.as_deref());
    let row = update(&mut tx, &user.id, id, body, origin).await?;
    tx.commit().await?;
    Ok(Json(to_resp(row)))
}

async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let mut tx = crud::begin(&state.pool).await?;
    let origin = Origin::rest(user.device_id.as_deref());
    remove(&mut tx, &user.id, &id, origin).await?;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": true })))
}

async fn complete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let body = TaskPatch {
        completed_at: Some(Some(now())),
        ..Default::default()
    };
    patch_task(&state, &user, &id, body).await
}

async fn uncomplete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let body = TaskPatch {
        completed_at: Some(None),
        ..Default::default()
    };
    patch_task(&state, &user, &id, body).await
}

async fn insert(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: TaskPatch,
    origin: Origin<'_>,
) -> Result<TaskRow, AppError> {
    let project = body.project_client_id.flatten();
    let project = crud::check_link(conn, "projects", user_id, project, origin).await?;
    let goal = body.goal_client_id.flatten();
    let goal = crud::check_link(conn, "goals", user_id, goal, origin).await?;
    let ts = now();
    sqlx::query(
        "INSERT INTO tasks
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          title, notes, priority, due_date, scheduled_date, start_time, end_time, completed_at, is_inbox, sort_order, project_client_id, goal_client_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(client_id)
    .bind(user_id)
    .bind(&ts)
    .bind(&ts)
    .bind(origin.device)
    .bind(crud::require_name(body.title)?)
    .bind(body.notes.flatten())
    .bind(body.priority.unwrap_or(0))
    .bind(crud::check_date("due_date", body.due_date.flatten())?)
    .bind(crud::check_date("scheduled_date", body.scheduled_date.flatten())?)
    .bind(body.start_time.flatten())
    .bind(body.end_time.flatten())
    .bind(crud::check_date("completed_at", body.completed_at.flatten())?)
    .bind(body.is_inbox.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .bind(project)
    .bind(goal)
    .execute(&mut *conn)
    .await?;
    finish(conn, user_id, client_id, SyncEventType::Created, origin).await
}

async fn update(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: TaskPatch,
    origin: Origin<'_>,
) -> Result<TaskRow, AppError> {
    let mut row = fetch(conn, user_id, client_id).await?;
    let was_archived = row.is_archived;
    if body.title.is_some() {
        row.title = crud::require_name(body.title)?;
    }
    if let Some(v) = body.notes {
        row.notes = v;
    }
    if let Some(v) = body.due_date {
        row.due_date = crud::check_date("due_date", v)?;
    }
    if let Some(v) = body.scheduled_date {
        row.scheduled_date = crud::check_date("scheduled_date", v)?;
    }
    if let Some(v) = body.start_time {
        row.start_time = v;
    }
    if let Some(v) = body.end_time {
        row.end_time = v;
    }
    if let Some(v) = body.completed_at {
        row.completed_at = crud::check_date("completed_at", v)?;
    }
    if let Some(v) = body.project_client_id {
        row.project_client_id = crud::check_link(conn, "projects", user_id, v, origin).await?;
    }
    if let Some(v) = body.goal_client_id {
        row.goal_client_id = crud::check_link(conn, "goals", user_id, v, origin).await?;
    }
    row.priority = body.priority.unwrap_or(row.priority);
    row.is_inbox = body.is_inbox.unwrap_or(row.is_inbox);
    row.sort_order = body.sort_order.unwrap_or(row.sort_order);
    row.is_archived = body.is_archived.unwrap_or(row.is_archived);
    let ts = now();
    if row.is_archived != was_archived {
        row.archived_at = row.is_archived.then(|| ts.clone());
    }
    sqlx::query(
        "UPDATE tasks SET
            title = ?, notes = ?, priority = ?, due_date = ?, scheduled_date = ?, start_time = ?, end_time = ?,
            completed_at = ?, is_inbox = ?, sort_order = ?, is_archived = ?, archived_at = ?,
            project_client_id = ?, goal_client_id = ?,
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&row.title)
    .bind(&row.notes)
    .bind(row.priority)
    .bind(&row.due_date)
    .bind(&row.scheduled_date)
    .bind(&row.start_time)
    .bind(&row.end_time)
    .bind(&row.completed_at)
    .bind(row.is_inbox)
    .bind(row.sort_order)
    .bind(row.is_archived)
    .bind(&row.archived_at)
    .bind(&row.project_client_id)
    .bind(&row.goal_client_id)
    .bind(&ts)
    .bind(origin.device)
    .bind(user_id)
    .bind(client_id)
    .execute(&mut *conn)
    .await?;
    let event = if row.is_archived {
        SyncEventType::Archived
    } else {
        SyncEventType::Updated
    };
    finish(conn, user_id, client_id, event, origin).await
}

/// Tasks are deleted for good. The event keeps the last state, because phones decode it before deleting.
async fn remove(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    origin: Origin<'_>,
) -> Result<i64, AppError> {
    let (version, payload) = snapshot(conn, user_id, client_id).await?;
    let version = version + 1;
    sqlx::query("DELETE FROM tasks WHERE user_id = ? AND client_id = ?")
        .bind(user_id)
        .bind(client_id)
        .execute(&mut *conn)
        .await?;
    let event = SyncEventType::Deleted;
    crud::record(
        conn, user_id, origin, "task", client_id, event, version, &payload,
    )
    .await?;
    Ok(version)
}

async fn finish(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    event: SyncEventType,
    origin: Origin<'_>,
) -> Result<TaskRow, AppError> {
    let row = fetch(conn, user_id, client_id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crud::record(
        conn,
        user_id,
        origin,
        "task",
        client_id,
        event,
        row.version,
        &payload,
    )
    .await?;
    Ok(row)
}

/// Applies one pushed record. `body` is `None` for a deletion.
pub async fn apply_sync(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    exists: bool,
    body: Option<Value>,
    origin: Origin<'_>,
) -> Result<i64, AppError> {
    let Some(payload) = body else {
        return remove(conn, user_id, client_id, origin).await;
    };
    let body = TaskPatch {
        is_archived: Some(false),
        ..crate::sync::decode(payload)?
    };
    let asked = [
        body.project_client_id.clone().flatten(),
        body.goal_client_id.clone().flatten(),
    ];
    let row = if exists {
        update(conn, user_id, client_id, body, origin).await?
    } else {
        insert(conn, user_id, client_id, body, origin).await?
    };
    let kept = [&row.project_client_id, &row.goal_client_id];
    if asked
        .iter()
        .zip(kept)
        .any(|(a, k)| a.is_some() && k.is_none())
    {
        // The link pointed to something deleted. Tell the phone that it is gone.
        let (version, payload) = snapshot(conn, user_id, client_id).await?;
        let (origin, event) = (origin.side_effect(), SyncEventType::Updated);
        crud::record(
            conn, user_id, origin, "task", client_id, event, version, &payload,
        )
        .await?;
    }
    Ok(row.version)
}
