use crate::session::{print_out, Session};
use crate::{
    exec, AccountsCmd, BooksCmd, BudgetsCmd, CategoriesCmd, Commands, FinanceCmd, GoalsCmd,
    HabitsCmd, NotesCmd, ProjectsCmd, TasksCmd, TxCmd,
};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Line {
    Login {
        email: Option<String>,
        password: Option<String>,
    },
    Register {
        invite: Option<String>,
        email: Option<String>,
        password: Option<String>,
    },
    Cmd(Commands),
    Help,
    Quit,
    Empty,
    Unknown(String),
}

pub(crate) fn help_text() -> &'static str {
    "\
Команди (можна з /):
  health                            GET /health
  login [email] [password]          POST /v1/auth/token
  register [email] [password]       перший admin, POST /v1/auth/register
  register invite <код> [...]       учасник за запрошенням
  invite                            POST /v1/auth/invite (admin)
  me                                GET /v1/users/me
  users                             GET /v1/auth/users (admin)
  api-key [--name cli]              POST /v1/auth/api-keys

  goals list|get|add|update|delete|progress|logs
  projects list|get|add|update|delete
  habits list|get|add|update|delete|log|today|entries
  tasks list                     GET /v1/tasks
  tasks add <назва> [--inbox]    POST /v1/tasks
  tasks get|update|delete|complete|uncomplete|inbox|today
  notes list|get|add|update|delete

  finance books [list|get|add|update|delete|summary]
  finance accounts list|get|add|update|delete
  finance categories list|get|add|update|delete
  finance tx list|get|add|update|delete
  finance budgets list|get|add|update|delete
  finance summary <id>

  help                              ця довідка
  quit                              вихід

One-shot: openlife health  ·  openlife goals list"
}

struct Argv {
    pos: Vec<String>,
    flags: BTreeMap<String, String>,
    switches: BTreeSet<String>,
}

const VALUE_FLAGS: &[&str] = &[
    "name", "notes", "title", "content", "project", "goal", "status", "date", "from", "to", "book",
    "type", "currency", "balance", "kind", "account", "category", "amount", "note", "limit",
    "period", "start", "end", "value",
];

fn parse_argv(parts: Vec<String>) -> Argv {
    let mut pos = Vec::new();
    let mut flags = BTreeMap::new();
    let mut switches = BTreeSet::new();
    let mut i = 0;
    while i < parts.len() {
        let p = &parts[i];
        if let Some(name) = p.strip_prefix("--") {
            let name = name.to_ascii_lowercase();
            let takes_value = VALUE_FLAGS.contains(&name.as_str());
            if takes_value && i + 1 < parts.len() && !parts[i + 1].starts_with("--") {
                flags.insert(name, parts[i + 1].clone());
                i += 2;
            } else {
                switches.insert(name);
                i += 1;
            }
        } else {
            pos.push(p.clone());
            i += 1;
        }
    }
    Argv {
        pos,
        flags,
        switches,
    }
}

fn join_pos(pos: &[String]) -> String {
    pos.join(" ")
}

fn flag(argv: &Argv, key: &str) -> Option<String> {
    argv.flags.get(key).cloned()
}

fn flag_bool(argv: &Argv, key: &str) -> Option<bool> {
    if argv.switches.contains(key) {
        return Some(true);
    }
    match argv.flags.get(key).map(|s| s.as_str()) {
        Some("true" | "1" | "yes") => Some(true),
        Some("false" | "0" | "no") => Some(false),
        _ => None,
    }
}

fn flag_i64(argv: &Argv, key: &str) -> Option<i64> {
    argv.flags.get(key).and_then(|s| s.parse().ok())
}

fn flag_f64(argv: &Argv, key: &str) -> Option<f64> {
    argv.flags.get(key).and_then(|s| s.parse().ok())
}

pub(crate) fn parse_line(line: &str) -> Line {
    let raw = line.trim();
    if raw.is_empty() {
        return Line::Empty;
    }
    let raw = raw.strip_prefix('/').unwrap_or(raw);
    let mut parts: Vec<String> = raw.split_whitespace().map(str::to_owned).collect();
    let cmd = parts.remove(0).to_ascii_lowercase();
    match cmd.as_str() {
        "health" => Line::Cmd(Commands::Health),
        "login" => {
            let email = parts.first().cloned();
            let password = parts.get(1).cloned();
            Line::Login { email, password }
        }
        "register" => parse_register(parts),
        "invite" => Line::Cmd(Commands::Invite),
        "me" => Line::Cmd(Commands::Me),
        "users" => Line::Cmd(Commands::Users),
        "api-key" | "apikey" => {
            let argv = parse_argv(parts);
            let name = flag(&argv, "name")
                .or_else(|| argv.pos.first().cloned())
                .unwrap_or_else(|| "cli".into());
            Line::Cmd(Commands::ApiKey { name })
        }
        "tasks" => parse_tasks(parts),
        "goals" => parse_goals(parts),
        "habits" => parse_habits(parts),
        "notes" => parse_notes(parts),
        "projects" => parse_projects(parts),
        "finance" => parse_finance(parts),
        "help" | "?" | "допомога" => Line::Help,
        "quit" | "exit" | "q" | "вихід" => Line::Quit,
        other => Line::Unknown(other.to_string()),
    }
}

fn parse_register(mut parts: Vec<String>) -> Line {
    let invite = if parts
        .first()
        .map(|s| s.eq_ignore_ascii_case("invite"))
        .unwrap_or(false)
    {
        parts.remove(0);
        if parts.is_empty() {
            None
        } else {
            Some(parts.remove(0))
        }
    } else {
        None
    };
    let email = parts.first().cloned();
    let password = parts.get(1).cloned();
    Line::Register {
        invite,
        email,
        password,
    }
}

fn pop_action(parts: &mut Vec<String>) -> Option<String> {
    if parts.is_empty() {
        None
    } else {
        Some(parts.remove(0).to_ascii_lowercase())
    }
}

fn parse_tasks(mut parts: Vec<String>) -> Line {
    let usage = "tasks list | get <id> | add <назва> [--inbox] | update <id> | delete <id> | complete <id> | uncomplete <id> | inbox | today";
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    let argv = parse_argv(parts);
    match sub.as_str() {
        "list" | "ls" => Line::Cmd(Commands::Tasks(TasksCmd::List)),
        "get" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Tasks(TasksCmd::Get { id: id.clone() })),
            None => Line::Unknown("tasks get <id>".into()),
        },
        "add" => {
            let title = join_pos(&argv.pos);
            if title.is_empty() {
                Line::Unknown("tasks add <назва> [--inbox]".into())
            } else {
                Line::Cmd(Commands::Tasks(TasksCmd::Add {
                    title,
                    inbox: flag_bool(&argv, "inbox").unwrap_or(false),
                    notes: flag(&argv, "notes"),
                    project: flag(&argv, "project"),
                    goal: flag(&argv, "goal"),
                }))
            }
        }
        "update" | "patch" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Tasks(TasksCmd::Update {
                id: id.clone(),
                title: flag(&argv, "title").or_else(|| {
                    let rest = join_pos(&argv.pos[1..]);
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest)
                    }
                }),
                notes: flag(&argv, "notes"),
                project: flag(&argv, "project"),
                goal: flag(&argv, "goal"),
                inbox: flag_bool(&argv, "inbox"),
            })),
            None => Line::Unknown("tasks update <id> [--title …]".into()),
        },
        "delete" | "rm" | "del" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Tasks(TasksCmd::Delete { id: id.clone() })),
            None => Line::Unknown("tasks delete <id>".into()),
        },
        "complete" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Tasks(TasksCmd::Complete { id: id.clone() })),
            None => Line::Unknown("tasks complete <id>".into()),
        },
        "uncomplete" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Tasks(TasksCmd::Uncomplete { id: id.clone() })),
            None => Line::Unknown("tasks uncomplete <id>".into()),
        },
        "inbox" => Line::Cmd(Commands::Tasks(TasksCmd::Inbox)),
        "today" => Line::Cmd(Commands::Tasks(TasksCmd::Today)),
        other => Line::Unknown(format!("tasks {other}")),
    }
}

fn parse_goals(mut parts: Vec<String>) -> Line {
    let usage = "goals list | get <id> | add <назва> | update <id> | delete <id> | progress <id> <value> | logs <id>";
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    let argv = parse_argv(parts);
    match sub.as_str() {
        "list" | "ls" => Line::Cmd(Commands::Goals(GoalsCmd::List)),
        "get" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Goals(GoalsCmd::Get { id: id.clone() })),
            None => Line::Unknown("goals get <id>".into()),
        },
        "add" => {
            let name = join_pos(&argv.pos);
            if name.is_empty() {
                Line::Unknown("goals add <назва>".into())
            } else {
                Line::Cmd(Commands::Goals(GoalsCmd::Add {
                    name,
                    notes: flag(&argv, "notes"),
                    project: flag(&argv, "project"),
                    status: flag(&argv, "status"),
                }))
            }
        }
        "update" | "patch" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Goals(GoalsCmd::Update {
                id: id.clone(),
                name: flag(&argv, "name").or_else(|| {
                    let rest = join_pos(&argv.pos[1..]);
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest)
                    }
                }),
                notes: flag(&argv, "notes"),
                status: flag(&argv, "status"),
                project: flag(&argv, "project"),
            })),
            None => Line::Unknown("goals update <id> [--name …]".into()),
        },
        "delete" | "rm" | "del" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Goals(GoalsCmd::Delete { id: id.clone() })),
            None => Line::Unknown("goals delete <id>".into()),
        },
        "progress" => {
            let id = argv.pos.first().cloned();
            let value = argv
                .pos
                .get(1)
                .and_then(|s| s.parse().ok())
                .or_else(|| flag_f64(&argv, "value"));
            match (id, value) {
                (Some(id), Some(value)) => Line::Cmd(Commands::Goals(GoalsCmd::Progress {
                    id,
                    value,
                    note: flag(&argv, "note"),
                })),
                _ => Line::Unknown("goals progress <id> <value>".into()),
            }
        }
        "logs" | "entries" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Goals(GoalsCmd::Logs { id: id.clone() })),
            None => Line::Unknown("goals logs <id>".into()),
        },
        other => Line::Unknown(format!("goals {other}")),
    }
}

fn parse_habits(mut parts: Vec<String>) -> Line {
    let usage = "habits list | get <id> | add <назва> | update <id> | delete <id> | log <id> | today | entries <id>";
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    let argv = parse_argv(parts);
    match sub.as_str() {
        "list" | "ls" => Line::Cmd(Commands::Habits(HabitsCmd::List)),
        "get" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Habits(HabitsCmd::Get { id: id.clone() })),
            None => Line::Unknown("habits get <id>".into()),
        },
        "add" => {
            let name = join_pos(&argv.pos);
            if name.is_empty() {
                Line::Unknown("habits add <назва>".into())
            } else {
                Line::Cmd(Commands::Habits(HabitsCmd::Add {
                    name,
                    notes: flag(&argv, "notes"),
                    project: flag(&argv, "project"),
                    goal: flag(&argv, "goal"),
                }))
            }
        }
        "update" | "patch" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Habits(HabitsCmd::Update {
                id: id.clone(),
                name: flag(&argv, "name").or_else(|| {
                    let rest = join_pos(&argv.pos[1..]);
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest)
                    }
                }),
                notes: flag(&argv, "notes"),
                project: flag(&argv, "project"),
                goal: flag(&argv, "goal"),
            })),
            None => Line::Unknown("habits update <id> [--name …]".into()),
        },
        "delete" | "rm" | "del" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Habits(HabitsCmd::Delete { id: id.clone() })),
            None => Line::Unknown("habits delete <id>".into()),
        },
        "log" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Habits(HabitsCmd::Log {
                id: id.clone(),
                date: flag(&argv, "date"),
            })),
            None => Line::Unknown("habits log <id> [--date]".into()),
        },
        "today" => Line::Cmd(Commands::Habits(HabitsCmd::Today)),
        "entries" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Habits(HabitsCmd::Entries {
                id: id.clone(),
                from: flag(&argv, "from"),
                to: flag(&argv, "to"),
            })),
            None => Line::Unknown("habits entries <id>".into()),
        },
        other => Line::Unknown(format!("habits {other}")),
    }
}

fn parse_notes(mut parts: Vec<String>) -> Line {
    let usage = "notes list | get <id> | add <назва> [--content …] | update <id> | delete <id>";
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    let argv = parse_argv(parts);
    match sub.as_str() {
        "list" | "ls" => Line::Cmd(Commands::Notes(NotesCmd::List)),
        "get" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Notes(NotesCmd::Get { id: id.clone() })),
            None => Line::Unknown("notes get <id>".into()),
        },
        "add" => {
            let title = flag(&argv, "title").or_else(|| {
                let t = join_pos(&argv.pos);
                if t.is_empty() {
                    None
                } else {
                    Some(t)
                }
            });
            Line::Cmd(Commands::Notes(NotesCmd::Add {
                title,
                content: flag(&argv, "content"),
            }))
        }
        "update" | "patch" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Notes(NotesCmd::Update {
                id: id.clone(),
                title: flag(&argv, "title").or_else(|| {
                    let rest = join_pos(&argv.pos[1..]);
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest)
                    }
                }),
                content: flag(&argv, "content"),
            })),
            None => Line::Unknown("notes update <id> [--title …]".into()),
        },
        "delete" | "rm" | "del" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Notes(NotesCmd::Delete { id: id.clone() })),
            None => Line::Unknown("notes delete <id>".into()),
        },
        other => Line::Unknown(format!("notes {other}")),
    }
}

fn parse_projects(mut parts: Vec<String>) -> Line {
    let usage = "projects list | get <id> | add <назва> | update <id> | delete <id>";
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    let argv = parse_argv(parts);
    match sub.as_str() {
        "list" | "ls" => Line::Cmd(Commands::Projects(ProjectsCmd::List)),
        "get" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Projects(ProjectsCmd::Get { id: id.clone() })),
            None => Line::Unknown("projects get <id>".into()),
        },
        "add" => {
            let name = join_pos(&argv.pos);
            if name.is_empty() {
                Line::Unknown("projects add <назва>".into())
            } else {
                Line::Cmd(Commands::Projects(ProjectsCmd::Add {
                    name,
                    notes: flag(&argv, "notes"),
                }))
            }
        }
        "update" | "patch" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Projects(ProjectsCmd::Update {
                id: id.clone(),
                name: flag(&argv, "name").or_else(|| {
                    let rest = join_pos(&argv.pos[1..]);
                    if rest.is_empty() {
                        None
                    } else {
                        Some(rest)
                    }
                }),
                notes: flag(&argv, "notes"),
            })),
            None => Line::Unknown("projects update <id> [--name …]".into()),
        },
        "delete" | "rm" | "del" => match argv.pos.first() {
            Some(id) => Line::Cmd(Commands::Projects(ProjectsCmd::Delete { id: id.clone() })),
            None => Line::Unknown("projects delete <id>".into()),
        },
        other => Line::Unknown(format!("projects {other}")),
    }
}

fn parse_finance(mut parts: Vec<String>) -> Line {
    let usage = "finance books|accounts|categories|tx|budgets|summary …";
    let Some(kind) = pop_action(&mut parts) else {
        return Line::Unknown(usage.into());
    };
    match kind.as_str() {
        "books" | "book" => parse_books(parts),
        "accounts" | "account" => parse_accounts(parts),
        "categories" | "category" => parse_categories(parts),
        "tx" | "txn" | "transactions" | "transaction" => parse_tx(parts),
        "budgets" | "budget" => parse_budgets(parts),
        "summary" => match parse_argv(parts).pos.first() {
            Some(id) => Line::Cmd(Commands::Finance(FinanceCmd::Summary { id: id.clone() })),
            None => Line::Unknown("finance summary <id>".into()),
        },
        other => Line::Unknown(format!("finance {other}")),
    }
}

fn parse_books(mut parts: Vec<String>) -> Line {
    if parts.is_empty() {
        return Line::Cmd(Commands::Finance(FinanceCmd::Books { cmd: None }));
    }
    let sub = pop_action(&mut parts).unwrap_or_default();
    let argv = parse_argv(parts);
    let cmd = match sub.as_str() {
        "list" | "ls" => Some(BooksCmd::List),
        "get" => argv.pos.first().map(|id| BooksCmd::Get { id: id.clone() }),
        "add" => {
            let name = join_pos(&argv.pos);
            if name.is_empty() {
                return Line::Unknown("finance books add <назва>".into());
            }
            Some(BooksCmd::Add { name })
        }
        "update" | "patch" => argv.pos.first().map(|id| BooksCmd::Update {
            id: id.clone(),
            name: flag(&argv, "name").or_else(|| {
                let rest = join_pos(&argv.pos[1..]);
                if rest.is_empty() {
                    None
                } else {
                    Some(rest)
                }
            }),
        }),
        "delete" | "rm" | "del" => argv
            .pos
            .first()
            .map(|id| BooksCmd::Delete { id: id.clone() }),
        "summary" => argv
            .pos
            .first()
            .map(|id| BooksCmd::Summary { id: id.clone() }),
        other => return Line::Unknown(format!("finance books {other}")),
    };
    match cmd {
        Some(cmd) => Line::Cmd(Commands::Finance(FinanceCmd::Books { cmd: Some(cmd) })),
        None => Line::Unknown("finance books get|update|delete|summary <id>".into()),
    }
}

fn parse_accounts(mut parts: Vec<String>) -> Line {
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(
            "finance accounts list | get <id> | add --book <id> <назва> [--type cash] | update <id> | delete <id>"
                .into(),
        );
    };
    let argv = parse_argv(parts);
    let cmd = match sub.as_str() {
        "list" | "ls" => Some(AccountsCmd::List),
        "get" => argv
            .pos
            .first()
            .map(|id| AccountsCmd::Get { id: id.clone() }),
        "add" => {
            let name = join_pos(&argv.pos);
            let book = flag(&argv, "book");
            match (book, name.is_empty()) {
                (Some(book), false) => Some(AccountsCmd::Add {
                    book,
                    name,
                    account_type: flag(&argv, "type").unwrap_or_else(|| "cash".into()),
                    currency: flag(&argv, "currency"),
                    balance: flag_i64(&argv, "balance"),
                }),
                _ => {
                    return Line::Unknown(
                        "finance accounts add --book <id> <назва> [--type cash]".into(),
                    )
                }
            }
        }
        "update" | "patch" => argv.pos.first().map(|id| AccountsCmd::Update {
            id: id.clone(),
            name: flag(&argv, "name"),
            account_type: flag(&argv, "type"),
            currency: flag(&argv, "currency"),
        }),
        "delete" | "rm" | "del" => argv
            .pos
            .first()
            .map(|id| AccountsCmd::Delete { id: id.clone() }),
        other => return Line::Unknown(format!("finance accounts {other}")),
    };
    match cmd {
        Some(cmd) => Line::Cmd(Commands::Finance(FinanceCmd::Accounts(cmd))),
        None => Line::Unknown("finance accounts get|update|delete <id>".into()),
    }
}

fn parse_categories(mut parts: Vec<String>) -> Line {
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(
            "finance categories list | get <id> | add --book <id> <назва> [--kind expense] | update <id> | delete <id>"
                .into(),
        );
    };
    let argv = parse_argv(parts);
    let cmd = match sub.as_str() {
        "list" | "ls" => Some(CategoriesCmd::List),
        "get" => argv
            .pos
            .first()
            .map(|id| CategoriesCmd::Get { id: id.clone() }),
        "add" => {
            let name = join_pos(&argv.pos);
            let book = flag(&argv, "book");
            match (book, name.is_empty()) {
                (Some(book), false) => Some(CategoriesCmd::Add {
                    book,
                    name,
                    kind: flag(&argv, "kind").unwrap_or_else(|| "expense".into()),
                }),
                _ => {
                    return Line::Unknown(
                        "finance categories add --book <id> <назва> [--kind expense]".into(),
                    )
                }
            }
        }
        "update" | "patch" => argv.pos.first().map(|id| CategoriesCmd::Update {
            id: id.clone(),
            name: flag(&argv, "name"),
            kind: flag(&argv, "kind"),
        }),
        "delete" | "rm" | "del" => argv
            .pos
            .first()
            .map(|id| CategoriesCmd::Delete { id: id.clone() }),
        other => return Line::Unknown(format!("finance categories {other}")),
    };
    match cmd {
        Some(cmd) => Line::Cmd(Commands::Finance(FinanceCmd::Categories(cmd))),
        None => Line::Unknown("finance categories get|update|delete <id>".into()),
    }
}

fn parse_tx(mut parts: Vec<String>) -> Line {
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(
            "finance tx list | get <id> | add --book <id> --account <id> --type expense --amount 100 | update <id> | delete <id>"
                .into(),
        );
    };
    let argv = parse_argv(parts);
    let cmd = match sub.as_str() {
        "list" | "ls" => Some(TxCmd::List {
            book: flag(&argv, "book"),
            account: flag(&argv, "account"),
            category: flag(&argv, "category"),
            txn_type: flag(&argv, "type"),
        }),
        "get" => argv.pos.first().map(|id| TxCmd::Get { id: id.clone() }),
        "add" => {
            let book = flag(&argv, "book");
            let account = flag(&argv, "account");
            let txn_type = flag(&argv, "type");
            let amount = flag_i64(&argv, "amount");
            match (book, account, txn_type, amount) {
                (Some(book), Some(account), Some(txn_type), Some(amount)) => Some(TxCmd::Add {
                    book,
                    account,
                    category: flag(&argv, "category"),
                    txn_type,
                    amount,
                    note: flag(&argv, "note"),
                }),
                _ => {
                    return Line::Unknown(
                        "finance tx add --book <id> --account <id> --type income|expense|transfer --amount <minor>".into(),
                    )
                }
            }
        }
        "update" | "patch" => argv.pos.first().map(|id| TxCmd::Update {
            id: id.clone(),
            note: flag(&argv, "note"),
            amount: flag_i64(&argv, "amount"),
            txn_type: flag(&argv, "type"),
            account: flag(&argv, "account"),
            category: flag(&argv, "category"),
        }),
        "delete" | "rm" | "del" => argv.pos.first().map(|id| TxCmd::Delete { id: id.clone() }),
        other => return Line::Unknown(format!("finance tx {other}")),
    };
    match cmd {
        Some(cmd) => Line::Cmd(Commands::Finance(FinanceCmd::Tx { cmd })),
        None => Line::Unknown("finance tx get|update|delete <id>".into()),
    }
}

fn parse_budgets(mut parts: Vec<String>) -> Line {
    let Some(sub) = pop_action(&mut parts) else {
        return Line::Unknown(
            "finance budgets list | get <id> | add --book <id> --category <id> <назва> --limit 100 --start YYYY-MM-DD | update <id> | delete <id>"
                .into(),
        );
    };
    let argv = parse_argv(parts);
    let cmd = match sub.as_str() {
        "list" | "ls" => Some(BudgetsCmd::List),
        "get" => argv
            .pos
            .first()
            .map(|id| BudgetsCmd::Get { id: id.clone() }),
        "add" => {
            let book = flag(&argv, "book");
            let category = flag(&argv, "category");
            let name = join_pos(&argv.pos);
            let limit = flag_i64(&argv, "limit");
            let start = flag(&argv, "start");
            match (book, category, name.is_empty(), limit, start) {
                (Some(book), Some(category), false, Some(limit), Some(start)) => {
                    Some(BudgetsCmd::Add {
                        book,
                        category,
                        name,
                        limit,
                        period_type: flag(&argv, "period").unwrap_or_else(|| "monthly".into()),
                        start,
                        end: flag(&argv, "end"),
                    })
                }
                _ => {
                    return Line::Unknown(
                        "finance budgets add --book <id> --category <id> <назва> --limit <minor> --start YYYY-MM-DD"
                            .into(),
                    )
                }
            }
        }
        "update" | "patch" => argv.pos.first().map(|id| BudgetsCmd::Update {
            id: id.clone(),
            name: flag(&argv, "name"),
            limit: flag_i64(&argv, "limit"),
            period_type: flag(&argv, "period"),
            start: flag(&argv, "start"),
            end: flag(&argv, "end"),
        }),
        "delete" | "rm" | "del" => argv
            .pos
            .first()
            .map(|id| BudgetsCmd::Delete { id: id.clone() }),
        other => return Line::Unknown(format!("finance budgets {other}")),
    };
    match cmd {
        Some(cmd) => Line::Cmd(Commands::Finance(FinanceCmd::Budgets(cmd))),
        None => Line::Unknown("finance budgets get|update|delete <id>".into()),
    }
}

pub(crate) async fn run(cli_url: Option<String>, json: bool) -> Result<()> {
    let mut session = Session::from_cli(cli_url.as_deref(), json)?;
    let mut stdin = BufReader::new(tokio::io::stdin());
    let mut stdout = tokio::io::stdout();

    write_line(
        &mut stdout,
        &format!(
            "OpenLife {}  ·  {}\nНапишіть help. Вихід: quit",
            openlife_core::VERSION,
            session.url
        ),
    )
    .await?;

    loop {
        stdout.write_all(b"openlife> ").await?;
        stdout.flush().await?;
        let mut line = String::new();
        let n = stdin.read_line(&mut line).await?;
        if n == 0 {
            stdout.write_all(b"\n").await?;
            break;
        }
        match parse_line(&line) {
            Line::Empty => {}
            Line::Help => write_line(&mut stdout, help_text()).await?,
            Line::Quit => break,
            Line::Unknown(cmd) => {
                write_line(
                    &mut stdout,
                    &format!("невідома команда: {cmd}. Напишіть help."),
                )
                .await?;
            }
            Line::Login { email, password } => {
                let Some((email, password)) =
                    take_creds(&mut stdin, &mut stdout, email, password).await?
                else {
                    continue;
                };
                let result = session.login(&email, &password).await;
                exec_print(&session, result);
            }
            Line::Register {
                invite,
                email,
                password,
            } => {
                let invite = if line_wants_invite(&line) {
                    match invite.filter(|s| !s.is_empty()) {
                        Some(code) => Some(code),
                        None => {
                            let code = prompt(&mut stdin, &mut stdout, "invite").await?;
                            if code.is_empty() {
                                write_line(&mut stdout, "потрібен код запрошення").await?;
                                continue;
                            }
                            Some(code)
                        }
                    }
                } else {
                    None
                };
                let Some((email, password)) =
                    take_creds(&mut stdin, &mut stdout, email, password).await?
                else {
                    continue;
                };
                let result = session
                    .register(&email, &password, invite.as_deref(), None)
                    .await;
                exec_print(&session, result);
            }
            Line::Cmd(cmd) => {
                let result = exec(&mut session, cmd).await;
                exec_print(&session, result);
            }
        }
    }
    Ok(())
}

fn line_wants_invite(line: &str) -> bool {
    let raw = line.trim().strip_prefix('/').unwrap_or(line.trim());
    let mut parts = raw.split_whitespace();
    matches!(
        (parts.next(), parts.next()),
        (Some(cmd), Some(sub))
            if cmd.eq_ignore_ascii_case("register") && sub.eq_ignore_ascii_case("invite")
    )
}

fn exec_print(session: &Session, result: Result<serde_json::Value>) {
    match result {
        Ok(value) => print_out(session.json, value),
        Err(err) => eprintln!("{err:#}"),
    }
}

async fn take_creds(
    stdin: &mut BufReader<tokio::io::Stdin>,
    stdout: &mut tokio::io::Stdout,
    email: Option<String>,
    password: Option<String>,
) -> Result<Option<(String, String)>> {
    let email = match email.filter(|s| !s.is_empty()) {
        Some(e) => e,
        None => prompt(stdin, stdout, "email").await?,
    };
    let password = match password.filter(|s| !s.is_empty()) {
        Some(p) => p,
        None => prompt(stdin, stdout, "password").await?,
    };
    if email.is_empty() || password.is_empty() {
        write_line(stdout, "потрібні email і пароль").await?;
        return Ok(None);
    }
    Ok(Some((email, password)))
}

async fn prompt(
    stdin: &mut BufReader<tokio::io::Stdin>,
    stdout: &mut tokio::io::Stdout,
    label: &str,
) -> Result<String> {
    stdout.write_all(format!("{label}: ").as_bytes()).await?;
    stdout.flush().await?;
    let mut line = String::new();
    let n = stdin.read_line(&mut line).await?;
    if n == 0 {
        return Ok(String::new());
    }
    Ok(line.trim().to_string())
}

async fn write_line(stdout: &mut tokio::io::Stdout, text: &str) -> Result<()> {
    stdout.write_all(text.as_bytes()).await?;
    stdout.write_all(b"\n").await?;
    stdout.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_and_slash() {
        assert_eq!(parse_line("health"), Line::Cmd(Commands::Health));
        assert_eq!(parse_line("  /health  "), Line::Cmd(Commands::Health));
    }

    #[test]
    fn quit_aliases() {
        assert_eq!(parse_line("quit"), Line::Quit);
        assert_eq!(parse_line("/exit"), Line::Quit);
        assert_eq!(parse_line("вихід"), Line::Quit);
    }

    #[test]
    fn register_first_admin_and_invite() {
        assert_eq!(
            parse_line("register a@b.c secret1"),
            Line::Register {
                invite: None,
                email: Some("a@b.c".into()),
                password: Some("secret1".into()),
            }
        );
        assert_eq!(
            parse_line("register invite ABC a@b.c secret1"),
            Line::Register {
                invite: Some("ABC".into()),
                email: Some("a@b.c".into()),
                password: Some("secret1".into()),
            }
        );
    }

    #[test]
    fn tasks_add_title_and_inbox() {
        assert_eq!(
            parse_line("tasks list"),
            Line::Cmd(Commands::Tasks(TasksCmd::List))
        );
        assert_eq!(
            parse_line("tasks add Купити молоко --inbox"),
            Line::Cmd(Commands::Tasks(TasksCmd::Add {
                title: "Купити молоко".into(),
                inbox: true,
                notes: None,
                project: None,
                goal: None,
            }))
        );
        assert_eq!(
            parse_line("/tasks add --inbox Buy milk"),
            Line::Cmd(Commands::Tasks(TasksCmd::Add {
                title: "Buy milk".into(),
                inbox: true,
                notes: None,
                project: None,
                goal: None,
            }))
        );
    }

    #[test]
    fn entity_list_and_add_parse() {
        assert!(matches!(
            parse_line("goals add Proof goal"),
            Line::Cmd(Commands::Goals(GoalsCmd::Add { name, .. })) if name == "Proof goal"
        ));
        assert!(matches!(
            parse_line("projects list"),
            Line::Cmd(Commands::Projects(ProjectsCmd::List))
        ));
        assert!(matches!(
            parse_line("habits add Morning run"),
            Line::Cmd(Commands::Habits(HabitsCmd::Add { name, .. })) if name == "Morning run"
        ));
        assert!(matches!(
            parse_line("notes add Shopping"),
            Line::Cmd(Commands::Notes(NotesCmd::Add { title, .. })) if title.as_deref() == Some("Shopping")
        ));
        assert!(matches!(
            parse_line("finance books"),
            Line::Cmd(Commands::Finance(FinanceCmd::Books { cmd: None }))
        ));
        assert!(matches!(
            parse_line("finance books add Travel"),
            Line::Cmd(Commands::Finance(FinanceCmd::Books { cmd: Some(BooksCmd::Add { name }) })) if name == "Travel"
        ));
        assert!(matches!(
            parse_line("finance accounts add --book bid Cash --type cash"),
            Line::Cmd(Commands::Finance(FinanceCmd::Accounts(AccountsCmd::Add { book, name, account_type, .. })))
                if book == "bid" && name == "Cash" && account_type == "cash"
        ));
        assert!(matches!(
            parse_line("finance tx add --book b --account a --type income --amount 1000 --note Proof"),
            Line::Cmd(Commands::Finance(FinanceCmd::Tx { cmd: TxCmd::Add { amount, note, .. } }))
                if amount == 1000 && note.as_deref() == Some("Proof")
        ));
        assert!(matches!(
            parse_line("goals delete abc"),
            Line::Cmd(Commands::Goals(GoalsCmd::Delete { id })) if id == "abc"
        ));
        assert!(matches!(
            parse_line("tasks complete t1"),
            Line::Cmd(Commands::Tasks(TasksCmd::Complete { id })) if id == "t1"
        ));
        assert!(matches!(parse_line("me"), Line::Cmd(Commands::Me)));
    }

    #[test]
    fn help_lists_repl_commands() {
        let help = help_text();
        for needle in [
            "health",
            "login",
            "register",
            "invite",
            "me",
            "goals list",
            "projects list",
            "habits list",
            "tasks list",
            "tasks add",
            "notes list",
            "finance books",
            "finance tx",
            "help",
            "quit",
        ] {
            assert!(help.contains(needle), "missing {needle}");
        }
    }
}
