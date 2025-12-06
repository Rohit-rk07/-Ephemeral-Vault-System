use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::Instruction;
use std::str::FromStr;
use crate::errors::AppError;

/// Delegation manager handles parent wallet approval flow
pub struct DelegationManager;

impl DelegationManager {
    /// Validate delegation parameters
    pub fn validate_delegation(
        parent_wallet: &str,
        ephemeral_wallet: &str,
        vault_pda: &str,
    ) -> Result<(), AppError> {
        // Validate parent wallet
        Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;

        // Validate ephemeral wallet
        Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        // Validate vault PDA
        Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;

        // Ensure parent and ephemeral are different
        if parent_wallet == ephemeral_wallet {
            return Err(AppError::InvalidInput(
                "Parent and ephemeral wallets must be different".to_string(),
            ));
        }

        Ok(())
    }

    /// Build approve_delegate instruction
    pub fn build_delegation_instruction(
        program_id: &str,
        vault_pda: &str,
        parent_wallet: &str,
        ephemeral_wallet: &str,
    ) -> Result<(Instruction, String), AppError> {
        Self::validate_delegation(parent_wallet, ephemeral_wallet, vault_pda)?;

        let program_id = Pubkey::from_str(program_id)
            .map_err(|_| AppError::InvalidInput("Invalid program ID".to_string()))?;

        let parent = Pubkey::from_str(parent_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid parent wallet".to_string()))?;

        let ephemeral = Pubkey::from_str(ephemeral_wallet)
            .map_err(|_| AppError::InvalidInput("Invalid ephemeral wallet".to_string()))?;

        let vault = Pubkey::from_str(vault_pda)
            .map_err(|_| AppError::InvalidInput("Invalid vault PDA".to_string()))?;

        // Derive delegation PDA
        let (delegation_pda, _bump) = Pubkey::find_program_address(
            &[b"delegation", vault.as_ref(), ephemeral.as_ref()],
            &program_id,
        );

        // TODO: Build actual instruction with proper discriminator and data
        let instruction = Instruction {
            program_id,
            accounts: vec![],
            data: vec![],
        };

        Ok((instruction, delegation_pda.to_string()))
    }

    /// Check if delegation is still valid (not expired)
    pub fn is_delegation_valid(approved_at: i64, session_expiry: i64) -> bool {
        let now = chrono::Utc::now().timestamp();
        now <= session_expiry && approved_at <= now
    }

    /// Revoke delegation (mark as inactive)
    pub async fn revoke_delegation(_delegation_pda: &str) -> Result<String, AppError> {
        // TODO: Build and submit revoke instruction
        Err(AppError::InternalServerError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_delegation() {
        let parent = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";
        let ephemeral = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";
        let vault = "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej";

        // Same parent and ephemeral should fail
        let result = DelegationManager::validate_delegation(parent, ephemeral, vault);
        assert!(result.is_err());
    }

    #[test]
    fn test_is_delegation_valid() {
        let now = chrono::Utc::now().timestamp();
        let approved_at = now - 100;
        let expiry = now + 3600;

        assert!(DelegationManager::is_delegation_valid(approved_at, expiry));

        let expiry_past = now - 100;
        assert!(!DelegationManager::is_delegation_valid(approved_at, expiry_past));
    }
}
