use anchor_lang::prelude::*;

#[error_code]
pub enum EphemeralVaultError {
    #[msg("Vault has expired")]
    VaultExpired,

    #[msg("Insufficient vault balance")]
    InsufficientBalance,

    #[msg("Deposit exceeds approved limit")]
    DepositExceedsLimit,

    #[msg("Unauthorized: only parent wallet can approve")]
    UnauthorizedParent,

    #[msg("Unauthorized: only ephemeral wallet can trade")]
    UnauthorizedEphemeral,

    #[msg("Delegation not found or inactive")]
    DelegationInactive,

    #[msg("Vault not active")]
    VaultNotActive,

    #[msg("Invalid expiry slot")]
    InvalidExpirySlot,

    #[msg("Cleanup reward exceeds remaining balance")]
    InsufficientRewardBalance,

    #[msg("Invalid amount")]
    InvalidAmount,

    #[msg("Vault already closed")]
    VaultAlreadyClosed,
}
