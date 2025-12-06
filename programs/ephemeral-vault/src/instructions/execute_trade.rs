use anchor_lang::prelude::*;
use crate::state::{EphemeralVault, Delegation};
use crate::errors::EphemeralVaultError;
use crate::events::TradeExecuted;

#[derive(Accounts)]
pub struct ExecuteTrade<'info> {
    /// Ephemeral wallet (signer, executes trade)
    pub ephemeral_wallet: Signer<'info>,

    /// Vault account
    #[account(
        mut,
        seeds = [
            b"vault",
            vault.parent_wallet.as_ref(),
            ephemeral_wallet.key().as_ref(),
        ],
        bump = vault.bump
    )]
    pub vault: Account<'info, EphemeralVault>,

    /// Delegation account (proves ephemeral has authority)
    #[account(
        seeds = [
            b"delegation",
            vault.key().as_ref(),
            ephemeral_wallet.key().as_ref(),
        ],
        bump = delegation.bump
    )]
    pub delegation: Account<'info, Delegation>,
}

pub fn handler(
    ctx: Context<ExecuteTrade>,
    amount_lamports: u64,
    trading_fee_lamports: u64,
) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let delegation = &ctx.accounts.delegation;
    let clock = Clock::get()?;

    // Validate inputs
    require!(amount_lamports > 0, EphemeralVaultError::InvalidAmount);
    require!(
        trading_fee_lamports > 0,
        EphemeralVaultError::InvalidAmount
    );

    // Verify vault is active and not expired
    require!(vault.is_active, EphemeralVaultError::VaultNotActive);
    require!(
        clock.slot < vault.expiry_slot,
        EphemeralVaultError::VaultExpired
    );

    // Verify delegation is active
    require!(
        delegation.is_active,
        EphemeralVaultError::DelegationInactive
    );

    // Verify ephemeral wallet is signer
    require_eq!(
        ctx.accounts.ephemeral_wallet.key(),
        vault.ephemeral_wallet,
        EphemeralVaultError::UnauthorizedEphemeral
    );

    // Calculate total deduction (trade amount + fee)
    let total_deduction = amount_lamports
        .checked_add(trading_fee_lamports)
        .ok_or(EphemeralVaultError::InvalidAmount)?;

    // Verify sufficient balance
    require!(
        vault.balance_lamports >= total_deduction,
        EphemeralVaultError::InsufficientBalance
    );

    // Deduct from vault (mock trade: just reduce balance)
    vault.balance_lamports -= total_deduction;
    vault.total_fees_collected += trading_fee_lamports;

    // Emit event
    emit!(TradeExecuted {
        vault: vault.key(),
        amount_lamports,
        trading_fee_lamports,
        remaining_balance: vault.balance_lamports,
    });

    Ok(())
}
