use crate::http::AppError;
use crate::sync::writer;
use crate::util::now;
use openlife_core::SyncEventType;
use serde_json::Value;
use sqlx::{Sqlite, SqliteConnection, SqlitePool, Transaction};

pub const MAX_NAME_CHARS: usize = 1000;

const TABLES: &[&str] = &[
    "projects",
    "goals",
    "goal_progress_entries",
    "habits",
    "habit_entries",
    "tasks",
    "notes",
    "channel_messages",
    "workspace_folders",
    "workspace_channels",
    "budget_books",
    "accounts",
    "categories",
    "transactions",
    "budgets",
];

fn table_ok(table: &str) -> Result<(), AppError> {
    if TABLES.contains(&table) {
        Ok(())
    } else {
        Err(AppError::Internal("unknown table".into()))
    }
}

pub async fn archive(
    pool: &SqlitePool,
    table: &str,
    user_id: &str,
    client_id: &str,
    hard: bool,
) -> Result<i64, AppError> {
    table_ok(table)?;
    if hard {
        let res = sqlx::query(&format!(
            "DELETE FROM {table} WHERE user_id = ? AND client_id = ?"
        ))
        .bind(user_id)
        .bind(client_id)
        .execute(pool)
        .await?;
        if res.rows_affected() == 0 {
            return Err(AppError::NotFound("Не знайдено".into()));
        }
        return Ok(0);
    }
    let ts = now();
    let res = sqlx::query(&format!(
        "UPDATE {table}
         SET is_archived = 1, archived_at = ?, version = version + 1, updated_at = ?
         WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&ts)
    .bind(&ts)
    .bind(user_id)
    .bind(client_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Не знайдено".into()));
    }
    let (v,): (i64,) = sqlx::query_as(&format!(
        "SELECT version FROM {table} WHERE user_id = ? AND client_id = ?"
    ))
    .bind(user_id)
    .bind(client_id)
    .fetch_one(pool)
    .await?;
    Ok(v)
}

pub fn client_id(given: Option<String>) -> String {
    openlife_core::ClientId::from_optional(given).0
}

/// Who makes a change, and how strict to be about it.
#[derive(Debug, Clone, Copy)]
pub struct Origin<'a> {
    pub device: Option<&'a str>,
    pub mutation_id: &'a str,
    /// Sync drops a link to a deleted project or goal and keeps the entity; REST answers 422.
    pub drop_broken_links: bool,
}

impl<'a> Origin<'a> {
    pub fn rest(device: Option<&'a str>) -> Self {
        Self {
            device,
            mutation_id: "",
            drop_broken_links: false,
        }
    }

    pub fn sync(device: &'a str, mutation_id: &'a str) -> Self {
        Self {
            device: Some(device),
            mutation_id,
            drop_broken_links: true,
        }
    }

    /// A follow-up change the phone did not ask for. Without a mutation id the phone gets it back on pull.
    pub fn side_effect(self) -> Self {
        Self {
            mutation_id: "",
            ..self
        }
    }
}

/// Takes the write lock up front, so a read inside the transaction cannot go stale before its write.
pub async fn begin(pool: &SqlitePool) -> Result<Transaction<'static, Sqlite>, AppError> {
    Ok(pool.begin_with("BEGIN IMMEDIATE").await?)
}

pub async fn record(
    conn: &mut SqliteConnection,
    user_id: &str,
    origin: Origin<'_>,
    entity: &str,
    client_id: &str,
    event: SyncEventType,
    version: i64,
    payload: &Value,
) -> Result<i64, AppError> {
    writer::record(
        conn,
        user_id,
        origin.device,
        entity,
        client_id,
        event,
        version,
        payload,
        origin.mutation_id,
    )
    .await
}

pub fn require_name(raw: Option<String>) -> Result<String, AppError> {
    let name = raw.unwrap_or_default().trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("Назва порожня".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::Validation(format!(
            "Назва довша за {MAX_NAME_CHARS} символів"
        )));
    }
    Ok(name)
}

/// `2026-12-31` or a full RFC 3339 time. An empty string means no date.
pub fn check_date(field: &str, value: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    else {
        return Ok(None);
    };
    let ok = chrono::NaiveDate::parse_from_str(&value, "%Y-%m-%d").is_ok()
        || chrono::DateTime::parse_from_rfc3339(&value).is_ok();
    if ok {
        Ok(Some(value))
    } else {
        Err(AppError::Validation(format!(
            "{field}: дата має бути у форматі РРРР-ММ-ДД або RFC 3339"
        )))
    }
}

/// Resolves a link to a live project or goal of the same user. An empty id means no link.
pub async fn check_link(
    conn: &mut SqliteConnection,
    table: &str,
    user_id: &str,
    link: Option<String>,
    origin: Origin<'_>,
) -> Result<Option<String>, AppError> {
    table_ok(table)?;
    let Some(link) = link.filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let found: Option<(i64,)> = sqlx::query_as(&format!(
        "SELECT 1 FROM {table} WHERE user_id = ? AND client_id = ? AND is_archived = 0"
    ))
    .bind(user_id)
    .bind(&link)
    .fetch_optional(conn)
    .await?;
    if found.is_some() {
        return Ok(Some(link));
    }
    if origin.drop_broken_links {
        return Ok(None);
    }
    let what = if table == "goals" {
        "Ціль"
    } else {
        "Проєкт"
    };
    Err(AppError::Validation(format!("{what} {link} не знайдено")))
}

/// After a project or goal is deleted its tasks, goals, habits and notes stay, without the link.
pub async fn unlink(
    conn: &mut SqliteConnection,
    user_id: &str,
    column: &str,
    target_id: &str,
    origin: Origin<'_>,
) -> Result<(), AppError> {
    let origin = origin.side_effect();
    let linked: &[(&str, &str)] = match column {
        "project_client_id" => &[
            ("goals", "goal"),
            ("tasks", "task"),
            ("habits", "habit"),
            ("notes", "note"),
        ],
        "goal_client_id" => &[("tasks", "task"), ("habits", "habit"), ("notes", "note")],
        _ => return Err(AppError::Internal("unknown link".into())),
    };
    for (table, entity) in linked {
        let ids: Vec<(String,)> = sqlx::query_as(&format!(
            "SELECT client_id FROM {table} WHERE user_id = ? AND {column} = ?"
        ))
        .bind(user_id)
        .bind(target_id)
        .fetch_all(&mut *conn)
        .await?;
        for (client_id,) in ids {
            sqlx::query(&format!(
                "UPDATE {table}
                 SET {column} = NULL, version = version + 1, updated_at = ?, updated_by_device_id = ?
                 WHERE user_id = ? AND client_id = ?"
            ))
            .bind(now())
            .bind(origin.device)
            .bind(user_id)
            .bind(&client_id)
            .execute(&mut *conn)
            .await?;
            let (version, payload) = match *entity {
                "goal" => super::goals::snapshot(conn, user_id, &client_id).await?,
                "task" => super::tasks::snapshot(conn, user_id, &client_id).await?,
                "habit" => super::habits::snapshot(conn, user_id, &client_id).await?,
                _ => super::notes::snapshot(conn, user_id, &client_id).await?,
            };
            record(
                conn,
                user_id,
                origin,
                entity,
                &client_id,
                SyncEventType::Updated,
                version,
                &payload,
            )
            .await?;
        }
    }
    Ok(())
}
