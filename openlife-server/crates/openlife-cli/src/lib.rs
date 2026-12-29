pub mod client;
pub mod config;
pub mod mcp;
mod repl;
mod session;
pub mod tools;

use crate::session::{print_out, Session};
use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::{json, Value};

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

#[derive(Subcommand, Debug, Clone, PartialEq)]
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
        #[arg(long, hide = true)]
        invite: Option<String>,
        #[arg(long)]
        name: Option<String>,
    },
    ApiKey {
        #[arg(long, default_value = "cli")]
        name: String,
    },
    Me,
    Users,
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
    #[command(subcommand)]
    Models(ModelsCmd),
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum ModelsCmd {
    List,
    Get {
        kind: String,
        version: String,
        filename: String,
        #[arg(short, long)]
        output: Option<std::path::PathBuf>,
    },
    Put {
        kind: String,
        version: String,
        file: std::path::PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        format: Option<i32>,
        #[arg(long)]
        level: Option<i32>,
        #[arg(long)]
        role: Option<String>,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum TasksCmd {
    List,
    Get {
        id: String,
    },
    Add {
        title: String,
        #[arg(long)]
        inbox: bool,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        goal: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        goal: Option<String>,
        #[arg(long)]
        inbox: Option<bool>,
    },
    Delete {
        id: String,
    },
    Complete {
        id: String,
    },
    Uncomplete {
        id: String,
    },
    Inbox,
    Today,
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum GoalsCmd {
    List,
    Get {
        id: String,
    },
    Add {
        name: String,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        project: Option<String>,
    },
    Delete {
        id: String,
    },
    Progress {
        id: String,
        value: f64,
        #[arg(long)]
        note: Option<String>,
    },
    Logs {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum HabitsCmd {
    List,
    Get {
        id: String,
    },
    Add {
        name: String,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        goal: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        goal: Option<String>,
    },
    Delete {
        id: String,
    },
    Log {
        id: String,
        #[arg(long)]
        date: Option<String>,
    },
    Today,
    Entries {
        id: String,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum NotesCmd {
    List,
    Get {
        id: String,
    },
    Add {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        content: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        content: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum ProjectsCmd {
    List,
    Get {
        id: String,
    },
    Add {
        name: String,
        #[arg(long)]
        notes: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        notes: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum FinanceCmd {
    Books {
        #[command(subcommand)]
        cmd: Option<BooksCmd>,
    },
    Summary {
        id: String,
    },
    #[command(subcommand)]
    Accounts(AccountsCmd),
    #[command(subcommand)]
    Categories(CategoriesCmd),
    Tx {
        #[command(subcommand)]
        cmd: TxCmd,
    },
    #[command(subcommand)]
    Budgets(BudgetsCmd),
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum BooksCmd {
    List,
    Get {
        id: String,
    },
    Add {
        name: String,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
    },
    Delete {
        id: String,
    },
    Summary {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum AccountsCmd {
    List,
    Get {
        id: String,
    },
    Add {
        #[arg(long)]
        book: String,
        name: String,
        #[arg(long = "type", default_value = "cash")]
        account_type: String,
        #[arg(long)]
        currency: Option<String>,
        #[arg(long)]
        balance: Option<i64>,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long = "type")]
        account_type: Option<String>,
        #[arg(long)]
        currency: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum CategoriesCmd {
    List,
    Get {
        id: String,
    },
    Add {
        #[arg(long)]
        book: String,
        name: String,
        #[arg(long, default_value = "expense")]
        kind: String,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        kind: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum TxCmd {
    List {
        #[arg(long)]
        book: Option<String>,
        #[arg(long)]
        account: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long = "type")]
        txn_type: Option<String>,
    },
    Get {
        id: String,
    },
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
    Update {
        id: String,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        amount: Option<i64>,
        #[arg(long = "type")]
        txn_type: Option<String>,
        #[arg(long)]
        account: Option<String>,
        #[arg(long)]
        category: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum BudgetsCmd {
    List,
    Get {
        id: String,
    },
    Add {
        #[arg(long)]
        book: String,
        #[arg(long)]
        category: String,
        name: String,
        #[arg(long)]
        limit: i64,
        #[arg(long = "period", default_value = "monthly")]
        period_type: String,
        #[arg(long)]
        start: String,
        #[arg(long)]
        end: Option<String>,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        limit: Option<i64>,
        #[arg(long = "period")]
        period_type: Option<String>,
        #[arg(long)]
        start: Option<String>,
        #[arg(long)]
        end: Option<String>,
    },
    Delete {
        id: String,
    },
}

fn set_opt(body: &mut Value, key: &str, value: Option<String>) {
    if let Some(value) = value {
        body[key] = json!(value);
    }
}

fn set_opt_bool(body: &mut Value, key: &str, value: Option<bool>) {
    if let Some(value) = value {
        body[key] = json!(value);
    }
}

fn set_opt_i64(body: &mut Value, key: &str, value: Option<i64>) {
    if let Some(value) = value {
        body[key] = json!(value);
    }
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
    let value = exec(&mut session, command).await?;
    print_out(json, value);
    Ok(())
}

pub(crate) async fn exec(session: &mut Session, command: Commands) -> Result<Value> {
    match command {
        Commands::Mcp => unreachable!("handled above"),
        Commands::Health => session.health().await,
        Commands::Login { email, password } => session.login(&email, &password).await,
        Commands::Register {
            email,
            password,
            invite,
            name,
        } => {
            session
                .register(&email, &password, invite.as_deref(), name.as_deref())
                .await
        }
        Commands::ApiKey { name } => {
            session.client().require_auth()?;
            let created = session
                .client()
                .post("/v1/auth/api-keys", &json!({ "name": name }))
                .await?;
            session.save_api_key(&created)?;
            Ok(created)
        }
        Commands::Me => session.call("get_me", json!({})).await,
        Commands::Users => session.call("list_users", json!({})).await,
        Commands::Tasks(cmd) => exec_tasks(session, cmd).await,
        Commands::Goals(cmd) => exec_goals(session, cmd).await,
        Commands::Habits(cmd) => exec_habits(session, cmd).await,
        Commands::Notes(cmd) => exec_notes(session, cmd).await,
        Commands::Projects(cmd) => exec_projects(session, cmd).await,
        Commands::Finance(cmd) => exec_finance(session, cmd).await,
        Commands::Models(cmd) => exec_models(session, cmd).await,
    }
}

async fn exec_models(session: &Session, cmd: ModelsCmd) -> Result<Value> {
    session.client().require_auth()?;
    match cmd {
        ModelsCmd::List => session.client().get("/v1/models").await,
        ModelsCmd::Get {
            kind,
            version,
            filename,
            output,
        } => {
            let path = format!("/v1/models/{kind}/{version}/{filename}");
            let bytes = session.client().get_bytes(&path).await?;
            if let Some(output) = output {
                tokio::fs::write(&output, &bytes).await?;
                Ok(json!({
                    "path": path,
                    "bytes": bytes.len(),
                    "output": output.display().to_string()
                }))
            } else {
                Ok(json!({
                    "path": path,
                    "bytes": bytes.len()
                }))
            }
        }
        ModelsCmd::Put {
            kind,
            version,
            file,
            name,
            format,
            level,
            role,
        } => {
            let filename = name
                .or_else(|| file.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "model.bin".into());
            let bytes = tokio::fs::read(&file).await?;
            let path = format!("/v1/models/{kind}/{version}/{filename}");
            let mut extra = Vec::new();
            let format_s = format.map(|v| v.to_string());
            let level_s = level.map(|v| v.to_string());
            if let Some(value) = format_s.as_deref() {
                extra.push(("x-openlife-format", value));
            }
            if let Some(value) = level_s.as_deref() {
                extra.push(("x-openlife-level", value));
            }
            if let Some(value) = role.as_deref() {
                extra.push(("x-openlife-role", value));
            }
            session.client().put_bytes(&path, bytes, &extra).await
        }
    }
}

async fn exec_tasks(session: &Session, cmd: TasksCmd) -> Result<Value> {
    match cmd {
        TasksCmd::List => session.call("list_tasks", json!({})).await,
        TasksCmd::Get { id } => session.call("get_task", json!({ "id": id })).await,
        TasksCmd::Add {
            title,
            inbox,
            notes,
            project,
            goal,
        } => {
            let mut body = json!({ "title": title, "is_inbox": inbox });
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "project_client_id", project);
            set_opt(&mut body, "goal_client_id", goal);
            session.call("create_task", body).await
        }
        TasksCmd::Update {
            id,
            title,
            notes,
            project,
            goal,
            inbox,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "title", title);
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "project_client_id", project);
            set_opt(&mut body, "goal_client_id", goal);
            set_opt_bool(&mut body, "is_inbox", inbox);
            session.call("update_task", body).await
        }
        TasksCmd::Delete { id } => session.call("delete_task", json!({ "id": id })).await,
        TasksCmd::Complete { id } => session.call("complete_task", json!({ "id": id })).await,
        TasksCmd::Uncomplete { id } => session.call("uncomplete_task", json!({ "id": id })).await,
        TasksCmd::Inbox => session.call("list_inbox", json!({})).await,
        TasksCmd::Today => session.call("list_today", json!({})).await,
    }
}

async fn exec_goals(session: &Session, cmd: GoalsCmd) -> Result<Value> {
    match cmd {
        GoalsCmd::List => session.call("list_goals", json!({})).await,
        GoalsCmd::Get { id } => session.call("get_goal", json!({ "id": id })).await,
        GoalsCmd::Add {
            name,
            notes,
            project,
            status,
        } => {
            let mut body = json!({ "name": name });
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "project_client_id", project);
            set_opt(&mut body, "status", status);
            session.call("create_goal", body).await
        }
        GoalsCmd::Update {
            id,
            name,
            notes,
            status,
            project,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "status", status);
            set_opt(&mut body, "project_client_id", project);
            session.call("update_goal", body).await
        }
        GoalsCmd::Delete { id } => session.call("delete_goal", json!({ "id": id })).await,
        GoalsCmd::Progress { id, value, note } => {
            let mut body = json!({ "id": id, "value": value });
            set_opt(&mut body, "note", note);
            session.call("add_goal_progress", body).await
        }
        GoalsCmd::Logs { id } => {
            session
                .call("list_goal_progress", json!({ "id": id }))
                .await
        }
    }
}

async fn exec_habits(session: &Session, cmd: HabitsCmd) -> Result<Value> {
    match cmd {
        HabitsCmd::List => session.call("list_habits", json!({})).await,
        HabitsCmd::Get { id } => session.call("get_habit", json!({ "id": id })).await,
        HabitsCmd::Add {
            name,
            notes,
            project,
            goal,
        } => {
            let mut body = json!({ "name": name });
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "project_client_id", project);
            set_opt(&mut body, "goal_client_id", goal);
            session.call("create_habit", body).await
        }
        HabitsCmd::Update {
            id,
            name,
            notes,
            project,
            goal,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt(&mut body, "notes", notes);
            set_opt(&mut body, "project_client_id", project);
            set_opt(&mut body, "goal_client_id", goal);
            session.call("update_habit", body).await
        }
        HabitsCmd::Delete { id } => session.call("delete_habit", json!({ "id": id })).await,
        HabitsCmd::Log { id, date } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "date", date);
            session.call("log_habit", body).await
        }
        HabitsCmd::Today => session.call("list_habits_today", json!({})).await,
        HabitsCmd::Entries { id, from, to } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "from", from);
            set_opt(&mut body, "to", to);
            session.call("list_habit_entries", body).await
        }
    }
}

async fn exec_notes(session: &Session, cmd: NotesCmd) -> Result<Value> {
    match cmd {
        NotesCmd::List => session.call("list_notes", json!({})).await,
        NotesCmd::Get { id } => session.call("get_note", json!({ "id": id })).await,
        NotesCmd::Add { title, content } => {
            session
                .call("create_note", json!({ "title": title, "content": content }))
                .await
        }
        NotesCmd::Update { id, title, content } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "title", title);
            set_opt(&mut body, "content", content);
            session.call("update_note", body).await
        }
        NotesCmd::Delete { id } => session.call("delete_note", json!({ "id": id })).await,
    }
}

async fn exec_projects(session: &Session, cmd: ProjectsCmd) -> Result<Value> {
    match cmd {
        ProjectsCmd::List => session.call("list_projects", json!({})).await,
        ProjectsCmd::Get { id } => session.call("get_project", json!({ "id": id })).await,
        ProjectsCmd::Add { name, notes } => {
            let mut body = json!({ "name": name });
            set_opt(&mut body, "notes", notes);
            session.call("create_project", body).await
        }
        ProjectsCmd::Update { id, name, notes } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt(&mut body, "notes", notes);
            session.call("update_project", body).await
        }
        ProjectsCmd::Delete { id } => session.call("delete_project", json!({ "id": id })).await,
    }
}

async fn exec_finance(session: &Session, cmd: FinanceCmd) -> Result<Value> {
    match cmd {
        FinanceCmd::Books { cmd } => exec_books(session, cmd.unwrap_or(BooksCmd::List)).await,
        FinanceCmd::Summary { id } => session.call("get_book_summary", json!({ "id": id })).await,
        FinanceCmd::Accounts(cmd) => exec_accounts(session, cmd).await,
        FinanceCmd::Categories(cmd) => exec_categories(session, cmd).await,
        FinanceCmd::Tx { cmd } => exec_tx(session, cmd).await,
        FinanceCmd::Budgets(cmd) => exec_budgets(session, cmd).await,
    }
}

async fn exec_books(session: &Session, cmd: BooksCmd) -> Result<Value> {
    match cmd {
        BooksCmd::List => session.call("list_books", json!({})).await,
        BooksCmd::Get { id } => session.call("get_book", json!({ "id": id })).await,
        BooksCmd::Add { name } => session.call("create_book", json!({ "name": name })).await,
        BooksCmd::Update { id, name } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            session.call("update_book", body).await
        }
        BooksCmd::Delete { id } => session.call("delete_book", json!({ "id": id })).await,
        BooksCmd::Summary { id } => session.call("get_book_summary", json!({ "id": id })).await,
    }
}

async fn exec_accounts(session: &Session, cmd: AccountsCmd) -> Result<Value> {
    match cmd {
        AccountsCmd::List => session.call("list_accounts", json!({})).await,
        AccountsCmd::Get { id } => session.call("get_account", json!({ "id": id })).await,
        AccountsCmd::Add {
            book,
            name,
            account_type,
            currency,
            balance,
        } => {
            let mut body = json!({
                "budget_book_id": book,
                "name": name,
                "type": account_type,
            });
            set_opt(&mut body, "currency", currency);
            set_opt_i64(&mut body, "initial_balance", balance);
            session.call("create_account", body).await
        }
        AccountsCmd::Update {
            id,
            name,
            account_type,
            currency,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt(&mut body, "type", account_type);
            set_opt(&mut body, "currency", currency);
            session.call("update_account", body).await
        }
        AccountsCmd::Delete { id } => session.call("delete_account", json!({ "id": id })).await,
    }
}

async fn exec_categories(session: &Session, cmd: CategoriesCmd) -> Result<Value> {
    match cmd {
        CategoriesCmd::List => session.call("list_categories", json!({})).await,
        CategoriesCmd::Get { id } => session.call("get_category", json!({ "id": id })).await,
        CategoriesCmd::Add { book, name, kind } => {
            session
                .call(
                    "create_category",
                    json!({
                        "budget_book_id": book,
                        "name": name,
                        "kind": kind,
                    }),
                )
                .await
        }
        CategoriesCmd::Update { id, name, kind } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt(&mut body, "kind", kind);
            session.call("update_category", body).await
        }
        CategoriesCmd::Delete { id } => session.call("delete_category", json!({ "id": id })).await,
    }
}

async fn exec_tx(session: &Session, cmd: TxCmd) -> Result<Value> {
    match cmd {
        TxCmd::List {
            book,
            account,
            category,
            txn_type,
        } => {
            let mut body = json!({});
            set_opt(&mut body, "book_id", book);
            set_opt(&mut body, "account_id", account);
            set_opt(&mut body, "category_id", category);
            set_opt(&mut body, "type", txn_type);
            session.call("list_transactions", body).await
        }
        TxCmd::Get { id } => session.call("get_transaction", json!({ "id": id })).await,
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
            set_opt(&mut body, "category_id", category);
            set_opt(&mut body, "note", note);
            session.call("add_transaction", body).await
        }
        TxCmd::Update {
            id,
            note,
            amount,
            txn_type,
            account,
            category,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "note", note);
            set_opt_i64(&mut body, "amount_minor", amount);
            set_opt(&mut body, "type", txn_type);
            set_opt(&mut body, "account_id", account);
            set_opt(&mut body, "category_id", category);
            session.call("update_transaction", body).await
        }
        TxCmd::Delete { id } => {
            session
                .call("delete_transaction", json!({ "id": id }))
                .await
        }
    }
}

async fn exec_budgets(session: &Session, cmd: BudgetsCmd) -> Result<Value> {
    match cmd {
        BudgetsCmd::List => session.call("list_budgets", json!({})).await,
        BudgetsCmd::Get { id } => session.call("get_budget", json!({ "id": id })).await,
        BudgetsCmd::Add {
            book,
            category,
            name,
            limit,
            period_type,
            start,
            end,
        } => {
            let mut body = json!({
                "budget_book_id": book,
                "category_id": category,
                "name": name,
                "amount_limit": limit,
                "period_type": period_type,
                "start_date": start,
            });
            set_opt(&mut body, "end_date", end);
            session.call("create_budget", body).await
        }
        BudgetsCmd::Update {
            id,
            name,
            limit,
            period_type,
            start,
            end,
        } => {
            let mut body = json!({ "id": id });
            set_opt(&mut body, "name", name);
            set_opt_i64(&mut body, "amount_limit", limit);
            set_opt(&mut body, "period_type", period_type);
            set_opt(&mut body, "start_date", start);
            set_opt(&mut body, "end_date", end);
            session.call("update_budget", body).await
        }
        BudgetsCmd::Delete { id } => session.call("delete_budget", json!({ "id": id })).await,
    }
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

    #[test]
    fn entity_crud_oneshots_parse() {
        let cases: &[(&[&str], fn(&Commands) -> bool)] = &[
            (&["openlife", "goals", "list"], |c| {
                matches!(c, Commands::Goals(GoalsCmd::List))
            }),
            (
                &["openlife", "goals", "add", "Run"],
                |c| matches!(c, Commands::Goals(GoalsCmd::Add { name, .. }) if name == "Run"),
            ),
            (
                &["openlife", "projects", "get", "abc"],
                |c| matches!(c, Commands::Projects(ProjectsCmd::Get { id }) if id == "abc"),
            ),
            (
                &["openlife", "habits", "delete", "h1"],
                |c| matches!(c, Commands::Habits(HabitsCmd::Delete { id }) if id == "h1"),
            ),
            (
                &["openlife", "tasks", "uncomplete", "t1"],
                |c| matches!(c, Commands::Tasks(TasksCmd::Uncomplete { id }) if id == "t1"),
            ),
            (
                &["openlife", "notes", "update", "n1", "--title", "Hi"],
                |c| matches!(c, Commands::Notes(NotesCmd::Update { id, title, .. }) if id == "n1" && title.as_deref() == Some("Hi")),
            ),
            (&["openlife", "finance", "books"], |c| {
                matches!(c, Commands::Finance(FinanceCmd::Books { cmd: None }))
            }),
            (
                &["openlife", "finance", "books", "add", "Travel"],
                |c| matches!(c, Commands::Finance(FinanceCmd::Books { cmd: Some(BooksCmd::Add { name }) }) if name == "Travel"),
            ),
            (
                &[
                    "openlife",
                    "finance",
                    "tx",
                    "add",
                    "--book",
                    "b",
                    "--account",
                    "a",
                    "--type",
                    "expense",
                    "--amount",
                    "100",
                ],
                |c| {
                    matches!(
                        c,
                        Commands::Finance(FinanceCmd::Tx {
                            cmd: TxCmd::Add { amount, .. }
                        }) if *amount == 100
                    )
                },
            ),
            (&["openlife", "me"], |c| matches!(c, Commands::Me)),
            (&["openlife", "models", "list"], |c| {
                matches!(c, Commands::Models(ModelsCmd::List))
            }),
        ];
        for (args, pred) in cases {
            let cli = Cli::try_parse_from(*args).unwrap_or_else(|e| panic!("{args:?}: {e}"));
            let cmd = cli.command.expect("subcommand");
            assert!(pred(&cmd), "predicate failed for {args:?} -> {cmd:?}");
        }
    }
}
