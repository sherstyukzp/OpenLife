//! Finance module. MoneyOk invariants, applied in Rust (not SQL triggers).

use crate::dto::{
    AccountCreate, AccountPatch, AccountResponse, BookCreate, BookPatch, BookResponse, BookSummary,
    BudgetCreate, BudgetPatch, BudgetResponse, CategoryCreate, CategoryPatch, CategoryResponse,
    TxnCreate, TxnPatch, TxnResponse,
};
use crate::extractors::AuthUser;
use crate::http::{AppError, ListQuery};
use crate::models::{AccountRow, BookRow, BudgetRow, CategoryRow, TxnRow};
use crate::state::AppState;
use crate::util::{new_id, now, today_utc};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use openlife_core::{MutationStatus, PushRecord, SyncEventType};
use serde::Deserialize;
use serde_json::json;
use sqlx::{Sqlite, Transaction};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/finance/books/{id}/summary", get(book_summary))
        .route("/finance/books", get(list_books).post(create_book))
        .route(
            "/finance/books/{id}",
            get(get_book).patch(patch_book).delete(delete_book),
        )
        .route("/finance/accounts", get(list_accounts).post(create_account))
        .route(
            "/finance/accounts/{id}",
            get(get_account).patch(patch_account).delete(delete_account),
        )
        .route(
            "/finance/categories",
            get(list_categories).post(create_category),
        )
        .route(
            "/finance/categories/{id}",
            get(get_category)
                .patch(patch_category)
                .delete(delete_category),
        )
        .route("/finance/transactions", get(list_txns).post(create_txn))
        .route(
            "/finance/transactions/{id}",
            get(get_txn).patch(patch_txn).delete(delete_txn),
        )
        .route("/finance/budgets", get(list_budgets).post(create_budget))
        .route(
            "/finance/budgets/{id}",
            get(get_budget).patch(patch_budget).delete(delete_budget),
        )
}

const BOOK_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, is_default";
const ACC_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, budget_book_id, name, type, currency, initial_balance, current_balance";
const CAT_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, budget_book_id, name, kind, icon, color";
const TXN_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, budget_book_id, account_id, category_id, type, amount_minor, currency, note, transaction_date, transfer_account_id";
const BUD_COLS: &str = "id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, budget_book_id, category_id, name, amount_limit, period_type, start_date, end_date";

pub async fn insert_default_book(
    tx: &mut Transaction<'_, Sqlite>,
    user_id: &str,
) -> Result<(), AppError> {
    let ts = now();
    sqlx::query(
        "INSERT INTO budget_books
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, is_default)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, NULL, 'Personal', 1)",
    )
    .bind(new_id())
    .bind(new_id())
    .bind(user_id)
    .bind(&ts)
    .bind(&ts)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn book_resp(r: BookRow) -> BookResponse {
    BookResponse {
        id: r.client_id,
        name: r.name,
        is_default: r.is_default,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn acc_resp(r: AccountRow, book_client: String) -> AccountResponse {
    AccountResponse {
        id: r.client_id,
        budget_book_id: book_client,
        name: r.name,
        account_type: r.account_type,
        currency: r.currency,
        initial_balance: r.initial_balance,
        current_balance: r.current_balance,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn cat_resp(r: CategoryRow, book_client: String) -> CategoryResponse {
    CategoryResponse {
        id: r.client_id,
        budget_book_id: book_client,
        name: r.name,
        kind: r.kind,
        icon: r.icon,
        color: r.color,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn txn_resp(
    r: TxnRow,
    book_client: String,
    account_client: String,
    category_client: Option<String>,
    transfer_client: Option<String>,
) -> TxnResponse {
    TxnResponse {
        id: r.client_id,
        budget_book_id: book_client,
        account_id: account_client,
        category_id: category_client,
        txn_type: r.txn_type,
        amount_minor: r.amount_minor,
        currency: r.currency,
        note: r.note,
        transaction_date: r.transaction_date,
        transfer_account_id: transfer_client,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn bud_resp(r: BudgetRow, book_client: String, cat_client: String) -> BudgetResponse {
    BudgetResponse {
        id: r.client_id,
        budget_book_id: book_client,
        category_id: cat_client,
        name: r.name,
        amount_limit: r.amount_limit,
        period_type: r.period_type,
        start_date: r.start_date,
        end_date: r.end_date,
        is_archived: r.is_archived,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn book_by_client(
    pool: &sqlx::SqlitePool,
    user_id: &str,
    client_or_id: &str,
) -> Result<BookRow, AppError> {
    sqlx::query_as::<_, BookRow>(&format!(
        "SELECT {BOOK_COLS} FROM budget_books WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(user_id)
    .bind(client_or_id)
    .bind(client_or_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Книгу не знайдено".into()))
}

async fn account_by_client(
    pool: &sqlx::SqlitePool,
    user_id: &str,
    client_or_id: &str,
) -> Result<AccountRow, AppError> {
    sqlx::query_as::<_, AccountRow>(&format!(
        "SELECT {ACC_COLS} FROM accounts WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(user_id)
    .bind(client_or_id)
    .bind(client_or_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Рахунок не знайдено".into()))
}

async fn category_by_client(
    pool: &sqlx::SqlitePool,
    user_id: &str,
    client_or_id: &str,
) -> Result<CategoryRow, AppError> {
    sqlx::query_as::<_, CategoryRow>(&format!(
        "SELECT {CAT_COLS} FROM categories WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(user_id)
    .bind(client_or_id)
    .bind(client_or_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Категорію не знайдено".into()))
}

async fn book_client_of(pool: &sqlx::SqlitePool, book_pk: &str) -> Result<String, AppError> {
    let (cid,): (String,) = sqlx::query_as("SELECT client_id FROM budget_books WHERE id = ?")
        .bind(book_pk)
        .fetch_one(pool)
        .await?;
    Ok(cid)
}

async fn account_client_of(pool: &sqlx::SqlitePool, pk: &str) -> Result<String, AppError> {
    let (cid,): (String,) = sqlx::query_as("SELECT client_id FROM accounts WHERE id = ?")
        .bind(pk)
        .fetch_one(pool)
        .await?;
    Ok(cid)
}

async fn category_client_of(
    pool: &sqlx::SqlitePool,
    pk: Option<&str>,
) -> Result<Option<String>, AppError> {
    let Some(pk) = pk else {
        return Ok(None);
    };
    let (cid,): (String,) = sqlx::query_as("SELECT client_id FROM categories WHERE id = ?")
        .bind(pk)
        .fetch_one(pool)
        .await?;
    Ok(Some(cid))
}

fn valid_account_type(t: &str) -> bool {
    matches!(t, "cash" | "bank" | "credit" | "investment" | "other")
}

fn valid_kind(k: &str) -> bool {
    matches!(k, "income" | "expense")
}

fn valid_txn_type(t: &str) -> bool {
    matches!(t, "income" | "expense" | "transfer")
}

async fn apply_balance(
    tx: &mut Transaction<'_, Sqlite>,
    txn_type: &str,
    amount: i64,
    account_id: &str,
    transfer_id: Option<&str>,
    sign: i64,
) -> Result<(), AppError> {
    // sign +1 apply, -1 reverse
    match txn_type {
        "income" => {
            sqlx::query("UPDATE accounts SET current_balance = current_balance + ? WHERE id = ?")
                .bind(sign * amount)
                .bind(account_id)
                .execute(&mut **tx)
                .await?;
        }
        "expense" => {
            sqlx::query("UPDATE accounts SET current_balance = current_balance - ? WHERE id = ?")
                .bind(sign * amount)
                .bind(account_id)
                .execute(&mut **tx)
                .await?;
        }
        "transfer" => {
            sqlx::query("UPDATE accounts SET current_balance = current_balance - ? WHERE id = ?")
                .bind(sign * amount)
                .bind(account_id)
                .execute(&mut **tx)
                .await?;
            if let Some(dest) = transfer_id {
                sqlx::query(
                    "UPDATE accounts SET current_balance = current_balance + ? WHERE id = ?",
                )
                .bind(sign * amount)
                .bind(dest)
                .execute(&mut **tx)
                .await?;
            }
        }
        _ => return Err(AppError::Validation("Невалідний тип транзакції".into())),
    }
    Ok(())
}

async fn list_books(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<BookResponse>>, AppError> {
    let rows = sqlx::query_as::<_, BookRow>(&format!(
        "SELECT {BOOK_COLS} FROM budget_books WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY is_default DESC, created_at LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(book_resp).collect()))
}

async fn create_book(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<BookCreate>,
) -> Result<Json<BookResponse>, AppError> {
    let client_id = crate::routers::crud::client_id(body.client_id);
    let ts = now();
    let is_default = body.is_default.unwrap_or(false);
    let mut tx = state.pool.begin().await?;
    if is_default {
        sqlx::query("UPDATE budget_books SET is_default = 0 WHERE user_id = ?")
            .bind(&user.id)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query(
        "INSERT INTO budget_books
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id, name, is_default)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&body.name)
    .bind(is_default)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let row = book_by_client(&state.pool, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "budget_book",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(book_resp(row.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(book_resp(row)))
}

async fn get_book(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<BookResponse>, AppError> {
    Ok(Json(book_resp(
        book_by_client(&state.pool, &user.id, &id).await?,
    )))
}

async fn patch_book(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<BookPatch>,
) -> Result<Json<BookResponse>, AppError> {
    let current = book_by_client(&state.pool, &user.id, &id).await?;
    let ts = now();
    if body.is_default == Some(true) {
        sqlx::query("UPDATE budget_books SET is_default = 0 WHERE user_id = ?")
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    sqlx::query(
        "UPDATE budget_books SET
            name = COALESCE(?, name),
            is_default = COALESCE(?, is_default),
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?
         WHERE user_id = ? AND id = ?",
    )
    .bind(&body.name)
    .bind(body.is_default)
    .bind(body.is_archived)
    .bind(&ts)
    .bind(&user.id)
    .bind(&current.id)
    .execute(&state.pool)
    .await?;
    Ok(Json(book_resp(
        book_by_client(&state.pool, &user.id, &id).await?,
    )))
}

async fn delete_book(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let book = book_by_client(&state.pool, &user.id, &id).await?;
    crate::routers::crud::archive(
        &state.pool,
        "budget_books",
        &user.id,
        &book.client_id,
        false,
    )
    .await?;
    Ok(Json(json!({ "archived": true })))
}

async fn book_summary(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<BookSummary>, AppError> {
    let book = book_by_client(&state.pool, &user.id, &id).await?;
    let accounts = sqlx::query_as::<_, AccountRow>(&format!(
        "SELECT {ACC_COLS} FROM accounts WHERE user_id = ? AND budget_book_id = ? AND is_archived = 0"
    ))
    .bind(&user.id)
    .bind(&book.id)
    .fetch_all(&state.pool)
    .await?;
    let (income,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount_minor), 0) FROM transactions
         WHERE user_id = ? AND budget_book_id = ? AND type = 'income' AND is_archived = 0",
    )
    .bind(&user.id)
    .bind(&book.id)
    .fetch_one(&state.pool)
    .await?;
    let (expense,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount_minor), 0) FROM transactions
         WHERE user_id = ? AND budget_book_id = ? AND type = 'expense' AND is_archived = 0",
    )
    .bind(&user.id)
    .bind(&book.id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(BookSummary {
        book: book_resp(book.clone()),
        accounts: accounts
            .into_iter()
            .map(|a| acc_resp(a, book.client_id.clone()))
            .collect(),
        income_minor: income,
        expense_minor: expense,
    }))
}

async fn list_accounts(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<AccountResponse>>, AppError> {
    let rows = sqlx::query_as::<_, AccountRow>(&format!(
        "SELECT {ACC_COLS} FROM accounts WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY created_at LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for r in rows {
        let bc = book_client_of(&state.pool, &r.budget_book_id).await?;
        out.push(acc_resp(r, bc));
    }
    Ok(Json(out))
}

async fn create_account(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<AccountCreate>,
) -> Result<Json<AccountResponse>, AppError> {
    if !valid_account_type(&body.account_type) {
        return Err(AppError::Validation("Невалідний тип рахунку".into()));
    }
    let book = book_by_client(&state.pool, &user.id, &body.budget_book_id).await?;
    let client_id = crate::routers::crud::client_id(body.client_id);
    let ts = now();
    let initial = body.initial_balance.unwrap_or(0);
    sqlx::query(
        "INSERT INTO accounts
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          budget_book_id, name, type, currency, initial_balance, current_balance)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&book.id)
    .bind(&body.name)
    .bind(&body.account_type)
    .bind(body.currency.unwrap_or_else(|| "UAH".into()))
    .bind(initial)
    .bind(initial)
    .execute(&state.pool)
    .await?;
    let row = account_by_client(&state.pool, &user.id, &client_id).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "account",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(acc_resp(row.clone(), book.client_id.clone())).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(acc_resp(row, book.client_id)))
}

async fn get_account(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<AccountResponse>, AppError> {
    let row = account_by_client(&state.pool, &user.id, &id).await?;
    let bc = book_client_of(&state.pool, &row.budget_book_id).await?;
    Ok(Json(acc_resp(row, bc)))
}

async fn patch_account(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<AccountPatch>,
) -> Result<Json<AccountResponse>, AppError> {
    if let Some(t) = &body.account_type {
        if !valid_account_type(t) {
            return Err(AppError::Validation("Невалідний тип рахунку".into()));
        }
    }
    let current = account_by_client(&state.pool, &user.id, &id).await?;
    let ts = now();
    sqlx::query(
        "UPDATE accounts SET
            name = COALESCE(?, name),
            type = COALESCE(?, type),
            currency = COALESCE(?, currency),
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?
         WHERE id = ?",
    )
    .bind(&body.name)
    .bind(&body.account_type)
    .bind(&body.currency)
    .bind(body.is_archived)
    .bind(&ts)
    .bind(&current.id)
    .execute(&state.pool)
    .await?;
    get_account(State(state), user, Path(id)).await
}

async fn delete_account(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let a = account_by_client(&state.pool, &user.id, &id).await?;
    crate::routers::crud::archive(&state.pool, "accounts", &user.id, &a.client_id, false).await?;
    Ok(Json(json!({ "archived": true })))
}

async fn list_categories(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<CategoryResponse>>, AppError> {
    let rows = sqlx::query_as::<_, CategoryRow>(&format!(
        "SELECT {CAT_COLS} FROM categories WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY kind, name LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for r in rows {
        let bc = book_client_of(&state.pool, &r.budget_book_id).await?;
        out.push(cat_resp(r, bc));
    }
    Ok(Json(out))
}

async fn create_category(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<CategoryCreate>,
) -> Result<Json<CategoryResponse>, AppError> {
    if !valid_kind(&body.kind) {
        return Err(AppError::Validation(
            "kind має бути income або expense".into(),
        ));
    }
    let book = book_by_client(&state.pool, &user.id, &body.budget_book_id).await?;
    let client_id = crate::routers::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO categories
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          budget_book_id, name, kind, icon, color)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&book.id)
    .bind(&body.name)
    .bind(&body.kind)
    .bind(&body.icon)
    .bind(&body.color)
    .execute(&state.pool)
    .await?;
    let row = category_by_client(&state.pool, &user.id, &client_id).await?;
    Ok(Json(cat_resp(row, book.client_id)))
}

async fn get_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<CategoryResponse>, AppError> {
    let row = category_by_client(&state.pool, &user.id, &id).await?;
    let bc = book_client_of(&state.pool, &row.budget_book_id).await?;
    Ok(Json(cat_resp(row, bc)))
}

async fn patch_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<CategoryPatch>,
) -> Result<Json<CategoryResponse>, AppError> {
    let current = category_by_client(&state.pool, &user.id, &id).await?;
    sqlx::query(
        "UPDATE categories SET
            name = COALESCE(?, name),
            kind = COALESCE(?, kind),
            icon = COALESCE(?, icon),
            color = COALESCE(?, color),
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?
         WHERE id = ?",
    )
    .bind(&body.name)
    .bind(&body.kind)
    .bind(&body.icon)
    .bind(&body.color)
    .bind(body.is_archived)
    .bind(now())
    .bind(&current.id)
    .execute(&state.pool)
    .await?;
    get_category(State(state), user, Path(id)).await
}

async fn delete_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let c = category_by_client(&state.pool, &user.id, &id).await?;
    crate::routers::crud::archive(&state.pool, "categories", &user.id, &c.client_id, false).await?;
    Ok(Json(json!({ "archived": true })))
}

#[derive(Debug, Deserialize)]
struct TxnFilter {
    #[serde(default)]
    skip: i64,
    #[serde(default = "default_limit")]
    limit: i64,
    book_id: Option<String>,
    account_id: Option<String>,
    category_id: Option<String>,
    #[serde(rename = "type")]
    txn_type: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

fn default_limit() -> i64 {
    100
}

async fn list_txns(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<TxnFilter>,
) -> Result<Json<Vec<TxnResponse>>, AppError> {
    let book_pk = if let Some(id) = &q.book_id {
        Some(book_by_client(&state.pool, &user.id, id).await?.id)
    } else {
        None
    };
    let acc_pk = if let Some(id) = &q.account_id {
        Some(account_by_client(&state.pool, &user.id, id).await?.id)
    } else {
        None
    };
    let cat_pk = if let Some(id) = &q.category_id {
        Some(category_by_client(&state.pool, &user.id, id).await?.id)
    } else {
        None
    };
    let rows = sqlx::query_as::<_, TxnRow>(&format!(
        "SELECT {TXN_COLS} FROM transactions
         WHERE user_id = ? AND is_archived = 0
           AND (? IS NULL OR budget_book_id = ?)
           AND (? IS NULL OR account_id = ?)
           AND (? IS NULL OR category_id = ?)
           AND (? IS NULL OR type = ?)
           AND (? IS NULL OR transaction_date >= ?)
           AND (? IS NULL OR transaction_date <= ?)
         ORDER BY transaction_date DESC, created_at DESC
         LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(&book_pk)
    .bind(&book_pk)
    .bind(&acc_pk)
    .bind(&acc_pk)
    .bind(&cat_pk)
    .bind(&cat_pk)
    .bind(&q.txn_type)
    .bind(&q.txn_type)
    .bind(&q.from)
    .bind(&q.from)
    .bind(&q.to)
    .bind(&q.to)
    .bind(q.limit.clamp(1, 1000))
    .bind(q.skip.max(0))
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for r in rows {
        out.push(hydrate_txn(&state.pool, r).await?);
    }
    Ok(Json(out))
}

async fn hydrate_txn(pool: &sqlx::SqlitePool, r: TxnRow) -> Result<TxnResponse, AppError> {
    let bc = book_client_of(pool, &r.budget_book_id).await?;
    let ac = account_client_of(pool, &r.account_id).await?;
    let cc = category_client_of(pool, r.category_id.as_deref()).await?;
    let tc = match &r.transfer_account_id {
        Some(id) => Some(account_client_of(pool, id).await?),
        None => None,
    };
    Ok(txn_resp(r, bc, ac, cc, tc))
}

#[utoipa::path(post, path = "/v1/finance/transactions", request_body = TxnCreate, responses((status = 200, body = TxnResponse)))]
pub async fn create_txn(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<TxnCreate>,
) -> Result<Json<TxnResponse>, AppError> {
    if body.amount_minor <= 0 {
        return Err(AppError::Validation("amount_minor must be > 0".into()));
    }
    if !valid_txn_type(&body.txn_type) {
        return Err(AppError::Validation("Невалідний тип транзакції".into()));
    }
    let book = book_by_client(&state.pool, &user.id, &body.budget_book_id).await?;
    let account = account_by_client(&state.pool, &user.id, &body.account_id).await?;
    if account.budget_book_id != book.id {
        return Err(AppError::Validation(
            "account does not belong to the transaction budget_book".into(),
        ));
    }
    let mut category_pk = None;
    if body.txn_type == "transfer" {
        if body.category_id.is_some() {
            return Err(AppError::Validation(
                "transfer cannot have a category".into(),
            ));
        }
        let dest_id = body
            .transfer_account_id
            .as_deref()
            .ok_or_else(|| AppError::Validation("transfer requires transfer_account_id".into()))?;
        let dest = account_by_client(&state.pool, &user.id, dest_id).await?;
        if dest.budget_book_id != book.id {
            return Err(AppError::Validation(
                "transfer account does not belong to the transaction budget_book".into(),
            ));
        }
        if dest.id == account.id {
            return Err(AppError::Validation(
                "transfer cannot use the same account".into(),
            ));
        }
    } else {
        if let Some(cid) = &body.category_id {
            let cat = category_by_client(&state.pool, &user.id, cid).await?;
            if cat.budget_book_id != book.id {
                return Err(AppError::Validation(
                    "category does not belong to the transaction budget_book".into(),
                ));
            }
            if cat.kind != body.txn_type {
                return Err(AppError::Validation(
                    "category kind must match transaction type".into(),
                ));
            }
            category_pk = Some(cat.id);
        }
    }
    let transfer_pk = if body.txn_type == "transfer" {
        Some(
            account_by_client(
                &state.pool,
                &user.id,
                body.transfer_account_id.as_deref().unwrap(),
            )
            .await?
            .id,
        )
    } else {
        None
    };
    let client_id = crate::routers::crud::client_id(body.client_id);
    let ts = now();
    let date = body.transaction_date.unwrap_or_else(today_utc);
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO transactions
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          budget_book_id, account_id, category_id, type, amount_minor, currency, note, transaction_date, transfer_account_id)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&book.id)
    .bind(&account.id)
    .bind(&category_pk)
    .bind(&body.txn_type)
    .bind(body.amount_minor)
    .bind(body.currency.clone().unwrap_or(account.currency.clone()))
    .bind(&body.note)
    .bind(&date)
    .bind(&transfer_pk)
    .execute(&mut *tx)
    .await?;
    apply_balance(
        &mut tx,
        &body.txn_type,
        body.amount_minor,
        &account.id,
        transfer_pk.as_deref(),
        1,
    )
    .await?;
    tx.commit().await?;
    let row = sqlx::query_as::<_, TxnRow>(&format!(
        "SELECT {TXN_COLS} FROM transactions WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&user.id)
    .bind(&client_id)
    .fetch_one(&state.pool)
    .await?;
    let resp = hydrate_txn(&state.pool, row).await?;
    crate::sync::writer::record_pool(
        &state.pool,
        &user.id,
        user.device_id.as_deref(),
        "transaction",
        &client_id,
        SyncEventType::Created,
        1,
        &serde_json::to_value(&resp).unwrap_or(json!({})),
        "",
    )
    .await?;
    Ok(Json(resp))
}

async fn get_txn(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<TxnResponse>, AppError> {
    let row = sqlx::query_as::<_, TxnRow>(&format!(
        "SELECT {TXN_COLS} FROM transactions WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    Ok(Json(hydrate_txn(&state.pool, row).await?))
}

async fn patch_txn(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<TxnPatch>,
) -> Result<Json<TxnResponse>, AppError> {
    let old = sqlx::query_as::<_, TxnRow>(&format!(
        "SELECT {TXN_COLS} FROM transactions WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    let new_type = body
        .txn_type
        .clone()
        .unwrap_or_else(|| old.txn_type.clone());
    let new_amount = body.amount_minor.unwrap_or(old.amount_minor);
    if new_amount <= 0 {
        return Err(AppError::Validation("amount_minor must be > 0".into()));
    }
    let new_account = if let Some(aid) = &body.account_id {
        account_by_client(&state.pool, &user.id, aid).await?.id
    } else {
        old.account_id.clone()
    };
    let new_transfer = if new_type == "transfer" {
        let raw = body
            .transfer_account_id
            .as_ref()
            .or(old.transfer_account_id.as_ref())
            .ok_or_else(|| AppError::Validation("transfer requires transfer_account_id".into()))?;
        Some(account_by_client(&state.pool, &user.id, raw).await?.id)
    } else {
        None
    };
    let mut tx = state.pool.begin().await?;
    apply_balance(
        &mut tx,
        &old.txn_type,
        old.amount_minor,
        &old.account_id,
        old.transfer_account_id.as_deref(),
        -1,
    )
    .await?;
    sqlx::query(
        "UPDATE transactions SET
            note = COALESCE(?, note),
            transaction_date = COALESCE(?, transaction_date),
            category_id = COALESCE(?, category_id),
            amount_minor = ?,
            type = ?,
            account_id = ?,
            transfer_account_id = ?,
            version = version + 1, updated_at = ?
         WHERE id = ?",
    )
    .bind(&body.note)
    .bind(&body.transaction_date)
    .bind(&body.category_id)
    .bind(new_amount)
    .bind(&new_type)
    .bind(&new_account)
    .bind(&new_transfer)
    .bind(now())
    .bind(&old.id)
    .execute(&mut *tx)
    .await?;
    apply_balance(
        &mut tx,
        &new_type,
        new_amount,
        &new_account,
        new_transfer.as_deref(),
        1,
    )
    .await?;
    tx.commit().await?;
    get_txn(State(state), user, Path(old.client_id)).await
}

async fn delete_txn(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let old = sqlx::query_as::<_, TxnRow>(&format!(
        "SELECT {TXN_COLS} FROM transactions WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    let mut tx = state.pool.begin().await?;
    apply_balance(
        &mut tx,
        &old.txn_type,
        old.amount_minor,
        &old.account_id,
        old.transfer_account_id.as_deref(),
        -1,
    )
    .await?;
    sqlx::query("DELETE FROM transactions WHERE id = ?")
        .bind(&old.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": true })))
}

async fn list_budgets(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<BudgetResponse>>, AppError> {
    let rows = sqlx::query_as::<_, BudgetRow>(&format!(
        "SELECT {BUD_COLS} FROM budgets WHERE user_id = ? AND (? = 1 OR is_archived = 0)
         ORDER BY created_at LIMIT ? OFFSET ?"
    ))
    .bind(&user.id)
    .bind(q.include_archived())
    .bind(q.limit())
    .bind(q.skip())
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for r in rows {
        let bc = book_client_of(&state.pool, &r.budget_book_id).await?;
        let cc = category_client_of(&state.pool, Some(&r.category_id))
            .await?
            .unwrap_or_default();
        out.push(bud_resp(r, bc, cc));
    }
    Ok(Json(out))
}

async fn create_budget(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<BudgetCreate>,
) -> Result<Json<BudgetResponse>, AppError> {
    if body.amount_limit <= 0 {
        return Err(AppError::Validation("amount_limit must be > 0".into()));
    }
    if !matches!(body.period_type.as_str(), "monthly" | "yearly" | "custom") {
        return Err(AppError::Validation("Невалідний period_type".into()));
    }
    if let Some(end) = &body.end_date {
        if end < &body.start_date {
            return Err(AppError::Validation(
                "end_date must be >= start_date".into(),
            ));
        }
    }
    let book = book_by_client(&state.pool, &user.id, &body.budget_book_id).await?;
    let cat = category_by_client(&state.pool, &user.id, &body.category_id).await?;
    if cat.budget_book_id != book.id {
        return Err(AppError::Validation(
            "category does not belong to the budget budget_book".into(),
        ));
    }
    let client_id = crate::routers::crud::client_id(body.client_id);
    let ts = now();
    sqlx::query(
        "INSERT INTO budgets
         (id, client_id, user_id, created_at, updated_at, is_archived, archived_at, version, updated_by_device_id,
          budget_book_id, category_id, name, amount_limit, period_type, start_date, end_date)
         VALUES (?, ?, ?, ?, ?, 0, NULL, 1, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new_id())
    .bind(&client_id)
    .bind(&user.id)
    .bind(&ts)
    .bind(&ts)
    .bind(&user.device_id)
    .bind(&book.id)
    .bind(&cat.id)
    .bind(&body.name)
    .bind(body.amount_limit)
    .bind(&body.period_type)
    .bind(&body.start_date)
    .bind(&body.end_date)
    .execute(&state.pool)
    .await?;
    let row = sqlx::query_as::<_, BudgetRow>(&format!(
        "SELECT {BUD_COLS} FROM budgets WHERE user_id = ? AND client_id = ?"
    ))
    .bind(&user.id)
    .bind(&client_id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(bud_resp(row, book.client_id, cat.client_id)))
}

async fn get_budget(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<BudgetResponse>, AppError> {
    let row = sqlx::query_as::<_, BudgetRow>(&format!(
        "SELECT {BUD_COLS} FROM budgets WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    let bc = book_client_of(&state.pool, &row.budget_book_id).await?;
    let cc = category_client_of(&state.pool, Some(&row.category_id))
        .await?
        .unwrap_or_default();
    Ok(Json(bud_resp(row, bc, cc)))
}

async fn patch_budget(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<BudgetPatch>,
) -> Result<Json<BudgetResponse>, AppError> {
    let current = sqlx::query_as::<_, BudgetRow>(&format!(
        "SELECT {BUD_COLS} FROM budgets WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    sqlx::query(
        "UPDATE budgets SET
            name = COALESCE(?, name),
            amount_limit = COALESCE(?, amount_limit),
            period_type = COALESCE(?, period_type),
            start_date = COALESCE(?, start_date),
            end_date = COALESCE(?, end_date),
            is_archived = COALESCE(?, is_archived),
            version = version + 1, updated_at = ?
         WHERE id = ?",
    )
    .bind(&body.name)
    .bind(body.amount_limit)
    .bind(&body.period_type)
    .bind(&body.start_date)
    .bind(&body.end_date)
    .bind(body.is_archived)
    .bind(now())
    .bind(&current.id)
    .execute(&state.pool)
    .await?;
    get_budget(State(state), user, Path(current.client_id)).await
}

async fn delete_budget(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let current = sqlx::query_as::<_, BudgetRow>(&format!(
        "SELECT {BUD_COLS} FROM budgets WHERE user_id = ? AND (client_id = ? OR id = ?)"
    ))
    .bind(&user.id)
    .bind(&id)
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Не знайдено".into()))?;
    crate::routers::crud::archive(&state.pool, "budgets", &user.id, &current.client_id, false)
        .await?;
    Ok(Json(json!({ "archived": true })))
}

pub async fn upsert_from_sync(
    state: &AppState,
    user: &AuthUser,
    rec: &PushRecord,
    _device: &str,
) -> Result<(MutationStatus, i64, i64), AppError> {
    match rec.entity_type.as_str() {
        "budget_book" => {
            let body: BookCreate = serde_json::from_value(rec.payload.clone())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            let _ = create_book(
                State(state.clone()),
                user.clone(),
                Json(BookCreate {
                    client_id: Some(rec.client_id.clone()),
                    ..body
                }),
            )
            .await;
        }
        "account" => {
            let body: AccountCreate = serde_json::from_value(rec.payload.clone())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            let _ = create_account(
                State(state.clone()),
                user.clone(),
                Json(AccountCreate {
                    client_id: Some(rec.client_id.clone()),
                    ..body
                }),
            )
            .await;
        }
        "transaction" => {
            let body: TxnCreate = serde_json::from_value(rec.payload.clone())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            let _ = create_txn(
                State(state.clone()),
                user.clone(),
                Json(TxnCreate {
                    client_id: Some(rec.client_id.clone()),
                    ..body
                }),
            )
            .await;
        }
        "category" => {
            let body: CategoryCreate = serde_json::from_value(rec.payload.clone())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            let _ = create_category(
                State(state.clone()),
                user.clone(),
                Json(CategoryCreate {
                    client_id: Some(rec.client_id.clone()),
                    ..body
                }),
            )
            .await;
        }
        "budget" => {
            let body: BudgetCreate = serde_json::from_value(rec.payload.clone())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            let _ = create_budget(
                State(state.clone()),
                user.clone(),
                Json(BudgetCreate {
                    client_id: Some(rec.client_id.clone()),
                    ..body
                }),
            )
            .await;
        }
        _ => {}
    }
    Ok((MutationStatus::Accepted, 1, 0))
}
