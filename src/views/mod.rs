pub mod users;

use axum::Router;
use axum::routing::get;

use crate::AppState;
use crate::core::response::ApiResponse;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/ping", get(ping))
        .merge(users::routes())
}

async fn ping() -> axum::Json<ApiResponse> {
    axum::Json(ApiResponse::success("pong"))
}
