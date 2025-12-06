-- Ephemeral Vault System – Initial Schema

-- Ensure required extension for gen_random_uuid
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- Users table (parent wallet owners)
CREATE TABLE IF NOT EXISTS users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  wallet_address VARCHAR(255) NOT NULL UNIQUE,
  email VARCHAR(255),
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Sessions table (ephemeral trading sessions)
CREATE TABLE IF NOT EXISTS sessions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  parent_wallet VARCHAR(255) NOT NULL,
  ephemeral_wallet VARCHAR(255) NOT NULL,
  ephemeral_private_key_encrypted TEXT NOT NULL, -- AES-256 encrypted
  vault_pda VARCHAR(255) NOT NULL UNIQUE,        -- Vault PDA on-chain
  approved_limit_lamports BIGINT NOT NULL,       -- Max SOL allowed
  session_duration_seconds INTEGER NOT NULL,     -- User-configurable
  expires_at TIMESTAMP NOT NULL,
  status VARCHAR(50) NOT NULL DEFAULT 'active',  -- active, expired, revoked, closed
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Delegations table (parent wallet approval records)
CREATE TABLE IF NOT EXISTS delegations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  parent_wallet VARCHAR(255) NOT NULL,
  ephemeral_wallet VARCHAR(255) NOT NULL,
  approved_at TIMESTAMP NOT NULL,
  revoked_at TIMESTAMP,
  status VARCHAR(50) NOT NULL DEFAULT 'approved', -- approved, revoked
  tx_signature VARCHAR(255),                       -- On-chain tx signature
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Vaults table (on-chain vault state snapshots)
CREATE TABLE IF NOT EXISTS vaults (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  vault_pda VARCHAR(255) NOT NULL UNIQUE,
  parent_wallet VARCHAR(255) NOT NULL,
  ephemeral_wallet VARCHAR(255) NOT NULL,
  balance_lamports BIGINT NOT NULL DEFAULT 0,
  approved_limit_lamports BIGINT NOT NULL,
  expires_at TIMESTAMP NOT NULL,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Vault transactions table (deposits, trades, withdrawals)
CREATE TABLE IF NOT EXISTS vault_transactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  vault_id UUID NOT NULL REFERENCES vaults(id) ON DELETE CASCADE,
  session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  tx_type VARCHAR(50) NOT NULL, -- 'deposit', 'trade', 'withdrawal', 'fee'
  amount_lamports BIGINT NOT NULL,
  token_pair VARCHAR(50),        -- e.g., 'SOL/USDC'
  tx_signature VARCHAR(255),     -- On-chain signature
  status VARCHAR(50) NOT NULL DEFAULT 'pending', -- pending, confirmed, failed
  error_message TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Cleanup events table (tracking vault cleanup)
CREATE TABLE IF NOT EXISTS cleanup_events (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id UUID NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  vault_pda VARCHAR(255) NOT NULL,
  cleanup_caller VARCHAR(255) NOT NULL,
  reward_lamports BIGINT NOT NULL DEFAULT 10000, -- 0.00001 SOL
  tx_signature VARCHAR(255),
  status VARCHAR(50) NOT NULL DEFAULT 'pending', -- pending, confirmed, failed
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Audit log table (security & compliance)
CREATE TABLE IF NOT EXISTS audit_log (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID REFERENCES users(id) ON DELETE SET NULL,
  session_id UUID REFERENCES sessions(id) ON DELETE SET NULL,
  action VARCHAR(100) NOT NULL,
  details JSONB,
  ip_address VARCHAR(45),
  user_agent TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_parent_wallet ON sessions(parent_wallet);
CREATE INDEX IF NOT EXISTS idx_sessions_status ON sessions(status);
CREATE INDEX IF NOT EXISTS idx_sessions_expires_at ON sessions(expires_at);
CREATE INDEX IF NOT EXISTS idx_delegations_session_id ON delegations(session_id);
CREATE INDEX IF NOT EXISTS idx_vaults_session_id ON vaults(session_id);
CREATE INDEX IF NOT EXISTS idx_vaults_vault_pda ON vaults(vault_pda);
CREATE INDEX IF NOT EXISTS idx_vault_transactions_vault_id ON vault_transactions(vault_id);
CREATE INDEX IF NOT EXISTS idx_vault_transactions_tx_type ON vault_transactions(tx_type);
CREATE INDEX IF NOT EXISTS idx_cleanup_events_session_id ON cleanup_events(session_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_user_id ON audit_log(user_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_created_at ON audit_log(created_at);
