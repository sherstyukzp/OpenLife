//! Two phones and one server: nothing one phone does may get lost on the way to the other.

use axum::http::{Method, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use openlife_server::{db, router, AppState, Config};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use tower::ServiceExt;

struct Server {
    app: Router,
    token: String,
}

impl Server {
    async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let cfg = Config::for_test(dir.path(), "test-secret-key-32-bytes-minimum!");
        let pool = db::connect(&cfg.database_path()).await.unwrap();
        db::migrate(&pool).await.unwrap();
        std::mem::forget(dir);
        let mut server = Self {
            app: router(AppState::new(pool, cfg)),
            token: String::new(),
        };
        let user = json!({"email": "a@home.local", "password": "secret1"});
        let (status, tokens) = server.call(Method::POST, "/v1/auth/register", user).await;
        assert_eq!(status, 200, "{tokens}");
        server.token = tokens["access_token"].as_str().unwrap().into();
        server
    }

    async fn call(&self, method: Method, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", self.token))
            .body(axum::body::Body::from(body.to_string()))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes);
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(json!({ "raw": text })),
        )
    }

    async fn ok(&self, method: Method, uri: &str, body: Value) -> Value {
        let (status, value) = self.call(method, uri, body).await;
        assert_eq!(status, 200, "{uri}: {value}");
        value
    }

    async fn get(&self, uri: &str) -> Value {
        self.ok(Method::GET, uri, json!({})).await
    }
}

/// Keeps what a phone keeps: entities with their base version, a queue of edits and a cursor.
struct Phone<'a> {
    server: &'a Server,
    id: &'static str,
    cursor: i64,
    sends_cursor: bool,
    entities: BTreeMap<String, (i64, Value)>,
    queue: Vec<Value>,
    mutations: usize,
}

impl<'a> Phone<'a> {
    fn new(server: &'a Server, id: &'static str, sends_cursor: bool) -> Self {
        Self {
            server,
            id,
            cursor: 0,
            sends_cursor,
            entities: BTreeMap::new(),
            queue: vec![],
            mutations: 0,
        }
    }

    fn edit(&mut self, kind: &str, id: &str, payload: Value, deleted: bool) {
        let base = self.entities.get(id).map_or(0, |e| e.0);
        self.mutations += 1;
        self.queue.push(json!({
            "entity_type": kind, "client_id": id, "updated_at": "2026-12-30T10:00:00Z",
            "is_archived": deleted, "base_version": base, "version": base + 1,
            "device_id": self.id, "mutation_id": format!("{}-{}", self.id, self.mutations),
            "payload": payload.clone(),
        }));
        if deleted {
            self.entities.remove(id);
        } else {
            self.entities.insert(id.into(), (base, payload));
        }
    }

    async fn push(&mut self) -> Vec<Value> {
        let records = std::mem::take(&mut self.queue);
        if records.is_empty() {
            return vec![];
        }
        let mut body = json!({"device_id": self.id, "records": records});
        if self.sends_cursor {
            body["since_version"] = json!(self.cursor);
        }
        let resp = self.server.ok(Method::POST, "/v1/sync/push", body).await;
        let results = resp["results"].as_array().unwrap().clone();
        for r in &results {
            if r["status"] == "accepted" {
                if let Some(e) = self.entities.get_mut(r["client_id"].as_str().unwrap()) {
                    e.0 = r["server_version"].as_i64().unwrap();
                }
            }
        }
        // Exactly what the iOS client does today: the push answer becomes the pull cursor.
        self.cursor = resp["sync_version"].as_i64().unwrap();
        results
    }

    async fn pull(&mut self) {
        let uri = format!("/v1/sync/pull?since_version={}", self.cursor);
        let page = self.server.get(&uri).await;
        for r in page["records"].as_array().unwrap() {
            let id = r["client_id"].as_str().unwrap().to_string();
            // iOS decodes a task before it looks at `is_archived`.
            if r["entity_type"] == "task" {
                assert!(r["payload"]["title"].is_string(), "undecodable: {r}");
            }
            if r["is_archived"] == true {
                self.entities.remove(&id);
            } else {
                let version = r["version"].as_i64().unwrap();
                self.entities.insert(id, (version, r["payload"].clone()));
            }
        }
        self.cursor = page["sync_version"].as_i64().unwrap();
    }

    async fn sync(&mut self) -> Vec<Value> {
        let results = self.push().await;
        self.pull().await;
        results
    }

    fn field(&self, id: &str, field: &str) -> &Value {
        &self.entities[id].1[field]
    }
}

fn statuses(results: &[Value]) -> Vec<&str> {
    results
        .iter()
        .map(|r| r["status"].as_str().unwrap())
        .collect()
}

async fn full_cycle(sends_cursor: bool) {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", sends_cursor);
    let mut b = Phone::new(&server, "phone-b", sends_cursor);

    // Create on both phones at once. A pushes last and must still see what B made.
    a.edit("task", "t1", json!({"title": "Купити кросівки"}), false);
    b.edit("task", "t2", json!({"title": "Подзвонити мамі"}), false);
    b.edit("goal", "g1", json!({"name": "Марафон"}), false);
    b.sync().await;
    a.sync().await;
    b.sync().await;
    for phone in [&a, &b] {
        assert_eq!(phone.entities.len(), 3, "{}", phone.id);
        assert_eq!(phone.field("t1", "title"), "Купити кросівки");
        assert_eq!(phone.field("t2", "title"), "Подзвонити мамі");
        assert_eq!(phone.field("g1", "name"), "Марафон");
    }

    // Edit and complete offline: two edits of one task in one push.
    a.edit("task", "t2", json!({"title": "Подзвонити батькам"}), false);
    let done = json!({"title": "Подзвонити батькам", "completed_at": "2026-12-30T11:00:00Z"});
    a.edit("task", "t2", done, false);
    assert_eq!(statuses(&a.sync().await), ["accepted", "accepted"]);
    b.sync().await;
    assert_eq!(b.field("t2", "title"), "Подзвонити батькам");
    assert_eq!(b.field("t2", "completed_at"), "2026-12-30T11:00:00Z");
    let task = server.get("/v1/tasks/t2").await;
    assert_eq!(task["completed_at"], "2026-12-30T11:00:00Z");

    // Delete a task and a goal.
    b.edit("task", "t1", json!({"title": "Купити кросівки"}), true);
    b.edit("goal", "g1", json!({"name": "Марафон"}), true);
    assert_eq!(statuses(&b.sync().await), ["accepted", "accepted"]);
    a.edit("task", "t3", json!({"title": "Своя зміна"}), false);
    a.sync().await;
    b.sync().await;
    for phone in [&a, &b] {
        let ids: Vec<_> = phone.entities.keys().map(String::as_str).collect();
        assert_eq!(ids, ["t2", "t3"], "{}", phone.id);
    }
}

#[tokio::test]
async fn two_phones_lose_nothing() {
    full_cycle(true).await;
}

#[tokio::test]
async fn two_phones_lose_nothing_without_since_version() {
    full_cycle(false).await;
}

#[tokio::test]
async fn failed_pull_is_caught_up_when_the_phone_sends_its_cursor() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);
    b.edit("task", "b1", json!({"title": "від B"}), false);
    b.sync().await;
    a.edit("task", "a1", json!({"title": "раз"}), false);
    a.push().await; // the network drops before the pull
    a.edit("task", "a2", json!({"title": "два"}), false);
    a.sync().await;
    assert_eq!(a.field("b1", "title"), "від B");
}

#[tokio::test]
async fn single_phone_does_not_replay_its_own_changes() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", false);
    a.edit("task", "t1", json!({"title": "раз"}), false);
    a.sync().await;
    a.edit("task", "t2", json!({"title": "два"}), false);
    a.push().await;
    let uri = format!("/v1/sync/pull?since_version={}", a.cursor);
    assert_eq!(server.get(&uri).await["records"], json!([]));
}

#[tokio::test]
async fn real_conflicts_are_still_reported() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);
    a.edit("task", "t1", json!({"title": "спільна"}), false);
    a.edit("task", "t2", json!({"title": "на видалення"}), false);
    a.sync().await;
    b.sync().await;

    a.edit("task", "t1", json!({"title": "від A"}), false);
    a.edit("task", "t2", json!({}), true);
    a.sync().await;
    b.edit("task", "t1", json!({"title": "від B"}), false);
    b.edit("task", "t2", json!({"title": "правка видаленої"}), false);
    assert_eq!(statuses(&b.sync().await), ["conflicted", "conflicted"]);
    assert_eq!(b.field("t1", "title"), "від A");
    assert!(!b.entities.contains_key("t2"), "deleted task came back");

    // Deleting what is already gone is what both wanted.
    b.edit("task", "t2", json!({}), true);
    assert_eq!(statuses(&b.sync().await), ["accepted"]);
}

#[tokio::test]
async fn resent_mutation_is_applied_once() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);
    a.edit("task", "t1", json!({"title": "перша"}), false);
    a.sync().await;
    b.sync().await;
    a.edit("task", "t1", json!({"title": "від A"}), false);
    let lost_answer = a.queue.clone();
    a.sync().await;
    b.sync().await;
    b.edit("task", "t1", json!({"title": "від B"}), false);
    b.sync().await;
    a.queue = lost_answer;
    assert_eq!(statuses(&a.sync().await), ["accepted"]);
    assert_eq!(server.get("/v1/tasks/t1").await["title"], "від B");
}

#[tokio::test]
async fn one_bad_record_does_not_block_the_rest() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    a.edit("task", "ok1", json!({"title": "до"}), false);
    a.edit("task", "bad", json!({"title": "  "}), false);
    a.edit("pigeon", "odd", json!({}), false);
    a.edit("task", "ok2", json!({"title": "після"}), false);
    let results = a.push().await;
    assert_eq!(
        statuses(&results),
        ["accepted", "rejected", "rejected", "accepted"]
    );
    assert_eq!(results[1]["error"], "Назва порожня");
    assert_eq!(server.get("/v1/tasks").await.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn payload_rebuilt_from_strings_is_understood() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    a.edit("goal", "g1", json!({"name": 2027, "is_favorite": 0}), false);
    a.edit(
        "project",
        "p1",
        json!({"name": "Дім", "is_favorite": 1}),
        false,
    );
    a.edit("note", "n1", json!({"title": 112, "is_pinned": 1}), false);
    assert_eq!(statuses(&a.sync().await), ["accepted"; 3]);
    assert_eq!(server.get("/v1/goals/g1").await["name"], "2027");
    assert_eq!(server.get("/v1/projects/p1").await["is_favorite"], true);
    assert_eq!(server.get("/v1/notes/n1").await["title"], "112");
}

#[tokio::test]
async fn deleted_notes_and_habits_disappear_on_the_other_phone() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);
    a.edit("note", "n1", json!({"title": "Нотатка"}), false);
    a.edit("habit", "h1", json!({"name": "Зарядка"}), false);
    a.sync().await;
    b.sync().await;
    assert_eq!(b.entities.len(), 2);
    a.edit("note", "n1", json!({"title": "Нотатка"}), true);
    a.edit("habit", "h1", json!({"name": "Зарядка"}), true);
    a.sync().await;
    b.sync().await;
    assert!(b.entities.is_empty(), "{:?}", b.entities);
}

#[tokio::test]
async fn rest_changes_reach_the_phone() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    a.edit("task", "t1", json!({"title": "Задача"}), false);
    a.sync().await;
    server
        .ok(Method::POST, "/v1/tasks/t1/complete", json!({}))
        .await;
    a.sync().await;
    assert!(a.field("t1", "completed_at").is_string());
    server
        .ok(Method::POST, "/v1/tasks/t1/uncomplete", json!({}))
        .await;
    a.sync().await;
    assert!(a.field("t1", "completed_at").is_null());
    server.ok(Method::DELETE, "/v1/tasks/t1", json!({})).await;
    a.sync().await;
    assert!(a.entities.is_empty());
}

#[tokio::test]
async fn deleting_a_project_or_goal_keeps_its_tasks_without_the_link() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);
    // The task goes first on purpose: links do not depend on the order inside a push.
    let task = json!({"title": "Фарба", "project_client_id": "p1", "goal_client_id": "g1"});
    a.edit("task", "t1", task, false);
    a.edit(
        "goal",
        "g1",
        json!({"name": "Ремонт", "project_client_id": "p1"}),
        false,
    );
    a.edit("project", "p1", json!({"name": "Дім"}), false);
    a.edit(
        "note",
        "n1",
        json!({"title": "Кольори", "project_client_id": "p1"}),
        false,
    );
    a.edit(
        "habit",
        "h1",
        json!({"name": "Прибирання", "goal_client_id": "g1"}),
        false,
    );
    assert_eq!(statuses(&a.sync().await), ["accepted"; 5]);
    b.sync().await;
    assert_eq!(b.field("t1", "project_client_id"), "p1");
    assert_eq!(b.field("t1", "goal_client_id"), "g1");

    a.edit("project", "p1", json!({"name": "Дім"}), true);
    a.sync().await;
    server.ok(Method::DELETE, "/v1/goals/g1", json!({})).await;
    a.sync().await;
    b.sync().await;
    for phone in [&a, &b] {
        let ids: Vec<_> = phone.entities.keys().map(String::as_str).collect();
        assert_eq!(ids, ["h1", "n1", "t1"], "{}", phone.id);
        assert!(phone.field("t1", "project_client_id").is_null());
        assert!(phone.field("t1", "goal_client_id").is_null());
        assert!(phone.field("n1", "project_client_id").is_null());
        assert!(phone.field("h1", "goal_client_id").is_null());
    }

    // A late edit that still names the deleted project keeps the task and drops the link.
    let late = json!({"title": "Фарба біла", "project_client_id": "p1"});
    b.edit("task", "t1", late, false);
    assert_eq!(statuses(&b.sync().await), ["accepted"]);
    assert_eq!(b.field("t1", "title"), "Фарба біла");
    assert!(b.field("t1", "project_client_id").is_null());
}

#[tokio::test]
async fn rest_validates_names_dates_and_links() {
    let server = Server::start().await;
    for (uri, body) in [
        ("/v1/tasks", json!({"title": " "})),
        ("/v1/goals", json!({"name": ""})),
        ("/v1/projects", json!({"name": ""})),
        ("/v1/tasks", json!({"title": "x", "due_date": "завтра"})),
        (
            "/v1/goals",
            json!({"name": "x", "target_date": "2026-02-30"}),
        ),
        ("/v1/tasks", json!({"title": "x", "goal_client_id": "nope"})),
        (
            "/v1/goals",
            json!({"name": "x", "project_client_id": "nope"}),
        ),
    ] {
        let (status, answer) = server.call(Method::POST, uri, body.clone()).await;
        assert_eq!(status, 422, "{uri} {body}: {answer}");
        assert_eq!(answer["error"]["code"], "validation");
    }
    let task = json!({"title": "x", "client_id": "same", "due_date": "2026-12-31"});
    server.ok(Method::POST, "/v1/tasks", task.clone()).await;
    let (status, _) = server.call(Method::POST, "/v1/tasks", task).await;
    assert_eq!(status, 409);
    let (status, _) = server
        .call(Method::PATCH, "/v1/tasks/same", json!({"title": ""}))
        .await;
    assert_eq!(status, 422);
    assert_eq!(server.get("/v1/tasks").await.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn null_clears_a_field_and_a_missing_one_stays() {
    let server = Server::start().await;
    server
        .ok(
            Method::POST,
            "/v1/goals",
            json!({"name": "Ціль", "client_id": "g1"}),
        )
        .await;
    let task = json!({"title": "x", "client_id": "t1", "notes": "n", "due_date": "2026-12-31", "goal_client_id": "g1"});
    server.ok(Method::POST, "/v1/tasks", task).await;
    let patch = json!({"due_date": null, "goal_client_id": null});
    let task = server.ok(Method::PATCH, "/v1/tasks/t1", patch).await;
    assert!(task["due_date"].is_null() && task["goal_client_id"].is_null());
    assert_eq!(task["notes"], "n");
}

#[tokio::test]
async fn tasks_filter_by_link_and_drive_goal_progress() {
    let server = Server::start().await;
    server
        .ok(
            Method::POST,
            "/v1/projects",
            json!({"name": "П", "client_id": "p1"}),
        )
        .await;
    let goal = json!({"name": "Ц", "client_id": "g1", "project_client_id": "p1"});
    server.ok(Method::POST, "/v1/goals", goal).await;
    server
        .ok(
            Method::POST,
            "/v1/goals",
            json!({"name": "Інша", "client_id": "g2"}),
        )
        .await;
    for (id, goal, project) in [
        ("t1", Some("g1"), None),
        ("t2", Some("g1"), Some("p1")),
        ("t3", None, Some("p1")),
        ("t4", None, None),
    ] {
        let task = json!({"title": id, "client_id": id, "goal_client_id": goal, "project_client_id": project});
        server.ok(Method::POST, "/v1/tasks", task).await;
    }
    server
        .ok(Method::POST, "/v1/tasks/t1/complete", json!({}))
        .await;
    for (query, expected) in [
        ("goal_client_id=g1", vec!["t1", "t2"]),
        ("project_client_id=p1", vec!["t2", "t3"]),
        ("goal_client_id=g1&completed=false", vec!["t2"]),
        ("completed=true", vec!["t1"]),
        ("goal_client_id=nope", vec![]),
    ] {
        let list = server.get(&format!("/v1/tasks?{query}")).await;
        let ids: Vec<_> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, expected, "{query}");
    }
    let goals = server.get("/v1/goals?project_client_id=p1").await;
    assert_eq!(goals.as_array().unwrap().len(), 1);
    assert_eq!(goals[0]["progress_current_value"], 50.0);
    assert_eq!(
        server.get("/v1/goals/g2").await["progress_current_value"],
        0.0
    );
}

#[tokio::test]
async fn folders_and_channels_sync_between_phones() {
    let server = Server::start().await;
    let mut a = Phone::new(&server, "phone-a", true);
    let mut b = Phone::new(&server, "phone-b", true);

    a.edit(
        "folder",
        "f1",
        json!({"name": "Проєкти", "sort_order": 0, "is_expanded": true}),
        false,
    );
    a.edit(
        "channel",
        "c1",
        json!({
            "name": "chat",
            "summary": "Робочий чат",
            "tint": "green",
            "symbol": "chat",
            "folder_client_id": "f1",
            "sort_order": 0
        }),
        false,
    );
    assert_eq!(statuses(&a.sync().await), ["accepted", "accepted"]);
    b.sync().await;
    assert_eq!(b.field("f1", "name"), "Проєкти");
    assert_eq!(b.field("c1", "name"), "chat");
    assert_eq!(b.field("c1", "folder_client_id"), "f1");

    a.edit(
        "channel",
        "c1",
        json!({
            "name": "openlife",
            "summary": "LAN",
            "tint": "blue",
            "symbol": "bolt",
            "folder_client_id": "f1",
            "sort_order": 1
        }),
        false,
    );
    a.sync().await;
    b.sync().await;
    assert_eq!(b.field("c1", "name"), "openlife");
    assert_eq!(b.field("c1", "tint"), "blue");

    a.edit("channel", "c1", json!({"name": "openlife"}), true);
    a.sync().await;
    b.sync().await;
    assert!(!b.entities.contains_key("c1"));
}
