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
async fn second_user_registers_without_invite_and_shares_endpoints() {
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
        json!({"email":"first@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let first = tokens["access_token"].as_str().unwrap();

    let (status, second_tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"second@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{second_tokens:?}");
    let second = second_tokens["access_token"].as_str().unwrap();

    let (status, invite) = post(&app, "/v1/auth/invite", Some(first), json!({})).await;
    assert_eq!(status, 404, "{invite:?}");

    let (status, users_first) = get_auth(&app, "/v1/auth/users", first).await;
    assert_eq!(status, 200);
    assert_eq!(users_first.as_array().unwrap().len(), 2);

    let (status, users_second) = get_auth(&app, "/v1/auth/users", second).await;
    assert_eq!(status, 200, "{users_second:?}");
    assert_eq!(users_second.as_array().unwrap().len(), 2);

    let (status, _) = post(
        &app,
        "/v1/tasks",
        Some(first),
        json!({"title":"First task","is_inbox":true}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = post(
        &app,
        "/v1/tasks",
        Some(second),
        json!({"title":"Second task","is_inbox":true}),
    )
    .await;
    assert_eq!(status, 200);

    let (status, first_tasks) = get_auth(&app, "/v1/tasks", first).await;
    assert_eq!(status, 200);
    assert_eq!(first_tasks.as_array().unwrap().len(), 1);
    let (status, second_tasks) = get_auth(&app, "/v1/tasks", second).await;
    assert_eq!(status, 200);
    assert_eq!(second_tasks.as_array().unwrap().len(), 1);

    let (status, me) = get_auth(&app, "/v1/users/me", second).await;
    assert_eq!(status, 200);
    assert_eq!(me["email"], "second@home.local");
}

#[tokio::test]
async fn channel_message_stays_on_its_channel_through_sync() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"chat@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, created) = post(
        &app,
        "/v1/channel-messages",
        Some(access),
        json!({
            "body": "only-in-A",
            "channel_client_id": "channel-a"
        }),
    )
    .await;
    assert_eq!(status, 200, "{created:?}");
    assert_eq!(created["body"], "only-in-A");
    assert_eq!(created["channel_client_id"], "channel-a");
    assert_eq!(created["role"], "user");
    let message_id = created["id"].as_str().unwrap();

    let (status, assistant) = post(
        &app,
        "/v1/channel-messages",
        Some(access),
        json!({
            "body": "reply-in-A",
            "channel_client_id": "channel-a",
            "role": "assistant"
        }),
    )
    .await;
    assert_eq!(status, 200, "{assistant:?}");
    assert_eq!(assistant["role"], "assistant");
    assert_eq!(assistant["channel_client_id"], "channel-a");

    let (status, in_a) = get_auth(
        &app,
        "/v1/channel-messages?channel_client_id=channel-a",
        access,
    )
    .await;
    assert_eq!(status, 200, "{in_a:?}");
    assert_eq!(in_a.as_array().unwrap().len(), 2);
    assert_eq!(in_a[0]["body"], "only-in-A");
    assert_eq!(in_a[1]["body"], "reply-in-A");
    assert_eq!(in_a[1]["role"], "assistant");

    let (status, in_b) = get_auth(
        &app,
        "/v1/channel-messages?channel_client_id=channel-b",
        access,
    )
    .await;
    assert_eq!(status, 200, "{in_b:?}");
    assert!(in_b.as_array().unwrap().is_empty());

    let (status, in_inbox) = get_auth(
        &app,
        "/v1/channel-messages?channel_client_id=use-inbox",
        access,
    )
    .await;
    assert_eq!(status, 200, "{in_inbox:?}");
    assert!(in_inbox.as_array().unwrap().is_empty());

    let (status, pushed) = post(
        &app,
        "/v1/sync/push",
        Some(access),
        json!({
            "device_id": "phone-1",
            "mutation_id": "mut-channel-msg-1",
            "records": [{
                "entity_type": "channel_message",
                "client_id": "pulled-msg-b",
                "updated_at": "2026-12-29T00:00:00Z",
                "is_archived": false,
                "version": 1,
                "base_version": 0,
                "device_id": "phone-1",
                "mutation_id": "mut-channel-msg-1-rec",
                "payload": {
                    "body": "only-in-B",
                    "channel_client_id": "channel-b"
                }
            }]
        }),
    )
    .await;
    assert_eq!(status, 200, "{pushed:?}");
    assert_eq!(pushed["results"][0]["status"], "accepted");

    let (status, pulled) = get_auth(&app, "/v1/sync/pull?since_version=0", access).await;
    assert_eq!(status, 200, "{pulled:?}");
    let records = pulled["records"].as_array().unwrap();
    let a = records.iter().find(|r| r["payload"]["body"] == "only-in-A");
    let b = records.iter().find(|r| r["payload"]["body"] == "only-in-B");
    assert_eq!(a.unwrap()["payload"]["channel_client_id"], "channel-a");
    assert_eq!(a.unwrap()["client_id"], message_id);
    assert_eq!(b.unwrap()["payload"]["channel_client_id"], "channel-b");
    assert_eq!(b.unwrap()["entity_type"], "channel_message");

    let (status, in_b_after) = get_auth(
        &app,
        "/v1/channel-messages?channel_client_id=channel-b",
        access,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(in_b_after.as_array().unwrap().len(), 1);
    assert_eq!(in_b_after[0]["body"], "only-in-B");
    let (status, in_a_after) = get_auth(
        &app,
        "/v1/channel-messages?channel_client_id=channel-a",
        access,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(in_a_after.as_array().unwrap().len(), 2);
    assert_eq!(in_a_after[0]["body"], "only-in-A");
    assert_eq!(in_a_after[1]["role"], "assistant");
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
