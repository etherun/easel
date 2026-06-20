use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppErrorKind {
    InvalidSession,
    InvalidPassword,
    UserNotFound,
    UserIdNotFound,
    DuplicateAccount,
    UserNotAdmin,
    ValidationError,
    Forbidden,
    Internal,
}

impl AppErrorKind {
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppErrorKind::InvalidSession
            | AppErrorKind::InvalidPassword
            | AppErrorKind::UserNotFound
            | AppErrorKind::UserIdNotFound
            | AppErrorKind::DuplicateAccount
            | AppErrorKind::UserNotAdmin
            | AppErrorKind::Forbidden => StatusCode::FORBIDDEN,
            AppErrorKind::ValidationError => StatusCode::BAD_REQUEST,
            AppErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            AppErrorKind::InvalidSession => "INVALID_SESSION",
            AppErrorKind::InvalidPassword => "INVALID_PASSWORD",
            AppErrorKind::UserNotFound => "USER_USER_NOTFOUND",
            AppErrorKind::UserIdNotFound => "USER_ID_NOTFOUND",
            AppErrorKind::DuplicateAccount => "FORBIDDEN_ERROR",
            AppErrorKind::UserNotAdmin => "USER_NOT_ADMIN",
            AppErrorKind::ValidationError => "VALIDATION_ERROR",
            AppErrorKind::Forbidden => "FORBIDDEN_ERROR",
            AppErrorKind::Internal => "INTERNAL_ERROR",
        }
    }
}

#[derive(Debug)]
pub enum AppError {
    Custom {
        status_code: StatusCode,
        status: String,
        data: Option<serde_json::Value>,
    },
    Business {
        kind: AppErrorKind,
        data: Option<serde_json::Value>,
    },
    Database(sea_orm::DbErr),
    Redis(::redis::RedisError),
    Internal(String),
}

impl AppError {
    pub fn custom(status_code: StatusCode, status: &str) -> Self {
        AppError::Custom {
            status_code,
            status: status.to_string(),
            data: None,
        }
    }

    pub fn custom_with_data(status_code: StatusCode, status: &str, data: impl Serialize) -> Self {
        AppError::Custom {
            status_code,
            status: status.to_string(),
            data: Some(serde_json::to_value(data).unwrap_or_default()),
        }
    }

    pub fn business(kind: AppErrorKind) -> Self {
        AppError::Business { kind, data: None }
    }

    pub fn business_with_data(kind: AppErrorKind, data: impl Serialize) -> Self {
        AppError::Business {
            kind,
            data: Some(serde_json::to_value(data).unwrap_or_default()),
        }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        AppError::Internal(msg.into())
    }

    pub fn is_duplicate_error(err: &sea_orm::DbErr) -> bool {
        let s = err.to_string();
        s.contains("uplicate") || s.contains("UNIQUE constraint")
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status_code, status, data) = match self {
            AppError::Custom {
                status_code,
                status,
                data,
            } => (status_code, status, data),
            AppError::Business { kind, data } => {
                (kind.status_code(), kind.as_str().to_string(), data)
            }
            AppError::Database(e) => {
                tracing::error!("Database error: {:?}", e);
                if Self::is_duplicate_error(&e) {
                    (
                        StatusCode::FORBIDDEN,
                        "FORBIDDEN_ERROR".to_string(),
                        Some(json!("account already exists")),
                    )
                } else {
                    (
                        StatusCode::FORBIDDEN,
                        "FORBIDDEN_ERROR".to_string(),
                        Some(json!(e.to_string())),
                    )
                }
            }
            AppError::Redis(e) => {
                tracing::error!("Redis error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "REDIS_ERROR".to_string(),
                    Some(json!(e.to_string())),
                )
            }
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR".to_string(),
                    Some(json!(msg)),
                )
            }
        };

        let body = json!({
            "status": status,
            "data": data,
        });

        (status_code, axum::Json(body)).into_response()
    }
}

impl From<sea_orm::DbErr> for AppError {
    fn from(e: sea_orm::DbErr) -> Self {
        AppError::Database(e)
    }
}

impl From<::redis::RedisError> for AppError {
    fn from(e: ::redis::RedisError) -> Self {
        AppError::Redis(e)
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for AppError {
    fn from(e: Box<dyn std::error::Error + Send + Sync>) -> Self {
        AppError::Internal(e.to_string())
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Custom {
                status_code,
                status,
                data,
            } => write!(f, "CustomError({}: {}, {:?})", status_code, status, data),
            AppError::Business { kind, data } => {
                write!(
                    f,
                    "BusinessError({}: {}, {:?})",
                    kind.status_code(),
                    kind.as_str(),
                    data
                )
            }
            AppError::Database(e) => write!(f, "Database({})", e),
            AppError::Redis(e) => write!(f, "Redis({})", e),
            AppError::Internal(msg) => write!(f, "Internal({})", msg),
        }
    }
}

impl std::error::Error for AppError {}
