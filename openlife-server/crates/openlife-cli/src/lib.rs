pub mod client;
pub mod config;
pub mod mcp;
pub mod tools;

use crate::client::Client;
use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::{json, Value};

#[derive(Parser, Debug)]
#[command(name = "openlife", version = openlife_core::VERSION, about = "OpenLife thin client")]
struct Cli {
    #[arg(long, global = true, env = "OPENLIFE_URL")]
    url: Option<String>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Health,
    Login {
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },
    ApiKey {
        #[arg(long, default_value = "cli")]
        name: String,
    },
    Invite,
    Mcp,
    #[command(subcommand)]
    Tasks(TasksCmd),
    #[command(subcommand)]
    Goals(GoalsCmd),
    #[command(subcommand)]
    Habits(HabitsCmd),
    #[command(subcommand)]
    Notes(NotesCmd),
    #[command(subcommand)]
    Projects(ProjectsCmd),
    #[command(subcommand)]
    Finance(FinanceCmd),
}

#[derive(Subcommand, Debug)]
enum TasksCmd {
    List,
    Add {
        title: String,
        #[arg(long)]
        inbox: bool,
    },
    Complete {
        id: String,
    },
    Inbox,
    Today,
}

#[derive(Subcommand, Debug)]
enum GoalsCmd {
    List,
    Add { name: String },
    Progress { id: String, value: f64 },
}

#[derive(Subcommand, Debug)]
enum HabitsCmd {
    List,
    Log {
        id: String,
        #[arg(long)]
        date: Option<String>,
    },
    Today,
}

#[derive(Subcommand, Debug)]
enum NotesCmd {
    List,
    Add {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        content: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
enum ProjectsCmd {
    List,
    Add { name: String },
}

#[derive(Subcommand, Debug)]
enum FinanceCmd {
    Books,
    Summary {
        id: String,
    },
    Tx {
        #[command(subcommand)]
        cmd: TxCmd,
    },
}

#[derive(Subcommand, Debug)]
enum TxCmd {
    Add {
        #[arg(long)]
        book: String,
        #[arg(long)]
        account: String,
        #[arg(long)]
        category: Option<String>,
        #[arg(long = "type")]
        txn_type: String,
        #[arg(long)]
        amount: i64,
        #[arg(long)]
        note: Option<String>,
    },
}

pub async fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    if matches!(cli.command, Commands::Mcp) {
        return mcp::run().await;
    }
    let creds = config::load();
    let url = config::resolve_url(cli.url.as_deref(), &creds);
    let client = Client::new(
        url.clone(),
        config::resolve_token(&creds),
        config::resolve_api_key(&creds),
    )?;
    match cli.command {
        Commands::Health => print_out(cli.json, client.get("/health").await?),
        Commands::Login { email, password } => {
            let body = json!({ "email": email, "password": password });
            let tokens = client.post("/v1/auth/token", &body).await?;
            let mut next = creds;
            next.url = Some(url);
            next.access_token = tokens
                .get("access_token")
                .and_then(Value::as_str)
                .map(str::to_owned);
            next.refresh_token = tokens
                .get("refresh_token")
                .and_then(Value::as_str)
                .map(str::to_owned);
            config::save(&next)?;
            print_out(cli.json, json!({ "ok": true, "email": email }));
        }
        Commands::ApiKey { name } => {
            client.require_auth()?;
            let created = client
                .post("/v1/auth/api-keys", &json!({ "name": name }))
                .await?;
            let mut next = creds;
            next.url = Some(url);
            next.api_key = created
                .get("key")
                .and_then(Value::as_str)
                .map(str::to_owned);
            config::save(&next)?;
            print_out(cli.json, created);
        }
        Commands::Invite => {
            client.require_auth()?;
            print_out(cli.json, client.post("/v1/auth/invite", &json!({})).await?);
        }
        Commands::Mcp => unreachable!("handled above"),
        Commands::Tasks(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                TasksCmd::List => tools::dispatch(&client, "list_tasks", json!({})).await?,
                TasksCmd::Add { title, inbox } => {
                    tools::dispatch(
                        &client,
                        "create_task",
                        json!({ "title": title, "is_inbox": inbox }),
                    )
                    .await?
                }
                TasksCmd::Complete { id } => {
                    tools::dispatch(&client, "complete_task", json!({ "id": id })).await?
                }
                TasksCmd::Inbox => tools::dispatch(&client, "list_inbox", json!({})).await?,
                TasksCmd::Today => tools::dispatch(&client, "list_today", json!({})).await?,
            };
            print_out(cli.json, value);
        }
        Commands::Goals(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                GoalsCmd::List => tools::dispatch(&client, "list_goals", json!({})).await?,
                GoalsCmd::Add { name } => {
                    tools::dispatch(&client, "create_goal", json!({ "name": name })).await?
                }
                GoalsCmd::Progress { id, value } => {
                    tools::dispatch(
                        &client,
                        "add_goal_progress",
                        json!({ "id": id, "value": value }),
                    )
                    .await?
                }
            };
            print_out(cli.json, value);
        }
        Commands::Habits(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                HabitsCmd::List => tools::dispatch(&client, "list_habits", json!({})).await?,
                HabitsCmd::Log { id, date } => {
                    let mut args = json!({ "id": id });
                    if let Some(date) = date {
                        args["date"] = json!(date);
                    }
                    tools::dispatch(&client, "log_habit", args).await?
                }
                HabitsCmd::Today => {
                    tools::dispatch(&client, "list_habits_today", json!({})).await?
                }
            };
            print_out(cli.json, value);
        }
        Commands::Notes(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                NotesCmd::List => tools::dispatch(&client, "list_notes", json!({})).await?,
                NotesCmd::Add { title, content } => {
                    tools::dispatch(
                        &client,
                        "create_note",
                        json!({ "title": title, "content": content }),
                    )
                    .await?
                }
            };
            print_out(cli.json, value);
        }
        Commands::Projects(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                ProjectsCmd::List => tools::dispatch(&client, "list_projects", json!({})).await?,
                ProjectsCmd::Add { name } => {
                    tools::dispatch(&client, "create_project", json!({ "name": name })).await?
                }
            };
            print_out(cli.json, value);
        }
        Commands::Finance(cmd) => {
            client.require_auth()?;
            let value = match cmd {
                FinanceCmd::Books => tools::dispatch(&client, "list_books", json!({})).await?,
                FinanceCmd::Summary { id } => {
                    tools::dispatch(&client, "get_book_summary", json!({ "id": id })).await?
                }
                FinanceCmd::Tx { cmd } => match cmd {
                    TxCmd::Add {
                        book,
                        account,
                        category,
                        txn_type,
                        amount,
                        note,
                    } => {
                        let mut body = json!({
                            "budget_book_id": book,
                            "account_id": account,
                            "type": txn_type,
                            "amount_minor": amount
                        });
                        if let Some(category) = category {
                            body["category_id"] = json!(category);
                        }
                        if let Some(note) = note {
                            body["note"] = json!(note);
                        }
                        tools::dispatch(&client, "add_transaction", body).await?
                    }
                },
            };
            print_out(cli.json, value);
        }
    }
    Ok(())
}

fn print_out(json_mode: bool, value: Value) {
    if json_mode {
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string())
        );
        return;
    }
    match &value {
        Value::Array(items) => {
            if items.is_empty() {
                return;
            }
            for item in items {
                println!("{}", human_row(item));
            }
        }
        other => {
            println!(
                "{}",
                serde_json::to_string_pretty(other).unwrap_or_else(|_| other.to_string())
            );
        }
    }
}

fn human_row(v: &Value) -> String {
    let id = v.get("id").and_then(Value::as_str).unwrap_or("-");
    let title = v
        .get("title")
        .or_else(|| v.get("name"))
        .or_else(|| v.get("email"))
        .and_then(Value::as_str)
        .unwrap_or("");
    format!("{id}\t{title}")
}
