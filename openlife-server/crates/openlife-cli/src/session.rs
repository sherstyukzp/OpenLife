use crate::client::Client;
use crate::config::{self, Credentials};
use crate::tools;
use anyhow::Result;
use serde_json::{json, Value};

pub(crate) struct Session {
    pub url: String,
    pub json: bool,
    creds: Credentials,
    client: Client,
}

impl Session {
    pub(crate) fn from_cli(cli_url: Option<&str>, json: bool) -> Result<Self> {
        let creds = config::load();
        let url = config::resolve_url(cli_url, &creds);
        let client = Client::new(
            url.clone(),
            config::resolve_token(&creds),
            config::resolve_api_key(&creds),
        )?;
        Ok(Self {
            url,
            json,
            creds,
            client,
        })
    }

    pub(crate) fn client(&self) -> &Client {
        &self.client
    }

    fn reload_client(&mut self) -> Result<()> {
        self.client = Client::new(
            self.url.clone(),
            config::resolve_token(&self.creds),
            config::resolve_api_key(&self.creds),
        )?;
        Ok(())
    }

    fn store_tokens(&mut self, tokens: &Value) -> Result<()> {
        self.creds.url = Some(self.url.clone());
        self.creds.access_token = tokens
            .get("access_token")
            .and_then(Value::as_str)
            .map(str::to_owned);
        self.creds.refresh_token = tokens
            .get("refresh_token")
            .and_then(Value::as_str)
            .map(str::to_owned);
        config::save(&self.creds)?;
        self.reload_client()
    }

    pub(crate) async fn health(&self) -> Result<Value> {
        self.client.get("/health").await
    }

    pub(crate) async fn login(&mut self, email: &str, password: &str) -> Result<Value> {
        let body = json!({ "email": email, "password": password });
        let tokens = self.client.post("/v1/auth/token", &body).await?;
        self.store_tokens(&tokens)?;
        Ok(json!({ "ok": true, "email": email }))
    }

    pub(crate) async fn register(
        &mut self,
        email: &str,
        password: &str,
        invite: Option<&str>,
        name: Option<&str>,
    ) -> Result<Value> {
        let mut body = json!({ "email": email, "password": password });
        if let Some(invite) = invite.map(str::trim).filter(|s| !s.is_empty()) {
            body["invite_code"] = json!(invite);
        }
        if let Some(name) = name.map(str::trim).filter(|s| !s.is_empty()) {
            body["display_name"] = json!(name);
        }
        let tokens = self.client.post("/v1/auth/register", &body).await?;
        self.store_tokens(&tokens)?;
        Ok(json!({
            "ok": true,
            "email": email,
            "invite": invite.is_some(),
        }))
    }

    pub(crate) fn save_api_key(&mut self, created: &Value) -> Result<()> {
        self.creds.url = Some(self.url.clone());
        self.creds.api_key = created
            .get("key")
            .and_then(Value::as_str)
            .map(str::to_owned);
        config::save(&self.creds)?;
        self.reload_client()
    }

    pub(crate) async fn invite(&self) -> Result<Value> {
        self.client.require_auth()?;
        self.client.post("/v1/auth/invite", &json!({})).await
    }

    pub(crate) async fn tasks_list(&self) -> Result<Value> {
        self.client.require_auth()?;
        tools::dispatch(&self.client, "list_tasks", json!({})).await
    }

    pub(crate) async fn tasks_add(&self, title: &str, inbox: bool) -> Result<Value> {
        self.client.require_auth()?;
        tools::dispatch(
            &self.client,
            "create_task",
            json!({ "title": title, "is_inbox": inbox }),
        )
        .await
    }
}

pub(crate) fn print_out(json_mode: bool, value: Value) {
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
