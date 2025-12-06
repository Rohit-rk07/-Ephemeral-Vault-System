use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{EphemeralVault, Delegation};
use crate::errors::EphemeralVaultError;
use crate::events::AccessRevoked;

#[derive(Accounts)]
pub struct RevokeAccess<'info> {
    /// Parent wallet (signer, revokes access)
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

    /// Delegation account (to be closed)
    #[account(
        mut,
        seeds = [
            b"delegation",
            vault.key().as_ref(),
            vault.ephemeral_wallet.as_ref(),
        ],
        bump = delegation.bump,
        close = parent_wallet
    )]
    pub delegation: Account<'info, Delegation>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RevokeAccess>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let delegation = &mut ctx.accounts.delegation;

    // Verify parent wallet is signer
    require_eq!(
        ctx.accounts.parent_wallet.key(),
        vault.parent_wallet,
        EphemeralVaultError::UnauthorizedParent
    );

    // Verify vault is active
    require!(vault.is_active, EphemeralVaultError::VaultNotActive);

    // Verify delegation is active
    require!(
        delegation.is_active,
        EphemeralVaultError::DelegationInactive
    );

    // Mark delegation as inactive
    delegation.is_active = false;

    // Return remaining balance to parent wallet
    let remaining_balance = vault.balance_lamports;

    if remaining_balance > 0 {
        // Transfer SOL back to parent
        **vault.to_account_info().lamports.borrow_mut() -= remaining_balance;
        **ctx.accounts.parent_wallet.lamports.borrow_mut() += remaining_balance;
    }

    // Mark vault as inactive
    vault.is_active = false;
    vault.balance_lamports = 0;

    // Emit event
    emit!(AccessRevoked {
        vault: vault.key(),
        parent_wallet: vault.parent_wallet,
        returned_lamports: remaining_balance,
    });

    Ok(())
}
