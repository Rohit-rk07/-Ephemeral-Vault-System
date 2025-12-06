use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;
pub mod errors;
pub mod events;

use instructions::*;

declare_id!("hx2UZuCvJAu652Yp4zTuCceZZgQ9xtmcdGrMYVDDsDd");

#[program]
pub mod ephemeral_vault {
    use super::*;

    /// Create a new ephemeral vault
    pub fn create_ephemeral_vault(
        ctx: Context<CreateEphemeralVault>,
        approved_limit_lamports: u64,
        expiry_slot: u64,
    ) -> Result<()> {
        instructions::create_vault::handler(ctx, approved_limit_lamports, expiry_slot)
    }

    /// Parent wallet approves ephemeral wallet as delegate
    pub fn approve_delegate(
        ctx: Context<ApproveDelegate>,
    ) -> Result<()> {
        instructions::approve_delegate::handler(ctx)
    }

    /// Auto-deposit SOL into vault for trading
    pub fn auto_deposit_for_trade(
        ctx: Context<AutoDepositForTrade>,
        amount_lamports: u64,
    ) -> Result<()> {
        instructions::auto_deposit::handler(ctx, amount_lamports)
    }

    /// Execute a trade (mock: just deduct from vault)
    pub fn execute_trade(
        ctx: Context<ExecuteTrade>,
        amount_lamports: u64,
        trading_fee_lamports: u64,
    ) -> Result<()> {
        instructions::execute_trade::handler(ctx, amount_lamports, trading_fee_lamports)
    }

    /// Parent wallet revokes delegate access
    pub fn revoke_access(
        ctx: Context<RevokeAccess>,
    ) -> Result<()> {
        instructions::revoke_access::handler(ctx)
    }

    /// Anyone can cleanup an expired vault
    pub fn cleanup_vault(
        ctx: Context<CleanupVault>,
    ) -> Result<()> {
        instructions::cleanup_vault::handler(ctx)
    }
}
