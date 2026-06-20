use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::core::error::AppError;
use crate::redis::session::SharedSession;

#[derive(Debug)]
pub struct AuthUser {
    pub uid: i32,
    pub username: String,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let session = parts
            .extensions
            .get::<SharedSession>()
            .ok_or_else(|| AppError::internal("session not in extensions"))?
            .clone();

        let session_map = session.load().await.map_err(AppError::from)?;

        if session_map.is_empty() {
            return Err(AppError::business(
                crate::core::error::AppErrorKind::InvalidSession,
            ));
        }

        let uid = session_map
            .get("uid")
            .and_then(|v| v.parse::<i32>().ok())
            .ok_or_else(|| AppError::business(crate::core::error::AppErrorKind::InvalidSession))?;

        let username = session_map
            .get("username")
            .ok_or_else(|| AppError::business(crate::core::error::AppErrorKind::InvalidSession))?;

        Ok(AuthUser {
            uid,
            username: username.clone(),
        })
    }
}

pub struct OptionalAuthUser(pub Option<AuthUser>);

impl<S> FromRequestParts<S> for OptionalAuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let session = match parts.extensions.get::<SharedSession>() {
            Some(s) => s.clone(),
            None => return Ok(OptionalAuthUser(None)),
        };

        let session_map = session.load().await.map_err(AppError::from)?;

        if session_map.is_empty() {
            return Ok(OptionalAuthUser(None));
        }

        let uid = match session_map.get("uid").and_then(|v| v.parse::<i32>().ok()) {
            Some(uid) => uid,
            None => return Ok(OptionalAuthUser(None)),
        };

        let username = session_map
            .get("username")
            .map(|s| s.to_string())
            .unwrap_or_default();

        Ok(OptionalAuthUser(Some(AuthUser { uid, username })))
    }
}

pub struct AdminUser(pub AuthUser);

impl<S> FromRequestParts<S> for AdminUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let session = parts
            .extensions
            .get::<SharedSession>()
            .ok_or_else(|| AppError::internal("session not in extensions"))?
            .clone();

        let session_map = session.load().await.map_err(AppError::from)?;

        if session_map.is_empty() {
            return Err(AppError::business(
                crate::core::error::AppErrorKind::InvalidSession,
            ));
        }

        let is_admin = session_map
            .get("is_admin")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);

        if is_admin == 0 {
            return Err(AppError::business(
                crate::core::error::AppErrorKind::UserNotAdmin,
            ));
        }

        let uid = session_map
            .get("uid")
            .and_then(|v| v.parse::<i32>().ok())
            .ok_or_else(|| AppError::business(crate::core::error::AppErrorKind::InvalidSession))?;

        let username = session_map
            .get("username")
            .ok_or_else(|| AppError::business(crate::core::error::AppErrorKind::InvalidSession))?;

        Ok(AdminUser(AuthUser {
            uid,
            username: username.clone(),
        }))
    }
}
