# Game parts: the rules of every game, and a library to build them from

## Abstract

This document compares the rules of all 26 variants of the menu as the code plays them today, and designs the parts from which the game engine (`crates/core/src/games/`) can build them. It is the
design of card O-194. **Klondike and Yukon play on the shared parts of step 1 since 2026-12-30; no other game has moved.** The measurements of section 3 are from before.

- The 26 variants run on 12 engines. Of the tokens in the `games` module, 46.6 % are duplicates by `cargo xtask lint` (the limit is 30 %).
- The variants fall into three spaces: 19 build **columns**, 2 play a **chain** onto the waste, 5 remove **pairs**. The spaces share small parts, never one engine.
- The largest copy is Klondike and Yukon. Their `rules.rs` files are 93.8 % and 94.9 % duplicate, and they are one table with other rules. The design makes them one generic type, `Ladder<R>`,
  where `R` is the type that holds the rules of the game.
- **First family: Klondike, with Yukon in the same pull request**, because a part exists only when two games use it. The owner agreed on 2026-12-30.
- The next parts come out of the ladder only when the next family needs them: one transfer check for the seven column engines, and one wrapper that closes a won game for all twelve.
- The move took the pair from 999 to 749 lines and from a CCN of 234 to 155. The next family would gain less; section 11 has the proposal.
- What a game does that no other game does stays its own code. Section 7 names the places where the answer is "leave it as it is".

## Contents

- [1. How to read this document](#1-how-to-read-this-document)
- [2. The rules of every variant](#2-the-rules-of-every-variant)
- [3. What the engines share today, measured](#3-what-the-engines-share-today-measured)
- [4. How a game passes its rules in](#4-how-a-game-passes-its-rules-in)
- [5. The parts](#5-the-parts)
- [6. The first family: Klondike, together with Yukon](#6-the-first-family-klondike-together-with-yukon)
- [7. What stays as it is](#7-what-stays-as-it-is)
- [8. Risks](#8-risks)
- [9. Alternatives refused](#9-alternatives-refused)
- [10. What was tried, and what is only an estimate](#10-what-was-tried-and-what-is-only-an-estimate)
- [11. The result, and the proposal for the next family](#11-the-result-and-the-proposal-for-the-next-family)

## 1. How to read this document

- **Variant:** an entry of `game_list!` in `crates/core/src/variant/names.rs`. The list has 26 entries that the menu offers.
- **Engine:** a type that implements `Game`. Variants of one family share an engine; Nestor belongs to the Monte Carlo family but has its own.
- **Part:** a type or function in `games/parts/`, `games/mod.rs`, `games/finish.rs` or `rules.rs` that two games use.
- **Group:** any face-up cards of a column from one card up to the top. **Run:** a group whose cards follow each other by a building rule.

The solver keeps its own compact code for each game (decision T-70) and is outside this design. Three things tie it to the engine, and a part must not change them: a model reads its first position from `piles()` and,
in Klondike, from `stock_status().recycles_left`; the driver replays a win it found through `apply`; and it ends a replay with `forced_finish`.

## 2. The rules of every variant

Every entry was read from the code. The files of each engine are `crates/core/src/games/<engine>/`: the deal is in `mod.rs` or `setup.rs`, the moves are in `rules.rs`, and the options are in `family.rs`.
What a rule set fixes for its solver too is in `crates/core/src/variant/parameters.rs`.

### Games that build columns

All of them build down by one rank unless the table says otherwise. "Face down + up" is per column. The tables list each group of variants once for the deal and once for the moves.

**The deal and the piles**

| Variant | Columns, face down + up | Stock and passes | Extras | Options |
|---|---|---|---|---|
| Klondike, draw one | 7: 0 to 6 down + 1 up | 24, one card at a time to the waste, no limit | none | three passes or one pass; any card on an empty column |
| Klondike, draw three | as above | 24, three at a time, no limit | none | as above |
| Yukon | 7: 0 to 6 down + 1 up in the first, 5 up in the others | none | none | none |
| Russian Solitaire | as Yukon | none | none | none |
| Alaska | as Yukon | none | none | none |
| Moosehide | as Yukon | none | none | none |
| Australian Patience | 7: 0 + 4 | 24, one at a time to the waste, one pass | none | none |
| Spider, one, two or four suits (three variants) | 10, 104 cards: 5 + 1 in the first four, 4 + 1 in the others | 50, a row of ten onto the columns, five times; refused while a column is empty | none | a row may be dealt while a column is empty |
| Scorpion | 7: 3 + 4 in the first four, 0 + 7 in the others | 3, dealt once onto the first three columns | none | none |
| Wasp | as Scorpion | as Scorpion | none | none |
| Three Blind Mice | 10: 0 + 5 in the first seven, 3 + 2 in the others | none | 2 reserve cards that only leave | none |
| FreeCell | 8: 7 cards in the first four, 6 in the others, all up | none | 4 cells, empty | 1 to 4 cells |
| Baker's Game | as FreeCell | none | 4 cells, empty | 1 to 4 cells |
| Eight Off | 8: 0 + 6 | none | 8 cells, the first four filled | none |
| Seahaven Towers | 10: 0 + 5 | none | 4 cells, the middle two filled | none |
| Canfield | 4: 0 + 1 | 34, three at a time to the waste, no limit | reserve of 13, only its top card plays; one card goes face up onto the first foundation and gives all four their first rank | one card at a time; part of a column may move |
| La Belle Lucie | 18 fans: 3 cards in 17, 1 in the last, all up | none; two redeals of the fans, shuffled from the seed | none | merci: one buried card, once, after the last redeal |

**The moves**

| Variant | Builds on a column | What may move | An empty column takes | Foundations |
|---|---|---|---|---|
| Klondike (both) | other colour | any part of the face-up run; the waste top; a foundation top back to a column | a king, or any card with the option | 4, in suit from the ace |
| Yukon | other colour | any group; a foundation top back to a column | a king | 4, in suit from the ace |
| Russian Solitaire | same suit | as Yukon | a king | as Yukon |
| Alaska | same suit, up or down | as Yukon | a king | as Yukon |
| Moosehide | any suit but its own | as Yukon | a king | as Yukon |
| Australian Patience | same suit | as Yukon, and the waste top | a king | as Yukon |
| Spider (all three) | any suit | a run in one suit | any card or run | 8, a whole run from king to ace goes by itself |
| Scorpion | same suit | any group | a king | 4, a whole run goes by itself |
| Wasp | same suit | any group | any card or group | as Scorpion |
| Three Blind Mice | same suit | any group; a reserve card | a king | as Scorpion |
| FreeCell | other colour | a run up to the capacity; a cell card | any card, or a run up to the capacity | 4, in suit from the ace; cards do not come back |
| Baker's Game | same suit | as FreeCell | as FreeCell | as FreeCell |
| Eight Off | same suit | a run up to the free cells + 1; a cell card | a king, or a run that a king leads, up to the same number | as FreeCell |
| Seahaven Towers | same suit | as Eight Off | as Eight Off | as FreeCell |
| Canfield | other colour, a king on an ace | the top card to a foundation; onto a column a whole column (with the option a part of it) if it is a run; the waste top; the reserve top | filled from the reserve at once; when that is empty, any card or column | 4, in suit from the rank dealt first, round the corner; cards do not come back |
| La Belle Lucie | same suit | the top card | nothing | 4, in suit from the ace; cards do not come back |

The capacity of FreeCell and Baker's Game is (free cells + 1) × 2^(empty columns), where an empty target column does not count (`rules::freecell_run_capacity`).

### Games that play a chain onto the waste

| Variant | Deal | Move | Stock | Won when | Options |
|---|---|---|---|---|---|
| Golf | 7 columns of 5, all up; 1 card on the waste, 16 in the stock | a column top one rank above or below the waste top, any suit; king and ace do not touch | one at a time, one pass | the columns are empty | king and ace touch; a king ends the chain |
| TriPeaks | rows of 3, 6, 9 and 10, the last row up; 1 on the waste, 23 in the stock | an uncovered card, the same rule; king and ace touch | one at a time, one pass | the peaks are empty | king and ace do not touch |

### Games that remove pairs

| Variant | Deal | What leaves | Stock | Won when | Options |
|---|---|---|---|---|---|
| Pyramid, relaxed | 7 rows of 1 to 7, all up; 24 in the stock | two free cards that add up to 13, or a king; free are the uncovered cards, the stock top and the waste top | one at a time, three passes | the pyramid is empty | none |
| Pyramid, classic | as above | as above | one pass | all 52 cards are gone | none |
| Monte Carlo | 5 × 5 grid; 27 in the stock | two touching cards of one rank | closes the gaps and fills the grid, one pass | all 52 cards are gone | gaps close by themselves |
| Monte Carlo Thirteens | as above | two touching cards that add up to 13, or a king | as above | as above | as above |
| Nestor | 8 columns of 6, no rank twice in a column; 4 open cards | two free cards of one rank; free are the column tops and the open cards | none | as above | only the last open card is free |

### Why there are three spaces and not one

A column game asks whether a group fits a target. A chain game has one target, the waste, and no building. A pair game has no target at all: `Move::Remove` names two sources. One engine for all three
would be a list of switches that most games turn off. What crosses the borders is smaller than an engine: the stock with its waste, the pair rule, the finish search, and the wrapper that closes a won game.

## 3. What the engines share today, measured

Measured at commit `f7358546` with the counters of `cargo xtask lint`: lines without blank lines and comment lines, complexity (CCN) as the sum over functions, and duplicate tokens. Files of tests are not counted.

| Engine | Variants | Lines | CCN | Duplicate tokens |
|---|---|---|---|---|
| `klondike` | 2 | 513 | 129 | 3,062 of 4,119 (74.3 %) |
| `yukon` | 5 | 486 | 105 | 3,188 of 3,974 (80.2 %) |
| `scorpion` | 3 | 493 | 107 | 2,662 of 4,106 (64.8 %) |
| `spider` | 3 | 443 | 106 | 1,946 of 3,633 (53.6 %) |
| `freecell` | 4 | 527 | 114 | 1,693 of 4,246 (39.9 %) |
| `canfield` | 1 | 397 | 99 | 1,771 of 3,104 (57.1 %) |
| `belle_lucie` | 1 | 389 | 83 | 1,025 of 2,811 (36.5 %) |
| `golf` | 1 | 283 | 54 | 1,325 of 2,062 (64.3 %) |
| `tripeaks` | 1 | 403 | 77 | 1,488 of 3,011 (49.4 %) |
| `pyramid` | 2 | 424 | 94 | 1,210 of 3,085 (39.2 %) |
| `monte_carlo` | 2 | 309 | 62 | 772 of 2,043 (37.8 %) |
| `nestor` | 1 | 376 | 81 | 715 of 2,716 (26.3 %) |
| `parts` | – | 432 | 93 | 320 of 3,399 (9.4 %) |

What is written more than once:

| Code | Copies |
|---|---|
| `apply`, `legal_moves` and `hint_candidates` that refuse a won game, `fork`, and the call to the finish | 12, every engine |
| `check_transfer`, the head of `accepts`, the transfer, and the loop over sources and targets | 7, every column engine |
| `struct Column { down, up }` with the same doc comment | 4: Klondike, Yukon, Scorpion, Spider |
| ace-up foundations as `[Vec<Card>; 4]` with their check, next to the part `BaseFoundations` that does the same | 3: Klondike, Yukon, FreeCell |
| a stock with a waste, next to the part `Talon` | 5: Klondike, Yukon, Golf, TriPeaks, Pyramid |
| the hint that takes a card back from a foundation | 2: Klondike, Yukon |
| the finish that joins whole runs (`is_single_run`, `next_join`) | 2: Scorpion, Spider |

Five of the seven parts of today have one engine as their only user: `Talon` and `Reserve` (Canfield), `Fans` and `RedealPool` (La Belle Lucie), `Grid` (Monte Carlo). `BaseFoundations` and `PairRule` have two.
This design gives `Talon` its second user. It does not invent users for the other four.

## 4. How a game passes its rules in

Three kinds of rule, three ways. Each rule goes the cheapest way that can hold it.

| Kind of rule | How it is passed | Checked | Example |
|---|---|---|---|
| What a table is made of, which hints it ranks, a rule the whole family shares | a type parameter: a trait with associated constants and methods | at compile time | `Ladder<YukonRules>`, `HINT_RULES` |
| A fixed number or layout | a constant with a `const` assertion beside it | at compile time | a `Deal` that must use the whole deck |
| What differs inside a family or by an option of the player | a small `Copy` value that a `match` reads | the compiler checks that every case is answered | `BuildRule`, `EmptyColumn` |

- **No `dyn` below `Game`.** `Box<dyn Game>` stays where it is, between the session and a game. Inside a game every call is static, also in the look-ahead of `games/progress.rs`, which copies the game
  up to 400 times for one hint. Hint rules stay function pointers in a constant table, as today.
- **Options cannot be types.** The player sets "any card on an empty column" at run time. A type for each value would double the code in the binary and still need a `match` at the deal. The same holds for
  the five rule sets of Yukon: `YukonRules` stays an enum value.
- **A trait of a part has no default method for a rule.** It may have methods that follow from the rules, such as "does this card fit onto this column". A game that forgets a rule does not compile, for the reason decision T-88 gives for `GameRules`.

## 5. The parts

### Step 1, with the first family

**`Column`** (`games/parts/column.rs`): used by Klondike and Yukon, then Scorpion and Spider.

```rust
/// `up` is empty only when `down` is empty too.
#[derive(Debug, Clone, Default)]
pub(crate) struct Column {
    pub(crate) down: Vec<Card>,
    pub(crate) up: Vec<Card>,
}

impl Column {
    /// Whether a card lies face down.
    pub(crate) fn hides_card(&self) -> bool;
    /// Turns the top face-down card over when no face-up card is left.
    pub(crate) fn turn_exposed(&mut self);
    /// The column as the table's column `index`.
    pub(crate) fn snapshot(&self, index: usize) -> PileSnapshot;
}
```

**`Deal`** (`games/parts/ladder/rules.rs`): how many cards go face down and face up to each column, and how many are left for the stock.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    pub(crate) down: [usize; COLUMNS],
    pub(crate) up: [usize; COLUMNS],
    pub(crate) stock: usize,
}

impl Deal {
    pub(crate) const fn uses_the_deck(&self) -> bool;
}

const _: () = assert!(DEAL.uses_the_deck());
```

Before, a comment asked that the Yukon deal use the whole deck; now the compiler does, and the array holds the number of columns. Scorpion has a `Deal` of its own with slices, because its variants have seven or ten columns.
When Scorpion moves, its slices and its field for the two reserve cards replace the arrays, and the type leaves the ladder.

**`Talon::draw`** (`games/parts/talon.rs`, a new method): turns cards and never takes the waste back. With an empty stock it answers `StockEmpty`, while `draw_or_recycle` answers `PassesExhausted` when
cards lie on the waste. Klondike and Pyramid with one pass need the second answer; Yukon, Golf and TriPeaks need the first, and tests hold both.

**`BaseFoundations`** stays as it is. With an ace as its base it accepts the same cards as `rules::builds_foundation_up`: after a king the next rank is the base, which it refuses.

**`Ladder<R>`** (`games/parts/ladder/`): the table of Klondike and Yukon, with four foundations from the ace that give cards back, seven columns, and a stock with a waste or none.

```rust
/// The rules of one game on this table: a small value with the player's options in it.
pub(crate) trait LadderRules: Debug + Copy + 'static {
    /// Hint priorities, best first.
    const HINT_RULES: &'static [HintRule<Ladder<Self>>];

    fn deal(self) -> Deal;
    /// The stock with `stock` in it, or `None` for a game that has no stock and no waste.
    fn talon(self, stock: Vec<Card>) -> Option<Talon>;
    /// Which card fits onto the top card of a column.
    fn build(self) -> BuildRule;
    fn empty_column(self) -> EmptyColumn;
    /// Plays `Move::Stock`: with or without taking the waste back.
    fn turn_stock(self, talon: &mut Talon) -> Result<(), MoveError>;
    /// Whether the stock, when it can be turned, is worth a hint.
    fn hints_stock(table: &Ladder<Self>) -> bool;
}

#[derive(Debug, Clone)]
pub(crate) struct Ladder<R> {
    pub(crate) rules: R,
    pub(crate) talon: Option<Talon>,
    pub(crate) foundations: BaseFoundations<FOUNDATIONS>,
    pub(crate) columns: [Column; COLUMNS],
}

impl<R: LadderRules> Ladder<R> {
    pub(crate) fn dealt(rules: R, seed: u64) -> Self;
}

impl<R: LadderRules> Game for Ladder<R> { /* once for both games */ }

pub(crate) type Klondike = Ladder<KlondikeRules>;   // KlondikeRules { draw, passes, any_empty }
pub(crate) type Yukon = Ladder<YukonRules>;
```

**`talon` is an `Option`.** The other way, an empty `Talon` with a method `has_talon` beside it, allows a state that must not exist: a game without a stock that still has cards in it. With the `Option` the type answers four questions at
once: whether the piles are shown, whether they exist for a transfer, whether `Move::Stock` is supported, and whether there is a `stock_status`. It costs one `as_ref()` at each of these places and no memory, because the pointer of the
`Vec` inside has a value to spare.

**The stock in a transfer: one rule for every game.** The stock is a pile of the table exactly when the game has a stock. A transfer from it is then refused as `Unsupported` and a transfer onto it as `TargetRejects`; without a
stock both are `NoSuchPile`. Before, Australian Patience answered `NoSuchPile` although its stock lies on the table. The owner accepted the one answer on 2026-12-30: the player of Australian Patience reads that the cards cannot go
there, no longer that there is no such pile. One assertion in `yukon/tests/australian.rs` changes with it.

**The files.** One file would hold a CCN of about 80, and the limit is 30 for a file, so the ladder is a folder. Measured after the move:

| File in `games/parts/ladder/` | What it holds | Lines | CCN |
|---|---|---|---|
| `mod.rs` | the type, the deal, `impl Game`, the finish | 105 | 23 |
| `rules.rs` | `LadderRules`, `Deal`, and which card fits onto a column | 52 | 8 |
| `transfers.rs` | which cards may leave a pile, the check of a transfer, the transfer with the flip | 75 | 26 |
| `moves.rs` | the legal moves in their order, the order of the hints, the take-back hint | 51 | 10 |
| `hints.rs` | the hint predicates that both games rank | 17 | 7 |
| `test_support/mod.rs` | only for tests: an empty table, and access to its piles | 19 | 5 |

The tests of a game lay out a table by hand. They reach the piles through `stock_mut`, `waste_mut`, `foundation_mut` and `set_recycles`, which the old engines get first and `test_support/mod.rs` then offers under the same names; `Talon` gets
`stock_mut` and `set_recycles` for tests only.

An alias of a generic type may have its own methods (`impl Ladder<KlondikeRules> { … }`), so the hint rules that only one game has stay in the module of that game.

| In the ladder | Klondike keeps | Yukon keeps |
|---|---|---|
| state, deal, `impl Game`, validation, transfer and flip | `family.rs` | `family.rs`, its two deals |
| legal moves, in the order of today | its rules value and deal | the implementation of `LadderRules` for `YukonRules` |
| the take-back hint and the hint predicates that both use | `run_onto_column`, `king_reveals_card` | `reveals_card`, `improves_column`, `rests_on_fit` |
| the finish: no hidden card, stock and waste empty, then cards go home | the test whether the stock can still help | – |

### Step 2, when a second table needs it

These two are code of the ladder in step 1. They become parts with the next family, not before, because until then one table uses them.

**One transfer check** (`games/parts/transfers.rs`): the seven column engines, 19 variants.

```rust
/// Which cards may move together.
pub(crate) enum RunRule {
    /// Any face-up cards from one card up to the top.
    AnyGroup,
    /// Only cards that follow each other by this rule.
    Sequence(BuildRule),
}

pub(crate) trait TransferTable: Sized {
    fn sources(&self) -> impl Iterator<Item = PileRef>;
    fn targets(&self) -> impl Iterator<Item = PileRef>;
    fn exists(&self, pile: PileRef) -> bool;
    /// The open cards of a pile that may give cards away, before the run rule.
    fn open(&self, pile: PileRef) -> Result<&[Card], MoveError>;
    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>>;
    fn run_rule(&self) -> RunRule;
    /// Whether `to` takes `run`; `run` is not empty and `from` is another pile.
    fn accepts(&self, from: PileRef, to: PileRef, run: &[Card]) -> Result<(), MoveError>;
    /// What happens by itself after a transfer: a flip, a collected run, a refill.
    fn settle(&mut self, from: PileRef, to: PileRef);
}

pub(crate) fn check_transfer<T: TransferTable>(table: &T, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError>;
pub(crate) fn transfer<T: TransferTable>(table: &mut T, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError>;
pub(crate) fn transfer_moves<T: TransferTable>(table: &T) -> Vec<Move>;
```

`transfer_moves` tries only counts that the run rule allows: under `Sequence` it stops at the length of the sequence on top, as Spider and FreeCell do today. `check_transfer` keeps the order of refusals that the engines have: missing pile, closed or empty source, count, sequence, same pile, target.

| Engine | `RunRule` | Its own part of `accepts` | `settle` |
|---|---|---|---|
| Ladder | `AnyGroup` | build, empty column, foundation | flip |
| FreeCell | `Sequence(build)` | cells, then the capacity (`NotEnoughSpace`) | nothing |
| Canfield | `AnyGroup` | whole column or part, and the run round the corner | refill from the reserve |
| Scorpion | `AnyGroup` | build, empty column | flip, collect a run |
| Spider | `Sequence(DownSameSuit)` | any suit, any card on an empty column | flip, collect a run |
| La Belle Lucie | `AnyGroup` over the top card alone | same suit, never an empty fan | nothing |

**One wrapper for a won game** (`games/parts/open_game.rs`): all twelve engines. A game implements `OpenGame`, and one `impl<T: OpenGame> Game for T` adds what all of them repeat.

```rust
pub(crate) trait OpenGame: Clone + 'static {
    const HINT_PROFILE: HintProfile;
    fn execute(&mut self, mv: Move) -> Result<(), MoveError>;
    fn moves(&self) -> Vec<Move>;
    fn suggestions(&self) -> Vec<Move>;
    fn finishing_moves(&self) -> Option<Vec<Move>>;
    fn won(&self) -> bool;
    fn snapshots(&self) -> Vec<PileSnapshot>;
    fn stock(&self) -> Option<StockStatus>;
    fn redeals(&self) -> Option<RedealStatus> { None }
    fn covers(&self, pile: PileRef) -> bool { false }
}

impl<T: OpenGame> Game for T { /* a won game is closed; hints go through the profile */ }
```

`redeals` and `covers` have a default because their counterparts in `Game` have it: one engine answers each of them with something else. The blanket implementation does not close `Game` to other types: `OpenGame` is private to the core, so no type outside can implement it, and a crate outside may
still implement `Game` for its own type. The method names differ from those of `Game` on purpose: with equal names, a module that imports both traits could not call either without naming the trait.

### Later, each with its own family

| Part | Users | Expected size of the gain |
|---|---|---|
| `join_runs`: the finish of whole runs | Scorpion, Spider | small, a true copy |
| `Talon` for one pass, started with a card on the waste | Golf, TriPeaks | small |
| `Talon` and `PairRule::SumTo(13)` in place of an own stock and own sum | Pyramid | small |
| `removals(available, rule)`: every pair among free cards | Pyramid, Nestor | small: one loop of about 15 lines |

### Parts for each variant

✓ is used today, ● is new for this engine. "Transfer" is `TransferTable`; every engine also gets `OpenGame`.

| Variants | Column | Deal | Talon | Base foundations | Transfer | Others |
|---|---|---|---|---|---|---|
| Klondike (2) | ● | ● | ● | ● | ● | ● `Ladder` |
| Yukon family (5) | ● | ● | ● in Australian Patience | ● | ● | ● `Ladder` |
| Scorpion family (3) | ● | ● | – | – | ● | ✓ `collect_complete_run`, ● `join_runs` |
| Spider (3) | ● | ● | – | – | ● | ✓ `collect_complete_run`, ● `join_runs` |
| FreeCell family (4) | – | – | – | ● | ● | ✓ `freecell_run_capacity` |
| Canfield | – | – | ✓ | ✓ | ● | ✓ `Reserve` |
| La Belle Lucie | – | – | – | ✓ | ● | ✓ `Fans`, `RedealPool` |
| Golf | – | – | ● | – | – | ✓ `rank_plays_onto`, `bounded_finish_dfs` |
| TriPeaks | – | – | ● | – | – | ✓ `rank_plays_onto`, `bounded_finish_dfs` |
| Pyramid (2) | – | – | ● | – | – | ● `PairRule`, `removals`; ✓ `bounded_finish_dfs` |
| Monte Carlo (2) | – | – | – | – | – | ✓ `Grid`, `PairRule`, `bounded_finish_dfs` |
| Nestor | – | – | – | – | – | ✓ `PairRule`; ● `removals` |

## 6. The first family: Klondike, together with Yukon

**Why Klondike.** It uses the most parts: a stock with one or three cards, limited passes, an option for the empty column, foundations that give cards back. It gives `Talon` its second user. The solver tests
play its models against the engine, so they are a second check of the move.

**Why Yukon in the same pull request.** With Klondike alone, `Ladder` and `Column` would have one user, against the rule for parts. Moving Klondike to parts of its own now and to the ladder later would
touch the same code twice. This is more than the "one family" of the card; the owner agreed to it on 2026-12-30.

**The baseline** (commit `f7358546`):

| File | Klondike lines | Klondike CCN | Yukon lines | Yukon CCN |
|---|---|---|---|---|
| `family.rs` | 90 | 18 | 95 | 15 |
| `mod.rs` | 129 | 19 | 116 | 14 |
| `rules.rs` | 141 | 46 | 123 | 41 |
| `moves.rs` | 139 | 42 | 123 | 31 |
| `finish.rs` | 14 | 4 | 12 | 4 |
| `setup.rs` | – | – | 17 | 0 |
| **Together** | **513** | **129** | **486** | **105** |

The pair has 999 lines and a CCN of 234. Four files are over the CCN limit of 30 today: `rules.rs` and `moves.rs` of both games.

**The stop gate.** After the move, count the files of `games/klondike/` and `games/yukon/` without their tests, and add **everything that `games/parts/` gained**: new files, new lines in `talon.rs` and `mod.rs`, and code that is compiled
only for tests. The sum must be at most **749 lines** and a CCN of at most **175**, a quarter less than 999 and 234. Both must hold, and no file may pass the limits for a file. If one fails, the move is not merged and the
library stops there.

The move gives **749 lines (−25.0 %) and a CCN of 155 (−33.8 %)**. The lines pass with nothing to spare, for a reason: the two `family.rs` files, 186 lines, do not change, and 19 + 8 lines are access for tests that the old
engines did not need. A third game on this table would add its rules and no table.

**The order of work in part b**, one commit each, all tests green after each:

1. **Record.** A test that plays fixed random walks on seeds 0–199 of all seven variants and of the Klondike options. It pins a hash of the piles, the legal moves in order and the answers to refused moves, and
   on fewer seeds the hint candidates. The numbers come from the code of today, because after the move there is nothing left to compare with.
2. **Prepare the tests.** The tests set the fields `stock`, `waste`, `foundations` and `recycles` directly, in 98 places for Klondike and 22 for Yukon, and these fields move into parts. They first go through
   methods for tests in the `mod.rs` of each game, on the old engine. From then on the test files do not change, which is how "passes its tests unchanged" can hold; the one exception is the
   assertion about the stock of Australian Patience. `game.columns[i]` and `Column { down, up }` stay valid.
3. **Move both games** onto the ladder. The first two steps are one pull request on the old engine, this one is the next.

After that: the section on the Yukon family in `engine.md` and the file tree in `games.md`.

## 7. What stays as it is

- **The rules of one game:** the capacity of FreeCell, the refill and the option of Canfield, the redeal and the merci of La Belle Lucie, the row deal of Spider, the deal of Nestor without equal ranks.
- **Hint rankings.** They look alike and differ on purpose; each was chosen by the number of deals it wins. Only the predicates that are the same are shared.
- **Monte Carlo and Nestor.** They came last and are built from parts already. Only `OpenGame` would touch them, and not while their solver is being written (O-278).
- **TriPeaks and Pyramid as one table of overlapping cards.** Both ask whether a card is covered, but the peaks have their own geometry, shared with their solver, and face-down cards. A common type would save
  about 40 lines and make both harder to read.
- **Golf and TriPeaks as one chain game.** Their common rule is already one function, `rank_plays_onto`. The rest is the table, which differs.
- **Scorpion and Spider as one table.** They share a finish and the collected run. The stock, the reserve, the building and the runs differ; two shared functions are better than one type with four switches.
- **`GameRules`, `Facts` and the options.** Each `family.rs` states its facts in full by decision T-88; that repetition is wanted.
- **The solver models, `BuildRule` included.** The rules of Canfield (round the corner) and Spider (any suit) are not added to `BuildRule`, because the solver matches on that enum and would have to answer for cases it never meets.

## 8. Risks

| Risk | Answer |
|---|---|
| An error in a part breaks several games at once | the recorded walks of section 6, golden deals, and the solver tests that play against the engine |
| The order of legal moves changes and with it the hints, where the first of equals wins | the recorded walks compare the list in its order; the sources and targets of each table are stated in one place |
| A refusal changes its reason, which the player can see | the walks also try moves that are refused; differences between games are kept as rules (`turn_stock` with `Talon::draw`) |
| A saved game replays its moves on another deal | the deal is the same code on the same shuffle; golden deals and the walks hold it |
| A change of the ladder for one game changes the other | the recorded walks of both run on every change |
| Hints get slower | static calls only; part b runs `hint_perf` before and after |
| The ladder collects switches until it is an engine for everything | it serves this one table. A game that needs another pile or another `settle` is not a ladder |

## 9. Alternatives refused

| Alternative | Why not |
|---|---|
| One engine for all column games, driven by a table of settings | it needs cells, reserves, fans, a refill and a row deal in every game, and errors appear at run time instead of compile time |
| An empty `Talon` with `has_talon` beside it | it allows cards in a stock that the game does not have |
| `Box<dyn Rule>` in a game | an indirect call for every pair of source, target and count, inside the look-ahead |
| A type for each rule set and option value | more code in the binary, no rule checked better |
| A macro that writes `impl Game` | hides the code from search and from the reader; the generic implementation does the same |
| Klondike and Yukon as one family | they are two games for the player, with their own keys, options and statistics |
| `TransferTable` and `OpenGame` already in part b | they would have one implementation; the ladder does not need them |

## 10. What was tried, and what is only an estimate

The signatures were compiled in a throwaway experiment that is not part of this pull request, and compared with the engines of today:

| Experiment | Compared with | Result |
|---|---|---|
| `TransferTable` and `RunRule` for all seven column engines, their 19 variants and some options (22 set-ups), 12 seeds, up to 120 moves each | the same transfers in the same order; the same answer and piles for accepted and refused moves, with missing piles and wrong counts among them | no difference |
| `Ladder<R>` with `Talon`, `BaseFoundations` and `Deal`: Klondike with one and three cards, any card on an empty column on and off, no limit and one pass; the five Yukon variants; seeds 0–199, up to 60 moves each | piles, legal moves in order, answers to random moves | no difference |
| `OpenGame` with its blanket implementation, on Golf | the tests of Golf and of the session, whose test games implement `Game` themselves | they compile and pass |
| The whole ladder in place of both engines, as section 5 describes it | the walks of section 6, recorded on the old engines, with three passes, hints and finishes among them; the tests of both games; `hint_perf` and `solver_perf` | the same moves, hints, finishes and node counts; no slower beyond the noise of the measurement |
| A type in another crate that implements `Game` next to the blanket implementation | the compiler | it compiles and runs |

Not tried: the parts of the table "Later".

## 11. The result, and the proposal for the next family

**The result**, with the counters of section 3 and, as the stop gate asks, with `ladder/test_support/`, which `cargo xtask lint` leaves out as test code (19 lines, CCN 5):

| | Lines | CCN |
|---|---|---|
| Klondike, before and after | 513 → 211 | 129 → 42 |
| Yukon, before and after | 486 → 182 | 105 → 29 |
| `games/parts/`, before and after | 432 → 788 (+356) | 93 → 177 (+84) |
| **The pair with what the parts gained** | **999 → 749 (−25.0 %)** | **234 → 155 (−33.8 %)** |

- The duplicate tokens fell from 74.3 % to 18.5 % in Klondike, from 80.2 % to 40.3 % in Yukon, and from 46.6 % to about 35 % in the whole `games` module, which is still over its limit of 30 %.
- No file of the two games or of the ladder is over the CCN limit of 30; four files were.
- The recorded walks, the hints won on 200 seeds, and the node counts and verdicts of the solver are the same as before.
- Most of the gain is in complexity, not in lines. A fault in the shared table now breaks two games, and is repaired once.

**The proposal: Scorpion together with Spider, and only its first, small step.** They are the largest copy that is left: 936 lines, a CCN of 213, and 3,991 duplicate tokens of 7,739.

| Step | Parts | Expected gain (estimate, not tried) | Advice |
|---|---|---|---|
| 1 | the existing `Column`, and the finish `join_runs` for whole runs | 40 to 50 lines, almost all of them true copies | do it when one of the two games is next changed |
| 2 | `TransferTable` for the ladder, Scorpion and Spider | another 60 to 100 lines, and one place for the order of refusals | only if a column game is to be added; each new one then writes no check of its own |
| 3 | `OpenGame` for all twelve engines | about 15 lines for each engine | a separate decision, because it touches every game at once |

Steps 1 and 2 together stay near 15 % of the pair, below the quarter that was asked of Klondike and Yukon, because Scorpion and Spider share functions and not a table (section 7). As a way to save code the library has
earned most of what it can; the reason to go on would be new games. Canfield and the FreeCell family gain less than these two, and Golf, TriPeaks and Pyramid would only replace a small stock by `Talon`.

No further family moves without a decision of the owner.
