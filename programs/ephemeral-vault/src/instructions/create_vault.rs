use anchor_lang::prelude::*;
use crate::state::EphemeralVault;
use crate::errors::EphemeralVaultError;
use crate::events::VaultCreated;

#[derive(Accounts)]
#[instruction(approved_limit_lamports: u64, expiry_slot: u64)]
pub struct CreateEphemeralVault<'info> {
    /// Parent wallet (signer, cannot trade)
    #[account(mut)]
    pub parent_wallet: Signer<'info>,

    /// Ephemeral wallet (will be delegated to trade)
    /// CHECK: We don't validate this; it's just stored for reference
    pub ephemeral_wallet: UncheckedAccount<'info>,

    /// Vault PDA (derived from parent + ephemeral + nonce)
    #[account(
        init,
        payer = parent_wallet,
        space = EphemeralVault::SPACE,
        seeds = [
            b"vault",
            parent_wallet.key().as_ref(),
            ephemeral_wallet.key().as_ref(),
        ],
        bump
    )]
    pub vault: Account<'info, EphemeralVault>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateEphemeralVault>,
    approved_limit_lamports: u64,
    expiry_slot: u64,
) -> Result<()> {
    let clock = Clock::get()?;
    let current_slot = clock.slot;

    // Validate inputs
    require!(
        expiry_slot > current_slot,
        EphemeralVaultError::InvalidExpirySlot
    );
    require!(
        approved_limit_lamports > 0,
        EphemeralVaultError::InvalidAmount
    );

    let vault = &mut ctx.accounts.vault;
    vault.parent_wallet = ctx.accounts.parent_wallet.key();
    vault.ephemeral_wallet = ctx.accounts.ephemeral_wallet.key();
    vault.approved_limit_lamports = approved_limit_lamports;
    vault.balance_lamports = 0;
    vault.expiry_slot = expiry_slot;
    vault.is_active = true;
    vault.total_fees_collected = 0;
    vault.bump = ctx.bumps.vault;

    // Emit event
    emit!(VaultCreated {
        vault: vault.key(),
        parent_wallet: vault.parent_wallet,
        ephemeral_wallet: vault.ephemeral_wallet,
        approved_limit_lamports,
        expiry_slot,
    });

    Ok(())
}
