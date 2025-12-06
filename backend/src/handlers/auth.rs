use axum::{extract::State, Json};
use std::sync::Arc;
use uuid::Uuid;
use crate::db::models::{RegisterUserRequest, RegisterUserResponse, LoginRequest, LoginResponse};
use crate::db::{Database, UserQueries};
use crate::errors::AppError;
use crate::utils::is_valid_solana_address;

pub async fn register(
    State(db): State<Arc<Database>>,
    Json(req): Json<RegisterUserRequest>,
) -> Result<Json<RegisterUserResponse>, AppError> {
    // Validate wallet address
    if !is_valid_solana_address(&req.wallet_address) {
        return Err(AppError::InvalidInput("Invalid Solana wallet address".to_string()));
    }

    // Check if user already exists
    if let Some(_) = UserQueries::get_by_wallet(db.pool(), &req.wallet_address).await? {
        return Err(AppError::Conflict("User already registered".to_string()));
    }

    // Create new user
    let user = UserQueries::create(
        db.pool(),
        &req.wallet_address,
        req.email.as_deref(),
    ).await?;

    // TODO: Generate JWT token
    let jwt_token = format!("jwt_token_for_{}", user.id);

    Ok(Json(RegisterUserResponse {
        user_id: user.id,
        wallet_address: user.wallet_address,
        jwt_token,
    }))
}

pub async fn login(
    State(db): State<Arc<Database>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    // Validate wallet address
    if !is_valid_solana_address(&req.wallet_address) {
        return Err(AppError::InvalidInput("Invalid Solana wallet address".to_string()));
    }

    // Get user
    let user = UserQueries::get_by_wallet(db.pool(), &req.wallet_address)
        .await?
        .ok_or(AppError::NotFound)?;

    // TODO: Verify signature
    // For now, just accept any signature
    if req.signature.is_empty() || req.message.is_empty() {
        return Err(AppError::InvalidSignature);
    }

    // TODO: Generate JWT token
    let jwt_token = format!("jwt_token_for_{}", user.id);

    Ok(Json(LoginResponse {
        user_id: user.id,
        jwt_token,
    }))
}
