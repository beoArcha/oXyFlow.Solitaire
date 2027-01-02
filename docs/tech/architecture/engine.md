# Engine (`oxysol-core`)

The card model, the games and their rules, the session with undo, redo and replay, the hint and the
solvers: everything that decides what a move does. Part of the [architecture contract](README.md).

## Contents

- [The card model and the core types](#the-card-model-and-the-core-types)
- [The `Game` contract](#the-game-contract)
- [Game families](#game-families)
  - [Rules shared with the solver (P8-60)](#rules-shared-with-the-solver-p8-60)
  - [The ladder: the table of Klondike and Yukon](#the-ladder-the-table-of-klondike-and-yukon)
  - [The Yukon family (P4-10a)](#the-yukon-family-p4-10a)
  - [The Scorpion family (P7-05, P7-57)](#the-scorpion-family-p7-05-p7-57)
  - [Golf (P5-04)](#golf-p5-04)
  - [TriPeaks (P6-05)](#tripeaks-p6-05)
  - [Canfield (P8-05, T-98)](#canfield-p8-05-t-98)
  - [La Belle Lucie (P9-06, T-98)](#la-belle-lucie-p9-06-t-98)
  - [The Monte Carlo family (T-114)](#the-monte-carlo-family-t-114)
- [Solver](#solver)
  - [How hard a win is (T-107)](#how-hard-a-win-is-t-107)
- [Serialized names](#serialized-names)
- [Session and history](#session-and-history)
  - [What a hint may know](#what-a-hint-may-know)
  - [Answers kept per position](#answers-kept-per-position)
  - [Hint answers](#hint-answers)
- [Serialized types](#serialized-types)
- [Notation](#notation)
- [Export](#export)
- [Achievements](#achievements)

## The card model and the core types

The card model separates identity, rank, suit and order. A card's value is not part of the model —
the game that needs one defines it (Pyramid). Appearance and card backs belong to the TUI.

```rust
pub enum Suit { Clubs, Diamonds, Hearts, Spades }
pub enum Color { Red, Black }                       // Suit::color()
pub enum Rank { Ace, Two, /* … */ King }            // Rank::ALL, index() 0..=12, lower(), higher()
pub struct CardId(pub u16);                         // unique within a deal (Spider has duplicates)
pub struct Card { pub id: CardId, pub suit: Suit, pub rank: Rank }

pub enum PileRef {
    Stock, Waste, Foundation(u8), Tableau(u8), Cell(u8),
    Pyramid { row: u8, index: u8 },
}
impl PileRef {                                            // the kind of a pile is a property of the pile (P7-66)
    pub const fn is_tableau(self) -> bool;                // a tableau column
    pub const fn is_foundation(self) -> bool;             // a foundation
    pub const fn is_pyramid(self) -> bool;                // a position of the pyramid rows
    pub const fn has_depth(self) -> bool;                 // the focus can reach below the top card
}
pub struct TableCard { pub card: Card, pub face_up: bool }
pub struct PileSnapshot { pub pile: PileRef, pub cards: Vec<TableCard> }   // bottom to top

pub enum Move {
    Stock,                                                    // draw / deal a row / recycle
    Transfer { from: PileRef, to: PileRef, count: u8 },       // top `count` cards of `from`
    Remove { first: PileRef, second: Option<PileRef> },       // Pyramid and the Monte Carlo family: a pair, or a lone king
    Redeal,                                                   // La Belle Lucie: gather the fans, shuffle and deal them again
    Extract { from: PileRef, index: u8, to: PileRef },        // La Belle Lucie: one buried card, `index` from the bottom (merci)
}
impl Move { pub fn source(&self) -> Option<PileRef>; pub fn target(&self) -> Option<PileRef>; }

pub enum MoveError { /* rejection reasons: Unsupported, NoSuchPile, EmptySource, FaceDown,
                        InvalidSequence, TargetRejects, StockEmpty, EmptyColumnBlocksDeal, NotAPair, Blocked,
                        NoRedealsLeft, MerciUnavailable, … */ }

pub enum GameFamily { Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks, Canfield, BelleLucie, MonteCarlo } // generated with Variant by game_list! in variant/names.rs (T-88)
pub enum StockKind { None, DrawToWaste, DealRows, RefillGrid } // StockKind::is_present()
pub enum FoundationOrder { None, AceUp, BaseUp, KingDown, PairsToThirteen, SameRankPairs }
pub enum PyramidKind { None, Pyramid, Peak }                // P8-79, T-88/T-89: whether and how PileRef::Pyramid is named
pub struct Facts {                                          // explicit domain facts per concrete variant (no ..BASE, P8-79, T-88/T-89)
    pub aliases: &'static [&'static str], pub deck_size: u16, pub stock: StockKind, pub draw_count: u8,
    pub has_reserve: bool, pub has_redeal: bool, pub waste_moves: bool, pub runs: bool, pub pair_removal: bool,
    pub foundation: FoundationOrder, pub pyramid: PyramidKind,
}
pub struct VariantSpec {                                    // built from GameRules (P7-59, T-72; dispatch since P8-81); deck sizes: SINGLE_DECK_SIZE, DOUBLE_DECK_SIZE
    pub family: GameFamily, pub name: &'static str, pub aliases: &'static [&'static str],
    pub deck_size: u16, pub stock: StockKind, pub has_reserve: bool, pub has_redeal: bool,
    pub waste_moves: bool, pub runs: bool, pub pair_removal: bool, pub foundation: FoundationOrder,
}
pub enum Variant { Klondike(DrawCount), Spider(SuitCount), FreeCell(FreeCellRules), Pyramid(PyramidRules), Yukon(YukonRules), Scorpion(ScorpionRules), Golf, TriPeaks, Canfield, BelleLucie, MonteCarlo(MonteCarloRules), Nestor }
pub struct GolfRules;                                       // zero-sized rule-set marker for Golf (game_list!, T-88)
pub struct TriPeaksRules;                                   // zero-sized rule-set marker for TriPeaks (game_list!, T-88)
pub struct CanfieldRules;                                   // zero-sized rule-set marker for Canfield (game_list!, T-88)
pub struct BelleLucieRules;                                 // zero-sized rule-set marker for La Belle Lucie (game_list!, T-88)
pub struct NestorRules;                                     // zero-sized rule-set marker for Nestor (T-114; GameFamily::MonteCarlo, a `variant` entry of game_list!)
impl Variant {
    pub const ALL: [Variant; /* generated */];               // every offered variant, menu order (generated by game_list!)
    pub const DEFINED: [Variant; /* generated */];           // every defined and storable variant, including hidden unfinished families
    pub fn spec(self) -> VariantSpec;                        // built from self.rules()
    pub fn family(self) -> GameFamily;                       // self.rules().family(); the one dispatch match, Variant::rules, is in game/rules.rs
    pub fn has_stock(self) -> bool;                          // self.rules().facts().stock.is_present()
    pub fn has_reserve(self) -> bool;                        // self.rules().facts().has_reserve
    pub fn from_slug(slug: &str) -> Option<Self>;            // ASCII case-insensitive match on spec.name or spec.aliases
}
pub trait GameRules {                                        // P8-79, T-88/T-89: no default methods; implemented per family in games/<family>/family.rs
    fn family(&self) -> GameFamily;
    fn key(&self) -> &'static str;
    fn facts(&self) -> Facts;
    fn options(&self) -> &'static [OptionDef];
    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game>;
    fn solver(&self) -> Option<SolverRecipe>;
}
pub enum DrawCount { One, Three }
pub enum SuitCount { One, Two, Four }
pub enum FreeCellRules { Classic, BakersGame, EightOff, SeahavenTowers } // P7-10, P7-11: FreeCell family
pub enum FreeCellCells { One, Two, Three, Four }            // P7-10: 1..=4 cells for Classic/BakersGame (default Four)
pub enum PyramidRules { Relaxed, Classic }
pub enum YukonRules { Classic, Russian, Alaska, Moosehide, Australian } // the Yukon family (P4-10a…e)
pub enum ScorpionRules { Classic, Wasp, ThreeBlindMice }     // the Scorpion family (P7-05, P7-57)
pub enum MonteCarloRules { Classic, Thirteens }              // the Monte Carlo family (T-114)

/// Stock counters (P2-06). `recycles` counts waste turned back into the stock (Klondike, Pyramid;
/// Spider is always 0). The first traversal is pass 1, so the pass in progress is `recycles + 1`.
/// `recycles_left`: `None` unlimited (Klondike), `Some(0)` no recycle possible (Spider) or the last
/// one made (Pyramid; Relaxed starts at 2, Classic at 0). `deals_left`: Spider row deals in the stock.
pub struct StockStatus { pub recycles: u32, pub recycles_left: Option<u32>, pub deals_left: Option<u32> }

pub trait Game {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError>;
    fn legal_moves(&self) -> Vec<Move>;
    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move>;  // legal, best first, no duplicates; not every legal move is a candidate
    fn hint(&self, knowledge: HintKnowledge) -> Option<Move>;          // provided: the first candidate
    fn fork(&self) -> Box<dyn Game>;                     // an independent copy
    fn is_won(&self) -> bool;
    fn piles(&self) -> Vec<PileSnapshot>;
    fn stock_status(&self) -> Option<StockStatus>;       // None for a game without a stock (Variant::has_stock)
    fn redeal_status(&self) -> Option<RedealStatus>;     // default None; La Belle Lucie: redeals done and left, state of the merci
    fn forced_finish(&self) -> Option<Vec<Move>>;        // moves that finish a certain win, else None
    fn is_covered(&self, pile: PileRef) -> bool;         // default false; Pyramid and TriPeaks: a card under a card still on the table; Nestor with Reserve cards as a row: a reserve card that is not the open one
}
pub fn deal(variant: Variant, seed: u64) -> Box<dyn Game>;    // the only place that knows all games; default options
pub fn deal_with(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game>;  // asks variant.rules().deal(seed, options); each game reads its own fields
pub enum OptionId { KlondikePasses, KlondikeAnyEmpty, SpiderDealEmpty, FreeCellCells, GolfWrap, GolfKingStops, TriPeaksNoWrap, CanfieldDrawOne, CanfieldPartialMove, BelleLucieMerci, MonteCarloAutoClose, NestorReserveRow }
pub enum OptionValues { Bool, Choices(&'static [&'static str]) } // as_strs(); default at index 0
pub struct OptionDef { pub id: OptionId, pub name: &'static str, pub values: OptionValues, /* private access */ } // bool(), choice(), index(), #[must_use] apply() -> bool, is_default(), value_str() -> Option<&'static str>
pub enum StockPasses { Unlimited, Three, One }            // Klondike passes through the stock (default Unlimited)
pub struct GameOptions {                                   // P6-06, T-53; Default = every rule as before, serde(default)
    pub klondike_passes: StockPasses, pub klondike_any_empty: bool, pub spider_deal_empty: bool,
    pub golf_wrap: bool, pub golf_king_stops: bool, pub tripeaks_no_wrap: bool, pub freecell_cells: FreeCellCells,
    pub canfield_draw_one: bool, pub canfield_partial_move: bool, pub belle_lucie_merci: bool,
    pub monte_carlo_auto_close: bool, pub nestor_reserve_row: bool,
}
impl GameOptions { pub const DEFAULT: Self; pub fn for_variant(self, variant: Variant) -> Self; pub fn is_default_for(self, variant: Variant) -> bool; } // for_variant copies every definition of variant.rules().options() into DEFAULT; is_default_for asks every definition
```

## The `Game` contract

Rules of the `Game` contract:

- `apply` validates, executes and performs automatic effects (flip a card, remove a completed run).
  On `Err` the state is unchanged. No input may panic.
- `legal_moves()` returns exactly the set of moves that `apply` accepts, up to the order of a
  Pyramid pair: `legal_moves()` lists each pair once, `apply` accepts both orders.
- Once `is_won()` is true the game is closed: `legal_moves()` is empty, `hint()` is `None` and
  `apply` returns `MoveError::Unsupported`.
- `hint_candidates()` (T-85) is the ranked list the hints are chosen from: legal moves, best first,
  no duplicates, and the first of them is what `hint()` answers (a provided method, so no game
  writes `hint` any more). A game leaves out the moves its rules refuse on purpose — Klondike never
  empties a foundation, FreeCell never moves a card off the card it builds on — so a candidate is
  not the whole of `legal_moves()`; the tie of equal ranks keeps the order of `legal_moves()`.
  `hint_candidates` is pure and stateless like the rest of the game. Its `HintKnowledge` (T-102)
  only decides whether the look ahead may pass a move that shows the player a card: `Full` may,
  `Player { stock_memory }` and `Rules` may not.
- `fork()` returns an independent copy of the running game (`Box::new(self.clone())` in every
  game), so a caller can apply a candidate and look at the result without touching its own game.
  `Session::hint` and the look ahead of a hint profile use it; nothing else needs it.
- `MoveError` is an expected validation result, not a system error.
- Game modules are `pub(crate)`; the outside world sees only `Game`, `Variant`, `deal` and `Session`.
- `Game` has no supertraits (no `Send`, no `Debug`): the TUI is single-threaded. A bound can be added later.
- `stock_status` is read-only and derived from the game state, so undo, redo, restart and restore
  report the counters of the rebuilt game. Its shape is not serialized: no save format changes.
- `is_covered` (O-105) is read-only and answers whether the card at a pyramid or TriPeaks position is covered by a card still on the table, or a Nestor reserve card is blocked while `nestor_reserve_row` is on, the same rule `legal_moves` uses. Every other game and every non-pyramid or empty pile answers `false`. The TUI uses it only to draw covered cards differently; it never decides a move from it.
- `forced_finish` (P2-07) is pure, deterministic and cheap: it returns the moves that finish the game
  when the rest is a certain win and `None` otherwise (also for a won game). Applied in order through
  `apply` they are all legal and end in `is_won()`; each sequence is replayed on a clone before it is
  returned (`games/finish.rs`), so a bug can only give `None`. The rules are conservative, a winnable
  position outside them gives `None`: Klondike — stock and waste empty and no face-down card, then
  cards go to the foundations; FreeCell — the closure of foundation moves from cells and column tops
  empties the table; Spider — stock empty and every column one same-suit run, then whole runs are joined
  onto the run they continue; Pyramid — a depth-first search over removals only (no draw, no recycle)
  with a budget of 5000 positions; Yukon — no face-down card, then the closure of foundation moves from
  the column tops empties the table; Scorpion — stock and reserve empty and every column one same-suit run, then
  whole runs are joined onto the run they continue; Golf — the same kind of search over column plays only (no stock
  turn), budget 5000 positions; TriPeaks — the same kind of search over peak plays only (no stock
  turn), budget 5000 positions; Canfield — stock and waste empty, then the closure of foundation moves from the reserve and column tops empties the table; La Belle Lucie — the closure of foundation moves from the fan tops empties the fans; Monte Carlo and Thirteens — stock empty, then a depth-first search over pairs, lone kings and closing the gaps, budget 5000 positions; Nestor — every column holds at most one card (all remaining cards available), then greedy pair removals empty the table. `Session::forced_finish` delegates; nothing is applied until the
  caller plays the moves through `Session::apply`.

## Game families

### Rules shared with the solver (P8-60)

`rules.rs` has one definition of each rule that a game and its
solver both need, on plain suit and rank numbers: `fits_by_rule` with a `BuildRule` (`BuildRule::fits` is the
same for two `Card`s), `freecell_run_capacity` with an `EmptyColumn` and a `RunTarget`, and `rank_plays_onto`
with a `RankWrap`. A solver family never writes such a rule again.

### The ladder: the table of Klondike and Yukon

`games/parts/ladder/` holds one generic type, `Ladder<R>`, for every game with seven columns under four foundations
that start with the aces, with or without a stock and a waste. It does all that these games share: the deal, the
legal moves in their order, the check and the execution of a transfer with the flip, the take-back hint, the finish
and `impl Game`. `R: LadderRules` says what differs: `deal`, `talon` (`None` for a game without a stock), `build`,
`empty_column`, `turn_stock`, `hints_stock` and the ranked `HINT_RULES`. `Klondike` is `Ladder<KlondikeRules>`, a small
value with the draw and the two options of the player, and `Yukon` is `Ladder<YukonRules>`. No call below `Game` is dynamic.

The stock is a pile of the table exactly when the game has one. A transfer from it is then `MoveError::Unsupported` and a
transfer onto it `MoveError::TargetRejects`; in a game without a stock both are `MoveError::NoSuchPile`.
The design and its reasons are in [game-parts.md](../game-parts.md).

### The Yukon family (P4-10a)

`games/yukon/` is the ladder with columns whose face-up cards lie in any order. A rule set is a
`YukonRules` value. `variant/parameters.rs` maps it to its building rule (`YukonRules::build` →
`BuildRule`, checked by `BuildRule::fits(top, card)`) and `games/yukon/family.rs` to its deal
(`YukonRules::deal_plan` → `Deal { down: [usize; 7], up: [usize; 7], stock: usize }`, face-down and
face-up cards per column and the cards left for the stock; an assertion at compile time holds that it uses the
whole deck). `games/yukon/mod.rs` holds the deals. Any face-up card moves with every card above it, in or out of sequence; only the bottom
card of the group is checked (`BuildRule::fits` on a column top, a king on an empty column, one card
to a foundation). A foundation card may come back to a column. Classic: `BuildRule::DownAlternating`,
`down = [0, 1, 2, 3, 4, 5, 6]`, `up = [1, 5, 5, 5, 5, 5, 5]`. Russian Solitaire: the same deal with
`BuildRule::DownSameSuit`. Alaska: `BuildRule::UpOrDownSameSuit` (one rank higher or lower, same suit), the
classic deal. Moosehide: `BuildRule::DownOtherSuit` (one rank lower, any suit but the top card's own),
the classic deal. Australian Patience: `BuildRule::DownSameSuit`, `down = [0; 7]`, `up = [4; 7]`,
`stock = 24`; a rule set with `stock > 0` (`YukonRules::has_stock`) also has the stock and waste piles
(`PileRef::Stock`, `PileRef::Waste` in `piles()`), `Move::Stock` turns one card onto the waste (an empty
stock is `MoveError::StockEmpty`; the waste never goes back, one pass only), the waste top moves to a
column or a foundation, and `stock_status` reports `recycles_left: Some(0)`. The forced finish needs
the stock and the waste empty as well. The hint ranks a foundation move (also from the waste), then a
group that uncovers a face-down card, then a group that leaves a card it does not fit on (or empties
a column), then the waste onto a column, and last the stock turn; it never moves a group that already
rests on a card it fits, so following the hints cannot cycle.

### The Scorpion family (P7-05, P7-57)

`games/scorpion/` plays Scorpion (`Classic`), Wasp (`Wasp`) and
Three Blind Mice (`ThreeBlindMice`) with one engine. `ScorpionRules::empty_column` and the
numbers of columns and reserve cards are in `variant/parameters.rs`, `ScorpionRules::deal_plan` in
`games/scorpion/family.rs`, and `games/scorpion/setup.rs` holds the deals.
Scorpion and Wasp: seven columns of seven cards (the first four
hold 3 face-down cards under 4 face-up ones, the other three all face up) and 3 cards in the stock.
Columns build down in the same suit; any face-up card moves with every card above it in any order
(nothing goes onto an ace); exposed face-down cards flip. Scorpion takes only a king on an empty
column; Wasp takes any card or group. `Move::Stock` deals the 3 stock cards face up onto the first
three columns at any time (also with empty columns; `stock_status` reports `deals_left`). A complete
king-to-ace same-suit run at the end of a column moves automatically to a foundation; won at 4 runs.
Three Blind Mice: ten columns of five cards (the last three hold 3 face-down cards under 2 face-up
ones, the other seven all face up), no stock, the empty-column rule of Scorpion, and the last two
cards face up in the reserve: `PileRef::Cell(0..2)`, whose card may go onto a column that takes it
and which refuses every card, also when empty (`MoveError::TargetRejects`). The interface names these
cells "Reserve 1" and "Reserve 2" (`Variant::has_reserve`, `announce::pile_name(variant, pile)`).

### Golf (P5-04)

`games/golf/`. Seven columns of five face-up cards (`PileRef::Tableau(0..7)`), a stock
and one waste (`PileRef::Stock`, `PileRef::Waste`), no foundation. The deal turns the first stock card
onto the waste, so 16 cards stay in the stock. The only card move is `Move::Transfer { from:
Tableau(i), to: Waste, count: 1 }`, legal when the column top is one rank higher or lower than the
waste top, in any suit. A king and an ace are **not** adjacent by default (`GameOptions::golf_wrap` makes them so):
`rules::rank_plays_onto` with a `RankWrap` is the rule, shared by Golf, TriPeaks and their solvers. `Move::Stock` turns one card onto the waste; an empty stock is
`MoveError::StockEmpty` and the waste never goes back (one pass), so `stock_status` reports
`recycles_left: Some(0)`. Cards never leave the waste. The game is won when every column is empty,
whatever is left in the stock. The hint is the play from the tallest column (the lowest on a tie),
else the stock turn.

### TriPeaks (P6-05)

`games/tripeaks/`. 28 cards dealt into three overlapping peaks (`PileRef::Pyramid { row, index }`,
rows of 3, 6, 9 and 10; only row 3 starts face up, a card flips face up once both cards covering it
are gone), a stock of 23 and one waste started with 1 card (`PileRef::Stock`, `PileRef::Waste`), no
foundation. `Move::Transfer { from: Pyramid { .. }, to: Waste, count: 1 }` is legal when the
uncovered peak card is one rank higher or lower than the waste top in any suit, with King–Ace
wrapping by default; `GameOptions::tripeaks_no_wrap` turns the wrap off per game (`TriPeaks.wrap`). `Move::Stock` turns one card onto the
waste with no redeal (`recycles_left: Some(0)`). Cards never leave the waste. Won when all 28 peak
cards are cleared. The hint prefers a play that uncovers a parent card or opens follow-up plays,
else the stock turn.

### Canfield (P8-05, T-98)

`games/canfield/`, composed from the shared generic parts under `games/parts/`
(`Reserve`, `BaseFoundations`, `Talon`) and wrapping predicates in `rules.rs`. 13 face-up cards form the
reserve (`PileRef::Cell(0)`, only its top card plays, nothing builds on it), 1 card starts the first
foundation and fixes the deal's base rank for all four foundations (`FoundationOrder::BaseUp`), 4 face-up
cards start the four columns (`PileRef::Tableau(0..4)`), and 34 cards form the stock (`PileRef::Stock`,
`PileRef::Waste`). Foundations build up in suit from the base rank, wrapping King to Ace, to 13 cards
each, and never give cards back. Columns build down in alternating colours round the corner (King on Ace);
only a whole column moves onto another column unless `GameOptions::canfield_partial_move` allows moving
any ordered top run. An empty column refills immediately from the reserve; once the reserve is empty, the
top waste card or a column may fill it. The stock turns three cards (or one with
`GameOptions::canfield_draw_one`) with unlimited recycles. Won when all 52 cards reach the foundations.
The solver covers both options ([Solver](#solver)).

### La Belle Lucie (P9-06, T-98)

`games/belle_lucie/`, composed from the shared generic parts under
`games/parts/` (`BaseFoundations<4>` at `Rank::Ace`, `Fans<18>`, `RedealPool`). All 52 cards start face
up in 17 fans of three cards and 1 fan of one card (`PileRef::Tableau(0..18)`), with 4 ace-up
foundations (`PileRef::Foundation(0..4)`) and no stock or waste (`StockKind::None`, `has_redeal: true`).
Single top cards move onto foundations or onto non-empty fans one rank higher in the same suit; empty
fans stay empty. `Move::Redeal` gathers remaining fan cards, shuffles deterministically from `(seed,
redeal_number)` (undo-safe), and redeals in threes up to twice per game (`Game::redeal_status()` reports
`RedealStatus { redeals_done, redeals_left, merci }`). With `GameOptions::belle_lucie_merci` on, once
after the last redeal `Move::Extract { from, index, to }` pulls one buried card onto an accepting
foundation or fan. Won when all 52 cards reach the foundations. No solver (`has_model` is `false`).

### The Monte Carlo family (T-114)

Three games that only remove cards: Monte Carlo and Monte Carlo Thirteens (`games/monte_carlo/`) and Nestor
(`games/nestor/`, a variant of its own in the same family). Removed cards go to one pile
(`PileRef::Foundation(0)`), nothing is built, and a game is won when all 52 cards are there. The rule of a pair
(`PairRule`) and the table (`Grid`) are shared parts of `games/parts/`.

**Monte Carlo and Thirteens.** 25 face-up cards lie in a grid of 5 × 5 (`PileRef::Tableau(0..25)`, row by row) and 27
form the face-down stock. `Move::Remove` takes two cards that touch: side by side, one above the other or at a corner.
In Monte Carlo they have the same rank. In Thirteens their values add up to 13, and a king leaves alone
(`second: None`). `Move::Stock` closes the gaps: the cards move up in reading order and the stock fills the places left at the
end. It is legal only when it would change the grid, and the stock is used once (`recycles_left: Some(0)`). With
`GameOptions::monte_carlo_auto_close` on, the same happens after every removal and `Move::Stock` is not legal.
Two cards that do not touch are refused with `TargetRejects`, a wrong pair with `NotAPair`.

**Nestor.** Eight face-up columns of six cards (`PileRef::Tableau(0..8)`) and a reserve of four single face-up
cards (`PileRef::Cell(0..4)`), without a stock. The deal never puts a rank twice into one column: a card whose rank is
already there waits for the next column (`setup.rs`). Any two free cards of the same rank leave together, wherever they lie; free are the
last card of a column and the reserve. With `GameOptions::nestor_reserve_row` on, only the last card left in the
reserve is free, and the others are refused with `Blocked`. Empty places stay empty.

The hints offer pairs before closing the gaps; in Nestor pairs from the tallest columns come first. The solver covers
all three games and both options ([Solver](#solver)).

## Solver

The solver (P2-08, `crate::solver`, decision T-29) answers whether a deal, or a position of a game of it,
can be won:

```rust
pub enum Verdict { Winnable { moves: Vec<Move> }, Unwinnable, Unknown }
pub struct SolveBudget { pub nodes: u64 }                 // a count of generated positions, never time
impl SolveBudget { pub const fn nodes(n: u64) -> Self; pub fn default_for(v: Variant) -> Self; pub fn default_for_with(v: Variant, o: GameOptions) -> Self } // default_for[_with] asks default_budget[_with]
pub fn default_budget(variant: Variant) -> Option<u64>; // asks default_budget_with(variant, GameOptions::DEFAULT)
pub fn default_budget_with(variant: Variant, options: GameOptions) -> Option<u64>; // asks variant.rules().solver().map(|r| r.budget_for(options.for_variant(variant))); Some(nodes) for every modeled variant, None for any variant without a recipe; each family budget stands in its family.rs (with Klondike option-aware overrides in solver_models/klondike/)
pub fn solve(variant: Variant, seed: u64, budget: SolveBudget) -> Verdict;
pub fn solve_with(variant: Variant, seed: u64, options: GameOptions, budget: SolveBudget) -> Verdict;
pub fn solve_report(variant: Variant, seed: u64, budget: SolveBudget) -> Report;   // + nodes used
pub fn solve_report_with(variant: Variant, seed: u64, options: GameOptions, budget: SolveBudget) -> Report;
pub fn solve_from(variant: Variant, seed: u64, played: &[Move], budget: SolveBudget) -> Verdict;  // O-115
pub fn solve_from_with(variant: Variant, seed: u64, options: GameOptions, played: &[Move], budget: SolveBudget) -> Verdict;
pub fn solve_from_piles(variant: Variant, options: GameOptions, piles: &[PileSnapshot], stock_status: Option<StockStatus>, budget: SolveBudget) -> Verdict;
pub struct Report { pub verdict: Verdict, pub nodes: u64, pub stopped: bool }
pub const STOP_POLL_NODES: u64 = 1024;                     // candidates between two questions to `stop`
pub const HEAVY_THRESHOLD_BYTES: usize = 10 * 1024 * 1024; // heap threshold above which only one heavy search runs across lanes
pub fn solve_stoppable(variant: Variant, seed: u64, played: &[Move], budget: SolveBudget,
                       stop: &dyn Fn() -> bool) -> Report; // P8-59, T-70: the cooperative stop
pub fn solve_stoppable_with(variant: Variant, seed: u64, options: GameOptions, played: &[Move],
                            budget: SolveBudget, stop: &dyn Fn() -> bool) -> Report;
pub fn has_model(variant: Variant) -> bool;                // variant.rules().solver().is_some(); false: Unknown at once, 0 nodes
pub fn is_heavy_search(variant: Variant, options: GameOptions) -> bool; // asks variant.rules().solver().is_some_and(|r| r.is_heavy(options.for_variant(variant)))
pub struct SolverRecipe { /* private budget, budget fn, covers fn, heavy fn and monomorphized search fn */ } // P8-79, T-88/T-89: budget(), budget_for(variant_options), covers(variant_options), is_heavy(variant_options)
```

Every variant except La Belle Lucie has a model. Canfield (P9-28, decision T-82) is one packed 128-bit
best-first model (`solver_models/canfield/`) for both values of both options, searched with
`VisitedTable<u128>` at 400,000 nodes (heavy). It counts ranks from the deal's base rank, so the shared
foundations, columns and talon serve it unchanged; the refill of an emptied column from the reserve
belongs to the step that emptied it, and the stock turns before a waste play belong to that play. A card
goes home at once when both cards that could lie on it are home, or when every card at least two ranks
below it is home (not for the base card and the rank above it); the waste card only with one card a turn, because
otherwise the play shifts the later turns. The only step left out moves a whole column onto an empty
one, which changes nothing, so an exhausted space is a proof. The Scorpion family (P9-27, decision T-82) is one packed 128-bit
best-first model (`solver_models/scorpion/`) for Scorpion, Wasp and Three Blind Mice: columns build down
in the same suit, complete king-to-ace runs collect automatically to the foundations, `Move::Stock`
deals the three stock cards onto the first three columns at any time (even onto empty columns;
those columns stay ordered in the canonical key and empty-column targets while the stock holds
cards), and `may_finish` matches `forced_finish` when stock and reserves are empty and every column
is a single same-suit run. Scorpion and Three Blind Mice (`EmptyColumn::KingOnly`) run a sound
face-down dependency-cycle dead check in `Model::is_dead` and search with `VisitedTable<u128>`
via `SolverRecipe::best_first_table` at 400,000 nodes (heavy); Wasp (`EmptyColumn::Any`) searches
with a reserved `HashSet` at 100,000 nodes (light). The Yukon family (P4-10f, P8-61, decision T-41) is one model for all five rule
sets, which reads the building rule from `YukonRules::build` (`rules::BuildRule`): a
card goes home at once when every card the rule lets onto it is home, and every card the rule lets
onto those, Australian Patience plays a
waste card together with the stock draws before it (one pass), and moves back from a foundation are
omitted for the same-suit-down rules (Russian Solitaire, Australian Patience) and for cards safe at
home, staying in the search for unsafe cards of Yukon, Alaska and Moosehide for completeness. Golf (P5-04, decision T-45) is a depth-first model whose position is
the column heights, the stock size and the rank of the waste top; no move is safe to make at once, so
every play and the stock turn are steps, plays first, and the space is small enough that most deals
are exhausted. It covers every combination of `GameOptions::golf_wrap` and
`GameOptions::golf_king_stops` (P7-13): the dead-position check follows the wrap, and with king
stops it counts the rank groups of the non-king ranks separately so a king cannot bridge them.
TriPeaks (P6-05) is a depth-first model whose position is the 28-bit peak mask, the
stock size and the rank of the waste top, with a rank-group dead-position check that follows
`GameOptions::tripeaks_no_wrap` (P7-13). FreeCell (P2-09) is a best-first model whose position is
the columns, cells and foundations, with a layout parameterized by active columns, active cells
and parent bits. Classic and Baker's Game cover every `GameOptions::freecell_cells` (`One` to
`Four`), and `FromStart` refuses a snapshot whose cell count disagrees with the option; Eight Off
and Seahaven Towers ignore the option (narrowed away by `GameOptions::for_variant`). The solver
covers every option of `GameOptions` on every variant that has a model (P7-13);
`SolverRecipe::covers` remains the gate for a future recipe with narrower coverage. An option
that can make a dead test or a layout unsound switches it (T-70): Klondike with any card on an
empty column stores 24-byte codes, Spider with a deal onto empty columns drops its "fewer than ten
cards" dead test, Golf with king stops and TriPeaks without the wrap build their rank groups for
that rule. The default budget follows the options only for Klondike with limited stock passes
(350,000 instead of 100,000, the most that keeps the two lanes under 32 MiB). Verdicts and times
for seeds 0-49 of every option are in T-29.

The Monte Carlo family has two depth-first models (`solver_models/monte_carlo/`), each for both values of its
option. Monte Carlo and Monte Carlo Thirteens share one: closing the gaps never changes the order of
the cards, so a position is the set of the cards that are left (52 bits), the places of the grid
that are taken (25) and the option (1). Removals between two closings do not hinder each other and are
searched in one order only; when gaps close by themselves (`monte_carlo_auto_close`) every order is
searched, because a pair can bring an earlier one together. A free King of Thirteens is an ordinary step:
it can hold later cards one place further on. A position is dead when some card can never touch a partner
even if every card that can leave had left. Nestor (`monte_carlo/nestor/`) is the height of its eight
columns, its four reserve cards and the option (29 bits). A rank none of whose cards is covered goes at
once; under `nestor_reserve_row` a reserve card that waits for its turn counts as covered. A position is dead when
taking away every card with an open partner, again and again, does not empty the table. The keys hold no
card, so they mean something only together with the deal of their search. Which of several equal ranks is
left does not matter in Monte Carlo and Thirteens: all such positions share the key of the earliest cards of the deal
with these ranks in this order. The budgets are 400,000 positions
for Monte Carlo and Thirteens and 50,000 for Nestor; both are light.

`solve_from` (O-115, T-47) judges the position reached by `played` on a fresh `deal` (default
`GameOptions`); `solve_from_with` judges the position reached by `played` on `deal_with` under
`options` (narrowed with `GameOptions::for_variant`), returning `Unknown` at 0 nodes when
`SolverRecipe::covers` rejects them. `SolveBudget::default_for_with` returns the option-aware default node budget (`default_budget_with`). Their `Winnable` moves
start at that position, without `played`; a won position gives `Winnable` with no moves, and an
illegal move in `played` gives `Unknown`. `solve` and `solve_with` are the cases with nothing
played. The search itself
(`solver/position_search.rs`, `search_from_piles`) takes `options` along with `piles()` and `stock_status()`.
Every family is described by `GameRules` (Yukon and Golf in P8-79, the rest in P8-80) and dispatch
goes through `Variant::rules()` (P8-81; see [games.md](games.md)); the families run through
their `SolverRecipe` (`solver_models/recipe.rs`), which binds a
concrete `Model` (`FromStart`) and strategy into one function pointer so the inner search loop stays
statically monomorphized.

`solve_stoppable` (P8-59, T-70) is `solve_from` with a report and a stop signal that the caller
builds (a cancel flag, a deadline); `oxysol-core` gets no clock, thread or atomic. Every driver
(depth-first, best-first, weighted best-first, beam) receives the signal with the engine's
finishing moves in one injected `search::Hooks` and asks it through `search::poll::Poll`: at
its first candidate child and then once every `STOP_POLL_NODES` candidate children it examines.
Every candidate counts, also a duplicate or a dead position that adds no node, and the count is
the poll's own, never a bit mask on the node count, so a stretch of duplicates and a driver that
starts at any node count (after the depth-first probe of Klondike, between the Spider phases)
still ask on time. At the first
`true` the search ends within one interval as `Unknown` with `stopped: true`, which proves
nothing and must not be stored as a proof; a later phase of a search does not start. A signal
that never answers `true` gives the verdict and node count of `solve_from`.

Pure and deterministic: the same input gives the same verdict, moves and node count. `played` and
then the `Winnable` moves are replayed on a fresh `deal_with` and must end in `is_won()`,
otherwise the answer is `Unknown`.
`Unwinnable` only when the search space was exhausted within the budget (no pruning drops a line a
win could need) or the root itself fails a sound `Model::is_dead`; otherwise `Unknown`. Every
search enters through one shared `settled` root gate in `search::complete` (safe auto-moves,
immediate win check, then `Model::is_dead` before any driver allocates, hashes or stores the root),
and all four drivers (`depth_first`, `best_first`, `weighted_best_first`, `beam`) call
`Model::is_dead` on every child before inserting into the visited set, counting or storing it;
TriPeaks delegates its circular rank-group check and Pyramid delegates its blocked-partner check
to `Model::is_dead`. `Outcome::Exhausted` carries
a zero-sized proof token whose constructor is private to `search::complete` (depth-first,
best-first and the shared root gate); pruned drivers (`weighted_best_first`, `beam`) and pruned
plans (`spider::multi`, run via `search::run_pruned`) return `PrunedSearched`/`PrunedOutcome`,
which has no `Exhausted` variant, so an exhausted pruned search can never become `Unwinnable`,
while a provably dead Spider 2- or 4-suit root answers `Unwinnable` at the shared root gate
(P8-60, T-70). On the hot search loop, `Model::apply` mutates only the solver state without
building engine `Move`s or touching a `Vec<Move>`; when a win or `may_finish` is reached, cold
`Model::replay` expands the winning steps into engine `Move`s once (every family shares one
transition and settle implementation parameterized by `search::MoveSink`, with zero-sized
`NoMoves` on the hot path and `Vec<Move>` on replay). The solver sees the whole deal (face-down cards and stock
order), so "winnable" means thoroughly solvable. Each game has a compact model of its rules built
from `piles()`; the search never calls the engine except for the replays and for `forced_finish`,
which ends the search early when a model predicts a certain win. The Spider stock deals another
card onto each column, so the order of the columns matters until the last deal; a search that takes
them for alike is much smaller, but it can miss a win. Spider with 1 suit therefore searches twice
(`QuickPass`, `search::run_quick_then_complete`, via `SolverRecipe::quick_then_complete`): first
with the columns alike, and only when that search is exhausted without a win, again with every
column that still gets a stock card in its place, in the key and in the steps. The two share one node
budget and one stop signal, which is also asked between them; the visited set of the first is freed
before the second starts, and only the second can answer `Unwinnable`. With an empty stock one search is enough. The pruned search of 2 and 4 suits takes the
columns for alike throughout, because it proves no loss. Spider with 1 suit, Pyramid
Classic, Golf, TriPeaks and the Monte Carlo family use a depth-first search, while Klondike, FreeCell, Pyramid Relaxed,
the Yukon family, the Scorpion family and Canfield use a best-first search (with a 5,000-node depth-first probe for Klondike
and for Yukon Classic, Alaska and Moosehide, via `SolverRecipe::probe_then_best_first`); Golf and Nestor keep exact 32-bit keys, Monte Carlo and Thirteens exact 128-bit keys, and TriPeaks and
Pyramid keep exact 64-bit keys in the visited set (the whole position relative to the root of the
search, in fixed bit fields), and the other games keep 128-bit canonical keys (column and cell
order ignored, except for columns that still get a stock card in Scorpion, Wasp and the complete
search of Spider). Best-first, weighted best-first and
beam share one generic node store (`search/store/`: `StateCodec<M>`, `Whole`, `Chunks<T>`,
`Node<C>`, `NodeArena` and `OpenHeap`; non-`'static` models such as `Position<'a>` are supported):
each node holds `{ code: C, parent: u32, depth: u16, step: u16 }` with root at index `0` (16 B
with `u64`, 24 B with `[u64; 2]`, 32 B with `[u64; 3]`, 104 B with Spider's `[u8; 96]`), packing
steps through `Model::pack_step` / `Model::unpack_step`. Each family lists its own step fields and
builds the code from the shared parts in `search/step_bits.rs` (a range-checked `Field`, a run, a
draw or a play). Pyramid packs positions into an exact `u64` (59 bits, no check bits,
`solver_models/pyramid/layout.rs`, searched with `VisitedTable<u64>` via `SolverRecipe::best_first_table`),
Klondike packs positions into `[u64; 2]` (128 bits: 117 payload bits for default options and 119
bits with limited `klondike_passes`) or `[u64; 3]` (192 bits when `klondike_any_empty` is on,
extending each column base from 4 to 6 bits, `solver_models/klondike/layout/`), covering all
combinations of `klondike_passes` and `klondike_any_empty` across draw 1 and draw 3 (P7-13); Yukon packs Russian Solitaire (92 bits) and Australian
Patience (121 bits, searched with `VisitedTable<u128>` via `SolverRecipe::best_first_table`) into
`[u64; 2]` and Classic, Alaska and Moosehide (148 bits) into `[u64; 3]` (`solver_models/yukon/layout/`),
the Scorpion family into `[u64; 2]` (`solver_models/scorpion/layout/`: Classic 99 payload + 29 check
bits, Wasp 113 + 15, Three Blind Mice 94 + 34), Canfield into `[u64; 2]` (`solver_models/canfield/layout/`:
110 payload + 18 check bits), FreeCell into `[u64; 3]` (192 bits,
`solver_models/freecell/layout/`, for one to eight cells and eight or ten columns, P7-13) and Spider
into `[u8; 96]` (`solver_models/spider/layout/`, covering
`GameOptions::spider_deal_empty` across 1, 2 and 4 suits and disabling the "fewer than ten
cards on the table" dead check when enabled, P7-13) relative to
the root (`solver_models/packed/` defines the `Word` trait for `u64`, `[u64; 2]` and `[u64; 3]`, and
writes and checks the fields). A root that does not fit its codec is searched with `Whole`
positions; any codec failure, out-of-range or invalid step code, or `parent`/`depth` bound
overflow ends the search cleanly as `Unknown` without panicking or claiming exhaustion. Spider
with 2 and 4 suits mostly answers `Unknown`. `SolveBudget::default_for` is tuned to about half a
second per deal in a release build; `SolveBudget::default_for_with` raises Klondike to 350,000
positions when `klondike_passes` is `Three` or `One` while staying within the 32 MiB paired-lane
cap and T-100 time targets.

`solver_models/board/` holds the parts a table is made of: `Foundations`, `Columns<COLUMNS, DEPTH>` with
their face-down counts, `Talon<CARDS>` (drawn once or with unlimited/finite cycling redeals), `settle_foundations`
(covering both draw-1 waste settling and draw-3 column-only settling) and `settle_with_cells`. It
names no game. `board/steps/` holds the steps of a table with columns, foundations and a talon: their list, their packing
into 16 bits and their scores. Klondike and Yukon use all of it, each with its own rules of acceptance, of moves back from a
foundation and of the talon; Canfield uses the packing of the talon. A model composes the parts and passes its own `is_safe` to the loop, because when
a card may stay home for good depends on the rules; no game's test may serve another. Yukon,
Scorpion, Spider, FreeCell, Klondike and Canfield are built on it (P8-60, O-137, P9-27, P9-28).

Every model is held to one contract by `solver_models/tests/` (P8-60), with one list of models in
`models.rs`. `contract.rs` plays the steps of `steps` and `ranked_steps` and the moves of `settle`
on the engine and compares the positions, compares `apply` with `replay`, confirms `may_finish`
with `forced_finish`, and reads all 65,536 step codes. `contract/codecs.rs` gives a family the
checks of its own layout: the round trip, a code that is damaged or lost (the search ends as
`Unknown`, never as a proof) and, as a separate check that only a code with check bits needs,
every flipped bit. `oracle.rs` is the only exhaustive search: it walks the engine or a naive copy
of the rules (`Table`), never a model, and judges each claim of the solver: a position the dead
test gives up is lost, a win is a win, and an exhausted space holds none. A new family is added to
`models.rs`, runs these checks, and supplies only its extreme steps and its small positions.

### How hard a win is (T-107)

`curated::rating::level_of_win(variant, seed, options, played, &Report, stop) -> Option<Difficulty>` gives a
win of the solver one of the five levels of the curated deals. It reads the report of the search that
has already run and starts no other. `None` means no level: the report holds no win, or the rules in
play are not rated.

- **Measures** (`Measures`): `effort`, the positions the solver generated; `length`, the moves of the
  win it found; `hints_win`, whether the rule hints alone win from the position (`rating::hints_win`,
  at most 2,000 steps, ending at a repeated position or when no hint is left).
- **Score:** 0.6 × the place of the effort + 0.4 × the place of the length − 300 when the hints win. A
  place is 0 to 1000 on a scale of 21 points per set of rules (`SCALE_POINTS`), interpolated between
  them; a value that several points share lies in their middle. Four limits (`LEVEL_LIMITS`) cut the
  scores into five levels.
- **Cost:** the hints are played once, after a win only, and not at all when the win is very easy
  without them, because they can only lower the score. `stop` is asked before every move of that
  game; a level worked out while it answered yes is thrown away.
- **Rules:** `Limits::of(variant, options)` finds the limits by the variant and the options that differ
  from its defaults. A set of rules without limits of its own is never read on the limits of another:
  Baker's Game with one cell has too few winnable deals, and the wins of Thirteens with gaps that close by
  themselves are too much alike (all have the same length).
- **Position in play:** its win is read on the scale of whole deals under the same rules, so the levels of
  the rest of a game become easier as the game goes on.

`curated/limits.toml` holds the limits for people, with a comment on how they were measured. The engine
reads no files and has no TOML parser, so `cargo xtask-art win-levels` writes the same numbers into
`curated/limits.rs`, and a test in `xtask` compares the two. Run the command again after a change to a
solver, a default budget, a rule option or the rule hints. `crates/core/tests/curated_seeds.rs` solves
the curated deals and fails when one no longer gets the level it is listed under: the first very easy deal of
every variant in the normal suite, all of them in the ignored `every_curated_seed_is_winnable_and_replays`,
which is run by hand in a release build. A faster unit test holds the limits against the measures written in
[curated-seeds.md](../curated-seeds.md).

## Serialized names

Serialized names are snake_case: `{"klondike":"three"}`, `{"free_cell":"classic"}`, `{"free_cell":"bakers_game"}`, `{"free_cell":"eight_off"}`, `{"free_cell":"seahaven_towers"}` (legacy `"free_cell"` also deserializes as Classic), `{"pyramid":"classic"}`,
`{"yukon":"classic"}`, `{"yukon":"russian"}`, `{"yukon":"alaska"}`, `{"yukon":"moosehide"}`, `{"yukon":"australian"}`, `{"scorpion":"classic"}`, `{"scorpion":"wasp"}`, `{"scorpion":"three_blind_mice"}`, `"golf"`, `"tri_peaks"`, `"canfield"`, `"belle_lucie"`, `{"monte_carlo":"classic"}`, `{"monte_carlo":"thirteens"}`, `"nestor"`.

## Session and history

The session implements history by replaying the move log from the seed (decision T-03):

```rust
pub struct SessionRecord { pub variant: Variant, pub seed: u64, pub options: GameOptions, pub moves: Vec<Move>, pub cursor: usize }  // options: serde default, omitted when default
pub enum HintAnswer { Move(Move), NoWinPossible, NoMove }  // what a hint says now (P8-30)
pub enum RestoreError {
    CursorBeyondMoves { cursor: usize, len: usize },
    MoveRejected { index: usize, source: MoveError },        // replay of the log failed at `index`
}

impl Session {
    pub fn new(variant: Variant, seed: u64) -> Self;                          // default options
    pub fn with_options(variant: Variant, seed: u64, options: GameOptions) -> Self;  // normalized to the variant; undo, restart and restore keep them
    pub fn restore(record: SessionRecord) -> Result<Self, RestoreError>;
    pub fn record(&self) -> SessionRecord;
    pub fn apply(&mut self, mv: Move) -> Result<(), MoveError>;   // truncates the redo tail
    pub fn probe(&self, mv: Move) -> Result<(), MoveError>;       // tries mv on a copy; changes nothing
    pub fn undo(&mut self) -> Result<bool, RestoreError>;   // Ok(false) at the start; Err when the log no longer replays
    pub fn redo(&mut self) -> Result<bool, RestoreError>;   // Ok(false) at the end; Err when the logged move is refused
    pub fn can_undo(&self) -> bool;                               // cursor > 0
    pub fn can_redo(&self) -> bool;                               // cursor < moves.len()
    pub fn restart(&mut self);                                    // same deal, empty history
    pub fn game(&self) -> &dyn Game;
    pub fn legal_moves(&self) -> &[Move];                         // worked out once per position, then kept
    pub fn hint(&self) -> Option<Move>;                           // the hint under the session's knowledge (T-102); pure
    pub fn hint_answer(&self) -> HintAnswer;                      // wraps hint() and adds NoWinPossible once proven (P8-30); pure
    pub fn rule_hint(&self) -> Option<Move>;                      // the rule candidates only, never the solver; for every redraw
    pub fn set_hint_knowledge(&mut self, knowledge: HintKnowledge) -> Result<(), RestoreError>;  // drops the kept hints only when the value changes; Err when the log no longer replays
    pub fn hint_knowledge(&self) -> HintKnowledge;
    pub fn played(&self) -> &[Move];
    pub fn forced_finish(&self) -> Option<Vec<Move>>;
    pub fn variant(&self) -> Variant;
    pub fn seed(&self) -> u64;
    pub fn options(&self) -> GameOptions;
    pub fn moves_made(&self) -> usize;                            // applied moves = the cursor; undo takes one back
}
```

`restore` validates the whole log, including the redo tail after `cursor`. A rejected `apply` changes
neither the game nor the history. `probe` tries a move on a copy of the game and changes nothing —
not the position, the undo and redo history, the counters or the kept answers — and its answer is
the one `apply` would give now, so the interface asks it instead of replaying the log to learn why
a move is refused. `undo` replays `moves[..cursor - 1]` from the seed; `redo` applies
the next move to the live game. Both return `Ok(false)` only at the start or end of the history
(T-120); a replay failure returns `Err(RestoreError::MoveRejected)` and the session stays exactly as
it was. `set_hint_knowledge` reports a failed replay when it rebuilds the stock memory the same way,
also leaving the session unchanged. The application logs that failure once with `tracing` and shows
the damaged-save message (`common.error.resume`), while `crates/core` stays free of logging. Tests
inject a toy game through crate-private constructors that take a deal function; the public API only
offers `new` and `restore`, which use `deal`.

`Session` also keeps one position key beside the move log: the key of the deal and one after each
move, so as many keys as moves plus one (T-85). The key is a hash of `piles()` — every pile,
its card ids and which cards are face up — and it is derived, never saved, so the record format does
not change. A new move truncates the keys together with the moves; undo and redo only move the
cursor, because the positions the game has had are always `..=cursor`. `Session::rule_hint` asks the
game for its candidates, applies each to a `fork` and takes the first whose position is not among those
keys, so following the hints cannot walk in a circle (a full stock round that returns to the deal is
such a repeat); it returns `None` when every candidate repeats. Every hint is pure: the game, the
record and the keys are unchanged.

### What a hint may know

`Session::hint` answers by the session's `HintKnowledge` (T-102, `crates/core/src/session/hint.rs`):

- `Rules`: exactly `rule_hint`.
- `Full`, or `Player { .. }` when nothing is unknown to the player (no face-down card, no stock card
  outside the stock memory): the first move of `solve_from_with` at `HINT_BUDGET` (40,000 positions).
- `Player { stock_memory }` with unknown cards: `SAMPLE_WORLDS` (5) completions of the unknown cards
  are searched with `solve_from_piles` at `SAMPLE_WORLD_BUDGET` (3,500 positions each). The
  completions come from a deterministic generator seeded only by the visible state and the stock
  memory, never by the deal seed (`session/{position,sample,vote}.rs`). A first move wins the vote with at least
  `VOTE_QUORUM` (3) worlds, and it replaces the rule hint only by a clear margin (`session/vote.rs`):
  against `Move::Stock` as the rule move the quorum is enough, against a rule move that shows a card
  it needs `REVEALING_RULE_QUORUM` (4) worlds, and against any other rule move it must win `CLEAR_MARGIN` (2) more completed worlds after it than after the rule move.
- In every case the solver's move must be legal in the real game and lead to a new position; otherwise,
  and for a variant without a solver model or an option the solver does not cover, the answer is
  `rule_hint`.

The stock memory (`session/stock_memory.rs`) is derived move by move from what the player saw: the
last `stock_memory` stock cards seen, each with its place in the talon, so Klondike draw 3 keeps its
triples. It is kept per position beside the keys, so undo, redo, restart and restore give the memory
of that point and never a card from an undone draw. The in-play "from here" answer (O-115) always
uses full knowledge; the knowledge applies only to hints.

### Answers kept per position

The answers of a position — `legal_moves`, `rule_hint`, `hint` and `hint_answer` — are worked out at the first question
and kept in `OnceCell`s beside the game, not in the record (T-85). Every change that moves the position
(`apply`, `undo`, `redo`, `restart`) drops them in one place after it succeeds, so a refused move keeps
them and a redraw of an unchanged position asks the game nothing; `set_hint_knowledge` drops `rule_hint`,
`hint` and `hint_answer` only when the value changes. The TUI calls `Session::legal_moves`
and `Session::rule_hint` for what the board shows on every redraw, and `Session::hint` (or
`Session::hint_answer`) only when the player asks for a hint, so the solver never runs per frame (T-85, T-102).

### Hint answers

`Session::hint_answer` returns a `HintAnswer` (contract added in P8-30):

- `HintAnswer::Move(mv)` when `Session::hint()` returns `Some(mv)`.
- `HintAnswer::NoWinPossible` only when `Session::hint()` returns `None` (no candidate brings anything
  new), the game is not won, and a complete search of all legal moves from the current position
  (`crates/core/src/session/no_win.rs`, `NO_WIN_SEARCH_LIMIT` = 600 distinct positions) proves that
  every path stays inside a closed circle without revealing an unknown card, drawing an unknown stock
  card, or reaching a win (a stock that has been turned through once is known). When the position
  limit is reached first, nothing is claimed.
- `HintAnswer::NoMove` when no usable move was found and no impossibility was proven (including a won
  game or a search that hit its position limit).

`hint_answer` reuses the cached `Session::hint()` result when computing its own `OnceCell`, so
calling both on the same position asks the game and the solver at most once.

## Serialized types

Serialized types (`SessionRecord`, `Move`, `PileRef`, `Variant`) have stable serde names.

## Notation

The codes of the snapshot (P8-34, decision T-77) live in `notation`, pure and with English
descriptions that are data for the export, never UI text (P8-35):

```rust
pub const FACE_DOWN: &str = "XX";                                 // a face-down card in the player view
pub enum CardCode { FaceUp { suit: Suit, rank: Rank }, FaceDown }  // text(), description()
pub fn card_code(card: Card) -> String;                            // `AS`, `TH`
pub fn player_card_code(card: TableCard) -> String;                // `XX` when the card lies face down
pub fn read_card(text: &str) -> Result<CardCode, NotationError>;
pub fn pile_code(variant: Variant, pile: PileRef) -> String;
pub fn read_pile(variant: Variant, text: &str) -> Result<PileRef, NotationError>;
pub fn pile_description(variant: Variant, pile: PileRef) -> String;
pub fn move_code(variant: Variant, mv: Move) -> String;
pub fn read_move(variant: Variant, text: &str) -> Result<Move, NotationError>;
pub fn move_description(variant: Variant, mv: Move) -> String;
pub enum NotationError { /* Empty, Card, Pile, Move, Count: the text and its wrong offset */ }
```

A card is a rank (`A 2 3 4 5 6 7 8 9 T J Q K`) then a suit (`S H D C`). A pile is a kind letter
then a one-based index — `T` tableau, `F` foundation, `C` free cell, `R` reserve, `S` stock, `W`
waste — and a pyramid or peak position is `P<row>.<position>`, both one-based, described as a
`pyramid position` or, in TriPeaks, a `peak position`. Three Blind Mice names its reserves `R`
(`Variant::has_reserve`), the FreeCell family its cells `C`. A move is `<from>-<to>` with `x<n>`
above one card (`T3-F1`, `T2-T5x3`), the stock turn is `S`, and a removal is named by its places
(`W-P7.1` for a pair, `W-` for a lone king — the dash keeps a king on the stock top, whose place is
`S`, apart from the stock turn). Reading checks the shape of a code, not whether the pile or move
exists in a game; no text makes a reader panic.

Piles per game: Klondike `S W F1-F4 T1-T7`; Spider `S F1-F8 T1-T10`; FreeCell `F1-F4 C1-C4 T1-T8`
(EightOff and Seahaven Towers `T1-T10`); Pyramid `S W F1` and the positions `P1.1`..`P7.7`; Yukon
`F1-F4 T1-T7` (Australian Patience adds `S W`); Scorpion `F1-F4 T1-T7 S` (Three Blind Mice
`F1-F4 T1-T10 R1-R2`); Golf `S W T1-T7`; TriPeaks `S W` and the peaks `P1.1`..`P4.10`; Canfield `S W R1 F1-F4 T1-T4`; La Belle Lucie `F1-F4 T1-T18` (`D` redeals, `T3.1-F1` extracts a buried card with merci); Monte Carlo and Thirteens `S F1 T1-T25` (`S` closes the gaps); Nestor `F1 T1-T8 R1-R4`.

## Export

The export of a game (P8-37, decision T-77) lives in `oxysol` (`src/snapshot.rs`, `src/snapshot/`): see [snapshot.md](snapshot.md) for the format and field contract. `View` and `Format` are the interface's own pair (`oxysol_tui::ExportView` and `ExportFormat`), re-exported under these names: one definition serves the export, the bridge and the file. Writing the file is `src/snapshot/file.rs` (`FileExporter`), the one place that knows a folder, a clock and a name.

## Achievements

Achievements (`crate::achievements`, O-121, decision T-71) stay pure and depend only on counters, never on history, clocks, files or SQL:

```rust
pub mod keys { /* GAMES_STARTED, WINS, RESTARTS, WINS_AFTER_RESTART, WIN_STREAK, BEST_WIN_STREAK, WINS_WITHOUT_HELP */ }
pub const fn variant_name(variant: Variant) -> &'static str;        // exhaustive match per concrete variant
pub fn started_key(variant: Variant) -> String;                     // "started.<name>"
pub fn won_key(variant: Variant) -> String;                         // "won.<name>"

pub enum CounterOp { AddOne, SetZero, KeepMaxOf(String) }
pub struct CounterChange { pub key: String, pub op: CounterOp }     // constructors: add_one, set_zero, keep_max_of
pub struct Counters { /* BTreeMap<String, u64>; missing keys read as 0; apply / apply_all */ }

pub trait Achievement: Sync { fn id(&self) -> &'static str; fn earned(&self, counters: &Counters) -> bool; }
pub struct Threshold { pub id: &'static str, pub counter: &'static str, pub at_least: u64 }
pub struct EveryVariant { pub id: &'static str, pub family: Option<GameFamily>, pub key: fn(Variant) -> String } // every variant of `family` (all of `Variant::ALL` when `None`) has a positive counter built by `key` (O-160)
pub struct AchievementIcon { pub unicode: &'static str, pub ascii: &'static str }
pub struct AchievementEntry { pub rule: &'static dyn Achievement, pub icon: AchievementIcon }
pub mod ids { /* FIRST_GAME, FIRST_WIN, FIRST_RESTART, WIN_AFTER_RESTART, TEN_WINS, KLONDIKE_FAMILY_WON, SPIDER_FAMILY_WON, FREE_CELL_FAMILY_WON, PYRAMID_FAMILY_WON, YUKON_FAMILY_WON, SCORPION_FAMILY_WON, GOLF_FAMILY_WON, TRI_PEAKS_FAMILY_WON, CANFIELD_FAMILY_WON, BELLE_LUCIE_FAMILY_WON, MONTE_CARLO_FAMILY_WON, EVERY_VARIANT_STARTED, WIN_STREAK_3, WIN_STREAK_5, WIN_STREAK_10, FIFTY_WINS, HUNDRED_WINS, FIVE_HUNDRED_WINS, WIN_WITHOUT_HELP */ }
pub const REGISTRY: &[AchievementEntry];                            // achievements with WGL4 Unicode and printable ASCII icons (O-160); the family entries are built from `GameFamily::ALL` via `family_achievement` in `achievements/registry.rs`
pub fn find(id: &str) -> Option<&'static AchievementEntry>;
pub fn check<S: Borrow<str> + Ord>(counters: &Counters, already_earned: &BTreeSet<S>) -> Vec<&'static str>;
pub fn check_in<S: Borrow<str> + Ord>(registry: &[AchievementEntry], counters: &Counters, already_earned: &BTreeSet<S>) -> Vec<&'static str>;
```
