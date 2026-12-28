use crate::client::Client;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};

fn arg_str<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing string argument `{key}`"))
}

fn take_id(args: &Value) -> Result<(&str, Value)> {
    let id = arg_str(args, "id")?;
    let mut rest = args.clone();
    if let Some(obj) = rest.as_object_mut() {
        obj.remove("id");
    }
    Ok((id, rest))
}

pub async fn dispatch(client: &Client, name: &str, args: Value) -> Result<Value> {
    let args = if args.is_null() { json!({}) } else { args };
    match name {
        "list_projects" => client.get("/v1/projects").await,
        "get_project" => {
            client
                .get(&format!("/v1/projects/{}", arg_str(&args, "id")?))
                .await
        }
        "create_project" => client.post("/v1/projects", &args).await,
        "update_project" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/projects/{id}"), &body).await
        }
        "list_tasks" => client.get("/v1/tasks").await,
        "get_task" => {
            client
                .get(&format!("/v1/tasks/{}", arg_str(&args, "id")?))
                .await
        }
        "create_task" => client.post("/v1/tasks", &args).await,
        "update_task" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/tasks/{id}"), &body).await
        }
        "complete_task" => {
            client
                .post(
                    &format!("/v1/tasks/{}/complete", arg_str(&args, "id")?),
                    &json!({}),
                )
                .await
        }
        "uncomplete_task" => {
            client
                .post(
                    &format!("/v1/tasks/{}/uncomplete", arg_str(&args, "id")?),
                    &json!({}),
                )
                .await
        }
        "list_inbox" => client.get("/v1/tasks/filter/inbox").await,
        "list_today" => client.get("/v1/tasks/filter/today").await,
        "list_goals" => client.get("/v1/goals").await,
        "get_goal" => {
            client
                .get(&format!("/v1/goals/{}", arg_str(&args, "id")?))
                .await
        }
        "create_goal" => client.post("/v1/goals", &args).await,
        "update_goal" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/goals/{id}"), &body).await
        }
        "add_goal_progress" => {
            let (id, body) = take_id(&args)?;
            client
                .post(&format!("/v1/goals/{id}/progress"), &body)
                .await
        }
        "list_goal_progress" => {
            client
                .get(&format!("/v1/goals/{}/progress", arg_str(&args, "id")?))
                .await
        }
        "list_habits" => client.get("/v1/habits").await,
        "get_habit" => {
            client
                .get(&format!("/v1/habits/{}", arg_str(&args, "id")?))
                .await
        }
        "create_habit" => client.post("/v1/habits", &args).await,
        "log_habit" => {
            let (id, body) = take_id(&args)?;
            client.post(&format!("/v1/habits/{id}/log"), &body).await
        }
        "list_habits_today" => client.get("/v1/habits/today").await,
        "list_habit_entries" => {
            let id = arg_str(&args, "id")?;
            let mut path = format!("/v1/habits/{id}/entries");
            let mut q = vec![];
            if let Some(from) = args.get("from").and_then(Value::as_str) {
                q.push(format!("from={from}"));
            }
            if let Some(to) = args.get("to").and_then(Value::as_str) {
                q.push(format!("to={to}"));
            }
            if !q.is_empty() {
                path.push('?');
                path.push_str(&q.join("&"));
            }
            client.get(&path).await
        }
        "list_notes" => client.get("/v1/notes").await,
        "get_note" => {
            client
                .get(&format!("/v1/notes/{}", arg_str(&args, "id")?))
                .await
        }
        "create_note" => client.post("/v1/notes", &args).await,
        "update_note" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/notes/{id}"), &body).await
        }
        "list_books" => client.get("/v1/finance/books").await,
        "get_book_summary" => {
            client
                .get(&format!(
                    "/v1/finance/books/{}/summary",
                    arg_str(&args, "id")?
                ))
                .await
        }
        "list_accounts" => client.get("/v1/finance/accounts").await,
        "list_categories" => client.get("/v1/finance/categories").await,
        "list_transactions" => {
            let mut q = vec![];
            for key in ["book_id", "account_id", "category_id", "type", "from", "to"] {
                if let Some(v) = args.get(key).and_then(Value::as_str) {
                    q.push(format!("{key}={v}"));
                }
            }
            let path = if q.is_empty() {
                "/v1/finance/transactions".into()
            } else {
                format!("/v1/finance/transactions?{}", q.join("&"))
            };
            client.get(&path).await
        }
        "add_transaction" => client.post("/v1/finance/transactions", &args).await,
        "list_budgets" => client.get("/v1/finance/budgets").await,
        other => bail!("unknown tool `{other}`"),
    }
}
