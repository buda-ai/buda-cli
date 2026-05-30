use anyhow::{anyhow, Context, Result};
use reqwest::{Client, Method, StatusCode};
use serde_json::{json, Map, Value};

pub(crate) struct BudaClient {
    client: Client,
    base_url: String,
    api_key: Option<String>,
    system_admin_key: Option<String>,
    embed_token: Option<String>,
}

impl BudaClient {
    pub(crate) fn new(
        base_url: String,
        api_key: Option<String>,
        system_admin_key: Option<String>,
        embed_token: Option<String>,
    ) -> Result<Self> {
        Ok(Self {
            client: Client::builder().build()?,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            system_admin_key,
            embed_token,
        })
    }

    pub(crate) async fn public(
        &self,
        method: Method,
        path: &str,
        query: Option<Vec<(&'static str, String)>>,
        body: Option<Value>,
    ) -> Result<Value> {
        self.request(method, path, None, query, body).await
    }

    pub(crate) async fn user(
        &self,
        method: Method,
        path: &str,
        query: Option<Vec<(&'static str, String)>>,
        body: Option<Value>,
    ) -> Result<Value> {
        let token = self
            .api_key
            .as_deref()
            .ok_or_else(|| anyhow!("missing API key; pass --api-key or set BUDA_API_KEY"))?;
        self.request(method, path, Some(token), query, body).await
    }

    pub(crate) async fn system_admin(
        &self,
        method: Method,
        path: &str,
        query: Option<Vec<(&'static str, String)>>,
        body: Option<Value>,
    ) -> Result<Value> {
        let token = self.system_admin_key.as_deref().ok_or_else(|| {
            anyhow!(
                "missing system admin key; pass --system-admin-key or set BUDA_SYSTEM_ADMIN_KEY"
            )
        })?;
        self.request(method, path, Some(token), query, body).await
    }

    pub(crate) async fn embed(
        &self,
        method: Method,
        path: &str,
        query: Option<Vec<(&'static str, String)>>,
        body: Option<Value>,
    ) -> Result<Value> {
        let token = self.embed_token.as_deref().ok_or_else(|| {
            anyhow!("missing embed token; pass --embed-token or set BUDA_EMBED_TOKEN")
        })?;
        self.request(method, path, Some(token), query, body).await
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        query: Option<Vec<(&'static str, String)>>,
        body: Option<Value>,
    ) -> Result<Value> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self
            .client
            .request(method, url)
            .header("accept", "application/json");

        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        if let Some(query) = query {
            request = request.query(&query);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request.send().await?;
        let status = response.status();
        let text = response.text().await?;
        if !status.is_success() {
            return Err(anyhow!(
                "request failed with {}: {}",
                status,
                body_or_status_text(status, &text)
            ));
        }
        if text.trim().is_empty() {
            return Ok(json!({ "ok": true }));
        }
        serde_json::from_str(&text).with_context(|| format!("response was not valid JSON: {text}"))
    }
}

fn body_or_status_text(status: StatusCode, text: &str) -> String {
    if text.trim().is_empty() {
        status
            .canonical_reason()
            .unwrap_or("unknown error")
            .to_string()
    } else {
        text.to_string()
    }
}

pub(crate) fn json_body<const N: usize>(entries: [(&str, Option<Value>); N]) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        if let Some(value) = value {
            map.insert(key.to_string(), value);
        }
    }
    Value::Object(map)
}

pub(crate) fn optional_query<const N: usize>(
    entries: [(&'static str, Option<String>); N],
) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    for (key, value) in entries {
        push_query(&mut query, key, value);
    }
    query
}

pub(crate) fn push_query(
    query: &mut Vec<(&'static str, String)>,
    key: &'static str,
    value: Option<String>,
) {
    if let Some(value) = value {
        query.push((key, value));
    }
}
