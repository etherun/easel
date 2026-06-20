use std::sync::Arc;

use ::redis::aio::ConnectionManager;
use sea_orm::DatabaseConnection;

pub mod config;
pub mod core;
pub mod database;
pub mod extractors;
pub mod middleware;
pub mod migration;
pub mod redis;
pub mod utils;
pub mod views;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub redis: ConnectionManager,
    pub settings: Arc<config::Settings>,
}
