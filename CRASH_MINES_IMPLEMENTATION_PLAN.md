# Crash and Mines Games Implementation Plan

## Overview

This document details the implementation plan for adding two new provably fair game endpoints: **Crash** and **Mines**. Both games use a client seed + server seed approach for generating verifiable random outcomes.

## Architecture

### Core Principles

1. **Provably Fair**: All randomness is generated from client_seed + server_seed combinations
2. **Two-Phase Process**: 
   - Phase 1: Start round (commit to server_seed via hash)
   - Phase 2: Reveal round (reveal server_seed and calculate result)
3. **On-Chain Verification**: Results can be verified on-chain after reveal
4. **Consistency**: Same hash and calculation formulas used on-chain and off-chain

## Crash Game

### Game Flow

1. **Start Round** (`start_crash_round`)
   - Generate random server_seed (32 bytes)
   - Calculate server_seed_hash = SHA256(server_seed)
   - Generate random client_seed
   - Store round data with round_id
   - Return: round_id, client_seed, server_seed_hash

2. **Reveal Round** (`reveal_crash_round`)
   - Retrieve round by round_id
   - Verify server_seed matches stored server_seed_hash
   - Calculate crash_point using client_seed + server_seed
   - Return: server_seed, crash_point

### Crash Point Calculation Formula

```
1. Combine seeds: combined = server_seed + client_seed (concatenation)
2. Hash: hash = SHA256(combined)
3. Extract first 8 bytes (64 bits) as u64
4. Convert to float: value = (hash_bytes as u64) / (2^64)
5. Calculate crash point: crash_point = max(1.00, 1 / (1 - value))
```

**Note**: The formula ensures crash_point >= 1.00. Common implementations use:
- `crash_point = floor((2^52 - hash_value) / (2^32)) / 100` + 1.00
- Or: `crash_point = 1 + (hash_value % max_multiplier) / precision`

We'll use a standard provably fair formula:
```
hash_value = first 52 bits of SHA256(server_seed + client_seed)
crash_point = 1 + (hash_value % 1000000) / 100000.0
This gives crash_point in range [1.00, 10.00]
```

## Mines Game

### Game Flow

1. **Start Round** (`start_mines_round`)
   - Generate random server_seed (32 bytes)
   - Calculate server_seed_hash = SHA256(server_seed)
   - Generate random client_seed
   - Store round data with round_id, grid_size, num_mines
   - Return: round_id, client_seed, server_seed_hash

2. **Reveal Round** (`reveal_mines_round`)
   - Retrieve round by round_id
   - Verify server_seed matches stored server_seed_hash
   - Generate mine positions using client_seed + server_seed
   - Return: server_seed, mine_positions (array of grid indices)

### Mines Table Generation Formula

```
1. Combine seeds: combined = server_seed + client_seed
2. Hash: hash = SHA256(combined)
3. Generate positions:
   - Create array of all grid positions [0..grid_size-1]
   - Use hash to deterministically shuffle/select num_mines positions
   - Use Fisher-Yates shuffle with hash as seed source
```

**Algorithm**:
```
positions = [0, 1, 2, ..., grid_size-1]
mine_positions = []
hash_bytes = SHA256(server_seed + client_seed)

for i in 0..num_mines:
    remaining = grid_size - i
    hash_index = (hash_bytes[i % 32] as usize) % remaining
    selected = positions[hash_index]
    mine_positions.push(selected)
    positions.swap_remove(hash_index)
    // Use next hash bytes for next iteration
```

## Data Structures

### Crash Game Structures

```rust
#[near(serializers = [borsh, json])]
pub struct CrashRoundStart {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
}

#[near(serializers = [borsh, json])]
pub struct CrashRoundReveal {
    pub round_id: String,
    pub server_seed: String,
}

#[near(serializers = [borsh, json])]
pub struct CrashRoundResult {
    pub round_id: String,
    pub server_seed: String,
    pub crash_point: f64,
}

#[near(serializers = [borsh, json])]
pub struct CrashRound {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
    pub server_seed: Option<String>,  // None until revealed
    pub crash_point: Option<f64>,     // None until revealed
}
```

### Mines Game Structures

```rust
#[near(serializers = [borsh, json])]
pub struct MinesRoundStart {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
    pub grid_size: u32,      // e.g., 25 for 5x5 grid
    pub num_mines: u32,      // number of mines to place
}

#[near(serializers = [borsh, json])]
pub struct MinesRoundReveal {
    pub round_id: String,
    pub server_seed: String,
}

#[near(serializers = [borsh, json])]
pub struct MinesRoundResult {
    pub round_id: String,
    pub server_seed: String,
    pub mine_positions: Vec<u32>,  // grid indices where mines are placed
    pub grid_size: u32,
    pub num_mines: u32,
}

#[near(serializers = [borsh, json])]
pub struct MinesRound {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
    pub grid_size: u32,
    pub num_mines: u32,
    pub server_seed: Option<String>,      // None until revealed
    pub mine_positions: Option<Vec<u32>>, // None until revealed
}
```

## Storage

Add to Contract struct:
```rust
#[near(contract_state)]
pub struct Contract {
    crash_rounds: HashMap<String, CrashRound>,
    mines_rounds: HashMap<String, MinesRound>,
}
```

## Hash Generation Functions

### SHA256 Hash Function
```rust
use sha2::{Sha256, Digest};

fn sha256_hash(input: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(input);
    hasher.finalize().into()
}

fn sha256_hash_hex(input: &str) -> String {
    let bytes = input.as_bytes();
    let hash = sha256_hash(bytes);
    format!("0x{}", hex::encode(hash))
}
```

### Seed Generation
```rust
fn generate_seed() -> String {
    let seed: [u8; 32] = env::random_seed().try_into().unwrap();
    format!("0x{}", hex::encode(seed))
}
```

## Implementation Details

### Crash Point Calculation

```rust
fn calculate_crash_point(client_seed: &str, server_seed: &str) -> f64 {
    // Combine seeds
    let combined = format!("{}{}", server_seed, client_seed);
    let combined_bytes = combined.as_bytes();
    
    // Hash
    let hash = sha256_hash(combined_bytes);
    
    // Extract first 8 bytes as u64
    let hash_value = u64::from_be_bytes([
        hash[0], hash[1], hash[2], hash[3],
        hash[4], hash[5], hash[6], hash[7],
    ]);
    
    // Calculate crash point: 1.00 to 10.00 range
    // Using modulo to get value in range [0, 900000]
    let multiplier = (hash_value % 900000) as f64;
    let crash_point = 1.0 + (multiplier / 100000.0);
    
    crash_point
}
```

### Mines Position Generation

```rust
fn generate_mine_positions(
    client_seed: &str, 
    server_seed: &str, 
    grid_size: u32, 
    num_mines: u32
) -> Vec<u32> {
    // Combine seeds
    let combined = format!("{}{}", server_seed, client_seed);
    let combined_bytes = combined.as_bytes();
    
    // Hash
    let hash = sha256_hash(combined_bytes);
    
    // Create position array
    let mut positions: Vec<u32> = (0..grid_size).collect();
    let mut mine_positions = Vec::new();
    
    // Generate multiple hashes if needed
    let mut hash_index = 0;
    let mut hash_chain = hash.to_vec();
    
    for i in 0..num_mines {
        if hash_index >= hash_chain.len() {
            // Generate next hash in chain
            let mut hasher = Sha256::new();
            hasher.update(&hash_chain);
            hash_chain = hasher.finalize().to_vec();
            hash_index = 0;
        }
        
        let remaining = (grid_size - i) as usize;
        let selected_index = (hash_chain[hash_index] as usize) % remaining;
        
        let selected = positions.swap_remove(selected_index);
        mine_positions.push(selected);
        
        hash_index += 1;
    }
    
    mine_positions.sort();
    mine_positions
}
```

## Endpoints

### 1. start_crash_round
- **Input**: None (or optional round_id)
- **Output**: `CrashRoundStart`
- **Logic**:
  1. Generate server_seed
  2. Calculate server_seed_hash
  3. Generate client_seed
  4. Generate round_id if not provided
  5. Store round
  6. Return round data

### 2. reveal_crash_round
- **Input**: `CrashRoundReveal`
- **Output**: `CrashRoundResult`
- **Logic**:
  1. Retrieve round
  2. Verify server_seed hash matches
  3. Calculate crash_point
  4. Update round with revealed data
  5. Return result

### 3. start_mines_round
- **Input**: `MinesRoundStart` (with grid_size and num_mines)
- **Output**: `MinesRoundStart` (echo back with generated seeds)
- **Logic**:
  1. Validate grid_size and num_mines
  2. Generate server_seed
  3. Calculate server_seed_hash
  4. Generate client_seed if not provided
  5. Store round
  6. Return round data

### 4. reveal_mines_round
- **Input**: `MinesRoundReveal`
- **Output**: `MinesRoundResult`
- **Logic**:
  1. Retrieve round
  2. Verify server_seed hash matches
  3. Generate mine positions
  4. Update round with revealed data
  5. Return result

## Error Handling

- Round not found
- Round already revealed
- Invalid server_seed (hash mismatch)
- Invalid grid_size or num_mines (num_mines >= grid_size)
- Invalid round_id format

## Testing Considerations

1. **Hash Verification**: Test that server_seed_hash matches SHA256(server_seed)
2. **Deterministic Results**: Same seeds should produce same crash_point/mine_positions
3. **Crash Point Range**: Verify crash_point is in expected range [1.00, 10.00]
4. **Mine Positions**: Verify all positions are unique and within grid bounds
5. **Round Lifecycle**: Test start -> reveal flow

## Dependencies

Add to `Cargo.toml`:
```toml
sha2 = "0.10"
hex = "0.4"
```

## Consistency with Off-Chain

**Critical**: The hash generation and calculation formulas MUST match exactly between:
- On-chain (this contract)
- Off-chain (backend API)

Both should use:
- Same SHA256 implementation
- Same seed combination method (server_seed + client_seed)
- Same crash point calculation formula
- Same mine position generation algorithm

