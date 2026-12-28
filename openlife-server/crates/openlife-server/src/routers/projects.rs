use crate::dto::{ProjectCreate, ProjectPatch, ProjectResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::ProjectRow;
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde_json::json;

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

async fn fetch(state: &AppState, user_id: &str, client_id: &str) -> Result<ProjectRow, AppError> {
    sqlx::query_as::<_, ProjectRow>(&format!(
        "SELECT {COLS} FROM projects WHERE user_id = ? AND client_id = ?"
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
    let client_id = super::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO projects
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          name, icon_name, color_name, notes, is_favorite, sort_order)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&body.name)
    .bind(&body.icon_name)
    .bind(&body.color_name)
    .bind(&body.notes)
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &client_id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "project",
        &client_id,
        SyncEventType::Created,
        1,
        &payload,
        "",
    )
    .await?;
    Ok(Json(to_resp(row)))
}

async fn get_one(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<ProjectResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<ProjectPatch>,
) -> Result<Json<ProjectResponse>, AppError> {
    let ts = now();
    sqlx::query(
        "UPDATE projects SET
            name = COALESCE(?, name),
            icon_name = COALESCE(?, icon_name),
            color_name = COALESCE(?, color_name),
            notes = COALESCE(?, notes),
            is_favorite = COALESCE(?, is_favorite),
            sort_order = COALESCE(?, sort_order),
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&body.name)
    .bind(&body.icon_name)
    .bind(&body.color_name)
    .bind(&body.notes)
    .bind(body.is_favorite)
    .bind(body.sort_order)
    .bind(body.is_archived)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &id).await?;
    let payload = serde_json::to_value(to_resp(row.clone())).unwrap_or(json!({}));
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "project",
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
    let v = super::crud::archive(&state.pool, "projects", &user.id, &id, false).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "project",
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
    let body: ProjectCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM projects WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if exists == 0 {
        let _ = create(
            State(state.clone()),
            user.clone(),
            Json(ProjectCreate {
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
            Json(ProjectPatch {
                name: Some(body.name),
                icon_name: body.icon_name,
                color_name: body.color_name,
                notes: body.notes,
                is_favorite: body.is_favorite,
                sort_order: body.sort_order,
                is_archived: Some(rec.is_archived),
            }),
        )
        .await?;
    }
    let row = fetch(state, &user.id, &rec.client_id).await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}
