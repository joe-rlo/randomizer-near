#!/bin/bash

# Test script for the slot method on random.degenarena.near
# Usage: ./test_slot.sh [your-account-id]

ACCOUNT_ID=${1:-"degenarena.near"}
CONTRACT_ID="random.degenarena.near"

echo "🎰 Testing slot method on $CONTRACT_ID"
echo "Using account: $ACCOUNT_ID"
echo ""

near call $CONTRACT_ID slot \
  '{
    "request": {
      "wallet_id": "tg.near",
      "round_id": "dgn_124",
      "items": {
        "WILD": 1,
        "SCROLL": 1,
        "ACES": 3,
        "LUCKY_7": 3,
        "BLAST": 4,
        "ZAP": 6,
        "BUST": 6,
        "CROWN": 7,
        "DICE": 10,
        "HEART": 10,
        "GRAPES": 10,
        "COIN": 10,
        "ROCK_ON": 10
      }
    }
  }' \
  --accountId $ACCOUNT_ID --networkId mainnet

