pub mod client;
pub mod config;
pub mod mcp;
mod repl;
mod session;
pub mod tools;

use crate::session::{print_out, Session};
use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Parser, Debug)]
#[command(
    name = "openlife",
    version = openlife_core::VERSION,
    about = "OpenLife thin client. No command starts an interactive prompt."
)]
struct Cli {
    #[arg(long, global = true, env = "OPENLIFE_URL")]
    url: Option<String>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Option<Commands>,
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
    Register {
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
        #[arg(long)]
        invite: Option<String>,
        #[arg(long)]
        name: Option<String>,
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
    match cli.command {
        None => crate::repl::run(cli.url, cli.json).await,
        Some(Commands::Mcp) => mcp::run().await,
        Some(cmd) => run_oneshot(cli.url, cli.json, cmd).await,
    }
}

async fn run_oneshot(url: Option<String>, json: bool, command: Commands) -> Result<()> {
    let mut session = Session::from_cli(url.as_deref(), json)?;
    match command {
        Commands::Mcp => unreachable!("handled above"),
        Commands::Health => print_out(json, session.health().await?),
        Commands::Login { email, password } => {
            print_out(json, session.login(&email, &password).await?);
        }
        Commands::Register {
            email,
            password,
            invite,
            name,
        } => {
            print_out(
                json,
                session
                    .register(&email, &password, invite.as_deref(), name.as_deref())
                    .await?,
            );
        }
        Commands::ApiKey { name } => {
            session.client().require_auth()?;
            let created = session
                .client()
                .post("/v1/auth/api-keys", &json!({ "name": name }))
                .await?;
            session.save_api_key(&created)?;
            print_out(json, created);
        }
        Commands::Invite => print_out(json, session.invite().await?),
        Commands::Tasks(cmd) => {
            let value = match cmd {
                TasksCmd::List => session.tasks_list().await?,
                TasksCmd::Add { title, inbox } => session.tasks_add(&title, inbox).await?,
                TasksCmd::Complete { id } => {
                    session.client().require_auth()?;
                    crate::tools::dispatch(session.client(), "complete_task", json!({ "id": id }))
                        .await?
                }
                TasksCmd::Inbox => {
                    session.client().require_auth()?;
                    crate::tools::dispatch(session.client(), "list_inbox", json!({})).await?
                }
                TasksCmd::Today => {
                    session.client().require_auth()?;
                    crate::tools::dispatch(session.client(), "list_today", json!({})).await?
                }
            };
            print_out(json, value);
        }
        Commands::Goals(cmd) => {
            session.client().require_auth()?;
            let value = match cmd {
                GoalsCmd::List => {
                    crate::tools::dispatch(session.client(), "list_goals", json!({})).await?
                }
                GoalsCmd::Add { name } => {
                    crate::tools::dispatch(session.client(), "create_goal", json!({ "name": name }))
                        .await?
                }
                GoalsCmd::Progress { id, value } => {
                    crate::tools::dispatch(
                        session.client(),
                        "add_goal_progress",
                        json!({ "id": id, "value": value }),
                    )
                    .await?
                }
            };
            print_out(json, value);
        }
        Commands::Habits(cmd) => {
            session.client().require_auth()?;
            let value = match cmd {
                HabitsCmd::List => {
                    crate::tools::dispatch(session.client(), "list_habits", json!({})).await?
                }
                HabitsCmd::Log { id, date } => {
                    let mut args = json!({ "id": id });
                    if let Some(date) = date {
                        args["date"] = json!(date);
                    }
                    crate::tools::dispatch(session.client(), "log_habit", args).await?
                }
                HabitsCmd::Today => {
                    crate::tools::dispatch(session.client(), "list_habits_today", json!({})).await?
                }
            };
            print_out(json, value);
        }
        Commands::Notes(cmd) => {
            session.client().require_auth()?;
            let value = match cmd {
                NotesCmd::List => {
                    crate::tools::dispatch(session.client(), "list_notes", json!({})).await?
                }
                NotesCmd::Add { title, content } => {
                    crate::tools::dispatch(
                        session.client(),
                        "create_note",
                        json!({ "title": title, "content": content }),
                    )
                    .await?
                }
            };
            print_out(json, value);
        }
        Commands::Projects(cmd) => {
            session.client().require_auth()?;
            let value = match cmd {
                ProjectsCmd::List => {
                    crate::tools::dispatch(session.client(), "list_projects", json!({})).await?
                }
                ProjectsCmd::Add { name } => {
                    crate::tools::dispatch(
                        session.client(),
                        "create_project",
                        json!({ "name": name }),
                    )
                    .await?
                }
            };
            print_out(json, value);
        }
        Commands::Finance(cmd) => {
            session.client().require_auth()?;
            let value = match cmd {
                FinanceCmd::Books => {
                    crate::tools::dispatch(session.client(), "list_books", json!({})).await?
                }
                FinanceCmd::Summary { id } => {
                    crate::tools::dispatch(
                        session.client(),
                        "get_book_summary",
                        json!({ "id": id }),
                    )
                    .await?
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
                        crate::tools::dispatch(session.client(), "add_transaction", body).await?
                    }
                },
            };
            print_out(json, value);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn no_args_opens_repl() {
        let cli = Cli::try_parse_from(["openlife"]).unwrap();
        assert!(cli.command.is_none());
    }

    #[test]
    fn health_oneshot_still_parses() {
        let cli = Cli::try_parse_from(["openlife", "health"]).unwrap();
        assert!(matches!(cli.command, Some(Commands::Health)));
    }

    #[test]
    fn register_oneshot_parses_invite() {
        let cli = Cli::try_parse_from([
            "openlife",
            "register",
            "--email",
            "a@b.c",
            "--password",
            "secret1",
            "--invite",
            "ABC",
        ])
        .unwrap();
        match cli.command {
            Some(Commands::Register { invite, .. }) => {
                assert_eq!(invite.as_deref(), Some("ABC"));
            }
            other => panic!("expected register, got {other:?}"),
        }
    }
}
