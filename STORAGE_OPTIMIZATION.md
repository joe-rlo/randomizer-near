# Storage Cost Optimization Solutions

## Problem
Transaction fees around 0.002 NEAR per game due to permanent storage of rounds in `HashMap<String, MoonshotRound>` and `HashMap<String, ItGoesBoomRound>`.

## Solutions (Ranked by Impact)

### Solution 1: Delete Rounds After Reveal ⭐ RECOMMENDED
**Impact: ~90% storage reduction**

Once a round is revealed, delete it immediately since:
- The result is returned to the caller
- Provable fairness is maintained (hash verification happens before deletion)
- Historical data can be stored off-chain if needed

**Implementation:**
- Remove `self.crash_rounds.insert()` after reveal
- Add `self.crash_rounds.remove(&round_id)` after calculating result
- Same for mines rounds

**Pros:**
- Largest storage savings
- No breaking changes
- Simple to implement

**Cons:**
- No on-chain history (can be stored off-chain)

---

### Solution 2: Use LookupMap Instead of HashMap
**Impact: ~30-40% storage reduction**

`LookupMap` doesn't store keys, only values. Since round_id is duplicated (as key and in struct), this saves space.

**Implementation:**
```rust
use near_sdk::collections::LookupMap;

pub struct Contract {
    crash_rounds: LookupMap<String, MoonshotRound>,
    mines_rounds: LookupMap<String, ItGoesBoomRound>,
}
```

**Pros:**
- Significant storage reduction
- Keys still accessible via `get()`

**Cons:**
- Requires migration
- Can't iterate over all rounds (but you probably don't need to)

---

### Solution 3: Remove Redundant Fields
**Impact: ~20% storage reduction**

Don't store `round_id` inside the struct since it's already the HashMap key.

**Implementation:**
```rust
pub struct MoonshotRound {
    // Remove: pub round_id: String,  // Already the key!
    pub client_seed: String,
    pub server_seed_hash: String,
    pub server_seed: Option<String>,
    pub crash_point: Option<f64>,
}
```

**Pros:**
- Easy to implement
- No breaking changes if done carefully

**Cons:**
- Requires updating all struct usages

---

### Solution 4: Add Cleanup Function with Time-Based Expiration
**Impact: Variable, but prevents unbounded growth**

Add timestamp to rounds and allow cleanup of old rounds.

**Implementation:**
```rust
use near_sdk::Timestamp;

pub struct MoonshotRound {
    // ... existing fields ...
    pub created_at: Timestamp,
}

pub fn cleanup_old_rounds(&mut self, max_age_nanos: u64) {
    let now = env::block_timestamp();
    // Remove rounds older than max_age_nanos
    // Note: Requires iteration, which LookupMap doesn't support
}
```

**Pros:**
- Prevents unbounded storage growth
- Can keep recent rounds for verification

**Cons:**
- Requires HashMap (not LookupMap) for iteration
- More complex implementation

---

### Solution 5: Compress Seed Storage
**Impact: ~10-15% storage reduction**

Store seeds as bytes instead of hex strings, or use shorter representations.

**Implementation:**
```rust
// Instead of: "0xabc123..." (66 bytes for 32-byte hash)
// Store as: Vec<u8> (32 bytes) or use base64 encoding
```

**Pros:**
- Reduces string overhead
- Still readable if needed

**Cons:**
- Requires serialization changes
- May complicate debugging

---

### Solution 6: Charge Storage Deposit
**Impact: Cost recovery, not reduction**

Make users pay storage deposit upfront, refund on deletion.

**Implementation:**
```rust
use near_sdk::AccountId;

pub fn start_moonshot_round(&mut self, request: MoonshotRoundStart) -> MoonshotRoundStart {
    // Calculate storage cost
    let storage_cost = env::storage_byte_cost() * estimated_size;
    // Require deposit or charge fee
    // ...
}
```

**Pros:**
- Recovers storage costs
- Aligns incentives

**Cons:**
- Doesn't reduce actual storage
- Adds complexity

---

## Recommended Approach

**Combine Solutions 1 + 2 + 3** for maximum impact:

1. **Delete rounds after reveal** (Solution 1) - eliminates ~90% of storage
2. **Switch to LookupMap** (Solution 2) - reduces remaining storage by 30-40%
3. **Remove round_id from struct** (Solution 3) - additional 20% reduction

**Total expected reduction: ~95%+ of storage costs**

---

## Migration Considerations

- Solution 1 (delete after reveal): No migration needed, just code changes
- Solution 2 (LookupMap): Requires migration function to convert HashMap → LookupMap
- Solution 3 (remove round_id): Requires migration to remove field from existing rounds

## Implementation Priority

1. **Immediate**: Solution 1 (delete after reveal) - biggest impact, easiest
2. **Short-term**: Solution 2 (LookupMap) - good savings, requires migration
3. **Optional**: Solution 3 (remove round_id) - nice to have, but less critical
