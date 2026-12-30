use crate::dto::{NoteCreate, NotePatch, NoteResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::NoteRow;
use crate::state::AppState;
use crate::util::{new_id, now};
use axum::extract::{Path, Query, State};
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde_json::json;

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, title, content, is_favorite, is_pinned, project_client_id, goal_client_id";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/notes", axum::routing::get(list).post(create))
        .route(
            "/notes/{id}",
            axum::routing::get(get_one).patch(patch).delete(delete),
        )
}

fn to_resp(r: NoteRow) -> NoteResponse {
    NoteResponse {
        id: r.client_id,
        title: r.title,
        content: r.content,
        is_favorite: r.is_favorite,
        is_pinned: r.is_pinned,
        is_archived: r.is_archived,
        project_client_id: r.project_client_id,
        goal_client_id: r.goal_client_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn fetch(state: &AppState, user_id: &str, client_id: &str) -> Result<NoteRow, AppError> {
    sqlx::query_as::<_, NoteRow>(&format!(
        "SELECT {COLS} FROM notes WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))
}

/// Version and sync payload of the entity as it stands inside a transaction.
pub(super) async fn snapshot(
    conn: &mut sqlx::SqliteConnection,
    user_id: &str,
    client_id: &str,
) -> Result<(i64, serde_json::Value), AppError> {
    let row = sqlx::query_as::<_, NoteRow>(&format!(
        "SELECT {COLS} FROM notes WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_one(conn)
    .await?;
    let version = row.version;
    Ok((
        version,
        serde_json::to_value(to_resp(row)).unwrap_or(json!({})),
    ))
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<NoteResponse>>, AppError> {
    let rows = sqlx::query_as::<_, NoteRow>(&format!(
        "SELECT {COLS} FROM notes WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY is_pinned DESC, created_at DESC LIMIT ? OFFSET ?"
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
    Json(body): Json<NoteCreate>,
) -> Result<Json<NoteResponse>, AppError> {
    let client_id = super::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO notes
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          title, content, is_favorite, is_pinned, project_client_id, goal_client_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(body.title.unwrap_or_default())
    .bind(&body.content)
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.is_pinned.unwrap_or(false))
    .bind(&body.project_client_id)
    .bind(&body.goal_client_id)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "note",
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
) -> Result<Json<NoteResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<NotePatch>,
) -> Result<Json<NoteResponse>, AppError> {
    let ts = now();
    sqlx::query(
        "UPDATE notes SET
            title = COALESCE(?, title),
            content = COALESCE(?, content),
            is_favorite = COALESCE(?, is_favorite),
            is_pinned = COALESCE(?, is_pinned),
            is_archived = COALESCE(?, is_archived),
            project_client_id = COALESCE(?, project_client_id),
            goal_client_id = COALESCE(?, goal_client_id),
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&body.title)
    .bind(&body.content)
    .bind(body.is_favorite)
    .bind(body.is_pinned)
    .bind(body.is_archived)
    .bind(&body.project_client_id)
    .bind(&body.goal_client_id)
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
        "note",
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
    let v = super::crud::archive(&state.pool, "notes", &user.id, &id, false).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "note",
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
    let body: NoteCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM notes WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if exists == 0 {
        let _ = create(
            State(state.clone()),
            user.clone(),
            Json(NoteCreate {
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
            Json(NotePatch {
                title: body.title,
                content: body.content,
                is_favorite: body.is_favorite,
                is_pinned: body.is_pinned,
                is_archived: Some(rec.is_archived),
                project_client_id: body.project_client_id,
                goal_client_id: body.goal_client_id,
            }),
        )
        .await?;
    }
    let row = fetch(state, &user.id, &rec.client_id).await?;
    Ok((MutationStatus::Accepted, row.version, 0))
}
