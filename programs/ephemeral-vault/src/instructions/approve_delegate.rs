use anchor_lang::prelude::*;
use crate::state::{EphemeralVault, Delegation};
use crate::errors::EphemeralVaultError;
use crate::events::DelegateApproved;

#[derive(Accounts)]
pub struct ApproveDelegate<'info> {
    /// Parent wallet (must be signer)
    #[account(mut)]
    pub parent_wallet: Signer<'info>,

    /// Vault account
    #[account(
        mut,
        seeds = [
            b"vault",
            parent_wallet.key().as_ref(),
            vault.ephemeral_wallet.as_ref(),
        ],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,

    /// Delegation PDA (derived from vault + ephemeral)
    #[account(
        init,
        payer = parent_wallet,
        space = Delegation::SPACE,
        seeds = [
            b"delegation",
            vault.key().as_ref(),
            vault.ephemeral_wallet.as_ref(),
        ],
        bump
    )]
    pub delegation: Account<'info, Delegation>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ApproveDelegate>) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let clock = Clock::get()?;

    // Verify parent wallet is signer
    require_eq!(
        ctx.accounts.parent_wallet.key(),
        vault.parent_wallet,
        EphemeralVaultError::UnauthorizedParent
    );

    // Verify vault is active and not expired
    require!(vault.is_active, EphemeralVaultError::VaultNotActive);
    require!(
        clock.slot < vault.expiry_slot,
        EphemeralVaultError::VaultExpired
    );

    let delegation = &mut ctx.accounts.delegation;
    delegation.vault = vault.key();
    delegation.parent_wallet = vault.parent_wallet;
    delegation.ephemeral_wallet = vault.ephemeral_wallet;
    delegation.is_active = true;
    delegation.approved_at = clock.unix_timestamp;
    delegation.bump = ctx.bumps.delegation;

    // Emit event
    emit!(DelegateApproved {
        vault: vault.key(),
        parent_wallet: vault.parent_wallet,
        ephemeral_wallet: vault.ephemeral_wallet,
        approved_at: clock.unix_timestamp,
    });

    Ok(())
}
