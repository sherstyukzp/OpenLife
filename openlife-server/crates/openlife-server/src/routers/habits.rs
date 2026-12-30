use crate::dto::{HabitCreate, HabitEntryResponse, HabitLogCreate, HabitPatch, HabitResponse};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::{HabitEntryRow, HabitRow};
use crate::state::AppState;
use crate::util::{day_from_rfc3339, new_id, now};
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde::Deserialize;
use serde_json::json;

const COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, icon_name, color_name, notes, frequency_type, frequency_days, frequency_month_days, frequency_interval, goal_enabled, goal_count, goal_unit, end_condition, end_date, end_streak, end_total_completions, end_total_sum, start_date, reminder_time, is_favorite, sort_order, project_client_id, goal_client_id";
const ECOLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, habit_client_id, date, day, is_completed, entry_status, value";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/habits/today", get(today))
        .route("/habits/{id}/log", post(log))
        .route("/habits/{id}/entries", get(entries))
        .route("/habits", get(list).post(create))
        .route("/habits/{id}", get(get_one).patch(patch).delete(delete))
}

fn to_resp(r: HabitRow) -> HabitResponse {
    HabitResponse {
        id: r.client_id,
        name: r.name,
        icon_name: r.icon_name,
        color_name: r.color_name,
        notes: r.notes,
        frequency_type: r.frequency_type,
        frequency_days: r.frequency_days,
        frequency_month_days: r.frequency_month_days,
        frequency_interval: r.frequency_interval,
        goal_enabled: r.goal_enabled,
        goal_count: r.goal_count,
        goal_unit: r.goal_unit,
        end_condition: r.end_condition,
        end_date: r.end_date,
        end_streak: r.end_streak,
        end_total_completions: r.end_total_completions,
        end_total_sum: r.end_total_sum,
        start_date: r.start_date,
        reminder_time: r.reminder_time,
        is_favorite: r.is_favorite,
        sort_order: r.sort_order,
        is_archived: r.is_archived,
        project_client_id: r.project_client_id,
        goal_client_id: r.goal_client_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn entry_resp(r: HabitEntryRow) -> HabitEntryResponse {
    HabitEntryResponse {
        id: r.client_id,
        habit_client_id: r.habit_client_id,
        date: r.date,
        is_completed: r.is_completed,
        entry_status: r.entry_status,
        value: r.value,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn fetch(state: &AppState, user_id: &str, client_id: &str) -> Result<HabitRow, AppError> {
    sqlx::query_as::<_, HabitRow>(&format!(
        "SELECT {COLS} FROM habits WHERE user_id = ? AND client_id = ?"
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
    let row = sqlx::query_as::<_, HabitRow>(&format!(
        "SELECT {COLS} FROM habits WHERE user_id = ? AND client_id = ?"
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
) -> Result<Json<Vec<HabitResponse>>, AppError> {
    let rows = sqlx::query_as::<_, HabitRow>(&format!(
        "SELECT {COLS} FROM habits WHERE user_id = ? AND (? = 1 OR is_archived = 0)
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

async fn today(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<HabitResponse>>, AppError> {
    list(
        State(state),
        user,
        Query(ListQuery {
            skip: 0,
            limit: 1000,
            archived: false,
        }),
    )
    .await
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<HabitCreate>,
) -> Result<Json<HabitResponse>, AppError> {
    let client_id = super::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO habits
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          name, icon_name, color_name, notes, frequency_type, frequency_days, frequency_month_days, frequency_interval,
          goal_enabled, goal_count, goal_unit, end_condition, end_date, end_streak, end_total_completions, end_total_sum,
          start_date, reminder_time, is_favorite, sort_order, project_client_id, goal_client_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
    .bind(body.frequency_type.unwrap_or_else(|| "weekly".into()))
    .bind(&body.frequency_days)
    .bind(&body.frequency_month_days)
    .bind(body.frequency_interval.unwrap_or(1))
    .bind(body.goal_enabled.unwrap_or(false))
    .bind(body.goal_count.unwrap_or(1.0))
    .bind(body.goal_unit.unwrap_or_else(|| "times".into()))
    .bind(body.end_condition.unwrap_or_else(|| "never".into()))
    .bind(&body.end_date)
    .bind(body.end_streak)
    .bind(body.end_total_completions)
    .bind(body.end_total_sum)
    .bind(&body.start_date)
    .bind(&body.reminder_time)
    .bind(body.is_favorite.unwrap_or(false))
    .bind(body.sort_order.unwrap_or(0))
    .bind(&body.project_client_id)
    .bind(&body.goal_client_id)
    .execute(&state.pool)
    .await?;
    let row = fetch(&state, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "habit",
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
) -> Result<Json<HabitResponse>, AppError> {
    Ok(Json(to_resp(fetch(&state, &user.id, &id).await?)))
}

async fn patch(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<HabitPatch>,
) -> Result<Json<HabitResponse>, AppError> {
    let ts = now();
    sqlx::query(
        "UPDATE habits SET
            name = COALESCE(?, name),
            icon_name = COALESCE(?, icon_name),
            color_name = COALESCE(?, color_name),
            notes = COALESCE(?, notes),
            frequency_type = COALESCE(?, frequency_type),
            frequency_days = COALESCE(?, frequency_days),
            frequency_month_days = COALESCE(?, frequency_month_days),
            frequency_interval = COALESCE(?, frequency_interval),
            goal_enabled = COALESCE(?, goal_enabled),
            goal_count = COALESCE(?, goal_count),
            goal_unit = COALESCE(?, goal_unit),
            end_condition = COALESCE(?, end_condition),
            end_date = COALESCE(?, end_date),
            end_streak = COALESCE(?, end_streak),
            end_total_completions = COALESCE(?, end_total_completions),
            end_total_sum = COALESCE(?, end_total_sum),
            start_date = COALESCE(?, start_date),
            reminder_time = COALESCE(?, reminder_time),
            is_favorite = COALESCE(?, is_favorite),
            sort_order = COALESCE(?, sort_order),
            is_archived = COALESCE(?, is_archived),
            project_client_id = COALESCE(?, project_client_id),
            goal_client_id = COALESCE(?, goal_client_id),
            version = version + 1, updated_at = ?, updated_by_device_id = ?
         WHERE user_id = ? AND client_id = ?",
    )
    .bind(&body.name)
    .bind(&body.icon_name)
    .bind(&body.color_name)
    .bind(&body.notes)
    .bind(&body.frequency_type)
    .bind(&body.frequency_days)
    .bind(&body.frequency_month_days)
    .bind(body.frequency_interval)
    .bind(body.goal_enabled)
    .bind(body.goal_count)
    .bind(&body.goal_unit)
    .bind(&body.end_condition)
    .bind(&body.end_date)
    .bind(body.end_streak)
    .bind(body.end_total_completions)
    .bind(body.end_total_sum)
    .bind(&body.start_date)
    .bind(&body.reminder_time)
    .bind(body.is_favorite)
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
    let row = fetch(&state, &user.id, &id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "habit",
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
    let v = super::crud::archive(&state.pool, "habits", &user.id, &id, false).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "habit",
        &id,
        SyncEventType::Archived,
        v,
        &json!({ "id": id }),
        "",
    )
    .await?;
    Ok(Json(json!({ "archived": true })))
}

#[derive(Debug, Deserialize)]
struct EntryRange {
    from: Option<String>,
    to: Option<String>,
}

async fn entries(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Query(range): Query<EntryRange>,
) -> Result<Json<Vec<HabitEntryResponse>>, AppError> {
    let _ = fetch(&state, &user.id, &id).await?;
    let rows = sqlx::query_as::<_, HabitEntryRow>(&format!(
        "SELECT {ECOLS} FROM habit_entries
         WHERE user_id = ? AND habit_client_id = ? AND is_archived = 0
           AND (? IS NULL OR day >= ?)
           AND (? IS NULL OR day <= ?)
         ORDER BY day DESC"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&range.from)
    .bind(&range.from)
    .bind(&range.to)
    .bind(&range.to)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(entry_resp).collect()))
}

async fn log(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<HabitLogCreate>,
) -> Result<Json<HabitEntryResponse>, AppError> {
    let _ = fetch(&state, &user.id, &id).await?;
    let ts = now();
    let date = body.date.unwrap_or_else(|| ts.clone());
    let day = day_from_rfc3339(&date);
    let status = body.entry_status.unwrap_or_else(|| "completed".into());
    let completed = body.is_completed.unwrap_or(status == "completed");
    let existing: Option<(String,)> = sqlx::query_as(
        "SELECT client_id FROM habit_entries
         WHERE user_id = ? AND habit_client_id = ? AND day = ? AND is_archived = 0",
    )
    .bind(&user.id)
    .bind(&id)
    .bind(&day)
    .fetch_optional(&state.pool)
    .await?;
    let client_id = if let Some((cid,)) = existing {
        sqlx::query(
            "UPDATE habit_entries SET is_completed = ?, entry_status = ?, value = ?, date = ?,
             version = version + 1, updated_at = ?
             WHERE user_id = ? AND client_id = ?",
        )
        .bind(completed)
        .bind(&status)
        .bind(body.value)
        .bind(&date)
        .bind(&ts)
        .bind(&user.id)
        .bind(&cid)
        .execute(&state.pool)
        .await?;
        cid
    } else {
        let cid = super::crud::client_id(body.client_id);
        sqlx::query(
            "INSERT INTO habit_entries
             (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
              habit_client_id, date, day, is_completed, entry_status, value)
             VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(&cid)
        .bind(&user.id)
        .bind(&ts)
        .bind(&ts)
        .bind(&user.device_id)
        .bind(&id)
        .bind(&date)
        .bind(&day)
        .bind(completed)
        .bind(&status)
        .bind(body.value)
        .execute(&state.pool)
        .await?;
        cid
    };
    let row = sqlx::query_as::<_, HabitEntryRow>(&format!(
        "SELECT {ECOLS} FROM habit_entries WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&user.id)
    .bind(&client_id)
    .fetch_one(&state.pool)
    .await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "habit_entry",
        &client_id,
        SyncEventType::Updated,
        row.version,
        &serde_json::to_value(entry_resp(row.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(entry_resp(row)))
}

pub async fn upsert_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    _device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    let body: HabitCreate = serde_json::from_value(rec.payload.clone())
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM habits WHERE user_id = ? AND client_id = ?",
    )
    .bind(&user.id)
    .bind(&rec.client_id)
    .fetch_one(&state.pool)
    .await?;
    if exists == 0 {
        let _ = create(
            State(state.clone()),
            user.clone(),
            Json(HabitCreate {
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
            Json(HabitPatch {
                name: Some(body.name),
                icon_name: body.icon_name,
                color_name: body.color_name,
                notes: body.notes,
                frequency_type: body.frequency_type,
                frequency_days: body.frequency_days,
                frequency_month_days: body.frequency_month_days,
                frequency_interval: body.frequency_interval,
                goal_enabled: body.goal_enabled,
                goal_count: body.goal_count,
                goal_unit: body.goal_unit,
                end_condition: body.end_condition,
                end_date: body.end_date,
                end_streak: body.end_streak,
                end_total_completions: body.end_total_completions,
                end_total_sum: body.end_total_sum,
                start_date: body.start_date,
                reminder_time: body.reminder_time,
                is_favorite: body.is_favorite,
                sort_order: body.sort_order,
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
