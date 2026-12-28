use crate::client::Client;
use crate::config;
use crate::tools;
use anyhow::{Context, Result};
use openlife_core::{all_tools, VERSION};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Debug, Deserialize)]
struct RpcRequest {
    #[serde(default)]
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

fn ok(id: Option<Value>, result: Value) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        id,
        result: Some(result),
        error: None,
    }
}

fn err(id: Option<Value>, code: i64, message: String) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        id,
        result: None,
        error: Some(json!({ "code": code, "message": message })),
    }
}

pub async fn run() -> Result<()> {
    let creds = config::load();
    let url = config::resolve_url(None, &creds);
    let client = Client::new(
        url,
        config::resolve_token(&creds),
        config::resolve_api_key(&creds),
    )?;
    client.require_auth().context("MCP auth")?;

    let stdin = tokio::io::stdin();
    let mut lines = BufReader::new(stdin).lines();
    let mut stdout = tokio::io::stdout();

    while let Some(line) = lines.next_line().await? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let req: RpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                let resp = err(None, -32700, format!("parse error: {e}"));
                write_msg(&mut stdout, &resp).await?;
                continue;
            }
        };
        if req.method.starts_with("notifications/") || req.id.is_none() {
            continue;
        }
        let resp = handle(&client, req).await;
        write_msg(&mut stdout, &resp).await?;
    }
    Ok(())
}

async fn write_msg(stdout: &mut tokio::io::Stdout, resp: &RpcResponse) -> Result<()> {
    let line = serde_json::to_string(resp)?;
    stdout.write_all(line.as_bytes()).await?;
    stdout.write_all(b"\n").await?;
    stdout.flush().await?;
    Ok(())
}

async fn handle(client: &Client, req: RpcRequest) -> RpcResponse {
    let _ = req.jsonrpc;
    match req.method.as_str() {
        "initialize" => {
            let protocol = req
                .params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05");
            ok(
                req.id,
                json!({
                    "protocolVersion": protocol,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "openlife", "version": VERSION }
                }),
            )
        }
        "ping" => ok(req.id, json!({})),
        "tools/list" => {
            let tools: Vec<Value> = all_tools()
                .into_iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": t.input_schema
                    })
                })
                .collect();
            ok(req.id, json!({ "tools": tools }))
        }
        "tools/call" => {
            let name = req.params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = req.params.get("arguments").cloned().unwrap_or(json!({}));
            match tools::dispatch(client, name, args).await {
                Ok(value) => {
                    let text =
                        serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
                    ok(
                        req.id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }),
                    )
                }
                Err(e) => ok(
                    req.id,
                    json!({
                        "content": [{ "type": "text", "text": format!("{e:#}") }],
                        "isError": true
                    }),
                ),
            }
        }
        other => err(req.id, -32601, format!("method not found: {other}")),
    }
}
