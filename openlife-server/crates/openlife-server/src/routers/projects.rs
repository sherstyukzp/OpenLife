use crate::dto::{ProjectCreate, ProjectPatch, ProjectResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::ProjectRow;
use crate::routers::crud::{self, Origin};
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::{Json, Router};
use openlife_core::SyncEventType;
use serde_json::{json, Value};
use sqlx::SqliteConnection;

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, icon_name, color_name, notes, is_favorite, sort_order";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects", axum::routing::get(list).post(create))
        .route(
            "/projects/{id}",
            axum::routing::get(get_one).patch(patch).delete(delete),
        )
}

fn to_resp(r: ProjectRow) -> ProjectResponse {
    ProjectResponse {
        id: r.client_id,
        name: r.name,
        icon_name: r.icon_name,
        color_name: r.color_name,
        notes: r.notes,
        is_favorite: r.is_favorite,
        sort_order: r.sort_order,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn fetch(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
) -> Result<ProjectRow, AppError> {
    sqlx::query_as::<_, ProjectRow>(&format!(
        "SELECT {COLS} FROM projects WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<ProjectResponse>>, AppError> {
    let rows = sqlx::query_as::<_, ProjectRow>(&format!(
        "SELECT {COLS} FROM projects WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY sort_order, created_at LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(to_resp).collect()))
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<ProjectCreate>,
) -> Result<Json<ProjectResponse>, AppError> {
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
) -> Result<Json<ProjectResponse>, AppError> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(to_resp(fetch(&mut conn, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<ProjectPatch>,
) -> Result<Json<ProjectResponse>, AppError> {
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

fn archived() -> ProjectPatch {
    ProjectPatch {
        is_archived: Some(true),
        ..Default::default()
    }
}

async fn insert(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: ProjectPatch,
    origin: Origin<'_>,
) -> Result<ProjectRow, AppError> {
    let ts = now();
    sqlx::query(
        "INSERT INTO projects
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          name, icon_name, color_name, notes, is_favorite, sort_order)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(client_id)
    .bind(user_id)
    .bind(&ts)
    .bind(&ts)
    .bind(origin.device)
    .bind(crud::require_name(body.name)?)
    .bind(body.icon_name.flatten())
    .bind(body.color_name.flatten())
    .bind(body.notes.flatten())
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .execute(&mut *conn)
    .await?;
    finish(conn, user_id, client_id, SyncEventType::Created, origin).await
}

async fn update(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    body: ProjectPatch,
    origin: Origin<'_>,
) -> Result<ProjectRow, AppError> {
    let mut row = fetch(conn, user_id, client_id).await?;
    let was_archived = row.is_archived;
    if body.name.is_some() {
        row.name = crud::require_name(body.name)?;
    }
    if let Some(v) = body.icon_name {
        row.icon_name = v;
    }
    if let Some(v) = body.color_name {
        row.color_name = v;
    }
    if let Some(v) = body.notes {
        row.notes = v;
    }
    row.is_favorite = body.is_favorite.unwrap_or(row.is_favorite);
    row.sort_order = body.sort_order.unwrap_or(row.sort_order);
    row.is_archived = body.is_archived.unwrap_or(row.is_archived);
    let ts = now();
    if row.is_archived != was_archived {
        row.archived_at = row.is_archived.then(|| ts.clone());
    }
    sqlx::query(
        "UPDATE projects SET
            name = ?, icon_name = ?, color_name = ?, notes = ?, is_favorite = ?, sort_order = ?,
            is_archived = ?, archived_at = ?,
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&row.name)
    .bind(&row.icon_name)
    .bind(&row.color_name)
    .bind(&row.notes)
    .bind(row.is_favorite)
    .bind(row.sort_order)
    .bind(row.is_archived)
    .bind(&row.archived_at)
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
        crud::unlink(conn, user_id, "project_client_id", client_id, origin).await?;
    }
    finish(conn, user_id, client_id, event, origin).await
}

async fn finish(
    conn: &mut SqliteConnection,
    user_id: &str,
    client_id: &str,
    event: SyncEventType,
    origin: Origin<'_>,
) -> Result<ProjectRow, AppError> {
    let row = fetch(conn, user_id, client_id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crud::record(
        conn,
        user_id,
        origin,
        "project",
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
        Some(payload) => ProjectPatch {
            is_archived: Some(false),
            ..crate::sync::decode(payload)?
        },
        None => archived(),
    };
    let row = if exists {
        update(conn, user_id, client_id, body, origin).await?
    } else {
        insert(conn, user_id, client_id, body, origin).await?
    };
    Ok(row.version)
}
