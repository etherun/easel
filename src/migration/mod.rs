mod m20240101_000001_create_users_table;

use sea_orm_migration::prelude::*;

pub use m20240101_000001_create_users_table::Migration;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(Migration)]
    }
}

pub async fn run(db: &sea_orm::DatabaseConnection) -> Result<(), crate::core::error::AppError> {
    Migrator::up(db, None)
        .await
        .map_err(|e| crate::core::error::AppError::internal(format!("Migration failed: {}", e)))?;
    tracing::info!("Migrations completed");
    Ok(())
}
