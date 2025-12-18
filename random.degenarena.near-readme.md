# Game Randomizer Middleware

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

#### Detailed Explanation

The `draw_cards` method is used to randomly draw one or more cards from a freshly shuffled, standard 52-card deck.

**Card Deck Structure:**
- The deck contains all 52 unique playing cards (13 ranks × 4 suits).
- Each card is represented as a string, typically in the format `"AS"` for Ace of Spades, `"10H"` for Ten of Hearts, etc.

**Parameters:**
- `num_cards`: The number of cards to draw (must be between 1 and 52).

**Algorithm:**
1. **Validation**:  
   Ensures that `num_cards` is at least 1 and no more than 52.
2. **Deck Generation**:  
   Initializes a standard deck in a vector.
3. **Shuffling**:  
   Uses NEAR's cryptographically secure random seed (`env::random_seed()`) to shuffle the deck so every combination is equally likely.
4. **Card Selection**:  
   Picks the first `num_cards` from the shuffled deck and returns them as the drawn cards.
5. **Deck State**:  
   Reports the number of remaining cards in the deck after the draw, and the total deck size (always 52).

**Return:**
- **`CardResult` Structure:**
  - `drawn_cards: Vec<String>` — The selected cards.
  - `remaining: u32` — The number of cards left in the deck after the draw.
  - `deck_size: u32` — Always 52.

**Example:**

```json
{
  "drawn_cards": ["7S", "QC", "2D"],
  "remaining": 49,
  "deck_size": 52
}
```

**Notes:**
- Each draw simulates drawing from a fresh deck (there is no persistent state), so each request is independent.
- The order of drawn cards matches their appearance in the shuffled deck.

**Common Use Cases:**
- Simulate hands in card games such as blackjack, poker, bridge, solitaire, etc.
- Drawing random cards for game mechanics or loot boxes.
- Any system needing fair, non-repeating card draws within a request.

**Error Handling:**
- If `num_cards` is 0 or greater than 52, the method will return an error or panic with a descriptive message to signal invalid input.

