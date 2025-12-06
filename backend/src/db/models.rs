use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User (parent wallet owner)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub wallet_address: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Session (ephemeral trading session)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub ephemeral_private_key_encrypted: String, // AES-256 encrypted
    pub vault_pda: String,                        // On-chain vault PDA
    pub approved_limit_lamports: i64,
    pub session_duration_seconds: i32,
    pub expires_at: DateTime<Utc>,
    pub status: String, // active, expired, revoked, closed
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Delegation (parent wallet approval)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Delegation {
    pub id: Uuid,
    pub session_id: Uuid,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub approved_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub status: String, // approved, revoked
    pub tx_signature: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Vault (on-chain vault state snapshot)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Vault {
    pub id: Uuid,
    pub session_id: Uuid,
    pub vault_pda: String,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub balance_lamports: i64,
    pub approved_limit_lamports: i64,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Vault transaction (deposits, trades, withdrawals)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct VaultTransaction {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub session_id: Uuid,
    pub tx_type: String, // deposit, trade, withdrawal, fee
    pub amount_lamports: i64,
    pub token_pair: Option<String>, // e.g., SOL/USDC
    pub tx_signature: Option<String>,
    pub status: String, // pending, confirmed, failed
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Cleanup event (vault cleanup tracking)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CleanupEvent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub vault_pda: String,
    pub cleanup_caller: String,
    pub reward_lamports: i64,
    pub tx_signature: Option<String>,
    pub status: String, // pending, confirmed, failed
    pub created_at: DateTime<Utc>,
}

/// Audit log (security & compliance)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub action: String,
    pub details: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// Request/Response DTOs
// ============================================================================

/// Create session request
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSessionRequest {
    pub session_duration_seconds: i32,
    pub approved_limit_lamports: i64,
}

/// Create session response
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSessionResponse {
    pub session_id: Uuid,
    pub ephemeral_wallet: String,
    pub vault_pda: String,
    pub expires_at: DateTime<Utc>,
    pub status: String,
}

/// Approve delegation request
#[derive(Debug, Serialize, Deserialize)]
pub struct ApproveDelegationRequest {
    pub session_id: Uuid,
    pub transaction: String, // base64 encoded tx
}

/// Approve delegation response
#[derive(Debug, Serialize, Deserialize)]
pub struct ApproveDelegationResponse {
    pub session_id: Uuid,
    pub status: String,
    pub tx_signature: Option<String>,
    pub approved_at: DateTime<Utc>,
}

/// Deposit request
#[derive(Debug, Serialize, Deserialize)]
pub struct DepositRequest {
    pub session_id: Uuid,
    pub amount_lamports: i64,
}

/// Deposit response
#[derive(Debug, Serialize, Deserialize)]
pub struct DepositResponse {
    pub session_id: Uuid,
    pub vault_balance_lamports: i64,
    pub tx_signature: Option<String>,
    pub status: String,
}

/// Execute trade request
#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteTradeRequest {
    pub session_id: Uuid,
    pub amount_lamports: i64,
    pub token_pair: String, // e.g., SOL/USDC
}

/// Execute trade response
#[derive(Debug, Serialize, Deserialize)]
pub struct ExecuteTradeResponse {
    pub trade_id: Uuid,
    pub session_id: Uuid,
    pub amount_lamports: i64,
    pub trading_fee_lamports: i64,
    pub remaining_balance: i64,
    pub tx_signature: Option<String>,
    pub status: String,
}

/// Session status response
#[derive(Debug, Serialize, Deserialize)]
pub struct SessionStatusResponse {
    pub session_id: Uuid,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub vault_balance_lamports: i64,
    pub approved_limit_lamports: i64,
    pub status: String,
    pub expires_at: DateTime<Utc>,
    pub time_remaining_seconds: i64,
}

/// Revoke session request
#[derive(Debug, Serialize, Deserialize)]
pub struct RevokeSessionRequest {
    pub transaction: Option<String>, // base64 encoded tx
}

/// Revoke session response
#[derive(Debug, Serialize, Deserialize)]
pub struct RevokeSessionResponse {
    pub session_id: Uuid,
    pub status: String,
    pub returned_lamports: i64,
    pub tx_signature: Option<String>,
}

/// Register user request
#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterUserRequest {
    pub wallet_address: String,
    pub email: Option<String>,
}

/// Register user response
#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterUserResponse {
    pub user_id: Uuid,
    pub wallet_address: String,
    pub jwt_token: String,
}

/// Login request
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub wallet_address: String,
    pub signature: String, // base64 encoded
    pub message: String,
}

/// Login response
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user_id: Uuid,
    pub jwt_token: String,
}

/// Error response
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub details: Option<String>,
}

/// Health check response
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: DateTime<Utc>,
}
