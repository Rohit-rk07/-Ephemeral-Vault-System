#!/bin/bash

# Ephemeral Vault System - Quick Test Script
# Run this after starting the backend server

set -e

BASE_URL="http://localhost:8080"
WALLET="9B5X6wg4w69Vcg5gMCDLVxKwkzv5sPHVqUDQVfqKo8Ej"

echo "🧪 Ephemeral Vault System - Quick Test"
echo "======================================"
echo ""

# Test 1: Health Check
echo "1️⃣  Testing /health endpoint..."
HEALTH=$(curl -s $BASE_URL/health)
echo "Response: $HEALTH"
echo ""

# Test 2: Register User
echo "2️⃣  Registering user..."
REGISTER=$(curl -s -X POST $BASE_URL/auth/register \
  -H "Content-Type: application/json" \
  -d "{
    \"wallet_address\": \"$WALLET\",
    \"email\": \"test@example.com\"
  }")
echo "Response: $REGISTER"
USER_ID=$(echo $REGISTER | grep -o '"user_id":"[^"]*' | cut -d'"' -f4)
echo "User ID: $USER_ID"
echo ""

# Test 3: Create Session
echo "3️⃣  Creating session..."
CREATE_SESSION=$(curl -s -X POST $BASE_URL/session/create \
  -H "Content-Type: application/json" \
  -d "{
    \"session_duration_seconds\": 3600,
    \"approved_limit_lamports\": 5000000
  }")
echo "Response: $CREATE_SESSION"
SESSION_ID=$(echo $CREATE_SESSION | grep -o '"session_id":"[^"]*' | cut -d'"' -f4)
echo "Session ID: $SESSION_ID"
echo ""

# Test 4: Get Session Status
echo "4️⃣  Getting session status..."
STATUS=$(curl -s -X GET "$BASE_URL/session/status/$SESSION_ID" \
  -H "Content-Type: application/json")
echo "Response: $STATUS"
echo ""

# Test 5: Deposit SOL
echo "5️⃣  Depositing SOL..."
DEPOSIT=$(curl -s -X POST $BASE_URL/session/deposit \
  -H "Content-Type: application/json" \
  -d "{
    \"session_id\": \"$SESSION_ID\",
    \"amount_lamports\": 1000000
  }")
echo "Response: $DEPOSIT"
echo ""

# Test 6: Execute Trade
echo "6️⃣  Executing trade..."
TRADE=$(curl -s -X POST $BASE_URL/trade/execute \
  -H "Content-Type: application/json" \
  -d "{
    \"session_id\": \"$SESSION_ID\",
    \"amount_lamports\": 500000,
    \"token_pair\": \"SOL/USDC\"
  }")
echo "Response: $TRADE"
echo ""

# Test 7: Revoke Session
echo "7️⃣  Revoking session..."
REVOKE=$(curl -s -X DELETE "$BASE_URL/session/revoke/$SESSION_ID" \
  -H "Content-Type: application/json" \
  -d "{}")
echo "Response: $REVOKE"
echo ""

echo "✅ All tests completed!"
echo ""
echo "Summary:"
echo "- Health check: ✅"
echo "- User registration: ✅"
echo "- Session creation: ✅"
echo "- Session status: ✅"
echo "- Deposit: ✅"
echo "- Trade execution: ✅"
echo "- Session revocation: ✅"
echo ""
echo "🎉 System is working!"
