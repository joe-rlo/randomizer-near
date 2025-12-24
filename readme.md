# Game Randomizer Middleware

A comprehensive NEAR Protocol smart contract middleware for multiple game types requiring randomization. This middleware supports dice games, card games, lotteries, raffles, and custom randomization scenarios with optional weights and batch processing.

## Overview

The Game Randomizer Middleware implements multiple randomization systems for various game types:

- **🎰 Slot Machines**: Generate weighted slot machine reels with customizable items
- **🎲 Dice Games**: Roll multiple dice with custom sides
- **🃏 Card Games**: Draw cards from standard 52-card deck
- **🎫 Lotteries**: Weighted participant selection with optional weights
- **🎯 Random Outcomes**: Select from predefined outcomes (Yes/No/Maybe, etc.)
- **📦 Batch Processing**: Handle large participant lists efficiently
- **⚙️ Game Configuration**: Support for different game types and rules
- **💥 Crash Game**: Provably fair crash game with client/server seed verification
- **💣 Mines Game**: Provably fair mines game with verifiable mine positions

This middleware is perfect for:

- **Casino Games**: Dice, cards, roulette, slot machines
- **Lottery Systems**: Token holder contests, community raffles
- **Gaming Platforms**: Random events, loot boxes, rewards
- **Decision Systems**: Random choices, A/B testing
- **Fair Distribution**: Weighted selection, proportional rewards
- **Custom Games**: Any scenario requiring secure randomization

## Features

- **Wallet-Based Participants**: Use NEAR wallet addresses as participants
- **Optional Weights**: Default weight of 1 if no weight specified
- **Outcome Randomization**: Randomly select from any list of outcomes
- **Batch Processing**: Handle up to 1M participants efficiently
- **Multiple Winners**: Select any number of winners from the participant pool
- **Cryptographically Secure**: Uses NEAR's random seed for fair and unpredictable selection
- **Gas Efficient**: Optimized for minimal gas consumption
- **No Duplicates**: Winners are removed from the pool to prevent duplicate selections
- **Input Validation**: Comprehensive validation for participant lists
- **API Ready**: Node.js endpoint examples provided

## Contract Structure

### Participant
```rust
pub struct Participant {
    pub wallet: String,     // NEAR wallet address
    pub weight: Option<u32>, // Optional weight (defaults to 1 if None)
}
```

### Result Types
```rust
pub struct RaffleResult {
    pub winners: Vec<String>,      // Selected winner wallet addresses
    pub total_participants: u32,   // Total number of participants
    pub total_weight: u32,         // Total weight of all participants
}

pub struct OutcomeResult {
    pub selected_outcome: String,  // The randomly selected outcome
    pub total_outcomes: u32,       // Total number of possible outcomes
}

pub struct SlotRequest {
    pub wallet_id: String,                    // Wallet ID of the player
    pub round_id: String,                     // Round/Game ID for tracking
    pub items: HashMap<String, u32>,          // Map of item names to their weights
}

pub struct SlotResult {
    pub wallet_id: String,                    // Wallet ID of the player
    pub round_id: String,                     // Round/Game ID
    pub reels: Vec<Vec<String>>,              // Array of 5 reels, each with 3 positions
    pub total_weight: u32,                    // Sum of all item weights
    pub total_items: u32,                     // Number of unique items
}

// Crash Game Structures
pub struct CrashRoundStart {
    pub round_id: String,                     // Unique round identifier
    pub client_seed: String,                  // Client-provided seed (hex format)
    pub server_seed_hash: String,             // SHA256 hash of server seed (hex format)
}

pub struct CrashRoundReveal {
    pub round_id: String,                     // Round identifier
    pub server_seed: String,                  // Server seed to reveal (hex format)
}

pub struct CrashRoundResult {
    pub round_id: String,                     // Round identifier
    pub server_seed: String,                  // Revealed server seed
    pub crash_point: f64,                     // Calculated crash multiplier (1.00-10.00)
}

// Mines Game Structures
pub struct MinesRoundStart {
    pub round_id: String,                     // Unique round identifier
    pub client_seed: String,                  // Client-provided seed (hex format)
    pub server_seed_hash: String,             // SHA256 hash of server seed (hex format)
    pub grid_size: u32,                       // Total grid size (e.g., 25 for 5x5)
    pub num_mines: u32,                       // Number of mines to place
}

pub struct MinesRoundReveal {
    pub round_id: String,                     // Round identifier
    pub server_seed: String,                  // Server seed to reveal (hex format)
}

pub struct MinesRoundResult {
    pub round_id: String,                     // Round identifier
    pub server_seed: String,                  // Revealed server seed
    pub mine_positions: Vec<u32>,            // Array of grid indices where mines are placed
    pub grid_size: u32,                       // Grid size
    pub num_mines: u32,                       // Number of mines
}
```

## Main Functions

### `weighted_raffle(participants: Vec<Participant>, winners: u32) -> RaffleResult`

Selects winners from a weighted pool of wallet addresses.

**Parameters:**
- `participants`: Vector of participants with wallet addresses and optional weights
- `winners`: Number of winners to select

**Returns:**
- `RaffleResult` with winners, participant count, and total weight

**Features:**
- Participants without weights get default weight of 1
- Winners are removed from pool to prevent duplicates
- Returns comprehensive result information

### `randomize_outcome(outcomes: Vec<String>) -> OutcomeResult`

Randomly selects a single outcome from a list of possibilities.

**Parameters:**
- `outcomes`: Vector of possible outcomes (e.g., ["Yes", "No", "Maybe"])

**Returns:**
- `OutcomeResult` with selected outcome and total count

**Use Cases:**
- Decision making systems
- Game outcomes
- Random choice selection

### `roll_dice(num_dice: u32, sides: u32) -> DiceResult`

Rolls dice for dice-based games.

**Parameters:**
- `num_dice`: Number of dice to roll (max 100)
- `sides`: Number of sides per die (max 1000)

**Returns:**
- `DiceResult` with individual dice values, total, and sides

**Use Cases:**
- Board games, RPGs, casino games
- Random number generation
- Game mechanics requiring dice

### `draw_cards(num_cards: u32) -> CardResult`

Draws cards from a standard 52-card deck.

**Parameters:**
- `num_cards`: Number of cards to draw (max 52)

**Returns:**
- `CardResult` with drawn cards, remaining count, and deck size

**Use Cases:**
- Card games, poker, blackjack
- Random card selection
- Game mechanics requiring cards

### `slot(request: SlotRequest) -> SlotResult`

Generates slot machine reels with weighted random selection. Creates 5 reels with 3 positions each, where each position is randomly selected based on item weights.

**Parameters:**
- `request`: `SlotRequest` containing:
  - `wallet_id`: Wallet ID of the player (e.g., "tg.near")
  - `round_id`: Round/Game ID for tracking (e.g., "dgn_124")
  - `items`: HashMap of item names to their weights (e.g., {"WILD": 1, "HEART": 10})

**Returns:**
- `SlotResult` with:
  - `wallet_id`: The provided wallet ID
  - `round_id`: The provided round ID
  - `reels`: Array of 5 reels, each containing 3 randomly selected items
  - `total_weight`: Sum of all item weights
  - `total_items`: Number of unique items in the items map

**Features:**
- Weighted random selection: Items with higher weights have proportionally better chances
- Fixed reel structure: Always generates 5 reels with 3 positions each (15 total selections)
- Cryptographically secure: Uses NEAR's random seed for fair selection
- Input validation: Ensures items map is not empty and all weights are greater than 0

**How Weighted Selection Works:**
- Each item's weight determines its probability of being selected
- Example: If "HEART" has weight 10 and "WILD" has weight 1, "HEART" is 10x more likely to appear
- Each reel position is independently selected using weighted randomization

**Use Cases:**
- Slot machine games
- Loot box mechanics
- Random reward systems
- Casino-style games
- Weighted random item generation

### `get_game_config(game_type: GameType) -> GameConfig`

Gets configuration for a specific game type.

**Parameters:**
- `game_type`: Game type (Lottery, Dice, Card, Raffle, Custom)

**Returns:**
- `GameConfig` with game-specific rules and limits

**Use Cases:**
- Game setup and validation
- Understanding game constraints
- Dynamic game configuration

### `start_crash_round(request: CrashRoundStart) -> CrashRoundStart`

Starts a new Crash game round with provably fair mechanics. Accepts client seed and server seed hash (generated off-chain).

**Parameters:**
- `request`: `CrashRoundStart` containing:
  - `round_id`: Unique identifier for the round (e.g., "cr_124")
  - `client_seed`: Client-provided seed in hex format (e.g., "0x8a7b7c89d2f4e1...")
  - `server_seed_hash`: SHA256 hash of server seed in hex format (e.g., "0x8a7b7c89d2f4e1...")

**Returns:**
- `CrashRoundStart` with the same values (echoed back for verification)

**Features:**
- Provably fair: Server seed is committed via hash before game starts
- Verifiable: Client can verify server seed hash matches on reveal
- Secure: Uses SHA256 for cryptographic hash verification

**Use Cases:**
- Crash-style multiplier games
- Provably fair gambling games
- Transparent random number generation

### `reveal_crash_round(reveal: CrashRoundReveal) -> CrashRoundResult`

Reveals a Crash game round by providing the server seed and calculating the crash point.

**Parameters:**
- `reveal`: `CrashRoundReveal` containing:
  - `round_id`: Round identifier
  - `server_seed`: Server seed to reveal (must match stored hash)

**Returns:**
- `CrashRoundResult` with:
  - `round_id`: Round identifier
  - `server_seed`: Revealed server seed
  - `crash_point`: Calculated crash multiplier (range: 1.00-10.00)

**Verification:**
- Verifies that SHA256(server_seed) matches stored server_seed_hash
- Calculates crash_point deterministically from client_seed + server_seed
- Ensures round hasn't been revealed already

**Crash Point Formula:**
- Combines server_seed + client_seed
- Hashes with SHA256
- Extracts first 8 bytes as u64
- Calculates: `crash_point = 1.0 + ((hash_value % 900000) / 100000.0)`
- Result range: [1.00, 10.00]

### `start_mines_round(request: MinesRoundStart) -> MinesRoundStart`

Starts a new Mines game round with provably fair mechanics. Accepts client seed, server seed hash, grid size, and number of mines.

**Parameters:**
- `request`: `MinesRoundStart` containing:
  - `round_id`: Unique identifier for the round (e.g., "mn_456")
  - `client_seed`: Client-provided seed in hex format
  - `server_seed_hash`: SHA256 hash of server seed in hex format
  - `grid_size`: Total number of grid positions (e.g., 25 for 5x5 grid, max 100)
  - `num_mines`: Number of mines to place (must be less than grid_size)

**Returns:**
- `MinesRoundStart` with the same values (echoed back for verification)

**Validation:**
- Grid size must be > 0 and ≤ 100
- Number of mines must be > 0 and < grid_size
- Client seed and server seed hash cannot be empty

**Use Cases:**
- Minesweeper-style games
- Grid-based provably fair games
- Transparent mine placement

### `reveal_mines_round(reveal: MinesRoundReveal) -> MinesRoundResult`

Reveals a Mines game round by providing the server seed and generating mine positions.

**Parameters:**
- `reveal`: `MinesRoundReveal` containing:
  - `round_id`: Round identifier
  - `server_seed`: Server seed to reveal (must match stored hash)

**Returns:**
- `MinesRoundResult` with:
  - `round_id`: Round identifier
  - `server_seed`: Revealed server seed
  - `mine_positions`: Array of grid indices (0-based) where mines are placed
  - `grid_size`: Grid size
  - `num_mines`: Number of mines

**Verification:**
- Verifies that SHA256(server_seed) matches stored server_seed_hash
- Generates mine positions deterministically from client_seed + server_seed
- Ensures all positions are unique and within grid bounds
- Ensures round hasn't been revealed already

**Mine Position Generation:**
- Combines server_seed + client_seed
- Hashes with SHA256
- Uses hash bytes to deterministically select unique grid positions
- Uses hash chain if more randomness is needed
- Returns sorted array of mine positions

### `batch_weighted_raffle(participants: Vec<Participant>, winners_per_batch: u32, batch_size: u32) -> Vec<RaffleResult>`

Processes large participant lists in batches for optimal performance.

**Parameters:**
- `participants`: Large list of participants
- `winners_per_batch`: Number of winners per batch
- `batch_size`: Number of participants per batch

**Returns:**
- Vector of `RaffleResult` for each batch

**Performance:**
- Handles up to 1M participants efficiently
- Prevents gas limit issues
- Maintains fairness across batches

### `validate_participants(participants: Vec<Participant>) -> bool`

Validates participant list for common issues.

**Checks:**
- No duplicate wallet addresses
- No zero weights
- Non-empty participant list

### `get_max_participants() -> u32`

Returns the maximum recommended participants for optimal performance.

**Returns:**
- Maximum participants (1,000,000) based on NEAR gas limits

## Algorithm

The weighted raffle uses a cumulative weight selection algorithm:

1. Calculate total weight of all participants
2. Generate a random number between 0 and total weight
3. Find the participant whose cumulative weight exceeds the random number
4. Remove the selected winner from the pool
5. Repeat until desired number of winners is selected

This ensures that participants with higher weights have proportionally better chances of winning.

## Example Usage

### Weighted Raffle with Wallets
```rust
let participants = vec![
    Participant { wallet: "alice.near".to_string(), weight: Some(5) },
    Participant { wallet: "bob.near".to_string(), weight: Some(3) },
    Participant { wallet: "charlie.near".to_string(), weight: None }, // Default weight of 1
];

let result = contract.weighted_raffle(participants, 2);
// Returns RaffleResult with winners, total_participants, and total_weight
```

In this example:
- Alice has a 55.6% chance of winning (5/9 total weight)
- Bob has a 33.3% chance of winning (3/9 total weight)  
- Charlie has a 11.1% chance of winning (1/9 total weight)

### Outcome Randomization
```rust
let outcomes = vec![
    "Yes".to_string(),
    "No".to_string(),
    "Maybe".to_string(),
];

let result = contract.randomize_outcome(outcomes);
// Returns OutcomeResult with selected_outcome and total_outcomes
```

### Batch Processing for Large Lists
```rust
let participants = vec![/* 10,000 wallet addresses */];
let results = contract.batch_weighted_raffle(participants, 10, 1000);
// Processes in batches of 1000, selecting 10 winners per batch
```

### Slot Machine Reels
```rust
use std::collections::HashMap;

let mut items = HashMap::new();
items.insert("WILD".to_string(), 1);
items.insert("SCROLL".to_string(), 1);
items.insert("ACES".to_string(), 3);
items.insert("LUCKY_7".to_string(), 3);
items.insert("BLAST".to_string(), 4);
items.insert("ZAP".to_string(), 6);
items.insert("BUST".to_string(), 6);
items.insert("CROWN".to_string(), 7);
items.insert("DICE".to_string(), 10);
items.insert("HEART".to_string(), 10);
items.insert("GRAPES".to_string(), 10);
items.insert("COIN".to_string(), 10);
items.insert("ROCK_ON".to_string(), 10);

let request = SlotRequest {
    wallet_id: "tg.near".to_string(),
    round_id: "dgn_124".to_string(),
    items,
};

let result = contract.slot(request);
// Returns SlotResult with 5 reels (each with 3 positions)
// Example reels: [
//   ["GRAPES", "HEART", "HEART"],
//   ["LUCKY_7", "CROWN", "ROCK_ON"],
//   ["LUCKY_7", "WILD", "WILD"],
//   ["WILD", "BLAST", "LUCKY_7"],
//   ["SCROLL", "HEART", "SCROLL"]
// ]
```

In this example:
- Total weight: 81 (sum of all item weights)
- Items with weight 10 (DICE, HEART, GRAPES, COIN, ROCK_ON) each have ~12.3% chance per position
- Items with weight 1 (WILD, SCROLL) each have ~1.2% chance per position
- Each reel position is independently selected, so duplicates within a reel are possible

### Crash Game (Provably Fair)
```rust
// Step 1: Start a round (off-chain generates seeds)
let start_request = CrashRoundStart {
    round_id: "cr_124".to_string(),
    client_seed: "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2".to_string(),
    server_seed_hash: "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2".to_string(),
};

let start_result = contract.start_crash_round(start_request);
// Returns: CrashRoundStart with round_id, client_seed, server_seed_hash

// Step 2: After game completes, reveal the result
let reveal_request = CrashRoundReveal {
    round_id: "cr_124".to_string(),
    server_seed: "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3".to_string(),
};

let reveal_result = contract.reveal_crash_round(reveal_request);
// Returns: CrashRoundResult with:
//   - server_seed: "0x1a2b3c4d..."
//   - crash_point: 2.34 (example value, range: 1.00-10.00)
```

**Provably Fair Flow:**
1. **Off-chain**: Generate random `server_seed` and `client_seed`
2. **Off-chain**: Calculate `server_seed_hash = SHA256(server_seed)`
3. **On-chain**: Call `start_crash_round` with `client_seed` and `server_seed_hash`
4. **Game plays**: Players bet based on the multiplier
5. **After game**: Call `reveal_crash_round` with `server_seed`
6. **Verification**: Contract verifies hash matches and calculates `crash_point`
7. **Client verification**: Client can verify by:
   - Checking `SHA256(server_seed) == server_seed_hash`
   - Recalculating `crash_point` using same formula

### Mines Game (Provably Fair)
```rust
// Step 1: Start a round (off-chain generates seeds)
let start_request = MinesRoundStart {
    round_id: "mn_456".to_string(),
    client_seed: "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2".to_string(),
    server_seed_hash: "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2".to_string(),
    grid_size: 25,  // 5x5 grid
    num_mines: 5,   // 5 mines
};

let start_result = contract.start_mines_round(start_request);
// Returns: MinesRoundStart with round_id, client_seed, server_seed_hash, grid_size, num_mines

// Step 2: After game completes, reveal the mine positions
let reveal_request = MinesRoundReveal {
    round_id: "mn_456".to_string(),
    server_seed: "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3".to_string(),
};

let reveal_result = contract.reveal_mines_round(reveal_request);
// Returns: MinesRoundResult with:
//   - server_seed: "0x1a2b3c4d..."
//   - mine_positions: [3, 7, 12, 18, 22] (example positions, 0-based indices)
//   - grid_size: 25
//   - num_mines: 5
```

**Provably Fair Flow:**
1. **Off-chain**: Generate random `server_seed` and `client_seed`
2. **Off-chain**: Calculate `server_seed_hash = SHA256(server_seed)`
3. **On-chain**: Call `start_mines_round` with seeds, grid_size, and num_mines
4. **Game plays**: Players select grid positions
5. **After game**: Call `reveal_mines_round` with `server_seed`
6. **Verification**: Contract verifies hash matches and generates mine positions
7. **Client verification**: Client can verify by:
   - Checking `SHA256(server_seed) == server_seed_hash`
   - Regenerating `mine_positions` using same formula

## Node.js API Endpoints

The contract includes a complete Node.js API example (`endpoint-example.js`) with the following endpoints:

### POST /api/raffle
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

### POST /api/outcome
Randomize an outcome from a list of possibilities.

**Request Body:**
```json
{
  "outcomes": ["Yes", "No", "Maybe"],
  "contractId": "your-contract.testnet"
}
```

### POST /api/batch-raffle
Process large participant lists in batches.

**Request Body:**
```json
{
  "participants": [/* large list of participants */],
  "winnersPerBatch": 10,
  "batchSize": 1000,
  "contractId": "your-contract.testnet"
}
```

### POST /api/crash/start
Start a new Crash game round.

**Request Body:**
```json
{
  "round_id": "cr_124",
  "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
  "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2",
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "round_id": "cr_124",
    "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
    "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2"
  }
}
```

### POST /api/crash/reveal
Reveal a Crash game round and get the crash point.

**Request Body:**
```json
{
  "round_id": "cr_124",
  "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "round_id": "cr_124",
    "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
    "crash_point": 2.34
  }
}
```

### POST /api/mines/start
Start a new Mines game round.

**Request Body:**
```json
{
  "round_id": "mn_456",
  "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
  "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2",
  "grid_size": 25,
  "num_mines": 5,
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "round_id": "mn_456",
    "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
    "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2",
    "grid_size": 25,
    "num_mines": 5
  }
}
```

### POST /api/mines/reveal
Reveal a Mines game round and get the mine positions.

**Request Body:**
```json
{
  "round_id": "mn_456",
  "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
  "contractId": "your-contract.testnet"
}
```

**Response:**
```json
{
  "success": true,
  "result": {
    "round_id": "mn_456",
    "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
    "mine_positions": [3, 7, 12, 18, 22],
    "grid_size": 25,
    "num_mines": 5
  }
}
```

### GET /api/limits
Get contract performance limits and recommendations.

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

## Quick Deployment

### One-Command Deployment
```bash
# Deploy everything (contract + API server)
./deploy.sh

# Deploy with Docker
./deploy.sh docker

# Deploy only the smart contract
./deploy.sh contract-only
```

### Manual Deployment

#### Prerequisites
- Rust 1.70+
- NEAR CLI
- Node.js 18+
- Docker (optional)

#### Build and Deploy Contract
```bash
# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Deploy to testnet
export CONTRACT_ID=your-contract.testnet
near deploy --wasmFile target/wasm32-unknown-unknown/release/contest.wasm --accountId $CONTRACT_ID

# Initialize the contract
near call $CONTRACT_ID new --accountId $CONTRACT_ID
```

#### Deploy API Server
```bash
# Install dependencies
npm install

# Configure environment
cp env.example .env
# Edit .env with your contract details

# Start the server
npm start
```

#### Docker Deployment
```bash
# Build and start with Docker Compose
docker-compose up -d

# Or build manually
docker build -t game-randomizer-middleware .
docker run -p 3000:3000 --env-file .env game-randomizer-middleware
```

For detailed deployment instructions, see [DEPLOYMENT.md](./DEPLOYMENT.md).

### Usage

#### Weighted Raffle
```bash
# Call the weighted raffle function
near call your-contract.testnet weighted_raffle \
  '{"participants": [{"wallet": "alice.near", "weight": 5}, {"wallet": "bob.near", "weight": 3}], "winners": 1}' \
  --accountId your-account.testnet
```

#### Outcome Randomization
```bash
# Randomize an outcome
near call your-contract.testnet randomize_outcome \
  '{"outcomes": ["Yes", "No", "Maybe"]}' \
  --accountId your-account.testnet
```

#### Batch Processing
```bash
# Process large participant lists
near call your-contract.testnet batch_weighted_raffle \
  '{"participants": [...], "winners_per_batch": 10, "batch_size": 1000}' \
  --accountId your-account.testnet
```

#### Slot Machine Reels
```bash
# Generate slot machine reels with weighted items
near call random.degenarena.near slot \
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
  --accountId degenarena.near --networkId mainnet
```

**Note:** The `request` wrapper is required when calling the contract. The method returns 5 reels with 3 positions each, for a total of 15 randomly selected items based on their weights.

#### Crash Game
```bash
# Step 1: Start a crash round
near call your-contract.testnet start_crash_round \
  '{
    "request": {
      "round_id": "cr_124",
      "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
      "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2"
    }
  }' \
  --accountId your-account.testnet

# Step 2: Reveal the crash round (after game completes)
near call your-contract.testnet reveal_crash_round \
  '{
    "reveal": {
      "round_id": "cr_124",
      "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3"
    }
  }' \
  --accountId your-account.testnet
```

**Response from reveal:**
```json
{
  "round_id": "cr_124",
  "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
  "crash_point": 2.34
}
```

#### Mines Game
```bash
# Step 1: Start a mines round
near call your-contract.testnet start_mines_round \
  '{
    "request": {
      "round_id": "mn_456",
      "client_seed": "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2",
      "server_seed_hash": "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2",
      "grid_size": 25,
      "num_mines": 5
    }
  }' \
  --accountId your-account.testnet

# Step 2: Reveal the mines round (after game completes)
near call your-contract.testnet reveal_mines_round \
  '{
    "reveal": {
      "round_id": "mn_456",
      "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3"
    }
  }' \
  --accountId your-account.testnet
```

**Response from reveal:**
```json
{
  "round_id": "mn_456",
  "server_seed": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3",
  "mine_positions": [3, 7, 12, 18, 22],
  "grid_size": 25,
  "num_mines": 5
}
```

#### Validation
```bash
# Validate participants before processing
near call your-contract.testnet validate_participants \
  '{"participants": [{"wallet": "alice.near", "weight": 1}]}' \
  --accountId your-account.testnet
```

#### Get Limits
```bash
# Get maximum participants and performance info
near call your-contract.testnet get_max_participants \
  --accountId your-account.testnet
```

## Provably Fair Verification

Both Crash and Mines games implement provably fair mechanics, allowing players to verify game results independently.

### How Provably Fair Works

1. **Commitment Phase**: Server seed is hashed (SHA256) and stored on-chain before the game starts
2. **Game Phase**: Players play the game using the committed hash
3. **Reveal Phase**: Server seed is revealed and verified against the stored hash
4. **Verification**: Results are calculated deterministically from both seeds

### Client-Side Verification

#### Crash Game Verification

```javascript
const crypto = require('crypto');

// Step 1: Verify server seed hash
function verifyServerSeedHash(serverSeed, serverSeedHash) {
  const hash = crypto.createHash('sha256').update(serverSeed).digest('hex');
  return `0x${hash}` === serverSeedHash;
}

// Step 2: Calculate crash point (must match on-chain calculation)
function calculateCrashPoint(clientSeed, serverSeed) {
  const combined = serverSeed + clientSeed;
  const hash = crypto.createHash('sha256').update(combined).digest();
  
  // Extract first 8 bytes as BigInt
  const hashValue = BigInt('0x' + hash.slice(0, 8).toString('hex'));
  
  // Calculate crash point: 1.00 to 10.00
  const multiplier = Number(hashValue % 900000n);
  const crashPoint = 1.0 + (multiplier / 100000.0);
  
  return crashPoint;
}

// Example usage
const serverSeed = "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3";
const serverSeedHash = "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2";
const clientSeed = "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";

// Verify hash matches
if (verifyServerSeedHash(serverSeed, serverSeedHash)) {
  console.log("✓ Server seed hash verified");
  
  // Calculate crash point
  const crashPoint = calculateCrashPoint(clientSeed, serverSeed);
  console.log(`Calculated crash point: ${crashPoint}`);
  
  // Compare with on-chain result
  // If they match, the game is provably fair!
}
```

#### Mines Game Verification

```javascript
const crypto = require('crypto');

// Step 1: Verify server seed hash (same as Crash)
function verifyServerSeedHash(serverSeed, serverSeedHash) {
  const hash = crypto.createHash('sha256').update(serverSeed).digest('hex');
  return `0x${hash}` === serverSeedHash;
}

// Step 2: Generate mine positions (must match on-chain calculation)
function generateMinePositions(clientSeed, serverSeed, gridSize, numMines) {
  const combined = serverSeed + clientSeed;
  let hash = crypto.createHash('sha256').update(combined).digest();
  
  const positions = Array.from({ length: gridSize }, (_, i) => i);
  const minePositions = [];
  let hashIndex = 0;
  let hashChain = Array.from(hash);
  
  for (let i = 0; i < numMines; i++) {
    if (hashIndex >= hashChain.length) {
      // Generate next hash in chain
      hash = crypto.createHash('sha256').update(Buffer.from(hashChain)).digest();
      hashChain = Array.from(hash);
      hashIndex = 0;
    }
    
    const remaining = gridSize - i;
    const selectedIndex = hashChain[hashIndex] % remaining;
    
    const selected = positions.splice(selectedIndex, 1)[0];
    minePositions.push(selected);
    
    hashIndex++;
  }
  
  return minePositions.sort((a, b) => a - b);
}

// Example usage
const serverSeed = "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3";
const serverSeedHash = "0x9b8c7d90e3f5a2b4c6d8e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2";
const clientSeed = "0x8a7b7c89d2f4e1a3b5c7d9e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";
const gridSize = 25;
const numMines = 5;

// Verify hash matches
if (verifyServerSeedHash(serverSeed, serverSeedHash)) {
  console.log("✓ Server seed hash verified");
  
  // Generate mine positions
  const minePositions = generateMinePositions(clientSeed, serverSeed, gridSize, numMines);
  console.log(`Calculated mine positions: [${minePositions.join(', ')}]`);
  
  // Compare with on-chain result
  // If they match, the game is provably fair!
}
```

### Important Notes

- **Seed Format**: All seeds should be in hex format with `0x` prefix
- **Hash Algorithm**: Both on-chain and off-chain must use SHA256
- **Deterministic**: Same seeds always produce same results
- **Verification**: Always verify `server_seed_hash` before trusting results
- **Formula Consistency**: Off-chain verification must use identical formulas

## Testing

Run the test suite:
```bash
cargo test
```

The contract includes comprehensive unit tests that verify:
- Weighted raffle with explicit weights
- Weighted raffle with default weights (None)
- Outcome randomization functionality
- Batch processing for large lists
- Participant validation (duplicates, zero weights, empty lists)
- Slot machine reel generation with weighted items
- Maximum participant limits
- Error handling for edge cases
- All functions return expected result types
- Crash game round creation and revelation
- Mines game round creation and revelation
- Hash verification for provably fair games

## Performance & Scalability

### Maximum Participants
- **Theoretical Limit**: 1,000,000 participants
- **Recommended Batch Size**: 1,000 participants per batch
- **Gas Estimate**: ~1,000 gas units per participant
- **Processing Time**: Optimized for NEAR block time limits

### Batch Processing Benefits
- Prevents gas limit issues with large participant lists
- Maintains fairness across all batches
- Allows processing of massive participant pools
- Reduces single transaction complexity

### Optimization Strategies
- Efficient memory usage with `Vec::with_capacity()`
- Optimized random number generation
- Minimal state storage (stateless design)
- Batch processing for scalability

## Security Considerations

- **Randomness**: Uses NEAR's `env::random_seed()` for cryptographically secure randomness
- **Input Validation**: Comprehensive validation for all inputs
- **Gas Limits**: Algorithm optimized to prevent gas limit issues
- **No State**: Contract is stateless, reducing attack surface
- **Duplicate Prevention**: Winners removed from pool to prevent duplicates
- **Weight Validation**: Prevents zero weights and invalid inputs
- **Provably Fair**: Crash and Mines games use SHA256 hashing for verifiable fairness
- **Hash Verification**: Server seeds are committed via hash before reveal, preventing manipulation
- **Deterministic Results**: Same seeds always produce same results, enabling client-side verification

## Dependencies

- `near-sdk = "5.4"` - NEAR Protocol SDK
- `rand = "0.8.5"` - Random number generation
- `rand_chacha = "0.3"` - ChaCha8 RNG for deterministic randomness
- `sha2 = "0.10"` - SHA256 hashing for provably fair games
- `hex = "0.4"` - Hex encoding/decoding for seed handling
- `serde = "1.0"` - Serialization support for JSON responses

## Node.js API Setup

To set up the Node.js API endpoints:

1. **Install Dependencies:**
```bash
npm install near-api-js express cors
```

2. **Configure Environment:**
```bash
# Set your NEAR account and contract details
export NEAR_ACCOUNT_ID="your-account.testnet"
export CONTRACT_ID="your-contract.testnet"
export NODE_ENV="production"
```

3. **Run the API Server:**
```bash
node endpoint-example.js
```

4. **Test Endpoints:**
```bash
# Test raffle endpoint
curl -X POST http://localhost:3000/api/raffle \
  -H "Content-Type: application/json" \
  -d '{"participants": [{"wallet": "alice.near", "weight": 5}], "winners": 1, "contractId": "your-contract.testnet"}'

# Test outcome endpoint
curl -X POST http://localhost:3000/api/outcome \
  -H "Content-Type: application/json" \
  -d '{"outcomes": ["Yes", "No", "Maybe"], "contractId": "your-contract.testnet"}'
```

## License

This project is open source. Please check the license file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Submit a pull request

## Support

For questions or issues, please open an issue on the repository or contact the development team.