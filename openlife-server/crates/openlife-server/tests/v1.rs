use axum::http::StatusCode;
use http_body_util::BodyExt;
use openlife_server::{db, router, AppState, Config};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn app() -> axum::Router {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config::for_test(dir.path(), "test-secret-key-32-bytes-minimum!");
    std::fs::create_dir_all(cfg.data_dir.join("backups")).unwrap();
    let pool = db::connect(&cfg.database_path()).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let state = AppState { pool, config: cfg };
    std::mem::forget(dir);
    router(state)
}

async fn json_body(res: axum::response::Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) }))
}

#[tokio::test]
async fn health_ok() {
    let app = app().await;
    let res = app
        .oneshot(
            axum::http::Request::builder()
                .uri("/health")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let body = json_body(res).await;
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn register_task_roundtrip() {
    let app = app().await;
    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(
                    json!({"email":"a@b.c","password":"secret1","display_name":"A"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200, "{:?}", json_body(res).await);
}

// oneshot consumes the service; clone the router for multiple calls.
#[tokio::test]
async fn register_then_task_then_finance_balance() {
    let app = app().await;

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(
                    json!({"email":"user@home.local","password":"secret1"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let tokens = json_body(res).await;
    let access = tokens["access_token"].as_str().unwrap();

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/tasks")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::from(
                    json!({"title":"Buy milk","is_inbox":true}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let task = json_body(res).await;
    assert_eq!(task["title"], "Buy milk");

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/v1/tasks")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let list = json_body(res).await;
    assert_eq!(list[0]["title"], "Buy milk");

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/habits")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::from(
                    json!({"name":"Proof habit"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let habit = json_body(res).await;
    assert_eq!(habit["name"], "Proof habit");

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/v1/finance/books")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let books = json_body(res).await;
    let book_id = books[0]["id"].as_str().unwrap();

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/finance/accounts")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::from(
                    json!({
                        "budget_book_id": book_id,
                        "name": "Cash",
                        "type": "cash",
                        "currency": "UAH",
                        "initial_balance": 10000
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let account = json_body(res).await;
    assert_eq!(account["current_balance"], 10000);
    let account_id = account["id"].as_str().unwrap();

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/finance/categories")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::from(
                    json!({
                        "budget_book_id": book_id,
                        "name": "Food",
                        "kind": "expense"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cat = json_body(res).await;
    let cat_id = cat["id"].as_str().unwrap();

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/v1/finance/transactions")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::from(
                    json!({
                        "budget_book_id": book_id,
                        "account_id": account_id,
                        "category_id": cat_id,
                        "type": "expense",
                        "amount_minor": 2500
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200, "txn {:?}", json_body(res).await);

    let res = app
        .oneshot(
            axum::http::Request::builder()
                .uri(format!("/v1/finance/accounts/{account_id}"))
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let account = json_body(res).await;
    assert_eq!(account["current_balance"], 7500);
}

async fn post(
    app: &axum::Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let res = app
        .clone()
        .oneshot(
            builder
                .body(axum::body::Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    (res.status(), json_body(res).await)
}

async fn get_auth(app: &axum::Router, uri: &str, token: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri(uri)
                .header("authorization", format!("Bearer {token}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    (res.status(), json_body(res).await)
}

#[tokio::test]
async fn first_admin_then_invite_second_user() {
    let app = app().await;

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/v1/meta")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let meta = json_body(res).await;
    assert_eq!(meta["has_admin"], false);
    assert_eq!(meta["setup_required"], true);

    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"admin@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let admin = tokens["access_token"].as_str().unwrap();

    let (status, body) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"other@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 403, "{body:?}");
    assert_eq!(body["error"]["code"], "invite_required");

    let (status, invite) = post(&app, "/v1/auth/invite", Some(admin), json!({})).await;
    assert_eq!(status, 200, "{invite:?}");
    let code = invite["code"].as_str().unwrap();
    assert!(!code.is_empty());

    let (status, member_tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({
            "email":"member@home.local",
            "password":"secret1",
            "invite_code": code
        }),
    )
    .await;
    assert_eq!(status, 200, "{member_tokens:?}");
    let member = member_tokens["access_token"].as_str().unwrap();

    let (status, users) = get_auth(&app, "/v1/auth/users", admin).await;
    assert_eq!(status, 200);
    assert_eq!(users.as_array().unwrap().len(), 2);

    let (status, forbidden) = get_auth(&app, "/v1/auth/users", member).await;
    assert_eq!(status, 403, "{forbidden:?}");

    let (status, _) = post(
        &app,
        "/v1/tasks",
        Some(admin),
        json!({"title":"Admin only","is_inbox":true}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, member_tasks) = get_auth(&app, "/v1/tasks", member).await;
    assert_eq!(status, 200);
    assert_eq!(member_tasks.as_array().unwrap().len(), 0);

    let (status, me) = get_auth(&app, "/v1/users/me", member).await;
    assert_eq!(status, 200);
    assert_eq!(me["role"], "member");
}

#[tokio::test]
async fn share_hooks_table_exists() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config::for_test(dir.path(), "test-secret-key-32-bytes-minimum!");
    let pool = db::connect(&cfg.database_path()).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM shares")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    sqlx::query("SELECT visibility FROM projects LIMIT 0")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("SELECT visibility FROM budget_books LIMIT 0")
        .execute(&pool)
        .await
        .unwrap();
}
