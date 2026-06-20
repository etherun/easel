use std::sync::LazyLock;

use regex::Regex;

use crate::core::error::AppError;
use axum::http::StatusCode;

static P_EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\w\.-]+@[\w\.-]+\.\w+$").unwrap());

static P_TEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:(?:\+|00)86)?1[3-9]\d{9}$").unwrap());

pub fn email(value: &str) -> Result<(), AppError> {
    if !P_EMAIL.is_match(value) {
        return Err(AppError::custom(
            StatusCode::BAD_REQUEST,
            "Invalid email input.",
        ));
    }
    Ok(())
}

pub fn tel(value: &str) -> Result<(), AppError> {
    if !P_TEL.is_match(value) {
        return Err(AppError::custom(
            StatusCode::BAD_REQUEST,
            "Invalid tel input.",
        ));
    }
    Ok(())
}

pub fn contact(value: &str) -> Result<(), AppError> {
    if !P_TEL.is_match(value) && !P_EMAIL.is_match(value) {
        return Err(AppError::custom(
            StatusCode::BAD_REQUEST,
            "Invalid contact input.",
        ));
    }
    Ok(())
}
