use crate::dto::{GoalCreate, GoalPatch, GoalProgressCreate, GoalProgressResponse, GoalResponse};
use crate::extractors::AuthUser;
use crate::http::AppError;
use crate::models::{GoalProgressRow, GoalRow};
use crate::routers::crud::{self, Origin};
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use openlife_core::SyncEventType;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::SqliteConnection;
use std::collections::HashMap;

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, notes, icon_name, color_name, status, start_date, target_date, progress_type, progress_start_value, progress_target_value, progress_current_value, progress_label, is_favorite, sort_order, project_client_id";
const PCOLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, goal_client_id, date, value, note";

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/goals/{id}/progress",
            get(list_progress).post(add_progress),
        )
        .route("/goals", get(list).post(create))
        .route("/goals/{id}", get(get_one).patch(patch).delete(delete))
}

fn to_resp(r: GoalRow) -> GoalResponse {
    GoalResponse {
        id: r.client_id,
        name: r.name,
        notes: r.notes,
        icon_name: r.icon_name,
        color_name: r.color_name,
        status: r.status,
        start_date: r.start_date,
        target_date: r.target_date,
        progress_type: r.progress_type,
        progress_start_value: r.progress_start_value,
        progress_target_value: r.progress_target_value,
        progress_current_value: r.progress_current_value,
        progress_label: r.progress_label,
        is_favorite: r.is_favorite,
        sort_order: r.sort_order,
        is_archived: r.is_archived,
        project_client_id: r.project_client_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn progress_resp(r: GoalProgressRow) -> GoalProgressResponse {
    GoalProgressResponse {
        id: r.client_id,
        goal_client_id: r.goal_client_id,
        value: r.value,
        note: r.note,
        date: r.date,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn fetch(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
) -> Result<GoalRow, AppError> {
    let row = sqlx::query_as::<_, GoalRow>(&format!(
        "SELECT {COLS} FROM goals WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    let mut rows = [row];
    count_tasks(conn, user_id, &mut rows).await?;
    let [row] = rows;
    Ok(row)
}

/// Goals of type `tasks` take their progress from the linked tasks. Without tasks the stored value stays.
async fn count_tasks(
    conn: &mut SqliteConnection,
    user_id: &str,
    rows: &mut [GoalRow],
) -> Result<(), AppError> {
    let only = match rows {
        [one] => Some(one.client_id.clone()),
        _ => None,
    };
    let counts: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT goal_client_id, COUNT(*), COUNT(completed_at) FROM tasks
         WHERE user_id = ? AND is_archived = 0 AND goal_client_id IS NOT NULL
           AND (? IS NULL OR goal_client_id = ?)
         GROUP BY goal_client_id",
    )
    .bind(user_id)
    .bind(&only)
    .bind(&only)
    .fetch_all(conn)
    .await?;
    let counts: HashMap<_, _> = counts
        .into_iter()
        .map(|(id, all, done)| (id, (all, done)))
        .collect();
    for row in rows.iter_mut().filter(|r| r.progress_type == "tasks") {
        if let Some((all, done)) = counts.get(&row.client_id) {
            let span = row.progress_target_value - row.progress_start_value;
            row.progress_current_value =
                row.progress_start_value + span * (*done as f64) / (*all as f64);
        }
    }
    Ok(())
}

/// Version and sync payload of the goal as it stands inside a transaction.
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
struct GoalListQuery {
    #[serde(default)]
    skip: i64,
    #[serde(default = "crate::http::default_limit")]
    limit: i64,
    #[serde(default)]
    archived: bool,
    project_client_id: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<GoalListQuery>,
) -> Result<Json<Vec<GoalResponse>>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let mut rows = sqlx::query_as::<_, GoalRow>(&format!(
        "SELECT {COLS} FROM goals
         WHERE user_id = ? AND (? OR is_archived = 0)
           AND (? IS NULL OR project_client_id = ?)
         ORDER BY sort_order, created_at LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.archived)
    .bind(&q.project_client_id)
    .bind(&q.project_client_id)
    .bind(q.limit.clamp(1, 1000))
    .bind(q.skip.max(0))
    .fetch_all(&mut *conn)
    .await?;
    count_tasks(&mut conn, &user.id, &mut rows).await?;
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<GoalCreate>,
) -> Result<Json<GoalResponse>, AppError> {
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
) -> Result<Json<GoalResponse>, AppError> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(to_resp(fetch(&mut conn, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<GoalPatch>,
) -> Result<Json<GoalResponse>, AppError> {
    let mut tx = crud::begin(&state.pool).await?;
    let origin = Origin::rest(user.device_id.as_deref());
    let row = update(&mut tx, &user.id, &id, body, origin).await?;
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
    update(&mut tx, &user.id, &id, archived(), origin).await?;
    tx.commit().await?;
    Ok(Json(json!({ "archived": true })))
}

fn archived() -> GoalPatch {
    GoalPatch {
        is_archived: Some(true),
        ..Default::default()
    }
}

fn check_status(status: String) -> Result<String, AppError> {
    match status.as_str() {
        "active" | "completed" | "paused" | "cancelled" => Ok(status),
        _ => Err(AppError::Validation("Невалідний статус цілі".into())),
    }
}

async fn insert(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: GoalPatch,
    origin: Origin<'_>,
) -> Result<GoalRow, AppError> {
    let project = crud::check_link(
        conn,
        "projects",
        user_id,
        body.project_client_id.flatten(),
        origin,
    )
    .await?;
    let ts = now();
    sqlx::query(
        "INSERT INTO goals
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          name, notes, icon_name, color_name, status, start_date, target_date, progress_type,
          progress_start_value, progress_target_value, progress_current_value, progress_label,
          is_favorite, sort_order, project_client_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(client_id)
    .bind(user_id)
    .bind(&ts)
    .bind(&ts)
    .bind(origin.device)
    .bind(crud::require_name(body.name)?)
    .bind(body.notes.flatten())
    .bind(body.icon_name.flatten())
    .bind(body.color_name.flatten())
    .bind(check_status(body.status.unwrap_or_else(|| "active".into()))?)
    .bind(crud::check_date("start_date", body.start_date.flatten())?)
    .bind(crud::check_date("target_date", body.target_date.flatten())?)
    .bind(body.progress_type.unwrap_or_else(|| "tasks".into()))
    .bind(body.progress_start_value.unwrap_or(0.0))
    .bind(body.progress_target_value.unwrap_or(100.0))
    .bind(body.progress_current_value.unwrap_or(0.0))
    .bind(body.progress_label.flatten())
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .bind(project)
    .execute(&mut *conn)
    .await?;
    finish(conn, user_id, client_id, SyncEventType::Created, origin).await
}

async fn update(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: GoalPatch,
    origin: Origin<'_>,
) -> Result<GoalRow, AppError> {
    let mut row = fetch(conn, user_id, client_id).await?;
    let was_archived = row.is_archived;
    if body.name.is_some() {
        row.name = crud::require_name(body.name)?;
    }
    if let Some(v) = body.notes {
        row.notes = v;
    }
    if let Some(v) = body.icon_name {
        row.icon_name = v;
    }
    if let Some(v) = body.color_name {
        row.color_name = v;
    }
    if let Some(v) = body.status {
        row.status = check_status(v)?;
    }
    if let Some(v) = body.start_date {
        row.start_date = crud::check_date("start_date", v)?;
    }
    if let Some(v) = body.target_date {
        row.target_date = crud::check_date("target_date", v)?;
    }
    if let Some(v) = body.progress_label {
        row.progress_label = v;
    }
    if let Some(v) = body.project_client_id {
        row.project_client_id = crud::check_link(conn, "projects", user_id, v, origin).await?;
    }
    row.progress_type = body.progress_type.unwrap_or(row.progress_type);
    row.progress_start_value = body
        .progress_start_value
        .unwrap_or(row.progress_start_value);
    row.progress_target_value = body
        .progress_target_value
        .unwrap_or(row.progress_target_value);
    row.is_favorite = body.is_favorite.unwrap_or(row.is_favorite);
    row.sort_order = body.sort_order.unwrap_or(row.sort_order);
    row.is_archived = body.is_archived.unwrap_or(row.is_archived);
    let ts = now();
    if row.is_archived != was_archived {
        row.archived_at = row.is_archived.then(|| ts.clone());
    }
    sqlx::query(
        "UPDATE goals SET
            name = ?, notes = ?, icon_name = ?, color_name = ?, status = ?, start_date = ?, target_date = ?,
            progress_type = ?, progress_start_value = ?, progress_target_value = ?,
            progress_current_value = COALESCE(?, progress_current_value), progress_label = ?,
            is_favorite = ?, sort_order = ?, is_archived = ?, archived_at = ?, project_client_id = ?,
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&row.name)
    .bind(&row.notes)
    .bind(&row.icon_name)
    .bind(&row.color_name)
    .bind(&row.status)
    .bind(&row.start_date)
    .bind(&row.target_date)
    .bind(&row.progress_type)
    .bind(row.progress_start_value)
    .bind(row.progress_target_value)
    .bind(body.progress_current_value)
    .bind(&row.progress_label)
    .bind(row.is_favorite)
    .bind(row.sort_order)
    .bind(row.is_archived)
    .bind(&row.archived_at)
    .bind(&row.project_client_id)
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
    if row.is_archived && !was_archived {
        crud::unlink(conn, user_id, "goal_client_id", client_id, origin).await?;
    }
    finish(conn, user_id, client_id, event, origin).await
}

async fn finish(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    event: SyncEventType,
    origin: Origin<'_>,
) -> Result<GoalRow, AppError> {
    let row = fetch(conn, user_id, client_id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crud::record(
        conn,
        user_id,
        origin,
        "goal",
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
    let body = match body {
        Some(payload) => GoalPatch {
            is_archived: Some(false),
            ..crate::sync::decode(payload)?
        },
        None => archived(),
    };
    let asked = [body.project_client_id.clone().flatten()];
    let row = if exists {
        update(conn, user_id, client_id, body, origin).await?
    } else {
        insert(conn, user_id, client_id, body, origin).await?
    };
    let kept = [&row.project_client_id];
    if asked
        .iter()
        .zip(kept)
        .any(|(a, k)| a.is_some() && k.is_none())
    {
        // The link pointed to something deleted. Tell the phone that it is gone.
        let (version, payload) = snapshot(conn, user_id, client_id).await?;
        let (origin, event) = (origin.side_effect(), SyncEventType::Updated);
        crud::record(
            conn, user_id, origin, "goal", client_id, event, version, &payload,
        )
        .await?;
    }
    Ok(row.version)
}

async fn list_progress(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Vec<GoalProgressResponse>>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let _ = fetch(&mut conn, &user.id, &id).await?;
    let rows = sqlx::query_as::<_, GoalProgressRow>(&format!(
        "SELECT {PCOLS} FROM goal_progress_entries
         WHERE user_id = ? AND goal_client_id = ? AND is_archived = 0
         ORDER BY date DESC"
    ))
    .bind(&user.id)
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(rows.into_iter().map(progress_resp).collect()))
}

async fn add_progress(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<GoalProgressCreate>,
) -> Result<Json<GoalProgressResponse>, AppError> {
    let mut tx = crud::begin(&state.pool).await?;
    let origin = Origin::rest(user.device_id.as_deref());
    let _ = fetch(&mut tx, &user.id, &id).await?;
    let date = crud::check_date("date", body.date)?;
    let client_id = crud::client_id(body.client_id);
    let ts = now();
    let date = date.unwrap_or_else(|| ts.clone());
    sqlx::query(
        "INSERT INTO goal_progress_entries
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          goal_client_id, date, value, note)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&id)
    .bind(&date)
    .bind(body.value)
    .bind(&body.note)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE goals SET progress_current_value = ?, version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(body.value)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&user.id)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    let row = sqlx::query_as::<_, GoalProgressRow>(&format!(
        "SELECT {PCOLS} FROM goal_progress_entries WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&user.id)
    .bind(&client_id)
    .fetch_one(&mut *tx)
    .await?;
    crud::record(
        &mut tx,
        &user.id,
        origin,
        "goal_progress_entry",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(progress_resp(row.clone())).unwrap_or(json!({})),
    )
    .await?;
    finish(&mut tx, &user.id, &id, SyncEventType::Updated, origin).await?;
    tx.commit().await?;
    Ok(Json(progress_resp(row)))
}
