use crate::http::AppError;
use crate::util::now;
use sqlx::SqlitePool;

const TABLES: &[&str] = &[
    "projects",
    "goals",
    "goal_progress_entries",
    "habits",
    "habit_entries",
    "tasks",
    "notes",
    "channel_messages",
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
