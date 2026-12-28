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

fn id_path(prefix: &str, args: &Value) -> Result<String> {
    Ok(format!("{prefix}/{}", arg_str(args, "id")?))
}

fn with_query(path: &str, args: &Value, keys: &[&str]) -> String {
    let mut q = vec![];
    for key in keys {
        if let Some(v) = args.get(*key).and_then(Value::as_str) {
            q.push(format!("{key}={v}"));
        }
    }
    if q.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", q.join("&"))
    }
}

pub async fn dispatch(client: &Client, name: &str, args: Value) -> Result<Value> {
    let args = if args.is_null() { json!({}) } else { args };
    match name {
        "get_me" => client.get("/v1/users/me").await,
        "list_users" => client.get("/v1/auth/users").await,

        "list_projects" => client.get("/v1/projects").await,
        "get_project" => client.get(&id_path("/v1/projects", &args)?).await,
        "create_project" => client.post("/v1/projects", &args).await,
        "update_project" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/projects/{id}"), &body).await
        }
        "delete_project" => client.delete(&id_path("/v1/projects", &args)?).await,

        "list_tasks" => client.get("/v1/tasks").await,
        "get_task" => client.get(&id_path("/v1/tasks", &args)?).await,
        "create_task" => client.post("/v1/tasks", &args).await,
        "update_task" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/tasks/{id}"), &body).await
        }
        "delete_task" => client.delete(&id_path("/v1/tasks", &args)?).await,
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
        "get_goal" => client.get(&id_path("/v1/goals", &args)?).await,
        "create_goal" => client.post("/v1/goals", &args).await,
        "update_goal" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/goals/{id}"), &body).await
        }
        "delete_goal" => client.delete(&id_path("/v1/goals", &args)?).await,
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
        "get_habit" => client.get(&id_path("/v1/habits", &args)?).await,
        "create_habit" => client.post("/v1/habits", &args).await,
        "update_habit" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/habits/{id}"), &body).await
        }
        "delete_habit" => client.delete(&id_path("/v1/habits", &args)?).await,
        "log_habit" => {
            let (id, body) = take_id(&args)?;
            client.post(&format!("/v1/habits/{id}/log"), &body).await
        }
        "list_habits_today" => client.get("/v1/habits/today").await,
        "list_habit_entries" => {
            let id = arg_str(&args, "id")?;
            let path = with_query(&format!("/v1/habits/{id}/entries"), &args, &["from", "to"]);
            client.get(&path).await
        }

        "list_notes" => client.get("/v1/notes").await,
        "get_note" => client.get(&id_path("/v1/notes", &args)?).await,
        "create_note" => client.post("/v1/notes", &args).await,
        "update_note" => {
            let (id, body) = take_id(&args)?;
            client.patch(&format!("/v1/notes/{id}"), &body).await
        }
        "delete_note" => client.delete(&id_path("/v1/notes", &args)?).await,

        "list_books" => client.get("/v1/finance/books").await,
        "get_book" => client.get(&id_path("/v1/finance/books", &args)?).await,
        "create_book" => client.post("/v1/finance/books", &args).await,
        "update_book" => {
            let (id, body) = take_id(&args)?;
            client
                .patch(&format!("/v1/finance/books/{id}"), &body)
                .await
        }
        "delete_book" => client.delete(&id_path("/v1/finance/books", &args)?).await,
        "get_book_summary" => {
            client
                .get(&format!(
                    "/v1/finance/books/{}/summary",
                    arg_str(&args, "id")?
                ))
                .await
        }

        "list_accounts" => client.get("/v1/finance/accounts").await,
        "get_account" => client.get(&id_path("/v1/finance/accounts", &args)?).await,
        "create_account" => client.post("/v1/finance/accounts", &args).await,
        "update_account" => {
            let (id, body) = take_id(&args)?;
            client
                .patch(&format!("/v1/finance/accounts/{id}"), &body)
                .await
        }
        "delete_account" => {
            client
                .delete(&id_path("/v1/finance/accounts", &args)?)
                .await
        }

        "list_categories" => client.get("/v1/finance/categories").await,
        "get_category" => client.get(&id_path("/v1/finance/categories", &args)?).await,
        "create_category" => client.post("/v1/finance/categories", &args).await,
        "update_category" => {
            let (id, body) = take_id(&args)?;
            client
                .patch(&format!("/v1/finance/categories/{id}"), &body)
                .await
        }
        "delete_category" => {
            client
                .delete(&id_path("/v1/finance/categories", &args)?)
                .await
        }

        "list_transactions" => {
            client
                .get(&with_query(
                    "/v1/finance/transactions",
                    &args,
                    &["book_id", "account_id", "category_id", "type", "from", "to"],
                ))
                .await
        }
        "get_transaction" => {
            client
                .get(&id_path("/v1/finance/transactions", &args)?)
                .await
        }
        "add_transaction" => client.post("/v1/finance/transactions", &args).await,
        "update_transaction" => {
            let (id, body) = take_id(&args)?;
            client
                .patch(&format!("/v1/finance/transactions/{id}"), &body)
                .await
        }
        "delete_transaction" => {
            client
                .delete(&id_path("/v1/finance/transactions", &args)?)
                .await
        }

        "list_budgets" => client.get("/v1/finance/budgets").await,
        "get_budget" => client.get(&id_path("/v1/finance/budgets", &args)?).await,
        "create_budget" => client.post("/v1/finance/budgets", &args).await,
        "update_budget" => {
            let (id, body) = take_id(&args)?;
            client
                .patch(&format!("/v1/finance/budgets/{id}"), &body)
                .await
        }
        "delete_budget" => client.delete(&id_path("/v1/finance/budgets", &args)?).await,

        other => bail!("unknown tool `{other}`"),
    }
}
