// Example implementations for storage optimization

// ============================================================================
// SOLUTION 1: Delete Rounds After Reveal (RECOMMENDED - Easiest & Most Impact)
// ============================================================================

// Modified reveal_moonshot_round - DELETE after reveal
pub fn reveal_moonshot_round(&mut self, reveal: MoonshotRoundReveal) -> MoonshotRoundResult {
    let round_id = reveal.round_id.clone();
    
    // Retrieve round
    let round = self.crash_rounds.get(&round_id)
        .ok_or_else(|| env::panic_str("Round not found"))
        .unwrap()
        .clone();

    // Check if already revealed
    if round.crash_point.is_some() {
        env::panic_str("Round already revealed");
    }

    // Verify server_seed hash matches
    let provided_hash = Self::sha256_hash_hex(&reveal.server_seed);
    if provided_hash != round.server_seed_hash {
        env::panic_str("Server seed hash mismatch");
    }

    // Calculate crash point
    let crash_point = Self::calculate_crash_point(&round.client_seed, &reveal.server_seed);

    // DELETE the round instead of updating it - saves storage!
    self.crash_rounds.remove(&round_id);

    MoonshotRoundResult {
        round_id,
        server_seed: reveal.server_seed,
        crash_point,
    }
}

// Modified reveal_it_goes_boom_round - DELETE after reveal
pub fn reveal_it_goes_boom_round(&mut self, reveal: ItGoesBoomRoundReveal) -> ItGoesBoomRoundResult {
    let round_id = reveal.round_id.clone();
    
    // Retrieve round
    let round = self.mines_rounds.get(&round_id)
        .ok_or_else(|| env::panic_str("Round not found"))
        .unwrap()
        .clone();

    // Check if already revealed
    if round.mine_positions.is_some() {
        env::panic_str("Round already revealed");
    }

    // Verify server_seed hash matches
    let provided_hash = Self::sha256_hash_hex(&reveal.server_seed);
    if provided_hash != round.server_seed_hash {
        env::panic_str("Server seed hash mismatch");
    }

    // Extract values before moving round
    let grid_size = round.grid_size;
    let num_mines = round.num_mines;

    // Generate mine positions
    let mine_positions = Self::generate_mine_positions(
        &round.client_seed,
        &reveal.server_seed,
        grid_size,
        num_mines,
    );

    // DELETE the round instead of updating it - saves storage!
    self.mines_rounds.remove(&round_id);

    ItGoesBoomRoundResult {
        round_id,
        server_seed: reveal.server_seed,
        mine_positions,
        grid_size,
        num_mines,
    }
}

// ============================================================================
// SOLUTION 2: Use LookupMap Instead of HashMap
// ============================================================================

// Updated imports
use near_sdk::collections::LookupMap;

// Updated Contract struct
#[near(contract_state)]
#[derive(Default)]
pub struct Contract {
    crash_rounds: LookupMap<String, MoonshotRound>,
    mines_rounds: LookupMap<String, ItGoesBoomRound>,
}

// Updated new() function
#[init]
pub fn new() -> Self {
    Self {
        crash_rounds: LookupMap::new(b"crash_rounds".to_vec()),
        mines_rounds: LookupMap::new(b"mines_rounds".to_vec()),
    }
}

// Migration function to convert HashMap to LookupMap
#[init(ignore_state)]
pub fn migrate() -> Self {
    // If migrating from HashMap, you'd need to read old state and convert
    // For new deployments, just create empty LookupMaps
    Self {
        crash_rounds: LookupMap::new(b"crash_rounds".to_vec()),
        mines_rounds: LookupMap::new(b"mines_rounds".to_vec()),
    }
}

// Usage remains mostly the same:
// - get() works: self.crash_rounds.get(&id)
// - insert() works: self.crash_rounds.insert(&id, round)
// - remove() works: self.crash_rounds.remove(&id)
// - contains_key() works: self.crash_rounds.contains_key(&id)

// ============================================================================
// SOLUTION 3: Remove round_id from Struct (Store Only in Key)
// ============================================================================

// Updated MoonshotRound - remove round_id field
#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct MoonshotRound {
    // REMOVED: pub round_id: String,  // Already stored as HashMap key!
    pub client_seed: String,
    pub server_seed_hash: String,
    pub server_seed: Option<String>,
    pub crash_point: Option<f64>,
}

// Updated ItGoesBoomRound - remove round_id field
#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct ItGoesBoomRound {
    // REMOVED: pub round_id: String,  // Already stored as HashMap key!
    pub client_seed: String,
    pub server_seed_hash: String,
    pub grid_size: u32,
    pub num_mines: u32,
    pub server_seed: Option<String>,
    pub mine_positions: Option<Vec<u32>>,
}

// Updated start_moonshot_round - don't store round_id in struct
pub fn start_moonshot_round(&mut self, request: MoonshotRoundStart) -> MoonshotRoundStart {
    let id = request.round_id.clone();

    if self.crash_rounds.contains_key(&id) {
        env::panic_str("Round ID already exists");
    }

    if request.client_seed.is_empty() {
        env::panic_str("Client seed cannot be empty");
    }
    if request.server_seed_hash.is_empty() {
        env::panic_str("Server seed hash cannot be empty");
    }

    // Don't store round_id in the struct - it's the key!
    let round = MoonshotRound {
        // round_id removed
        client_seed: request.client_seed.clone(),
        server_seed_hash: request.server_seed_hash.clone(),
        server_seed: None,
        crash_point: None,
    };
    self.crash_rounds.insert(&id, round);

    MoonshotRoundStart {
        round_id: id,
        client_seed: request.client_seed,
        server_seed_hash: request.server_seed_hash,
    }
}

// ============================================================================
// SOLUTION 4: Optional - Add Cleanup Function (if keeping rounds)
// ============================================================================

use near_sdk::Timestamp;

// Add timestamp to rounds
#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct MoonshotRound {
    pub client_seed: String,
    pub server_seed_hash: String,
    pub server_seed: Option<String>,
    pub crash_point: Option<f64>,
    pub created_at: Timestamp,  // NEW
}

// Cleanup function (requires HashMap, not LookupMap, for iteration)
pub fn cleanup_old_moonshot_rounds(&mut self, max_age_seconds: u64) -> u32 {
    let now = env::block_timestamp();
    let max_age_nanos = max_age_seconds * 1_000_000_000;
    
    let mut removed = 0;
    let mut to_remove = Vec::new();
    
    // Collect rounds to remove (can't mutate while iterating)
    for (round_id, round) in self.crash_rounds.iter() {
        if let Some(created_at) = round.created_at {
            if now - created_at > max_age_nanos {
                to_remove.push(round_id.clone());
            }
        }
    }
    
    // Remove old rounds
    for round_id in to_remove {
        self.crash_rounds.remove(&round_id);
        removed += 1;
    }
    
    removed
}

// ============================================================================
// COMBINED SOLUTION: Best Practice Implementation
// ============================================================================

// Recommended: Solution 1 (delete after reveal) + Solution 2 (LookupMap)
// This gives you:
// - ~90% reduction from deleting after reveal
// - ~30-40% reduction from LookupMap on remaining storage
// - Total: ~95%+ storage cost reduction

// Implementation steps:
// 1. Change HashMap → LookupMap (Solution 2)
// 2. Remove round_id from structs (Solution 3) - optional but recommended
// 3. Delete rounds after reveal (Solution 1) - CRITICAL for cost reduction
// 4. Add migration function if needed
