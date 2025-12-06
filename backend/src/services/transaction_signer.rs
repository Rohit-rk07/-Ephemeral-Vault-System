use solana_sdk::signer::Signer;
use solana_sdk::transaction::Transaction;
use solana_sdk::instruction::Instruction;
use solana_sdk::message::Message;
use solana_client::rpc_client::RpcClient;
use solana_sdk::hash::Hash;
use crate::errors::AppError;

/// Transaction signer handles Solana transaction signing
pub struct TransactionSigner;

impl TransactionSigner {
    /// Build a transaction from instructions
    pub fn build_transaction(
        instructions: Vec<Instruction>,
        payer: &dyn Signer,
        recent_blockhash: [u8; 32],
    ) -> Result<Transaction, AppError> {
        let message = Message::new(&instructions, Some(&payer.pubkey()));

        let mut transaction = Transaction::new_unsigned(message);
        // Set recent blockhash on the message
        transaction.message.recent_blockhash = Hash::new_from_array(recent_blockhash);

        Ok(transaction)
    }

    /// Sign transaction with a signer
    pub fn sign_transaction(
        transaction: &mut Transaction,
        signers: &[&dyn Signer],
    ) -> Result<(), AppError> {
        transaction.sign(signers, transaction.message.recent_blockhash);
        Ok(())
    }

    /// Submit signed transaction to Solana network
    pub async fn submit_transaction(
        rpc_url: &str,
        transaction: &Transaction,
    ) -> Result<String, AppError> {
        let client = RpcClient::new(rpc_url.to_string());

        let signature = client
            .send_transaction(transaction)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(signature.to_string())
    }

    /// Get recent blockhash for transaction
    pub async fn get_recent_blockhash(rpc_url: &str) -> Result<[u8; 32], AppError> {
        let client = RpcClient::new(rpc_url.to_string());

        let blockhash = client
            .get_latest_blockhash()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(blockhash.to_bytes())
    }

    /// Wait for transaction confirmation
    pub async fn wait_for_confirmation(
        rpc_url: &str,
        signature: &str,
    ) -> Result<bool, AppError> {
        let client = RpcClient::new(rpc_url.to_string());

        let sig = signature
            .parse()
            .map_err(|_| AppError::InvalidInput("Invalid signature".to_string()))?;

        // Wait up to 30 seconds for confirmation
        for _ in 0..30 {
            match client.get_signature_status(&sig) {
                Ok(Some(status)) => {
                    if status.is_ok() {
                        return Ok(true);
                    } else {
                        return Ok(false);
                    }
                }
                Ok(None) => {
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
                Err(_) => {
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        }

        Err(AppError::SolanaRpcError(
            "Transaction confirmation timeout".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::signer::keypair::Keypair;

    #[test]
    fn test_build_transaction() {
        let payer = Keypair::new();
        let recent_blockhash = [0u8; 32];

        let result = TransactionSigner::build_transaction(vec![], &payer, recent_blockhash);
        assert!(result.is_ok());
    }
}
