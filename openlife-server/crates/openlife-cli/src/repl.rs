use crate::session::{print_out, Session};
use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    Health,
    Login {
        email: Option<String>,
        password: Option<String>,
    },
    Register {
        invite: Option<String>,
        email: Option<String>,
        password: Option<String>,
    },
    Invite,
    TasksList,
    TasksAdd {
        title: String,
        inbox: bool,
    },
    Help,
    Quit,
    Empty,
    Unknown(String),
}

pub(crate) fn help_text() -> &'static str {
    "\
Команди (можна з /):
  health                         GET /health
  login [email] [password]       POST /v1/auth/token
  register [email] [password]    перший admin, POST /v1/auth/register
  register invite <код> [...]    учасник за запрошенням
  invite                         POST /v1/auth/invite (admin)
  tasks list                     GET /v1/tasks
  tasks add <назва> [--inbox]    POST /v1/tasks
  help                           ця довідка
  quit                           вихід

One-shot: openlife health"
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
        "health" => Line::Health,
        "login" => {
            let email = parts.first().cloned();
            let password = parts.get(1).cloned();
            Line::Login { email, password }
        }
        "register" => parse_register(parts),
        "invite" => Line::Invite,
        "tasks" => parse_tasks(parts),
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

fn parse_tasks(mut parts: Vec<String>) -> Line {
    if parts.is_empty() {
        return Line::Unknown("tasks list | tasks add <назва> [--inbox]".into());
    }
    let sub = parts.remove(0).to_ascii_lowercase();
    match sub.as_str() {
        "list" | "ls" => Line::TasksList,
        "add" => {
            let inbox = parts.iter().any(|p| p == "--inbox");
            let title = parts
                .into_iter()
                .filter(|p| p != "--inbox")
                .collect::<Vec<_>>()
                .join(" ");
            if title.is_empty() {
                Line::Unknown("tasks add <назва> [--inbox]".into())
            } else {
                Line::TasksAdd { title, inbox }
            }
        }
        other => Line::Unknown(format!("tasks {other}")),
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
            Line::Health => {
                let result = session.health().await;
                exec_print(&session, result);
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
            Line::Invite => {
                let result = session.invite().await;
                exec_print(&session, result);
            }
            Line::TasksList => {
                let result = session.tasks_list().await;
                exec_print(&session, result);
            }
            Line::TasksAdd { title, inbox } => {
                let result = session.tasks_add(&title, inbox).await;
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
        assert_eq!(parse_line("health"), Line::Health);
        assert_eq!(parse_line("  /health  "), Line::Health);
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
        assert_eq!(parse_line("tasks list"), Line::TasksList);
        assert_eq!(
            parse_line("tasks add Купити молоко --inbox"),
            Line::TasksAdd {
                title: "Купити молоко".into(),
                inbox: true,
            }
        );
        assert_eq!(
            parse_line("/tasks add --inbox Buy milk"),
            Line::TasksAdd {
                title: "Buy milk".into(),
                inbox: true,
            }
        );
    }

    #[test]
    fn help_lists_repl_commands() {
        let help = help_text();
        for needle in [
            "health",
            "login",
            "register",
            "invite",
            "tasks list",
            "tasks add",
            "help",
            "quit",
        ] {
            assert!(help.contains(needle), "missing {needle}");
        }
    }
}
