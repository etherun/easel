use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;
use cookie::time::Duration as CookieDuration;
use cookie::{Cookie, SameSite};

use crate::AppState;
use crate::core::error::AppError;
use crate::redis::session::{Session, SharedSession};
use crate::utils::crypto::generate_session_id;

#[derive(Clone)]
pub struct UidLog(pub String);

pub async fn session_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = request.uri().path().to_string();
    let cookie_name = state.settings.session.name.clone();
    let expire_seconds = state.settings.session.expire_seconds;
    let secure = state.settings.is_prod_env();

    let session_id =
        extract_session_cookie(&request, &cookie_name).unwrap_or_else(generate_session_id);

    let session = Session::new(session_id.clone(), state.redis.clone(), expire_seconds);
    let shared: SharedSession = Arc::new(session);

    let mut request = request;
    request.extensions_mut().insert(shared.clone());

    let mut response = next.run(request).await;

    if path.ends_with("/clear-session") || path.ends_with("/logout") {
        let cookie = Cookie::build((cookie_name.clone(), ""))
            .max_age(CookieDuration::ZERO)
            .build();
        if let Ok(value) = cookie.to_string().parse() {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
        return Ok(response);
    }

    shared.flush().await?;

    if let Ok(Some(uid)) = shared.get("uid").await {
        response.extensions_mut().insert(UidLog(uid));
    }

    let cookie = Cookie::build((cookie_name, session_id))
        .http_only(true)
        .max_age(CookieDuration::seconds(expire_seconds as i64))
        .same_site(SameSite::Strict)
        .secure(secure)
        .build();
    if let Ok(value) = cookie.to_string().parse() {
        response.headers_mut().append(header::SET_COOKIE, value);
    }

    Ok(response)
}

fn extract_session_cookie(request: &Request, cookie_name: &str) -> Option<String> {
    request
        .headers()
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .filter_map(|s| Cookie::parse(s.trim()).ok())
        .find(|c| c.name() == cookie_name)
        .map(|c| c.value().to_string())
}
