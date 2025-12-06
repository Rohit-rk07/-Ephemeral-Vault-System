# Ephemeral Vault System – Project Structure

```
ephemeral-vault/
├── programs/
│   └── ephemeral-vault/
│       ├── src/
│       │   ├── lib.rs                 # Program entry
│       │   ├── instructions/
│       │   │   ├── mod.rs
│       │   │   ├── create_vault.rs
│       │   │   ├── approve_delegate.rs
│       │   │   ├── auto_deposit.rs
│       │   │   ├── execute_trade.rs
│       │   │   ├── revoke_access.rs
│       │   │   └── cleanup_vault.rs
│       │   ├── state/
│       │   │   ├── mod.rs
│       │   │   ├── vault.rs
│       │   │   └── delegation.rs
│       │   ├── errors.rs
│       │   └── events.rs
│       ├── tests/
│       │   ├── integration_tests.rs
│       │   └── unit_tests.rs
│       ├── Cargo.toml
│       └── Anchor.toml
├── backend/
│   ├── src/
│   │   ├── main.rs                   # Axum server entry
│   │   ├── config.rs                 # Config + env
│   │   ├── db/
│   │   │   ├── mod.rs
│   │   │   ├── models.rs
│   │   │   └── schema.rs
│   │   ├── handlers/
│   │   │   ├── mod.rs
│   │   │   ├── session.rs            # POST /session/create, etc.
│   │   │   ├── delegation.rs         # POST /session/approve
│   │   │   ├── deposit.rs            # POST /session/deposit
│   │   │   ├── trade.rs              # POST /trade/execute
│   │   │   └── status.rs             # GET /session/status
│   │   ├── services/
│   │   │   ├── mod.rs
│   │   │   ├── session_manager.rs    # Keypair generation, encryption
│   │   │   ├── vault_manager.rs      # On-chain vault creation
│   │   │   ├── delegation_manager.rs # Delegation flow
│   │   │   ├── deposit_engine.rs     # Auto-deposit logic
│   │   │   ├── trade_executor.rs     # Trade execution
│   │   │   ├── cleanup_monitor.rs    # Background cleanup job
│   │   │   └── transaction_signer.rs # Solana tx signing
│   │   ├── crypto/
│   │   │   ├── mod.rs
│   │   │   └── encryption.rs         # AES-256 keypair encryption
│   │   ├── solana/
│   │   │   ├── mod.rs
│   │   │   ├── rpc.rs                # RPC client wrapper
│   │   │   └── program.rs            # Program ID + IDL
│   │   ├── ws/
│   │   │   ├── mod.rs
│   │   │   └── handlers.rs           # WebSocket handlers
│   │   ├── middleware/
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs               # JWT validation
│   │   │   ├── rate_limit.rs         # Rate limiting
│   │   │   └── logging.rs            # Request logging
│   │   ├── errors.rs                 # Error types
│   │   └── utils.rs                  # Helpers
│   ├── migrations/
│   │   ├── 001_init_schema.sql
│   │   ├── 002_add_indexes.sql
│   │   └── 003_add_audit_log.sql
│   ├── Cargo.toml
│   ├── .env.example
│   └── Dockerfile
├── docs/
│   ├── ARCHITECTURE.md
│   ├── SMART_CONTRACT.md
│   ├── API.md
│   ├── SECURITY.md
│   ├── SETUP.md
│   ├── DEPLOYMENT.md
│   └── diagrams/
│       ├── session_lifecycle.md
│       ├── architecture.md
│       └── sequence_diagrams.md
├── tests/
│   ├── e2e_tests.rs
│   └── fixtures.rs
├── Cargo.toml                        # Workspace root
├── Anchor.toml
├── README.md
└── .gitignore
```

## Key Directories Explained

| Dir | Purpose |
|-----|---------|
| `programs/ephemeral-vault` | Anchor smart contract (Solana on-chain) |
| `backend/src/handlers` | HTTP REST API endpoints |
| `backend/src/services` | Business logic (session, vault, trade, cleanup) |
| `backend/src/crypto` | AES-256 encryption for keypairs |
| `backend/src/solana` | Solana RPC + program interaction |
| `backend/src/ws` | WebSocket for real-time updates |
| `backend/migrations` | PostgreSQL schema migrations |
| `docs` | Architecture, API, security docs |

## Tech Stack

- **Smart Contract**: Anchor (Rust)
- **Backend**: Axum (async web framework)
- **Database**: PostgreSQL + SQLx
- **Encryption**: AES-256 (aes-gcm crate)
- **Solana**: solana-sdk, solana-client
- **Testing**: Anchor tests (localnet), Tokio for async tests
- **WebSocket**: Tokio-tungstenite or Axum's built-in ws
- **Logging**: tracing + tracing-subscriber
- **Deployment**: Docker + Render/Railway (optional)
