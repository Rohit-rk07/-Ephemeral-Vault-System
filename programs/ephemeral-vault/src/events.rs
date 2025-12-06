use anchor_lang::prelude::*;

#[event]
pub struct VaultCreated {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub approved_limit_lamports: u64,
    pub expiry_slot: u64,
}

#[event]
pub struct DelegateApproved {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub approved_at: i64,
}

#[event]
pub struct DepositMade {
    pub vault: Pubkey,
    pub amount_lamports: u64,
    pub new_balance: u64,
}

#[event]
pub struct TradeExecuted {
    pub vault: Pubkey,
    pub amount_lamports: u64,
    pub trading_fee_lamports: u64,
    pub remaining_balance: u64,
}

#[event]
pub struct AccessRevoked {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub returned_lamports: u64,
}

#[event]
pub struct VaultCleaned {
    pub vault: Pubkey,
    pub cleanup_caller: Pubkey,
    pub reward_lamports: u64,
    pub returned_to_parent: u64,
}
