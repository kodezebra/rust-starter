use crate::config::DEFAULT_PORT;
use crate::error::{NetError, Result};
use crate::protocol::{HealthInfo, PairResponse};
use reqwest::header::HeaderValue;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct LanClient {
    http: reqwest::Client,
    base_url: String,
    token: Option<String>,
}

impl LanClient {
    pub fn new(base_url: impl Into<String>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()?;
        Ok(Self {
            http,
            base_url: normalize_base_url(&base_url.into())?,
            token: None,
        })
    }

    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn health(&self) -> Result<HealthInfo> {
        let url = format!("{}/api/v1/health", self.base_url);
        let response = self.http.get(&url).send().await?;
        decode(response).await
    }

    pub async fn pair(
        &self,
        code: &str,
        device_id: &str,
        device_name: &str,
    ) -> Result<PairResponse> {
        let url = format!("{}/api/v1/pair/complete", self.base_url);
        let body = crate::protocol::PairRequest {
            code: code.to_string(),
            device_id: device_id.to_string(),
            device_name: device_name.to_string(),
        };
        let response = self.http.post(&url).json(&body).send().await?;
        decode(response).await
    }

    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let request = self.authorized(self.http.get(self.url(path)));
        decode(request.send().await?).await
    }

    pub async fn get_json_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T> {
        let request = self.authorized(self.http.get(self.url(path))).query(query);
        decode(request.send().await?).await
    }

    pub async fn post_json<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
        idempotency_key: Option<&str>,
    ) -> Result<T> {
        let mut builder = self.authorized(self.http.post(self.url(path))).json(body);
        if let Some(key) = idempotency_key {
            if let Ok(value) = HeaderValue::from_str(key) {
                builder = builder.header("Idempotency-Key", value);
            }
        }
        decode(builder.send().await?).await
    }

    pub async fn put_json<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let request = self.authorized(self.http.put(self.url(path))).json(body);
        decode(request.send().await?).await
    }

    pub async fn delete_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let request = self.authorized(self.http.delete(self.url(path)));
        decode(request.send().await?).await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn authorized(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.token {
            Some(token) => builder.bearer_auth(token),
            None => builder,
        }
    }
}

async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T> {
    let status = response.status();
    if status.is_success() {
        return Ok(response.json::<T>().await?);
    }
    let text = response.text().await.unwrap_or_default();
    let message = serde_json::from_str::<crate::protocol::ErrorBody>(&text)
        .map(|b| b.error)
        .unwrap_or_else(|_| text.chars().take(300).collect());
    if status.as_u16() == 401 {
        return Err(NetError::Unauthorized);
    }
    Err(NetError::Remote {
        status: status.as_u16(),
        message,
    })
}

/// Accept `192.168.1.10`, `192.168.1.10:8787`, or a full `http://…` URL.
pub fn normalize_base_url(input: &str) -> Result<String> {
    let trimmed = input.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(NetError::InvalidAddress("empty address".into()));
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let after_scheme = with_scheme
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(&with_scheme);
    let host_and_port = after_scheme.split('/').next().unwrap_or(after_scheme);
    if host_and_port.contains(':') {
        Ok(with_scheme)
    } else {
        Ok(format!("{with_scheme}:{DEFAULT_PORT}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_addresses() {
        assert_eq!(
            normalize_base_url("192.168.1.10").unwrap(),
            format!("http://192.168.1.10:{DEFAULT_PORT}")
        );
        assert_eq!(
            normalize_base_url("http://192.168.1.10:9000/").unwrap(),
            "http://192.168.1.10:9000"
        );
        assert!(normalize_base_url("  ").is_err());
    }
}
