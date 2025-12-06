use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::EphemeralVault;
use crate::errors::EphemeralVaultError;
use crate::events::DepositMade;

#[derive(Accounts)]
pub struct AutoDepositForTrade<'info> {
    /// Parent wallet (signer, deposits SOL)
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

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<AutoDepositForTrade>,
    amount_lamports: u64,
) -> Result<()> {
    let clock = Clock::get()?;

    // ---- Validation using immutable borrow of vault ----
    {
        let vault = &ctx.accounts.vault;

        // Validate inputs
        require!(amount_lamports > 0, EphemeralVaultError::InvalidAmount);

        // Verify vault is active and not expired
        require!(vault.is_active, EphemeralVaultError::VaultNotActive);
        require!(
            clock.slot < vault.expiry_slot,
            EphemeralVaultError::VaultExpired
        );

        // Verify parent wallet is signer
        require_eq!(
            ctx.accounts.parent_wallet.key(),
            vault.parent_wallet,
            EphemeralVaultError::UnauthorizedParent
        );

        // Check if deposit would exceed approved limit
        require!(
            vault.can_deposit(amount_lamports),
            EphemeralVaultError::DepositExceedsLimit
        );
    }

    // Transfer SOL from parent to vault
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.parent_wallet.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        amount_lamports,
    )?;

    // Now take a mutable borrow to update vault state
    let vault = &mut ctx.accounts.vault;
    vault.balance_lamports += amount_lamports;

    // Emit event
    emit!(DepositMade {
        vault: vault.key(),
        amount_lamports,
        new_balance: vault.balance_lamports,
    });

    Ok(())
}
