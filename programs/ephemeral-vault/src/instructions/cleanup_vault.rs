use anchor_lang::prelude::*;
use crate::state::EphemeralVault;
use crate::errors::EphemeralVaultError;
use crate::events::VaultCleaned;

#[derive(Accounts)]
pub struct CleanupVault<'info> {
    /// Anyone can call cleanup (signer receives reward)
    #[account(mut)]
    pub cleanup_caller: Signer<'info>,

    /// Vault account (to be closed)
    #[account(
        mut,
        close = parent_wallet
    )]
    pub vault: Account<'info, EphemeralVault>,

    /// Parent wallet (receives returned funds)
    /// CHECK: We don't validate; just used for fund return
    #[account(mut)]
    pub parent_wallet: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<CleanupVault>) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let clock = Clock::get()?;

    // Verify vault is expired
    require!(
        clock.slot >= vault.expiry_slot,
        EphemeralVaultError::VaultExpired
    );

    // Cleanup reward (0.00001 SOL = 10,000 lamports)
    const CLEANUP_REWARD_LAMPORTS: u64 = 10_000;

    // Verify vault has enough balance for reward
    let vault_balance = vault.balance_lamports;
    require!(
        vault_balance >= CLEANUP_REWARD_LAMPORTS,
        EphemeralVaultError::InsufficientRewardBalance
    );

    // Calculate amounts
    let reward = CLEANUP_REWARD_LAMPORTS;
    let returned_to_parent = vault_balance - reward;

    // Transfer reward to cleanup caller
    **ctx.accounts.vault.to_account_info().lamports.borrow_mut() -= reward;
    **ctx.accounts.cleanup_caller.lamports.borrow_mut() += reward;

    // Transfer remaining to parent wallet
    if returned_to_parent > 0 {
        **ctx.accounts.vault.to_account_info().lamports.borrow_mut() -= returned_to_parent;
        **ctx.accounts.parent_wallet.lamports.borrow_mut() += returned_to_parent;
    }

    // Emit event
    emit!(VaultCleaned {
        vault: vault.key(),
        cleanup_caller: ctx.accounts.cleanup_caller.key(),
        reward_lamports: reward,
        returned_to_parent,
    });

    Ok(())
}
