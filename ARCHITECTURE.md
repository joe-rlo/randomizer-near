# Game Randomizer Middleware - Architecture Document

## System Overview

The Game Randomizer Middleware is a comprehensive NEAR Protocol-based system that provides secure, fair, and scalable randomization services for multiple game types. The system consists of a smart contract deployed on NEAR blockchain and a Node.js API server that provides RESTful endpoints for easy integration.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                              GAME RANDOMIZER MIDDLEWARE                         │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  ┌─────────────────┐    ┌──────────────────┐    ┌─────────────────────────────┐  │
│  │   Game Client   │───▶│   API Server     │───▶│    NEAR Smart Contract     │  │
│  │   (Your Game)   │    │   (Node.js)      │    │      (Rust/WASM)           │  │
│  │                 │    │                  │    │                            │  │
│  │ • Web Apps      │    │ • Express.js     │    │ • Weighted Raffles         │  │
│  │ • Mobile Apps  │    │ • CORS Support    │    │ • Dice Rolling             │  │
│  │ • Desktop Apps │    │ • Input Validation│   │ • Card Drawing             │  │
│  │ • Backend APIs  │    │ • Error Handling │   │ • Outcome Randomization   │  │
│  └─────────────────┘    └──────────────────┘    │ • Batch Processing        │  │
│           │                        │              │ • Game Configuration     │  │
│           │                        │              │ • Participant Validation │  │
│           │                        │              └─────────────────────────────┘  │
│           │                        │                        │                    │
│           │                        │                        ▼                    │
│           │                        │              ┌─────────────────────────────┐  │
│           │                        │              │      NEAR Network          │  │
│           │                        │              │     (Blockchain)           │  │
│           │                        │              │                            │  │
│           │                        │              │ • Cryptographically Secure │  │
│           │                        │              │ • Decentralized          │  │
│           │                        │              │ • Immutable Results        │  │
│           │                        │              │ • Gas-based Execution      │  │
│           │                        │              └─────────────────────────────┘  │
│           │                        │                                             │
│           │                        ▼                                             │
│           │              ┌──────────────────┐                                   │
│           │              │   Deployment     │                                   │
│           │              │   Options        │                                   │
│           │              │                  │                                   │
│           │              │ • Docker         │                                   │
│           │              │ • Manual         │                                   │
│           │              │ • One-Command    │                                   │
│           │              └──────────────────┘                                   │
│           │                                                                     │
│           └─────────────────────────────────────────────────────────────────────┘
└─────────────────────────────────────────────────────────────────────────────────┘
```

## System Components

### 1. NEAR Smart Contract (Rust/WASM)

**Location**: `src/lib.rs`

**Core Features**:
- **Weighted Raffles**: Select winners from participant pools with optional weights
- **Dice Rolling**: Roll multiple dice with custom sides (max 100 dice, 1000 sides)
- **Card Drawing**: Draw cards from standard 52-card deck
- **Outcome Randomization**: Randomly select from predefined outcomes
- **Batch Processing**: Handle up to 1M participants efficiently
- **Game Configuration**: Support for different game types and rules
- **Participant Validation**: Comprehensive input validation

**Key Data Structures**:
```rust
pub struct Participant {
    pub wallet: String,        // NEAR wallet address
    pub weight: Option<u32>,   // Optional weight (defaults to 1)
}

pub struct RaffleResult {
    pub winners: Vec<String>,      // Selected winner addresses
    pub total_participants: u32,   // Total participants
    pub total_weight: u32,         // Total weight
}

pub enum GameType {
    Lottery, Dice, Card, Raffle, Custom
}
```

**Security Features**:
- Uses NEAR's `env::random_seed()` for cryptographically secure randomness
- Input validation for all parameters
- Gas-optimized algorithms
- Stateless design (no persistent state)
- Duplicate prevention in winner selection

### 2. Node.js API Server

**Location**: `endpoint-example.js`

**Core Features**:
- **RESTful API**: Clean HTTP endpoints for all contract functions
- **NEAR Integration**: Direct interaction with NEAR blockchain
- **Input Validation**: Server-side validation before contract calls
- **Error Handling**: Comprehensive error handling and user-friendly messages
- **CORS Support**: Cross-origin resource sharing for web applications
- **Health Checks**: System health monitoring

**API Endpoints**:
- `POST /api/raffle` - Conduct weighted raffles
- `POST /api/outcome` - Randomize outcomes
- `POST /api/batch-raffle` - Batch processing for large lists
- `POST /api/dice` - Roll dice for games
- `POST /api/cards` - Draw cards from deck
- `GET /api/game-config` - Get game configuration
- `GET /api/limits` - Get performance limits
- `GET /health` - Health check

### 3. Deployment Infrastructure

**Docker Support**:
- Multi-stage Docker build (Rust + Node.js)
- Docker Compose for orchestration
- Health checks and auto-restart
- Production-ready configuration

**Deployment Options**:
- **One-Command**: `./deploy.sh` for complete deployment
- **Docker**: Containerized deployment with `docker-compose up`
- **Manual**: Step-by-step deployment process

## Data Flow Architecture

### 1. Request Flow

```
Game Client → API Server → NEAR Contract → NEAR Network → Response
     │            │             │              │
     │            │             │              │
     ▼            ▼             ▼              ▼
┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐
│  HTTP   │  │  NEAR   │  │  Rust   │  │Blockchain│
│ Request │  │  SDK    │  │  WASM   │  │  State   │
└─────────┘  └─────────┘  └─────────┘  └─────────┘
```

### 2. Randomization Process

```
Input Validation → Random Seed Generation → Weighted Selection → Result Processing
        │                    │                        │                    │
        ▼                    ▼                        ▼                    ▼
┌─────────────┐    ┌─────────────┐        ┌─────────────┐    ┌─────────────┐
│  Validate   │    │  Generate   │        │  Calculate  │    │  Format &   │
│  Inputs     │    │  Secure     │        │  Winners    │    │  Return     │
│             │    │  Random     │        │             │    │  Results    │
└─────────────┘    └─────────────┘        └─────────────┘    └─────────────┘
```

### 3. Batch Processing Flow

```
Large Participant List → Chunk Division → Parallel Processing → Result Aggregation
         │                     │                │                    │
         ▼                     ▼                ▼                    ▼
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│  Split into │    │  Process    │    │  Execute    │    │  Combine   │
│  Batches    │    │  Each       │    │  Raffle     │    │  Results   │
│  (1000 max) │    │  Batch      │    │  Algorithm  │    │  from All  │
└─────────────┘    └─────────────┘    └─────────────┘    └─────────────┘
```

## Security Architecture

### 1. Randomness Security

- **Source**: NEAR's `env::random_seed()` provides cryptographically secure randomness
- **Algorithm**: ChaCha8RNG for deterministic, secure random number generation
- **Seed**: 32-byte seed derived from blockchain state
- **Unpredictability**: Impossible to predict or manipulate results

### 2. Input Validation

**Smart Contract Level**:
- Participant list validation (no duplicates, no zero weights)
- Parameter bounds checking (max dice, cards, participants)
- Type validation for all inputs

**API Server Level**:
- HTTP request validation
- JSON schema validation
- Parameter presence checking

### 3. Gas Optimization

- **Efficient Algorithms**: O(n) complexity for participant processing
- **Memory Management**: Pre-allocated vectors with known capacity
- **Batch Processing**: Prevents gas limit issues with large datasets
- **Stateless Design**: No persistent state reduces gas costs

## Performance Characteristics

### 1. Scalability Limits

- **Maximum Participants**: 1,000,000 per raffle
- **Recommended Batch Size**: 1,000 participants
- **Gas Usage**: ~1,000 gas units per participant
- **Processing Time**: < 2 seconds for most operations

### 2. Optimization Strategies

- **Memory Efficiency**: `Vec::with_capacity()` for pre-allocation
- **Algorithm Efficiency**: Optimized cumulative weight selection
- **Batch Processing**: Parallel processing of large datasets
- **Minimal State**: Stateless contract design

### 3. Monitoring & Health

- **Health Endpoints**: `/health` for system status
- **Performance Metrics**: Gas usage tracking
- **Error Handling**: Comprehensive error reporting
- **Logging**: Detailed operation logs

## Integration Patterns

### 1. Web Application Integration

```javascript
// Example: Dice game integration
const response = await fetch('http://localhost:3000/api/dice', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    numDice: 2,
    sides: 6,
    contractId: 'your-contract.testnet'
  })
});
const result = await response.json();
console.log('Dice roll:', result.result.dice_values);
```

### 2. Mobile Application Integration

```javascript
// Example: Raffle integration for mobile app
const participants = [
  { wallet: "user1.near", weight: 5 },
  { wallet: "user2.near", weight: 3 }
];

const raffleResponse = await fetch('http://localhost:3000/api/raffle', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    participants,
    winners: 1,
    contractId: 'your-contract.testnet'
  })
});
```

### 3. Backend Service Integration

```python
# Example: Python backend integration
import requests

def conduct_raffle(participants, winners, contract_id):
    response = requests.post('http://localhost:3000/api/raffle', json={
        'participants': participants,
        'winners': winners,
        'contractId': contract_id
    })
    return response.json()
```

## Deployment Architecture

### 1. Development Environment

```
Developer Machine
├── Rust Toolchain (Contract Development)
├── Node.js 18+ (API Development)
├── NEAR CLI (Blockchain Interaction)
└── Docker (Optional Containerization)
```

### 2. Production Environment

```
Production Server
├── Docker Container (API Server)
├── NEAR Testnet/Mainnet (Smart Contract)
├── Load Balancer (Optional)
└── Monitoring (Health Checks)
```

### 3. Scaling Architecture

```
High-Traffic Production
├── Multiple API Instances
├── Load Balancer (Nginx/AWS ALB)
├── Redis Cache (Optional)
├── CDN (CloudFlare/AWS CloudFront)
└── Monitoring (Prometheus/Grafana)
```

## Game Type Support

### 1. Lottery Systems
- **Use Case**: Token holder contests, community raffles
- **Features**: Weighted selection, multiple winners
- **Configuration**: Up to 1M participants, weight support

### 2. Dice Games
- **Use Case**: Board games, RPGs, casino games
- **Features**: Multiple dice, custom sides
- **Configuration**: Max 100 dice, 1000 sides per die

### 3. Card Games
- **Use Case**: Poker, blackjack, card-based games
- **Features**: Standard 52-card deck, unique card drawing
- **Configuration**: Up to 52 cards per draw

### 4. Random Outcomes
- **Use Case**: Decision systems, A/B testing, random events
- **Features**: Equal probability selection
- **Configuration**: Any number of outcomes

### 5. Custom Games
- **Use Case**: Specialized game mechanics
- **Features**: Flexible configuration, custom rules
- **Configuration**: Up to 1M participants, flexible weights

## Error Handling & Recovery

### 1. Contract-Level Errors
- **Input Validation**: Panic with descriptive error messages
- **Gas Limits**: Optimized algorithms prevent gas limit issues
- **State Validation**: Comprehensive participant validation

### 2. API-Level Errors
- **HTTP Status Codes**: Proper status codes (400, 500)
- **Error Messages**: User-friendly error descriptions
- **Logging**: Detailed error logging for debugging

### 3. Network-Level Errors
- **NEAR Connection**: Automatic retry mechanisms
- **Timeout Handling**: Configurable timeouts
- **Fallback**: Graceful degradation when possible

## Future Enhancements

### 1. Planned Features
- **Multi-Contract Support**: Support for multiple game contracts
- **Advanced Analytics**: Detailed performance metrics
- **Custom Random Sources**: Alternative randomness providers
- **Enhanced Security**: Additional validation layers

### 2. Scalability Improvements
- **Sharding Support**: Multi-shard processing
- **Caching Layer**: Redis-based result caching
- **API Rate Limiting**: Request throttling
- **Advanced Monitoring**: Comprehensive observability

### 3. Integration Enhancements
- **WebSocket Support**: Real-time updates
- **GraphQL API**: Flexible query interface
- **SDK Libraries**: Language-specific SDKs
- **Plugin System**: Extensible architecture

## Conclusion

The Game Randomizer Middleware provides a robust, secure, and scalable foundation for any application requiring fair randomization. The architecture ensures:

- **Security**: Cryptographically secure randomness
- **Scalability**: Handles up to 1M participants efficiently
- **Flexibility**: Supports multiple game types and use cases
- **Reliability**: Comprehensive error handling and validation
- **Performance**: Optimized for minimal gas usage and fast execution

The system is production-ready and can be deployed immediately for any game or application requiring fair, secure randomization services.
