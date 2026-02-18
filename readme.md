# Game Randomizer Middleware (Contest Contract)

Provably-fair randomness utilities for raffles, outcome picks, dice, cards, weighted slots, and seed-verified crash/mines style games. This README reflects the current on-chain API in `src/lib.rs`.

## State & Data Structures

```rust
// Persistent state
crash_rounds: HashMap<String, MoonshotRound>
mines_rounds: HashMap<String, ItGoesBoomRound>

// Core types
Participant { wallet: String, weight: Option<u32> }
RaffleResult { winners: Vec<String>, total_participants: u32, total_weight: u32 }
FlipDatResult { selected_outcome: String, total_outcomes: u32 }
DiceResult { dice_values: Vec<u32>, total: u32, sides: u32 }
CardResult { drawn_cards: Vec<String>, remaining_cards: u32, deck_size: u32 }

SpinLine { id: u32, path: Vec<u8>, weight: u32 }
SpinNWinRequest { wallet_id: String, round_id: String, items: HashMap<String, u32>, lines: Option<Vec<SpinLine>> }
SpinNWinResult { wallet_id: String, round_id: String, reels: Vec<Vec<String>>, total_weight: u32, total_items: u32 }

// Crash (Moonshot)
MoonshotRoundStart { round_id, client_seed, server_seed_hash }
MoonshotRoundReveal { round_id, server_seed }
MoonshotRoundResult { round_id, server_seed, crash_point }

// Mines (ItGoesBoom)
ItGoesBoomRoundStart { round_id, client_seed, server_seed_hash, grid_size, num_mines }
ItGoesBoomRoundReveal { round_id, server_seed }
ItGoesBoomRoundResult { round_id, server_seed, mine_positions, grid_size, num_mines }
```

## Public Methods

- `new()` — init empty state.
- `migrate()` — init-ignore-state helper; creates empty crash/mines maps for upgrades from the empty-state version.

### Raffles & Outcomes
- `weighted_raffle(participants, winners) -> RaffleResult`  
  - Defaults missing weights to 1; winners removed to avoid duplicates; panics if `participants.is_empty()` or `winners` exceeds count.
- `batch_weighted_raffle(participants, winners_per_batch, batch_size) -> Vec<RaffleResult>`  
  - Splits participants into batches of `batch_size`; each batch draws up to `winners_per_batch` (or the batch length).
- `flip_dat(outcomes) -> FlipDatResult`  
  - Uniform pick from `outcomes`; panics if empty.
- `daily_spin(outcomes) -> FlipDatResult`  
  - Same as `flip_dat`; kept for semantic clarity in “daily spin” UX.

### Dice, Cards, Slots
- `roll_dice(num_dice, sides) -> DiceResult`  
  - Validates `num_dice > 0`, `sides > 0`, `num_dice <= 100`; uses `env::random_seed`.
- `draw_cards(num_cards) -> CardResult`  
  - Draws without replacement from a standard 52-card deck; validates `0 < num_cards <= 52`.
- `spin_n_win(request: SpinNWinRequest) -> SpinNWinResult`  
  - Weighted reels (5 reels x 3 rows). Validates non-empty items and weights > 0. Optional `lines` allows weighted paylines; logic avoids 3-in-a-row collisions when lines are provided.

### Provably-Fair Crash (Moonshot)
- `start_moonshot_round(request: MoonshotRoundStart) -> MoonshotRoundStart`  
  - Stores `client_seed` and `server_seed_hash`; rejects duplicate `round_id`.
- `reveal_moonshot_round(reveal: MoonshotRoundReveal) -> MoonshotRoundResult`  
  - Verifies `sha256(server_seed)` matches stored hash, then computes crash point from combined seeds; rejects double-reveal. Distribution is low-biased with instant-bust possible (floor 0.01) and capped at 25.0, using a power skew to give the house modest edge.

### Provably-Fair Mines (ItGoesBoom)
- `start_it_goes_boom_round(request: ItGoesBoomRoundStart) -> ItGoesBoomRoundStart`  
  - Validates `grid_size > 0`, `num_mines > 0`, `num_mines < grid_size`, `grid_size <= 100`; rejects duplicate `round_id`.
- `reveal_it_goes_boom_round(reveal: ItGoesBoomRoundReveal) -> ItGoesBoomRoundResult`  
  - Verifies `sha256(server_seed)` matches stored hash, then generates deterministic mine positions; rejects double-reveal.

### Views / Helpers
- `get_game_config(game_type: GameType) -> GameConfig` — returns limits and flags per game type.
- `get_max_participants() -> u32` — constant 1_000_000 recommendation.
- `validate_participants(participants) -> bool` — rejects empty lists, duplicates, or zero weights.

## CLI Examples (testnet)

Replace `randomizer.testnet` with your account.

```bash
# Raffle
near view randomizer.testnet weighted_raffle '{"participants":[{"wallet":"alice.near","weight":5},{"wallet":"bob.near","weight":1}],"winners":1}'

# Outcome / daily spin
near view randomizer.testnet flip_dat '{"outcomes":["Yes","No","Maybe"]}'
near view randomizer.testnet daily_spin '{"outcomes":["Chest","Key","Gem"]}'

# Batch raffle
near view randomizer.testnet batch_weighted_raffle '{"participants":[{"wallet":"a.near"},{"wallet":"b.near"},{"wallet":"c.near"}],"winners_per_batch":1,"batch_size":2}'

# Dice and cards
near view randomizer.testnet roll_dice '{"num_dice":3,"sides":6}'
near view randomizer.testnet draw_cards '{"num_cards":5}'

# Slots
near view randomizer.testnet spin_n_win '{
  "request": {
    "wallet_id": "player.near",
    "round_id": "round_001",
    "items": {"WILD":1,"HEART":10,"STAR":5},
    "lines": [{"id":1,"path":[0,1,2,1,0],"weight":3}]
  }
}'

# Crash (Moonshot)
near call randomizer.testnet start_moonshot_round '{
  "request": {"round_id":"r1","client_seed":"0xabc","server_seed_hash":"0xhash"}
}' --accountId your-account.testnet
near call randomizer.testnet reveal_moonshot_round '{
  "reveal": {"round_id":"r1","server_seed":"0xactualserverseed"}
}' --accountId your-account.testnet

# Mines (ItGoesBoom)
near call randomizer.testnet start_it_goes_boom_round '{
  "request": {"round_id":"m1","client_seed":"0xabc","server_seed_hash":"0xhash","grid_size":25,"num_mines":5}
}' --accountId your-account.testnet
near call randomizer.testnet reveal_it_goes_boom_round '{
  "reveal": {"round_id":"m1","server_seed":"0xactualserverseed"}
}' --accountId your-account.testnet

# Views
near view randomizer.testnet get_game_config '{"game_type":"Raffle"}'
near view randomizer.testnet get_max_participants '{}'
near view randomizer.testnet validate_participants '{"participants":[{"wallet":"alice.near","weight":1},{"wallet":"bob.near","weight":2}]}'
```

## Provable Fairness Notes
- For Moonshot and ItGoesBoom, store `server_seed_hash = sha256(server_seed)` off-chain. Users provide `client_seed`; you start the round with `server_seed_hash`, and later reveal `server_seed`. The contract recomputes the hash to prevent tampering.
- Crash point is derived from `sha256(server_seed + client_seed)` into the 1.00–10.00 range.
- Mine positions are derived from the same combined seeds with deterministic hashing; order is sorted before returning.

## Validation & Limits
- Panics on empty participant/outcome lists or invalid bounds (dice/cards/slots/mines).
- Batch raffle caps per batch by `winners_per_batch` and chunk size you provide.
- Slots require all item weights > 0; optional `lines` lets you bias paylines.
- Mines enforces `num_mines < grid_size` and `grid_size <= 100`.

## Testing

Run unit tests:
```bash
cargo test
```

## Migration

Use `migrate()` once after upgrading from the initial empty-state deployment to seed the new `crash_rounds` and `mines_rounds` maps. It does not alter any other state.

