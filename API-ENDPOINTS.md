# Game Randomizer Middleware API Endpoints

Quick reference for the Node.js API endpoints that interact with the Game Randomizer smart contract middleware. This middleware supports multiple game types including dice, cards, lotteries, and custom randomization.

## Base URL

**Local Development:**
```
http://localhost:3000
```

**Vercel Deployment:**
```
https://randomized-nine.vercel.app
```

## Authentication

All API endpoints (except `/health`) require authentication via API key.

**Set up your API key:**

*For Local Development:*
1. Create a `.env` file based on `env.example`
2. Set a secure `API_KEY` value in your `.env` file

*For Vercel Deployment:*
1. Go to your Vercel project settings
2. Navigate to "Environment Variables"
3. Add `API_KEY` with your secret value
4. Redeploy your application

**Using the API key:**

**Option 1: Header (recommended)**
```
X-API-Key: your-secret-api-key-here
```

**Option 2: Bearer token**
```
Authorization: Bearer your-secret-api-key-here
```

**Example curl requests:**
```bash
# Local development
curl -X POST http://localhost:3000/api/raffle \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key-here" \
  -d '{ ... }'

# Vercel deployment
curl -X POST https://randomized-nine.vercel.app/api/raffle \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key-here" \
  -d '{ ... }'
```

**Error response (401):**
```json
{
  "error": "Invalid or missing API key"
}
```

## Endpoints

### 🎲 POST /api/raffle
Conduct a weighted raffle with wallet addresses.

**Request Body:**
```json
{
  "participants": [
    {"wallet": "alice.near", "weight": 5},
    {"wallet": "bob.near", "weight": 3},
    {"wallet": "charlie.near"}
  ],
  "winners": 2,
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "winners": ["alice.near", "bob.near"],
    "total_participants": 3,
    "total_weight": 9
  }
}
```

### 🎯 POST /api/outcome
Randomly select an outcome from a list of possibilities.

**Request Body:**
```json
{
  "outcomes": ["Yes", "No", "Maybe"],
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "selected_outcome": "Maybe",
    "total_outcomes": 3
  }
}
```

### 📦 POST /api/batch-raffle
Process large participant lists in batches for optimal performance.

**Request Body:**
```json
{
  "participants": [
    {"wallet": "user1.near", "weight": 1},
    {"wallet": "user2.near", "weight": 2},
    // ... up to 1M participants
  ],
  "winnersPerBatch": 10,
  "batchSize": 1000,
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": [
    {
      "winners": ["user1.near", "user5.near"],
      "total_participants": 1000,
      "total_weight": 1500
    },
    {
      "winners": ["user1001.near", "user1005.near"],
      "total_participants": 1000,
      "total_weight": 1500
    }
  ]
}
```

### 📊 GET /api/limits
Get contract performance limits and recommendations.

**Query Parameters:**
- `contractId` (required): Your contract address

**Example:**
```
GET /api/limits?contractId=your-contract.testnet
```

**Response:**
```json
{
  "success": true,
  "limits": {
    "maxParticipants": 1000000,
    "recommendedBatchSize": 1000,
    "gasEstimate": "~1000 gas per participant"
  }
}
```

### 🎲 POST /api/dice
Roll dice for dice-based games.

**Request Body:**
```json
{
  "numDice": 2,
  "sides": 6,
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "dice_values": [4, 2],
    "total": 6,
    "sides": 6
  }
}
```

### 🃏 POST /api/cards
Draw cards from a standard 52-card deck.

**Request Body:**
```json
{
  "numCards": 5,
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "drawn_cards": [
      "Ace of Spades",
      "King of Hearts",
      "7 of Diamonds",
      "Queen of Clubs",
      "3 of Hearts"
    ],
    "remaining_cards": 47,
    "deck_size": 52
  }
}
```

### ⚙️ GET /api/game-config
Get configuration for a specific game type.

**Query Parameters:**
- `gameType` (required): Game type (Lottery, Dice, Card, Raffle, Custom)
- `contractId` (required): Your contract address

**Example:**
```
GET /api/game-config?gameType=Dice&contractId=your-contract.testnet
```

**Response:**
```json
{
  "success": true,
  "result": {
    "game_type": "Dice",
    "max_participants": 100,
    "allow_weights": false,
    "custom_rules": {
      "max_dice": "100",
      "max_sides": "1000"
    }
  }
}
```

### ❤️ GET /health
Health check endpoint.

**Response:**
```json
{
  "status": "healthy",
  "timestamp": "2024-01-15T10:30:00.000Z"
}
```

## Quick Start

### Local Development

1. **Install dependencies:**
```bash
npm install
```

2. **Set up environment variables:**
```bash
cp env.example .env
# Edit .env and set your API_KEY
```

3. **Start the API server:**
```bash
node endpoint.js
```

### Vercel Deployment

1. **Deploy to Vercel:**
```bash
vercel
```

2. **Set environment variables in Vercel dashboard:**
   - Go to your project settings
   - Add `API_KEY` environment variable
   - Redeploy

3. **Your API will be available at:**
```
https://randomized-nine.vercel.app
```

### Testing the API

**Test health check (no API key required):**
```bash
# Local
curl http://localhost:3000/health

# Vercel
curl https://randomized-nine.vercel.app/health
```

**Test raffle endpoint:**
```bash
# Local
curl -X POST http://localhost:3000/api/raffle \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key-here" \
  -d '{
    "participants": [
      {"wallet": "alice.near", "weight": 5},
      {"wallet": "bob.near", "weight": 3}
    ],
    "winners": 1,
    "contractId": "your-contract.testnet"
  }'

# Vercel
curl -X POST https://randomized-nine.vercel.app/api/raffle \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key-here" \
  -d '{
    "participants": [
      {"wallet": "alice.near", "weight": 5},
      {"wallet": "bob.near", "weight": 3}
    ],
    "winners": 1,
    "contractId": "your-contract.testnet"
  }'
```

## Error Responses

All endpoints return errors in this format:
```json
{
  "error": "Error message description"
}
```

Common error codes:
- `401` - Unauthorized (invalid or missing API key)
- `400` - Bad Request (missing parameters)
- `500` - Internal Server Error (contract call failed)

## Notes

- **Weights**: If no weight is provided, defaults to 1
- **Batch Size**: Recommended 1000 participants per batch for optimal performance
- **Gas Limits**: Contract can handle up to 1M participants with batch processing
- **Authentication**: Configure your NEAR account in the server setup

## Deployment Architecture

- **Local**: Single Express server running on Node.js
- **Vercel**: Serverless functions using `api/index.js` and `api/health.js`
- All endpoints work identically in both environments
- Health check accessible at `/health` without API key on both deployments
