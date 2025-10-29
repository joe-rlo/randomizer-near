# Game Randomizer Middleware

A comprehensive NEAR Protocol smart contract middleware for multiple game types requiring randomization. This middleware supports dice games, card games, lotteries, raffles, and custom randomization scenarios with optional weights and batch processing.

## Overview

The Game Randomizer Middleware implements multiple randomization systems for various game types:

- **🎲 Dice Games**: Roll multiple dice with custom sides
- **🃏 Card Games**: Draw cards from standard 52-card deck
- **🎰 Lotteries**: Weighted participant selection with optional weights
- **🎯 Random Outcomes**: Select from predefined outcomes (Yes/No/Maybe, etc.)
- **📦 Batch Processing**: Handle large participant lists efficiently
- **⚙️ Game Configuration**: Support for different game types and rules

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
- Maximum participant limits
- Error handling for edge cases
- All functions return expected result types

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

## Dependencies

- `near-sdk = "5.2.0"` - NEAR Protocol SDK
- `rand = "0.8.5"` - Random number generation
- `rand_chacha = "0.3"` - ChaCha8 RNG for deterministic randomness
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