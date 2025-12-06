# Ephemeral Vault System – API Blueprint

## Base URL
```
http://localhost:8080
```

## Authentication
All endpoints (except `/auth/register` and `/auth/login`) require a JWT token in the `Authorization` header:
```
Authorization: Bearer <JWT_TOKEN>
```

---

## 1. Authentication Endpoints

### POST /auth/register
Register a new user with their Solana wallet.

**Request:**
```json
{
  "wallet_address": "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej",
  "email": "user@example.com"
}
```

**Response (201):**
```json
{
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "wallet_address": "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej",
  "jwt_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

---

### POST /auth/login
Login with wallet address (verify signature).

**Request:**
```json
{
  "wallet_address": "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej",
  "signature": "<base64_encoded_signature>",
  "message": "<original_message>"
}
```

**Response (200):**
```json
{
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "jwt_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

---

## 2. Session Endpoints

### POST /session/create
Create a new ephemeral trading session.

**Request:**
```json
{
  "session_duration_seconds": 3600,
  "approved_limit_lamports": 5000000
}
```

**Response (201):**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "ephemeral_wallet": "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej",
  "vault_pda": "VaultPDAAddress123...",
  "expires_at": "2025-12-03T16:00:00Z",
  "status": "active"
}
```

---

### POST /session/approve
Parent wallet approves the ephemeral wallet as delegate.

**Request:**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "transaction": "<base64_encoded_tx>"
}
```

**Response (200):**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "status": "approved",
  "tx_signature": "5hqXvCjqZ8...",
  "approved_at": "2025-12-03T15:05:00Z"
}
```

---

### POST /session/deposit
Auto-deposit SOL into vault for trading.

**Request:**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "amount_lamports": 1000000
}
```

**Response (200):**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "vault_balance_lamports": 1000000,
  "tx_signature": "5hqXvCjqZ8...",
  "status": "confirmed"
}
```

---

### GET /session/status/:session_id
Get current session status.

**Response (200):**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "parent_wallet": "9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej",
  "ephemeral_wallet": "EphemeralWalletAddress...",
  "vault_balance_lamports": 1000000,
  "approved_limit_lamports": 5000000,
  "status": "active",
  "expires_at": "2025-12-03T16:00:00Z",
  "time_remaining_seconds": 3540
}
```

---

### DELETE /session/revoke/:session_id
Revoke ephemeral wallet access and return funds.

**Request:**
```json
{
  "transaction": "<base64_encoded_tx>"
}
```

**Response (200):**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "status": "revoked",
  "returned_lamports": 1000000,
  "tx_signature": "5hqXvCjqZ8..."
}
```

---

## 3. Trade Endpoints

### POST /trade/execute
Execute a trade using ephemeral wallet.

**Request:**
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "amount_lamports": 500000,
  "token_pair": "SOL/USDC"
}
```

**Response (200):**
```json
{
  "trade_id": "550e8400-e29b-41d4-a716-446655440002",
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "amount_lamports": 500000,
  "trading_fee_lamports": 5000,
  "remaining_balance": 495000,
  "tx_signature": "5hqXvCjqZ8...",
  "status": "confirmed"
}
```

---

## 4. WebSocket Endpoint

### WS /ws/:session_id
Real-time updates for a session.

**Connect:**
```
ws://localhost:8080/ws/550e8400-e29b-41d4-a716-446655440001
```

**Messages Received:**
```json
{
  "type": "balance_update",
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "new_balance": 495000,
  "timestamp": "2025-12-03T15:10:00Z"
}
```

```json
{
  "type": "session_expiry_warning",
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "time_remaining_seconds": 60,
  "timestamp": "2025-12-03T15:59:00Z"
}
```

```json
{
  "type": "trade_notification",
  "session_id": "550e8400-e29b-41d4-a716-446655440001",
  "trade_id": "550e8400-e29b-41d4-a716-446655440002",
  "amount": 500000,
  "status": "confirmed",
  "timestamp": "2025-12-03T15:10:30Z"
}
```

---

## Error Responses

### 400 Bad Request
```json
{
  "error": "Invalid request",
  "details": "session_duration_seconds must be > 0"
}
```

### 401 Unauthorized
```json
{
  "error": "Unauthorized",
  "details": "Invalid or expired JWT token"
}
```

### 404 Not Found
```json
{
  "error": "Not found",
  "details": "Session not found"
}
```

### 429 Too Many Requests
```json
{
  "error": "Rate limit exceeded",
  "details": "Try again in 60 seconds"
}
```

### 500 Internal Server Error
```json
{
  "error": "Internal server error",
  "details": "An unexpected error occurred"
}
```

---

## Rate Limiting
- **Default**: 100 requests per minute per IP
- **Auth endpoints**: 10 requests per minute per IP
- **Trade endpoints**: 50 requests per minute per user

---

## Security Headers
All responses include:
```
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
X-XSS-Protection: 1; mode=block
Strict-Transport-Security: max-age=31536000; includeSubDomains
```
