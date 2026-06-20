pub mod entity;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::config::Settings;
use crate::core::error::AppError;

pub async fn connect(settings: &Settings) -> Result<DatabaseConnection, AppError> {
    let url = settings.database_url();
    let mut opt = ConnectOptions::new(url);
    opt.max_connections(settings.db.pool_size);
    opt.sqlx_logging(false);

    let db = Database::connect(opt)
        .await
        .map_err(|e| AppError::internal(format!("Failed to connect to database: {}", e)))?;

    tracing::info!("Database connected");
    Ok(db)
}
