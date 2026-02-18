# Game Logic Library

This directory contains the extracted game logic from the smart contract, allowing you to recreate all games using APIs instead of smart contracts.

## Files

- **`game-logic.ts`** - TypeScript version with type definitions
- **`game-logic.js`** - JavaScript version (Node.js compatible)

## Overview

All game logic algorithms have been extracted from the smart contract (`src/lib.rs`) and converted to JavaScript/TypeScript. The implementations match the smart contract exactly, ensuring consistency between on-chain and off-chain implementations.

## Available Games

### 1. Crash / Moonshot Game
Provably fair crash game using client seed + server seed.

**Functions:**
- `calculateCrashPoint(clientSeed, serverSeed)` - Calculate crash multiplier
- `revealMoonshotRound(roundId, clientSeed, serverSeed)` - Generate full round result

**Example:**
```javascript
const { revealMoonshotRound } = require('./game-logic');

const result = revealMoonshotRound(
  'round_123',
  'client_seed_abc',
  'server_seed_xyz'
);
// Returns: { round_id, server_seed, crash_point }
```

### 2. Mines / ItGoesBoom Game
Provably fair minesweeper-style game.

**Functions:**
- `generateMinePositions(clientSeed, serverSeed, gridSize, numMines)` - Generate mine positions
- `revealItGoesBoomRound(roundId, clientSeed, serverSeed, gridSize, numMines)` - Generate full round result

**Example:**
```javascript
const { revealItGoesBoomRound } = require('./game-logic');

const result = revealItGoesBoomRound(
  'round_123',
  'client_seed_abc',
  'server_seed_xyz',
  25,  // 5x5 grid
  5    // 5 mines
);
// Returns: { round_id, server_seed, mine_positions, grid_size, num_mines }
```

### 3. Weighted Raffle
Select winners from participants with optional weights.

**Functions:**
- `weightedRaffle(participants, winners)` - Select winners
- `batchWeightedRaffle(participants, winnersPerBatch, batchSize)` - Process in batches

**Example:**
```javascript
const { weightedRaffle } = require('./game-logic');

const participants = [
  { wallet: 'alice.near', weight: 5 },
  { wallet: 'bob.near', weight: 3 },
  { wallet: 'charlie.near', weight: 2 },
];

const result = weightedRaffle(participants, 2);
// Returns: { winners: ['alice.near', 'bob.near'], total_participants, total_weight }
```

### 4. Flip Dat / Daily Spin
Randomly select a single outcome from a list.

**Functions:**
- `flipDat(outcomes)` - Select random outcome
- `dailySpin(outcomes)` - Alias for flipDat

**Example:**
```javascript
const { flipDat } = require('./game-logic');

const result = flipDat(['Yes', 'No', 'Maybe']);
// Returns: { selected_outcome: 'Yes', total_outcomes: 3 }
```

### 5. Dice Rolling
Roll dice with specified number and sides.

**Functions:**
- `rollDice(numDice, sides)` - Roll dice

**Example:**
```javascript
const { rollDice } = require('./game-logic');

const result = rollDice(2, 6); // Roll 2 six-sided dice
// Returns: { dice_values: [4, 6], total: 10, sides: 6 }
```

### 6. Card Drawing
Draw cards from a standard 52-card deck.

**Functions:**
- `drawCards(numCards)` - Draw cards

**Example:**
```javascript
const { drawCards } = require('./game-logic');

const result = drawCards(5);
// Returns: { drawn_cards: ['Ace of Hearts', ...], remaining_cards: 47, deck_size: 52 }
```

### 7. Slot Machine (Spin N Win)
Generate slot machine reels with weighted symbols.

**Functions:**
- `spinNWin(request)` - Generate slot reels

**Example:**
```javascript
const { spinNWin } = require('./game-logic');

const request = {
  wallet_id: 'user.near',
  round_id: 'round_123',
  items: {
    'WILD': 1,
    'SCROLL': 1,
    'COIN': 10,
    'DICE': 10,
  },
  lines: [
    { id: 1, path: [1, 1, 1, 1, 1], weight: 1 },
    { id: 2, path: [0, 0, 0, 0, 0], weight: 5 },
  ],
};

const result = spinNWin(request);
// Returns: { wallet_id, round_id, reels: [[...], [...], ...], total_weight, total_items }
```

## Helper Functions

### Hash Functions
- `sha256HashHex(input)` - Compute SHA256 hash of a string, returns hex

### Validation
- `validateParticipants(participants)` - Validate participant list

## Implementation Notes

### Random Number Generation

For games that don't use provably fair seeds (raffles, dice, cards, slots), the library uses `crypto.randomBytes()` to generate a random seed, then uses a seeded RNG for deterministic results within that execution.

**Important:** For provably fair games (Crash/Mines), the algorithms are deterministic based on the client_seed + server_seed combination. The same seeds will always produce the same results.

### Provably Fair Games

Crash and Mines games use a two-phase approach:

1. **Start Round**: Client provides `client_seed`, server provides `server_seed_hash` (hash of server seed)
2. **Reveal Round**: Server reveals `server_seed`, result is calculated deterministically

This ensures fairness - the server cannot change the result after seeing the client seed.

### Slot Machine RTP

The slot machine implementation includes RTP (Return to Player) hooks:
- 30% chance of 3-of-a-kind match
- 10% chance of 4-of-a-kind match
- 2% chance of 5-of-a-kind SCROLL match
- Always includes at least one common symbol match

## Usage in API

### Express.js Example

```javascript
const express = require('express');
const { revealMoonshotRound, weightedRaffle, spinNWin } = require('./game-logic');

const app = express();
app.use(express.json());

// Crash game reveal endpoint
app.post('/api/crash/reveal', (req, res) => {
  const { round_id, client_seed, server_seed } = req.body;
  const result = revealMoonshotRound(round_id, client_seed, server_seed);
  res.json(result);
});

// Raffle endpoint
app.post('/api/raffle', (req, res) => {
  const { participants, winners } = req.body;
  const result = weightedRaffle(participants, winners);
  res.json(result);
});

// Slot machine endpoint
app.post('/api/slots/spin', (req, res) => {
  const result = spinNWin(req.body);
  res.json(result);
});

app.listen(3000);
```

### Next.js API Route Example

```javascript
// pages/api/crash/reveal.js
import { revealMoonshotRound } from '../../../game-logic';

export default function handler(req, res) {
  if (req.method !== 'POST') {
    return res.status(405).json({ error: 'Method not allowed' });
  }

  const { round_id, client_seed, server_seed } = req.body;
  const result = revealMoonshotRound(round_id, client_seed, server_seed);
  res.status(200).json(result);
}
```

## Testing

You can test the implementations match the smart contract by:

1. Running the same inputs through both implementations
2. Comparing outputs - they should match exactly for provably fair games
3. For non-deterministic games (raffles, dice, etc.), verify the logic matches

## Dependencies

### JavaScript Version (`game-logic.js`)
- **Node.js** built-in `crypto` module (no external dependencies required)

### TypeScript Version (`game-logic.ts`)
- **Node.js** built-in `crypto` module
- TypeScript compiler
- **Required:** `@types/node` for TypeScript type definitions

Install TypeScript dependencies:
```bash
npm install --save-dev typescript @types/node
```

## Migration from Smart Contract

When migrating from smart contract to API:

1. Replace smart contract calls with API endpoints
2. Use the same data structures (they match the contract types)
3. For provably fair games, maintain the same seed generation and verification flow
4. Store round data in your database instead of on-chain storage

## Notes

- All algorithms match the smart contract implementation exactly
- The library is framework-agnostic and can be used with any Node.js runtime
- For production use, consider adding:
  - Input validation middleware
  - Rate limiting
  - Logging and monitoring
  - Error handling and retries
  - Database persistence for round data
