pub mod auth;
pub mod session;
pub mod trade;

use axum::Json;
use crate::db::models::HealthResponse;
use chrono::Utc;

/// Health check endpoint
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        timestamp: Utc::now(),
    })
}
