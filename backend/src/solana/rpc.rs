use solana_client::rpc_client::RpcClient;
use crate::errors::AppError;

/// Solana RPC client wrapper
pub struct SolanaRpc {
    client: RpcClient,
}

impl SolanaRpc {
    pub fn new(rpc_url: &str) -> Result<Self, AppError> {
        let client = RpcClient::new(rpc_url.to_string());
        Ok(SolanaRpc { client })
    }

    /// TODO: Get account info
    pub async fn get_account_info(_account: &str) -> Result<serde_json::Value, AppError> {
        Err(AppError::SolanaRpcError("Not yet implemented".to_string()))
    }

    /// TODO: Send transaction
    pub async fn send_transaction(_tx: &[u8]) -> Result<String, AppError> {
        Err(AppError::SolanaRpcError("Not yet implemented".to_string()))
    }
}
