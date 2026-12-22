# oXySol architecture — contract

Status: contract v0.6. History: `git log --oneline -- docs/tech/architecture.md` (each squash commit names its task `[ID]`); this line is not a changelog.
Any contract change lands in this file in the same PR. Rationale: [decisions.md](decisions.md).

## Abstract

This document is the architectural contract of oXySol: package responsibilities and dependency direction, repository layout, and the public boundaries of `oxysol-core`, `oxysol-tui`, and `oxysol`. Domain details owned by sibling documents are summarized briefly and linked to [game-rules.md](game-rules.md), [dev-bridge.md](dev-bridge.md), [snapshot.md](snapshot.md), [sound.md](sound.md), [mst.md](mst.md), and [workflow.md](workflow.md).

## Contents

- [Packages and dependency direction](#packages-and-dependency-direction)
- [Layout](#layout)
- [Engine (`oxysol-core`)](#engine-oxysol-core)
- [TUI (`oxysol-tui`)](#tui-oxysol-tui)
- [Application (`oxysol`)](#application-oxysol)
- [Errors and logging](#errors-and-logging)
- [Card font build (`cargo xtask fonts`)](#card-font-build-cargo-xtask-fonts)
- [Sound manifest and `.mst` tooling (`cargo xtask mst`)](#sound-manifest-and-mst-tooling-cargo-xtask-mst)
- [Quality gates](#quality-gates)

## Packages and dependency direction

| Package | Path | Responsibility | Allowed dependencies |
|---|---|---|---|
| `oxysol-core` | `crates/core` | cards, decks, shuffling, rules of the games, session (undo/redo, replay) | `serde`, `thiserror` |
| `oxysol-music` | `crates/music` | MIDI sequencing, built-in synthesizer, `Waveform`/`Timbre`/`Kit`, `Role` and `Hit` (no settings, cues, tags, files, device, terminal or localization) | `midly`, `serde`, `thiserror` |
| `oxysol-mst` | `crates/mst` | `.mst` music sheet parser and MIDI compiler (text in, bytes out; never linked into `oxysol`) | `oxysol-music`, `midly`, `thiserror` |
| `oxysol-audio` | `crates/audio` | manifest and style loading into `Library`, tag `Settings`/`Rule` to `Mix`, playlist, scenes, win pause, real-time `Engine`, `Player` (`cpal` under feature `device`) | `oxysol-music`, `serde`, `toml`, `thiserror`, `tracing`, optional `cpal` (feature `device`) |
| `oxysol-tui` | `crates/tui` | rendering, layout, input, themes, localization, screens, accessibility, the search for winnable deals (state only; the solving runs behind the `Solver` trait) | `oxysol-core`, `ratatui` (Crossterm via `ratatui::crossterm`), `serde`, `toml`, `thiserror`, `tracing` |
| `oxysol` | `src/` (lib + bin) | entry point, arguments, paths, SQLite persistence, audio asset embedding and TUI-to-audio adapter, clipboard, logging, panic hook | `oxysol-core`, `oxysol-audio`, `oxysol-tui`, `rusqlite` (`bundled`), `serde`, `serde_json`, `toml`, `time`, `directories`, `arboard` (default features off), `tracing`, `tracing-subscriber`, `thiserror`, `oxysol-snapshot` (feature `dev-bridge` only; `toml` and Windows `winresource` in build dependencies; `midly`, `oxysol-music`, `ratatui`, `tempfile` in dev dependencies) |
| `oxysol-snapshot` | `dev/snapshot/` | deterministic cell-buffer-to-SVG renderer and SVG-to-PNG rasterizer with the embedded `oXySol Mono` font (`publish = false`, never linked into default/release `oxysol`) | `ratatui` (default features off), `resvg` (with `text` and `fontdb`), `thiserror` |
| `oxysol-mcp` | `dev/mcp-server/` | standalone MCP stdio server (decision T-91) that builds `oxysol` and drives it as a child process over `--dev-bridge`, so the session and every rule stay in `oxysol`: tools `new_game`, `step`, `capture_screenshot` (PNG as MCP image content), `get_state` (the export text as MCP text content), `get_screen` (the text frame as MCP text content), `get_logs` (ring buffer of the last 200 bridge responses) and `quit`; learns the games, themes, languages and rule options from the bridge's `describe` and writes them as suggestions in the `new_game` argument descriptions, never as `enum`s (`publish = false`, never linked into `oxysol`) | `rmcp`, `tokio`, `base64`, `serde`, `serde_json`, `tempfile`, `thiserror` |
| `xtask` | `xtask/` | `check`, `report`, `affected`, `lint`, `docs`, `fonts`, `mst`, `sync-metadata`, `worktrees`, `preflight`, `version`; under feature `art`: `icon`, `locale-diff`, `screenshots`, `curated-seeds`, `scenarios`, `site-pages` | `oxysol-audio` (without `device`), `oxysol-mst`, `oxysol-music`, `midly`, `serde`, `serde_json`, `sha2`, `syn`, `proc-macro2`, `toml`, `toml_edit`, `thiserror`, `ra-ap-rustc_lexer`; optional `oxysol-core`, `oxysol-tui`, `oxysol-snapshot`, `ratatui` (feature `art` only) |

`oxysol` → `oxysol-tui` → `oxysol-core`, `oxysol` → `oxysol-core`, `oxysol` → `oxysol-audio` → `oxysol-music`,
`oxysol` (dev-dependency) → `oxysol-music`, `oxysol-mst` → `oxysol-music`, `xtask` → `oxysol-mst`,
`xtask` → `oxysol-music`, `xtask` → `oxysol-audio` (without feature `device`), `oxysol` (feature
`dev-bridge`) → `oxysol-snapshot`, and `xtask` (feature `art`) → `oxysol-core`, `oxysol-tui`
(feature `dev`) and `oxysol-snapshot` (neither `oxysol-core` nor `oxysol-tui` depends on `oxysol-music` or
`oxysol-audio`, neither `oxysol-music` nor `oxysol-audio` depends on `oxysol-core` or `oxysol-tui`, `oxysol` never depends on
`oxysol-mst`, `oxysol-snapshot` depends on no project package, `oxysol-mcp` depends on no project
package, no product package (`oxysol-core`, `oxysol-tui`, `oxysol-music`, `oxysol-audio`,
`oxysol-mst`) depends on `oxysol-snapshot`, and no package depends on `oxysol-mcp`). The engine uses no `std::fs`, `std::io`, `std::env`, `std::time`,
`std::net`, `std::process`, `std::thread` and no printing macros.

## Layout

```text
metadata.toml            canonical metadata (name, version, license, URL)
about.toml about.hbs     cargo-about configuration and template for THIRD-PARTY-LICENSES.md (release time only, T-31)
src/                     main.rs lib.rs about.rs cli.rs new_window.rs console.rs console/display.rs console/card_font.rs console/font.rs console/sizing.rs paths.rs storage/ logging.rs panic_hook.rs error.rs clipboard.rs solver.rs seed.rs theme.rs priority.rs snapshot.rs snapshot/ (model.rs build.rs rules.rs file.rs tests/) audio/ (mod.rs assets.rs sample.rs step.rs genre_pieces.rs) dev_bridge/ (under feature `dev-bridge`)
crates/audio/src/        lib.rs settings.rs style.rs library.rs (+ library/audible.rs library/error.rs library/manifest.rs library/styles.rs) engine.rs (+ engine/audition.rs engine/command.rs engine/control.rs engine/listen.rs engine/playlist.rs engine/render.rs) player.rs (+ player/active.rs player/device.rs player/loss.rs player/queue.rs player/reopen.rs player/shared.rs player/worker.rs)
crates/core/src/         card.rs deck.rs rng.rs pile.rs moves.rs rules.rs game.rs game/ (names.rs options.rs rules.rs variant_spec.rs catalog.rs) session.rs (+ session/hint.rs no_win.rs position.rs record.rs sample.rs stock_memory.rs vote.rs) curated/ (mod.rs table.rs) notation/ (mod.rs card.rs pile.rs moves.rs error.rs tests/) achievements/ (mod.rs counters.rs rules.rs registry.rs)
crates/core/src/games/   mod.rs (helpers shared by the games) finish.rs progress.rs parts/ (fans, reserve, base-rank foundations, redeal pool, talon) klondike/ spider/ freecell/ pyramid/ yukon/ scorpion/ golf/ tripeaks/ canfield/ belle_lucie/
                         (each: mod.rs family.rs rules.rs moves.rs finish.rs tests.rs and tests/; yukon/, scorpion/ and freecell/ add setup.rs)
crates/core/src/solver/  mod.rs (API) position_search.rs recipe.rs face.rs hash.rs packed/ (mod.rs limbs.rs) board/ (columns/ foundations.rs layout.rs play.rs steps.rs talon/) waste/ (mod.rs steps.rs) search/ (complete/ weighted_best_first.rs beam.rs store/ poll.rs step_bits.rs step_buf/ visited/) klondike/ spider/
                         freecell/ pyramid/ yukon/ scorpion/ golf/ tripeaks/ (klondike/, freecell/, spider/, yukon/, scorpion/ include layout/) tests/
crates/core/tests/       curated_seeds.rs hint_no_op.rs hint_perf.rs no_win_claims.rs sampled_hint_perf.rs solver_memory.rs
                         playout/ (random playouts over Variant::ALL)
                         solver_perf.rs (ignored benchmark: 50 seeds per variant)
                         solver_stop.rs (the cooperative stop of every driver, P8-59)
                         flows/ (per-variant Session scenarios, golden deals, pinned save JSON)
                         perf_support/ support/
crates/mst/src/          lib.rs problems.rs tokens.rs headers.rs (+ headers/fields.rs headers/time_order.rs) bars.rs (+ bars/item.rs bars/target.rs bars/timed.rs bars/resolve.rs) compile.rs format.rs meta.rs rules.rs (+ rules/sections.rs rules/tags.rs)
crates/music/src/        lib.rs role.rs sequence.rs synth.rs (+ synth/voice.rs synth/voice_setup.rs) timbre.rs
crates/tui/build.rs      embeds assets/cards/{fronts,backs}/*/style.toml and codepoints.toml (reruns only on assets/cards)
crates/tui/src/          lib.rs terminal.rs app.rs (+ app/ submodules; snapshot/ under feature `dev`) action.rs (+ action/commands.rs screen_input.rs) input.rs (+ input/caps_lock.rs table.rs table/bindings.rs) mouse.rs caps.rs clock.rs glyphs.rs (+ glyphs/wgl4.rs) card_style.rs (+ card_style/manifest.rs) celebration.rs (+ celebration/picker.rs playback.rs fireworks.rs drums.rs trumpets.rs)
                         events/ (mod.rs, achievements.rs, counters.rs, log.rs, notice.rs) headless/ (mod.rs, actions.rs, play.rs, trace.rs, lint/, under feature `dev`) i18n.rs (+ i18n/diff.rs i18n/locale.rs i18n/plural.rs i18n/flags.rs) settings.rs (+ settings/ submodules) solver.rs storage.rs (+ storage/counters.rs storage/memory.rs) audio.rs (+ audio/genres.rs options.rs sample.rs) clipboard.rs export.rs announce.rs
                         theme/ layout/ widgets/ screens/
locales/<lang>/          meta.toml common.toml menu.toml board.toml settings.toml help.toml cards.toml cli.toml
                         audio.toml rules.toml stats.toml achievements.toml
assets/cards/fronts/<style>/   style.toml glyphs/*.svg
assets/cards/backs/<style>/    style.toml glyphs/*.svg
assets/cards/codepoints.toml   glyph → code point registry
assets/themes/<id>.toml        embedded built-in themes (dark, light, high_contrast, monokai, dracula, nord, gruvbox, snowy_holidays, fireworks_eve, tokyo_night, miami_day)
assets/icon/                   SVG icon sources and generated icon files
assets/snapshot/               embedded rules text and guide for exports
assets/audio/manifest.toml    generated sound manifest (version, [[sound]] entries with id, style for effects, kind, title, tags, file, sha512)
assets/audio/music/            *.mst *.mid — shared music pieces
assets/audio/win/              *.mst *.mid — shared win celebration sounds
assets/audio/<style>/          style.toml *.mst *.mid
dev/snapshot/src/        lib.rs grid.rs shapes.rs raster.rs tests.rs
dev/mcp-server/src/      lib.rs main.rs server.rs transport.rs offered.rs tools.rs error.rs build/ managed/ process/ test_support/ tests.rs real_game_tests.rs
dev/scenarios/           *.jsonl sessions run by `cargo xtask-art scenarios`
xtask/src/               main.rs art.rs check.rs check_capture.rs check_result.rs affected.rs docs.rs report.rs version.rs version_scheme.rs sync_metadata.rs lint/ fonts.rs mst/ curated_seeds/ locale_diff.rs preflight/ worktrees/ scenarios.rs scenarios/ icon/ screenshots/ site_pages/
tests/                   architecture/ integration/ e2e/   (each with main.rs)
docs/                    site/ wiki/ tech/ task_list/
.github/workflows/       pr.yml main.yml release.yml site.yml
build/                   install and developer build scripts for Windows, Linux and macOS
```

## Engine (`oxysol-core`)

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
    Remove { first: PileRef, second: Option<PileRef> },       // Pyramid: a pair, or a lone king
}
impl Move { pub fn source(&self) -> Option<PileRef>; pub fn target(&self) -> Option<PileRef>; }

pub enum MoveError { /* rejection reasons: Unsupported, NoSuchPile, EmptySource, FaceDown,
                        InvalidSequence, TargetRejects, StockEmpty, EmptyColumnBlocksDeal, … */ }

pub enum GameFamily { Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks, Canfield, BelleLucie } // generated with Variant by game_list! in game/names.rs (T-88)
pub enum StockKind { None, DrawToWaste, DealRows }          // StockKind::is_present()
pub enum FoundationOrder { None, AceUp, BaseUp, KingDown, PairsToThirteen }
pub enum PyramidKind { None, Pyramid, Peak }                // P8-79, T-88/T-89: whether and how PileRef::Pyramid is named
pub struct Facts {                                          // explicit domain facts per concrete variant (no ..BASE, P8-79, T-88/T-89)
    pub aliases: &'static [&'static str], pub deck_size: u16, pub stock: StockKind, pub draw_count: u8,
    pub has_reserve: bool, pub waste_moves: bool, pub runs: bool, pub pair_removal: bool,
    pub foundation: FoundationOrder, pub pyramid: PyramidKind,
}
pub struct VariantSpec {                                    // built from GameRules (P7-59, T-72; dispatch since P8-81); deck sizes: SINGLE_DECK_SIZE, DOUBLE_DECK_SIZE
    pub family: GameFamily, pub name: &'static str, pub aliases: &'static [&'static str],
    pub deck_size: u16, pub stock: StockKind, pub has_reserve: bool,
    pub waste_moves: bool, pub runs: bool, pub pair_removal: bool, pub foundation: FoundationOrder,
}
pub enum Variant { Klondike(DrawCount), Spider(SuitCount), FreeCell(FreeCellRules), Pyramid(PyramidRules), Yukon(YukonRules), Scorpion(ScorpionRules), Golf, TriPeaks, Canfield, BelleLucie }
pub struct GolfRules;                                       // zero-sized rule-set marker for Golf (game_list!, T-88)
pub struct TriPeaksRules;                                   // zero-sized rule-set marker for TriPeaks (game_list!, T-88)
pub struct CanfieldRules;                                   // zero-sized rule-set marker for Canfield (game_list!, T-88)
pub struct BelleLucieRules;                                 // zero-sized rule-set marker for La Belle Lucie (game_list!, T-88)
impl Variant {
    pub const ALL: [Variant; /* generated */];               // every concrete variant, menu order (generated by game_list!)
    pub fn spec(self) -> VariantSpec;                        // built from self.rules()
    pub fn family(self) -> GameFamily;                       // self.rules().family(); the dispatch match is generated by game_list!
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
    fn forced_finish(&self) -> Option<Vec<Move>>;        // moves that finish a certain win, else None
    fn is_covered(&self, pile: PileRef) -> bool;         // default false; Pyramid: a card under a card still on the table
}
pub fn deal(variant: Variant, seed: u64) -> Box<dyn Game>;    // the only place that knows all games; default options
pub fn deal_with(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game>;  // asks variant.rules().deal(seed, options); each game reads its own fields
pub enum OptionId { KlondikePasses, KlondikeAnyEmpty, SpiderDealEmpty, FreeCellCells, GolfWrap, GolfKingStops, TriPeaksNoWrap, CanfieldDrawOne, CanfieldPartialMove, BelleLucieMerci }
pub enum OptionValues { Bool, Choices(&'static [&'static str]) } // as_strs(); default at index 0
pub struct OptionDef { pub id: OptionId, pub name: &'static str, pub values: OptionValues, /* private access */ } // bool(), choice(), index(), #[must_use] apply() -> bool, is_default(), value_str() -> Option<&'static str>
pub enum StockPasses { Unlimited, Three, One }            // Klondike passes through the stock (default Unlimited)
pub struct GameOptions {                                   // P6-06, T-53; Default = every rule as before, serde(default)
    pub klondike_passes: StockPasses, pub klondike_any_empty: bool, pub spider_deal_empty: bool,
    pub golf_wrap: bool, pub golf_king_stops: bool, pub tripeaks_no_wrap: bool, pub freecell_cells: FreeCellCells,
    pub canfield_draw_one: bool, pub canfield_partial_move: bool, pub belle_lucie_merci: bool,
}
impl GameOptions { pub const DEFAULT: Self; pub fn for_variant(self, variant: Variant) -> Self; pub fn is_default_for(self, variant: Variant) -> bool; } // for_variant copies every definition of variant.rules().options() into DEFAULT; is_default_for asks every definition
```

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
- `is_covered` (O-105) is read-only and answers whether the card at a pyramid or TriPeaks position is covered by a card still on the table, the same rule `legal_moves` uses. Every other game and every non-pyramid or empty pile answers `false`. The TUI uses it only to draw covered cards differently; it never decides a move from it.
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
  turn), budget 5000 positions; Canfield — stock and waste empty, then the closure of foundation moves from the reserve and column tops empties the table. `Session::forced_finish` delegates; nothing is applied until the
  caller plays the moves through `Session::apply`.
- **Rules shared with the solver (P8-60):** `rules.rs` has one definition of each rule that a game and its
  solver both need, on plain suit and rank numbers: `fits_by_rule` with a `BuildRule` (`BuildRule::fits` is the
  same for two `Card`s), `freecell_run_capacity` with an `EmptyColumn` and a `RunTarget`, and `rank_plays_onto`
  with a `RankWrap`. A solver family never writes such a rule again.
- **The Yukon family (P4-10a):** `games/yukon/` plays every rule set with one move code. A rule set is a
  `YukonRules` value; `games/yukon/setup.rs` maps it to its building rule (`YukonRules::build` →
  `BuildRule`, checked by `BuildRule::fits(top, card)`) and its deal (`YukonRules::deal_plan` → `Deal
  { down: [usize; 7], up: [usize; 7], stock: usize }`, face-down and face-up cards per column and the
  cards left for the stock; the deal uses the whole deck). Any face-up card moves with every card above it, in or out of sequence; only the bottom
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
- **The Scorpion family (P7-05, P7-57):** `games/scorpion/` plays Scorpion (`Classic`), Wasp (`Wasp`) and
  Three Blind Mice (`ThreeBlindMice`) with one engine (`setup.rs` holds `EmptyColumn` and `Deal`).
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
- **Golf (P5-04):** `games/golf/`. Seven columns of five face-up cards (`PileRef::Tableau(0..7)`), a stock
  and one waste (`PileRef::Stock`, `PileRef::Waste`), no foundation. The deal turns the first stock card
  onto the waste, so 16 cards stay in the stock. The only card move is `Move::Transfer { from:
  Tableau(i), to: Waste, count: 1 }`, legal when the column top is one rank higher or lower than the
  waste top, in any suit. A king and an ace are **not** adjacent by default (`GameOptions::golf_wrap` makes them so):
  `rules::rank_plays_onto` with a `RankWrap` is the rule, shared by Golf, TriPeaks and their solvers. `Move::Stock` turns one card onto the waste; an empty stock is
  `MoveError::StockEmpty` and the waste never goes back (one pass), so `stock_status` reports
  `recycles_left: Some(0)`. Cards never leave the waste. The game is won when every column is empty,
  whatever is left in the stock. The hint is the play from the tallest column (the lowest on a tie),
  else the stock turn.
- **TriPeaks (P6-05):** `games/tripeaks/`. 28 cards dealt into three overlapping peaks (`PileRef::Pyramid { row, index }`,
  rows of 3, 6, 9 and 10; only row 3 starts face up, a card flips face up once both cards covering it
  are gone), a stock of 23 and one waste started with 1 card (`PileRef::Stock`, `PileRef::Waste`), no
  foundation. `Move::Transfer { from: Pyramid { .. }, to: Waste, count: 1 }` is legal when the
  uncovered peak card is one rank higher or lower than the waste top in any suit, with King–Ace
  wrapping by default; `GameOptions::tripeaks_no_wrap` turns the wrap off per game (`TriPeaks.wrap`). `Move::Stock` turns one card onto the
  waste with no redeal (`recycles_left: Some(0)`). Cards never leave the waste. Won when all 28 peak
  cards are cleared. The hint prefers a play that uncovers a parent card or opens follow-up plays,
  else the stock turn.
- **Canfield (P8-05, T-98):** `games/canfield/`, composed from the shared generic parts under `games/parts/`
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
  No solver yet (`has_model` is `false`, P9-28).
- **La Belle Lucie (P9-06, T-98):** `games/belle_lucie/`, composed from the shared generic parts under
  `games/parts/` (`BaseFoundations<4>` at `Rank::Ace`, `Fans<18>`, `RedealPool`). All 52 cards start face
  up in 17 fans of three cards and 1 fan of one card (`PileRef::Tableau(0..18)`), with 4 ace-up
  foundations (`PileRef::Foundation(0..4)`) and no stock or waste (`StockKind::None`, `has_redeal: true`).
  Single top cards move onto foundations or onto non-empty fans one rank higher in the same suit; empty
  fans stay empty. `Move::Redeal` gathers remaining fan cards, shuffles deterministically from `(seed,
  redeal_number)` (undo-safe), and redeals in threes up to twice per game (`Game::redeal_status()` reports
  `RedealStatus { redeals_done, redeals_left, merci }`). With `GameOptions::belle_lucie_merci` on, once
  after the last redeal `Move::Extract { from, index, to }` pulls one buried card onto an accepting
  foundation or fan. Won when all 52 cards reach the foundations. No solver (`has_model` is `false`).
- The solver (P2-08, `crate::solver`, decision T-29) answers whether a deal, or a position of a game of it,
  can be won:

  ```rust
  pub enum Verdict { Winnable { moves: Vec<Move> }, Unwinnable, Unknown }
  pub struct SolveBudget { pub nodes: u64 }                 // a count of generated positions, never time
  impl SolveBudget { pub const fn nodes(n: u64) -> Self; pub fn default_for(v: Variant) -> Self; pub fn default_for_with(v: Variant, o: GameOptions) -> Self } // default_for[_with] asks default_budget[_with]
  pub fn default_budget(variant: Variant) -> Option<u64>; // asks default_budget_with(variant, GameOptions::DEFAULT)
  pub fn default_budget_with(variant: Variant, options: GameOptions) -> Option<u64>; // asks variant.rules().solver().map(|r| r.budget_for(options.for_variant(variant))); Some(nodes) for every modeled variant, None for any variant without a recipe; each family budget stands in its family.rs (with Klondike option-aware overrides in solver/klondike/)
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

  Every variant except Canfield and La Belle Lucie has a model. The Scorpion family (P9-27, decision T-82) is one packed 128-bit
  best-first model (`solver/scorpion/`) for Scorpion, Wasp and Three Blind Mice: columns build down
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

  `solve_from` (O-115, T-47) judges the position reached by `played` on a fresh `deal` (default
  `GameOptions`); `solve_from_with` judges the position reached by `played` on `deal_with` under
  `options` (narrowed with `GameOptions::for_variant`), returning `Unknown` at 0 nodes when
  `SolverRecipe::covers` rejects them. `SolveBudget::default_for_with` returns the option-aware default node budget (`default_budget_with`). Their `Winnable` moves
  start at that position, without `played`; a won position gives `Winnable` with no moves, and an
  illegal move in `played` gives `Unknown`. `solve` and `solve_with` are the cases with nothing
  played. The search itself
  (`solver/position_search.rs`, `search_from_piles`) takes `options` along with `piles()` and `stock_status()`.
  Every family is described by `GameRules` (Yukon and Golf in P8-79, the rest in P8-80) and dispatch
  goes through `Variant::rules()` (P8-81; see [game-rules.md](game-rules.md)); the families run through
  their `SolverRecipe` (`solver/recipe.rs`), which binds a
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
  which ends the search early when a model predicts a certain win. Spider with 1 suit, Pyramid
  Classic, Golf and TriPeaks use a depth-first search, while Klondike, FreeCell, Pyramid Relaxed,
  the Yukon family and the Scorpion family use a best-first search (with a 5,000-node depth-first probe for Klondike
  and for Yukon Classic, Alaska and Moosehide, via `SolverRecipe::probe_then_best_first`); Golf keeps exact 32-bit keys and TriPeaks and
  Pyramid keep exact 64-bit keys in the visited set (the whole position relative to the root of the
  search, in fixed bit fields), and the other games keep 128-bit canonical keys (column and cell
  order ignored). Best-first, weighted best-first and
  beam share one generic node store (`search/store/`: `StateCodec<M>`, `Whole`, `Chunks<T>`,
  `Node<C>`, `NodeArena` and `OpenHeap`; non-`'static` models such as `Position<'a>` are supported):
  each node holds `{ code: C, parent: u32, depth: u16, step: u16 }` with root at index `0` (16 B
  with `u64`, 24 B with `[u64; 2]`, 32 B with `[u64; 3]`, 104 B with Spider's `[u8; 96]`), packing
  steps through `Model::pack_step` / `Model::unpack_step`. Each family lists its own step fields and
  builds the code from the shared parts in `search/step_bits.rs` (a range-checked `Field`, a run, a
  draw or a play). Pyramid packs positions into an exact `u64` (59 bits, no check bits,
  `solver/pyramid/layout.rs`, searched with `VisitedTable<u64>` via `SolverRecipe::best_first_table`),
  Klondike packs positions into `[u64; 2]` (128 bits: 117 payload bits for default options and 119
  bits with limited `klondike_passes`) or `[u64; 3]` (192 bits when `klondike_any_empty` is on,
  extending each column base from 4 to 6 bits, `solver/klondike/layout/`), covering all
  combinations of `klondike_passes` and `klondike_any_empty` across draw 1 and draw 3 (P7-13); Yukon packs Russian Solitaire (92 bits) and Australian
  Patience (121 bits, searched with `VisitedTable<u128>` via `SolverRecipe::best_first_table`) into
  `[u64; 2]` and Classic, Alaska and Moosehide (148 bits) into `[u64; 3]` (`solver/yukon/layout/`),
  the Scorpion family into `[u64; 2]` (`solver/scorpion/layout/`: Classic 99 payload + 29 check
  bits, Wasp 113 + 15, Three Blind Mice 94 + 34), FreeCell into `[u64; 3]` (192 bits,
  `solver/freecell/layout/`, for one to eight cells and eight or ten columns, P7-13) and Spider
  into `[u8; 96]` (`solver/spider/layout/`, covering
  `GameOptions::spider_deal_empty` across 1, 2 and 4 suits and disabling the "fewer than ten
  cards on the table" dead check when enabled, P7-13) relative to
  the root (`solver/packed/` defines the `Word` trait for `u64`, `[u64; 2]` and `[u64; 3]`, and
  writes and checks the fields). A root that does not fit its codec is searched with `Whole`
  positions; any codec failure, out-of-range or invalid step code, or `parent`/`depth` bound
  overflow ends the search cleanly as `Unknown` without panicking or claiming exhaustion. Spider
  with 2 and 4 suits mostly answers `Unknown`. `SolveBudget::default_for` is tuned to about half a
  second per deal in a release build; `SolveBudget::default_for_with` raises Klondike to 350,000
  positions when `klondike_passes` is `Three` or `One` while staying within the 32 MiB paired-lane
  cap and T-100 time targets.

  `solver/board/` holds the parts a table is made of: `Foundations`, `Columns<COLUMNS, DEPTH>` with
  their face-down counts, `Talon<CARDS>` (drawn once or with unlimited/finite cycling redeals), `settle_foundations`
  (covering both draw-1 waste settling and draw-3 column-only settling) and `settle_with_cells`. It
  names no game. A model composes the parts and passes its own `is_safe` to the loop, because when
  a card may stay home for good depends on the rules; no game's test may serve another. Yukon,
  Scorpion, Spider, FreeCell and Klondike are built on it (P8-60, O-137, P9-27).

  Every model is held to one contract by `solver/tests/` (P8-60), with one list of models in
  `models.rs`. `contract.rs` plays the steps of `steps` and `ranked_steps` and the moves of `settle`
  on the engine and compares the positions, compares `apply` with `replay`, confirms `may_finish`
  with `forced_finish`, and reads all 65,536 step codes. `contract/codecs.rs` gives a family the
  checks of its own layout: the round trip, a code that is damaged or lost (the search ends as
  `Unknown`, never as a proof) and, as a separate check that only a code with check bits needs,
  every flipped bit. `oracle.rs` is the only exhaustive search: it walks the engine or a naive copy
  of the rules (`Table`), never a model, and judges each claim of the solver: a position the dead
  test gives up is lost, a win is a win, and an exhausted space holds none. A new family is added to
  `models.rs`, runs these checks, and supplies only its extreme steps and its small positions.
- Serialized names are snake_case: `{"klondike":"three"}`, `{"free_cell":"classic"}`, `{"free_cell":"bakers_game"}`, `{"free_cell":"eight_off"}`, `{"free_cell":"seahaven_towers"}` (legacy `"free_cell"` also deserializes as Classic), `{"pyramid":"classic"}`,
  `{"yukon":"classic"}`, `{"yukon":"russian"}`, `{"yukon":"alaska"}`, `{"yukon":"moosehide"}`, `{"yukon":"australian"}`, `{"scorpion":"classic"}`, `{"scorpion":"wasp"}`, `{"scorpion":"three_blind_mice"}`, `"golf"`, `"tri_peaks"`, `"canfield"`, `"belle_lucie"`.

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
    pub fn undo(&mut self) -> bool;
    pub fn redo(&mut self) -> bool;
    pub fn can_undo(&self) -> bool;                               // cursor > 0
    pub fn can_redo(&self) -> bool;                               // cursor < moves.len()
    pub fn restart(&mut self);                                    // same deal, empty history
    pub fn game(&self) -> &dyn Game;
    pub fn legal_moves(&self) -> &[Move];                         // worked out once per position, then kept
    pub fn hint(&self) -> Option<Move>;                           // the hint under the session's knowledge (T-102); pure
    pub fn hint_answer(&self) -> HintAnswer;                      // wraps hint() and adds NoWinPossible once proven (P8-30); pure
    pub fn rule_hint(&self) -> Option<Move>;                      // the rule candidates only, never the solver; for every redraw
    pub fn set_hint_knowledge(&mut self, knowledge: HintKnowledge);  // drops the kept hints only when the value changes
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
neither the game nor the history. `undo` replays `moves[..cursor - 1]` from the seed; `redo` applies
the next move to the live game. Tests inject a toy game through crate-private constructors that take a
deal function; the public API only offers `new` and `restore`, which use `deal`.

`Session` also keeps one position key beside the move log: the key of the deal and one after each
move, so as many keys as moves plus one (T-85). The key is a hash of `piles()` — every pile,
its card ids and which cards are face up — and it is derived, never saved, so the record format does
not change. A new move truncates the keys together with the moves; undo and redo only move the
cursor, because the positions the game has had are always `..=cursor`. `Session::rule_hint` asks the
game for its candidates, applies each to a `fork` and takes the first whose position is not among those
keys, so following the hints cannot walk in a circle (a full stock round that returns to the deal is
such a repeat); it returns `None` when every candidate repeats. Every hint is pure: the game, the
record and the keys are unchanged.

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

The answers of a position — `legal_moves`, `rule_hint`, `hint` and `hint_answer` — are worked out at the first question
and kept in `OnceCell`s beside the game, not in the record (T-85). Every change that moves the position
(`apply`, `undo`, `redo`, `restart`) drops them in one place after it succeeds, so a refused move keeps
them and a redraw of an unchanged position asks the game nothing; `set_hint_knowledge` drops `rule_hint`,
`hint` and `hint_answer` only when the value changes. The TUI calls `Session::legal_moves`
and `Session::rule_hint` for what the board shows on every redraw, and `Session::hint` (or
`Session::hint_answer`) only when the player asks for a hint, so the solver never runs per frame (T-85, T-102).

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

Serialized types (`SessionRecord`, `Move`, `PileRef`, `Variant`) have stable serde names.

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
`F1-F4 T1-T10 R1-R2`); Golf `S W T1-T7`; TriPeaks `S W` and the peaks `P1.1`..`P4.10`; Canfield `S W R1 F1-F4 T1-T4`; La Belle Lucie `F1-F4 T1-T18` (`D` redeals, `T3.1-F1` extracts a buried card with merci).

The export of a game (P8-37, decision T-77) lives in `oxysol` (`src/snapshot.rs`, `src/snapshot/`): see [snapshot.md](snapshot.md) for the format and field contract. `View` and `Format` are the interface's own pair (`oxysol_tui::ExportView` and `ExportFormat`), re-exported under these names: one definition serves the export, the bridge and the file. Writing the file is `src/snapshot/file.rs` (`FileExporter`), the one place that knows a folder, a clock and a name.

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
pub mod ids { /* FIRST_GAME, FIRST_WIN, FIRST_RESTART, WIN_AFTER_RESTART, TEN_WINS, KLONDIKE_FAMILY_WON, SPIDER_FAMILY_WON, FREE_CELL_FAMILY_WON, PYRAMID_FAMILY_WON, YUKON_FAMILY_WON, SCORPION_FAMILY_WON, GOLF_FAMILY_WON, TRI_PEAKS_FAMILY_WON, CANFIELD_FAMILY_WON, BELLE_LUCIE_FAMILY_WON, EVERY_VARIANT_STARTED, WIN_STREAK_3, WIN_STREAK_5, WIN_STREAK_10, FIFTY_WINS, HUNDRED_WINS, FIVE_HUNDRED_WINS, WIN_WITHOUT_HELP */ }
pub const REGISTRY: &[AchievementEntry];                            // achievements with WGL4 Unicode and printable ASCII icons (O-160); the family entries are built from `GameFamily::ALL` via `family_achievement` in `achievements/registry.rs`
pub fn find(id: &str) -> Option<&'static AchievementEntry>;
pub fn check<S: Borrow<str> + Ord>(counters: &Counters, already_earned: &BTreeSet<S>) -> Vec<&'static str>;
pub fn check_in<S: Borrow<str> + Ord>(registry: &[AchievementEntry], counters: &Counters, already_earned: &BTreeSet<S>) -> Vec<&'static str>;
```

## TUI (`oxysol-tui`)

```rust
pub struct Deps {
    pub storage: Box<dyn Storage>,
    pub audio: Box<dyn Audio>,
    pub clipboard: Box<dyn Clipboard>,
    pub exporter: Box<dyn Exporter>,      // writes the export of the game (P8-40); the TUI never sees a file
    pub caps: TerminalCaps,
    pub seeds: Box<dyn FnMut() -> u64>,   // fresh seed for "New game"; a typed seed bypasses it
    pub celebration_seed: u64,            // entertainment RNG seed for win celebrations (T-54)
    pub start_seed: Option<u64>,          // `--seed`: the main menu opens on the games dealt from it
    pub start_game: Option<Variant>,      // `--game`: dealt at once at the end of `App::new`
    pub start_locale: Option<Locale>,     // `--lang`: the language of this run only
    pub version: &'static str,            // effective version (T-21), computed by the root `build.rs`
    pub sound_styles: Vec<StyleInfo>,     // every embedded sound style, in order (id + name from style.toml)
    pub user_theme: UserTheme,            // optional `theme.toml` in `AppPaths::data_dir()`, loaded once at start
    pub solver: Box<dyn Solver>,          // checks deals off the UI thread (P3-20)
    pub display: DisplayDeps,             // console (O-16, P3-16): `Box<dyn ConsoleDisplay>`, `DisplayFacts { owns_window, kind, flag }`, `Box<dyn ConsoleFont>`, `priority: PriorityDeps`
    pub zone: Zone,                       // statistics history (O-97): `Zone::Local { minutes }` = the system's offset from UTC, or `Zone::Utc` when it is unknown
    pub catalog: Catalog,                 // the families the menu and the statistics walk over (P8-85); the binary hands in `Catalog::STANDARD`
}
pub enum Input { Key(KeyEvent), Mouse(MouseEvent), Resize(u16, u16), Tick }
pub enum Screen { MainMenu, GameSelect, Board, Settings, Stats, Achievements }
pub enum Modal { Help(HelpWindow), Guide(GuideWindow), Moves(MovesWindow), Quick(QuickOptions), Win(WinDialog), Text(TextDialog) }
pub enum TextDialog { Pause { undo_allowed: bool, restart_focused: bool }, Confirm { prompt, on_yes: Box<Effect>, on_no: Option<Box<Effect>>, yes_focused }, GraphicsCheck(GraphicsCheck), Alert { message }, Search(SearchProgress), NoMoves { can_undo: bool, focus: usize }, NoWin { can_undo: bool, focus: usize } }
pub struct WinDialog { pub focus: usize, pub best: PersonalBest, pub celebration: CelebrationId, pub win: WinState }

impl App {
    pub fn new(deps: Deps) -> Self;                         // loads settings and the saved game from `Storage`
    pub fn handle(&mut self, input: Input, now: Instant);
    pub fn draw(&mut self, frame: &mut Frame);
    pub fn should_quit(&self) -> bool;
    #[cfg(feature = "dev")]
    pub fn snapshot(&self) -> UiSnapshot;                    // read-only, serializable UI state snapshot (T-42)
}
pub trait Clock { fn now(&self) -> Instant; }                // `SystemClock` in every build; `VirtualClock` under `dev`
pub fn run(deps: Deps) -> Result<(), TuiError>;   // terminal.rs: raw mode, alternate screen, mouse, event loop with `SystemClock`
pub fn restore_terminal();                        // best effort; a Drop guard calls it on every exit path of `run`
pub enum TuiError { Io(std::io::Error) }

pub trait Storage {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError>;
    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError>;
    fn load_game(&self) -> Result<Option<SavedGame>, StorageError>;
    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError>;
    fn clear_game(&mut self) -> Result<(), StorageError>;
    fn start_game(&mut self, variant: Variant, seed: u64, options: GameOptions, undo_allowed: bool) -> Result<GameId, StorageError>;  // history row; `GameRecord::options`, SQLite `games.options` JSON (default '{}')
    fn finish_game(&mut self, id: GameId, outcome: Outcome, elapsed_ms: u64, moves: u32) -> Result<(), StorageError>;
    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError>;   // +1 restart of a game without undo (P4-05)
    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError>;   // replaces the assist counters (P4-06)
    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError>;   // winnability of a history row (P3-20)
    fn history(&self) -> Result<Vec<GameRecord>, StorageError>;   // non-deleted rows, oldest first
    fn clear_history(&mut self) -> Result<(), StorageError>;      // soft-deletes history rows (O-120); saved_game, counters and achievements stay
    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError>;   // atomic batch in one transaction; returns new values of changed keys
    fn counters(&self) -> Result<Counters, StorageError>;         // all stored counters; unknown keys stay
    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError>;   // oldest first; unknown ids stay
    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError>;   // caller clock; INSERT OR IGNORE, true when newly recorded
}
pub struct EarnedAchievement { pub id: String, pub earned_at_ms: i64 }
pub struct GameId(pub i64);
pub enum Outcome { Won, Abandoned }
pub struct GameRecord {                   // one history row
    pub id: GameId, pub variant: Variant, pub seed: u64, pub options: GameOptions,
    pub started_at_ms: i64, pub finished_at_ms: Option<i64>,        // UTC, Unix milliseconds
    pub outcome: Option<Outcome>, pub elapsed_ms: Option<u64>,      // None while the game is open
    pub moves: Option<u32>,               // None for rows written before schema v2
    pub undo_allowed: bool,               // the undo mode of the game (P3-12)
    pub proof: Option<Proof>,             // what the solver said about the deal; None while unchecked (P3-20)
    pub counters: GameCounters,           // per-game counters (P4-05); later counters are new fields, the trait stays
}
pub struct GameCounters { pub restarts: u32, pub assist: AssistCounters }   // restarts of a game without undo; 0 for older rows and for games with undo
pub struct SavedGame { pub id: GameId, pub record: SessionRecord, pub elapsed_ms: u64, pub undo_allowed: bool }  // serde default true
pub enum StorageError {
    Io(std::io::Error),                              // file-level failure
    Corrupt { reason: String },                      // unreadable data (the app renames the file)
    Incompatible { found: u32, supported: u32 },     // schema newer than this build
    Backend { message: String },                     // any other backend failure, e.g. a rusqlite error
}
pub struct MemoryStorage { pub settings, pub game, pub history, pub counters, pub achievements, pub failing }   // test double and fallback

pub enum SoundCue { CardPick, CardPlace, CardFlip, StockDeal, Illegal, Undo, Hint, Celebration(CelebrationId), MenuMove, MenuSelect,
                    MenuOpen, MenuBack, MenuToggle, MenuStep(AudioChannel), MenuUnavailable }   // MenuStep names the adjusted channel
pub enum AudioChannel { Music, Game, Win, Menu }
pub enum MusicGenre { Jazz, Pop, Electro, Calm }                                // audio.genre.<id>
pub struct MusicGenres { pub jazz: bool, pub pop: bool, pub electro: bool, pub calm: bool } // at least one true
pub enum MusicPlace { InGameOnly, Everywhere }                                   // default: InGameOnly; Everywhere = game + main menu
pub struct ChannelSettings { pub enabled: bool, pub level: u8 }                 // level clamped to 0..=100
pub struct AudioOptions { pub enabled: bool, pub master: u8, pub music: ChannelSettings, pub game: ChannelSettings,
                          pub win: ChannelSettings, pub menu: ChannelSettings,
                          pub genres: MusicGenres, pub music_place: MusicPlace,
                          pub fades_on_win: bool }                               // default fades_on_win: true
pub struct AudioSettings { pub style: String, pub audio: AudioOptions }
pub enum AudioStatus { Ready, RemoteSession, NotBuilt, NoDevice, StyleFailed }   // why sound is or is not available
pub struct StyleInfo { pub id: String, pub name: String }                        // a sound style the settings offer
pub struct PieceInfo { pub id: String, pub title: String, pub tags: Vec<String>, pub length: Duration }   // a music or win piece of the library
pub enum SoundSample { Overall, Win(CelebrationFamilies), Music(MusicGenres), Genre(MusicGenre), FadeOnWin { genres: MusicGenres, families: CelebrationFamilies } }   // what the Sound tab lets the player hear
pub trait Audio {
    fn status(&self) -> AudioStatus;                     // the only status that plays is `Ready`
    fn available(&self) -> bool;                         // provided: `status() == Ready`
    fn configure(&mut self, settings: &AudioSettings);   // style, master, channel switches/levels, genres, place
    fn play(&mut self, cue: SoundCue);
    fn stop(&mut self, channel: AudioChannel);           // stop now, without changing the channel settings
    fn start_sample(&mut self, _sample: SoundSample) {}  // default empty; replaces the running sample, ignores the switches
    fn stop_sample(&mut self) {}                         // default empty
    fn sample_playing(&self) -> bool;                    // default false; a sample also ends by itself and with the device
    fn pieces(&self) -> &[PieceInfo] { &[] }             // default empty; the library's music and win pieces in manifest order
    fn playing_piece(&self) -> Option<&str> { None }     // default None; the id the running sample names
    fn set_in_game(&mut self, _in_game: bool) {}         // default empty; App updates on screen changes
    fn tick(&mut self, _now: Instant) {}                 // default empty; called on Input::Tick to reopen a lost device
}
pub struct NullAudio { status: AudioStatus }             // silent; reports the status it was built with (`NullAudio::new`)

pub trait Clipboard {
    fn copy(&mut self, text: &str) -> Result<(), ClipboardError>;
}
pub enum ClipboardError { Unavailable, Io(std::io::Error) }
pub struct NullClipboard;                                // every copy fails with Unavailable
```

- **Audio channels (P7-14, T-54):** `SoundCue::channel` assigns `Celebration(_)` to `Win`, the menu cues to `Menu`,
  `MenuStep(Game)` and `MenuStep(Win)` to the channel they name, and every other cue to `Game`; no cue belongs to more than one channel. `app/menu_cues.rs` emits the menu cues
  (O-151): `App::handle` compares what the player sees before and after one key press, mouse press, drag or wheel turn that
  reaches a menu (any screen but the board, or a dialog taking the keys), and plays at most one cue, never for a mouse
  move, a key release, typed text, Backspace in a text field or a board input. The first that fits wins (P7-19):
  1. The place changed: a dialog, a screen, a deeper main-menu view or a Settings tab opened is `MenuOpen`; going back to
     the main menu or its parent view, or closing a dialog, is `MenuBack`. Entering a game, and a button that closes its
     dialog and acts or changes a setting, are `MenuSelect`. A new language closes its list with the cue of rule 2.
  2. A setting changed: a level is `MenuStep` of its channel (`Menu` for the master level), a switch, a favourite or a
     folded group is `MenuToggle`, "Not now" on the low vision offer is `MenuBack`, any other value is `MenuStep(Menu)`.
  3. A button or row acted: `MenuSelect`.
  4. A search or a typed level was closed without a change: `MenuBack`.
  5. The focus moved: `MenuMove`.
  6. The screen or dialog refused the input (an inert row, a disabled action): `MenuUnavailable`. Each of them notes its
     own refusals, and `App` takes the note after the input.

  New settings reach `Audio::configure` before the cue, so a step sounds at the new level and a channel that is off stays
  silent. On a win, `BoardScreen::settle` only
  opens `Modal::win()`; `App` chooses one `CelebrationId` from `Settings::celebrations`
  (treating an empty set as all families allowed), avoiding immediate repeats using the injected `celebration_seed`
  independently of deal seeds and audio availability, and plays `SoundCue::Celebration(id)` once on the `Win` channel.
  Every celebration has its own file under `assets/audio/win/`; a test fails when one is missing.
  The mixer applies the owning channel's level (plus the existing 0.5 music trim), then master, then soft clipping. Switching a channel off and
  `Audio::stop` stop only that channel. `Settings::audio` is the nested `AudioOptions` and the only runtime audio
  state. `AudioOptions::enabled` switches all sound and is on by default; the master level keeps the player's value
  while it is off, and `Settings::audio` hands master 0 while it is off, so the audio output and every other consumer
  of `AudioSettings` see silence without a second check; the mixer in `oxysol-audio` gets only
  the levels made from them. A save without the field loads as sound on when its master level is above 0, and as sound off with the default level (70) when its master level is 0. Loading a pre-P7-18 save
  reconstructs master from `volume`, the three effects switches from `cues`, the music
  switch from `music`, and every channel level as 100; saving writes only the nested object, never the legacy fields.
  A partial `audio.music` object takes the same disabled switch and level 100 defaults as a missing object. No SQLite
  migration is needed.
- **Flow:** terminal event → `input` maps it to a semantic `Action` → `App` hands key and action to the
  current screen (or to the open modal) → the screen returns an `Effect` (`None`, `Goto`, `Start`, `Replay`, `SearchStep`, `Resume`,
  `Restart`, `SameSeed`, `Apply(Settings)`, `Preview(Settings)`, `LeaveSettings { keep, to }`, `Open(Modal)`, `CardSize(CardSizeSetting)`, `Board(BoardInput)`, `HowToPlay`, `Listen`, `CopySeed(u64)`, `Export`, `Winnable`, `CheckWinnable(Vec<Target>)`, `ClearHistory`, `Quit`; `Start` is
  `{ variant, seed: Option<u64>, undo_allowed: bool }`; `Replay` is `{ variant, seed, options, undo_allowed }`) → `App` applies it. Screens read a `ViewCtx` (`theme`, `glyphs`,
  `settings`, `caps`, `audio_status`, `sound_styles`, `saved: Option<SavedSummary>` (variant, elapsed, moves of the saved game, for the Resume row), `pointer`, clock instant `now`, `font: FontFacts`, active `notice`, `latest_achievement`, `playing_sample: Option<PlayingSample>`) and never change shared state or call `Storage` themselves.
- **Events and notifications (`events/`):** `AppEvent` (`GameStarted { variant }`, `GameWon { variant, restarted, without_help }`, `GameRestarted { variant }`, `GameAbandoned { variant, moved }`) is collected while `App::apply` and `App::sync_board` run, then dispatched synchronously once at the end of `App::handle` through `Dispatcher` in registration order to `Observer`s (`on_event(&mut self, event: &AppEvent, out: &mut Outbox)`): `LogObserver`, `CounterObserver`, and `AchievementObserver` (sharing `App`'s storage handle via `SharedStorage = Rc<RefCell<Box<dyn Storage>>>`, without overlapping borrows). Observers never call other observers and write notices into `Outbox`, which `App` drains after dispatching into `NoticeQueue`. `LogObserver` logs every `AppEvent` at `debug` and `notice_shown` logs each visible `Notice` at `info`, without personal data. `CounterObserver` maps each `AppEvent` to counter updates (`GameStarted` → `games_started` and `started.<name>` +1; `GameWon` → `wins`, `won.<name>`, `win_streak` +1, `best_win_streak` max, `wins_after_restart` +1 if `restarted`, and `wins_without_help` +1 if `without_help` (O-160); `GameRestarted` → `restarts` +1; `GameAbandoned { moved: true, .. }` → `win_streak` to 0) and applies them through `Storage::apply_counters`. `AchievementObserver` checks `oxysol_core::achievements::check` against the updated counters, records newly earned achievements once via `Storage::record_achievement`, logs each new unlock at `info`, and pushes one `Notice` (`achievements.notice.earned`) with the achievement's icon and localized name into `Outbox`; storage errors are logged once per observer without interrupting play. Each `Notice` (`Icon { unicode, ascii }`, localization key with arguments, `NOTICE_DURATION` = 4 s) waits in FIFO order and is rendered via `ViewCtx::notice` in `Token::Success` at the right end of the board `Now:` row (yielding to an active last event and reappearing once that event clears while its time lasts, and giving way before cutting `Now:`'s shortest wording; after a win the board records no last-move event, so every notice of that win is visible for its time behind the win dialog, QA-R3-01) and at the right end of the main menu footer row (replacing `menu.version` while active). `AchievementObserver` also puts each newly recorded achievement into the `Outbox` as the latest; `App` keeps it (`latest_earned`: newest `earned_at_ms` among the ids this build knows, on a tie the later one in `REGISTRY`, unknown ids skipped; read once from `Storage::earned_achievements()` at start, a read error logged once and showing nothing) and hands it to screens as `ViewCtx::latest_achievement`, resolved to icon and name only when drawn. The menu (`screens/main_menu/render.rs`) and the board (`screens/board/latest.rs`: right end of the Compact header row in the columns the facts leave, and on the `Game` compartment heading row between its heading and the new game button at Standard and Wide) draw it in `Token::Success`, whole or not at all, as the first thing dropped when there is no room; it never moves, shortens or wraps another text and is information only (no focus, click or key).
- **Achievements screen (`screens/achievements.rs`, O-159):** opened from the main menu (`menu.achievements`), receives `Storage::earned_achievements()` when navigated to, and lists every entry of `oxysol_core::achievements::REGISTRY` with its sign (its WGL4 Unicode / printable ASCII icon when earned via `Glyphs::achievement_sign`, `·` / `-` via `Glyphs::achievement_unearned` when not yet earned), localized name, condition, and earned date/time (`stats::format_date_time` in `Zone`) or `achievements.status.not_yet`; earned rows render in `Token::Success` + `Token::Text` and unearned rows in `Token::TextMuted`; the status column reserves the width of a date from the start, so the table never moves when a date replaces the not-yet words (QA-R1-04). Supports keyboard (`Up`/`Down`, `PageUp`/`PageDown`, `Home`/`End`, `Tab`/`Shift+Tab` between the list and `[ Back ]`, `Esc`) and mouse (wheel, row click, scrollbar click/drag, `[ Back ]`, clickable footer).
  The key table `KEY_TABLE` in `input/table/bindings.rs` (re-exported from `input.rs`) is the single source for scoped key mapping (`Scope::Global` or `Scope::Screens`), the help overlay (`sections_for`) and the footer (`action_for_key_in`); `Action` wraps `Nav` (shared navigation/global commands), `DockCommand`, `BoardCommand`, `GameSelectCommand`, `SettingsCommand`, `StatsCommand` and `WorkCommand`, and `App` projects `Action` into each screen's own input enum (`MainMenuInput`, `GameSelectInput`, `BoardInput`, `SettingsInput`, `StatsInput`, `Nav`) so screen and window handlers match exhaustively with no dead arms from other screens; while a modal or confirm layer holds keys, `action_for_overlay_key` adds overlay navigation (`PageUp`, `PageDown`, `Home`, `End`, `Left`, `Right`) without listing them on screens where they do nothing;
  each screen with a key line owns a `FOOTER` table of `(Action, label key)` pairs (O-29): it lists only the keys that work on
  that screen, and each is labelled in that screen's words (main menu: `Enter` Open, `Esc` Quit; settings: `◄ ►` Change and `Shift+Tab / Tab: tab` as plain text, then `Enter` Change, O-96, O-103).
  `Nav::ForceQuit` (Ctrl+C) is handled by `App` on every screen before anything else: it opens
  the quit question above every window and quits at once when that question is already open;
  `Nav::Quit` (`q`) is handled once beside `Help` and `Rules` outside text fields and opens the same `quit_asked` question on every screen; beneath the size notice the notice draws that question itself, so both keys ask there too; a key release maps to nothing.
  Before the lookup `input::without_caps_lock` takes the case of a letter from Shift, so shortcuts work with Caps Lock on;
  typed text keeps its case. A Unix terminal reports only the letter, so there `r`, `w` and `x` with Caps Lock on still act
  as `R`, `W` and `X` (O-156).
  A screen that types text reports it through `captures_text` (the typing page of the seed screen, and the game search): then a typed
  character is text and not a global shortcut (`?` Help, `i` Rules), while F1 and Ctrl+C still work. Settings does
  the same while a sound row's typed field is open.
  `App` tells the board the terminal size (`BoardScreen::resize`) so cursor movement uses the drawn geometry.
- **Modals:** while a modal is open it takes all input, and the board clock stops. `overlay::handle`
  returns `None` (stay open) or `Some(effect)` (close, then apply). The seven text dialogs (pause, confirm,
  graphics check, alert, search, no moves, no win) are the `TextDialog` sub-enum and share one size, drawing, focus
  ring, Enter and Esc; the win screen is `WinDialog`. Centred dialogs draw through `dialog::draw_box`, which
  clears the frame plus one cell of margin at its sides, so nothing under a dialog touches its left or right border
  (P8-66). Every match on `Modal` and `TextDialog` is exhaustive,
  so a new dialog cannot inherit a default. Ctrl+C is the one key `App` takes
  before the modal layer: it opens the quit question as a layer of its own (`App::quit_asked`, the focused
  button), built as a `Modal::Text(TextDialog::Confirm)` only for its drawing and its answers (under the
  size notice the notice draws the same question and its buttons instead), so the screen, the open window
  and the board stay exactly as they were; `Esc`, `n` or "No" clears the layer, "Yes" or a second Ctrl+C quits.
- **Focus (P3-17):** `Nav::FocusNext` (Tab) and `Nav::FocusPrevious` (Shift+Tab, `KeyCode::BackTab`) are
  rows of `KEY_TABLE` (group Navigation), so the help window lists them. Every screen and dialog owns a focus
  ring in reading order that wraps at both ends (`BannerInput` in the first-start low-vision banner also lets `Tab` and `Shift+Tab` exit back to the menu); `screens/focus.rs` holds the shared step, marker and button style.
  Rings: main menu language selector, then its items (initial focus stays on the first item); New game from seed: its game list, then the seed options (type a seed, played seeds, random replay, difficulty levels); on the typing page the field, Continue, Back; game selection list (headings and variants), then the undo toggle and the winnable-deals toggle; settings
  rows (by Up/Down within the active tab; Tab and Shift+Tab switch settings tabs, O-103); statistics list, Play this seed again, Copy seed, Back; the board's piles (Stock, Waste, Foundations,
  Cells, tableau columns, then pyramid rows; `cursor::cycle`); the buttons of confirm, win, no moves, alert and pause
  (Tab toggles the two-button dialogs). The help window walks its parts with Tab and Shift+Tab (see How to play). Enter and Space
  press the focused element; Up/Down (lists) and Left/Right (value or button row) keep their meaning. Typed
  digits reach the seed field only while it has the focus. The focused element carries the marker `►` (`>` in
  ASCII) directly before its label and, for buttons, bold reverse video (`Theme::focused_button`, O-75); `MenuList` draws the marker next to the label.
- **Docked help window (P3-28):** only the help window (`Modal::Help`, `HowToPlay`, `CommandLine`, with its
  tabs) docks; the Guide window and the confirm, pause, win and alert dialogs stay centred. `d` cycles the
  placement centre → right → left, also by a click on the placement button on the top border (`Dock: <side>`);
  the choice is `Settings::help_dock` (serde default Centre), saved at once. A docked window is a column at full
  height, `overlay::dock::split_for`: its width is the room beyond the board's minimum width (`BOARD_MIN_WIDTH`),
  between the active `DockScale`'s `min_width` and `max_width` (30 and 60 columns at the default `M` step; the
  minimum is at least 30 columns at every step, so the footer fits whole), and
  the rest of the screen (the board) draws beside it. Below the width that step needs for docking (the board's
  minimum width plus its dock `min_width`; 130 columns at
  `M`) it stays centred and a note names the remembered side and that width, taken from the scale
  table, never from the translated text. Its footer row keeps one free cell at each border, a scroll-position
  row above the footer shows the visible range while the text scrolls, and below the docking width the
  placement button in the centred title marks its key unavailable with parentheses instead of brackets. Its title shortens with the ellipsis of the glyph set
  (`widgets/text.rs::clip_end`) before it reaches the placement button, keeping one border cell
  between the title and the button, which stays whole. Its text is word-wrapped and scrolls by wrapped lines (`dock/dock_view.rs`); the
  scroll is kept as an anchor instead of a line number (`widgets/overlay/scroll_anchor.rs`): the number of non-blank
  characters (lead and text) in the rows above the first visible row, taken when the player scrolls (key, wheel or scroll
  bar) and applied on a resize and on a change between docked and centred, for Rules, Command line and the docked Keys tab,
  whose texts have the same non-blank characters in the same order in both forms. It is not recomputed on a resize, so a
  dragged border does not make the text creep, and offset 0 stays 0. The centred Keys tab scrolls its two columns together,
  which have no single order to count, so it keeps its offset, clamped; its lines do not rewrap. The centred Rules and
  Command line tabs take the same anchor, and a Guide window is left alone because its text width cannot change on a resize
  at a fixed interface size (every guide box fits the 100-column minimum terminal), so `GuideWindow::refresh` only clamps;
  Keys is one column of topics whose shortcut rows have two columns (O-77): a 12-column key column and the
  description beside it, wrapping under itself; a key longer than 10 characters, or a description word wider than its
  column, puts the key on its own line and the description indented below. Keys: while it is open the board keeps the keys (its clock runs) until F6 gives the
  window the focus (F6 again returns it); the window then takes Tab, Left/Right, Up/Down, PgUp/PgDn, Home/End,
  Esc and Enter (close); `?` closes it from the board. While it has the focus the board beside it
  draws no card focus and no focused entry of the possible moves panel; its cursor and a picked
  run stay marked and show their focus again with F6 (P8-66). The wheel and clicks over the window go to it; the arrows
  of its tab and game rows and its Close button are clickable. Focus shows without colour: the title carries
  a marker and reversed text.
- **Language selector (P3-37):** the top-left corner of the main menu (`widgets/language_picker/`, state `LanguagePicker`,
  drawn by `MainMenu::draw_items` last, over the logo area). It is a ring element before the items (Tab from the last item and
  Shift+Tab from the first reach it; Tab and Shift+Tab leave it) and carries the marker and the focus style like any other.
  Layout in Unicode with colors: `◄ [flag] ► ▼` over two rows (the flag is 4 × 2 cells of `▀` with foreground and background
  from the 4 × 4 pixel grid of `i18n::flags::flag(locale)`, the language code under the right arrow). In ASCII glyph mode or at
  16 colors the code replaces the flag: `< EN > v`. Keys while it has the focus: Left/Right choose the previous/next
  `Locale::offered()` entry (complete locales only, T-36), Down, Enter and Space open the list; in the open list Up/Down move, Enter chooses, Esc closes, and every
  other key is swallowed. Mouse: a click on an arrow chooses or opens, a click on the flag or code gives it the focus, in the
  open list a row chooses (hover and wheel move the highlight) and a click outside closes it without reaching what lies below.
  The list shows a window of the entries that fit and scrolls so the highlighted entry stays visible, so sixteen
  offered locales fit a 100 × 30 screen.
  The picker never changes the settings: a choice becomes `Effect::Apply(Settings { locale, .. })`, the same effect as the Language
  row of the settings screen, so the language applies and is saved at once. The tooltip is a framed box under the corner with the
  language's own name (`Locale::own_name()`, from `meta.toml`, independent of the current language); it shows
  while the pointer (`ViewCtx::pointer`) is over the corner or the selector has the focus. A flag is data in `i18n/flags.rs`
  (`Flag { code, pixels }`); a new locale adds its flag there and names it in the locale list. Flag colors are
  content, not theme tokens (T-34).
- **New game from seed (P5-06, T-49):** `main_menu.rs` asks for the game first: the item opens the game list in
  `Purpose::BeforeSeed` (`GameSelect::before_seed`; its title is `menu.seed.choose_game`, and its Enter label is
  `Seed options`). Enter on a game opens the seed screen of that variant (`main_menu/seed_screen.rs`, `SeedScreen`),
  and no effect leaves the list. The game list of this flow does not offer the winnable-deals toggle (its `w` key does
  nothing there): the seed chosen next is always dealt as typed. The seed screen's options, in order:
  **Type a seed** (the typing page, `seed.rs`: the same validation, Continue and Back; Continue returns
  `Effect::Start` with `Some(seed)`, as a typed seed always did); **Played seeds** (`seed_played.rs`: the games of that
  variant in the history, newest first, one row per game named `1970-01-01 00:01 · Won · seed 10` in the statistics'
  zone; with no game, or an unreadable history, the options show `menu.seed.played_none` or
  `menu.seed.history_unreadable` and start nothing); **Random replay** (one of those played seeds, picked by
  `SplitMix64` from a fresh seed, starts at once; with no game the same message, nothing starts); and **Difficulty
  levels** (`seed_levels.rs`: the five levels of `oxysol_core::curated::seeds`, three seeds each, easiest first, one row
  per seed named `Very easy: 1234`; while the table has no entry for the variant the page says `menu.seed.levels_none`
  and starts nothing). Enter on a played seed or a level seed starts it. Esc or Back steps one page back: typing,
  played seeds and levels to the options, the options to the game list, the game list to the menu items. The seeds
  are read through a `Lookup` function, so tests give the screen seeds of their own. The app hands the menu the history
  (`MainMenu::set_history`, from `App::refresh_menu_history`) each time the main menu is shown, with the fresh seed
  drawn from `Deps::seeds` only while the history has a game to replay.
- **How to play (P3-10, O-14, O-15):** `Modal::Help(HelpWindow)` holds the three tabs (`HelpKeys` the keys table,
  `HowToPlay { rules, scroll }` the rules pages and `CommandLine { scroll }` the options of `oxysol --help`) and forms the help
  window (`widgets/overlay/`): its centred box is as wide as the widest text any offered locale needs at
  the active scale step, the same outer width in every language (P8-66). Three top tabs ("Keys", "Rules" and "Command line") switch between them by
  Tab / Shift+Tab (all tabs, wrapping), Left-Right (Keys and Command line), `?` and `i` and mouse clicks.
  The Command line tab (`overlay/command_line.rs`) shows the `cli.help` text, the same key `--help` prints, so
  the two cannot differ; it scrolls by Up/Down/PgUp/PgDn/Home/End and the wheel inside the box of the Keys tab. The rules tab (`widgets/overlay/how_to_play/`)
  provides tabs for Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks, Canfield and La Belle Lucie, sections Goal, Layout, Moves, Controls and Tips from
  `locales/*/rules.toml`, scrolling its text inside the dialog box. The Controls keys are read from `KEY_TABLE`;
  texts name keys through placeholders such as `{hint}`. The Keys tab and the generated site controls page
  read one shared topic list from `help.rs`; the site generator reads it through a `dev`-only `SiteKeyRow`
  function re-exported by the overlay module, so the release build has no site API. The How to play window and
  the generated rules pages share one unwrapped block list from `how_to_play/content.rs`; a `dev`-only
  `site_rules` accessor returns the default page, the non-default option values with the rule lines they
  change, and the menu hints for each family, re-exported by the overlay module. It opens through `Effect::HowToPlay` (main-menu item
  "How to play", and `Nav::Rules`, key `i`, handled by `App` on every screen like `Nav::Help`); `App`
  picks the game of the board's session, else Klondike. Keys: Tab cycles the tabs, Left/Right switches
  games in Rules, Up/Down/PgUp/PgDn/Home/End and the wheel scroll, Esc/Enter/Close close; arrows, tabs and
  Close are clickable.
  *Selector keys (O-74) and styles (O-75):* the Rules tab has no focus rows: Tab and Shift+Tab switch the main Help
  tab as on Keys and Command line, Left and Right switch the game, Up, Down, PageUp, PageDown, Home and End scroll
  the text, exactly as the shared footer says. The active main tab and the selected game are shown as `[Name]` in
  the active-tab style (`Theme::active_tab`: accent on surface, bold and underlined); a focused button is framed by
  `▶ ◄` (`>` `<` in ASCII) in the focused-button style (`Theme::focused_button`: bold reverse video), so the two
  never look alike, with or without colour.
  *Close and scroll bar (O-23):* the Close button of every tab and of the guide window reads `Close [Esc]`
  (`help.rules.close` with the key). Every scrolling window (Rules, Command line, guide window) draws a vertical
  scroll bar (`widgets/scrollbar.rs`) in the last column inside the frame, from `Glyphs::scroll_track` and
  `scroll_thumb` (`░ █`, ASCII `: #`), only while the text is longer than the view; the thumb's length is the visible
  share and its place the position. A click on the track above or below the thumb pages up or down, dragging the thumb
  scrolls (the grab row lives in the window state until the release), the wheel and the position text stay.
- **Board guidance (P3-11):** the board tells the player what is going on and what is possible.
  *Aura:* `widgets/aura.rs` draws a one-cell halo around the focused card or run (`Token::AuraFocus`,
  `Glyphs::aura_focus`), the picked-up run (`Token::AuraCarry`, `aura_carry`) and, weaker, every drop
  target (`Token::Target`, `aura_target`). It paints only free table cells, never a card, so hit tests are
  unaffected; the layout keeps those cells free (see Geometry), and a thick halo is drawn thin where it could not; the three halos use three different symbols, so they
  read without color. The two aura tokens are in `TEXT_PAIRS` against `Table`. `Settings::aura` (P3-21;
  `AuraMode::Full` by default, `Focus only` = `focus_only`; an older value without the field loads as `Full`)
  decides the halos: `FocusOnly` draws the focus halo only and drops the carry and target halos, while the
  `●` and `+` card marks stay. *Controls strip (P3-15; it replaces the P3-11 action line, the announcer row and the footer on the board):*
  two rows under the board, as wide as the board only (`screens/board/controls.rs`). `Now:` says what is
  focused, carried or hinted in the colon form `{pile}: {what}` (`Tableau 3: ace of clubs`, `Carrying: ace of
  clubs (from Tableau 3), 4 targets`, `Hint: ace of clubs to Foundation 1`, `Game won`, `No legal moves`; a pile
  name is never the object of a verb, so Polish needs no declension; the texts are built in
  `screens/board/now.rs`) and carries the last event right-aligned on the same row in the Success or Error token
  (`board.status.*` and `board.error.*`, at most 42 columns including the 2-cell status sign; cleared by the next action). `Do:` lists the
  actions of this exact state with their keys from `KEY_TABLE`; parts are dropped, least useful first, when the row
  is wider than the board, but a fixed tail always stays: `?: keys` and `Esc: menu` (while cards are carried Esc
  puts them back, so the tail is `?: keys` only). `screens/board/guidance.rs` builds both rows from the
  controller state and `Session` (`legal_moves`, `hint`, `can_undo`/`can_redo`); no rule is decided in the TUI,
  and the session answers the first two once per position and keeps them (T-85), so drawing the board
  again asks the game nothing, and the `h` entry appears exactly when `Session::rule_hint` has an answer; `h` itself asks `Session::hint_answer`,
  which may use the solver (T-102), so with full knowledge `h` can answer where the entry is not shown. `HintAnswer::Move(mv)` marks the move as before; `NoMove` keeps the old answer (the no-moves dialog when its switch is off and no legal move is left, else `board.status.no_hint`); `NoWinPossible` marks no card, plays the illegal cue, and always shows the `board.no_win.title` / `board.no_win.body` dialog with undo (when allowed and possible), restart, new game and menu (the no-moves dialog switch gates only a dialog opened by itself after a move, never this hint answer); the guide keeps that no-win state and its undo, restart and new game actions until the position changes, and a redraw never asks for a hint answer.
  `BoardCommand::Export` (key `x`, help group Game, P8-40) writes the export of the running game through
  `Deps::exporter` (`oxysol_tui::Exporter`, which hands back the file name only; `oxysol` implements it as
  `snapshot::FileExporter`) with `Settings::export_view` and `Settings::export_format` (the two rows of the
  Gameplay tab, player and JSON by default) and puts that name in the event slot as `board.status.exported`; a failed export
  says `board.status.export_failed` and the log keeps the cause, and the game goes on. Its mouse button is
  its row of the Possible moves list, in the side panel and in the window of a narrow screen. The event slot
  holds one note (`screens/board/status.rs`, `StatusNote`), so the last writer wins: a refusal, an answer of
  the solver or a hint replaces the export's note and the other way round, and the event row keeps the end
  of a long name (`clip_start` in `widgets/text.rs`, one cell of `…` in Unicode and `...` in ASCII), so the
  date, the time and the extension stay readable.
  `BoardCommand::WasteQuickMove` (key `e`, help group Board) obeys `Settings::waste_key` (`WasteKey { Off, SemiAutomatic, Automatic }`
  in `settings/waste_key.rs`, default `Automatic`; `Settings::effective_waste_key()` is `Off` while `quick_move` is
  false, and the board keeps that effective value). With `quick_move` off, `e` refuses with `board.status.quick_off`;
  with `WasteKey::Off`, `e` refuses with `board.status.waste_quick_off` and every `e` hint disappears. In
  `WasteKey::SemiAutomatic`, `e`
  plays the top waste card onto the focused pile without moving the cursor (in Pyramid, pairing with the focused
  tableau card or stock; `Do:` shows `board.action.waste_to_here` only while that move is legal, refusing while
  carrying, with no waste card, or with `board.status.waste_target_rejects`). In `WasteKey::Automatic`, `e`
  quick-moves the exposed waste card from anywhere with the same destination order as `a` (`choices::quick`), showing
  in `Do:` only while the waste card can move. `WasteKey::display()` is the single source for `Do:`, the guide,
  possible moves, Help (`?`), and How to play in games where cards leave the waste (Klondike, Pyramid, Australian
  Patience); it names the plain quick move for `Off`, the row the board leaves in its place, and `WasteKey::plays()`
  says whether `e` has a row at all.
  The `Do:` row carries `p: pause` and `v: moves` (`priority::PAUSE = 2`, `priority::MOVES = 3`, outlasting every other hint except the primary action and the way out to the menu); `Now:` holds no buttons (`controls::Buttons` tracks only `do_row` and the active solver-work `event` rect).
  The strip is drawn on `Surface`, so `Text`, `Success` and `Error` use pairs that `TEXT_PAIRS` tests. The `Now:`
  text is what a screen reader reads; `announce.rs` keeps only the names (`pile_name`, `card_name`, `look_text`,
  `targets_text`), the separate announcer line and its `focus`/`announce` functions are gone. The texts `Cards
  picked up…` and the stock counter are not in `Now:`.
  *Guide panel (P3-11, framed by P3-15):* `widgets/guide/` (`mod.rs` frame and layout, `keys.rs` goal, keys and
  mouse sections, `legend.rs`). A framed panel (WGL4 light box `┌─┐│└─┘`, ASCII `+-+|`) with its title in the
  top border (`Guide (g: hide)`; a click on the top border toggles it), full height at the right of the board:
  30 columns at Standard, 40 at Wide. From the top: a `Game` compartment (heading plus the game facts, closed by a
  rule `├──┤`; the heading row carries the `[n: new game]` button, right aligned, drawn and hit-tested from one
  rectangle, `guide::new_game::button`, and hidden when it does not fit beside the heading, O-113), then `Goal`, `Keys` (usable ones carry the available mark `•`, `o` in ASCII, and bold type; the
  focus symbol `►` never marks a key), `Mouse` and `Legend` (`►` focus, `•` available, `●` picked, `+` target,
  `?→` hint, in the symbols of the glyph set). Blank rows between the sections
  appear only when every section still fits. It never repeats a fact of the controls strip. `Settings::guide_panel`
  (default `true`; an older saved value without the field loads as `true`) switches it; `BoardCommand::Guide`, key `g`,
  and the title click toggle it through `Effect::Apply`.
  *Size classes:* `layout::Class::of_for(area, &scale.chrome)` is decided at every draw from the width alone
  (P3-18 dropped the height limit) using the active `InterfaceSize`'s thresholds (at `M`: Compact below 130
  columns, Standard from 130 columns, Wide from 180 columns; `S`: 126/174 with 26/34 panels, `L`: 134/186 with
  34/46 panels, `XL`: 138/192 with 38/52 panels). The panel exists in
  Standard and Wide only, and only when the setting is on, whatever the height (a short wide screen, 130 × 30,
  has it; the terminal is never smaller than 100 × 30, so the board keeps its 100 columns and at least 28 rows
  beside it). Chrome rows: Compact has the header row plus the two strip rows; Standard and Wide have the two
  strip rows only, the facts moving into the `Game` compartment. When the panel is off (setting) the header row
  comes back, so the game information has exactly one place at all times. When the panel is shorter than its
  sections, `widgets/guide` drops the last `Keys` row (`n: new game`, O-113) first, then the `Mouse` section, then the
  `Legend`, then the `Goal` (`fitted`), so a heading never stands without its lines and the keys are never cut.
  *Guide window (P3-18):* below the active `standard_min_width` the setting stays on and its effect stays visible. `g`
  (`BoardScreen::panel_unavailable`, the class of the last drawn size) opens `Modal::Guide(GuideWindow)`
  (`widgets/overlay/guide_window.rs`, a `dialog::boxed_for` sized from `GuideWindowScale` in `layout::SCALES`; 62
  columns and 17 text rows at `M`, falling back when narrower) with the same content as
  the panel, laid out by `guide::window_lines` (`Game`, `Goal`, `Keys` with the usable ones marked, `Mouse`,
  `Legend`, a blank row between them). It scrolls with Up, Down, PgUp, PgDn, Home, End and the wheel, shows its
  position in the footer, and closes with `g`, Esc, Enter or Close; the clock stops while it is open and no key
  reaches the board. The `Do:` row of a Compact screen carries `g: guide` in its fixed tail (before `?: keys`),
  and the settings row reads `Guide panel: On (needs <needed> columns, now <now>)` (`settings.value.needs_columns`;
  `Aid::value_for_size` uses `standard_min_width` of the active `InterfaceSize`). From `standard_min_width` `g`
  hides and shows the side panel as before. On a resize (`App::after_resize`, P8-66) a `Guide` or
  `Moves` window closes through `close_modal` when its panel is drawn at the new size (the setting
  is on and `BoardScreen::chrome_at` at the new size gives the panel); otherwise it stays, and
  the Guide window refits its line count, visible rows and scroll to the new size. Shrinking opens no window.
- **Possible moves panel (P3-26):** `widgets/moves.rs` (the framed list, `MoveEntry`, `PanelMap`),
  `screens/board/moves_panel.rs` (entries, focus, clicks) and `widgets/overlay/moves_window.rs`. Every board
  action (stock draw, deal or recycle, pick up or drop, quick move or send to foundation, put back, hint, undo,
  redo, finish, restart, new game) is one button; `BoardScreen::move_entries` takes "active" from
  `Guidance::usable`, the same source as the `Do:` row, so the panel never decides a rule. An action for a stock
  or a waste the game does not have is left out. Any other inactive entry stays
  listed, dimmed and marked `×` (ASCII `x`; active `•`, ASCII `o`: `Glyphs::entry_on/entry_off`), and carries a
  short reason (`board.moves.reason.*`) that is drawn under it when every reason fits in the panel.
  The reason names the refusal the engine gives for the move the entry would play (`moves_reasons.rs`,
  `Reason::of_error`): the pick at the cursor and the turn of the stock are probed on a copy of the session
  (`Session::record` and `restore`), so a card that exists but has no target says `No target for this card`
  instead of reporting an empty pile, a FreeCell run with no room says `Not enough free space`, and a stock
  with every pass made says `No passes left` where Pyramid itself reports an empty stock. The pick row uses
  Pyramid's own words of its guide (`board.moves.label.pick` and `board.moves.label.remove`), and the stock is
  one row: with the cursor on the stock the pick row is left out. Key `v`
  (`BoardCommand::Moves`, help group Moves) and a click on the title toggle `Settings::moves_panel` (default `true`; an
  older value without the field loads as `true`) through `Effect::Apply`. *Layout:* `layout::chrome_panels_for(area,
  guide, moves, frame, interface_size)` (`chrome_panels` / `chrome_with` use `M`) puts the panels in the one side
  column of the size class: alone either takes the full height (without the guide the header row is back); together
  the guide is above and the moves panel below it with `ChromeScale::moves_rows` rows (`15` at `M`, `moves_rows_tall`
  from column height `moves_reasons_from`, where the reasons fit), at most half the column. `Chrome::moves` is the
  new rectangle; the board width never changes. On Compact screens `v` opens `Modal::Moves(MovesWindow)` with the
  same entries (`MovesWindowScale::box_width` from `layout::SCALES`); Up, Down and Tab choose one, Enter or a
  click runs an active one through `Effect::Board(BoardInput)` (keeping the window open and refreshing its
  entries unless the move opens another modal or leaves the board), an inactive one does nothing. *Focus:* while the panel is drawn it is the last stop of
  the board's Tab ring (piles, then the entries, then round); Up and Down choose an entry, Enter and Space run it
  (an inactive one only says `board.status.not_possible`), Esc, Left and Right return to the piles.
- **Settings values and arrows (P3-24 part 2):** the focused row frames its value as `◄ value ►` (`<` `>` in ASCII, the
  `focus_right` and `focus_left` glyphs); every other row keeps the same two columns blank, so the values line up.
  `settings/arrows.rs` records the arrows' cells when the screen draws: a click on `◄` steps the value back, a click on
  `►` forward, a click elsewhere on the row forward as before (`settings/values.rs::line`).
- **Aids and quick options (P3-27, T-56, O-150, O-117):** the board aids are `Settings::aura`, `target_marks` (default `true`; an older
  value without the field loads as `true`), `guide_panel`, `moves_panel`, `auto_finish`, `quick_move` (O-114, default `true`, an older value loads as
  `true`; when off, `a`, `e` and a double-click are refused with `board.status.quick_off`, the `Do:` row and the guide leave
  out quick move and waste quick move, and the moves window shows quick move unavailable with `board.moves.reason.quick_off`), `waste_key` (`WasteKey`, default `Automatic`, an older value loads as `Automatic`, `e` mode while `quick_move` is on) and `no_moves_dialog` (P8-33, default `true`, an older value loads as `true`; when off, `settle` opens nothing by itself, the stuck guidance says the game can no longer be won and offers undo, restart, new game and a hint, and a hint with no legal moves opens the dialog; the switch gates only the by-itself opening, never a hint answer); `settings/aids.rs` holds them as
  `Aids` (a `Copy` value; `Settings::aids()` and `with_aids()`) and `Aid` (one row: label, description and value keys,
  `toggled`, `stepped`, `value_for`), shared by the Settings screen and the quick options dialog. Settings places the look aids (aura, target marks) on `Cards` and the others (guide panel, possible moves panel, auto-finish, quick move, waste key (`e`), no moves dialog, hint knowledge with its stock memory) on `Gameplay` (`O-103`, replacing the old Board and Hints groups). `Gameplay` also holds the `winnable_only` row (`Field::WinnableOnly`, P8-56), after no moves dialog and before the game options: the same `Settings::winnable_only` the game selection switches read below, changed through `Effect::Apply` so a flip in either screen shows in the other at once. Directly after it sit the two export rows (`Field::ExportView`, `Field::ExportFormat`, P8-40), before the game options: `Settings::export_view` (`ExportView { Player, Full }`, player by default) and `Settings::export_format` (`ExportFormat { Json, Toml }`, JSON by default), stored like every other setting and passed to the exporter by the board command `x`. There is one rule everywhere: every change in Settings, in quick options, and via `g` or `v` on the board (`Effect::Apply`) applies at once and saves to `Settings` for all games. The board and the modal layer draw directly with `App::settings` (`ViewCtx::settings`), so changes in Settings reach a paused and resumed game too. `target_marks: false` leaves `Marks::targets`
  empty (no `+` and no target halo); the focus and the carried run stay marked. *Quick options:* key `o`
  (`BoardCommand::Options`, help group Moves, `board.action.options`) and the footer button `o: options` in the fixed tail
  of the `Do:` row open `Modal::Quick(QuickOptions)` (`widgets/overlay/quick_options.rs`). The dialog holds `sound` (`audio.enabled`, `audio.master`), `music` (`audio.music`), the ten `aids` (`widgets/overlay/quick_aids.rs`), `audio_available`, and two shared `SoundRow` widgets (`widgets/sound_row.rs`). Its rows in order are Sound, Music, Aura, Target marks, Guide panel, Possible moves panel, Auto-finish, Quick move, Waste key (`e`), No moves dialog, Hint knowledge, Stock memory, followed by one always-reserved row with the answers of the winnable check (the deal and the position side by side with their signs, the `SolverWorkWidget` sign and `checking...` while the solver works, `board.status.winnable_off` when no solver covers the game, empty before the first question) and by the four buttons New game, Restart, Winnable? and Close in that order (`widgets/overlay/quick_buttons.rs`; Tab, Shift+Tab, Up, Down wrap through the rows and the buttons; Left/Right change a row and move between the buttons, stopping at the ends; Enter and Space press; a click focuses and presses; Esc, `o` and Close close). The keys `n`, `R` and `w` also work while the dialog is open: a button press and its key both give `Effect::Board(BoardInput::Command(...))`, so each does exactly what its board key does, with the same confirmation; New game and Restart close the dialog and the board opens its confirmation, Winnable? keeps it open (`App::finish_modal`), and closing the dialog does not cancel the check, a move does. The box is as wide as the larger of `quick_options.box_width` and what the button row needs in the current language, and never wider than the screen, which `size.fit` uses too. Focus starts on Sound when audio is available (so `o`, Enter mutes and `o`, Enter again restores the level), or on the first usable row (Aura) when there is no sound device. Without a sound device (`!audio_available`), Sound and Music are dimmed when unfocused, stay reachable so their description shows the `settings.audio.*` reason (reusing `settings::unavailable_reason_key`), and editing keys or drags on them change nothing while clicks only focus them. Dependency blocking follows Settings (`settings::dependencies::blocking_switch_parts` and `blocking_aid`): when audio is available and Sound is off, Music is blocked; when Quick move is off, Waste key (`e`) is blocked (dimmed, its value in parentheses, skipped by Up/Down/Tab/Shift+Tab, and clicking it moves focus to its blocking switch without changing settings). After each key or click `App::sync_quick` compares the dialog's `aids`, `sound` and `music` against `App::settings` and applies and saves the updated `Settings` only when a value changed (avoiding redundant writes on a mouse drag within one step). The two sound rows (`Sound`, `Music`) use the shared `widgets/sound_row.rs` widget without the typed field:
  `Enter`, `Space` or clicking the label or On/Off word switches while keeping the remembered level; `Left` and `Right`
  step the level by 5% when on and switch on at the remembered level when off; `Home` and `End` set 0% and 100% and
  switch on; clicking or dragging the track sets the level and switches on (also for 0). While a row is off it shows
  the word Off, a light track (`░`, in ASCII `:`), and its remembered percentage; the level is saved while off, so switching it on
  again, also after a restart, plays at the level the player had. The note says changes apply at once and are saved for all games, and the Sound description notes that Off also silences Music. `g` and `v` on the board (and the panel title clicks) return `Effect::Apply` and save with the settings at once without resetting selection, focus, hint or timer.
- **Settings tabs and preview (P3-29, O-103, O-143, O-146, O-147):** Settings has five tabs (`settings/tabs.rs`, `Tab`, order in `Tab::ALL`): `Popular` (the default, leftmost), `Cards`, `Screen`, `Sound`, `Gameplay`, replacing the four-tab layout. `◄ [Popular] │ Cards │ Screen │ Sound │ Gameplay ►` uses `Theme::active_tab` (`[Name]`, bold underlined accent on surface, O-75). `index`, `next` and `previous` derive from `Tab::ALL` and wrap at both ends. `Tab` / `Shift+Tab` (and `SettingsCommand::PrevTab` / `SettingsCommand::NextTab`, `[` / `]`, plus clicks on tabs or arrows) switch tabs; `Up` / `Down` and wheel move between reachable rows of the active tab; `Left` / `Right` and `Enter` / `Space` change values (never tabs). On sound rows, `widgets/sound_row.rs` handles `Enter`/`Space`/label/word (toggle), `Left`/`Right` (5% step or on at remembered level), `Home`/`End` (0%/100% and on), track click/drag (set level and on), and a digit or percentage click (opens the typed 0–100 field in place of the percentage; applying switches on, also for 0); unchanged inputs emit no write. The footer for a sound row names the arrows, the tab keys, Enter as On/Off, Back and Help; `Clear history` omits the arrows, and an unavailable row omits both arrows and Enter. `settings/dependencies.rs` defines the single switch-dependency rule (`dependent_switch` / `blocking_switch`): Sound off blocks every other row of the Sound tab except win celebration (and Music on Popular and in Quick options); Music off blocks `MusicPlace`, `FadesOnWin` and the four genres; Aura style `MarksOnly` blocks `AuraColour`, `AuraSize` and `Aura`; Quick move off blocks `WasteKey`; hint knowledge `Full` or `Rules` blocks `StockMemory` (P6-10). Unavailable rows (`is_unavailable`) stay reachable so their description says why and are never blocked. A blocked row is drawn dimmed with its value in parentheses (` ({value})`, using the arrow columns so values stay aligned), is skipped by `Up`/`Down`/wheel (wrapping between reachable rows), cannot be reached by editing keys, and clicking it moves focus to its blocking switch without changing settings. Switching a row off keeps focus on that switch; when a tab's remembered focus becomes blocked elsewhere (such as from Quick options), focus moves to the nearest reachable row above it; after a scroll-bar drag `nearest_visible` lands on a reachable row (or nearest above if the visible window is all blocked), and scrolling to the last reachable row reveals any blocked rows below it. `Popular` holds 8 aliases (`Language`, `Theme`, `Low vision`, `Card size`, `Face style`, `Sound`, `Music`, `Auto-finish`) over the same `Settings` fields as their canonical rows, so changes sync both ways. Every other setting belongs to exactly one canonical tab (`settings/tab_fields.rs`, the order `FIELDS` follows): `Cards` (13) — face style, face color, four-color deck, back style, back color, card size, table color, table texture, aura style, then indented by two columns aura color, aura size and aura scope, then target marks; `Screen` (14) — language, low vision, theme, color vision, interface size, reduced motion, symbols, color depth, full screen, window size, oXySol font, font, font size, process priority; `Sound` (13) — sound, timbre, music, then indented where it plays, the four genres and fades on a win, game effects, win effects, menu effects, win celebration; `Gameplay` (13 rows and one per game rule option) — guide panel, possible moves panel, auto-finish, quick move, waste key (`e`), no moves dialog, hint knowledge, then indented stock memory, best move, winnable deals only, export view, export format, one row per game rule option (`all_option_defs()`, in the order the games list them), clear history. The two-column indent of a nested row is part of its label (`Field::indent`): the dot leaders and the value column stay aligned with the other rows, and the arrow hit boxes follow the drawn text. `Reduced motion` sits on the `Screen` tab (`Field::ReducedMotion`; `Win animation` was removed in P7-44 and old saves with it still load). `Popular`, `Cards` and `Screen` keep the card preview; `Sound` and `Gameplay` draw no pane, no hidden-pane note and center their list. The aura look is `Settings::aura_colour` `AuraColour { Theme, Text, Selection, Hint }`, `aura_style` `AuraStyle { Halo, Frame, MarksOnly }` and `aura_size` `AuraSize { Thin, Thick }` in `settings/interface.rs` (older values without the fields load as Theme, Halo, Thin). The aura
  colour is one theme token for all three halos (still told apart by symbol); `Frame` draws a line frame (`┌─┐` for the focus, `╔═╗`
  for the carried run, plain ASCII `+-|` and `#=H` in ASCII mode; a target keeps its dot), `Thick` is two rings of free cells instead of
  one. *Preview pane (O-102):* `settings/preview.rs` draws a face-down card and three face-up cards (the focused, the carried and a drop
  target) with the card widget and `aura::draw` on the table of the theme, so every look setting shows at once. `settings/plan.rs`
  places it from the window and the list only: beside the list when the window is wide enough, under it when the list keeps 12 rows,
  else not drawn (a note says so). The cards are the largest size the card-size setting allows that the pane holds.
  *Console font face and size:* two more Screen rows follow oXySol font: `Settings::console_face` (`ConsoleFace { Default,
  Consolas, LucidaConsole, CascadiaMono }`, `settings/console_face.rs`; `Default` leaves the face the console had) and
  `console_font_size` (pixels from `CONSOLE_FONT_SIZES`, `0` leaves the size; older values load as the default). Only the classic Windows
  console lets the game change them: `ConsoleFont` gets `use_face(Option<&str>) -> CardFontState` and `use_size(Option<u16>) -> bool`
  (default: unavailable). In Windows Terminal, Linux and macOS terminals both rows show the terminal's own zoom shortcut instead of a
  value (`TerminalKind::font_keys_key`: `Ctrl+= / Ctrl+-`, `Ctrl+Shift+= / Ctrl+-`, `Cmd+= / Cmd+-`) and their description says the game
  cannot change that font; a step on them does nothing. The oXySol font option and the face row share one owner: `FontZoom` in
  `src/console/font.rs` keeps the font the console had before the game first changed its face (`saved`) and `start`, the font at launch.
  The card font owns the face while it is in use (`use_face` then changes nothing and the row says "oXySol font"); turning it off puts
  the player's face back through `App::sync_console_look` (card font, then face, then size). Putting a face back keeps the size chosen
  meanwhile; at exit `FontZoom` sets `start` back whenever the game changed the face, the size or the card font. A face is checked by
  reading it back, as for the card font: `Off` / `Active` / `NotRegistered` (shown "not installed") / `Refused`. The Settings
  description of the focused row wraps over two lines.
  *Preview and confirmation:* a change of an Interface row returns `Effect::Preview(settings)`: `App` shows it at once
  (`show_settings`, which also drives the console font and the theme) without saving and keeps the settings as they were in
  `interface_baseline` (`app/interface.rs`). While it is set, `persist_settings` writes the baseline's interface fields
  (`Settings::with_interface_of`), so a row outside the section saves without the preview and a closed program never keeps one. A
  preview that returns to its start clears the baseline. A `--lang` run keeps its stored locale in `locale_baseline` the same way:
  `persist_settings` saves it while the player changes other settings, and a language change clears the baseline and is saved. Leaving the settings screen with a preview open (`leave_or_ask`) opens a
  `Modal::Text(TextDialog::Confirm)` built with `Modal::confirm_or(prompt, on_yes, on_no)`: Yes is `Effect::LeaveSettings { keep: true, to }`, No and Esc are
  `keep: false`, which restores the interface fields and saves. A note under the list says a preview is open. The list scrolls when
  the screen is too low for all rows of the active tab (`settings/list.rs::first_shown`); the title then shows the position of the focused row.
  *Sound tab (P7-18, O-143, O-146, P7-44):* Sound owns every audio row: sound, timbre, music (with indented where it plays, the four genres with at least one always on, and fades on a win), game effects, win effects, menu effects and win celebration (`Random`, `Drum roll`, `Trumpets`). Each of the five sound rows combines its switch, track and remembered percentage in `widgets/sound_row.rs`. `Settings::celebrations`
  (`CelebrationFamilies`: `drum_roll` and `trumpets`, both enabled by default, neither saved loads as both) persists; `reduced_motion` (default off) is controlled from the `Screen` tab, while `win_animation` is no longer saved.
  Sound draws no preview and its list is centered. Unavailable audio keeps every row visible and shows the existing reason.
  *Samples (O-144, P8-72):* `settings/listen.rs::listen_decision` is the one answer for every row of the Sound tab: a sample to play, silence with the localization key of its reason, or no button. Eight rows have a listen button: Timbre (the card and win phrase, `SoundSample::Overall`), Music (an allowed genre, `SoundSample::Music`), the four genres (their own genre, `SoundSample::Genre`), Fades on a win (`SoundSample::FadeOnWin`: an allowed genre and the chosen celebration, the fade taken from the setting as in a real win, O-157) and Win celebration (the chosen celebration). Sound, Where it plays and the three effects rows have none; an effect is heard when its level moves. A row that is off plays its sample too, because an audition follows levels and not switches; nothing is saved. The decision is silent while no device works or the build has no sound, while Sound is off, while the master level is 0%, and while every channel the sample uses is at 0% (Overall: game and win; FadeOnWin: music and win; Music and the genres: music; Win celebration: win). On a silent row there is no button, the footer names no `p`, the line under the description gives the reason before the note of an open preview, and `p` plays `SoundCue::MenuUnavailable`. A row blocked by the switch above it has no button either. `app/listen.rs` keeps the row and the sample that plays; after every input `settle_sample` ends it when the same row would no longer start the same sample
  (another row — including one without a button — tab or screen, a dialog, a window that is too small, a silent decision such as a level stepped to 0%, another celebration, or the player quits). Levels, switches and the timbre reach it through `Audio::configure` without a restart. Starting and stopping a sample play no menu cue, and a step of the Music level plays no `MenuStep(Music)` while a sample really plays (`app/menu_cues.rs` records that in the place before the input); a step of any other channel keeps its cue.
  *Playing line (P8-73):* `Audio::pieces` lists every music and win piece of the library (id, English title, tags and length) in manifest order; `Audio::playing_piece` names the music or win piece the running sample plays, `None` for the Timbre sample that names none and for others while no sample plays (the FadeOnWin listen names its music piece for the whole sample). `App` resolves the piece against the list (`app/listen.rs::piece_line`): a music piece takes its genre from its tag and a win piece its family (`drums` -> Drum roll, `trumpets` -> Trumpets), with the one-based `index` among the pieces sharing that group and their `count`. While a sample plays with a piece, the free row directly under the Sound list (`note_area`, which holds the hidden-preview note only on tabs with a preview) draws `settings.audio.playing` centered: `Playing: <title> (<genre>, <index> of <count>)` (localized wording and group name; the title is the manifest title unchanged, so it stays English in every language, T-86). The line is absent for the Timbre sample, after the sample ends by itself (next tick) and on stop; it fits 100 × 30 in every locale and moves no row.
  *Listen button (P8-53, P8-72):* a row with a sample shows a three-column button at the right end of its row, drawn and hit-tested apart from the row text (`settings/view.rs::draw_list` records it, `SoundRow::record` sees the same text as without it): `[♪]` while silent and `[■]`, bold, while this row's sample plays, in the style of the row on the focused row and in `Accent` on another (ASCII `[p]` and `[#]`; both signs come from `Glyphs::listen_icon`). The four columns are always reserved on the Sound tab, so no row moves when a button appears or disappears. A click on a button focuses its row and returns `Effect::Listen` without changing the row's value; `p` does the same on the focused row. The footer of the Sound tab shows `p Listen`, or `p Stop` while the focused row's sample plays, and omits the segment on a row without a button. `App::toggle_sample` stops the playing sample when the wanted one is the same and switches to the wanted one when another row's button was clicked. `App` stays the only owner of what plays and the view reads it as `ViewCtx::playing_sample`; a sample that ends by itself is forgotten by `settle_sample` on the next tick (`crate::terminal::INTERFACE_TICK`, 200 ms, redraws after every tick), so its button returns to the play sign without any input, and reduced motion needs no case because nothing moves.
  The reusable `widgets/slider.rs`
  widget has no settings dependency: its track (`21` cells) renders active or off glyphs (`█`/`─` or `#`/`-` when on, `░` or `:` when off), arrows step by 5, Home/End choose 0/100, and clicks
  and drags snap to 5. Settings sound rows also have a typed 0–100 field in place of the percentage: Enter applies
  an exact value (and switches the row on, also for 0), Esc cancels, and invalid or non-numeric input stays visible with an error instead of being clamped.
- **Zoom (P3-16, R-24):** `Settings::card_size` is `CardSizeSetting { Auto, Small, Medium, Large, Huge }` (`settings/card_size.rs`;
  default `Auto`, an older value without the field loads as `Auto`; Small 7 × 5 … Huge 13 × 11) and the Settings row `Card size` in
  the `Cards` tab. `Auto` is the largest size that fits, a named size is the largest the player wants: a window too small for it falls
  back to the largest that fits (`CardSize::largest_fit_within`) and the game information gets the fact `Cards: <size>` (dropped first
  when the header row is narrow), `Cards: <size> (auto)` when it fell back; with `Auto` there is no such fact. `BoardCommand::ZoomIn` (`]`),
  `ZoomOut` (`[`) and `ZoomAuto` (`0`) are rows of `KEY_TABLE` in the help group Display, and Ctrl+mouse wheel up or down is the same
  as `]` or `[` where the terminal delivers it; `+` and `-` stay `RunMore` / `RunLess`. The step is the pure
  `settings::zoom_step(shown, largest, Zoom) -> Zoomed::{To(setting), AtLimit}`: `shown` is the size drawn now and `largest` the size
  of `layout::compute_for_scale` with the board of the variant for the same `chrome().body`, so the field inset of a theme with a frame (`FRAME_INSET`, only when
  `Theme::field_edge`) counts. Zooming in stops at the largest that fits and zooming out at 7 × 5, and the event slot says so
  (`board.status.zoom_largest` / `zoom_smallest`, both refusals). The board returns `Effect::CardSize(setting)`, which `App` saves
  with the settings; `0` says `board.status.zoom_auto`. The help window's
  Display topic adds the row `Ctrl +/-/0` for the terminal's own zoom (`help.display.*`); to fit a 100 × 30 terminal the topics of the
  Keys tab have no blank rows between them. The too-small notice names `Ctrl+Minus`. *Console font (T-35):* Ctrl+Plus, Ctrl+Minus and
  Ctrl+0 reach `Deps::display.font` (`ConsoleFont::step(FontStep)`) before any other handling; `oxysol` wires `console::font::FontZoom`
  only in the classic Windows console, every other terminal gets `NullConsoleFont`.
- **Board counters, no-undo mode and seed copying (P3-12):** the game information (`screens/board/header.rs`, `Facts`) reads
  `variant | seed N | Time m:ss | Moves: N | stock counter | No undo` in one header row at Compact size or as the
  lines of the `Game` compartment at Standard and Wide size (the counter is the first fact dropped when the header
  row is too narrow; the best time of the variant is not shown yet, the board has no access to the history) (`Session::moves_made()`; the win dialog shows the time and the moves too). The stock counter
  comes from `Game::stock_status` (`screens/board/counters.rs`): Klondike "Turned over: N", Pyramid
  "Pass N of M" (`recycles + 1` of `recycles + recycles_left + 1`), "Last pass (N of N)" when no recycle
  is left, "No passes left" once the last pass has emptied the stock, Spider "Deals left: N", FreeCell
  none. It is game information and is shown only there, never in `Now:` and never beside the stock. *No-undo mode:* every game is dealt with `undo_allowed` (`Effect::Start`, `Storage::start_game`,
  `SavedGame`, `BoardScreen::begin`); the engine keeps the history for replay and restore, the board
  refuses `BoardCommand::Undo` and `BoardCommand::Redo` (status `board.status.undo_off`, an illegal-move cue), leaves
  them out of the `Do:` row and the guide panel and adds a "No undo" badge to the game information.
  `Settings::undo_allowed` (default `true`, an older value without the field loads as `true`) is the last
  choice; the game selection (also the first step of "New game from seed", and of `--seed`) shows the undo switch
  `Undo (u): [On]  Off` or `Undo (u):  On  [Off]` (chosen answer bracketed; `menu.switch_label` with `menu.undo_label`),
  switched by `GameSelectCommand::ToggleUndo` (`u`), the editing keys, a click on an answer (which sets it) or a click
  on the label (which flips it), through `Effect::Apply`. A new game from the board keeps
  the mode of the running game; "Play this seed again" in the statistics replays the row's own mode.
  *Game menu (P4-09, O-123, P7-60):* the game selection lists the variants under family headings in the order of
  its catalog (`Deps::catalog`, handed in as `Catalog::STANDARD`, which holds `GameFamily::ALL`)
  (`screens/game_ui.rs::family_title_key(family)` names the heading, `family_ui(family).popular`
  marks the star), the favourites group first; a favourite appears only
  there. A folded or unfolded group is a `GameGroup` — `Favourites` or `Family(GameFamily)` — saved as `favourites` or
  the `GameFamily::key()` of the family, so the saved settings of an older version read back unchanged. A star (`Glyphs::star`, `*` in ASCII) marks the popular games (`family_ui(family).popular`, exhaustive on `GameFamily`). `Settings::favourites` (a list of
  variants, an older value without the field loads as empty) is toggled by `GameSelectCommand::ToggleFavourite` (`f`) or a click on the
  marks, through `Effect::Apply`. Headings also take the focus and carry `[-]` (open) or `[+]` (folded, with the game
  count) in both Unicode and ASCII modes; Enter, Space or a click on a heading, and Left/Right on a heading or any
  variant of it, fold and unfold the group (`Settings::folded_families`, empty by default; older settings open every
  family). `/` or a click on the field opens a search that filters by variant name while typing
  (`GameSelect::captures_text`, so letters are text and not shortcuts) and temporarily opens matching folded groups
  without changing `folded_families`; Esc closes it first and a second Esc goes back. The list scrolls to keep the
  focused row (and its heading when a variant is focused) in view; the mouse wheel scrolls by 3 rows without moving
  focus off a visible row (moving focus to the nearest visible variant if it leaves the view), PageUp/PageDown move
  focus by one page, Home/End jump to the first/last variant, and when the list is longer than its view it draws the
  shared vertical scroll bar (`widgets/scrollbar`) at its right edge (a click on the track pages, dragging the thumb
  scrolls). The footer names only the keys that act in the current focus (`Fold`/`Unfold` on a heading,
  `Play`/`Seed options` on a variant, `Change` on a toggle, `Clear` and `F1 Help` while typing in search).
  *Variant presentation table (P7-60, T-72):* `screens/variant_ui.rs` holds one exhaustive `const fn variant_ui(variant) -> VariantUi`
  over every concrete `Variant` (no `_` or `Family(_)` arm) with literal localization keys (`difficulty_key`,
  `hint_key`, `goal_key`) and `slow_to_prove`, backing game-select hints, the guide goal and `solver::slow_to_prove`.
  The name of a variant and the two names of a family are put together from the key core gives them by
  `screens/game_ui.rs` (`variant_label_key`, `family_title_key`, `rules_name_key`), as are the name and the
  condition of an achievement from its identifier (`events/achievements.rs`); a test checks every such key
  against the catalog of each offered locale. The family table `screens/game_ui.rs::family_ui` holds, for every
  `GameFamily` in one exhaustive match, whether the menu marks it as popular, its `BoardLayout` and its rules page,
  and `GameGroup` matches exhaustively on `GameFamily` too; board presentation and interaction (`marks::completion`, stock verbs, pair-removal fallback,
  guide waste/run/stock rows) read `Variant::spec()`. Adding a variant to an existing family therefore touches `screens/variant_ui.rs`
  and the `common.variant.<key>` text in every complete locale (and, when it has a solver, the curated table).
  *Restarts (P4-05):* Restart stays allowed without undo but is counted. `BoardScreen::restart` returns whether it
  counted (only when `undo_allowed` is false) and `App::restart_game` then calls `Storage::record_restart` at once, so
  a quit or a crash cannot lose it; a game with undo never counts one. The header shows `Restarts: N` (`Od nowa: N`)
  after the `No undo` badge once N is above 0 (`BoardScreen::restarts`); a resume reads N back from the history row
  (`App::stored_restarts`). When the header row is too narrow the stock counter goes first and the winnable answers next, so
  the badge and the count stay at 100 columns. The
  saved game keeps the mode: `SavedGame::undo_allowed` has a serde default of `true`, and `SqliteStorage`
  reads it from the `games` row of the saved game's id (a left join), so the database schema is unchanged.
  *Copy the seed:* `BoardCommand::CopySeed`, key `c` (help group Game; `StatsCommand::CopySeed` on the statistics screen is the same
  key and the same effect), and a click on the seed (underlined, in the header row or in the `Game` compartment), return
  `Effect::CopySeed`; `App::copy_seed` announces the result on the statistics screen and as the last event of
  the board ("Seed N copied", or "Could not copy the seed"; the seed is always visible as text). The statistics summary has one group per variant and mode with a finished game
  and leaves the history list at least 4 rows at the minimum size (`MIN_LIST_ROWS`).
- **Winnable deals (P3-20):** `solver.rs` holds the service the TUI asks: `Proof { Winnable, Unwinnable, Unknown }`,
  `Query { id, variant, seed, options: GameOptions, played: Vec<Move> }` (`played` is empty for a deal, and the moves from the deal to a position
  in play otherwise, O-115), `Answer { id, proof, moves, nodes, stopped }`, `enum Lane { Deals, Position }` and
  `trait Solver { submit, cancel(lane), poll }`. A query belongs to the lane `Query::lane` names: a position in play has its
  own, so it never waits behind a batch of deals. `submit` queues a query and never blocks, `poll` returns the answers that
  arrived, oldest first within a lane, `cancel(lane)` stops any running query of that lane within one poll (`STOP_POLL_NODES`)
  and drops the queries of that lane not yet started, leaving the other lane alone; a stopped `Answer` stores no proof and is
  never shown as a verdict. The binary wires `oxysol::solver::ThreadSolver`: one
  worker thread per lane, both written once (`Worker`), each with its own generation counter for cancelling and its own
  answers, running `oxysol_tui::solve_query`, which calls `oxysol_core::solve_stoppable_with` with
  `SolveBudget::default_for_with(variant, options)`, both lowered below the UI thread; at most two searches run at the same time,
  one per lane, and at most one heavy search (`Query::is_heavy` → `oxysol_core::is_heavy_search` / `SolverRecipe::is_heavy`, against `HEAVY_THRESHOLD_BYTES`, T-70) runs at a time, so when `Lane::Position`
  needs a heavy search while `Lane::Deals` runs one, the deals search is stopped and re-asked after the position answer, keeping
  both lanes together within 32 MiB of solver heap. A thread that has stopped answers `Unknown` for every query of its lane, so a search never waits for
  ever; when the threads cannot start `main` uses `NullSolver` (answers `Unknown` at once). `App` polls on every input, and
  the event loop's tick (`crate::terminal::INTERFACE_TICK`, 200 ms) advances a search. *While the solver works (P8-31)* the four places that wait for it (the
  winnable-deal search dialog, the `This deal` fact of the board header, the check in the statistics and the in-play
  check of O-115) show one `SolverWorkWidget` (`widgets/solver_work.rs`): a sign beside the word the place already had,
  turning with the tick (`▲ ► ▼ ◄`, ASCII `| / - \`) and still with reduced motion (`●`, ASCII `*`). After
  `STOP_HINT_AFTER` (1 s) the line adds the seconds worked and how to stop: `Esc` in the search dialog, elsewhere the stop
  key `t` of the key table or a click on the line; stopping works at any time and starts nothing in its place.
  `Settings::winnable_only` (default `false`, an older value without
  the field loads as `false`) is the option `Winnable deals only (w): [On]  Off` / `…  On  [Off]` of the game selection
  and the `Winnable deals only` row of Settings `Gameplay` — one label key (`settings.row.winnable_only`) and one pair of
  state words (`settings.value.on`/`off`) for both screens, the chosen answer bracketed so the state reads by shape
  (focus ring: list, undo switch, this switch; a click on an answer sets it, a click on the label flips it), remembered
  through `Effect::Apply`. *Search:* a new game whose
  seed is `None` (`Effect::Start`, from the selection or from the board's "new game") with the option on starts a
  search instead of dealing: `app/search.rs` (state) and `app/deals.rs` (flow) queue
  `SEED_CAP` = 40 fresh seeds from `Deps::seeds`. The progress dialog (`Modal::Text(TextDialog::Search(SearchProgress))`,
  "Seeds tried: N of 40") appears only when the search lasts longer than `SEARCH_DIALOG_DELAY` (500 ms) and,
  once it appeared, stays at least `SEARCH_DIALOG_MIN_SHOW` (1 s), also when a winnable answer arrives earlier,
  so a quick search never flashes it; both times come from the `Instant` the event loop hands to `App::handle`,
  and `App::advance_search` checks them after every input. While the search runs without its dialog it takes the
  keys and the mouse: `Esc` cancels it and every other input waits instead of reaching the screen below. The first
  `Winnable` answer deals that seed and marks it, and the Cancel button (`Effect::SearchStep(Cancel)`) drops the
  search and leaves the previous screen and game as they were. When all 40 answers are in and none is winnable the dialog offers
  "Play as unknown" (the first seed the solver could not decide; absent when every seed was proven unwinnable),
  "Keep searching" (another 40) and Cancel. In the game selection the variants that the solver rarely proves
  (`solver::slow_to_prove`, backed by `screens/variant_ui.rs`: Pyramid Classic, Yukon Russian Solitaire, Scorpion and
  Three Blind Mice) carry
  "(the search can take long)" while the option is on, and the dialog repeats it. A variant the solver has no model of
  (`oxysol_core::solver::has_model` false: Canfield and La Belle Lucie) is dealt from a fresh seed at once, without the
  dialog, and a typed seed of it would not be queued for a check (the header says nothing). *Seeds the player chose are never replaced:* a typed seed
  (`Effect::Start` with `Some(seed)`: "New game from seed", `--seed`) and a replay from the statistics are dealt as
  they are and queued as one background query; a resumed game is checked again. The answer sets
  `BoardScreen::set_deal(DealCheck)`; `DealCheck { Unchecked, Checking, Known(Proof) }` adds one fact to the game
  information (`Facts`, so the Compact header row and the `Game` compartment both show it): `This deal: ▲ checking...`
  (the sign of `SolverWorkWidget`, below),
  `This deal: √ winnable`, `This deal: ? unknown`, `This deal: × not winnable` (a sign and a word, `+`, `x`, `?` in the ASCII glyph
  set, from `Glyphs::proof_mark`); a random game dealt without the option says nothing until `w` asks (below). Every
  proof of the running deal is written to its history row with `Storage::record_proof` (a failure is logged, not
  alerted: the mark is advisory). The statistics history has a `Winnable` column (`yes`, `no`, `unknown`, and the
  legend's own `· not checked` when unchecked, O-97); its `Result` column is coloured through theme tokens (won
  `Success`, abandoned `TextMuted`, in progress `Accent`) and keeps its words. Schema v3 adds `games.proof TEXT` (NULL, `winnable`, `unwinnable`, `unknown`) by forward migration.
- **Winnable check in play (O-115, T-47, T-67):** `BoardCommand::Winnable`, key `w` (help group Moves), asks two questions at once
  and a click on its entry or button does the same. *This deal:* the proof the deal already has (`DealCheck::Known`), or the
  check of `start_check`, which `w` starts for a deal nobody asked about; its answer is written to the history row as for a
  chosen deal and nothing else is stored. *From here:* a `Query` with `played` from `Session::played` (a read of the log, no
  copy of the record) on the `Position` lane. `BoardScreen::winnable` refuses with the status `board.status.winnable_off` and
  the refusal cue when `solver_covers` is false (a variant without a model) or the game is won;
  no query is sent, and the possible moves entry is inactive with the reason `board.moves.reason.no_check`. While cards are
  carried the check works, the position being the same. The state lives in `app/winnable.rs`: `Asked { spot, stage }`, with
  `Spot` the variant, the seed, the options and the moves played, and `Stage` `Checking(id)`, `AtDeal` (nothing played, so the position
  is the deal and shows the deal's answer) or `Known(proof)`. `App::attend_solver` runs after every
  input, once the input and the auto-finish have made their moves: it drops the answer of a position the game has left (a
  move, undo, redo, auto-finish, another game) and cancels the `Position` lane, and only then reads the solver's answers, so
  an answer that is already waiting is never given to the new position. Starting, resuming and restarting a game drop the
  answer too, because the new game may be at the same `Spot`. No command that moves cards knows about the check; an answer
  with an old id belongs to no stage and is ignored. `w` again at the same position asks nothing: while it is checking
  nothing happens, with a result the status line repeats the answer. The two answers never contradict each other: a
  winnable position makes the deal winnable (shown, and stored as for any proof); a deal that is not winnable is the answer
  for the position too: it is not asked, and a check of it that runs or has ended as unknown becomes not winnable. The
  answers are the facts `This deal: ...` and `From here: ...`, in this order (`Facts`, fed by `BoardScreen::answers`; the
  header drops the stock counter first, then the `From here` fact, then the `This deal` fact); when the facts have no room
  for an answer, the status line (`event`) tells it once
  when it arrives (`board.status.winnable_*`), and says "Checking..." after the `SolverWorkWidget` sign only while a question is being checked. "Winnable"
  means that every card is known, face-down cards and stock included; that sentence stands in the guide window (`g`) and in "How to play", not
  in the facts. The check marks nothing in the statistics and counts as no hint (T-67). The `Do:` row part is the first to
  go (`priority::WINNABLE`), the possible moves panel has one entry more (`moves_rows` grew by one row at every interface
  size), the guide panel one key row more (`w`), and a guide panel too short for its sections drops, in this order, the `n` row,
  the mouse section, the legend and the goal, never a key.
- **Best move / super hint (P8-32, T-70):** `BoardCommand::BestMove`, key `b` (help group Moves), in the guide, in the
  `Do:` row, in the help and as a button of the quick options (`QuickButton::BestMove`, closing the dialog when pressed so the
  highlighted card shows on the board). It shares one path to the solver (`app/best_move.rs`, `App::ask_best_move`) with
  full-knowledge hints (`HintMode::Full` on `h` dispatches `Effect::FullHint` when the winnable check covers the variant).
  `Session::hint` still asks the solver itself (`full_solver_move`, at the hint budget) for a position with no unknown card
  under the player's knowledge, and for full knowledge where the board does not dispatch `Effect::FullHint`. It uses the same `Lane::Position` query (and `Lane::Deals` at deal start) as O-115, reuses cached
  `Answer.moves` and verdicts without starting a new search, and shows the animation and stop (`t` or click) of P8-31.
  Answers: a proven winning move (marked and counted like a hint for O-121 / "Win without help", noting that it looks at hidden
  cards), **No win is possible from here** (only after a complete search, opening the no-win dialog), or **Not found** (when
  the budget ran out, offering the normal `rule_hint` without another search). The winning line (`BestLine`) is kept while the
  player follows it forward so each next move comes at once without a new search; another move, an undo, a restart or a new
  game drops it. A variant or rule option without a solver refuses with `board.status.best_move_unavailable` while the normal
  hint keeps working. `Settings::best_move` (default `true`; an older settings file loads as `true`) sits in Gameplay and in
  Quick options (`Aid::BestMove`): when off, `b` is refused with `board.status.best_move_off` (naming the setting), the action
  is removed from the guide, the help Keys tab, the `Do:` row and the quick options buttons, and no
  search starts.
- **Assist counters (P4-06):** `AssistCounters` (`storage/counters.rs`) counts per game the moves made by hand (`manual`), by
  the quick move keys (`a`, `e`) or a double click (`quick`), by the auto-finish (`finish`, counted apart), the quick moves that found no
  target (`failed`) and the longest run of quick moves (`longest_streak`; a manual move ends the run, the finish and a failed
  attempt do not). `BoardScreen` tallies them in `play_from` (`board/assist.rs`); `App::save_board` writes them with the saved
  game through `Storage::record_assist`, a resume reads them back and starts a new run, a restart or a new game starts from
  zero. It also counts the hints shown (`hints`, only a hint that really showed a move; the board marks it dirty so the count
  reaches storage before a quit or a crash, like `failed`) and the moves taken back (`undos`, only a successful `Session::undo`;
  a redo counts nothing and a refused undo counts nothing). A restart of a game with at least one applied move counts one undo
  and keeps both counts, so the fact survives a restart, a quit and a resume; a game is without help (`without_help`) when both
  are zero, and a win then emits `AppEvent::GameWon { without_help: true }` (O-160). Neither count enters `decided()`,
  `share_percent()` or `is_assisted()`, and the Statistics screen does not show them. The share is quick moves over manual plus quick moves, the finish excluded; a game is assisted when the share is above
  `ASSISTED_ABOVE_PERCENT` (80) with at least `ASSISTED_MIN_MOVES` (10) such moves. The counters are information only and never
  block a move. The game has no separate auto-move to the foundations, so only the quick move and the finish are counted.
- **Statistics (P4-04):** `screens/stats.rs` (+ `stats/`: `summary.rs` pure statistics, `format.rs`, `time.rs`
  the dates in `Deps::zone`, `list.rs` selection and scrolling, `view.rs`). The main-menu item "Statistics" opens it; `App` reads `Storage::history`
  when the screen opens (a failure is logged and the screen says so) and hands the rows to `StatsScreen::show`.
  A summary per variant and undo mode (games played, won, win rate, best winning time, fewest moves in a win,
  current and longest streak; once a game without undo has finished, a "No restart" column beside the wins counts the wins
without a restart, `-` for the undo rows; only finished games count, an abandoned game ends a streak, wins without a move
  count are skipped for "fewest moves") sits above the history list, newest first: date and time in `Deps::zone`
  (O-97), game, seed, result, playing
  time, moves, restarts (P4-05: the count for a game without undo, `-` with undo). The heading says "local time" when `Deps::zone` is `Zone::Local` and "times in UTC" when it is `Zone::Utc`, so the label is always true. The binary (`src/main.rs`) reads the system offset with the `time` crate (feature `local-offset`, the O-97 dependency) as the first step of `start`, before any thread exists, and falls back to `Zone::Utc` with one INFO log; the TUI never depends on `time`. The status line under the buttons shows the
  assist line of the selected game (P4-06; `stats/assist.rs`): the share of automatic moves, the failed quick moves, the longest
  run of quick moves, the auto-finish moves and the tag "assisted game"; the check keys show instead for a row without counted
  moves. The summary has an "Assisted" column (finished games above the threshold) from 110 columns. Enter replays the selected row (`Effect::Start` with its variant and seed), `c` copies the seed
  (`Effect::CopySeed`); both are buttons too, as is Back; Up/Down/PgUp/PgDn/Home/End and the wheel move the
  selection; the selected row is marked with the focus glyphs. `App::copy_seed` calls `Clipboard::copy` and tells
  the screen, which announces "Seed N copied" or "Could not copy the seed — it is shown here: N" on its status
  line; the seed is always visible as text. Move count rule: a game's `moves` is `Session::moves_made()` when it
  ends — each executed move counts once, an undo takes one back, a redo puts it again, a restart resets it.
- **Storage failures:** a failing load or save is logged once in `App` and shown as an `Alert`; settings
  hold for the session, a game that could not be recorded is still played.
- **Too small:** below 100 × 30 cells (T-11) only a notice with the current and required size is drawn;
  it names `q` and carries the quit question when `q` or Ctrl+C asks, and only `q` and Ctrl+C work.
- **Localization:** `i18n::t(key)` and `tf(key, params)`; the locale is a per-thread setting
  (`set_locale`). A key is `<area>.<table path>.<name>`, the area being the file name under
  `locales/<lang>/` (`common.menu.new_game` is `[menu] new_game` in `common.toml`). Fallback is per
  key (T-38): a key the locale lacks reads the `en-US` text, then the key itself; a counted text
  (`tn`) the locale lacks in the needed form reads the `en-US` text of the same form, then the
  `_other` text (the locale's, then `en-US`'s). Parity is checked by `i18n::diff::diff`, which
  compares a locale with `en-US` (plural groups by the forms of the locale's rule) and reports
  missing keys, extra keys and `{placeholder}` mismatches. A complete locale must have none of the
  three; an incomplete locale may miss keys but has no extra key and no placeholder mismatch
  (`Diff::passes`). So a new English key goes into `locales/en-US/` and every complete locale, or a
  locale that cannot get it yet is set back to `complete = false` and shows English for it.
  `cargo xtask-art locale-diff [<lang>] [--ref <git-ref>]` prints the same report for one
  locale (or a one-line summary per locale) and exits non-zero when anything differs. The
  game-list search folds its needle and the labels with `i18n::fold_search`, which in `tr-TR`
  keeps the dotted and dotless i apart (`I` to `ı`, `İ` to `i`). Tests also
  check that every `"<area>.…"` literal in the sources exists.
- **Locales (O-41, T-36):** `i18n/locale.rs` holds the one list of locales: each line names the
  `Locale` variant, its folder (also its serde name), its plural rule and its flag constant; the
  macro builds `Locale::ALL`, `id()`, `plural_rule()`, `flag()` and the embedded sources. Each folder
  has the eleven area files and `meta.toml` (`own_name`, the language's name in itself, shown in the
  selector and the Settings Language row; `complete`). Only complete locales are offered:
  `Locale::offered()` feeds the main-menu selector and the Settings Language row; a saved setting
  (on load in `App`) or an environment language (`LC_ALL`, `LC_MESSAGES`, `LANG`, matched on the
  language part by `Locale::from_language_tag`, so any `pt` is `pt-BR`; a `zh` tag with `TW`, `HK`,
  `MO` or `Hant` matches nothing, never Simplified Chinese) naming an incomplete locale
  falls back to `en-US` through `Locale::or_source()`. Before the game starts, the help, the version, the usage errors
  and the startup messages pick their language in `src/startup_locale.rs`: the saved language (read only, through
  `storage::saved_locale_id`, never creating the database), else the system language (on Windows the user interface
  language), else `LC_ALL`, `LC_MESSAGES` and `LANG`, else `en-US`. UI tests that check fit or text iterate
  `Locale::offered()`, so a translation is checked as soon as it is marked complete. Sixteen
  locales are listed; the seven added by P9-17 (`cs-CZ`, `sv-SE`, `tr-TR`, `id-ID`, `ro-RO`,
  `zh-CN`, `ja-JP`) carry `complete = false` and are invisible until their translation cards
  turn them on.
- **Plurals:** a counted text is a key group `<key>_one`, `_few`, `_many`, `_other`, read with
  `i18n::tn(key, count, params)`, which picks the form by the locale's CLDR rule for whole numbers
  (`PluralRule`: `OneOther` for en, de, nl, it, es, sv, tr; `ZeroOneOther` for fr, pt-BR; `Polish`;
  `EastSlavic` for uk; `Czech` for cs, `few` only for 2–4; `Romanian` for ro, `few` for 0 and
  2–19 in every hundred; `OtherOnly` for id, zh, ja). A locale has exactly the forms of its rule
  (`PluralRule::forms`: one/other, one/few/many, one/few/other or other only); the parity test
  enforces it for every locale (a form of the rule may be missing
  only in an incomplete locale, which then reads the English text). A plural group is recognized by en-US having
  both `<key>_one` and `<key>_other`.
- **Adding or translating a locale:** a new language adds one line to the list in
  `i18n/locale.rs` (variant, folder, plural rule, flag), its flag in `i18n/flags.rs`, and
  `locales/<lang>/` as a copy of `en-US` with `meta.toml` saying `complete = false` (plural groups
  given the forms of its rule). It ships hidden. A translation PR then only replaces the eleven area
  files of that folder (same keys, same `{placeholders}`, the plural forms of the rule) and sets
  `complete = true` in its `meta.toml` (the one line a translation card flips to offer the
  language, P9-17); `cargo xtask check --quick` then runs the key-parity,
  placeholder, fit and layout tests for it as well. No code changes.
- **Board interaction is shared by all games:** after a source is picked, the TUI filters
  `legal_moves()` by `Move::source()`, highlights targets and applies the matching move. A move with
  no target (a king in Pyramid) applies immediately. A Pyramid pair is picked from either card.
- **Board controller** (`screens/board/`): the cursor is a pile plus a depth (cards from the top; only a
  column has more than one). Left/Right/Up/Down go to the nearest pile in that direction by
  `BoardGeometry` (a row counts twice a column, off-axis piles are penalized). Up deepens the focus
  inside a column and leaves it upwards at the deepest card; Down and `-` lift it, and from the top card
  jump to the deepest one; `+` deepens and, at the deepest card, returns to the top one. Only a pile with
  more than one card wraps; a one-card pile lets Down leave it. Empty Pyramid positions are skipped. Enter/Space on a
  pile picks, on a target drops, on the stock draws; a drop on a pile that is not a target is tried
  against the engine and shows its `MoveError` message. Esc cancels a pick, otherwise leaves for the
  menu. Every `MoveError` has a key `board.error.*`; other messages are `board.status.*`; Pyramid's last
  pass reports an empty stock and shows the exhausted-passes text instead (`moves_reasons::status_key`).
  Restart,
  new game and quit ask through `Modal::Text(TextDialog::Confirm)` (`Effect::Restart`, `Effect::Start`, `Effect::Quit`).
  The screen collects `SoundCue`s and `App` plays them after each input (`BoardScreen::take_cues`);
  `persist()` raises a flag after every session change; `App` reads it (`BoardScreen::take_dirty`)
  at the end of each `apply` and saves (see Autosave below). A win opens `Modal::win()` (help, pause, win and dialogs are drawn by `widgets/overlay/`); a
  position without legal moves shows a status message. *Win dialog (P3-24 part 2):* `App::open_modal` fills `best`
  (`app/records.rs`, `personal_best`): the time is a personal best when it beats the shortest earlier win of the same
  variant and undo mode in `Storage::history` (the game itself and open or lost rows do not count), the moves when they beat
  the fewest; a first win is no best. Three buttons, `New game`, `Same seed` (`Effect::SameSeed`, which deals the same
  seed again through `start_game`) and `Menu`; Tab and the arrows move the focus, a click presses. `Modal::Text(TextDialog::Pause)` hides the cards and both side panels
  (`BoardScreen::set_covered`; while covered the board is laid out without the guide and moves
  panels, so the header row with the clock stays at the top, P8-66); the clock stops for every modal and after a win.
- **Auto-finish (P3-19):** `board/finish.rs`. After every change `settle` asks `Session::forced_finish`
  and keeps the moves (`forced`). With the setting `auto_finish` (default on) `BoardScreen::advance(now, auto)`,
  called by `App` after each event while the board shows with no modal, plays them one per `STEP` (400 ms)
  through `play`, so the history and statistics see every move; the status line shows
  `board.status.finishing`. Any key or mouse press calls `interrupt_finish`, which leaves the position to the
  player until it changes; the `f` key (`BoardCommand::Finish`) restarts the paced finish. With the setting off, `f`
  plays all moves at once; the action line offers `f: finish game` when a forced win is not played out by itself.
- **Geometry:** `layout::compute_for_scale(board, variant, &piles, room, limit, wider_fan, interface_size) -> BoardGeometry`
  takes the `&dyn BoardLayout` of the family (`family_ui(variant.family()).board`), calls it and clamps every rectangle to
  `body`. `room` is a `Room { area: body, margin }` (a `Rect` alone has no margin): `margin` is the thickness of the
  aura the player wants (`Settings::aura_rings`: 1 thin, 2 thick, 0 for marks only), kept free on every side of the
  cards. At each card size, largest first, the board keeps that margin, else one cell; a smaller card is taken only
  when not even one cell fits, and no margin only when no card size leaves one. To keep it, columns take the rows out
  of `FAN_BUDGET` and narrow the gaps to one cell, and Pyramid and TriPeaks take one row less per step (at least two)
  and one row above the base row. `BoardGeometry::margin(body)` is the room that is left, and `aura::draw` draws no
  more rings than that. The test support wraps it as `compute`, `compute_within` and `compute_with` at
  `InterfaceSize::M` without a margin, and as `compute_on_screen` with the default one. It returns rectangles for piles
  and cards (`BoardGeometry::hit(col, row)` for the mouse); `layout::chrome_panels_for` splits the screen into
  an optional header row, the `field` (the playing area), its `body` (the area to pass to `compute`) and the two
  rows of the controls strip; `chrome_with(area, guide, frame)` also reserves the full-height guide panel at the
  right and drops the header row when the panel is there (see Board guidance), and insets `body` by `FRAME_INSET`
  (one cell) when `frame` is set, which is `Theme::field_edge()`: only a theme whose felt has no edge of its own
  (High Contrast, `Table` = `Background` = black, or a dark felt in low-vision mode) draws the one-cell `Border` field frame (`widgets/edge.rs`,
  `┌─┐│└┘`, ASCII `+-|`) on the ring of `field`; in every other theme `body == field` and no frame is drawn.
  `BoardScreen` places the screen in `draw`: it keeps the aids, the screen split and the piles it drew as one value
  (`Drawn`), and the keys, the mouse and `commands.rs` read that value, so a click meets the screen the player saw
  even when a setting changed after the last draw.
  `Chrome { class, header: Option<Rect>, field, body, guide: Option<Rect>, moves: Option<Rect>, now, possible }`. The same result drives rendering and hit-testing. Three layouts behind `BoardLayout`: columns
  (Klondike, Spider, FreeCell, Yukon, Scorpion, Golf, Canfield), horizontal fans (La Belle Lucie), the pyramid and the peaks (TriPeaks). Card size is the largest of 13×11, 11×9, 9×7, 7×5
  that fits the window and is not above `min(Settings::card_size, scale.card_cap)`; a step in `layout::SCALES`
  (`Settings::interface_size`: `S`, `M` default, `L`, `XL`; older saves without `interface_size` load as `M`, and
  it belongs to `Settings::with_interface_of` for Settings preview) jointly sets `card_cap`, gaps, fan steps,
  screen class thresholds/panel widths and overlay modal widths, falling back to the largest step that fits the
  viewport (`InterfaceSize::fit`). A column first tries a face-up step one larger than natural when it has spare rows (P3-15), then compresses
  face-down steps, then face-up steps, then collapses its face-down cards into one row with a counter. When even that
  would stack face-up cards of a tableau column, the next smaller card size is taken (O-107), so the last card of the
  longest column always stays fully drawn above the status rows.
  Highlights are passed as `widgets::pile::Marks` (focus, selected run, targets, hints).
- **Themes:** `ThemeId { Dark, Light, HighContrast, Monokai, Dracula, Nord, Gruvbox, SnowyHolidays, FireworksEve, TokyoNight, MiamiDay, Custom }`; the eleven built-in themes are embedded from `assets/themes/<id>.toml` (`include_str!`) and tested against `TEXT_PAIRS` (4.5, High Contrast 7.0), `GRAPHIC_PAIRS`, `MARK_PAIRS` and `field_edge_pair` (3.0); a broken built-in file fails tests without a runtime panic. A `Palette` has a `Swatch { rgb, ansi16 }` for every `Token` (named ANSI 16 colors only) and `field_edge`; `Theme::new(id, depth)` and `Theme::for_settings(id, custom, depth)` resolve it once: true color emits the RGB; normal 16 colors use the named ANSI color; 256 colors resolve the whole palette to the nearest fixed ANSI-256 colors that keep every text (theme target, 7.0 in low vision), graphic, mark, field-edge (3.0), fixed card-face/four-colour tint (7.0) and `CardFaceTint::Theme` card-face/four-colour (theme text target, normally 4.5) pair limit, falling back to the nearest 256 color per swatch when no palette meets them; low-vision 16 colors use the same pair-aware resolver over the fixed named ANSI-16 candidate list (the four named grays in Monochrome), keeping an already passing named color and never making `CardRed` equal `CardBlack` (`theme/resolve.rs`, `theme/candidates.rs`, `theme/grounds.rs`); true-color and 256-color output is unchanged by that named fit. Three documented 16-color exceptions live in `crates/tui/src/theme/exceptions_tests.rs` (`ANSI16_EXCEPTIONS`, test-read): the frameless dark themes' field edge `Table` on `Background` at 3:1; fixed White/Ivory/Light Grey card-face inks (`CardRed` and the non-spade four-color suits) at 7:1; and the theme white card face at 7:1 for `CardRed` and the same non-spade suits, where only named `Black` reaches 7:1 and is already `CardBlack`/spades. On the 16-color light card faces, non-Monochrome four-color `Clubs` uses named `Magenta` (Monochrome keeps `DarkGray`), and a test requires the four suits of every face tint to resolve to four distinct named colors in every non-Monochrome vision mode. `Theme::resolved_palette()` and `Theme::color()` expose the result. Components ask `Theme` for tokens and never use colors directly. An optional user `theme.toml` in `AppPaths::data_dir()` is loaded once at start in `src/` and passed through `Deps::user_theme`: if it parses and passes the Dark contrast rules (4.5 text, 3.0 graphic/mark/field-edge), Settings offers **Custom** (`custom`) at the end of the theme choices without replacing the active theme; if it fails to read/parse or fails contrast, no Custom entry appears, `App` logs the path and failure details once at `warn` and shows a static-key `Modal::alert` (`settings.theme.user_unreadable` / `settings.theme.user_low_contrast`), and saved `custom` settings fall back to `Dark` (with `settings.theme.user_missing` when the file is missing). `Theme::with_low_vision(bool)` (chained next to `with_color_vision` in `App::new` and `App::refresh_view`) adjusts every theme to reach 7.0 on every pair in `TEXT_PAIRS` and maps `TextMuted` to `Text`; in the 16-color depth it also fits named colors to the same pair targets through the shared palette resolver, so a passing named color stays and `CardRed`/`CardBlack` stay distinct.
- **Low-vision mode (P3-34):** `Settings::low_vision` (default `false`; old settings load as `false`) toggles the preset (`Settings::with_low_vision(on, classic_console)`, saving the prior `theme`, `card_size`, `aura_size` and `console_font_size` in `Settings::low_vision_saved` so turning it off restores every value): `ThemeId::HighContrast`, `CardSizeSetting::Auto`, `AuraSize::Thick`, and (when in an owned classic Windows console) `console_font_size >= 24`; every part stays adjustable afterwards. Other terminals show the font-enlargement hint in the `Low vision` row's description. In low-vision mode `Theme::with_low_vision(true)` enforces 7:1 contrast and sets `TextMuted = Text`, card drawing omits `Modifier::DIM`, draws rank/suit/aura/borders in bold, doubles the focus marker where space permits, marks all four target corners and widens empty target slots (`+++`), and `layout::compute_with` widens tableau/waste/pyramid steps when room allows. On first start (`!Settings::low_vision_offered`, old settings load as `false`), `MainMenu` shows an inline one-time banner (`screens/main_menu/banner.rs`) with `Yes` / `Not now` buttons (keyboard `Left`/`Right` from the menu list, `Enter`/`Space`, and mouse); either choice sets `low_vision_offered = true` and saves.
- **Readable card faces (P3-14, replaces the P3-13 pixel font):** `widgets/card/` is a module (`mod.rs` drawing,
  labels and the entry points `draw`, `draw_back_row`, `draw_fanned`, `draw_collapsed` and `draw_covered` (a
  card covered from below by the next one: its big centre pip is drawn only when the whole pip area is visible and
  the card is not blocked, otherwise only its rank and suit, O-106); `frame.rs` borders;
  `mark.rs` `Mark` and `Hint`; `rows.rs` corner labels, marker symbols and the stock badge; `slot.rs` placeholders;
  `paint.rs` clipped painting; `face.rs` centre layout; `art.rs` suit pictograms). The rank is text, never a
  picture: a face-up card of 9x7 draws one bold row `K ♣` (the localized corner label, one space, the suit symbol)
  in the suit color at the top of its interior, with the 5x2 suit pictogram below it; 11x9 and 13x11 draw no such
  row (O-99, owner decision): the corner labels carry rank and suit and the 7x4 pictogram takes the interior,
  centred at 13x11; a covered card of these sizes shows its corner label only; 7x5 keeps the single suit symbol. The corner labels stay in
  the top-left and bottom-right corners. Unicode art uses only WGL4 characters, ASCII art only printable ASCII;
  the ASCII suits are lowercase `c d h s`, so the Polish queen of diamonds is `Dd`, not `DD`. No two ranks render
  the same at any size, in both locales and both glyph modes (tested).
  *Face-down cards:* a covered face-down card whose visible part is one row draws the back pattern in that row
  (`draw_back_row`, `┌▒▒▒▒▒┐`, ASCII `+#####+`); when the face-down step of the size is 1 (7x5, 9x7) and at least
  two face-down cards lead a column, `layout::fan` always collapses them to the counted row (`draw_collapsed`).
  The stock badge reads `x24`. *Placeholders (`Face::Slot(Placeholder)`):* `A` (`board.placeholder.foundation`) in
  a foundation, `↑` (ASCII `^`, `Glyphs::recycle`) in an empty stock that can be turned over again, `x`
  (`Glyphs::spent`) when no pass is left, nothing in cells and columns; `pile::draw` takes `recycle`, which
  `screens/board/counters.rs::can_recycle` takes from the engine: an empty stock is recyclable when
  `Game::legal_moves` lists `Move::Stock` (P3-21). A click or Enter on the empty stock sends `Move::Stock`
  through `Session`, which turns the waste back; the sign is never a reshuffle.
  *Marks:* `Mark { focus, selected, target, hint: Option<Hint> }`. The hint marks the source `?→` and the target
  `→?` (ASCII `?>`, `>?`; `Glyphs::hint_source/hint_target`) and has its own border (Unicode `╓─╖ ║ ╙─╜`, ASCII
  `.` and `:`); `Marks::hints` lists the moved cards first and the destination last, which is how `pile::draw`
  tells source from target. A target draws `+` (`Glyphs::target`, both sets) in both top corners, over any border,
  and a centred `+` in an empty slot; focus and selection keep `►`/`●` and their border sets. *Waste fan:* a
  covered waste card shows its left border and corner label only (label width plus one column, 3 or 4), the rows
  under its top row and its bottom border stay blank in that strip (`draw_fanned`); only the playable card shows a
  bottom index.
- **Card rendering (P5-02):** front style and back style are selected independently (`Settings::front_style`,
  `back_style`; defaults `international`, `lattice`). Each is drawn in one of three glyph modes — `Font` (Private
  Use Area glyphs from the oXySol card font), `Unicode`, `Ascii` — described by the style's `style.toml`.
  `crates/tui/build.rs` embeds every style folder and `codepoints.toml`, so a new folder needs no code change;
  `card_style::CardStyles::embedded()` reads them once, resolves the font keys through the registry (a code point
  outside U+E6BC–U+E6FF or an unknown key rejects the style), checks the symbols (Unicode: WGL4; ASCII: one
  lowercase letter per suit) and the color tokens (a front: `card_red` or `card_black`; a back: any token), and
  leaves a style that fails out with a log line. A front gives per suit a name key, an optional font glyph, the
  Unicode symbol, the ASCII letter and a color token; `[ranks]` replaces the localized labels of ace and court
  ranks; `[courts]` names the court emblem glyphs; a front without font keys is valid and draws Unicode in `Font`
  mode. A back gives the `tile` that fills it, a 2 × 2 `mosaic` (kept in the style data for the graphics check only) and the tokens `fg` and `bg`. `Glyphs::styled(mode,
  front, back)` puts the styles into the glyph set (`suits`, `face_down`, `front`, `back`, `font`); an unknown id
  uses the default style and `App` rewrites a saved unknown id to the default. A face-down card draws the tile
  only, at every size (O-88): the 2 × 2 mosaic is not drawn on a card, because a 2-cell block cannot be centred on the
  odd card sizes. *Interaction with `card_back` (P3-31):* the back style
  chooses the pattern, `card_back` (`Theme`, `Monokai`, `Dracula`) chooses the palette only: `Theme` resolves the
  tokens of the back style in the current theme, the others in the theme of that name. `Font` is opt-in: it is
  drawn only when `Settings::font_confirmed` is set (the graphics check), `Settings::drawn_glyph_mode()` gives
  `Unicode` otherwise, so Private Use Area code points never show as squares. In `Font` mode a face-up card
  of 9 × 7 or more shows one glyph in the centre: the court emblem of a court card, else the suit.
  *The oXySol font (P5-02):* the Symbols row offers `Font` as a third value. Choosing it without a confirmation
  opens `Modal::Text(TextDialog::GraphicsCheck)` (`widgets/overlay/graphics_check.rs`): samples in the card font (the suits with
  their names, the court emblems, the tile and the mosaic of the chosen styles) and a Yes/No question. Yes applies
  `glyph_mode = Font` and `font_confirmed = true`; No (or Esc) keeps Unicode and opens a notice that points to the
  wiki. The Console font row (`Settings::console_font`, `Field::ConsoleFont`) asks `ConsoleFont::use_card_font(bool)
  -> CardFontState { Off, Active, NotRegistered, Refused, Unavailable }`; `src/console/card_font.rs` implements it
  for the classic console: it keeps the current `FontInfo`, sets the face `oXySol Mono` with the same size, reads the
  font back and compares the face (an unregistered face is accepted by the console and silently not used, so only
  the read-back tells), puts the previous font back when it is not in use, and restores it when the option is turned
  off and when `FontZoom` is dropped at exit. `Active` also switches the symbols to `Font` (the font is known to be
  there). The drawn mode is `Settings::drawn_glyph_mode(console_shows_font)`: `Font` only with `font_confirmed` or an
  active console font, else Unicode. `ViewCtx::font: FontFacts { terminal, card_font, cell_px }` carries the state
  (the terminal kind gives `WT_SESSION` through `TerminalKind::WindowsTerminal`); the Windows Terminal hint on the
  font face is in the graphics check and in the description of the oXySol font row, nowhere else. `cell_px` (the
  console's cell size in pixels, from `ConsoleFont::cell_size`) is stored and read by no card drawing rule since O-88 removed the back mosaic.
- **Terminal capabilities:** `TerminalCaps { color, unicode, remote }` from detection, overridden by
  settings and arguments. `remote` (an SSH session) switches audio off.
- **Accessibility:** every `Action` has a key binding and a mouse path. The `Now:` row
  of the controls strip is the one-line plain-text description of the focus ("Tableau 3: seven of hearts",
  "Carrying: seven of hearts (from Tableau 3), 2 targets") and carries the last event at its right end;
  `announce` supplies the localized names. The `Unicode` glyph set
  uses only WGL4 symbols (no `▶ ◀`, rounded, heavy, dashed or dotted lines). Sound cues duplicate,
  never replace, visible feedback.
- **Clock:** `GameClock` computes elapsed time from a passed-in `Instant`; pause and modals stop it. `Clock` abstracts the time source: `SystemClock` runs in every build (`terminal::run` passes it to `terminal::drive`); under feature `dev`, `VirtualClock` holds a fixed base `Instant` plus an offset that advances only when stepped, and `Headless` (`crates/tui/src/headless/`, single-threaded over `TestBackend`, `MemoryStorage`, `NullAudio`, a recording clipboard, a sequential seed counter and `SyncSolver`) shares `terminal::step` with `terminal::drive` (decision T-42). Under the same `dev` feature, `headless::trace::LayoutTrace` records draw observations (`footer`, `status`, `column`, `modal`, `tooltip`, `pane`, with assigned `Rect`, wanted size, primary focus and hover flags) and `headless::lint::check` evaluates the trace, `UiSnapshot`, `Buffer` and previous `UiSnapshot` against six fixed-severity rules (`OVERLAY_TOOLTIP_LEAK`, `RECT_CLIP_OR_OVERFLOW`, `MODAL_GEOMETRY_JUMP` and `STATUS_FOOTER_COLLISION` as `error`; `DUAL_ACTIVE_FOCUS` and `STICKY_HOVER_AFTER_KEY` as `warning`), returning `{code, severity, message, rect, frame_id}` warnings (decision T-44); default builds compile out all trace and lint code. `Theme::default_rgb` exposes a theme's resolved text and background colors as plain RGB triples without picture dependencies; `oxysol-snapshot` (`dev/snapshot/`, decision T-76) provides the pure, deterministic `Buffer`-to-SVG renderer (truecolor, 256-color and 16-color resolution, `bold`/`dim`/`italic`/`underline`/`reversed`, box-drawing and block shapes, XML-escaped text and optional title, defaulting to `"oXySol Mono"` with monospace fallbacks) and SVG-to-PNG rasterizer (`resvg` with the embedded `oXySol Mono` font); `xtask` feature `art` enables `oxysol-tui/dev` and `oxysol-snapshot` so `cargo xtask-art screenshots` drives `Headless` and renders stills and frame-by-frame animations, and `cargo xtask-art icon` uses the same rasterizer.

- **Autosave (P4-03):** `app/persist.rs`. A new game calls `Storage::start_game` and logs the deal at
  `info`. After every session change, when leaving the board and on quit, `App` writes
  `SavedGame { id, record, elapsed_ms, undo_allowed }` and keeps a copy in memory (the Resume item reads it; its row names the variant, the time and the moves, `main_menu/resume.rs`, and shortens itself when the row is narrow). A won
  game calls `finish_game(Won)` and `clear_game`; dealing over a save calls `finish_game(Abandoned)`
  first; quitting keeps the save. A corrupt or incompatible save at startup, or one that
  `Session::restore` rejects, gives one alert, `clear_game` (and `Abandoned` for a known id) and the
  menu. A failed write is logged once and alerts once per operation until that write succeeds
  again; the game goes on. `oxysol-tui`
  re-exports `ratatui::crossterm` so that callers can build `Input` without their own dependency.

## Application (`oxysol`)

- **Persistence:** `SqliteStorage` implements `Storage` over `oxysol.db` in the data directory
  (`OXYSOL_HOME` overrides; an `oxysol.portable` file beside the executable selects `data/` beside it, R-21). Tables: `settings` (one row, JSON), `games` (id, variant, seed,
  started_at, finished_at, outcome, elapsed_ms, moves, undo_allowed, options, proof, restarts, manual_moves, quick_moves, finish_moves, failed_quick, quick_streak, is_deleted, hint_moves, undo_moves), `saved_game` (one row: game id, `SessionRecord`
  as JSON, elapsed_ms, app_version), `counters` (`key TEXT PRIMARY KEY, value INTEGER NOT NULL`) and `achievements` (`id TEXT PRIMARY KEY, earned_at INTEGER NOT NULL`). Counter updates (`src/storage/counters.rs`) run in one transaction with one `INSERT ... ON CONFLICT DO UPDATE ... RETURNING value` statement per change (never read-modify-write) so two windows do not lose an update; achievements write with `INSERT OR IGNORE` using the caller's `earned_at_ms` timestamp, and `clear_history` leaves both tables untouched. Schema version in `PRAGMA user_version` (9: v9 added `games.hint_moves` and `games.undo_moves`, each `INTEGER NOT NULL DEFAULT 0`, so older rows read 0, O-160; 8: v8 added `counters` and `achievements` with `CREATE TABLE IF NOT EXISTS` and no backfill from old history, O-121; 7: v7 added `games.is_deleted INTEGER NOT NULL DEFAULT 0` for soft-deleting history while keeping `saved_game`, O-120; 6: v6 added `games.options TEXT NOT NULL DEFAULT '{}'`; 5: v5 added `games.manual_moves`, `quick_moves`, `finish_moves`, `failed_quick` and `quick_streak`, each `INTEGER NOT NULL DEFAULT 0`, so older rows read 0 and show no assist line; 4: v4 added `games.restarts INTEGER NOT NULL DEFAULT 0`, so older rows read 0; 3: v3 added `games.proof TEXT`, NULL until the solver has answered; 2: v2 added `games.moves` — NULL for older rows — and `games.undo_allowed INTEGER NOT NULL DEFAULT 1`, by forward migration); a version newer than
  the app knows is `StorageError::Incompatible`; a file that is not a readable database is
  `StorageError::Corrupt` and is renamed to `*.corrupt`. A missing row is `Ok(None)`. The TUI decides
  how to react (alert, defaults) and logs there. A settings save merges (O-152): `SqliteStorage` keeps
  the JSON it last read or wrote, reads the stored JSON in the same transaction, and writes the new
  value only for the keys whose value differs from that kept one, so another window's unrelated change
  survives; nested objects merge key by key and a list is replaced as a whole. A key that neither
  window knows (written by a newer version) stays. A settings read is per key (O-187): a value this
  build cannot read, such as a theme or a language of a newer version or a wrong type inside the
  sound settings, counts as missing for its own key only (a list as a whole), every other setting
  keeps its stored value, and `read_settings` logs one line per unreadable key, naming its path.
  The kept copy carries the loaded value at that path, so the row keeps the unreadable value until
  the player changes that setting and going forward to the newer version restores it. Stored text
  that is not a readable JSON object behaves as before: the load fails, and a save replaces it.
- **Command line (T-10, T-28, T-103):** `src/cli.rs` parses `--version` / `-V`, `--help` / `-h`, `--ascii`, `--colors`, `--game <id>`,
  `--seed`, `--lang <tag>`, `--fullscreen` / `-f` / `-fs`, `--no-fullscreen` (the last full-screen flag wins),
  `--priority <level>` and `--new-window` / `-n` by hand (`Cli::new_window`). A repeated value option takes its last
  occurrence. `--game` accepts the variant ids `Variant::from_slug` accepts (the canonical `spec().name` and its
  aliases) and starts the game through `Effect::Start` at the end of `App::new`: with `--seed` it deals that seed,
  otherwise it uses the saved options, undo mode and winnable-only search, like the game picker. A stored unfinished
  game is given up without a question as with a new game from the menu. An unknown game is a usage error listing the
  canonical ids on their own line. `--lang` accepts an offered locale id or a language tag `Locale::from_language_tag`
  matches that is complete; an unknown or incomplete language is a usage error listing the offered ids. It selects
  the language of the help, the version, the errors and the game for this run only: `App` keeps the stored locale in
  `locale_baseline`, applies the run locale to `Settings::locale` for the screen and writes the stored locale again
  when another setting is saved, so the override never reaches storage; changing the language in Settings or the menu
  clears the baseline and saves the new language. `main` selects the last valid `--lang` with `cli::requested_locale`
  before `parse` so the error text uses the language of the line; `parse` is pure. `--game` and `--lang` conflict with
  the dev modes. The help lists exit codes `0` (success), `1` (the game stopped because of an error) and `2` (wrong
  arguments or no console window). Under feature `dev-bridge` (`dev-bridge = ["oxysol-tui/dev", "dep:oxysol-snapshot"]`, off by default), `--dev-bridge` (with optional `--dev-log <path>`) starts the synchronous JSON-lines bridge (`src/dev_bridge/`, decision T-42; see [dev-bridge.md](dev-bridge.md)) over `stdin`/`stdout` without touching SQLite or the terminal, emitting layout-linter `warnings` in every bridge response and `"kind":"warning"` entries in `--dev-log` (P8-06). The bridge writes frame images (P7-07, `src/dev_bridge/images.rs` and `capture.rs`) through the injected `oxysol-snapshot` crate (passing `headless.theme().default_rgb()` for the SVG options, and rasterizing the PNG with a font database holding only the embedded `oXySol Mono`, never system fonts), each file written atomically (temporary file in the same folder, then rename); default builds reject the dev flags as unknown and `--help` never lists them. `--dev-script <file> --dev-out <dir>` (P7-08, `src/dev_bridge/script.rs`, `manifest.rs`, `entry.rs`; optional `--dev-viewport <cols>x<rows>` and `--dev-strict`) runs a scenario file through the same session and log as the bridge, with no `stdin` or terminal: details of flags, folder rules, strict mode and manifest are in [dev-bridge.md](dev-bridge.md). `--version` prints two lines from `src/about.rs`: the effective version (`OXYSOL_VERSION`, T-21, R-23: the metadata version with the patch derived from git, `<version>+src` without git history; computed only by the root `build.rs` with `xtask/src/version_scheme.rs`; the binary gives it to the TUI as `Deps::version` for the main menu label, so `oxysol-tui` has no build script and does not rebuild after a commit; it is also the Windows file version) and the
  copyright with the license, built from `CARGO_PKG_AUTHORS` and `CARGO_PKG_LICENSE` through `cli.version_legal`. With `--new-window`, `main` starts only the log and calls
  `new_window::open`, which tries the plans of `new_window::plans(&Context)` in order and returns; the parent exits
  with 0, or with 2 (`AppError::NewWindow`) when no console could be started. `Context` holds the OS
  (`HostOs`), executable, working directory, forwarded arguments (`forwarded` removes the flag; a new Windows console is started without `WT_SESSION`, so the child is not taken for Windows Terminal, O-109), `OXYSOL_HOME` /
  `OXYSOL_LOG` and `$TERMINAL`; the plans are pure and unit-tested, only the spawn is not.
- **Seeds (R-18):** the binary supplies fresh seeds through `Deps::seeds` (from
  `std::collections::hash_map::RandomState` mixed with the clock — no new dependency). `--seed <u64>`
  (`Deps::start_seed`) opens the main menu on the games dealt from that seed (`Stage::Variants`; Esc from them goes to
  the menu items). "New game from seed" no longer reaches that stage. Every other new game takes a fresh seed. The board header shows the seed; the menu offers "New game from seed".
- **Full screen (R-22, T-33):** `Settings::full_screen` is `Auto` (default), `On` or `Off`; `--fullscreen` and
  `--no-fullscreen` (`Cli::full_screen`) override it until the player changes the setting. `App` asks the pure
  `settings::decide(setting, flag, owns_window, kind)` at start and on every change of the setting and calls the
  `ConsoleDisplay` trait of `Deps::display`; `src/console/display.rs` implements it (`ConsoleWindow`) with
  `SetConsoleDisplayMode`, falling back to a posted Alt+Enter checked by `GetConsoleDisplayMode`, and leaves full screen
  when dropped. Terminals the game cannot switch get one hint in the `Now:` slot (`board.status.full_screen_*`).
- **Window size (O-111):** `Settings::window_size` (`WindowSize { Small, Medium, Large }`, default `Small` 130 × 40,
  `Medium` 195 × 60, `Large` 260 × 80; older values without the field load as `Small`) sits in `Screen` next to
  `Full screen`. `ConsoleDisplay::set_window_size(columns, rows) -> bool` (`NullConsoleDisplay` returns `false`) requests
  the size only when `owns_window` is true, `kind == TerminalKind::ClassicConsole` and the window is not in full screen:
  on start (`App::new`), on leaving full screen and when `window_size` changes while windowed. `ConsoleWindow` calls
  `console::set_owned_window_size`, which clamps to `GetLargestConsoleWindowSize` (`fit_window`) and applies buffer and
  window size on `CONOUT$` via `SetConsoleScreenBufferSize` / `SetConsoleWindowInfo` (with a VT `CSI 8;rows;cols t` fallback
  while in the alternate screen buffer); `console::widen_owned_window()` still ensures at least 130 × 30 early in `main`. `FontFacts` carries `owns_window` and `full_screen_active` so Settings shows the row
  unavailable with a true reason on unowned consoles or other terminals and explains when full screen defers the resize.
- **Console font (P3-16, T-35):** `src/console/font.rs`. `trait Console { fn font(&self) -> io::Result<FontInfo>; fn set_font(&mut self,
  font: &FontInfo) -> io::Result<()> }` is the only code that talks to the system; `ClassicConsole` implements it with
  `GetCurrentConsoleFontEx` / `SetCurrentConsoleFontEx` (kernel32, `extern "system"`, one justified `unsafe` each, no `windows-sys`) and
  refuses with `Unsupported` off Windows. `FontZoom` (`ConsoleFont`) reads the start font once, then each step reads the font again and
  asks the pure `target_height(start, current, FontStep)` (±2 px, 8 to 72, Reset to the start height) and sets the same font with only
  the size changed (the face, family, weight and index are kept; a step passes width 0, Reset restores the start width). A refusal is
  logged at `info` and the step reports no change. `main` builds it only for `TerminalKind::ClassicConsole` and when the font can be read.
- **Process priority (P4-13):** `Settings::process_priority` (`ProcessPriority`: `Highest`, `High`, `Normal` default, `Low`,
  `Lowest`; never real time) sits in the `Screen` tab (O-103, replacing the `Performance` group of O-96) and keeps the Interface path: a change is previewed and
  confirmed like the Interface rows. `--priority <level>` (`Cli::priority`, `DisplayDeps::priority.flag`) wins until the player changes the
  setting. `App` asks the `PriorityControl` trait (`DisplayDeps::priority`) at start and on every change of the level, once
  per level; the answer is a `PriorityOutcome` (`Applied`, `NeedsPrivileges`, `Failed`) that the row shows beside the value
  (`FontFacts::priority`), never an error log per frame. `src/priority.rs` holds the pure `native_value(Flavour, level)` and
  `ProcessControl`; `trait Native` (`set_process`, `lower_current_thread`) is the only code that talks to the system, in
  `src/priority/system.rs` (`SystemPriority`, hand-declared FFI, one justified `unsafe` each, no new dependency). Windows:
  `SetPriorityClass` with `HIGH`, `ABOVE_NORMAL`, `NORMAL`, `BELOW_NORMAL`, `IDLE`. Linux and macOS: `setpriority` with nice
  -10, -5, 0, 5, 10; a negative nice, and any raise back after a lower one, needs privileges (`EPERM` / `EACCES` is
  `NeedsPrivileges` and the priority stays). On Linux the nice value is per thread: the UI thread is set and the sound thread
  started before keeps 0. The solver worker (`ThreadSolver::spawn_with`) calls `Native::lower_current_thread` first:
  `SetThreadPriority(THREAD_PRIORITY_BELOW_NORMAL)` on Windows, nice 15 (`SOLVER_NICE`, above every level) on Linux, nothing
  on macOS (reported at `info`). Tests use `priority::fake_tests::FakeNative`.
- **Clipboard (T-27):** `src/clipboard.rs` implements `Clipboard` with `SystemClipboard`: the native clipboard
  through `arboard` (kept alive between copies), else, or when the session is remote, the OSC 52 escape
  sequence written to standard output. A terminal does not answer OSC 52, so that path reports "sent".
- **Audio:** MIDI sequencing (`sequence`), the built-in synthesizer (`synth`, `render` is testable without a device), `Waveform`/`Timbre`/`Kit`, and `Role`/`Hit` live in `oxysol-music` (`crates/music`, pure code with no settings, cues, tags, files, device, terminal or localization). `oxysol-audio` (`crates/audio`) owns tag-based loading and real-time mixing on top of it: `style` (`style.toml` roles and hits), `Library::load(&Assets, sample_rate) -> Result<Library, LibraryError>` (parsing `manifest.toml`, `style.toml` kits and MIDI sequences), `Library::pieces(&self) -> &[PieceInfo]` (the music and win pieces in manifest order with id, title, tags including the automatic kind tag, and length from the sequence), `Library::mix(&Settings) -> Mix` (where missing tags default to `Rule { on: true, level: 100 }` and `kind` is an automatic tag), `Engine` (one music synth, one dedicated win synth and eight effect synths driven by `Copy` `Command`s with zero allocation or deallocation in `apply` and `fill`, deterministic SplitMix64 playlist ordering without immediate repeats, `PlaylistState` handover without locking the callback, style switches preserving music piece and position, win music fade/pause/resume when `fades_on_win` is enabled, an audition on a synth of its own (`Command::Audition`: up to `MAX_CLIPS` sounds in order, each cut after a number of rendered frames with a short fade; it ignores the switches, follows levels and style, holds the music back like a win whatever `fades_on_win` says, music that starts meanwhile is silent and begins from its first frame afterwards, and no effect or `Stop` touches it), a listen (`Command::Listen`, O-157: a music piece on the music synth for a lead, then the win through `start_win` and the win fade of `render_music`, the win cut after its short length, and the music back for a tail; with the setting off the music plays on under the win as for a real win; the game music is put back when it ends and resumes at the sample position where it stopped (`Synth::position` and `Synth::start_at`), falling back to the playlist's next piece if that piece had finished or left the playlist, and an audition, a new listen or `EndAudition` ends it; a game win or a `Stop` of the listen's music or win tag ends it first, so the game wins over the preview; a switch leaves its win at its level and never cuts it), and `is_silent()` across music, effects, wins and auditions), and `Player` (under feature `device`, backed by `cpal`).
  `build.rs` in the root package embeds `assets/audio/manifest.toml`, the files listed under `[[sound]]` (failing the build with a clear message if any listed file is missing or a music genre has no in-game piece) and each `<style>/style.toml` found under `assets/audio/`, treating `music/` and `win/` as shared folders rather than sound styles. `src/audio/` translates `oxysol-tui`'s `Audio`, `AudioSettings`, `SoundCue`, `AudioChannel`, `MusicGenre` and `MusicPlace` into `oxysol-audio` calls (passing `fades_on_win`), picks an entertainment playlist seed separate from deal seeds (`audio::create_with_seed`, T-54), plays each `SoundCue::Celebration` by the sound id equal to its celebration id, lists each style's `menu_step.mid` once more per other effects channel with that channel's tag when the library loads (`step.rs`, ids `menu_step_board` and `menu_step_win`), so that `MenuStep` obeys the adjusted channel, maps `Audio::set_in_game` with `MusicPlace::Everywhere` to scene `"main-menu"` outside the board when the library has a `"main-menu"` sound (falling back to `"in-game"` otherwise), turns each `SoundSample` into an audition, or `SoundSample::FadeOnWin` into a `Player::listen` (`sample.rs`: the pieces are chosen on the interface thread, each sample row keeps its own turn — `Music`, every `SoundSample::Genre`, `FadeOnWin` and `Win` each cycle through their pieces independently, while `Overall` consumes no turn — a win piece for at most 5 and music for at most 10 seconds, a listen plays 3 s of music, 4 s of the win piece and 2 s of music after it), translates `Library::pieces` to `Audio::pieces` and records the selected music or win piece for `Audio::playing_piece` while a sample plays (`None` for Overall, which names no piece, and the listen's music piece for FadeOnWin), and reports `style_list()` (`Deps::sound_styles`) from the embedded `style.toml` files (id when `name` is missing).
  In `Player`, the audio callback owns `Engine` exclusively and receives `Copy` commands over a bounded `sync_channel`; the callback only drains it with `try_recv`, applies and renders, with no mutex, allocation, deallocation or log. What does not fit waits in a backlog on the interface thread, flushed in order by the next command or tick: a `Play` is dropped, and a newer `Configure`, `Scene` or `Stop` of the same tag replaces the older one, as does a newer start or end of an audition. A `Configure` ahead of a waiting audition stays there, because the audition starts with that mix, and a later one waits behind it. So the backlog stays bounded (at most two `Configure`, one `Scene`, one `Stop` per tag and one audition command) and the newest state always arrives. Transient `cpal` stream notices (`DeviceChanged`, `Xrun`, `RealtimeDenied`) leave the output stream running; any other error drops it. A loss is logged with its message, and the same loss again only after the output has worked for 5 seconds or the error has changed. `Audio::tick`, called on `Input::Tick` with the current `Instant`, drops a stopped stream (carrying over `PlaylistState`), pauses a stream after 60 silent seconds (long, because Bluetooth, HDMI and USB outputs may wake slowly and swallow the start of a short cue; a voice at gain zero is silent, but music that a win or an audition holds back or fades, and a running audition even at gain zero, are not, unless the master gain has settled at zero), and schedules background reopening at most every 2 seconds on a worker thread (reloading `Library` off the interface thread when the reopened sample rate changes and keeping the previous playlist state so music does not restart with the same first piece). A paused stream resumes before an audible play, configure or scene command and before every audition, audible or not, so the first sound is not lost, and retries a transient failure on later ticks. A cue the current mix makes inaudible is dropped: it neither resumes the stream nor is heard later. A backend that returns `UnsupportedOperation` from `pause` is not paused again. The worker thread is never joined, so quitting does not wait for a device open that hangs. `Library` loads all or nothing; a failed load is logged with its reason and no further reopen is tried.
  Auditions are numbered, and the callback publishes the number of the last one that ended in an atomic, so `Player::is_auditioning` needs no clock. An audition belongs to its output stream: a lost device ends it and a reopened one does not take it up again.
  A `[role.<name>]` or `[hit.<name>]` timbre may use `waveform = "noise"` (a deterministic pseudo-random source, seeded per voice, no allocation) and an optional one-pole low-pass `cutoff` in hertz (greater than 0 and at most 20000, P7-15); every style defines all twelve pitched roles and all seven hits (`Kit` rejects a missing one by name). Without `cutoff` the voice passes the waveform through unchanged, and `src/audio/tests` plus `crates/audio` pin the cue rendering and unchanged arithmetic path. `Synth` defaults to 32 voices (`DEFAULT_VOICE_LIMIT`), steals the quietest released voice before the oldest held voice, plays sequences once via `Synth::start(sequence)` without looping, resumes at a sample position from the next event via `Synth::start_at(sequence, position)` (reporting the current frame or `None` through `Synth::position`) without rebuilding voices already sounding, uses a PolyBLEP band-limited sawtooth oscillator, supports optional `sweep` (`-96..=96` semitones) and `sweep_time` (`0..=10` s) pitch glides on `Timbre`, and moves cut or stolen voices into a pre-allocated 2 ms fade-out tail pool (`max(64, 2 * voice_limit)` slots) so `fill` never allocates.
  The reason sound is unavailable is decided once, in this order: remote session (`RemoteSession`), feature off (`NotBuilt`), the sound library failed to load (`StyleFailed`), no working device (`NoDevice`), the library has no such style (`StyleFailed`), otherwise `Ready`. `NullAudio` carries the reason on remote sessions and `--no-default-features` builds (T-18). The settings show the reason text from `settings.audio.*`, and `App` maps an unknown saved style back to `default` (`fit_sound_style`).

## Errors and logging

| Kind | Example | Handling |
|---|---|---|
| Gameplay result | illegal move | `MoveError` → status-bar message and cue, no log |
| Recoverable | corrupt save, read-only directory, no audio device | alert or silent fallback, logged once at the boundary, game continues |
| Operational | terminal refuses raw mode | `TuiError` → `main` logs, message on stderr, exit code 1 |
| Critical / panic | broken invariant | panic hook: restore terminal, write diagnostics, message |

Logs go only to `oxysol.log`; nothing is written to stdout or stderr while the TUI runs.

## Card font build (`cargo xtask fonts`)

`cargo xtask fonts` writes `assets/fonts/oXySolMono-Regular.ttf` (family `oXySol Mono`, D-06, T-16): the base
`assets/fonts/base/CascadiaMono.ttf` (Cascadia Mono 2407.24, OFL 1.1, see `assets/fonts/NOTICE.md`) plus every
card glyph SVG under `assets/cards/{fronts,backs}/<style>/glyphs/`. The registry `assets/cards/codepoints.toml`
maps each key `<fronts|backs>/<style>/<name>` to one code point in U+E6BC–U+E6FF; Rust checks it (unique, in
range, every SVG has an entry, an entry without an SVG is skipped with a note) and runs `xtask/fonts/build_font.py`
with Python 3.11 or newer and the versions pinned in `xtask/fonts/requirements.txt` (`fontTools`, `skia-pathops`).
Python is used by this command only, never by `cargo build`, `cargo test` or `cargo xtask check`. The same command
writes the contact sheet `target/fonts/preview.html`. Two runs give identical bytes.

## Sound manifest and `.mst` tooling (`cargo xtask mst`)

`assets/audio/manifest.toml` is generated by `cargo xtask mst build` and never edited by hand. It
starts with `version = 1` followed by `[[sound]]` tables sorted by `(kind, style, id, file)`, where
`kind` is ordered `music`, `win`, `effect`:

- `id`: sheet file stem.
- `style`: present only for `effect` sheets, set to the style folder under `assets/audio/<style>/`.
- `kind`: `"music"`, `"win"`, or `"effect"`.
- `title` and `tags`: copied from the `.mst` sheet.
- `file`: path of the compiled `.mid` relative to `assets/audio/` using forward slashes.
- `sha512`: 128 lowercase hex digits of the compiled `.mid` bytes.

`cargo xtask mst check` verifies formatting, parses and checks every `.mst` sheet, recompiles and
compares `.mid` bytes, verifies hashes and manifest contents, and rejects orphans (`.mid` in the
manifest without a sheet, sheet missing its `.mid`, or manifest entry without a file). The hash
alone does not prove that a `.mid` matches its sheet; the recompile and byte comparison do.
Parallel piece changes conflict in this file: merge `main` and run `cargo xtask mst build`.
`.gitattributes` keeps `*.mst` as `text eol=lf` and `*.mid` as `binary`, so a Windows checkout
gives the same bytes.

`cargo xtask mst render <file.mst> [--style <id>]` compiles a sheet and renders it with every style
(or one `--style`) into 16-bit 44100 Hz mono WAVs under `target/audio/`, printing per-file and
per-section start, length, peak voices, peak before the synth limiter and RMS loudness in dBFS.

## Quality gates

Commands, CI jobs, release steps and test locations live in [workflow.md](workflow.md). Sound and `.mst` details live in [sound.md](sound.md) and [mst.md](mst.md).

| Command | Steps | Where |
|---|---|---|
| `cargo xtask check --quick` | fmt check, `mst check`, Clippy `-D warnings` with `xtask/art`, `cargo check -p oxysol-tui --all-targets` without `dev`, `xtask lint` (including conflict markers in every tracked file and decision-ID uniqueness), `cargo test --workspace --features xtask/art --tests` (its `architecture` suite also checks crate edges against AGENTS.md and cycles between top-level modules, T-97; exceptions in `tests/architecture/cycle-exceptions.toml`), then the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game) | locally before a PR |
| `cargo xtask check --pr <base>` | fmt, Clippy, lint, `mst check`, the `architecture` and `e2e` suites, unit and integration tests of the packages that `affected --base <base>` selects; when only documentation changed (see `affected`), it runs `cargo xtask docs` instead | `pr.yml` (Linux, Windows) |
| `cargo xtask docs` | conflict-marker and decision-ID lints, then a relative-link check (`docs/**/*.md`, `README.md`, `AGENTS.md`; every relative link and image target exists; anchors are not checked) | docs-only PRs, local |
| `cargo xtask affected --base <ref>` | the affected packages, `*` for all, `docs` when only `*.md`, `docs/**` (not `docs/site/**`), `LICENSE` or `.github/pull_request_template.md` changed | `pr.yml`, `check --pr` |
| `cargo xtask check` | everything: the static gates of `--quick`, `cargo test --workspace --features xtask/art`, the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game), then `sync-metadata --check` | `main.yml` and `release.yml` on three systems |
| `cargo xtask report` | prints `target/check-result.txt` (written by every `check`) as Markdown for the PR body | local |
| `cargo xtask-art scenarios` | builds `oxysol` with `dev-bridge` and runs `dev/scenarios/*.jsonl` at `80x24`, `100x30`, `120x40` and `160x50`; a viewport below the minimum grid is skipped for a scenario that opens entries by id, because the game takes no key below its minimum grid (`oxysol_tui::widgets::too_small`) | local, after interface changes |
| `cargo xtask-art locale-diff [<lang>] [--ref <git-ref>]` | missing, extra and placeholder-mismatched keys of a locale against `en-US` (plural-aware) | local, translations |
| `cargo xtask-art site-pages` | writes the generated controls page, the rules list page and one rules page per family for every offered language, with their nested entries in `SUMMARY.md`; a unit test compares the committed pages with the generator and names the command when stale | authoring; its test runs in every check |

The commands that need the application crates or the snapshot renderer (`icon`, `locale-diff`, `screenshots`, `curated-seeds`, `scenarios`, `site-pages`) sit behind
the `art` feature of `xtask` so every other command builds without `oxysol-tui`, `oxysol-core`, `ratatui` and `oxysol-snapshot`
(O-67 F4, T-76). Run them with `cargo xtask-art <command>` (alias of `cargo run -p xtask --features art --`); without the
feature they fail with that hint. `cargo xtask check` builds and tests `xtask` with the feature, so the icon check
(a unit test) still runs in every gate. `fonts` needs only Python and stays light.

Curated deals (P5-06, decision T-49): `oxysol_core::curated` reads `crates/core/src/curated/table.rs`, three seeds per
difficulty level (very easy to very hard) for each variant that has a solver, and `cargo xtask-art curated-seeds` writes that
table and [curated-seeds.md](curated-seeds.md) (E, L, H and D of every chosen seed). The generator scans seeds from 0 with
`solve_report` at `SolveBudget::default_for`, plays `Game::hint()` alone, scores the pool by rank percentiles, cuts it
into five quintiles, and replays every chosen seed before writing. Run it in a release build:
`cargo run --release -p xtask --features art -- curated-seeds`. Its output is deterministic apart from the run-time line
of the report.

Definitions used by `xtask lint`:

- **LOC:** lines that are neither blank nor comment-only.
- **Nesting depth:** the number of nested `if`, `match`, `for`, `while`, `loop`, block (`{}`,
  `unsafe`, `async`) and block-bodied closure constructs inside a function body. The function body
  is level 0. `else if` stays at the level of its `if`. A `match` arm adds no level.
- **Cyclomatic complexity (CCN):** per function 1 plus each `if`, `while`, `for`, `loop`, `match`
  arm, `&&`, `||` and `?`; a closure counts towards its enclosing function. A file's CCN is the sum
  of its functions. Test files and code under `#[cfg(test)]` are skipped. Function CCN above 8 or
  file CCN above 30 is an error in `crates/core/src/solver/**` and a warning elsewhere.
- **Duplication:** production tokens only: comments, string and character contents, test files and
  code under `#[cfg(test)]` are excluded; multi-character punctuation is one token. A token is
  duplicated when a 25-token window containing it occurs in another top-level submodule of the same
  module. A module is the first directory below a crate source root (for example
  `crates/core/src/solver/`), or the source root for a file directly in it; its top-level submodules
  are the directories and root files directly under it (for example `klondike/` and `yukon/`). A
  window repeated only inside one top-level submodule is not duplicated. Findings are reported per
  file and per module as the percentage of duplicated production tokens. Above 45 % per file or
  30 % per module is an error in `crates/core/src/solver/**` and a warning elsewhere; the aims of
  30 % per file and 15 % per module are warnings everywhere. The per-file limits skip files under
  100 production lines and configuration files (only `const`, `static`, `type`, `use` and
  declaration-only `mod` items, ignoring `#[cfg(test)]` items); those files still count in the
  module total. A reasoned entry in `lint-exceptions.toml` silences one file or module, and for
  `ccn` an entry with `function = "<name>"` silences one function.
