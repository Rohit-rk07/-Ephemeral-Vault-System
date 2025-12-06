use axum::{extract::{State, Path}, Json};
use std::sync::Arc;
use chrono::Utc;
use uuid::Uuid;
use crate::db::models::*;
use crate::db::{Database, SessionQueries, VaultQueries, DelegationQueries, UserQueries};
use crate::errors::AppError;
use crate::services::{
    session_manager::SessionManager,
    vault_manager::VaultManager,
    deposit_engine::DepositEngine,
    delegation_manager::DelegationManager,
};
use crate::utils::time_remaining_seconds;
use solana_client::rpc_client::RpcClient;
use solana_sdk::signature::{read_keypair_file, Signer};

pub async fn create(
    State(db): State<Arc<Database>>,
    Json(req): Json<CreateSessionRequest>,
) -> Result<Json<CreateSessionResponse>, AppError> {
    let dev_no_solana = std::env::var("DEV_NO_SOLANA").unwrap_or_default() == "1";
    // Validate session duration
    if req.session_duration_seconds <= 0 {
        return Err(AppError::InvalidInput("Session duration must be > 0".to_string()));
    }

    if req.approved_limit_lamports == 0 {
        return Err(AppError::InvalidInput("Approved limit must be > 0".to_string()));
    }

    // Generate ephemeral keypair
    let keypair = SessionManager::generate_ephemeral_keypair()?;
    let ephemeral_wallet = SessionManager::get_public_key(&keypair);

    // TODO: Get parent wallet from JWT context
    // For local dev, use the default signer at ~/.config/solana/id.json
    let signer_path = std::env::var("PARENT_SIGNER_PATH")
        .unwrap_or_else(|_| format!("{}/.config/solana/id.json", std::env::var("HOME").unwrap_or_default()));
    let parent_kp = read_keypair_file(&signer_path)
        .map_err(|_| AppError::InvalidInput("Parent signer not found".to_string()))?;
    let parent_wallet = parent_kp.pubkey().to_string();

    // Encrypt keypair for storage
    let encryption_key = std::env::var("ENCRYPTION_KEY")
        .unwrap_or_else(|_| "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".to_string());
    let encrypted_key = SessionManager::encrypt_keypair(&keypair, &encryption_key)?;

    // On-chain: create vault via Anchor program and get PDA (skipped in DEV_NO_SOLANA mode)
    let vault_pda_str = if dev_no_solana {
        format!("dev_vault_{}", Uuid::new_v4())
    } else {
        let program_id = std::env::var("PROGRAM_ID")
            .unwrap_or_else(|_| "YOUR_PROGRAM_ID_HERE".to_string());
        let rpc_url = std::env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string());
        // Estimate expiry slot from current slot (~2 slots/sec)
        let rpc = RpcClient::new(rpc_url.clone());
        let current_slot = rpc.get_slot().map_err(|e| AppError::SolanaRpcError(e.to_string()))?;
        let slot_delta = (req.session_duration_seconds as u64).saturating_mul(2).saturating_add(100);
        let expiry_slot = current_slot.saturating_add(slot_delta);

        // Call synchronous Anchor client logic on a blocking thread to avoid nested Tokio runtimes
        let rpc_url_cloned = rpc_url.clone();
        let program_id_cloned = program_id.clone();
        let signer_path_cloned = signer_path.clone();
        let parent_wallet_cloned = parent_wallet.clone();
        let ephemeral_wallet_cloned = ephemeral_wallet.clone();
        let approved_limit: u64 = req
            .approved_limit_lamports
            .try_into()
            .map_err(|_| AppError::InvalidInput("Approved limit invalid".to_string()))?;

        let (vault_pda_str, _tx_sig) = tokio::task::spawn_blocking(move || {
            VaultManager::create_vault_on_chain(
                &rpc_url_cloned,
                &program_id_cloned,
                &signer_path_cloned,
                &parent_wallet_cloned,
                &ephemeral_wallet_cloned,
                approved_limit,
                expiry_slot,
            )
        })
        .await
        .map_err(|_| AppError::InternalServerError)??;

        vault_pda_str
    };

    // Ensure we have a user associated to the parent_wallet (until JWT is wired)
    let user = if let Some(u) = UserQueries::get_by_wallet(db.pool(), &parent_wallet).await? {
        u
    } else {
        UserQueries::create(db.pool(), &parent_wallet, None).await?
    };
    let user_id = user.id;
    let session = SessionQueries::create(
        db.pool(),
        user_id,
        &parent_wallet,
        &ephemeral_wallet,
        &encrypted_key,
        &vault_pda_str,
        req.approved_limit_lamports,
        req.session_duration_seconds,
    ).await?;

    let expires_at = Utc::now() + chrono::Duration::seconds(req.session_duration_seconds as i64);

    Ok(Json(CreateSessionResponse {
        session_id: session.id,
        ephemeral_wallet,
        vault_pda: vault_pda_str,
        expires_at,
        status: "active".to_string(),
    }))
}

pub async fn approve(
    State(db): State<Arc<Database>>,
    Json(req): Json<ApproveDelegationRequest>,
) -> Result<Json<ApproveDelegationResponse>, AppError> {
    let dev_no_solana = std::env::var("DEV_NO_SOLANA").unwrap_or_default() == "1";
    // Get session
    let session = SessionQueries::get_by_id(db.pool(), req.session_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // Validate session not expired
    if Utc::now() >= session.expires_at {
        return Err(AppError::SessionExpired);
    }

    // On-chain: approve delegate (skipped in DEV_NO_SOLANA mode)
    let tx_sig = if dev_no_solana {
        "dev-approve".to_string()
    } else {
        let signer_path = std::env::var("PARENT_SIGNER_PATH")
            .unwrap_or_else(|_| format!("{}/.config/solana/id.json", std::env::var("HOME").unwrap_or_default()));
        let program_id = std::env::var("PROGRAM_ID")
            .unwrap_or_else(|_| "YOUR_PROGRAM_ID_HERE".to_string());
        let rpc_url = std::env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string());
        VaultManager::approve_delegate_on_chain(
            &rpc_url,
            &program_id,
            &signer_path,
            &session.parent_wallet,
            &session.vault_pda,
            &session.ephemeral_wallet,
        ).await?
    };

    // Create delegation in DB with tx signature
    let delegation = DelegationQueries::create(
        db.pool(),
        session.id,
        &session.parent_wallet,
        &session.ephemeral_wallet,
        Some(&tx_sig),
    ).await?;

    Ok(Json(ApproveDelegationResponse {
        session_id: session.id,
        status: "approved".to_string(),
        tx_signature: Some(tx_sig),
        approved_at: delegation.approved_at,
    }))
}

pub async fn deposit(
    State(db): State<Arc<Database>>,
    Json(req): Json<DepositRequest>,
) -> Result<Json<DepositResponse>, AppError> {
    let dev_no_solana = std::env::var("DEV_NO_SOLANA").unwrap_or_default() == "1";
    // Get session
    let session = SessionQueries::get_by_id(db.pool(), req.session_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // Validate session not expired
    if Utc::now() >= session.expires_at {
        return Err(AppError::SessionExpired);
    }

    // Validate deposit amount
    let deposit_u64: u64 = req
        .amount_lamports
        .try_into()
        .map_err(|_| AppError::InvalidInput("Deposit amount must be non-negative".to_string()))?;
    let approved_u64: u64 = session
        .approved_limit_lamports
        .try_into()
        .map_err(|_| AppError::InvalidInput("Approved limit invalid".to_string()))?;
    DepositEngine::validate_deposit(0, deposit_u64, approved_u64)?;

    // Create vault in DB if not exists
    let vault = VaultQueries::get_by_session(db.pool(), session.id).await?;
    let vault = if let Some(v) = vault {
        v
    } else {
        VaultQueries::create(
            db.pool(),
            session.id,
            &session.vault_pda,
            &session.parent_wallet,
            &session.ephemeral_wallet,
            session.approved_limit_lamports,
            session.expires_at,
        ).await?
    };

    // On-chain: auto-deposit SOL into the vault (skipped in DEV_NO_SOLANA mode)
    let tx_sig = if dev_no_solana {
        "dev-deposit".to_string()
    } else {
        let signer_path = std::env::var("PARENT_SIGNER_PATH")
            .unwrap_or_else(|_| format!("{}/.config/solana/id.json", std::env::var("HOME").unwrap_or_default()));
        let program_id = std::env::var("PROGRAM_ID")
            .unwrap_or_else(|_| "YOUR_PROGRAM_ID_HERE".to_string());
        let rpc_url = std::env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string());
        let deposit_u64: u64 = req
            .amount_lamports
            .try_into()
            .map_err(|_| AppError::InvalidInput("Deposit amount must be non-negative".to_string()))?;
        VaultManager::auto_deposit_on_chain(
            &rpc_url,
            &program_id,
            &signer_path,
            &session.parent_wallet,
            &session.vault_pda,
            deposit_u64,
        ).await?
    };

    // Update vault balance locally
    let new_balance = vault.balance_lamports + req.amount_lamports;
    VaultQueries::update_balance(db.pool(), vault.id, new_balance).await?;

    Ok(Json(DepositResponse {
        session_id: session.id,
        vault_balance_lamports: new_balance,
        tx_signature: Some(tx_sig),
        status: "confirmed".to_string(),
    }))
}

pub async fn status(
    State(db): State<Arc<Database>>,
    Path(session_id): Path<Uuid>,
) -> Result<Json<SessionStatusResponse>, AppError> {
    // Get session
    let session = SessionQueries::get_by_id(db.pool(), session_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // Get vault (create if missing)
    let vault = if let Some(v) = VaultQueries::get_by_session(db.pool(), session.id).await? {
        v
    } else {
        VaultQueries::create(
            db.pool(),
            session.id,
            &session.vault_pda,
            &session.parent_wallet,
            &session.ephemeral_wallet,
            session.approved_limit_lamports,
            session.expires_at,
        ).await?
    };

    let time_remaining = time_remaining_seconds(session.expires_at);

    Ok(Json(SessionStatusResponse {
        session_id: session.id,
        parent_wallet: session.parent_wallet,
        ephemeral_wallet: session.ephemeral_wallet,
        vault_balance_lamports: vault.balance_lamports,
        approved_limit_lamports: session.approved_limit_lamports,
        status: session.status,
        expires_at: session.expires_at,
        time_remaining_seconds: time_remaining,
    }))
}

pub async fn revoke(
    State(db): State<Arc<Database>>,
    Path(session_id): Path<Uuid>,
    Json(_req): Json<RevokeSessionRequest>,
) -> Result<Json<RevokeSessionResponse>, AppError> {
    let dev_no_solana = std::env::var("DEV_NO_SOLANA").unwrap_or_default() == "1";
    // Get session
    let session = SessionQueries::get_by_id(db.pool(), session_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // Get vault
    let vault = VaultQueries::get_by_session(db.pool(), session.id)
        .await?
        .ok_or(AppError::VaultNotFound)?;

    // On-chain: revoke access and return funds (skipped in DEV_NO_SOLANA mode)
    let tx_sig = if dev_no_solana {
        "dev-revoke".to_string()
    } else {
        let signer_path = std::env::var("PARENT_SIGNER_PATH")
            .unwrap_or_else(|_| format!("{}/.config/solana/id.json", std::env::var("HOME").unwrap_or_default()));
        let program_id = std::env::var("PROGRAM_ID")
            .unwrap_or_else(|_| "YOUR_PROGRAM_ID_HERE".to_string());
        let rpc_url = std::env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string());
        VaultManager::revoke_access_on_chain(
            &rpc_url,
            &program_id,
            &signer_path,
            &session.parent_wallet,
            &session.vault_pda,
            &session.ephemeral_wallet,
        ).await?
    };

    // Mark session as revoked and deactivate vault locally
    SessionQueries::update_status(db.pool(), session.id, "revoked").await?;
    VaultQueries::deactivate(db.pool(), vault.id).await?;

    Ok(Json(RevokeSessionResponse {
        session_id: session.id,
        status: "revoked".to_string(),
        returned_lamports: vault.balance_lamports,
        tx_signature: Some(tx_sig),
    }))
}
