use std::net::SocketAddr;

use axum::Router;
use axum::middleware::{from_fn, from_fn_with_state};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tracing_subscriber::EnvFilter;

use easel::config::Settings;
use easel::middleware::logging::logging_middleware;
use easel::middleware::session::session_middleware;
use easel::migration;
use easel::{AppState, database, redis, views};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let settings = std::sync::Arc::new(Settings::load().await?);
    tracing::info!("Environment: {}", settings.current_env);

    let db = database::connect(&settings).await?;
    migration::run(&db).await?;

    let redis_conn = redis::connect(&settings).await?;

    let state = AppState {
        db,
        redis: redis_conn,
        settings,
    };

    let allowed_origins: Vec<axum::http::HeaderValue> = state
        .settings
        .server
        .allowed_origins
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();

    let cors_layer = if allowed_origins.is_empty() {
        CorsLayer::new()
            .allow_origin(tower_http::cors::Any)
            .allow_methods(tower_http::cors::Any)
            .allow_headers(tower_http::cors::Any)
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(allowed_origins))
            .allow_methods(tower_http::cors::Any)
            .allow_headers(tower_http::cors::Any)
            .allow_credentials(true)
    };

    let app = Router::new()
        .nest("/api/v1", views::routes())
        .layer(cors_layer)
        .layer(from_fn_with_state(state.clone(), session_middleware))
        .layer(from_fn(logging_middleware))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
