# Slot Method Documentation

## Overview

The `slot` method generates slot machine reels with weighted random selection. It creates 5 reels with 3 positions each (15 total selections), where each position is randomly selected based on item weights.

## Method Signature

```rust
pub fn slot(&self, request: SlotRequest) -> SlotResult
```

## Input Structure

### SlotRequest

```rust
pub struct SlotRequest {
    pub wallet_id: String,                    // Wallet ID of the player
    pub round_id: String,                     // Round/Game ID for tracking
    pub items: HashMap<String, u32>,          // Map of item names to their weights
}
```

**Fields:**
- `wallet_id`: The NEAR wallet address of the player (e.g., "tg.near")
- `round_id`: A unique identifier for the round/game (e.g., "dgn_124")
- `items`: A map where keys are item names (strings) and values are their weights (u32)

## Output Structure

### SlotResult

```rust
pub struct SlotResult {
    pub wallet_id: String,                    // Wallet ID of the player
    pub round_id: String,                     // Round/Game ID
    pub reels: Vec<Vec<String>>,              // Array of 5 reels, each with 3 positions
    pub total_weight: u32,                    // Sum of all item weights
    pub total_items: u32,                     // Number of unique items
}
```

**Fields:**
- `wallet_id`: Echoes back the provided wallet ID
- `round_id`: Echoes back the provided round ID
- `reels`: An array of 5 arrays, each containing 3 item names (strings)
- `total_weight`: The sum of all item weights in the input
- `total_items`: The count of unique items in the input

## How Weighted Selection Works

The method uses a cumulative weight selection algorithm:

1. **Calculate Total Weight**: Sum all item weights
2. **Generate Random Number**: Create a random number between 0 and total weight
3. **Select Item**: Find the item whose cumulative weight exceeds the random number
4. **Repeat**: Each of the 15 positions (5 reels × 3 positions) is independently selected

**Probability Formula:**
```
Probability(item) = item_weight / total_weight
```

**Example:**
- If "HEART" has weight 10 and total weight is 81
- Probability of "HEART" per position = 10/81 ≈ 12.3%
- If "WILD" has weight 1 and total weight is 81
- Probability of "WILD" per position = 1/81 ≈ 1.2%

## Validation

The method validates:
- ✅ Items map is not empty
- ✅ All item weights are greater than 0
- ❌ Panics with error message if validation fails

## Example Usage

### Rust Code Example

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
```

### Expected Output

```json
{
  "wallet_id": "tg.near",
  "round_id": "dgn_124",
  "reels": [
    ["GRAPES", "HEART", "HEART"],
    ["LUCKY_7", "CROWN", "ROCK_ON"],
    ["LUCKY_7", "WILD", "WILD"],
    ["WILD", "BLAST", "LUCKY_7"],
    ["SCROLL", "HEART", "SCROLL"]
  ],
  "total_weight": 81,
  "total_items": 13
}
```

## NEAR CLI Command

### Basic Usage

```bash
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

### Using the Test Script

A test script is provided at `test_slot.sh`:

```bash
./test_slot.sh degenarena.near
```

## Important Notes

1. **Request Wrapper**: When calling via NEAR CLI, the parameters must be wrapped in a `request` field
2. **Fixed Structure**: Always returns exactly 5 reels with 3 positions each (15 total selections)
3. **Independent Selection**: Each position is selected independently, so duplicates within a reel are possible
4. **Weight Requirements**: All weights must be greater than 0
5. **Non-Empty Items**: The items map cannot be empty
6. **Cryptographically Secure**: Uses NEAR's `env::random_seed()` for fair randomization

## Use Cases

- 🎰 **Slot Machine Games**: Classic slot machine mechanics
- 🎁 **Loot Boxes**: Weighted random item rewards
- 🎮 **Game Rewards**: Random item generation for games
- 🎲 **Casino Games**: Various casino-style random selection
- 🎯 **Weighted Randomization**: Any scenario requiring weighted random selection

## Gas Costs

The method is optimized for gas efficiency:
- Single random seed generation
- Efficient HashMap iteration
- Minimal allocations
- Estimated gas cost: ~50-100 TGas depending on number of items

## Error Handling

The method will panic with descriptive error messages:
- `"Items map cannot be empty"` - If no items are provided
- `"Item {item_name} has zero weight"` - If any item has weight 0

## Testing

Run the slot method tests:

```bash
cargo test test_slot --lib
```

The test verifies:
- Correct reel structure (5 reels, 3 positions each)
- All selected items are from the input items map
- Total weight calculation is correct
- Total items count is correct



