use anchor_lang::prelude::*;

#[account]
pub struct EphemeralVault {
    /// Parent wallet (signer, cannot trade)
    pub parent_wallet: Pubkey,
    /// Ephemeral wallet (can trade, delegated authority)
    pub ephemeral_wallet: Pubkey,
    /// Maximum SOL allowed in vault
    pub approved_limit_lamports: u64,
    /// Current balance in vault
    pub balance_lamports: u64,
    /// Slot when vault expires
    pub expiry_slot: u64,
    /// Is vault active?
    pub is_active: bool,
    /// Total trading fees collected
    pub total_fees_collected: u64,
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl EphemeralVault {
    pub const SPACE: usize = 8 + 32 + 32 + 8 + 8 + 8 + 1 + 8 + 1;

    pub fn is_expired(&self, current_slot: u64) -> bool {
        current_slot >= self.expiry_slot
    }

    pub fn can_deposit(&self, amount: u64) -> bool {
        self.balance_lamports + amount <= self.approved_limit_lamports
    }
}

#[account]
pub struct Delegation {
    /// Session/vault this delegation is for
    pub vault: Pubkey,
    /// Parent wallet (delegator)
    pub parent_wallet: Pubkey,
    /// Ephemeral wallet (delegate)
    pub ephemeral_wallet: Pubkey,
    /// Is delegation active?
    pub is_active: bool,
    /// Timestamp of approval
    pub approved_at: i64,
    /// Bump seed
    pub bump: u8,
}

impl Delegation {
    pub const SPACE: usize = 8 + 32 + 32 + 32 + 1 + 8 + 1;
}
