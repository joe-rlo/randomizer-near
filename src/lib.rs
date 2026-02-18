use near_sdk;
use near_sdk::{near, env, BorshStorageKey, PanicOnDefault};
use near_sdk::collections::LookupMap;
use borsh::BorshSerialize;
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;
use sha2::{Sha256, Digest};

#[derive(BorshSerialize, BorshStorageKey)]
enum StorageKey {
    CrashRounds,
    MinesRounds,
}

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct Contract {
    crash_rounds: LookupMap<String, MoonshotRound>,
    mines_rounds: LookupMap<String, ItGoesBoomRound>,
}

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct Participant {
    pub wallet: String,
    pub weight: Option<u32>,
}

#[near(serializers = [borsh, json])]
pub struct RaffleResult {
    pub winners: Vec<String>,
    pub total_participants: u32,
    pub total_weight: u32,
}

#[near(serializers = [borsh, json])]
pub struct FlipDatResult {
    pub selected_outcome: String,
    pub total_outcomes: u32,
}

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub enum GameType {
    Lottery,
    Dice,
    Card,
    Raffle,
    Custom,
}

#[near(serializers = [borsh, json])]
pub struct GameConfig {
    pub game_type: GameType,
    pub max_participants: Option<u32>,
    pub allow_weights: bool,
    pub custom_rules: Option<HashMap<String, String>>,
}

#[near(serializers = [borsh, json])]
pub struct DiceResult {
    pub dice_values: Vec<u32>,
    pub total: u32,
    pub sides: u32,
}

#[near(serializers = [borsh, json])]
pub struct CardResult {
    pub drawn_cards: Vec<String>,
    pub remaining_cards: u32,
    pub deck_size: u32,
}

#[near(serializers = [borsh, json])]
pub struct SpinNWinRequest {
    pub wallet_id: String,
    pub round_id: String,
    pub items: HashMap<String, u32>,
    pub lines: Option<Vec<SpinLine>>,
}

#[near(serializers = [borsh, json])]
pub struct SpinNWinResult {
    pub wallet_id: String,
    pub round_id: String,
    pub reels: Vec<Vec<String>>,
    pub total_weight: u32,
    pub total_items: u32,
}

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct SpinLine {
    pub id: u32,
    pub path: Vec<u8>,
    pub weight: u32,
}

// Moonshot Game Data Structures
#[near(serializers = [borsh, json])]
pub struct MoonshotRoundStart {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
}

#[near(serializers = [borsh, json])]
pub struct MoonshotRoundReveal {
    pub round_id: String,
    pub server_seed: String,
}

#[near(serializers = [borsh, json])]
pub struct MoonshotRoundResult {
    pub round_id: String,
    pub server_seed: String,
    pub crash_point: f64,
}

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct MoonshotRound {
    // round_id removed - it's stored as the LookupMap key
    pub client_seed: String,
    pub server_seed_hash: String,
    pub server_seed: Option<String>,
    pub crash_point: Option<f64>,
}

// ItGoesBoom Game Data Structures
#[near(serializers = [borsh, json])]
pub struct ItGoesBoomRoundStart {
    pub round_id: String,
    pub client_seed: String,
    pub server_seed_hash: String,
    pub grid_size: u32,
    pub num_mines: u32,
}

#[near(serializers = [borsh, json])]
pub struct ItGoesBoomRoundReveal {
    pub round_id: String,
    pub server_seed: String,
}

#[near(serializers = [borsh, json])]
pub struct ItGoesBoomRoundResult {
    pub round_id: String,
    pub server_seed: String,
    pub mine_positions: Vec<u32>,
    pub grid_size: u32,
    pub num_mines: u32,
}

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct ItGoesBoomRound {
    // round_id removed - it's stored as the LookupMap key
    pub client_seed: String,
    pub server_seed_hash: String,
    pub grid_size: u32,
    pub num_mines: u32,
    pub server_seed: Option<String>,
    pub mine_positions: Option<Vec<u32>>,
}

#[near]
impl Contract {
    #[init]
    pub fn new() -> Self {
        Self {
            crash_rounds: LookupMap::new(StorageKey::CrashRounds),
            mines_rounds: LookupMap::new(StorageKey::MinesRounds),
        }
    }

    /// Migration function - call this ONCE after deploying the updated contract
    /// This handles the upgrade from HashMap to LookupMap for better gas efficiency
    /// Note: Old HashMap rounds will be lost - this is acceptable since:
    /// 1. They were causing gas issues anyway
    /// 2. New rounds will work with optimized LookupMap
    /// 3. The old HashMap state is incompatible with LookupMap anyway
    /// 
    /// IMPORTANT: If you get gas limit errors calling migrate(), you can skip it:
    /// - Just deploy the contract - it will work with fresh state
    /// - Old rounds will be inaccessible (but that's fine - they were causing issues)
    /// - New rounds will work immediately with ~95% less gas
    #[init(ignore_state)]
    pub fn migrate() -> Self {
        // Create fresh LookupMaps - old HashMap data is not migrated
        // ignore_state prevents reading old state, avoiding gas limit issues
        Self {
            crash_rounds: LookupMap::new(StorageKey::CrashRounds),
            mines_rounds: LookupMap::new(StorageKey::MinesRounds),
        }
    }

    // Helper function to generate a random seed as hex string
    fn generate_seed() -> String {
        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        format!("0x{}", hex::encode(seed))
    }

    // Helper function to compute SHA256 hash
    fn sha256_hash(input: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(input);
        hasher.finalize().into()
    }

    // Helper function to compute SHA256 hash from hex string and return hex
    // Hashes the hex string as UTF-8 bytes (standard for provably fair games)
    fn sha256_hash_hex(input: &str) -> String {
        // Hash the input string as UTF-8 bytes
        let hash = Self::sha256_hash(input.as_bytes());
        format!("0x{}", hex::encode(hash))
    }

    // Helper function to calculate crash point from seeds with a slight low-biased skew
    fn calculate_crash_point(client_seed: &str, server_seed: &str) -> f64 {
        // Combine seeds: server_seed + client_seed
        let combined = format!("{}{}", server_seed, client_seed);
        let combined_bytes = combined.as_bytes();

        // Hash the combined seeds
        let hash = Self::sha256_hash(combined_bytes);

        // Extract first 8 bytes as u64 and map to [0, 1)
        let hash_value = u64::from_be_bytes([
            hash[0], hash[1], hash[2], hash[3],
            hash[4], hash[5], hash[6], hash[7],
        ]);
        let u = hash_value as f64 / (u64::MAX as f64);

        // Tunables: minimum multiplier, maximum multiplier, and skew exponent (>1 biases low)
        // Instant-bust allowed by setting floor below 1.0; ceiling raised per request
        let min_mult = 0.01_f64; // <=1.0 means “instant bust” range is possible
        let max_mult = 25.0_f64; // new cap
        let skew = 2.0_f64; // 1.0 = uniform, >1 pulls distribution toward low values

        min_mult + u.powf(skew) * (max_mult - min_mult)
    }

    // Helper function to generate mine positions from seeds
    fn generate_mine_positions(
        client_seed: &str,
        server_seed: &str,
        grid_size: u32,
        num_mines: u32,
    ) -> Vec<u32> {
        // Combine seeds: server_seed + client_seed
        let combined = format!("{}{}", server_seed, client_seed);
        let combined_bytes = combined.as_bytes();
        
        // Hash the combined seeds
        let hash = Self::sha256_hash(combined_bytes);
        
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

    /// Select winners from a list of wallet addresses with optional weights
    /// If no weight is provided, defaults to weight of 1
    pub fn weighted_raffle(&self, participants: Vec<Participant>, winners: u32) -> RaffleResult {
        if participants.is_empty() {
            env::panic_str("No participants provided");
        }
        
        if participants.len() < winners as usize {
            env::panic_str("Number of winners is greater than the number of participants");
        }

        // Apply default weight of 1 to participants without weights
        let processed_participants: Vec<Participant> = participants
            .into_iter()
            .map(|p| Participant {
                wallet: p.wallet,
                weight: Some(p.weight.unwrap_or(1)),
            })
            .collect();

        let mut total_weight: u32 = processed_participants.iter().map(|p| p.weight.unwrap()).sum();
        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);
        let mut selected_winners = Vec::with_capacity(winners as usize);

        let mut remaining_participants = processed_participants;

        for _ in 0..winners {
            let winning_ticket = rng.gen_range(0..total_weight);
            let mut cumulative_weight = 0;

            let winner_index = remaining_participants
                .iter()
                .position(|p| {
                    cumulative_weight += p.weight.unwrap();
                    cumulative_weight > winning_ticket
                })
                .unwrap();

            let winner = remaining_participants.swap_remove(winner_index);
            selected_winners.push(winner.wallet);
            total_weight -= winner.weight.unwrap();
        }

        let winners_count = selected_winners.len() as u32;
        RaffleResult {
            winners: selected_winners,
            total_participants: remaining_participants.len() as u32 + winners,
            total_weight: total_weight + winners_count,
        }
    }

    /// Randomly select a single outcome from a list of possible outcomes
    /// All outcomes have equal probability
    pub fn flip_dat(&self, outcomes: Vec<String>) -> FlipDatResult {
        if outcomes.is_empty() {
            env::panic_str("No outcomes provided");
        }

        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);
        let selected_index = rng.gen_range(0..outcomes.len());
        let selected_outcome = outcomes[selected_index].clone();

        FlipDatResult {
            selected_outcome,
            total_outcomes: outcomes.len() as u32,
        }
    }

    /// Randomly select a single outcome from a list of possible outcomes
    /// Same logic as flip_dat; provided for daily spin use-cases
    pub fn daily_spin(&self, outcomes: Vec<String>) -> FlipDatResult {
        if outcomes.is_empty() {
            env::panic_str("No outcomes provided");
        }

        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);
        let selected_index = rng.gen_range(0..outcomes.len());
        let selected_outcome = outcomes[selected_index].clone();

        FlipDatResult {
            selected_outcome,
            total_outcomes: outcomes.len() as u32,
        }
    }

    /// Batch process large lists of participants by splitting into chunks
    /// Returns results for each batch
    pub fn batch_weighted_raffle(&self, participants: Vec<Participant>, winners_per_batch: u32, batch_size: u32) -> Vec<RaffleResult> {
        if participants.is_empty() {
            env::panic_str("No participants provided");
        }

        let mut results = Vec::new();
        let chunks: Vec<Vec<Participant>> = participants
            .chunks(batch_size as usize)
            .map(|chunk| chunk.to_vec())
            .collect();

        for chunk in chunks {
            let chunk_winners = if chunk.len() < winners_per_batch as usize {
                chunk.len() as u32
            } else {
                winners_per_batch
            };
            
            let result = self.weighted_raffle(chunk, chunk_winners);
            results.push(result);
        }

        results
    }

    /// Roll dice with specified number of dice and sides
    /// Returns individual dice values and total
    pub fn roll_dice(&self, num_dice: u32, sides: u32) -> DiceResult {
        if num_dice == 0 || sides == 0 {
            env::panic_str("Number of dice and sides must be greater than 0");
        }
        
        if num_dice > 100 {
            env::panic_str("Maximum 100 dice allowed per roll");
        }

        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);
        
        let mut dice_values = Vec::with_capacity(num_dice as usize);
        let mut total = 0;
        
        for _ in 0..num_dice {
            let value = rng.gen_range(1..=sides);
            dice_values.push(value);
            total += value;
        }

        DiceResult {
            dice_values,
            total,
            sides,
        }
    }

    /// Draw cards from a standard 52-card deck
    /// Returns drawn cards and remaining count
    pub fn draw_cards(&self, num_cards: u32) -> CardResult {
        if num_cards == 0 {
            env::panic_str("Number of cards to draw must be greater than 0");
        }
        
        if num_cards > 52 {
            env::panic_str("Cannot draw more than 52 cards from a standard deck");
        }

        // Create standard 52-card deck
        let suits = vec!["Hearts", "Diamonds", "Clubs", "Spades"];
        let ranks = vec!["Ace", "2", "3", "4", "5", "6", "7", "8", "9", "10", "Jack", "Queen", "King"];
        
        let mut deck: Vec<String> = Vec::with_capacity(52);
        for suit in &suits {
            for rank in &ranks {
                deck.push(format!("{} of {}", rank, suit));
            }
        }

        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);
        
        let mut drawn_cards = Vec::with_capacity(num_cards as usize);
        
        for _ in 0..num_cards {
            let index = rng.gen_range(0..deck.len());
            drawn_cards.push(deck.swap_remove(index));
        }

        CardResult {
            drawn_cards,
            remaining_cards: deck.len() as u32,
            deck_size: 52,
        }
    }

    /// Generate slot machine reels with weighted random selection
    /// Creates 5 reels with 3 positions each, selecting items based on their weights
    pub fn spin_n_win(&self, request: SpinNWinRequest) -> SpinNWinResult {
        if request.items.is_empty() {
            env::panic_str("Items map cannot be empty");
        }

        // Validate all weights are greater than 0
        for (item, weight) in &request.items {
            if *weight == 0 {
                env::panic_str(&format!("Item {} has zero weight", item));
            }
        }

        // Validate optional weighted lines input
        let provided_lines = request.lines.clone().unwrap_or_default();
        let use_weighted_lines = !provided_lines.is_empty();
        if use_weighted_lines {
            for line in &provided_lines {
                if line.weight == 0 {
                    env::panic_str("Line weight cannot be zero");
                }
                if line.path.len() != 5 {
                    env::panic_str("Each line path must contain exactly 5 entries (one per reel)");
                }
                if line.path.iter().any(|r| *r >= 3) {
                    env::panic_str("Line path entries must be 0, 1, or 2");
                }
            }
        }

        // Convert items map to vectors for weighted selection
        let items_vec: Vec<(String, u32)> = request.items.iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        
        let total_weight: u32 = items_vec.iter().map(|(_, weight)| *weight).sum();
        let total_items = items_vec.len() as u32;

        // Generate random seed
        let seed: [u8; 32] = env::random_seed().try_into().unwrap();
        let mut rng = ChaCha8Rng::from_seed(seed);

        // Helper: weighted symbol pick (does not capture rng to avoid borrow conflicts)
        let weighted_symbol_pick = |exclude: Option<&str>, rng: &mut ChaCha8Rng| -> String {
            let mut filtered: Vec<&(String, u32)> = items_vec
                .iter()
                .filter(|(s, _)| exclude.map_or(true, |ex| ex != s.as_str()))
                .collect();
            if filtered.is_empty() {
                filtered = items_vec.iter().collect();
            }

            let total: u32 = filtered.iter().map(|(_, w)| *w).sum();
            let ticket = rng.gen_range(0..total);
            let mut cumulative = 0u32;
            filtered
                .iter()
                .find_map(|(sym, w)| {
                    cumulative += *w;
                    if cumulative > ticket {
                        Some((*sym).clone())
                    } else {
                        None
                    }
                })
                .unwrap()
        };

        // Helper: weighted line pick (only used when lines provided)
        let weighted_line_pick = |lines: &[SpinLine], rng: &mut ChaCha8Rng| -> usize {
            let total: u32 = lines.iter().map(|l| l.weight).sum();
            let ticket = rng.gen_range(0..total);
            let mut cumulative = 0u32;
            lines
                .iter()
                .enumerate()
                .find_map(|(idx, line)| {
                    cumulative += line.weight;
                    if cumulative > ticket {
                        Some(idx)
                    } else {
                        None
                    }
                })
                .unwrap_or(lines.len().saturating_sub(1))
        };

        // If no weighted lines are provided, keep the legacy behavior (uniform reels only)
        if !use_weighted_lines {
            let num_reels = 5;
            let positions_per_reel = 3;
            let mut reels: Vec<Vec<String>> = Vec::with_capacity(num_reels);

            for _ in 0..num_reels {
                let mut reel: Vec<String> = Vec::with_capacity(positions_per_reel);
                
                for _ in 0..positions_per_reel {
                    let selected_item = weighted_symbol_pick(None, &mut rng);
                    reel.push(selected_item);
                }
                
                reels.push(reel);
            }

            return SpinNWinResult {
                wallet_id: request.wallet_id,
                round_id: request.round_id,
                reels,
                total_weight,
                total_items,
            };
        }

        // Weighted-line generation path (mirrors the provided TypeScript example)
        #[derive(Clone)]
        struct MatchPackage {
            symbol: String,
            count: u8,
            line_index: usize,
        }

        let mut matches: Vec<MatchPackage> = Vec::new();

        // Decide matches first (RTP hook)
        if rng.gen_bool(0.30) {
            matches.push(MatchPackage {
                symbol: weighted_symbol_pick(None, &mut rng),
                count: 3,
                line_index: weighted_line_pick(&provided_lines, &mut rng),
            });
        }

        if rng.gen_bool(0.10) {
            matches.push(MatchPackage {
                symbol: weighted_symbol_pick(None, &mut rng),
                count: 4,
                line_index: weighted_line_pick(&provided_lines, &mut rng),
            });
        }

        if rng.gen_bool(0.02) {
            matches.push(MatchPackage {
                symbol: weighted_symbol_pick(Some("SCROLL"), &mut rng),
                count: 5,
                line_index: weighted_line_pick(&provided_lines, &mut rng),
            });
        }

        // Always force a common win similar to the example
        let common_symbols = ["COIN", "DICE", "HEART", "GRAPES", "ROCK_ON"];
        let common_symbol = common_symbols
            .iter()
            .find_map(|s| {
                items_vec
                    .iter()
                    .find(|(item, _)| item == s)
                    .map(|(item, _)| item.clone())
            })
            .unwrap_or_else(|| items_vec[0].0.clone());

        matches.push(MatchPackage {
            symbol: common_symbol,
            count: 3,
            line_index: weighted_line_pick(&provided_lines, &mut rng),
        });

        // Create base reels (5x3) with weighted symbols
        let num_reels = 5;
        let positions_per_reel = 3;
        let mut reels: Vec<Vec<String>> = (0..num_reels)
            .map(|_| {
                (0..positions_per_reel)
                    .map(|_| weighted_symbol_pick(None, &mut rng))
                    .collect()
            })
            .collect();

        // Force matches into paylines
        for m in &matches {
            let line = &provided_lines[m.line_index];
            for c in 0..(m.count as usize) {
                let row = line.path[c] as usize;
                reels[c][row] = m.symbol.clone();
            }
        }

        // Block accidental extra wins on lines without forced matches
        for (idx, line) in provided_lines.iter().enumerate() {
            if matches.iter().any(|m| m.line_index == idx) {
                continue;
            }

            let mut target = reels[0][line.path[0] as usize].clone();
            let mut streak = 1usize;

            for c in 1..num_reels {
                let row = line.path[c] as usize;
                let symbol = reels[c][row].clone();

                if symbol == target {
                    streak += 1;
                    if streak >= 3 {
                        let replacement = weighted_symbol_pick(Some(target.as_str()), &mut rng);
                        reels[c][row] = replacement;
                        break;
                    }
                } else {
                    target = symbol;
                    streak = 1;
                }
            }
        }

        SpinNWinResult {
            wallet_id: request.wallet_id,
            round_id: request.round_id,
            reels,
            total_weight,
            total_items,
        }
    }

    /// Start a new Moonshot game round
    /// Accepts client_seed and server_seed_hash (generated off-chain)
    /// Returns round_id, client_seed, and server_seed_hash for verification
    /// Optimized for gas efficiency with LookupMap
    pub fn start_moonshot_round(&mut self, request: MoonshotRoundStart) -> MoonshotRoundStart {
        // Validate inputs first (cheap checks)
        if request.client_seed.is_empty() {
            env::panic_str("Client seed cannot be empty");
        }
        if request.server_seed_hash.is_empty() {
            env::panic_str("Server seed hash cannot be empty");
        }

        // Check if round already exists (using LookupMap - more gas efficient)
        if self.crash_rounds.contains_key(&request.round_id) {
            env::panic_str("Round ID already exists");
        }

        // Store round (server_seed will be provided on reveal)
        // round_id is stored as the key, not in the struct
        let round = MoonshotRound {
            client_seed: request.client_seed.clone(),
            server_seed_hash: request.server_seed_hash.clone(),
            server_seed: None, // Will be set on reveal
            crash_point: None,
        };
        self.crash_rounds.insert(&request.round_id, &round);

        MoonshotRoundStart {
            round_id: request.round_id,
            client_seed: request.client_seed,
            server_seed_hash: request.server_seed_hash,
        }
    }

    /// Reveal a Moonshot game round and calculate crash point
    /// Verifies server_seed hash and calculates crash_point
    /// Deletes the round after reveal to save storage costs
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

        // Delete round after reveal to save storage costs
        // Result is returned to caller, so no need to store on-chain
        self.crash_rounds.remove(&round_id);

        MoonshotRoundResult {
            round_id,
            server_seed: reveal.server_seed,
            crash_point,
        }
    }

    /// Start a new ItGoesBoom game round
    /// Accepts client_seed and server_seed_hash (generated off-chain)
    /// Returns round_id, client_seed, and server_seed_hash for verification
    /// Optimized for gas efficiency with LookupMap
    pub fn start_it_goes_boom_round(&mut self, request: ItGoesBoomRoundStart) -> ItGoesBoomRoundStart {
        // Validate grid_size and num_mines first (cheap checks)
        if request.grid_size == 0 {
            env::panic_str("Grid size must be greater than 0");
        }
        if request.num_mines == 0 {
            env::panic_str("Number of mines must be greater than 0");
        }
        if request.num_mines >= request.grid_size {
            env::panic_str("Number of mines must be less than grid size");
        }
        if request.grid_size > 100 {
            env::panic_str("Grid size cannot exceed 100");
        }

        // Validate inputs
        if request.client_seed.is_empty() {
            env::panic_str("Client seed cannot be empty");
        }
        if request.server_seed_hash.is_empty() {
            env::panic_str("Server seed hash cannot be empty");
        }

        // Check if round already exists (using LookupMap - more gas efficient)
        if self.mines_rounds.contains_key(&request.round_id) {
            env::panic_str("Round ID already exists");
        }

        // Store round (server_seed will be provided on reveal)
        // round_id is stored as the key, not in the struct
        let round = ItGoesBoomRound {
            client_seed: request.client_seed.clone(),
            server_seed_hash: request.server_seed_hash.clone(),
            grid_size: request.grid_size,
            num_mines: request.num_mines,
            server_seed: None, // Will be set on reveal
            mine_positions: None,
        };
        self.mines_rounds.insert(&request.round_id, &round);

        ItGoesBoomRoundStart {
            round_id: request.round_id,
            client_seed: request.client_seed,
            server_seed_hash: request.server_seed_hash,
            grid_size: request.grid_size,
            num_mines: request.num_mines,
        }
    }

    /// Reveal an ItGoesBoom game round and generate mine positions
    /// Verifies server_seed hash and generates mine positions
    /// Deletes the round after reveal to save storage costs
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

        // Delete round after reveal to save storage costs
        // Result is returned to caller, so no need to store on-chain
        self.mines_rounds.remove(&round_id);

        ItGoesBoomRoundResult {
            round_id,
            server_seed: reveal.server_seed,
            mine_positions,
            grid_size,
            num_mines,
        }
    }

    /// Cleanup: Delete a specific Moonshot round by round_id
    /// Useful for cleaning up old stored rounds to recover storage costs
    /// Returns true if round was deleted, false if it didn't exist
    pub fn cleanup_moonshot_round(&mut self, round_id: String) -> bool {
        self.crash_rounds.remove(&round_id).is_some()
    }

    /// Cleanup: Delete a specific ItGoesBoom round by round_id
    /// Useful for cleaning up old stored rounds to recover storage costs
    /// Returns true if round was deleted, false if it didn't exist
    pub fn cleanup_it_goes_boom_round(&mut self, round_id: String) -> bool {
        self.mines_rounds.remove(&round_id).is_some()
    }

    /// Cleanup: Batch delete multiple Moonshot rounds
    /// Returns the number of rounds successfully deleted
    pub fn cleanup_moonshot_rounds_batch(&mut self, round_ids: Vec<String>) -> u32 {
        let mut deleted = 0;
        for round_id in round_ids {
            if self.crash_rounds.remove(&round_id).is_some() {
                deleted += 1;
            }
        }
        deleted
    }

    /// Cleanup: Batch delete multiple ItGoesBoom rounds
    /// Returns the number of rounds successfully deleted
    pub fn cleanup_it_goes_boom_rounds_batch(&mut self, round_ids: Vec<String>) -> u32 {
        let mut deleted = 0;
        for round_id in round_ids {
            if self.mines_rounds.remove(&round_id).is_some() {
                deleted += 1;
            }
        }
        deleted
    }

    /// Cleanup: Delete a Moonshot round only if it's already revealed
    /// Safe cleanup - only deletes rounds that have been revealed
    /// Returns true if round was deleted, false if it didn't exist or wasn't revealed
    pub fn cleanup_revealed_moonshot_round(&mut self, round_id: String) -> bool {
        if let Some(round) = self.crash_rounds.get(&round_id) {
            if round.crash_point.is_some() {
                // Round is revealed, safe to delete
                self.crash_rounds.remove(&round_id);
                return true;
            }
        }
        false
    }

    /// Cleanup: Delete an ItGoesBoom round only if it's already revealed
    /// Safe cleanup - only deletes rounds that have been revealed
    /// Returns true if round was deleted, false if it didn't exist or wasn't revealed
    pub fn cleanup_revealed_it_goes_boom_round(&mut self, round_id: String) -> bool {
        if let Some(round) = self.mines_rounds.get(&round_id) {
            if round.mine_positions.is_some() {
                // Round is revealed, safe to delete
                self.mines_rounds.remove(&round_id);
                return true;
            }
        }
        false
    }

    /// Cleanup: Batch delete revealed Moonshot rounds
    /// Only deletes rounds that have been revealed (safe cleanup)
    /// Returns the number of revealed rounds deleted
    pub fn cleanup_revealed_moonshot_rounds_batch(&mut self, round_ids: Vec<String>) -> u32 {
        let mut deleted = 0;
        for round_id in round_ids {
            if let Some(round) = self.crash_rounds.get(&round_id) {
                if round.crash_point.is_some() {
                    self.crash_rounds.remove(&round_id);
                    deleted += 1;
                }
            }
        }
        deleted
    }

    /// Cleanup: Batch delete revealed ItGoesBoom rounds
    /// Only deletes rounds that have been revealed (safe cleanup)
    /// Returns the number of revealed rounds deleted
    pub fn cleanup_revealed_it_goes_boom_rounds_batch(&mut self, round_ids: Vec<String>) -> u32 {
        let mut deleted = 0;
        for round_id in round_ids {
            if let Some(round) = self.mines_rounds.get(&round_id) {
                if round.mine_positions.is_some() {
                    self.mines_rounds.remove(&round_id);
                    deleted += 1;
                }
            }
        }
        deleted
    }

    /// Clean contract state by deleting storage keys directly
    /// Accepts base64-encoded storage keys and deletes them
    /// This is more efficient than using round IDs for bulk cleanup
    pub fn clean(&mut self, keys: Vec<String>) {
        use base64::{Engine as _, engine::general_purpose::STANDARD};
        for key_base64 in keys {
            // Trim whitespace and skip empty keys
            let key_trimmed = key_base64.trim();
            if key_trimmed.is_empty() {
                continue;
            }
            
            // Decode base64 key to bytes
            // Skip invalid base64 instead of panicking
            if let Ok(key_bytes) = STANDARD.decode(key_trimmed) {
                // Only remove if we got valid bytes
                if !key_bytes.is_empty() {
                    env::storage_remove(&key_bytes);
                }
            }
            // Silently skip invalid base64 keys
        }
    }

    /// Get game configuration for a specific game type
    pub fn get_game_config(&self, game_type: GameType) -> GameConfig {
        match game_type {
            GameType::Lottery => GameConfig {
                game_type: GameType::Lottery,
                max_participants: Some(1_000_000),
                allow_weights: true,
                custom_rules: None,
            },
            GameType::Dice => GameConfig {
                game_type: GameType::Dice,
                max_participants: Some(100),
                allow_weights: false,
                custom_rules: Some({
                    let mut rules = HashMap::new();
                    rules.insert("max_dice".to_string(), "100".to_string());
                    rules.insert("max_sides".to_string(), "1000".to_string());
                    rules
                }),
            },
            GameType::Card => GameConfig {
                game_type: GameType::Card,
                max_participants: Some(52),
                allow_weights: false,
                custom_rules: Some({
                    let mut rules = HashMap::new();
                    rules.insert("deck_size".to_string(), "52".to_string());
                    rules.insert("max_draw".to_string(), "52".to_string());
                    rules
                }),
            },
            GameType::Raffle => GameConfig {
                game_type: GameType::Raffle,
                max_participants: Some(1_000_000),
                allow_weights: true,
                custom_rules: None,
            },
            GameType::Custom => GameConfig {
                game_type: GameType::Custom,
                max_participants: Some(1_000_000),
                allow_weights: true,
                custom_rules: Some({
                    let mut rules = HashMap::new();
                    rules.insert("flexible".to_string(), "true".to_string());
                    rules
                }),
            },
        }
    }

    pub fn get_max_participants(&self) -> u32 {
        1_000_000
    }

    /// Validate participant list for potential issues
    pub fn validate_participants(&self, participants: Vec<Participant>) -> bool {
        if participants.is_empty() {
            return false;
        }

        // Check for duplicate wallets
        let mut wallets = std::collections::HashSet::new();
        for participant in &participants {
            if !wallets.insert(&participant.wallet) {
                return false; // Duplicate wallet found
            }
        }

        // Check if any participant has weight 0
        for participant in &participants {
            if let Some(weight) = participant.weight {
                if weight == 0 {
                    return false; // Zero weight found
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::{testing_env, AccountId};

    fn setup_contract() -> Contract {
        let context = VMContextBuilder::new()
            .current_account_id(AccountId::new_unvalidated("contract.testnet".to_string()))
            .build();
        testing_env!(context);
        Contract::new()
    }

    #[test]
    fn test_weighted_raffle_with_weights() {
        let contract = setup_contract();

        let participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: Some(5) },
            Participant { wallet: "bob.near".to_string(), weight: Some(3) },
            Participant { wallet: "charlie.near".to_string(), weight: Some(2) },
        ];

        let result = contract.weighted_raffle(participants, 2);
        assert_eq!(result.winners.len(), 2);
        assert_eq!(result.total_participants, 3);
     
        assert!(result.winners.iter().all(|w| ["alice.near", "bob.near", "charlie.near"].contains(&w.as_str())));
    }

    #[test]
    fn test_weighted_raffle_with_default_weights() {
        let contract = setup_contract();

        let participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: None },
            Participant { wallet: "bob.near".to_string(), weight: None },
            Participant { wallet: "charlie.near".to_string(), weight: Some(2) },
        ];

        let result = contract.weighted_raffle(participants, 2);
        assert_eq!(result.winners.len(), 2);
        assert_eq!(result.total_participants, 3);
     
    }

    #[test]
    fn test_randomize_outcome() {
        let contract = setup_contract();

        let outcomes = vec![
            "Yes".to_string(),
            "No".to_string(),
            "Maybe".to_string(),
        ];

        let result = contract.daily_spin(outcomes);
        assert_eq!(result.total_outcomes, 3);
        assert!(["Yes", "No", "Maybe"].contains(&result.selected_outcome.as_str()));
    }

    #[test]
    fn test_batch_weighted_raffle() {
        let contract = setup_contract();

        let participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: Some(1) },
            Participant { wallet: "bob.near".to_string(), weight: Some(1) },
            Participant { wallet: "charlie.near".to_string(), weight: Some(1) },
            Participant { wallet: "dave.near".to_string(), weight: Some(1) },
        ];

        let results = contract.batch_weighted_raffle(participants, 1, 2);
        assert_eq!(results.len(), 2); // 4 participants / 2 batch_size = 2 batches
        assert_eq!(results[0].winners.len(), 1);
        assert_eq!(results[1].winners.len(), 1);
    }

    #[test]
    fn test_validate_participants() {
        let contract = setup_contract();

        // Valid participants
        let valid_participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: Some(1) },
            Participant { wallet: "bob.near".to_string(), weight: Some(2) },
        ];
        assert!(contract.validate_participants(valid_participants));

        // Invalid: duplicate wallets
        let invalid_participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: Some(1) },
            Participant { wallet: "alice.near".to_string(), weight: Some(2) },
        ];
        assert!(!contract.validate_participants(invalid_participants));

        // Invalid: zero weight
        let zero_weight_participants = vec![
            Participant { wallet: "alice.near".to_string(), weight: Some(0) },
        ];
        assert!(!contract.validate_participants(zero_weight_participants));

        // Invalid: empty list
        assert!(!contract.validate_participants(vec![]));
    }

    #[test]
    fn test_get_max_participants() {
        let contract = setup_contract();
        assert_eq!(contract.get_max_participants(), 1_000_000);
    }


    #[test]
    fn test_roll_dice() {
        let contract = setup_contract();
        let result = contract.roll_dice(2, 6);
        
        assert_eq!(result.dice_values.len(), 2);
        assert_eq!(result.sides, 6);
        assert!(result.dice_values.iter().all(|&v| v >= 1 && v <= 6));
        assert_eq!(result.total, result.dice_values.iter().sum::<u32>());
    }

    #[test]
    fn test_draw_cards() {
        let contract = setup_contract();
        let result = contract.draw_cards(5);
        
        assert_eq!(result.drawn_cards.len(), 5);
        assert_eq!(result.remaining_cards, 47);
        assert_eq!(result.deck_size, 52);
        
        // Check that all drawn cards are unique
        let mut cards = result.drawn_cards.clone();
        cards.sort();
        for i in 1..cards.len() {
            assert_ne!(cards[i-1], cards[i]);
        }
    }

    #[test]
    fn test_get_game_config() {
        let contract = setup_contract();
        
        let lottery_config = contract.get_game_config(GameType::Lottery);
        assert_eq!(lottery_config.max_participants, Some(1_000_000));
        assert!(lottery_config.allow_weights);
        
        let dice_config = contract.get_game_config(GameType::Dice);
        assert_eq!(dice_config.max_participants, Some(100));
        assert!(!dice_config.allow_weights);
        assert!(dice_config.custom_rules.is_some());
    }

    #[test]
    fn test_slot() {
        let contract = setup_contract();
        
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
        
        let request = SpinNWinRequest {
            wallet_id: "tg.near".to_string(),
            round_id: "dgn_124".to_string(),
            items,
            lines: None,
        };
        
        let result = contract.spin_n_win(request);
        
        assert_eq!(result.wallet_id, "tg.near");
        assert_eq!(result.round_id, "dgn_124");
        assert_eq!(result.reels.len(), 5); // 5 reels
        assert_eq!(result.total_items, 13);
        assert_eq!(result.total_weight, 81); // Sum of all weights: 1+1+3+3+4+6+6+7+10+10+10+10+10 = 81
        
        // Each reel should have 3 positions
        for reel in &result.reels {
            assert_eq!(reel.len(), 3);
        }
        
        // All selected items should be from the items map
        let valid_items: std::collections::HashSet<&str> = [
            "WILD", "SCROLL", "ACES", "LUCKY_7", "BLAST", "ZAP", "BUST",
            "CROWN", "DICE", "HEART", "GRAPES", "COIN", "ROCK_ON"
        ].iter().cloned().collect();
        
        for reel in &result.reels {
            for item in reel {
                assert!(valid_items.contains(item.as_str()));
            }
        }
    }

    #[test]
    fn test_slot_with_weighted_lines() {
        let contract = setup_contract();

        let mut items = HashMap::new();
        items.insert("COIN".to_string(), 10);
        items.insert("HEART".to_string(), 5);
        items.insert("GRAPES".to_string(), 3);

        let lines = vec![
            SpinLine { id: 1, path: vec![1, 1, 1, 1, 1], weight: 1 },
            SpinLine { id: 2, path: vec![0, 0, 0, 0, 0], weight: 5 },
        ];

        let request = SpinNWinRequest {
            wallet_id: "tg.near".to_string(),
            round_id: "weighted_lines".to_string(),
            items,
            lines: Some(lines),
        };

        let result = contract.spin_n_win(request);

        assert_eq!(result.reels.len(), 5);
        for reel in &result.reels {
            assert_eq!(reel.len(), 3);
        }
    }

}