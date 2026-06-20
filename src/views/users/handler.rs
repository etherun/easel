use axum::Extension;
use axum::Json;
use axum::extract::State;
use validator::Validate;

use crate::AppState;
use crate::core::error::AppError;
use crate::core::response::ApiResponse;
use crate::extractors::auth::AuthUser;
use crate::redis::session::SharedSession;
use crate::utils::crypto;
use crate::views::users::schema::{RegisterSchema, UserResponseSchema};
use crate::views::users::service::UserService;

#[tracing::instrument(skip(state, payload), fields(username = %payload.username))]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterSchema>,
) -> Result<Json<ApiResponse>, AppError> {
    payload.validate().map_err(|e| {
        AppError::custom_with_data(
            axum::http::StatusCode::BAD_REQUEST,
            "VALIDATION_ERROR",
            e.to_string(),
        )
    })?;
    let user = UserService::create(&state.db, &payload.username, &payload.password).await?;
    Ok(Json(ApiResponse::success(UserResponseSchema::from(user))))
}

#[tracing::instrument(skip(state, session, payload), fields(username = %payload.username))]
pub async fn login(
    State(state): State<AppState>,
    Extension(session): Extension<SharedSession>,
    Json(payload): Json<RegisterSchema>,
) -> Result<Json<ApiResponse>, AppError> {
    payload.validate().map_err(|e| {
        AppError::custom_with_data(
            axum::http::StatusCode::BAD_REQUEST,
            "VALIDATION_ERROR",
            e.to_string(),
        )
    })?;
    let user = UserService::find_by_username(&state.db, &payload.username).await?;

    if !crypto::verify_password(&payload.password, &user.salt, &user.password) {
        return Err(AppError::business(
            crate::core::error::AppErrorKind::InvalidPassword,
        ));
    }

    session.set("uid", user.id.to_string()).await;
    session.set("username", user.username.clone()).await;

    Ok(Json(ApiResponse::success(UserResponseSchema::from(user))))
}

#[tracing::instrument(skip(state), fields(uid = auth.uid))]
pub async fn current_user(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<ApiResponse>, AppError> {
    let user = UserService::find_by_id(&state.db, auth.uid).await?;
    Ok(Json(ApiResponse::success(UserResponseSchema::from(user))))
}

#[tracing::instrument(skip(session))]
pub async fn logout(
    Extension(session): Extension<SharedSession>,
) -> Result<Json<ApiResponse>, AppError> {
    if !session.is_empty().await? {
        session.clear().await?;
    }
    Ok(Json(ApiResponse::success_null()))
}
