use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::*;
use crate::errors::AppError;

/// User queries
pub struct UserQueries;

impl UserQueries {
    pub async fn create(
        pool: &PgPool,
        wallet_address: &str,
        email: Option<&str>,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (wallet_address, email, created_at, updated_at)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(wallet_address)
        .bind(email)
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    pub async fn get_by_wallet(pool: &PgPool, wallet_address: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE wallet_address = $1",
        )
        .bind(wallet_address)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    pub async fn get_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }
}

/// Session queries
pub struct SessionQueries;

impl SessionQueries {
    pub async fn create(
        pool: &PgPool,
        user_id: Uuid,
        parent_wallet: &str,
        ephemeral_wallet: &str,
        ephemeral_private_key_encrypted: &str,
        vault_pda: &str,
        approved_limit_lamports: i64,
        session_duration_seconds: i32,
    ) -> Result<Session, AppError> {
        let expires_at = Utc::now() + chrono::Duration::seconds(session_duration_seconds as i64);

        let session = sqlx::query_as::<_, Session>(
            r#"
            INSERT INTO sessions (
                user_id, parent_wallet, ephemeral_wallet, ephemeral_private_key_encrypted,
                vault_pda, approved_limit_lamports, session_duration_seconds,
                expires_at, status, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(parent_wallet)
        .bind(ephemeral_wallet)
        .bind(ephemeral_private_key_encrypted)
        .bind(vault_pda)
        .bind(approved_limit_lamports)
        .bind(session_duration_seconds)
        .bind(expires_at)
        .bind("active")
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(session)
    }

    pub async fn get_by_id(pool: &PgPool, session_id: Uuid) -> Result<Option<Session>, AppError> {
        let session = sqlx::query_as::<_, Session>(
            "SELECT * FROM sessions WHERE id = $1",
        )
        .bind(session_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(session)
    }

    pub async fn get_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Session>, AppError> {
        let sessions = sqlx::query_as::<_, Session>(
            "SELECT * FROM sessions WHERE user_id = $1 ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(sessions)
    }

    pub async fn update_status(
        pool: &PgPool,
        session_id: Uuid,
        status: &str,
    ) -> Result<Session, AppError> {
        let session = sqlx::query_as::<_, Session>(
            "UPDATE sessions SET status = $1, updated_at = $2 WHERE id = $3 RETURNING *",
        )
        .bind(status)
        .bind(Utc::now())
        .bind(session_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(session)
    }

    pub async fn get_active_sessions(pool: &PgPool) -> Result<Vec<Session>, AppError> {
        let sessions = sqlx::query_as::<_, Session>(
            "SELECT * FROM sessions WHERE status = 'active' AND expires_at > NOW()",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(sessions)
    }

    pub async fn get_expired_sessions(pool: &PgPool) -> Result<Vec<Session>, AppError> {
        let sessions = sqlx::query_as::<_, Session>(
            "SELECT * FROM sessions WHERE status = 'active' AND expires_at <= NOW()",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(sessions)
    }
}

/// Delegation queries
pub struct DelegationQueries;

impl DelegationQueries {
    pub async fn create(
        pool: &PgPool,
        session_id: Uuid,
        parent_wallet: &str,
        ephemeral_wallet: &str,
        tx_signature: Option<&str>,
    ) -> Result<Delegation, AppError> {
        let delegation = sqlx::query_as::<_, Delegation>(
            r#"
            INSERT INTO delegations (
                session_id, parent_wallet, ephemeral_wallet, approved_at, status, tx_signature, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(session_id)
        .bind(parent_wallet)
        .bind(ephemeral_wallet)
        .bind(Utc::now())
        .bind("approved")
        .bind(tx_signature)
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(delegation)
    }

    pub async fn get_by_session(
        pool: &PgPool,
        session_id: Uuid,
    ) -> Result<Option<Delegation>, AppError> {
        let delegation = sqlx::query_as::<_, Delegation>(
            "SELECT * FROM delegations WHERE session_id = $1",
        )
        .bind(session_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(delegation)
    }

    pub async fn revoke(pool: &PgPool, delegation_id: Uuid) -> Result<Delegation, AppError> {
        let delegation = sqlx::query_as::<_, Delegation>(
            "UPDATE delegations SET status = 'revoked', revoked_at = $1 WHERE id = $2 RETURNING *",
        )
        .bind(Utc::now())
        .bind(delegation_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(delegation)
    }
}

/// Vault queries
pub struct VaultQueries;

impl VaultQueries {
    pub async fn create(
        pool: &PgPool,
        session_id: Uuid,
        vault_pda: &str,
        parent_wallet: &str,
        ephemeral_wallet: &str,
        approved_limit_lamports: i64,
        expires_at: chrono::DateTime<Utc>,
    ) -> Result<Vault, AppError> {
        let vault = sqlx::query_as::<_, Vault>(
            r#"
            INSERT INTO vaults (
                session_id, vault_pda, parent_wallet, ephemeral_wallet,
                balance_lamports, approved_limit_lamports, expires_at, is_active,
                created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(session_id)
        .bind(vault_pda)
        .bind(parent_wallet)
        .bind(ephemeral_wallet)
        .bind(0i64)
        .bind(approved_limit_lamports)
        .bind(expires_at)
        .bind(true)
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(vault)
    }

    pub async fn get_by_session(pool: &PgPool, session_id: Uuid) -> Result<Option<Vault>, AppError> {
        let vault = sqlx::query_as::<_, Vault>(
            "SELECT * FROM vaults WHERE session_id = $1",
        )
        .bind(session_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(vault)
    }

    pub async fn update_balance(
        pool: &PgPool,
        vault_id: Uuid,
        new_balance: i64,
    ) -> Result<Vault, AppError> {
        let vault = sqlx::query_as::<_, Vault>(
            "UPDATE vaults SET balance_lamports = $1, updated_at = $2 WHERE id = $3 RETURNING *",
        )
        .bind(new_balance)
        .bind(Utc::now())
        .bind(vault_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(vault)
    }

    pub async fn deactivate(pool: &PgPool, vault_id: Uuid) -> Result<Vault, AppError> {
        let vault = sqlx::query_as::<_, Vault>(
            "UPDATE vaults SET is_active = false, updated_at = $1 WHERE id = $2 RETURNING *",
        )
        .bind(Utc::now())
        .bind(vault_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(vault)
    }
}

/// Vault transaction queries
pub struct VaultTransactionQueries;

impl VaultTransactionQueries {
    pub async fn create(
        pool: &PgPool,
        vault_id: Uuid,
        session_id: Uuid,
        tx_type: &str,
        amount_lamports: i64,
        token_pair: Option<&str>,
        tx_signature: Option<&str>,
    ) -> Result<VaultTransaction, AppError> {
        let tx = sqlx::query_as::<_, VaultTransaction>(
            r#"
            INSERT INTO vault_transactions (
                vault_id, session_id, tx_type, amount_lamports, token_pair,
                tx_signature, status, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(vault_id)
        .bind(session_id)
        .bind(tx_type)
        .bind(amount_lamports)
        .bind(token_pair)
        .bind(tx_signature)
        .bind("pending")
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(tx)
    }

    pub async fn update_status(
        pool: &PgPool,
        tx_id: Uuid,
        status: &str,
        error_message: Option<&str>,
    ) -> Result<VaultTransaction, AppError> {
        let tx = sqlx::query_as::<_, VaultTransaction>(
            "UPDATE vault_transactions SET status = $1, error_message = $2, updated_at = $3 WHERE id = $4 RETURNING *",
        )
        .bind(status)
        .bind(error_message)
        .bind(Utc::now())
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(tx)
    }

    pub async fn get_by_vault(pool: &PgPool, vault_id: Uuid) -> Result<Vec<VaultTransaction>, AppError> {
        let txs = sqlx::query_as::<_, VaultTransaction>(
            "SELECT * FROM vault_transactions WHERE vault_id = $1 ORDER BY created_at DESC",
        )
        .bind(vault_id)
        .fetch_all(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(txs)
    }
}

/// Cleanup event queries
pub struct CleanupEventQueries;

impl CleanupEventQueries {
    pub async fn create(
        pool: &PgPool,
        session_id: Uuid,
        vault_pda: &str,
        cleanup_caller: &str,
        reward_lamports: i64,
    ) -> Result<CleanupEvent, AppError> {
        let event = sqlx::query_as::<_, CleanupEvent>(
            r#"
            INSERT INTO cleanup_events (
                session_id, vault_pda, cleanup_caller, reward_lamports, status, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(session_id)
        .bind(vault_pda)
        .bind(cleanup_caller)
        .bind(reward_lamports)
        .bind("pending")
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(event)
    }

    pub async fn update_status(
        pool: &PgPool,
        event_id: Uuid,
        status: &str,
        tx_signature: Option<&str>,
    ) -> Result<CleanupEvent, AppError> {
        let event = sqlx::query_as::<_, CleanupEvent>(
            "UPDATE cleanup_events SET status = $1, tx_signature = $2 WHERE id = $3 RETURNING *",
        )
        .bind(status)
        .bind(tx_signature)
        .bind(event_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(event)
    }
}

/// Audit log queries
pub struct AuditLogQueries;

impl AuditLogQueries {
    pub async fn log(
        pool: &PgPool,
        user_id: Option<Uuid>,
        session_id: Option<Uuid>,
        action: &str,
        details: Option<serde_json::Value>,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<AuditLog, AppError> {
        let log = sqlx::query_as::<_, AuditLog>(
            r#"
            INSERT INTO audit_log (
                user_id, session_id, action, details, ip_address, user_agent, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(session_id)
        .bind(action)
        .bind(details)
        .bind(ip_address)
        .bind(user_agent)
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(log)
    }
}
