use std::time::Duration;

use reqwest::{Client, Method};

use crate::core::error::AppError;

pub struct HttpRequest<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: Option<&'a reqwest::header::HeaderMap>,
    pub data: Option<&'a serde_json::Value>,
    pub body: Option<&'a serde_json::Value>,
    pub timeout: Option<Duration>,
    pub ignore_response: bool,
    pub follow_redirects: bool,
}

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
}

impl Default for HttpClient {
    fn default() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to build HTTP client");

        HttpClient { client }
    }
}

impl HttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn builder() -> HttpClientBuilder {
        HttpClientBuilder::default()
    }

    pub async fn fetch(&self, req: HttpRequest<'_>) -> Result<Option<serde_json::Value>, AppError> {
        let method = Method::from_bytes(req.method.as_bytes())
            .map_err(|e| AppError::internal(format!("Invalid HTTP method: {}", e)))?;

        let mut request = self.client.request(method, req.url);

        if let Some(h) = req.headers {
            request = request.headers(h.clone());
        }

        if let Some(d) = req.data {
            request = request.form(d);
        }

        if let Some(b) = req.body {
            request = request.json(b);
        }

        if let Some(t) = req.timeout {
            request = request.timeout(t);
        }

        let resp = request.send().await.map_err(|e| {
            if e.is_timeout() {
                AppError::custom(axum::http::StatusCode::GATEWAY_TIMEOUT, "TIMEOUT")
            } else {
                AppError::custom(
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    "REQUEST_ERROR",
                )
            }
        })?;

        let status = resp.status();

        if status.is_success() {
            if req.ignore_response {
                return Ok(None);
            }
            let json: serde_json::Value = resp.json().await.map_err(|_| {
                AppError::custom(axum::http::StatusCode::UNPROCESSABLE_ENTITY, "DECODE_ERROR")
            })?;
            return Ok(Some(json));
        }

        let body_text = resp.text().await.unwrap_or_default();

        let (status_code, status_str) = match status.as_u16() {
            404 => (axum::http::StatusCode::NOT_FOUND, "NOT_FOUND"),
            401 => (axum::http::StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            409 => (axum::http::StatusCode::CONFLICT, "CONFLICT"),
            503 => (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
            ),
            _ => (status, "ERROR"),
        };

        Err(AppError::custom_with_data(
            status_code,
            status_str,
            body_text,
        ))
    }
}

#[derive(Default)]
pub struct HttpClientBuilder {
    timeout: Option<Duration>,
    follow_redirects: bool,
}

impl HttpClientBuilder {
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn follow_redirects(mut self, follow: bool) -> Self {
        self.follow_redirects = follow;
        self
    }

    pub fn build(self) -> Result<HttpClient, AppError> {
        let mut builder = Client::builder();

        if let Some(t) = self.timeout {
            builder = builder.timeout(t);
        }

        if !self.follow_redirects {
            builder = builder.redirect(reqwest::redirect::Policy::none());
        }

        let client = builder
            .build()
            .map_err(|e| AppError::internal(format!("Failed to build HTTP client: {}", e)))?;

        Ok(HttpClient { client })
    }
}
