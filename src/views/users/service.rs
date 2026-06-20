use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};

use crate::core::error::{AppError, AppErrorKind};
use crate::database::entity::user;
use crate::utils::crypto;

pub struct UserService;

impl UserService {
    pub async fn create(
        db: &DatabaseConnection,
        username: &str,
        password: &str,
    ) -> Result<user::Model, AppError> {
        let (hashed, salt) = crypto::generate_password(password);
        let now = chrono::Utc::now().naive_utc();

        let model = user::ActiveModel {
            username: Set(username.to_string()),
            salt: Set(salt),
            password: Set(hashed),
            is_active: Set(true),
            created_time: Set(now),
            updated_time: Set(now),
            ..Default::default()
        };

        match model.insert(db).await {
            Ok(m) => Ok(m),
            Err(e) => {
                if AppError::is_duplicate_error(&e) {
                    Err(AppError::business_with_data(
                        AppErrorKind::DuplicateAccount,
                        "account already exists",
                    ))
                } else {
                    Err(AppError::business_with_data(
                        AppErrorKind::Forbidden,
                        e.to_string(),
                    ))
                }
            }
        }
    }

    pub async fn find_by_username(
        db: &DatabaseConnection,
        username: &str,
    ) -> Result<user::Model, AppError> {
        user::Entity::find()
            .filter(user::Column::Username.eq(username))
            .one(db)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::business(AppErrorKind::UserNotFound))
    }

    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<user::Model, AppError> {
        user::Entity::find_by_id(id)
            .one(db)
            .await
            .map_err(AppError::from)?
            .ok_or_else(|| AppError::business(AppErrorKind::UserIdNotFound))
    }
}
