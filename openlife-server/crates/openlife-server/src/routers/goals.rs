use crate::dto::{GoalCreate, GoalPatch, GoalProgressCreate, GoalProgressResponse, GoalResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::{GoalProgressRow, GoalRow};
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde_json::json;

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

async fn fetch(state: &AppState, user_id: &str, client_id: &str) -> Result<GoalRow, AppError> {
    sqlx::query_as::<_, GoalRow>(&format!(
        "SELECT {COLS} FROM goals WHERE user_id = ? AND client_id = ?"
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
) -> Result<Json<Vec<GoalResponse>>, AppError> {
    let rows = sqlx::query_as::<_, GoalRow>(&format!(
        "SELECT {COLS} FROM goals WHERE user_id = ? AND (? = 1 OR is_archived = 0)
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
    Json(body): Json<GoalCreate>,
) -> Result<Json<GoalResponse>, AppError> {
    let status = body.status.unwrap_or_else(|| "active".into());
    match status.as_str() {
        "active" | "completed" | "paused" | "cancelled" => {}
        _ => return Err(AppError::Validation("Невалідний статус цілі".into())),
    }
    let client_id = super::crud::client_id(body.client_id);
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
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&body.name)
    .bind(&body.notes)
    .bind(&body.icon_name)
    .bind(&body.color_name)
    .bind(&status)
    .bind(&body.start_date)
    .bind(&body.target_date)
    .bind(body.progress_type.unwrap_or_else(|| "tasks".into()))
    .bind(body.progress_start_value.unwrap_or(0.0))
    .bind(body.progress_target_value.unwrap_or(100.0))
    .bind(body.progress_current_value.unwrap_or(0.0))
    .bind(&body.progress_label)
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .bind(&body.project_client_id)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "goal",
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
) -> Result<Json<GoalResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<GoalPatch>,
) -> Result<Json<GoalResponse>, AppError> {
    if let Some(status) = &body.status {
        match status.as_str() {
            "active" | "completed" | "paused" | "cancelled" => {}
            _ => return Err(AppError::Validation("Невалідний статус цілі".into())),
        }
    }
    let ts = now();
    sqlx::query(
        "UPDATE goals SET
            name = COALESCE(?, name),
            notes = COALESCE(?, notes),
            icon_name = COALESCE(?, icon_name),
            color_name = COALESCE(?, color_name),
            status = COALESCE(?, status),
            start_date = COALESCE(?, start_date),
            target_date = COALESCE(?, target_date),
            progress_type = COALESCE(?, progress_type),
            progress_start_value = COALESCE(?, progress_start_value),
            progress_target_value = COALESCE(?, progress_target_value),
            progress_current_value = COALESCE(?, progress_current_value),
            progress_label = COALESCE(?, progress_label),
            is_favorite = COALESCE(?, is_favorite),
            sort_order = COALESCE(?, sort_order),
            is_archived = COALESCE(?, is_archived),
            project_client_id = COALESCE(?, project_client_id),
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&body.name)
    .bind(&body.notes)
    .bind(&body.icon_name)
    .bind(&body.color_name)
    .bind(&body.status)
    .bind(&body.start_date)
    .bind(&body.target_date)
    .bind(&body.progress_type)
    .bind(body.progress_start_value)
    .bind(body.progress_target_value)
    .bind(body.progress_current_value)
    .bind(&body.progress_label)
    .bind(body.is_favorite)
    .bind(body.sort_order)
    .bind(body.is_archived)
    .bind(&body.project_client_id)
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
        "goal",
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
    let v = super::crud::archive(&state.pool, "goals", &user.id, &id, false).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "goal",
        &id,
        SyncEventType::Archived,
        v,
        &json!({ "id": id }),
        "",
    )
    .await?;
    Ok(Json(json!({ "archived": true })))
}

async fn list_progress(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Vec<GoalProgressResponse>>, AppError> {
    let _ = fetch(&state, &user.id, &id).await?;
    let rows = sqlx::query_as::<_, GoalProgressRow>(&format!(
        "SELECT {PCOLS} FROM goal_progress_entries
         WHERE user_id = ? AND goal_client_id = ? AND is_archived = 0
         ORDER BY date DESC"
    ))
    .bind(&user.id)
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(progress_resp).collect()))
}

async fn add_progress(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<GoalProgressCreate>,
) -> Result<Json<GoalProgressResponse>, AppError> {
    let _ = fetch(&state, &user.id, &id).await?;
    let client_id = super::crud::client_id(body.client_id);
    let ts = now();
    let date = body.date.unwrap_or_else(|| ts.clone());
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
    .execute(&state.pool)
    .await?;
    sqlx::query(
        "UPDATE goals SET progress_current_value = ?, version = version + 1, updated_at = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(body.value)
    .bind(&ts)
    .bind(&user.id)
    .bind(&id)
    .execute(&state.pool)
    .await?;
    let row = sqlx::query_as::<_, GoalProgressRow>(&format!(
        "SELECT {PCOLS} FROM goal_progress_entries WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&user.id)
    .bind(&client_id)
    .fetch_one(&state.pool)
    .await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "goal_progress_entry",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(progress_resp(row.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(progress_resp(row)))
}

pub async fn upsert_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    _device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    let body: GoalCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM goals WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if exists == 0 {
        let _ = create(
            State(state.clone()),
            user.clone(),
            Json(GoalCreate {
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
            Json(GoalPatch {
                name: Some(body.name),
                notes: body.notes,
                icon_name: body.icon_name,
                color_name: body.color_name,
                status: body.status,
                start_date: body.start_date,
                target_date: body.target_date,
                progress_type: body.progress_type,
                progress_start_value: body.progress_start_value,
                progress_target_value: body.progress_target_value,
                progress_current_value: body.progress_current_value,
                progress_label: body.progress_label,
                is_favorite: body.is_favorite,
                sort_order: body.sort_order,
                is_archived: Some(rec.is_archived),
                project_client_id: body.project_client_id,
            }),
        )
        .await?;
    }
    let row = fetch(state, &user.id, &rec.client_id).await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}
