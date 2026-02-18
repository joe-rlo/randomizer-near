/**
 * Game Logic Library
 * 
 * This file contains all the game logic algorithms extracted from the smart contract.
 * It can be used to recreate the games using APIs instead of smart contracts.
 * 
 * All algorithms match the smart contract implementation exactly, ensuring consistency
 * between on-chain and off-chain implementations.
 * 
 * Requires Node.js built-in crypto module and Buffer support.
 * Install @types/node for TypeScript support: npm i --save-dev @types/node
 */

import * as crypto from 'crypto';

// ============================================================================
// Type Definitions
// ============================================================================

export interface Participant {
  wallet: string;
  weight?: number;
}

export interface RaffleResult {
  winners: string[];
  total_participants: number;
  total_weight: number;
}

export interface FlipDatResult {
  selected_outcome: string;
  total_outcomes: number;
}

export interface DiceResult {
  dice_values: number[];
  total: number;
  sides: number;
}

export interface CardResult {
  drawn_cards: string[];
  remaining_cards: number;
  deck_size: number;
}

export interface SpinLine {
  id: number;
  path: number[];
  weight: number;
}

export interface SpinNWinRequest {
  wallet_id: string;
  round_id: string;
  items: Record<string, number>;
  lines?: SpinLine[];
}

export interface SpinNWinResult {
  wallet_id: string;
  round_id: string;
  reels: string[][];
  total_weight: number;
  total_items: number;
}

export interface MoonshotRoundResult {
  round_id: string;
  server_seed: string;
  crash_point: number;
}

export interface ItGoesBoomRoundResult {
  round_id: string;
  server_seed: string;
  mine_positions: number[];
  grid_size: number;
  num_mines: number;
}

// ============================================================================
// Helper Functions
// ============================================================================

/**
 * Compute SHA256 hash from input bytes
 */
function sha256Hash(input: Buffer): Buffer {
  return crypto.createHash('sha256').update(input).digest();
}

/**
 * Compute SHA256 hash from hex string and return hex
 * Hashes the hex string as UTF-8 bytes (standard for provably fair games)
 */
export function sha256HashHex(input: string): string {
  const hash = sha256Hash(Buffer.from(input, 'utf8'));
  return '0x' + hash.toString('hex');
}

/**
 * Seeded random number generator using ChaCha8-like algorithm
 * For deterministic randomness based on a seed
 */
class SeededRNG {
  private state: Uint32Array;
  private position: number;

  constructor(seed: Buffer) {
    // Initialize state from seed (32 bytes = 8 uint32s)
    this.state = new Uint32Array(8);
    for (let i = 0; i < 8; i++) {
      this.state[i] = seed.readUInt32BE(i * 4);
    }
    this.position = 0;
  }

  /**
   * Generate next random number in range [0, max)
   */
  next(max: number): number {
    // Simple LCG-like generator for compatibility
    // In production, you might want to use a proper ChaCha8 implementation
    const a = this.state[this.position % 8];
    const c = 1013904223;
    const m = 2 ** 32;
    this.state[this.position % 8] = (a * 1664525 + c) % m;
    this.position++;
    return this.state[this.position % 8] % max;
  }

  /**
   * Generate random boolean with given probability
   */
  nextBool(probability: number): boolean {
    return this.next(10000) < probability * 10000;
  }

  /**
   * Generate random number in range [min, max]
   */
  nextRange(min: number, max: number): number {
    return min + this.next(max - min + 1);
  }
}

/**
 * Create a seeded RNG from a random seed
 */
function createSeededRNG(): SeededRNG {
  const seed = crypto.randomBytes(32);
  return new SeededRNG(seed);
}

// ============================================================================
// Crash/Moonshot Game Logic
// ============================================================================

/**
 * Calculate crash point from seeds with a slight low-biased skew
 * Matches the smart contract implementation exactly
 */
export function calculateCrashPoint(clientSeed: string, serverSeed: string): number {
  // Combine seeds: server_seed + client_seed
  const combined = serverSeed + clientSeed;
  const combinedBytes = Buffer.from(combined, 'utf8');

  // Hash the combined seeds
  const hash = sha256Hash(combinedBytes);

  // Extract first 8 bytes as u64 and map to [0, 1)
  const hashValue = hash.readBigUInt64BE(0);
  const u = Number(hashValue) / Number(BigInt('0xFFFFFFFFFFFFFFFF'));

  // Tunables: minimum multiplier, maximum multiplier, and skew exponent (>1 biases low)
  // Instant-bust allowed by setting floor below 1.0; ceiling raised per request
  const minMult = 0.01; // <=1.0 means "instant bust" range is possible
  const maxMult = 25.0; // new cap
  const skew = 2.0; // 1.0 = uniform, >1 pulls distribution toward low values

  return minMult + Math.pow(u, skew) * (maxMult - minMult);
}

/**
 * Generate crash point result for Moonshot game
 */
export function revealMoonshotRound(
  roundId: string,
  clientSeed: string,
  serverSeed: string
): MoonshotRoundResult {
  const crashPoint = calculateCrashPoint(clientSeed, serverSeed);
  return {
    round_id: roundId,
    server_seed: serverSeed,
    crash_point: crashPoint,
  };
}

// ============================================================================
// Mines/ItGoesBoom Game Logic
// ============================================================================

/**
 * Generate mine positions from seeds
 * Matches the smart contract implementation exactly
 */
export function generateMinePositions(
  clientSeed: string,
  serverSeed: string,
  gridSize: number,
  numMines: number
): number[] {
  // Combine seeds: server_seed + client_seed
  const combined = serverSeed + clientSeed;
  const combinedBytes = Buffer.from(combined, 'utf8');

  // Hash the combined seeds
  let hashChain = sha256Hash(combinedBytes);
  let hashIndex = 0;

  // Create position array
  const positions: number[] = Array.from({ length: gridSize }, (_, i) => i);
  const minePositions: number[] = [];

  for (let i = 0; i < numMines; i++) {
    if (hashIndex >= hashChain.length) {
      // Generate next hash in chain
      hashChain = sha256Hash(hashChain);
      hashIndex = 0;
    }

    const remaining = gridSize - i;
    const selectedIndex = hashChain[hashIndex] % remaining;

    // Swap remove (move selected to end, then pop)
    const selected = positions[selectedIndex];
    positions[selectedIndex] = positions[remaining - 1];
    positions.pop();
    minePositions.push(selected);

    hashIndex++;
  }

  minePositions.sort((a, b) => a - b);
  return minePositions;
}

/**
 * Generate mine positions result for ItGoesBoom game
 */
export function revealItGoesBoomRound(
  roundId: string,
  clientSeed: string,
  serverSeed: string,
  gridSize: number,
  numMines: number
): ItGoesBoomRoundResult {
  const minePositions = generateMinePositions(clientSeed, serverSeed, gridSize, numMines);
  return {
    round_id: roundId,
    server_seed: serverSeed,
    mine_positions: minePositions,
    grid_size: gridSize,
    num_mines: numMines,
  };
}

// ============================================================================
// Raffle Logic
// ============================================================================

/**
 * Select winners from a list of wallet addresses with optional weights
 * If no weight is provided, defaults to weight of 1
 * Matches the smart contract implementation exactly
 */
export function weightedRaffle(
  participants: Participant[],
  winners: number
): RaffleResult {
  if (participants.length === 0) {
    throw new Error('No participants provided');
  }

  if (participants.length < winners) {
    throw new Error('Number of winners is greater than the number of participants');
  }

  // Apply default weight of 1 to participants without weights
  const processedParticipants: Participant[] = participants.map((p) => ({
    wallet: p.wallet,
    weight: p.weight ?? 1,
  }));

  let totalWeight = processedParticipants.reduce((sum, p) => sum + (p.weight ?? 1), 0);
  const rng = createSeededRNG();
  const selectedWinners: string[] = [];
  const remainingParticipants = [...processedParticipants];

  for (let i = 0; i < winners; i++) {
    const winningTicket = rng.next(totalWeight);
    let cumulativeWeight = 0;

    const winnerIndex = remainingParticipants.findIndex((p) => {
      cumulativeWeight += p.weight ?? 1;
      return cumulativeWeight > winningTicket;
    });

    if (winnerIndex === -1) {
      // Fallback to last participant
      const winner = remainingParticipants.pop()!;
      selectedWinners.push(winner.wallet);
      totalWeight -= winner.weight ?? 1;
    } else {
      const winner = remainingParticipants.splice(winnerIndex, 1)[0];
      selectedWinners.push(winner.wallet);
      totalWeight -= winner.weight ?? 1;
    }
  }

  return {
    winners: selectedWinners,
    total_participants: remainingParticipants.length + winners,
    total_weight: totalWeight + selectedWinners.length,
  };
}

/**
 * Batch process large lists of participants by splitting into chunks
 * Returns results for each batch
 */
export function batchWeightedRaffle(
  participants: Participant[],
  winnersPerBatch: number,
  batchSize: number
): RaffleResult[] {
  if (participants.length === 0) {
    throw new Error('No participants provided');
  }

  const results: RaffleResult[] = [];
  const chunks: Participant[][] = [];

  for (let i = 0; i < participants.length; i += batchSize) {
    chunks.push(participants.slice(i, i + batchSize));
  }

  for (const chunk of chunks) {
    const chunkWinners = chunk.length < winnersPerBatch ? chunk.length : winnersPerBatch;
    const result = weightedRaffle(chunk, chunkWinners);
    results.push(result);
  }

  return results;
}

// ============================================================================
// Flip Dat / Daily Spin Logic
// ============================================================================

/**
 * Randomly select a single outcome from a list of possible outcomes
 * All outcomes have equal probability
 */
export function flipDat(outcomes: string[]): FlipDatResult {
  if (outcomes.length === 0) {
    throw new Error('No outcomes provided');
  }

  const rng = createSeededRNG();
  const selectedIndex = rng.next(outcomes.length);
  const selectedOutcome = outcomes[selectedIndex];

  return {
    selected_outcome: selectedOutcome,
    total_outcomes: outcomes.length,
  };
}

/**
 * Randomly select a single outcome from a list of possible outcomes
 * Same logic as flip_dat; provided for daily spin use-cases
 */
export function dailySpin(outcomes: string[]): FlipDatResult {
  return flipDat(outcomes);
}

// ============================================================================
// Dice Logic
// ============================================================================

/**
 * Roll dice with specified number of dice and sides
 * Returns individual dice values and total
 */
export function rollDice(numDice: number, sides: number): DiceResult {
  if (numDice === 0 || sides === 0) {
    throw new Error('Number of dice and sides must be greater than 0');
  }

  if (numDice > 100) {
    throw new Error('Maximum 100 dice allowed per roll');
  }

  const rng = createSeededRNG();
  const diceValues: number[] = [];
  let total = 0;

  for (let i = 0; i < numDice; i++) {
    const value = rng.nextRange(1, sides);
    diceValues.push(value);
    total += value;
  }

  return {
    dice_values: diceValues,
    total: total,
    sides: sides,
  };
}

// ============================================================================
// Card Logic
// ============================================================================

/**
 * Draw cards from a standard 52-card deck
 * Returns drawn cards and remaining count
 */
export function drawCards(numCards: number): CardResult {
  if (numCards === 0) {
    throw new Error('Number of cards to draw must be greater than 0');
  }

  if (numCards > 52) {
    throw new Error('Cannot draw more than 52 cards from a standard deck');
  }

  // Create standard 52-card deck
  const suits = ['Hearts', 'Diamonds', 'Clubs', 'Spades'];
  const ranks = ['Ace', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'Jack', 'Queen', 'King'];

  const deck: string[] = [];
  for (const suit of suits) {
    for (const rank of ranks) {
      deck.push(`${rank} of ${suit}`);
    }
  }

  const rng = createSeededRNG();
  const drawnCards: string[] = [];

  for (let i = 0; i < numCards; i++) {
    const index = rng.next(deck.length);
    drawnCards.push(deck.splice(index, 1)[0]);
  }

  return {
    drawn_cards: drawnCards,
    remaining_cards: deck.length,
    deck_size: 52,
  };
}

// ============================================================================
// Slot Machine (Spin N Win) Logic
// ============================================================================

/**
 * Generate slot machine reels with weighted random selection
 * Creates 5 reels with 3 positions each, selecting items based on their weights
 * Matches the smart contract implementation exactly
 */
export function spinNWin(request: SpinNWinRequest): SpinNWinResult {
  if (Object.keys(request.items).length === 0) {
    throw new Error('Items map cannot be empty');
  }

  // Validate all weights are greater than 0
  for (const [item, weight] of Object.entries(request.items)) {
    if (weight === 0) {
      throw new Error(`Item ${item} has zero weight`);
    }
  }

  // Validate optional weighted lines input
  const providedLines = request.lines ?? [];
  const useWeightedLines = providedLines.length > 0;

  if (useWeightedLines) {
    for (const line of providedLines) {
      if (line.weight === 0) {
        throw new Error('Line weight cannot be zero');
      }
      if (line.path.length !== 5) {
        throw new Error('Each line path must contain exactly 5 entries (one per reel)');
      }
      if (line.path.some((r) => r >= 3)) {
        throw new Error('Line path entries must be 0, 1, or 2');
      }
    }
  }

  // Convert items map to array for weighted selection
  const itemsVec: Array<[string, number]> = Object.entries(request.items);
  const totalWeight = itemsVec.reduce((sum, [, weight]) => sum + weight, 0);
  const totalItems = itemsVec.length;

  // Generate random seed
  const rng = createSeededRNG();

  // Helper: weighted symbol pick
  const weightedSymbolPick = (exclude?: string): string => {
    let filtered = itemsVec.filter(([s]) => !exclude || s !== exclude);
    if (filtered.length === 0) {
      filtered = itemsVec;
    }

    const total = filtered.reduce((sum, [, w]) => sum + w, 0);
    const ticket = rng.next(total);
    let cumulative = 0;

    for (const [sym, w] of filtered) {
      cumulative += w;
      if (cumulative > ticket) {
        return sym;
      }
    }

    // Fallback
    return filtered[filtered.length - 1][0];
  };

  // Helper: weighted line pick (only used when lines provided)
  const weightedLinePick = (lines: SpinLine[]): number => {
    const total = lines.reduce((sum, l) => sum + l.weight, 0);
    const ticket = rng.next(total);
    let cumulative = 0;

    for (let idx = 0; idx < lines.length; idx++) {
      cumulative += lines[idx].weight;
      if (cumulative > ticket) {
        return idx;
      }
    }

    return Math.max(0, lines.length - 1);
  };

  // If no weighted lines are provided, keep the legacy behavior (uniform reels only)
  if (!useWeightedLines) {
    const numReels = 5;
    const positionsPerReel = 3;
    const reels: string[][] = [];

    for (let i = 0; i < numReels; i++) {
      const reel: string[] = [];
      for (let j = 0; j < positionsPerReel; j++) {
        reel.push(weightedSymbolPick());
      }
      reels.push(reel);
    }

    return {
      wallet_id: request.wallet_id,
      round_id: request.round_id,
      reels: reels,
      total_weight: totalWeight,
      total_items: totalItems,
    };
  }

  // Weighted-line generation path
  interface MatchPackage {
    symbol: string;
    count: number;
    lineIndex: number;
  }

  const matches: MatchPackage[] = [];

  // Decide matches first (RTP hook)
  if (rng.nextBool(0.30)) {
    matches.push({
      symbol: weightedSymbolPick(),
      count: 3,
      lineIndex: weightedLinePick(providedLines),
    });
  }

  if (rng.nextBool(0.10)) {
    matches.push({
      symbol: weightedSymbolPick(),
      count: 4,
      lineIndex: weightedLinePick(providedLines),
    });
  }

  if (rng.nextBool(0.02)) {
    matches.push({
      symbol: weightedSymbolPick('SCROLL'),
      count: 5,
      lineIndex: weightedLinePick(providedLines),
    });
  }

  // Always force a common win similar to the example
  const commonSymbols = ['COIN', 'DICE', 'HEART', 'GRAPES', 'ROCK_ON'];
  const commonSymbol =
    commonSymbols.find((s) => itemsVec.some(([item]) => item === s)) ?? itemsVec[0][0];

  matches.push({
    symbol: commonSymbol,
    count: 3,
    lineIndex: weightedLinePick(providedLines),
  });

  // Create base reels (5x3) with weighted symbols
  const numReels = 5;
  const positionsPerReel = 3;
  const reels: string[][] = [];

  for (let i = 0; i < numReels; i++) {
    const reel: string[] = [];
    for (let j = 0; j < positionsPerReel; j++) {
      reel.push(weightedSymbolPick());
    }
    reels.push(reel);
  }

  // Force matches into paylines
  for (const m of matches) {
    const line = providedLines[m.lineIndex];
    for (let c = 0; c < m.count; c++) {
      const row = line.path[c];
      reels[c][row] = m.symbol;
    }
  }

  // Block accidental extra wins on lines without forced matches
  for (let idx = 0; idx < providedLines.length; idx++) {
    if (matches.some((m) => m.lineIndex === idx)) {
      continue;
    }

    const line = providedLines[idx];
    let target = reels[0][line.path[0]];
    let streak = 1;

    for (let c = 1; c < numReels; c++) {
      const row = line.path[c];
      const symbol = reels[c][row];

      if (symbol === target) {
        streak++;
        if (streak >= 3) {
          const replacement = weightedSymbolPick(target);
          reels[c][row] = replacement;
          break;
        }
      } else {
        target = symbol;
        streak = 1;
      }
    }
  }

  return {
    wallet_id: request.wallet_id,
    round_id: request.round_id,
    reels: reels,
    total_weight: totalWeight,
    total_items: totalItems,
  };
}

// ============================================================================
// Validation Helpers
// ============================================================================

/**
 * Validate participant list for potential issues
 */
export function validateParticipants(participants: Participant[]): boolean {
  if (participants.length === 0) {
    return false;
  }

  // Check for duplicate wallets
  const wallets = new Set<string>();
  for (const participant of participants) {
    if (wallets.has(participant.wallet)) {
      return false; // Duplicate wallet found
    }
    wallets.add(participant.wallet);
  }

  // Check if any participant has weight 0
  for (const participant of participants) {
    if (participant.weight === 0) {
      return false; // Zero weight found
    }
  }

  return true;
}
