use axum::{extract::State, Json};
use std::sync::Arc;
use chrono::Utc;
use uuid::Uuid;
use crate::db::models::{ExecuteTradeRequest, ExecuteTradeResponse};
use crate::db::{Database, SessionQueries, VaultQueries, VaultTransactionQueries};
use crate::errors::AppError;
use crate::services::{
    trade_executor::TradeExecutor,
    deposit_engine::DepositEngine,
    session_manager::SessionManager,
    vault_manager::VaultManager,
};

pub async fn execute(
    State(db): State<Arc<Database>>,
    Json(req): Json<ExecuteTradeRequest>,
) -> Result<Json<ExecuteTradeResponse>, AppError> {
    let dev_no_solana = std::env::var("DEV_NO_SOLANA").unwrap_or_default() == "1";

    // Get session
    let session = SessionQueries::get_by_id(db.pool(), req.session_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // Validate session not expired
    if Utc::now() >= session.expires_at {
        return Err(AppError::SessionExpired);
    }

    // Get vault
    let vault = VaultQueries::get_by_session(db.pool(), session.id)
        .await?
        .ok_or(AppError::VaultNotFound)?;

    // Calculate trading fee
    let amount_u64: u64 = req
        .amount_lamports
        .try_into()
        .map_err(|_| AppError::InvalidInput("Trade amount must be non-negative".to_string()))?;
    let trading_fee = TradeExecutor::calculate_trading_fee(amount_u64);

    // Validate trade
    TradeExecutor::validate_trade(amount_u64, trading_fee, vault.balance_lamports as u64)?;

    // Simulate trade execution
    let remaining_balance = TradeExecutor::simulate_trade(
        vault.balance_lamports as u64,
        amount_u64,
        trading_fee,
    )?;

    // Update vault balance
    VaultQueries::update_balance(db.pool(), vault.id, remaining_balance as i64).await?;

    // Log transaction
    let tx = VaultTransactionQueries::create(
        db.pool(),
        vault.id,
        session.id,
        "trade",
        req.amount_lamports as i64,
        Some(&req.token_pair),
        None,
    ).await?;

    // On-chain: execute_trade signed by ephemeral key (skipped in DEV_NO_SOLANA mode)
    let tx_sig = if dev_no_solana {
        "dev-trade".to_string()
    } else {
        let encryption_key = std::env::var("ENCRYPTION_KEY")
            .unwrap_or_else(|_| "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".to_string());
        let eph_kp = SessionManager::get_ephemeral_keypair(&session.ephemeral_private_key_encrypted, &encryption_key)?;
        let signer_path = std::env::var("PARENT_SIGNER_PATH")
            .unwrap_or_else(|_| format!("{}/.config/solana/id.json", std::env::var("HOME").unwrap_or_default()));
        let program_id = std::env::var("PROGRAM_ID").unwrap_or_else(|_| "YOUR_PROGRAM_ID_HERE".to_string());
        let rpc_url = std::env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string());
        VaultManager::execute_trade_on_chain(
            &rpc_url,
            &program_id,
            &signer_path,
            &session.vault_pda,
            &eph_kp,
            amount_u64,
            trading_fee,
        ).await?
    };

    // Update transaction status to confirmed with signature
    VaultTransactionQueries::update_status(db.pool(), tx.id, "confirmed", Some(&tx_sig)).await?;

    Ok(Json(ExecuteTradeResponse {
        trade_id: tx.id,
        session_id: session.id,
        amount_lamports: req.amount_lamports,
        trading_fee_lamports: trading_fee as i64,
        remaining_balance: remaining_balance as i64,
        tx_signature: Some(tx_sig),
        status: "confirmed".to_string(),
    }))
}
