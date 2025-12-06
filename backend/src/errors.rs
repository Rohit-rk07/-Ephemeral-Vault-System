use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

use crate::db::models::ErrorResponse;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,

    #[error("Not found")]
    NotFound,

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Solana RPC error: {0}")]
    SolanaRpcError(String),

    #[error("Transaction signing error: {0}")]
    TransactionSigningError(String),

    #[error("Encryption error: {0}")]
    EncryptionError(String),

    #[error("Session expired")]
    SessionExpired,

    #[error("Vault not found")]
    VaultNotFound,

    #[error("Insufficient balance")]
    InsufficientBalance,

    #[error("Invalid signature")]
    InvalidSignature,

    #[error("Internal server error")]
    InternalServerError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message, details) = match self {
            AppError::DatabaseError(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error",
                Some(msg),
            ),
            AppError::InvalidInput(msg) => (
                StatusCode::BAD_REQUEST,
                "Invalid input",
                Some(msg),
            ),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                None,
            ),
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "Forbidden",
                None,
            ),
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "Not found",
                None,
            ),
            AppError::Conflict(msg) => (
                StatusCode::CONFLICT,
                "Conflict",
                Some(msg),
            ),
            AppError::RateLimitExceeded => (
                StatusCode::TOO_MANY_REQUESTS,
                "Rate limit exceeded",
                None,
            ),
            AppError::SolanaRpcError(msg) => (
                StatusCode::BAD_GATEWAY,
                "Solana RPC error",
                Some(msg),
            ),
            AppError::TransactionSigningError(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Transaction signing error",
                Some(msg),
            ),
            AppError::EncryptionError(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Encryption error",
                Some(msg),
            ),
            AppError::SessionExpired => (
                StatusCode::GONE,
                "Session expired",
                None,
            ),
            AppError::VaultNotFound => (
                StatusCode::NOT_FOUND,
                "Vault not found",
                None,
            ),
            AppError::InsufficientBalance => (
                StatusCode::BAD_REQUEST,
                "Insufficient balance",
                None,
            ),
            AppError::InvalidSignature => (
                StatusCode::UNAUTHORIZED,
                "Invalid signature",
                None,
            ),
            AppError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error",
                None,
            ),
        };

        let error_response = ErrorResponse {
            error: error_message.to_string(),
            details,
        };

        (status, Json(error_response)).into_response()
    }
}
