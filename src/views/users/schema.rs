use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::database::entity::user;

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterSchema {
    #[validate(length(
        min = 3,
        max = 50,
        message = "username must be between 3 and 50 characters"
    ))]
    pub username: String,
    #[validate(length(
        min = 8,
        max = 128,
        message = "password must be between 8 and 128 characters"
    ))]
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponseSchema {
    pub id: i32,
    pub username: String,
    pub is_active: bool,
    pub created_time: NaiveDateTime,
    pub updated_time: NaiveDateTime,
}

impl From<user::Model> for UserResponseSchema {
    fn from(m: user::Model) -> Self {
        UserResponseSchema {
            id: m.id,
            username: m.username,
            is_active: m.is_active,
            created_time: m.created_time,
            updated_time: m.updated_time,
        }
    }
}
