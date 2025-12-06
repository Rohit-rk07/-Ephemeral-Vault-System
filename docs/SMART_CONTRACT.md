# Ephemeral Vault Smart Contract

## Overview

The Anchor program implements a gasless trading session system where:
1. Parent wallet creates an ephemeral vault
2. Parent delegates authority to ephemeral wallet
3. Backend auto-deposits SOL for gas fees
4. Ephemeral wallet executes trades
5. Session expires → funds returned → vault closed

## Program Structure

```
lib.rs                          # Program entry, instruction dispatch
├── instructions/
│   ├── create_vault.rs         # Initialize vault PDA
│   ├── approve_delegate.rs     # Parent approves ephemeral wallet
│   ├── auto_deposit.rs         # Deposit SOL into vault
│   ├── execute_trade.rs        # Execute mock trade
│   ├── revoke_access.rs        # Revoke delegation & return funds
│   └── cleanup_vault.rs        # Cleanup expired vault
├── state/
│   └── vault.rs                # EphemeralVault & Delegation accounts
├── errors.rs                   # Custom error codes
└── events.rs                   # Event definitions
```

## Account Structure

### EphemeralVault (PDA)

```rust
pub struct EphemeralVault {
    pub parent_wallet: Pubkey,              // 32 bytes
    pub ephemeral_wallet: Pubkey,           // 32 bytes
    pub approved_limit_lamports: u64,       // 8 bytes
    pub balance_lamports: u64,              // 8 bytes
    pub expiry_slot: u64,                   // 8 bytes
    pub is_active: bool,                    // 1 byte
    pub total_fees_collected: u64,          // 8 bytes
    pub bump: u8,                           // 1 byte
}
```

**PDA Derivation:**
```
seeds: [b"vault", parent_wallet, ephemeral_wallet]
```

### Delegation (PDA)

```rust
pub struct Delegation {
    pub vault: Pubkey,                      // 32 bytes
    pub parent_wallet: Pubkey,              // 32 bytes
    pub ephemeral_wallet: Pubkey,           // 32 bytes
    pub is_active: bool,                    // 1 byte
    pub approved_at: i64,                   // 8 bytes
    pub bump: u8,                           // 1 byte
}
```

**PDA Derivation:**
```
seeds: [b"delegation", vault, ephemeral_wallet]
```

## Instructions

### 1. create_ephemeral_vault

**Purpose:** Initialize a new vault for a trading session

**Signers:**
- `parent_wallet` (payer)

**Accounts:**
- `parent_wallet` – Parent wallet (signer)
- `ephemeral_wallet` – Ephemeral wallet (unchecked)
- `vault` – Vault PDA (init)
- `system_program` – System program

**Parameters:**
- `approved_limit_lamports: u64` – Max SOL allowed in vault
- `expiry_slot: u64` – Slot when vault expires

**Validations:**
- ✅ expiry_slot > current_slot
- ✅ approved_limit_lamports > 0

**Events:**
- `VaultCreated` – Emitted with vault details

**Example:**
```bash
anchor client call create_ephemeral_vault \
  --approved-limit-lamports 5000000 \
  --expiry-slot 300000000
```

---

### 2. approve_delegate

**Purpose:** Parent wallet approves ephemeral wallet as delegate

**Signers:**
- `parent_wallet` (signer)

**Accounts:**
- `parent_wallet` – Parent wallet (signer)
- `vault` – Vault PDA
- `delegation` – Delegation PDA (init)
- `system_program` – System program

**Validations:**
- ✅ parent_wallet is signer
- ✅ parent_wallet matches vault.parent_wallet
- ✅ vault is active
- ✅ vault not expired

**Events:**
- `DelegateApproved` – Emitted with delegation details

**Example:**
```bash
anchor client call approve_delegate
```

---

### 3. auto_deposit_for_trade

**Purpose:** Parent deposits SOL into vault for trading

**Signers:**
- `parent_wallet` (signer, payer)

**Accounts:**
- `parent_wallet` – Parent wallet (signer)
- `vault` – Vault PDA (mut)
- `system_program` – System program

**Parameters:**
- `amount_lamports: u64` – Amount to deposit

**Validations:**
- ✅ amount_lamports > 0
- ✅ vault is active
- ✅ vault not expired
- ✅ parent_wallet is signer
- ✅ balance + amount ≤ approved_limit

**Events:**
- `DepositMade` – Emitted with new balance

**Example:**
```bash
anchor client call auto_deposit_for_trade \
  --amount-lamports 1000000
```

---

### 4. execute_trade

**Purpose:** Ephemeral wallet executes a trade (mock)

**Signers:**
- `ephemeral_wallet` (signer)

**Accounts:**
- `ephemeral_wallet` – Ephemeral wallet (signer)
- `vault` – Vault PDA (mut)
- `delegation` – Delegation PDA

**Parameters:**
- `amount_lamports: u64` – Trade amount
- `trading_fee_lamports: u64` – Fee to collect

**Validations:**
- ✅ amount_lamports > 0
- ✅ trading_fee_lamports > 0
- ✅ vault is active
- ✅ vault not expired
- ✅ delegation is active
- ✅ ephemeral_wallet is signer
- ✅ balance ≥ amount + fee

**Events:**
- `TradeExecuted` – Emitted with trade details

**Example:**
```bash
anchor client call execute_trade \
  --amount-lamports 500000 \
  --trading-fee-lamports 5000
```

---

### 5. revoke_access

**Purpose:** Parent revokes ephemeral wallet access and returns funds

**Signers:**
- `parent_wallet` (signer)

**Accounts:**
- `parent_wallet` – Parent wallet (signer)
- `vault` – Vault PDA (mut)
- `delegation` – Delegation PDA (mut, close)
- `system_program` – System program

**Validations:**
- ✅ parent_wallet is signer
- ✅ parent_wallet matches vault.parent_wallet
- ✅ vault is active
- ✅ delegation is active

**Effects:**
- ✅ Mark delegation as inactive
- ✅ Mark vault as inactive
- ✅ Return remaining balance to parent
- ✅ Close delegation account

**Events:**
- `AccessRevoked` – Emitted with returned amount

**Example:**
```bash
anchor client call revoke_access
```

---

### 6. cleanup_vault

**Purpose:** Anyone can cleanup an expired vault and receive reward

**Signers:**
- `cleanup_caller` (signer, payer for close)

**Accounts:**
- `cleanup_caller` – Cleanup caller (signer, receives reward)
- `vault` – Vault PDA (mut, close)
- `parent_wallet` – Parent wallet (receives returned funds)
- `system_program` – System program

**Validations:**
- ✅ current_slot ≥ vault.expiry_slot
- ✅ vault balance ≥ cleanup reward (10,000 lamports)

**Effects:**
- ✅ Pay cleanup reward to caller
- ✅ Return remaining balance to parent
- ✅ Close vault account

**Events:**
- `VaultCleaned` – Emitted with reward and returned amounts

**Example:**
```bash
anchor client call cleanup_vault
```

---

## Error Codes

| Code | Message | Cause |
|------|---------|-------|
| 6000 | Vault has expired | Trying to use expired vault |
| 6001 | Insufficient vault balance | Not enough SOL for trade |
| 6002 | Deposit exceeds approved limit | Deposit too large |
| 6003 | Unauthorized: only parent wallet can approve | Non-parent tried to approve |
| 6004 | Unauthorized: only ephemeral wallet can trade | Non-ephemeral tried to trade |
| 6005 | Delegation not found or inactive | Delegation missing/revoked |
| 6006 | Vault not active | Vault is closed |
| 6007 | Invalid expiry slot | Expiry in past |
| 6008 | Cleanup reward exceeds remaining balance | Not enough for reward |
| 6009 | Invalid amount | Amount is 0 or negative |
| 6010 | Vault already closed | Vault is closed |

---

## Events

### VaultCreated
```rust
pub struct VaultCreated {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub approved_limit_lamports: u64,
    pub expiry_slot: u64,
}
```

### DelegateApproved
```rust
pub struct DelegateApproved {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub ephemeral_wallet: Pubkey,
    pub approved_at: i64,
}
```

### DepositMade
```rust
pub struct DepositMade {
    pub vault: Pubkey,
    pub amount_lamports: u64,
    pub new_balance: u64,
}
```

### TradeExecuted
```rust
pub struct TradeExecuted {
    pub vault: Pubkey,
    pub amount_lamports: u64,
    pub trading_fee_lamports: u64,
    pub remaining_balance: u64,
}
```

### AccessRevoked
```rust
pub struct AccessRevoked {
    pub vault: Pubkey,
    pub parent_wallet: Pubkey,
    pub returned_lamports: u64,
}
```

### VaultCleaned
```rust
pub struct VaultCleaned {
    pub vault: Pubkey,
    pub cleanup_caller: Pubkey,
    pub reward_lamports: u64,
    pub returned_to_parent: u64,
}
```

---

## Security Considerations

1. **PDA Derivation** – Vaults are PDAs, preventing unauthorized account creation
2. **Signer Verification** – All sensitive operations require correct signer
3. **Expiry Checks** – Vault operations blocked after expiry
4. **Balance Validation** – Prevents overdrafts
5. **Delegation Tracking** – Explicit delegation account prevents unauthorized trades
6. **Cleanup Incentive** – Reward motivates timely cleanup

---

## Testing

Run tests with:
```bash
anchor test
```

Tests cover:
- ✅ PDA derivation
- ✅ Vault creation
- ✅ Delegation approval
- ✅ Deposits & balance updates
- ✅ Trade execution
- ✅ Revocation & fund return
- ✅ Cleanup & rewards
- ✅ Error cases

---

## Deployment

### Localnet
```bash
solana-test-validator --reset
anchor build
anchor deploy
```

### Devnet
```bash
solana config set --url devnet
anchor build
anchor deploy
```

---

## Gas Estimation

| Operation | Approx. Cost |
|-----------|-------------|
| Create vault | ~5,000 lamports |
| Approve delegate | ~5,000 lamports |
| Auto-deposit | ~5,000 lamports |
| Execute trade | ~5,000 lamports |
| Revoke access | ~5,000 lamports |
| Cleanup vault | ~5,000 lamports |

---

## Future Enhancements

- [ ] Multi-token support (USDC, USDT, etc.)
- [ ] Real DEX integration (Jupiter, Orca)
- [ ] Advanced fee structures
- [ ] Session pause/resume
- [ ] Multi-sig parent wallets
- [ ] Tiered approval limits
