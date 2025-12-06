use sqlx::PgPool;
use chrono::Utc;
use crate::errors::AppError;
use crate::db::schema::SessionQueries;

/// Cleanup monitor runs background job to cleanup expired vaults
pub struct CleanupMonitor;

impl CleanupMonitor {
    /// Start background cleanup job (runs every 60 seconds)
    pub async fn start(pool: PgPool) -> Result<(), AppError> {
        tokio::spawn(async move {
            loop {
                // Run cleanup every 60 seconds
                tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;

                match Self::cleanup_expired_vaults(&pool).await {
                    Ok(count) => {
                        tracing::info!("Cleaned up {} expired vaults", count);
                    }
                    Err(e) => {
                        tracing::error!("Cleanup job failed: {:?}", e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Find and cleanup expired vaults
    pub async fn cleanup_expired_vaults(pool: &PgPool) -> Result<u32, AppError> {
        // Get all expired sessions
        let expired_sessions = SessionQueries::get_expired_sessions(pool).await?;

        let mut cleanup_count = 0;

        for session in expired_sessions {
            // Mark session as expired
            let _ = SessionQueries::update_status(pool, session.id, "expired").await;

            // TODO: Call on-chain cleanup instruction
            // This would:
            // 1. Build cleanup_vault instruction
            // 2. Sign with cleanup caller keypair
            // 3. Submit to Solana network
            // 4. Wait for confirmation
            // 5. Log cleanup event

            cleanup_count += 1;
        }

        Ok(cleanup_count)
    }

    /// Check if session is expired
    pub fn is_session_expired(expires_at: chrono::DateTime<Utc>) -> bool {
        Utc::now() >= expires_at
    }

    /// Calculate time until cleanup eligibility
    pub fn time_until_cleanup(expires_at: chrono::DateTime<Utc>) -> i64 {
        let duration = expires_at.signed_duration_since(Utc::now());
        duration.num_seconds().max(0)
    }

    /// Estimate cleanup reward
    pub fn estimate_cleanup_reward() -> u64 {
        // Fixed reward: 0.00001 SOL = 10,000 lamports
        10_000
    }

    /// Validate cleanup can proceed
    pub fn validate_cleanup(
        vault_balance: u64,
        is_expired: bool,
    ) -> Result<(), AppError> {
        if !is_expired {
            return Err(AppError::InvalidInput(
                "Vault is not expired yet".to_string(),
            ));
        }

        let reward = Self::estimate_cleanup_reward();
        if vault_balance < reward {
            return Err(AppError::InsufficientBalance);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_session_expired() {
        let now = Utc::now();
        let past = now - chrono::Duration::hours(1);
        let future = now + chrono::Duration::hours(1);

        assert!(CleanupMonitor::is_session_expired(past));
        assert!(!CleanupMonitor::is_session_expired(future));
    }

    #[test]
    fn test_time_until_cleanup() {
        let now = Utc::now();
        let future = now + chrono::Duration::seconds(100);

        let time_remaining = CleanupMonitor::time_until_cleanup(future);
        assert!(time_remaining > 0 && time_remaining <= 100);
    }

    #[test]
    fn test_estimate_cleanup_reward() {
        let reward = CleanupMonitor::estimate_cleanup_reward();
        assert_eq!(reward, 10_000);
    }

    #[test]
    fn test_validate_cleanup() {
        let now = Utc::now();
        let expired = now - chrono::Duration::hours(1);

        let result = CleanupMonitor::validate_cleanup(50_000, true);
        assert!(result.is_ok());

        let result = CleanupMonitor::validate_cleanup(5_000, true);
        assert!(result.is_err()); // Insufficient balance for reward
    }
}
