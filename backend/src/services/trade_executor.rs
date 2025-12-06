use solana_client::rpc_client::RpcClient;
use crate::errors::AppError;

/// Trade executor handles trade execution via ephemeral wallet
pub struct TradeExecutor;

impl TradeExecutor {
    /// Validate trade parameters
    pub fn validate_trade(
        amount_lamports: u64,
        trading_fee_lamports: u64,
        vault_balance: u64,
    ) -> Result<(), AppError> {
        if amount_lamports == 0 {
            return Err(AppError::InvalidInput("Trade amount must be > 0".to_string()));
        }

        if trading_fee_lamports == 0 {
            return Err(AppError::InvalidInput("Trading fee must be > 0".to_string()));
        }

        let total = amount_lamports
            .checked_add(trading_fee_lamports)
            .ok_or(AppError::InvalidInput("Amount overflow".to_string()))?;

        if vault_balance < total {
            return Err(AppError::InsufficientBalance);
        }

        Ok(())
    }

    /// Calculate trading fee (default: 0.1% of trade amount)
    pub fn calculate_trading_fee(trade_amount: u64) -> u64 {
        // 0.1% = 1/1000
        (trade_amount / 1000).max(1_000) // Minimum 1000 lamports
    }

    /// Estimate slippage for trade
    pub fn estimate_slippage(trade_amount: u64, slippage_percent: u32) -> Result<u64, AppError> {
        if slippage_percent > 100 {
            return Err(AppError::InvalidInput("Slippage cannot exceed 100%".to_string()));
        }

        let slippage = (trade_amount * slippage_percent as u64) / 100;
        Ok(slippage)
    }

    /// Build trade execution instruction (mock: just validates)
    pub fn build_trade_instruction(
        vault_pda: &str,
        amount_lamports: u64,
        trading_fee_lamports: u64,
    ) -> Result<serde_json::Value, AppError> {
        Self::validate_trade(amount_lamports, trading_fee_lamports, amount_lamports + trading_fee_lamports)?;

        Ok(serde_json::json!({
            "vault_pda": vault_pda,
            "amount_lamports": amount_lamports,
            "trading_fee_lamports": trading_fee_lamports,
            "total_deduction": amount_lamports + trading_fee_lamports,
        }))
    }

    /// Get trade status from on-chain
    pub async fn get_trade_status(
        rpc_url: &str,
        tx_signature: &str,
    ) -> Result<String, AppError> {
        let client = RpcClient::new(rpc_url.to_string());

        let sig = tx_signature
            .parse()
            .map_err(|_| AppError::InvalidInput("Invalid signature".to_string()))?;

        match client.get_signature_status(&sig) {
            Ok(Some(status)) => {
                if status.is_ok() {
                    Ok("confirmed".to_string())
                } else {
                    Ok("failed".to_string())
                }
            }
            Ok(None) => Ok("pending".to_string()),
            Err(e) => Err(AppError::SolanaRpcError(e.to_string())),
        }
    }

    /// Simulate trade execution (for testing)
    pub fn simulate_trade(
        vault_balance: u64,
        trade_amount: u64,
        trading_fee_lamports: u64,
    ) -> Result<u64, AppError> {
        Self::validate_trade(trade_amount, trading_fee_lamports, vault_balance)?;

        let remaining = vault_balance
            .checked_sub(trade_amount)
            .and_then(|b| b.checked_sub(trading_fee_lamports))
            .ok_or(AppError::InvalidInput("Calculation error".to_string()))?;

        Ok(remaining)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_trade() {
        let result = TradeExecutor::validate_trade(500_000, 5_000, 1_000_000);
        assert!(result.is_ok());

        let result = TradeExecutor::validate_trade(0, 5_000, 1_000_000);
        assert!(result.is_err()); // Zero amount

        let result = TradeExecutor::validate_trade(500_000, 5_000, 100_000);
        assert!(result.is_err()); // Insufficient balance
    }

    #[test]
    fn test_calculate_trading_fee() {
        let fee = TradeExecutor::calculate_trading_fee(1_000_000);
        assert_eq!(fee, 1_000); // 0.1% of 1M

        let fee = TradeExecutor::calculate_trading_fee(100_000);
        assert_eq!(fee, 1_000); // Minimum fee
    }

    #[test]
    fn test_estimate_slippage() {
        let slippage = TradeExecutor::estimate_slippage(1_000_000, 1).unwrap();
        assert_eq!(slippage, 10_000); // 1% of 1M

        let result = TradeExecutor::estimate_slippage(1_000_000, 150);
        assert!(result.is_err()); // Slippage > 100%
    }

    #[test]
    fn test_simulate_trade() {
        let remaining = TradeExecutor::simulate_trade(1_000_000, 500_000, 5_000).unwrap();
        assert_eq!(remaining, 495_000);
    }
}
