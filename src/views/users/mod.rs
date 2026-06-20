mod handler;
mod schema;
mod service;

use axum::Router;
use axum::routing::{get, post};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(handler::register))
        .route("/login", post(handler::login))
        .route("/current-user", get(handler::current_user))
        .route("/logout", post(handler::logout))
}
