pub mod session;

use ::redis::aio::ConnectionManager;

use crate::config::Settings;
use crate::core::error::AppError;

pub async fn connect(settings: &Settings) -> Result<ConnectionManager, AppError> {
    let url = settings.session_redis_url();
    let client = ::redis::Client::open(url)
        .map_err(|e| AppError::internal(format!("Failed to create Redis client: {}", e)))?;
    let manager = ConnectionManager::new(client)
        .await
        .map_err(|e| AppError::internal(format!("Failed to connect to Redis: {}", e)))?;

    tracing::info!("Redis connected");
    Ok(manager)
}
