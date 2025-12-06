# Video Demonstration Guide

**Document Version:** 1.0  
**Date:** December 2025  
**Project:** Ephemeral Vault System  
**Duration:** 5-8 minutes recommended  

---

## Overview

This guide helps you create a compelling video demonstration of the Ephemeral Vault System for GoQuant.

---

## What to Demonstrate

### Section 1: Project Overview (0:00 - 0:45)

**Talking Points:**
- "This is the Ephemeral Vault System – a Solana-based protocol for gasless trading sessions."
- "The problem: Users need SOL for gas fees but don't want to keep large balances in their wallet."
- "The solution: We create temporary ephemeral wallets, delegate authority, auto-deposit SOL, and auto-cleanup when done."
- "It demonstrates full-stack blockchain engineering across smart contracts, backend services, and database layers."

**What to Show:**
- Project repository structure (expand folders in VSCode)
  - `/programs/ephemeral-vault/` – Smart contract
  - `/backend/` – API server
  - `/docs/` – Architecture documentation

---

### Section 2: System Architecture (0:45 - 1:30)

**Talking Points:**
- "The system has three main layers:"
  1. **Smart Contract** – Manages on-chain vaults and delegations
  2. **Backend Service** – Rust/Axum API with encryption, transaction signing, and automation
  3. **Database** – PostgreSQL audit trail tracking all operations

**What to Show:**
- Open `TECHNICAL_DOCUMENTATION.md` and show the architecture diagram
- Explain the flow: User → Creates Session → Gets ephemeral wallet → Approves → Deposits SOL → Trades → Auto-cleanup

---

### Section 3: Smart Contract Demo (1:30 - 2:30)

**Talking Points:**
- "The smart contract has 6 instructions managing the vault lifecycle:"
  1. Create vault PDA
  2. Approve delegation
  3. Auto-deposit SOL
  4. Execute trade
  5. Revoke access
  6. Cleanup expired vault

**What to Show:**
1. Open `programs/ephemeral-vault/src/lib.rs` – Show instruction dispatch
2. Open `programs/ephemeral-vault/src/instructions/` – Show one instruction (e.g., `create_vault.rs`)
3. Explain:
   - PDA derivation: `[b"vault", parent_wallet, ephemeral_wallet]`
   - Account ownership validation
   - Event emission
4. Show test results:
   ```bash
   cd programs/ephemeral-vault
   anchor test --skip-deploy
   ```
   Verify: "6 passed" ✓

---

### Section 4: Backend Architecture (2:30 - 3:45)

**Talking Points:**
- "The backend has 7 core services working together:"
  1. **SessionManager** – Generate & encrypt ephemeral keypairs
  2. **VaultManager** – Create vault PDAs on-chain
  3. **DelegationManager** – Handle parent wallet approvals
  4. **DepositEngine** – Auto-deposit SOL for gas
  5. **TradeExecutor** – Execute trades
  6. **TransactionSigner** – Build, sign, submit transactions
  7. **CleanupMonitor** – Auto-cleanup expired sessions

- "It uses AES-256-GCM encryption, protecting ephemeral keys that never leave the server."

**What to Show:**
1. Open `backend/src/services/` directory
   - Show each service module
   - Explain responsibility of 1-2 services
2. Open `backend/src/crypto/encryption.rs`
   - Show AES-256-GCM encryption code
   - Explain: "Private key encrypted with random nonce, stored safely"
3. Show test results:
   ```bash
   cd backend
   cargo test -- --nocapture
   ```
   Verify: "18 passed" ✓

---

### Section 5: Database & Audit Trail (3:45 - 4:30)

**Talking Points:**
- "The database has 7 tables tracking every operation for audit compliance:"
  - `users` – User accounts
  - `sessions` – Trading sessions
  - `vaults` – On-chain vault state mirror
  - `delegations` – Approval history
  - `trades` – Trade execution logs
  - `deposits` – Deposit history
  - `cleanup_logs` – Cleanup events

- "The schema is normalized to eliminate redundancy and enable efficient queries."

**What to Show:**
1. Open `backend/migrations/001_init_schema.sql`
   - Show CREATE TABLE statements
   - Explain primary/foreign keys
   - Show indexes for performance
2. Open `backend/src/db/models.rs`
   - Show Rust types matching database schema
   - Explain SQLx compile-time query verification

---

### Section 6: API Demonstration (4:30 - 5:45)

**Talking Points:**
- "There are 7 RESTful endpoints that work together to orchestrate the entire session lifecycle:"

**What to Show:**

**Option A: Using curl from terminal**

```bash
# Terminal 1: Start Solana validator
solana-test-validator --reset

# Terminal 2: Start backend
cd backend
cargo run --release

# Terminal 3: Run API calls
# 1. Register user
curl -X POST http://localhost:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{"wallet_address":"9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej","email":"test@example.com"}'

# 2. Create session
curl -X POST http://localhost:8080/session/create \
  -H "Authorization: Bearer <JWT_TOKEN>" \
  -d '{"session_duration_seconds":3600,"approved_limit_lamports":5000000}'

# 3. Check session status
curl -X GET http://localhost:8080/session/status/<SESSION_ID> \
  -H "Authorization: Bearer <JWT_TOKEN>"

# Show responses and explain each field
```

**Option B: Using Postman/Insomnia**
- Create collection with all 7 endpoints
- Import environment variables
- Run requests step-by-step
- Show request/response JSON

**Show on Screen:**
1. Register user – Show JWT token response
2. Create session – Show ephemeral_wallet + vault_pda
3. Approve delegation – Show smart contract interaction
4. Deposit SOL – Show SOL transfer & balance update
5. Execute trade – Show fee calculation & transaction signature
6. Check status – Show updated vault balance
7. Revoke session – Show SOL returned to parent

---

### Section 7: Real-Time Updates & WebSocket (5:45 - 6:15)

**Talking Points:**
- "The system supports WebSocket connections for real-time session updates."
- "This enables a responsive UI where clients see instant state changes."

**What to Show:**
1. Open `backend/src/ws/handlers.rs`
   - Show WebSocket upgrade code
   - Explain message types
2. Open a second terminal and connect to WebSocket:
   ```bash
   wscat -c ws://localhost:8080/ws/<SESSION_ID>
   ```
3. Execute a trade in another terminal
4. Show the WebSocket receives real-time update

---

### Section 8: Security Features (6:15 - 6:45)

**Talking Points:**
- "Security is built into every layer of the system:"
  1. **Encryption** – AES-256-GCM for ephemeral keys
  2. **Authentication** – JWT tokens for API access
  3. **Authorization** – Users can only access their own sessions
  4. **Validation** – All inputs verified (wallet addresses, amounts, timestamps)
  5. **Rate Limiting** – Prevents abuse (e.g., 10 trades/min per user)
  6. **Audit Logging** – Complete immutable trail of all operations

**What to Show:**
1. Open `backend/src/middleware/` – Show authentication checks
2. Open `backend/src/errors.rs` – Show comprehensive error handling
3. Run security tests:
   ```bash
   cargo test security --lib -- --nocapture
   ```

---

### Section 9: Performance & Scale (6:45 - 7:15)

**Talking Points:**
- "The system is designed to scale efficiently:"
  - **Latency:** Most operations < 50ms (database queries) to < 2 seconds (on-chain confirmations)
  - **Throughput:** 166+ req/sec with 100 concurrent users
  - **Memory:** 120MB peak with 100 concurrent connections
  - **Storage:** Efficient normalized schema

**What to Show:**
1. Open `TEST_RESULTS.md` – Show performance benchmark table
2. Run a quick load test:
   ```bash
   # Using Apache JMeter or custom Rust load tester
   cargo run --release --example load_test
   ```
3. Show latency graph/output

---

### Section 10: Closing & Key Takeaways (7:15 - 7:30)

**Talking Points:**
- "This project demonstrates expertise across:"
  1. **Smart Contract Engineering** – Proper PDA design, events, errors
  2. **Backend Architecture** – Modular services, async/await, proper error handling
  3. **Security** – Encryption, validation, audit logging
  4. **Database Design** – Normalized schema, audit trails, optimization
  5. **Testing** – 24 unit tests + integration test + load testing
  6. **DevOps** – Local testing, deployment, configuration

- "It's a complete system ready for production use."
- "The code is well-documented, tested, and follows best practices."

**What to Show:**
- GitHub repository with commit history showing progression
- Statistics: 3,000+ lines of code, 24 tests, 84% coverage
- Conclusion

---

## Recording Setup

### Equipment Needed
- Computer (Windows/Mac/Linux)
- Screen recording software: 
  - **Windows:** OBS Studio (free) or built-in Xbox Game Bar
  - **Mac:** QuickTime
  - **Linux:** OBS Studio
- Microphone (built-in or external)
- High-speed internet (for Solana RPC)

### Recording Settings
- **Resolution:** 1920x1080 (Full HD)
- **Frame Rate:** 30 FPS (sufficient for code demonstration)
- **Bitrate:** 2500-5000 kbps
- **Audio:** 128 kbps, mono or stereo

### Software Setup

**Install OBS Studio (Recommended)**
```bash
# Windows: Download from https://obsproject.com/
# Mac: brew install obs
# Linux: sudo apt install obs-studio
```

**OBS Configuration:**
1. Create new scene
2. Add display capture source (choose primary monitor)
3. Add microphone audio source
4. Go to Settings → Output → set 1080p, 30fps

---

## Recording Tips

### Best Practices

1. **Test Before Recording**
   - Run through entire system locally first
   - Verify all endpoints work
   - Ensure Solana validator is stable

2. **Take Your Time**
   - Pause between sections
   - Speak clearly and at moderate pace
   - Highlight key code sections (use mouse)

3. **Prepare Your Environment**
   - Have 3 terminals ready (validator, backend, test commands)
   - Close unnecessary applications
   - Set font size to readable size in editors

4. **Script Key Points**
   - Write down talking points for each section
   - Practice transitions between sections
   - Keep time aligned with section guide above

5. **Edit Before Upload**
   - Remove any pauses or dead air
   - Add text overlays for section titles
   - Include captions for accessibility
   - Trim to 8 minutes maximum

### Common Mistakes to Avoid

❌ Don't:
- Talk too fast (hard to follow)
- Show too much code without explanation
- Go into unnecessary implementation details
- Have long pauses or technical issues
- Make private keys visible (vet recorded terminal history)

✅ Do:
- Focus on system architecture & flow
- Show high-level code sections only
- Explain design decisions
- Practice beforehand
- Keep energy & enthusiasm up

---

## Post-Recording

### Video Editing

**Using free tools:**
- **DaVinci Resolve** (Windows/Mac/Linux) – Professional-grade, free
- **OpenShot** (Linux) – Simple but effective
- **iMovie** (Mac) – Built-in, easy to use

**Add to video:**
1. Title slide (project name, date)
2. Section titles/timestamps
3. Text annotations for key concepts
4. Closing slide with repository link

### Uploading to YouTube

1. Create YouTube account (if needed)
2. Go to youtube.com/upload
3. Upload video file (~8 minutes, ~500MB)
4. Title: "Ephemeral Vault System – Solana DeFi Protocol Demo"
5. Description:
   ```
   Ephemeral Vault System - Complete Solana DeFi Protocol
   
   GitHub: https://github.com/Rohit-rk07/Ephemeral-Vault-System
   
   This video demonstrates:
   ✓ Smart contract architecture (Anchor/Rust)
   ✓ Backend services (Axum web framework)
   ✓ Database design (PostgreSQL)
   ✓ API endpoints & encryption
   ✓ Real-time WebSocket updates
   ✓ Security features
   ✓ Testing & performance metrics
   
   Key Features:
   - Gasless trading sessions
   - Ephemeral wallet management
   - AES-256-GCM encryption
   - Automated cleanup with rewards
   - Comprehensive audit logging
   
   Technologies:
   - Anchor (Smart Contracts)
   - Axum (Backend)
   - PostgreSQL (Database)
   - Rust (Primary Language)
   - Solana Blockchain
   
   Duration: 8 minutes
   ```
6. Set to **Unlisted** (not public)
7. Get shareable link
8. Include in submission email

---

## Live Demo Alternative

If you prefer a live demo instead of pre-recorded:

1. **Prepare thoroughly**
   - Test system stability for at least 30 minutes before
   - Have all commands ready in terminal history
   - Know responses to likely questions

2. **Set up screen share**
   - Use Zoom, Google Meet, or similar
   - Share entire screen or specific window
   - Test audio/video quality beforehand

3. **Follow same structure as video**
   - Architecture overview
   - Smart contract walkthrough
   - Backend services
   - API demonstrations
   - Database design
   - Security features

4. **Keep time**
   - Aim for 8-10 minutes presentation
   - Leave time for Q&A

---

## Checklist Before Sending

- [ ] Video is 5-8 minutes duration
- [ ] Audio is clear and easy to understand
- [ ] Screen is readable (font size 14+)
- [ ] Demonstrates all 10 sections above
- [ ] No private keys or sensitive data visible
- [ ] Video is in HD quality (1920x1080)
- [ ] YouTube link is in "Unlisted" mode (not private)
- [ ] Link is shareable and accessible

---

## Example Video Outline

```
0:00-0:45   | Project Overview
0:45-1:30   | System Architecture
1:30-2:30   | Smart Contract Demo
2:30-3:45   | Backend Services
3:45-4:30   | Database & Audit Trail
4:30-5:45   | API Demonstration
5:45-6:15   | WebSocket & Real-Time Updates
6:15-6:45   | Security Features
6:45-7:15   | Performance & Scalability
7:15-7:30   | Closing & Key Takeaways
────────────────────────────────
7:30 total  | Demo Complete
```

---

## Support

If you have trouble:
1. Review this guide again
2. Check TEST_RESULTS.md for how to run system locally
3. Refer to DEPLOYMENT_GUIDE.md for detailed setup
4. Review TECHNICAL_DOCUMENTATION.md for architecture explanations

---

**Document End**  
Good luck with your video! It will be impressive. 🎥
