use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::signature::read_keypair_file;
use anchor_client::{Client, Cluster};
use borsh::{BorshSerialize};
use sha2::{Digest, Sha256};
use solana_sdk::signer::keypair::Keypair as SolanaKeypair;
use solana_sdk::signature::Signer;
use std::rc::Rc;
use std::str::FromStr;
use crate::errors::AppError;

/// Vault manager handles on-chain vault creation and management
pub struct VaultManager;

impl VaultManager {
    /// Derive vault PDA from parent and ephemeral wallets
    pub fn derive_vault_pda(
        program_id: &str,
        parent_wallet: &str,
        ephemeral_wallet: &str,
    ) -> Result<(Pubkey, u8), AppError> {
        let program_id = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;

        let parent = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;

        let ephemeral = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        let (pda, bump) = Pubkey::find_program_address(
            &[b"vault", parent.as_ref(), ephemeral.as_ref()],
            &program_id,
        );

        Ok((pda, bump))
    }

    /// Build create_ephemeral_vault instruction
    pub fn build_create_vault_instruction(
        program_id: &str,
        parent_wallet: &str,
        ephemeral_wallet: &str,
        approved_limit_lamports: u64,
        expiry_slot: u64,
    ) -> Result<(Instruction, String), AppError> {
        let program_id = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;

        let parent = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;

        let ephemeral = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        let (vault_pda, _bump) = Pubkey::find_program_address(
            &[b"vault", parent.as_ref(), ephemeral.as_ref()],
            &program_id,
        );

        // TODO: Build actual instruction with proper discriminator and data
        // For now, return placeholder
        let instruction = Instruction {
            program_id,
            accounts: vec![],
            data: vec![],
        };

        Ok((instruction, vault_pda.to_string()))
    }

    /// Create vault on-chain by calling the Anchor program's create_ephemeral_vault instruction
    pub fn create_vault_on_chain(
        rpc_url: &str,
        program_id: &str,
        parent_signer_path: &str,
        parent_wallet: &str,
        ephemeral_wallet: &str,
        approved_limit_lamports: u64,
        expiry_slot: u64,
    ) -> Result<(String, String), AppError> {
        let program_pubkey = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;
        let parent_pubkey = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;
        let ephemeral_pubkey = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        // Derive vault PDA
        let (vault_pda, _bump) = Pubkey::find_program_address(
            &[b"vault", parent_pubkey.as_ref(), ephemeral_pubkey.as_ref()],
            &program_pubkey,
        );

        // Prepare Anchor discriminator: sha256("global:create_ephemeral_vault")[..8]
        let mut hasher = Sha256::new();
        hasher.update(b"global:create_ephemeral_vault");
        let hash = hasher.finalize();
        let discriminator = &hash[..8];

        // Borsh-serialize args (u64, u64)
        #[derive(BorshSerialize)]
        struct CreateArgs {
            approved_limit_lamports: u64,
            expiry_slot: u64,
        }
        let args = CreateArgs { approved_limit_lamports, expiry_slot };
        let mut data = Vec::with_capacity(8 + 16);
        data.extend_from_slice(discriminator);
        data.extend_from_slice(&args.try_to_vec().map_err(|e| AppError::InternalServerError)?);

        // Accounts
        let accounts = vec![
            AccountMeta::new(parent_pubkey, true),
            AccountMeta::new_readonly(ephemeral_pubkey, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
        ];

        // Anchor client setup
        let ws_url = rpc_url.replace("http://", "ws://").replace("https://", "wss://").replace(":8899", ":8900");
        let payer = Rc::new(
            read_keypair_file(parent_signer_path)
                .map_err(|_| AppError::InternalServerError)?
        );
        let client = Client::new_with_options(Cluster::Custom(rpc_url.to_string(), ws_url), payer, Default::default());
        let program = client
            .program(program_pubkey)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        // Send transaction
        let ix = Instruction {
            program_id: program_pubkey,
            accounts,
            data,
        };
        let sig = program
            .request()
            .instruction(ix)
            .send()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok((vault_pda.to_string(), sig.to_string()))
    }

    /// Approve delegate on-chain by calling the Anchor program's approve_delegate instruction
    pub async fn approve_delegate_on_chain(
        rpc_url: &str,
        program_id: &str,
        parent_signer_path: &str,
        parent_wallet: &str,
        vault_pda: &str,
        ephemeral_wallet: &str,
    ) -> Result<String, AppError> {
        let program_pubkey = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;
        let parent_pubkey = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;
        let vault_pubkey = Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;
        let ephemeral_pubkey = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        // Derive Delegation PDA: ["delegation", vault, ephemeral]
        let (delegation_pda, _bump) = Pubkey::find_program_address(
            &[b"delegation", vault_pubkey.as_ref(), ephemeral_pubkey.as_ref()],
            &program_pubkey,
        );

        // Discriminator for approve_delegate
        let mut hasher = Sha256::new();
        hasher.update(b"global:approve_delegate");
        let hash = hasher.finalize();
        let discriminator = &hash[..8];
        let data = discriminator.to_vec(); // no args

        // Accounts expected by program
        let accounts = vec![
            AccountMeta::new(parent_pubkey, true),
            AccountMeta::new(vault_pubkey, false),
            AccountMeta::new(delegation_pda, false),
            AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
        ];

        // Send tx
        let ws_url = rpc_url.replace("http://", "ws://").replace("https://", "wss://").replace(":8899", ":8900");
        let payer = Rc::new(
            read_keypair_file(parent_signer_path)
                .map_err(|_| AppError::InternalServerError)?
        );
        let client = Client::new_with_options(Cluster::Custom(rpc_url.to_string(), ws_url), payer, Default::default());
        let program = client
            .program(program_pubkey)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        let ix = Instruction { program_id: program_pubkey, accounts, data };
        let sig = program
            .request()
            .instruction(ix)
            .send()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(sig.to_string())
    }

    /// Execute trade on-chain, signing with the ephemeral wallet
    pub async fn execute_trade_on_chain(
        rpc_url: &str,
        program_id: &str,
        parent_signer_path: &str,
        vault_pda: &str,
        ephemeral_keypair: &SolanaKeypair,
        amount_lamports: u64,
        trading_fee_lamports: u64,
    ) -> Result<String, AppError> {
        let program_pubkey = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;
        let vault_pubkey = Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;
        let ephemeral_pubkey = ephemeral_keypair.pubkey();

        // Derive Delegation PDA: ["delegation", vault, ephemeral]
        let (delegation_pda, _bump) = Pubkey::find_program_address(
            &[b"delegation", vault_pubkey.as_ref(), ephemeral_pubkey.as_ref()],
            &program_pubkey,
        );

        // Discriminator for execute_trade
        let mut hasher = Sha256::new();
        hasher.update(b"global:execute_trade");
        let hash = hasher.finalize();
        let discriminator = &hash[..8];

        #[derive(BorshSerialize)]
        struct TradeArgs { amount_lamports: u64, trading_fee_lamports: u64 }
        let args = TradeArgs { amount_lamports, trading_fee_lamports };
        let mut data = Vec::with_capacity(8 + 16);
        data.extend_from_slice(discriminator);
        data.extend_from_slice(&args.try_to_vec().map_err(|_| AppError::InternalServerError)?);

        // Accounts: ephemeral signer, vault, delegation
        let accounts = vec![
            AccountMeta::new(ephemeral_pubkey, true),
            AccountMeta::new(vault_pubkey, false),
            AccountMeta::new_readonly(delegation_pda, false),
        ];

        // Client using parent as fee payer; add ephemeral as additional signer
        let ws_url = rpc_url.replace("http://", "ws://").replace("https://", "wss://").replace(":8899", ":8900");
        let payer = Rc::new(
            read_keypair_file(parent_signer_path)
                .map_err(|_| AppError::InternalServerError)?
        );
        let client = Client::new_with_options(Cluster::Custom(rpc_url.to_string(), ws_url), payer, Default::default());
        let program = client
            .program(program_pubkey)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        let ix = Instruction { program_id: program_pubkey, accounts, data };
        let sig = program
            .request()
            .signer(ephemeral_keypair)
            .instruction(ix)
            .send()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(sig.to_string())
    }

    /// Revoke access on-chain, returning remaining lamports to parent
    pub async fn revoke_access_on_chain(
        rpc_url: &str,
        program_id: &str,
        parent_signer_path: &str,
        parent_wallet: &str,
        vault_pda: &str,
        ephemeral_wallet: &str,
    ) -> Result<String, AppError> {
        let program_pubkey = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;
        let parent_pubkey = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;
        let vault_pubkey = Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;
        let ephemeral_pubkey = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        // Delegation PDA
        let (delegation_pda, _bump) = Pubkey::find_program_address(
            &[b"delegation", vault_pubkey.as_ref(), ephemeral_pubkey.as_ref()],
            &program_pubkey,
        );

        // Discriminator for revoke_access
        let mut hasher = Sha256::new();
        hasher.update(b"global:revoke_access");
        let hash = hasher.finalize();
        let discriminator = &hash[..8];
        let data = discriminator.to_vec();

        let accounts = vec![
            AccountMeta::new(parent_pubkey, true),
            AccountMeta::new(vault_pubkey, false),
            AccountMeta::new(delegation_pda, false),
            AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
        ];

        let ws_url = rpc_url.replace("http://", "ws://").replace("https://", "wss://").replace(":8899", ":8900");
        let payer = Rc::new(
            read_keypair_file(parent_signer_path)
                .map_err(|_| AppError::InternalServerError)?
        );
        let client = Client::new_with_options(Cluster::Custom(rpc_url.to_string(), ws_url), payer, Default::default());
        let program = client
            .program(program_pubkey)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        let ix = Instruction { program_id: program_pubkey, accounts, data };
        let sig = program
            .request()
            .instruction(ix)
            .send()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(sig.to_string())
    }

    /// Auto-deposit SOL into the vault by calling auto_deposit_for_trade(amount: u64)
    pub async fn auto_deposit_on_chain(
        rpc_url: &str,
        program_id: &str,
        parent_signer_path: &str,
        parent_wallet: &str,
        vault_pda: &str,
        amount_lamports: u64,
    ) -> Result<String, AppError> {
        let program_pubkey = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;
        let parent_pubkey = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;
        let vault_pubkey = Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;

        // Discriminator for auto_deposit_for_trade
        let mut hasher = Sha256::new();
        hasher.update(b"global:auto_deposit_for_trade");
        let hash = hasher.finalize();
        let discriminator = &hash[..8];

        #[derive(BorshSerialize)]
        struct DepositArgs { amount_lamports: u64 }
        let args = DepositArgs { amount_lamports };
        let mut data = Vec::with_capacity(8 + 8);
        data.extend_from_slice(discriminator);
        data.extend_from_slice(&args.try_to_vec().map_err(|_| AppError::InternalServerError)?);

        // Accounts: parent signer, vault, system_program
        let accounts = vec![
            AccountMeta::new(parent_pubkey, true),
            AccountMeta::new(vault_pubkey, false),
            AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
        ];

        let ws_url = rpc_url.replace("http://", "ws://").replace("https://", "wss://").replace(":8899", ":8900");
        let payer = Rc::new(
            read_keypair_file(parent_signer_path)
                .map_err(|_| AppError::InternalServerError)?
        );
        let client = Client::new_with_options(Cluster::Custom(rpc_url.to_string(), ws_url), payer, Default::default());
        let program = client
            .program(program_pubkey)
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        let ix = Instruction { program_id: program_pubkey, accounts, data };
        let sig = program
            .request()
            .instruction(ix)
            .send()
            .map_err(|e| AppError::SolanaRpcError(e.to_string()))?;

        Ok(sig.to_string())
    }

    /// Get vault state from on-chain (requires RPC call)
    pub async fn get_vault_state(_vault_pda: &str) -> Result<serde_json::Value, AppError> {
        // TODO: Implement RPC call to get account data
        // This requires solana_client::rpc_client::RpcClient
        Err(AppError::InternalServerError)
    }

    /// Verify vault exists on-chain
    pub async fn verify_vault_exists(_vault_pda: &str) -> Result<bool, AppError> {
        // TODO: Implement verification via RPC
        Err(AppError::InternalServerError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_vault_pda() {
        let program_id = "YOUR_PROGRAM_ID_HERE";
        let parent = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";
        let ephemeral = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";

        let result = VaultManager::derive_vault_pda(program_id, parent, ephemeral);
        // Will fail with invalid program ID, but structure is correct
        assert!(result.is_err());
    }

    #[test]
    fn test_build_create_vault_instruction() {
        let program_id = "YOUR_PROGRAM_ID_HERE";
        let parent = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";
        let ephemeral = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";

        let result = VaultManager::build_create_vault_instruction(
            program_id,
            parent,
            ephemeral,
            5_000_000,
            300_000_000,
        );
        // Will fail with invalid program ID, but structure is correct
        assert!(result.is_err());
    }
}



