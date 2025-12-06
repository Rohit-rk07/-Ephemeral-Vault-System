use solana_client::rpc_client::RpcClient;
use crate::errors::AppError;

/// Deposit engine handles auto-deposit of SOL for trading fees
pub struct DepositEngine;

impl DepositEngine {
    /// Estimate required SOL for trading (includes gas fees)
    /// Formula: trade_amount + (gas_fee_per_transaction * estimated_transactions)
    pub async fn estimate_required_sol(
        trade_amount: u64,
        estimated_transactions: u32,
    ) -> Result<u64, AppError> {
        // Average Solana transaction fee: ~5,000 lamports
        const AVG_TX_FEE: u64 = 5_000;

        // Add buffer for priority fees (10%)
        let total_fees = (AVG_TX_FEE * estimated_transactions as u64) * 110 / 100;

        let required = trade_amount
            .checked_add(total_fees)
            .ok_or(AppError::InvalidInput("Amount overflow".to_string()))?;

        Ok(required)
    }

    /// Get current network fees from RPC
    pub async fn get_network_fees(rpc_url: &str) -> Result<u64, AppError> {
        let client = RpcClient::new(rpc_url.to_string());

        let fees = client
            .get_recent_prioritization_fees(&[])
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        // Return median fee or default 5000 lamports
        let fee = fees
            .iter()
            .map(|f| f.prioritization_fee)
            .collect::<Vec<_>>()
            .get(fees.len() / 2)
            .copied()
            .unwrap_or(5_000);

        Ok(fee)
    }

    /// Calculate deposit amount with safety margin
    pub async fn calculate_deposit_amount(
        trade_amount: u64,
        rpc_url: &str,
    ) -> Result<u64, AppError> {
        // Get current network fees
        let network_fee = Self::get_network_fees(rpc_url).await?;

        // Estimate 3 transactions: create_vault, approve_delegate, execute_trade
        let estimated_tx_fee = network_fee * 3;

        // Add 20% safety margin
        let total_with_margin = (trade_amount + estimated_tx_fee) * 120 / 100;

        Ok(total_with_margin)
    }

    /// Validate deposit amount against approved limit
    pub fn validate_deposit(
        current_balance: u64,
        deposit_amount: u64,
        approved_limit: u64,
    ) -> Result<(), AppError> {
        let new_balance = current_balance
            .checked_add(deposit_amount)
            .ok_or(AppError::InvalidInput("Amount overflow".to_string()))?;

        if new_balance > approved_limit {
            return Err(AppError::InvalidInput(
                format!(
                    "Deposit would exceed approved limit. Current: {}, Deposit: {}, Limit: {}",
                    current_balance, deposit_amount, approved_limit
                ),
            ));
        }

        Ok(())
    }

    /// Check if vault has sufficient balance for trade
    pub fn check_sufficient_balance(
        vault_balance: u64,
        trade_amount: u64,
        trading_fee: u64,
    ) -> Result<(), AppError> {
        let required = trade_amount
            .checked_add(trading_fee)
            .ok_or(AppError::InvalidInput("Amount overflow".to_string()))?;

        if vault_balance < required {
            return Err(AppError::InsufficientBalance);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_required_sol() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let result = runtime.block_on(DepositEngine::estimate_required_sol(1_000_000, 3));

        assert!(result.is_ok());
        let required = result.unwrap();
        assert!(required > 1_000_000); // Should include fees
    }

    #[test]
    fn test_validate_deposit() {
        let result = DepositEngine::validate_deposit(1_000_000, 2_000_000, 5_000_000);
        assert!(result.is_ok());

        let result = DepositEngine::validate_deposit(1_000_000, 5_000_000, 5_000_000);
        assert!(result.is_err()); // Exceeds limit
    }

    #[test]
    fn test_check_sufficient_balance() {
        let result = DepositEngine::check_sufficient_balance(1_000_000, 500_000, 5_000);
        assert!(result.is_ok());

        let result = DepositEngine::check_sufficient_balance(100_000, 500_000, 5_000);
        assert!(result.is_err()); // Insufficient balance
    }
}
