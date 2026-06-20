use serde_json::Value;

use crate::config::NacosConfig;
use crate::core::error::AppError;

pub async fn fetch_nacos_config(cfg: &NacosConfig) -> Result<Value, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| AppError::internal(format!("Failed to create HTTP client: {}", e)))?;

    let base_url = format!("http://{}/nacos/v1/cs/configs", cfg.server_url);

    let mut request = client.get(&base_url).query(&[
        ("dataId", cfg.data_id.as_str()),
        ("group", cfg.group.as_str()),
        ("tenant", cfg.namespace_id.as_str()),
    ]);

    if !cfg.access_key.is_empty() && !cfg.secret_key.is_empty() {
        let token = login_nacos(&client, &cfg.server_url, &cfg.access_key, &cfg.secret_key).await;
        if let Some(t) = token {
            request = request.query(&[("accessToken", t.as_str())]);
        }
    }

    let resp = request
        .send()
        .await
        .map_err(|e| AppError::internal(format!("Nacos request failed: {}", e)))?;

    if !resp.status().is_success() {
        return Err(AppError::internal(format!(
            "Nacos returned status {}",
            resp.status()
        )));
    }

    let text = resp
        .text()
        .await
        .map_err(|e| AppError::internal(format!("Failed to read Nacos response: {}", e)))?;

    let value: Value = serde_json::from_str(&text)
        .map_err(|e| AppError::internal(format!("Failed to parse Nacos config JSON: {}", e)))?;

    Ok(value)
}

async fn login_nacos(
    client: &reqwest::Client,
    server_url: &str,
    access_key: &str,
    secret_key: &str,
) -> Option<String> {
    let login_url = format!("http://{}/nacos/v1/auth/login", server_url);

    let resp = client
        .post(&login_url)
        .query(&[("username", access_key), ("password", secret_key)])
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let body: Value = resp.json().await.ok()?;
    body.get("accessToken")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}
