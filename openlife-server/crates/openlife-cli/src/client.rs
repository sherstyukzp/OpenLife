use anyhow::{bail, Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{Client as Http, Method};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Clone)]
pub struct Client {
    base: String,
    http: Http,
    token: Option<String>,
    api_key: Option<String>,
}

impl Client {
    pub fn new(base: String, token: Option<String>, api_key: Option<String>) -> Result<Self> {
        let http = Http::builder().no_proxy().build().context("http client")?;
        Ok(Self {
            base: base.trim_end_matches('/').to_string(),
            http,
            token,
            api_key,
        })
    }

    pub fn require_auth(&self) -> Result<()> {
        if self.token.is_none() && self.api_key.is_none() {
            bail!("not signed in (openlife login or OPENLIFE_API_KEY / OPENLIFE_TOKEN)");
        }
        Ok(())
    }

    fn auth_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        if let Some(key) = &self.api_key {
            headers.insert(
                "X-API-Key",
                HeaderValue::from_str(key).context("api key header")?,
            );
        } else if let Some(token) = &self.token {
            let value = format!("Bearer {token}");
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&value).context("auth header")?,
            );
        }
        Ok(headers)
    }

    fn headers(&self) -> Result<HeaderMap> {
        let mut headers = self.auth_headers()?;
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }

    pub async fn request(&self, method: Method, path: &str, body: Option<&Value>) -> Result<Value> {
        let url = format!("{}{path}", self.base);
        let mut req = self.http.request(method, &url).headers(self.headers()?);
        if let Some(body) = body {
            req = req.json(body);
        }
        let resp = req.send().await.with_context(|| format!("{url}"))?;
        let status = resp.status();
        let bytes = resp.bytes().await.context("read body")?;
        if bytes.is_empty() {
            if status.is_success() {
                return Ok(Value::Null);
            }
            bail!("HTTP {status} empty body");
        }
        let value: Value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        if !status.is_success() {
            bail!("HTTP {status}: {value}");
        }
        Ok(value)
    }

    pub async fn get(&self, path: &str) -> Result<Value> {
        self.request(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<Value> {
        self.request(Method::POST, path, Some(body)).await
    }

    pub async fn patch(&self, path: &str, body: &Value) -> Result<Value> {
        self.request(Method::PATCH, path, Some(body)).await
    }

    pub async fn delete(&self, path: &str) -> Result<Value> {
        self.request(Method::DELETE, path, None).await
    }

    pub async fn json<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<T> {
        let value = self.request(method, path, body).await?;
        serde_json::from_value(value).context("decode json")
    }

    pub async fn get_bytes(&self, path: &str) -> Result<Vec<u8>> {
        let url = format!("{}{path}", self.base);
        let resp = self
            .http
            .request(Method::GET, &url)
            .headers(self.auth_headers()?)
            .send()
            .await
            .with_context(|| format!("{url}"))?;
        let status = resp.status();
        let bytes = resp.bytes().await.context("read body")?;
        if !status.is_success() {
            bail!("HTTP {status}: {}", String::from_utf8_lossy(&bytes));
        }
        Ok(bytes.to_vec())
    }

    pub async fn put_bytes(
        &self,
        path: &str,
        bytes: Vec<u8>,
        extra: &[(&str, &str)],
    ) -> Result<Value> {
        let url = format!("{}{path}", self.base);
        let mut headers = self.auth_headers()?;
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/octet-stream"),
        );
        for (name, value) in extra {
            headers.insert(
                reqwest::header::HeaderName::from_bytes(name.as_bytes()).context("header name")?,
                HeaderValue::from_str(value).context("header value")?,
            );
        }
        let resp = self
            .http
            .request(Method::PUT, &url)
            .headers(headers)
            .body(bytes)
            .send()
            .await
            .with_context(|| format!("{url}"))?;
        let status = resp.status();
        let body = resp.bytes().await.context("read body")?;
        let value: Value = serde_json::from_slice(&body)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&body).into_owned()));
        if !status.is_success() {
            bail!("HTTP {status}: {value}");
        }
        Ok(value)
    }
}
