use axum::http::StatusCode;
use http_body_util::BodyExt;
use openlife_server::{db, router, AppState, Config};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn app() -> axum::Router {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config::for_test(dir.path(), "test-secret-key-32-bytes-minimum!");
    std::fs::create_dir_all(cfg.data_dir.join("backups")).unwrap();
    std::fs::create_dir_all(cfg.models_dir()).unwrap();
    let pool = db::connect(&cfg.database_path()).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let state = AppState::new(pool, cfg);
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

async fn put(
    app: &axum::Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::builder()
        .method("PUT")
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

async fn patch(
    app: &axum::Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::builder()
        .method("PATCH")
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
async fn patch_users_me_changes_display_name() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"name@home.local","password":"secret1","display_name":"Old"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, me) = get_auth(&app, "/v1/users/me", access).await;
    assert_eq!(status, 200);
    assert_eq!(me["display_name"], "Old");

    let (status, patched) = patch(
        &app,
        "/v1/users/me",
        Some(access),
        json!({"display_name":"Ярослав"}),
    )
    .await;
    assert_eq!(status, 200, "{patched:?}");
    assert_eq!(patched["display_name"], "Ярослав");
    assert_eq!(patched["email"], "name@home.local");

    let (status, me) = get_auth(&app, "/v1/users/me", access).await;
    assert_eq!(status, 200);
    assert_eq!(me["display_name"], "Ярослав");
}

#[tokio::test]
async fn patch_users_me_clears_display_name_with_empty_string() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"clear@home.local","password":"secret1","display_name":"Named"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, patched) = patch(
        &app,
        "/v1/users/me",
        Some(access),
        json!({"display_name":""}),
    )
    .await;
    assert_eq!(status, 200, "{patched:?}");
    assert!(patched["display_name"].is_null());

    let (status, me) = get_auth(&app, "/v1/users/me", access).await;
    assert_eq!(status, 200);
    assert!(me["display_name"].is_null());
}

#[tokio::test]
async fn patch_users_me_requires_auth_not_method_not_allowed() {
    let app = app().await;
    let (status, body) = patch(&app, "/v1/users/me", None, json!({"display_name":"Ghost"})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body:?}");
    assert_ne!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn refresh_succeeds_after_access_expiry() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"refresh@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap().to_string();
    let refresh = tokens["refresh_token"].as_str().unwrap().to_string();
    assert_eq!(tokens["expires_in"], 60 * 60 * 24 * 30);
    let (status, me) = get_auth(&app, "/v1/users/me", &access).await;
    assert_eq!(status, 200, "{me:?}");
    let user_id = me["id"].as_str().unwrap();

    let iat = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .saturating_sub(120);
    let expired = openlife_server::auth::jwt::issue_pair_at(
        "test-secret-key-32-bytes-minimum!",
        user_id,
        None,
        1,
        3_600,
        iat,
    )
    .unwrap();
    let (status, body) = get_auth(&app, "/v1/users/me", &expired.access_token).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body:?}");

    let (status, body) = post(
        &app,
        "/v1/auth/refresh",
        None,
        json!({"refresh_token": access}),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body:?}");

    let (status, next) = post(
        &app,
        "/v1/auth/refresh",
        None,
        json!({"refresh_token": refresh}),
    )
    .await;
    assert_eq!(status, 200, "{next:?}");
    let new_access = next["access_token"].as_str().unwrap();
    let new_refresh = next["refresh_token"].as_str().unwrap();
    assert_ne!(new_access, access);
    assert_ne!(new_refresh, refresh);
    let (status, me) = get_auth(&app, "/v1/users/me", new_access).await;
    assert_eq!(status, 200, "{me:?}");
    assert_eq!(me["email"], "refresh@home.local");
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
async fn llm_key_roundtrip_and_no_server_inference() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"ai@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, completions) = post(
        &app,
        "/v1/chat/completions",
        Some(access),
        json!({"messages":[{"role":"user","content":"hi"}]}),
    )
    .await;
    assert_eq!(status, 501, "{completions:?}");
    assert_eq!(completions["error"]["code"], "not_implemented");

    let (status, config) = get_auth(&app, "/v1/ai/config", access).await;
    assert_eq!(status, 200, "{config:?}");
    assert_eq!(config["enabled"], false);
    assert_eq!(config["inference"], "client");
    assert_eq!(config["stores_key"], true);

    let (status, empty) = get_auth(&app, "/v1/ai/key", access).await;
    assert_eq!(status, 200, "{empty:?}");
    assert_eq!(empty["has_key"], false);

    let (status, stored) = put(
        &app,
        "/v1/ai/key",
        Some(access),
        json!({
            "kind": "openai",
            "base_url": "https://api.openai.com/v1",
            "model": "gpt-4o-mini",
            "api_key": "sk-test-not-a-real-key"
        }),
    )
    .await;
    assert_eq!(status, 200, "{stored:?}");
    assert_eq!(stored["has_key"], true);
    assert_eq!(stored["api_key"], "sk-test-not-a-real-key");
    assert_eq!(stored["kind"], "openai");

    let (status, fetched) = get_auth(&app, "/v1/ai/key", access).await;
    assert_eq!(status, 200);
    assert_eq!(fetched["api_key"], "sk-test-not-a-real-key");

    let res = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("DELETE")
                .uri("/v1/ai/key")
                .header("authorization", format!("Bearer {access}"))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let cleared = json_body(res).await;
    assert_eq!(cleared["has_key"], false);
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

async fn put_bytes(
    app: &axum::Router,
    uri: &str,
    token: &str,
    bytes: &[u8],
    extra: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::builder()
        .method("PUT")
        .uri(uri)
        .header("content-type", "application/octet-stream")
        .header("authorization", format!("Bearer {token}"));
    for (name, value) in extra {
        builder = builder.header(*name, *value);
    }
    let res = app
        .clone()
        .oneshot(
            builder
                .body(axum::body::Body::from(bytes.to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    (res.status(), json_body(res).await)
}

async fn get_raw(
    app: &axum::Router,
    uri: &str,
    token: Option<&str>,
) -> (StatusCode, Vec<u8>, Value) {
    let mut builder = axum::http::Request::builder().uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let res = app
        .clone()
        .oneshot(builder.body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json =
        serde_json::from_slice(&bytes).unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) }));
    (status, bytes.to_vec(), json)
}

#[tokio::test]
async fn models_page_is_public_html() {
    let app = app().await;
    for uri in ["/models", "/"] {
        let res = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .uri(uri)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), 200, "{uri}");
        let ct = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(ct.starts_with("text/html"), "{uri} content-type {ct}");
        let html = String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec())
            .unwrap();
        assert!(html.contains("Увійти"), "{uri}");
        assert!(html.contains("/v1/auth/token"), "{uri}");
        assert!(html.contains("/v1/auth/refresh"), "{uri}");
        assert!(html.contains("authFetch"), "{uri}");
        assert!(html.contains("/v1/models/"), "{uri}");
        assert!(html.contains("method: \"PUT\""), "{uri}");
        assert!(html.contains("method: \"DELETE\""), "{uri}");
        assert!(html.contains("Видалити"), "{uri}");
    }
}

#[tokio::test]
async fn registered_user_lists_and_downloads_command_model() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"models@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, body, _) = get_raw(&app, "/v1/models", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body:?}");

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200, "{list:?}");
    assert_eq!(list["models"].as_array().unwrap().len(), 0);

    let payload = b"nlu-int8-stub";
    let (status, uploaded) = put_bytes(
        &app,
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx",
        access,
        payload,
        &[("x-openlife-format", "7"), ("x-openlife-level", "1")],
    )
    .await;
    assert_eq!(status, 200, "{uploaded:?}");
    assert_eq!(uploaded["kind"], "command");
    assert_eq!(uploaded["version"], "light_2026.12.29");
    assert_eq!(uploaded["latest"], true);
    assert_eq!(uploaded["files"][0]["name"], "nlu.int8.onnx");
    assert_eq!(uploaded["files"][0]["bytes"], payload.len() as i64);
    let sha = uploaded["files"][0]["sha256"].as_str().unwrap();
    assert_eq!(sha.len(), 64);
    assert_eq!(
        uploaded["files"][0]["path"],
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx"
    );

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200);
    assert_eq!(list["models"].as_array().unwrap().len(), 1);
    assert_eq!(list["models"][0]["kind"], "command");
    assert_eq!(list["models"][0]["latest"], true);

    let (status, bytes, err) = get_raw(
        &app,
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx",
        Some(access),
    )
    .await;
    assert_eq!(status, 200, "{err:?}");
    assert_eq!(bytes, payload);

    let (status, second_tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"other@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{second_tokens:?}");
    let second = second_tokens["access_token"].as_str().unwrap();
    let (status, bytes, _) = get_raw(
        &app,
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx",
        Some(second),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(bytes, payload);

    let replaced = b"nlu-int8-replaced";
    let (status, uploaded) = put_bytes(
        &app,
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx",
        second,
        replaced,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{uploaded:?}");
    assert_ne!(uploaded["files"][0]["sha256"].as_str().unwrap(), sha);

    let (status, denied) = put_bytes(
        &app,
        "/v1/models/command/../nlu.int8.onnx",
        access,
        payload,
        &[],
    )
    .await;
    assert!(
        status.is_client_error(),
        "path traversal must not upload: {status} {denied}"
    );

    let (status, denied) =
        put_bytes(&app, "/v1/models/llm/x/model.bin", access, payload, &[]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{denied:?}");

    let (status, voice) = put_bytes(
        &app,
        "/v1/models/voice/parakeet_2026.12.29/model.zip",
        access,
        b"zip-stub",
        &[
            ("x-openlife-role", "recognition"),
            ("x-openlife-format", "1"),
        ],
    )
    .await;
    assert_eq!(status, 200, "{voice:?}");
    assert_eq!(voice["kind"], "voice");
    assert_eq!(voice["role"], "recognition");
    assert_eq!(voice["latest"], true);
}

#[tokio::test]
async fn registered_user_deletes_command_model_file_and_version() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"models-del@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/light_webtest/nlu.int8.onnx",
        access,
        b"nlu-int8-stub",
        &[("x-openlife-format", "7"), ("x-openlife-level", "1")],
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/light_webtest/labels.json",
        access,
        b"{}",
        &[],
    )
    .await;
    assert_eq!(status, 200);

    let (status, body) =
        delete_auth(&app, "/v1/models/command/light_webtest/nlu.int8.onnx", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body:?}");

    let (status, _) = delete_auth(
        &app,
        "/v1/models/command/light_webtest/nlu.int8.onnx",
        Some(access),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200, "{list:?}");
    let models = list["models"].as_array().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["version"], "light_webtest");
    let names: Vec<&str> = models[0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["labels.json"]);

    let (status, _, err) = get_raw(
        &app,
        "/v1/models/command/light_webtest/nlu.int8.onnx",
        Some(access),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err:?}");

    let (status, bytes, err) = get_raw(
        &app,
        "/v1/models/command/light_webtest/labels.json",
        Some(access),
    )
    .await;
    assert_eq!(status, 200, "{err:?}");
    assert_eq!(bytes, b"{}");

    let (status, missing) = delete_auth(
        &app,
        "/v1/models/command/light_webtest/nlu.int8.onnx",
        Some(access),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing:?}");

    let (status, _) = delete_auth(&app, "/v1/models/command/light_webtest", Some(access)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200, "{list:?}");
    assert_eq!(list["models"].as_array().unwrap().len(), 0);

    let (status, _, err) = get_raw(
        &app,
        "/v1/models/command/light_webtest/labels.json",
        Some(access),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{err:?}");

    let (status, missing) =
        delete_auth(&app, "/v1/models/command/light_webtest", Some(access)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing:?}");
}

#[tokio::test]
async fn command_latest_is_single_newest_version_in_catalog() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"latest@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/light_2026.12.29/nlu.int8.onnx",
        access,
        b"older-pack",
        &[("x-openlife-format", "7"), ("x-openlife-level", "1")],
    )
    .await;
    assert_eq!(status, 200);

    let (status, uploaded) = put_bytes(
        &app,
        "/v1/models/command/light_2026.12.30.0217/nlu.int8.onnx",
        access,
        b"newer-pack",
        &[("x-openlife-format", "7")],
    )
    .await;
    assert_eq!(status, 200, "{uploaded:?}");
    assert_eq!(uploaded["version"], "light_2026.12.30.0217");
    assert_eq!(uploaded["latest"], true);

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200, "{list:?}");
    let models = list["models"].as_array().unwrap();
    assert_eq!(models.len(), 2);
    let latest: Vec<&str> = models
        .iter()
        .filter(|m| m["latest"] == true)
        .map(|m| m["version"].as_str().unwrap())
        .collect();
    assert_eq!(latest, vec!["light_2026.12.30.0217"]);
}

#[tokio::test]
async fn command_catalog_hides_non_openlife_lineage() {
    let app = app().await;
    let (status, tokens) = post(
        &app,
        "/v1/auth/register",
        None,
        json!({"email":"lineage@home.local","password":"secret1"}),
    )
    .await;
    assert_eq!(status, 200, "{tokens:?}");
    let access = tokens["access_token"].as_str().unwrap();

    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/light_2026.12.30.0217/nlu.int8.onnx",
        access,
        b"openlife-pack",
        &[("x-openlife-format", "7")],
    )
    .await;
    assert_eq!(status, 200);

    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/other_app_pack/nlu.int8.onnx",
        access,
        b"other-pack",
        &[("x-openlife-format", "7")],
    )
    .await;
    assert_eq!(status, 200);

    let (status, _) = put_bytes(
        &app,
        "/v1/models/command/other_app_pack/lineage.json",
        access,
        br#"{"format":7,"app":"tacticmap"}"#,
        &[],
    )
    .await;
    assert_eq!(status, 200);

    let (status, list) = get_auth(&app, "/v1/models", access).await;
    assert_eq!(status, 200, "{list:?}");
    let versions: Vec<&str> = list["models"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["version"].as_str().unwrap())
        .collect();
    assert!(versions.contains(&"light_2026.12.30.0217"));
    assert!(!versions.contains(&"other_app_pack"));
}

async fn delete_auth(app: &axum::Router, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::builder().method("DELETE").uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let res = app
        .clone()
        .oneshot(builder.body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    (res.status(), json_body(res).await)
}
