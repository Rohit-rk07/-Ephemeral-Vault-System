use axum::{
    routing::{get, post, delete},
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing_subscriber;

mod config;
mod db;
mod handlers;
mod services;
mod crypto;
mod solana;
mod ws;
mod middleware;
mod errors;
mod utils;

use config::Config;
use db::Database;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("ephemeral_vault_backend=debug".parse()?),
        )
        .init();

    // Load config
    let config = Config::from_env()?;
    tracing::info!("Config loaded: {:?}", config);

    // Initialize database
    let db = Database::new(&config.database_url).await?;
    tracing::info!("Database connected");

    // Run migrations
    db.run_migrations().await?;
    tracing::info!("Migrations completed");

    let db = Arc::new(db);

    // Build router
    let app = Router::new()
        // Auth routes
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login", post(handlers::auth::login))
        
        // Session routes
        .route("/session/create", post(handlers::session::create))
        .route("/session/approve", post(handlers::session::approve))
        .route("/session/deposit", post(handlers::session::deposit))
        .route("/session/status/:session_id", get(handlers::session::status))
        .route("/session/revoke/:session_id", delete(handlers::session::revoke))
        
        // Trade routes
        .route("/trade/execute", post(handlers::trade::execute))
        
        // Health check
        .route("/health", get(handlers::health))
        
        // WebSocket
        .route("/ws/:session_id", get(ws::handlers::upgrade))
        
        // Middleware
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn(middleware::logging::log_requests))
        .with_state(db);

    // Start server
    let listener = tokio::net::TcpListener::bind(&config.server_addr).await?;
    tracing::info!("Server listening on {}", config.server_addr);

    axum::serve(listener, app).await?;

    Ok(())
}
