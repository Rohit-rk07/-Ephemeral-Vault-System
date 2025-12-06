# Ephemeral Vault System

A Solana-based gasless trading session system using ephemeral wallets, session management, and automated cleanup.

## 🎯 Overview

Users connect their parent wallet → system creates a temporary ephemeral wallet → parent delegates trading authority → backend auto-deposits SOL for gas → ephemeral wallet executes trades → session expires → funds returned → vault closed.

## 📋 Features

- ✅ Ephemeral wallet generation with AES-256 encryption
- ✅ Parent wallet delegation & approval
- ✅ Auto-deposit SOL for trading fees
- ✅ Mock trade execution
- ✅ Session lifecycle management
- ✅ Automated cleanup with rewards
- ✅ Real-time WebSocket updates
- ✅ Rate limiting & security
- ✅ Comprehensive audit logging

## 🛠️ Tech Stack

- **Smart Contract**: Anchor (Rust)
- **Backend**: Axum (async web framework)
- **Database**: PostgreSQL + SQLx
- **Encryption**: AES-256 (aes-gcm)
- **Solana**: solana-sdk, solana-client
- **Testing**: Anchor tests (localnet)

## 📁 Project Structure

```
ephemeral-vault/
├── programs/ephemeral-vault/     # Anchor smart contract
├── backend/                       # Rust backend service
├── docs/                          # Architecture & API docs
├── tests/                         # Integration tests
└── README.md
```

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+
- Solana CLI
- Anchor CLI
- PostgreSQL 14+
- Node.js 18+ (for Solana localnet)

### 1. Setup Solana Localnet

```bash
solana-test-validator --reset
```

### 2. Setup Database

```bash
createdb ephemeral_vault
psql ephemeral_vault < backend/migrations/001_init_schema.sql
```

### 3. Configure Environment

```bash
cp backend/.env.example backend/.env
# Edit .env with your values
```

### 4. Build Smart Contract

```bash
cd programs/ephemeral-vault
anchor build
```

### 5. Deploy Smart Contract

```bash
anchor deploy
# Copy the program ID to .env (PROGRAM_ID)
```

### 6. Run Backend

```bash
cd backend
cargo run
```

The server will start on `http://127.0.0.1:8080`

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Smart Contract](docs/SMART_CONTRACT.md)
- [API Reference](docs/API.md)
- [Security](docs/SECURITY.md)
- [Setup Guide](docs/SETUP.md)
- [Deployment](docs/DEPLOYMENT.md)

## 🧪 Testing

### Smart Contract Tests

```bash
cd programs/ephemeral-vault
anchor test
```

### Backend Tests

```bash
cd backend
cargo test
```

### Integration Tests

```bash
cargo test --test e2e_tests
```

## 🔐 Security Considerations

- Ephemeral private keys are encrypted with AES-256 before storage
- Session tokens are JWT-based with expiry
- Rate limiting on all endpoints
- IP-based device validation
- Replay attack prevention via nonces
- Audit logging for all sensitive operations

## 📊 Performance

- Session creation: < 500ms
- Trade execution: < 1s
- Cleanup job: runs every 60s
- DB query latency: < 50ms (p95)

## 🤝 Contributing

1. Fork the repo
2. Create a feature branch
3. Commit changes
4. Push to branch
5. Open a Pull Request

## 📄 License

MIT

## 📧 Support

For issues or questions, open a GitHub issue or contact the team.

---

**Status**: In Development  
**Last Updated**: Dec 3, 2025
