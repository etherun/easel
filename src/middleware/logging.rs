use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderName;
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::session::UidLog;

pub async fn logging_middleware(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let ip = get_request_ip(&request);
    let start = Instant::now();

    let response = next.run(request).await;

    let duration = start.elapsed().as_millis();
    let status = response.status().as_u16();

    let uid = response
        .extensions()
        .get::<UidLog>()
        .map(|u| u.0.as_str())
        .unwrap_or("unknown");

    if status >= 400 {
        tracing::error!(
            "{} | uid: {} | {} {} | {} {}ms",
            ip,
            uid,
            method,
            status,
            path,
            duration
        );
    } else {
        tracing::info!(
            "{} | uid: {} | {} {} | {} {}ms",
            ip,
            uid,
            method,
            status,
            path,
            duration
        );
    }

    response
}

fn get_request_ip(request: &Request) -> String {
    if let Some(forwarded) = request
        .headers()
        .get(HeaderName::from_static("x-forwarded-for"))
        && let Ok(s) = forwarded.to_str()
    {
        return s.split(',').next().unwrap_or("unknown").trim().to_string();
    }
    if let Some(conn_info) = request
        .extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
    {
        return conn_info.0.ip().to_string();
    }
    "unknown".to_string()
}
