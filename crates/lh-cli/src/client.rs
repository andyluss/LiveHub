use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

pub struct Client {
    base: String,
    token: Option<String>,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(base: String, token: Option<String>) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            base: base.trim_end_matches('/').to_owned(),
            token,
            agent,
        }
    }

    fn auth_header(&self) -> Result<String> {
        self.token
            .as_ref()
            .map(|token| format!("Bearer {token}"))
            .ok_or_else(|| {
                anyhow!(
                    "no session token found; use --token, --token-file, LIVEHUB_TOKEN, or --vault with session-token"
                )
            })
    }

    pub fn rpc(&self, method: &str, params: Value) -> Result<Value> {
        let authorization = self.auth_header()?;
        let url = format!("{}/rpc", self.base);
        let response = self
            .agent
            .post(&url)
            .header("Authorization", &authorization)
            .header("X-LiveHub-Request", "1")
            .header("Content-Type", "application/json")
            .send_json(json!({
                "jsonrpc": "2.0",
                "id": method,
                "method": method,
                "params": params,
            }))
            .map_err(|error| anyhow!("request to {url} failed: {error}"))?;

        let status = response.status();
        let text = response
            .into_body()
            .read_to_string()
            .context("failed to read daemon response")?;

        let payload: Value = serde_json::from_str(&text)
            .with_context(|| format!("daemon returned HTTP {status} but not JSON: {text}"))?;

        if let Some(error) = payload.get("error") {
            let code = error
                .get("code")
                .and_then(Value::as_i64)
                .map(|code| code.to_string())
                .unwrap_or_else(|| "?".to_owned());
            let message = error
                .as_str()
                .or_else(|| error.get("message").and_then(Value::as_str))
                .unwrap_or("unknown RPC error");
            let detail = error.get("data").cloned().unwrap_or(Value::Null);
            let suffix = if detail.is_null() {
                String::new()
            } else {
                format!(" ({})", compact_json(&detail))
            };
            bail!("RPC error {code}: {message}{suffix}");
        }

        let status_code = status.as_u16();
        if !(200..300).contains(&status_code) {
            bail!("daemon returned HTTP {status_code}: {text}");
        }

        payload
            .get("result")
            .cloned()
            .ok_or_else(|| anyhow!("daemon response has no result: {text}"))
    }

    pub fn health(&self) -> Result<Value> {
        let url = format!("{}/health", self.base);
        let response = self
            .agent
            .get(&url)
            .call()
            .map_err(|error| anyhow!("request to {url} failed: {error}"))?;
        let status = response.status();
        let text = response
            .into_body()
            .read_to_string()
            .context("failed to read health response")?;
        let status_code = status.as_u16();
        if !(200..300).contains(&status_code) {
            bail!("daemon returned HTTP {status_code}: {text}");
        }
        serde_json::from_str(&text).with_context(|| format!("invalid health JSON: {text}"))
    }

    pub fn get_bytes(&self, path: &str) -> Result<Vec<u8>> {
        let authorization = self.auth_header()?;
        let url = format!("{}{}", self.base, path);
        let response = self
            .agent
            .get(&url)
            .header("Authorization", &authorization)
            .header("X-LiveHub-Request", "1")
            .call()
            .map_err(|error| anyhow!("request to {url} failed: {error}"))?;
        let status = response.status();
        let mut body = response.into_body();
        let bytes = body
            .with_config()
            .limit(512 * 1024 * 1024)
            .read_to_vec()
            .with_context(|| format!("failed to read {url}"))?;
        let status_code = status.as_u16();
        if !(200..300).contains(&status_code) {
            bail!(
                "daemon returned HTTP {status_code}: {}",
                String::from_utf8_lossy(&bytes)
            );
        }
        Ok(bytes)
    }
}

fn compact_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "{}".to_owned())
}
