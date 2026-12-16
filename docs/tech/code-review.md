# Architecture Review: Dependencies, Layers, and Responsibilities

## Abstract

This review audits `oXyFlow.Solitaire` against the crate boundaries, layer contracts, and ownership rules in `AGENTS.md` and `docs/tech/architecture.md`, building on the game-catalog consolidation already decided in `docs/tech/game-catalog-review.md` (`O-185`, landed in `P8-79` through `P8-85`).

The crate-level dependency graph is healthy and strictly enforced by automated tests in `tests/architecture/` and `xtask lint`: `oxysol-core`, `oxysol-music`, `oxysol-mst`, `oxysol-snapshot`, and `oxysol-mcp` remain cleanly isolated, and domain events in `oxysol-tui` cleanly separate counters and achievements from board execution. The real architectural problems sit inside `oxysol-tui` and along two thin seams of the `Session` and `Storage` contracts: (1) stock-exhaustion rule leakage in `moves_reasons.rs` combined with full-history `Session::restore` probing—which currently misreports empty stock as exhausted passes in single-pass games and replays deals during panel draws; (2) bidirectional `widgets <-> screens <-> app` cycles caused by modal overlays taking `&BoardScreen` directly and screens constructing `app::Modal`; (3) `Storage::history()` forcing full-table history loads on every resume and every win; and (4) smaller intra-crate cycles (`screens <-> solver`, `action -> app::Screen`, `settings <-> theme`, `audio::library <-> engine`).

---

## Table of Contents

- [1. Scope and Baseline](#1-scope-and-baseline)
- [2. Findings Ranked by Harm](#2-findings-ranked-by-harm)
  - [2.1 Stock-exhaustion rule leakage and replay probing bypass `oxysol-core` and `Session`](#21-stock-exhaustion-rule-leakage-and-replay-probing-bypass-oxysol-core-and-session)
  - [2.2 `widgets` and `screens` form bidirectional cycles around `BoardScreen` and `app::Modal`](#22-widgets-and-screens-form-bidirectional-cycles-around-boardscreen-and-appmodal)
  - [2.3 `Storage::history()` forces full-table reads for single-row lookups and personal-best checks](#23-storagehistory-forces-full-table-reads-for-single-row-lookups-and-personal-best-checks)
  - [2.4 `solver` depends upward on `screens` via `VariantUi::slow_to_prove`](#24-solver-depends-upward-on-screens-via-variantuislow_to_prove)
  - [2.5 `action` and `screens` depend upward on `app`, coupling navigation vocabulary and modals](#25-action-and-screens-depend-upward-on-app-coupling-navigation-vocabulary-and-modals)
  - [2.6 Intra-crate cycles in visual settings (`tui`) and audio library/engine (`oxysol-audio`)](#26-intra-crate-cycles-in-visual-settings-tui-and-audio-libraryengine-oxysol-audio)
  - [2.7 Residual option branching in `how_to_play/pages/resolve.rs` and minor screen-name duplication](#27-residual-option-branching-in-how_to_playpagesresolvers-and-minor-screen-name-duplication)
- [3. What Is Good and Must Stay](#3-what-is-good-and-must-stay)
- [4. Boundaries with Upcoming Clean-Code and Review Cards](#4-boundaries-with-upcoming-clean-code-and-review-cards)
- [5. Proposed Cards](#5-proposed-cards)

---

## 1. Scope and Baseline

This review compares the workspace on `origin/main` against the boundaries specified in `AGENTS.md` and `docs/tech/architecture.md`:

- **Game rules outside `oxysol-core`** and **state mutated or probed around `Session`**.
- **Storage or audio implementation details leaking into UI modules**.
- **Types that know too much**, **circular module dependencies**, and **the same knowledge maintained in two places**.

Work already decided and implemented under `O-185` (`docs/tech/game-catalog-review.md` and `docs/tech/game-rules.md`)—specifically `game_list!`, `GameRules`, `OptionDef`, `SolverRecipe`, `BoardLayout`, `FamilyUi`, and `OptionUi`—is treated as settled baseline and is not re-opened here. Cosmetic refactors without concrete failure modes or change-cost penalties are omitted.

---

## 2. Findings Ranked by Harm

### 2.1 Stock-exhaustion rule leakage and replay probing bypass `oxysol-core` and `Session`

- **Severity**: High (active user-facing bug + `O(moves)` replay cost during UI draws).
- **Locations**:
  - `crates/tui/src/screens/board/moves_reasons.rs:87-90`, `100`, `109-112`, `123-128`, `141-155`, `159-162`, `239-255`
  - `crates/tui/src/screens/board/moves_panel.rs:44-72`
  - `crates/tui/src/screens/board/play_code.rs:54-61`
  - `crates/core/src/games/pyramid/rules.rs:27-36` (contrast `crates/core/src/games/klondike/rules.rs:35-42`)
  - `crates/core/src/games/golf/mod.rs:112-118`, `crates/core/src/games/tripeaks/mod.rs:184-190`, `crates/core/src/games/yukon/mod.rs:141-147`
  - `crates/core/src/game.rs:61` (`Game::fork`), `crates/core/src/session.rs`
- **Boundary / responsibility broken**:
  1. **Game rules in the interface**: `moves_reasons.rs:123-128` defines `passes_used_up(session)` (`status.deals_left.is_none() && status.recycles_left == Some(0)`) to rewrite `MoveError::StockEmpty` into `Reason::NoPasses` and `"board.error.passes_exhausted"` (`lines 87, 109`). As its own doc comment admits (`line 100`), this exists because `Pyramid::draw_or_recycle` (`pyramid/rules.rs:34-36`) returns `MoveError::StockEmpty` when passes are exhausted instead of `MoveError::PassesExhausted` as `Klondike::draw_or_recycle` does (`klondike/rules.rs:40-41`).
  2. **Bypassing `Session` and replaying full deals**: `Session` exposes no non-mutating probe method even though `Game::fork(&self)` exists (`game.rs:61`). Consequently, `play_code.rs:54-57` reaches past `Session` onto `session.game().fork().apply(mv)`, whereas `moves_reasons.rs:159-162` (`engine_error`) and `239-255` (`ranked_error`) call `Session::restore(session.record())` and replay every move from seed.
- **Real consequence**:
  - **Active bug**: `Golf::stock_status()`, `TriPeaks::stock_status()`, and `Yukon::stock_status()` (when Yukon has a stock) all report `StockStatus { recycles: 0, recycles_left: Some(0), deals_left: None }`. As a result, `passes_used_up(session)` evaluates to `true` for those single-pass games (and for Pyramid even when both stock and waste are empty), displaying `"no more passes"` instead of `"the stock is empty"`. Likewise, `stock_reason` (`moves_reasons.rs:148-150`) short-circuits `pile_len(Stock) == 0 && stock.recycles_left == Some(0)` to `Reason::NoPasses` regardless of whether the game has recycles or cards in the waste.
  - **Per-frame replay work**: Whenever the Possible Moves panel is drawn or updated, `BoardScreen::move_entries` (`moves_panel.rs:67`) queries `reason_for` for every inactive action, which triggers `Session::restore(session.record())` on every probe.
- **Smallest fix and cost**:
  - In `crates/core`: make `Pyramid::draw_or_recycle` return `MoveError::PassesExhausted` when `!self.waste.is_empty()` and `!self.recycle_is_allowed()` (keeping `MoveError::StockEmpty` when both stock and waste are empty), and add `Session::probe(&self, mv: Move) -> Result<(), MoveError>` implemented via `self.game.fork().apply(mv)` *(touches the `Session` contract in `docs/tech/architecture.md:401-405` → **needs owner decision**)*.
  - In `crates/tui`: delete `passes_used_up` and the conditional `StockEmpty if passes_used_up(session)` arms in `moves_reasons.rs`, let `stock_reason` ask `session.probe(Move::Stock)` when stock is empty, and switch `moves_reasons.rs` and `play_code.rs` to `session.probe(mv)`.
  - **Cost**: Small (localized changes in two files plus updating Pyramid rule tests that assert `StockEmpty`).

---

### 2.2 `widgets` and `screens` form bidirectional cycles around `BoardScreen` and `app::Modal`

- **Severity**: High (structural entanglement across TUI presentation, screen controllers, and tests).
- **Locations**:
  - `crates/tui/src/widgets/overlay/mod.rs:84-87`, `91-111`
  - `crates/tui/src/widgets/overlay/guide_window.rs:20-21`
  - `crates/tui/src/widgets/overlay/quick_options.rs:24`, `26`
  - `crates/tui/src/widgets/overlay/quick_buttons.rs:18-19`
  - `crates/tui/src/widgets/overlay/win.rs:21`, `25`, `27`, `68` and `crates/tui/src/widgets/overlay/win_layout.rs:19-20`
  - `crates/tui/src/widgets/guide/keys.rs:14-17`
  - Reverse edges: `crates/tui/src/screens/game_ui.rs:7-10`, `41`; `crates/tui/src/screens/board/moves_panel.rs:23-24`
- **Boundary / responsibility broken**:
  - **Circular module dependencies and types knowing too much**: Instead of sitting as a reusable UI layer below screens, `widgets` imports concrete controller state (`BoardScreen`), `screens::{Effect, ViewCtx, variant_ui, variant_label_key}`, `screens::board::moves_panel::BOARD_ENTRIES`, and `app::{Modal, Screen}`. Meanwhile `screens::game_ui` (`P8-83c`, `docs/tech/game-rules.md:206,219`) imports `Page` constants from `widgets::overlay::how_to_play::pages::data`, and `screens::board` imports `widgets::guide`, `widgets::moves`, and `widgets::overlay::MovesWindow`.
  - Contrast `widgets/overlay/moves_window.rs:24,29-31`, which already demonstrates the clean boundary: `MovesWindow` receives a plain `Vec<MoveEntry>` and never imports `BoardScreen`.
- **Real consequence**:
  - Modal widgets cannot be sized, drawn, or unit-tested without constructing a full `BoardScreen` (`win_tests.rs`, `render_tests.rs`, `quick_buttons_tests.rs`, `no_moves_tests.rs`, `overlay/tests.rs` all construct `BoardScreen::new()`).
  - Changes to `BoardScreen` fields, `BOARD_ENTRIES`, or `Modal` propagate bidirectionally across `screens`, `widgets`, and `app`.
- **Smallest fix and cost**:
  - Pass narrow read-only view structs to overlay functions instead of `&BoardScreen`: rendered `Guide` lines to `GuideWindow`, header `Answers` / `winnable_available` / game flags to `QuickOptions`/`quick_buttons`, and `WinSummary { variant_label, elapsed, moves }` to `WinDialog`/`win_layout`.
  - Break the `widgets::guide <-> screens::board` cycle either by having `BoardScreen` pass the filtered/ordered entries to `Guide` (as it already passes `game: &[Line]` in `widgets/guide/mod.rs:49-56`) or by moving `BOARD_ENTRIES` and `stock_label_key` into a pure board-descriptor leaf module below both `screens` and `widgets`. Keep `FamilyUi::page` from `O-185`, moving `how_to_play/pages/data` to a leaf module if `screens` is kept strictly above `widgets`.
  - **Cost**: Medium (straightforward signature changes across `widgets/overlay/` and its tests; **needs owner decision** if moving `Page` / `BOARD_ENTRIES` changes paths documented in `docs/tech/game-rules.md` or `docs/tech/architecture.md`).

---

### 2.3 `Storage::history()` forces full-table reads for single-row lookups and personal-best checks

- **Severity**: High (unbounded `O(N)` SQLite read + JSON decode on resume and win).
- **Locations**:
  - `crates/tui/src/storage.rs` (`Storage::history`, contract at `docs/tech/architecture.md:544-560`)
  - `crates/tui/src/app/persist.rs:125-137` (`App::stored_counters`)
  - `crates/tui/src/app/records.rs:63-85` (`App::personal_best`)
  - `src/storage/history.rs:88-101` (`read_all`)
  - `crates/tui/src/screens/main_menu/seed_played.rs:26-49`, `crates/tui/src/screens/main_menu/mod.rs:37`
- **Boundary / responsibility broken**:
  - **Storage boundary missing targeted queries**: `Storage` only provides `history() -> Result<Vec<GameRecord>, StorageError>`, which executes `SELECT ... FROM games WHERE is_deleted = 0 ORDER BY id` and parses every row's JSON `options`, `Variant`, `Outcome`, `Proof`, and 7 assist counters (`src/storage/history.rs:55-100`).
- **Real consequence**:
  - Resuming a saved game (`stored_counters`, `app/persist.rs:125-137`) loads and deserializes the entire `games` table in SQLite just to `.find(|r| r.id == id)`.
  - Winning any game (`personal_best`, `app/records.rs:63-85`) loads and deserializes the entire `games` table on the UI thread just to compute `min(elapsed_ms)` and `min(moves)` for a single `(variant, undo_allowed)` pair. Both paths degrade linearly as the player's lifetime history grows.
- **Smallest fix and cost**:
  - Add two narrow read methods to `trait Storage` *(changes `Storage` contract in `docs/tech/architecture.md:544-560` → **needs owner decision**)*:
    - `game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError>` (`WHERE id = ? AND is_deleted = 0` in SQLite).
    - `best_win(&self, variant: Variant, undo_allowed: bool, exclude_id: GameId) -> Result<(Option<u64>, Option<u32>), StorageError>` (`MIN(elapsed_ms), MIN(moves)` with SQL `WHERE` in SQLite, or pre-computed before inserting/updating `Won`).
  - Keep `Storage::history()` only for views that genuinely display the history list (`StatsScreen` and `Played::read`).
  - **Cost**: Small.

---

### 2.4 `solver` depends upward on `screens` via `VariantUi::slow_to_prove`

- **Severity**: Medium (inverts service-to-UI layering).
- **Locations**:
  - `crates/tui/src/solver.rs:8`, `180-182`
  - `crates/tui/src/screens/variant_ui.rs`
  - `crates/tui/src/screens/game_select.rs:20`
  - `crates/tui/src/screens/board/winnable.rs:13`
  - `crates/tui/src/screens/stats/check.rs:10`
- **Boundary / responsibility broken**:
  - **Circular dependency (`screens <-> solver`)**: `solver.rs` owns solver policies (`solver_covers`, `SolveBudget`, `Proof`, background query dispatch) and is imported by `game_select`, `board::winnable`, and `stats::check`. Yet `solver.rs:8` imports `crate::screens::variant_ui` solely so `slow_to_prove(variant)` can read `variant_ui(variant).slow_to_prove`.
- **Real consequence**:
  - A background solver service module depends upward on UI layout/help chrome (`screens::variant_ui -> game_ui -> how_to_play/pages`), and solver behavior (`slow_to_prove` vs `solver_covers`) is split across UI and solver modules.
- **Smallest fix and cost**:
  - Move the exhaustive `slow_to_prove(variant: Variant) -> bool` match directly into `crates/tui/src/solver.rs` and remove `slow_to_prove` from `VariantUi` (`screens/variant_ui.rs`). Note: `variant_ui.rs` and `solver.rs` both match `Variant` exhaustively by design (`docs/tech/game-rules.md`), so placing solver heuristic metadata in `solver.rs` keeps compile-time exhaustiveness while removing the `solver -> screens` edge.
  - **Cost**: Small.

---

### 2.5 `action` and `screens` depend upward on `app`, coupling navigation vocabulary and modals

- **Severity**: Medium (module cycles and modal ownership spread across `app` and `screens`).
- **Locations**:
  - `crates/tui/src/action.rs:14`, `20` (`use crate::app::Screen;` in `Scope::Screens`)
  - `crates/tui/src/screens/mod.rs:26`, `63` (`use crate::app::{FontFacts, Modal, Screen, SearchCommand};` and `playing_sample: Option<(settings::options::Field, SoundSample)>`)
  - `crates/tui/src/screens/board/commands.rs:263`, `285`, `292`; `crates/tui/src/screens/board/mod.rs:153` (construct `app::Modal` directly)
  - `crates/tui/src/app/menu_cues.rs:42-53`, `64-78` (`Place` clones `Settings` and diffs `Discriminant<Modal>` + `focus: (usize, usize)`)
- **Boundary / responsibility broken**:
  - **Upward dependencies (`action -> app`, `screens -> app`, `screens -> screens::settings`)**: `action.rs` defines the semantic input layer below `screens` and `app`, yet reaches upward for `crate::app::Screen`. `screens/mod.rs` and `screens/board/` construct concrete `app::Modal` variants (`Modal::Quick`, `Modal::confirm`, `Modal::no_moves`), tying screen controllers to the shell's modal container.
  - Because `App` owns modals while screens return generic `Effect`s, `app/menu_cues.rs` reconstructs menu transitions after the fact by snapshotting `Place` (including cloning `Settings` on every input) and inspecting `(Discriminant<Modal>, Option<Discriminant<TextDialog>>)` and opaque `(usize, usize)` focus tuples.
- **Real consequence**:
  - Reorganizing `app::Modal` or adding a dialog/sub-screen requires touching `screens/board`, `screens/mod.rs`, `app/play.rs`, and `app/menu_cues.rs`. Removing `menu_cues.rs` would be counterproductive (it intentionally centralizes menu sound rules in one testable module), so the worthwhile target is cutting the upward `action -> app` and `screens -> app::Modal` edges.
- **Smallest fix and cost**:
  - Move `Screen` (the screen-id enum) out of `app` into `action.rs` (or a leaf `screen_id` module) so `action` depends on nothing above it.
  - Replace `Effect::Open(Modal)` inside `screens/board/` with semantic `Effect` variants (e.g., `Effect::OpenQuickOptions`, `Effect::ConfirmRestart { undo_allowed }`, `Effect::ConfirmNewGame { variant, undo_allowed }`, `Effect::OpenNoMoves { can_undo }`, `Effect::OpenMoves(Vec<MoveEntry>)`) and construct `Modal` only in `app/modal.rs`.
  - **Cost**: Small–Medium.

---

### 2.6 Intra-crate cycles in visual settings (`tui`) and audio library/engine (`oxysol-audio`)

- **Severity**: Low–Medium (compile-graph entanglement; no runtime bug today).
- **Locations**:
  - `crates/tui/src/settings.rs:41`, `43`, `44`, `46` (imports `audio`, `card_style`, `export`, and `ThemeId` from `theme`)
  - `crates/tui/src/theme/mod.rs:27` (imports `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour` from `crate::settings`)
  - `crates/tui/src/card_style.rs:12-13` (imports `GlyphMode` from `crate::settings` and `Token` from `crate::theme`)
  - `crates/tui/src/glyphs.rs:14-17` (imports `card_style`, `GlyphMode`, `Proof`, `Token`)
  - `crates/audio/src/library.rs:20` (imports `crate::engine::Clip`) <-> `crates/audio/src/engine.rs:28` (imports `crate::library::{Library, Mix, Tag}`)
- **Boundary / responsibility broken**:
  - **Mutual module dependencies inside crates**: Visual enum definitions (`CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `GlyphMode`) reside in `settings.rs` while `theme`, `card_style`, and `glyphs` implement their behavior, and `settings.rs` pulls `ThemeId`, `CardSizeSetting`, `AudioSettings`, and `ExportView`/`ExportFormat` back from those modules. Inside `oxysol-audio`, asset loading (`library.rs`) depends on `engine::Clip` while `engine.rs` depends on `library::{Library, Mix, Tag}`.
- **Real consequence**:
  - `theme` and `card_style` cannot be compiled or evolved independently of the full `Settings` persistence struct (which also carries `GameOptions`, key-agnostic UI flags, and `Aids`), and `Clip` edits inside `oxysol-audio` couple runtime synthesis/mixing to manifest loading.
- **Smallest fix and cost**:
  - In `crates/tui`: move pure visual enums (`ColorVision`, `TableColour`, `CardBack`, `CardFaceTint`) into `theme` and `GlyphMode` into `glyphs` (or a leaf `visual` module), re-exporting from `settings` so serde keys and external imports remain untouched.
  - In `crates/audio`: move `Clip` into a small leaf data module imported one-way by both `library` and `engine`.
  - **Cost**: Small.

---

### 2.7 Residual option branching in `how_to_play/pages/resolve.rs` and minor screen-name duplication

- **Severity**: Low (minor maintenance friction; avoid over-engineering).
- **Locations**:
  - `crates/tui/src/widgets/overlay/how_to_play/pages/resolve.rs:4`, `8-82`
  - `crates/tui/src/app/play.rs:35-44` vs `crates/tui/src/headless/actions.rs:15-24`
- **Boundary / responsibility broken**:
  - **Knowledge in two places**: `P8-84` centralized rule-option metadata in `OptionDef` / `OptionUi`, whereas `resolve.rs` still switches on `GameFamily` and concrete `GameOptions` fields (`klondike_any_empty`, `klondike_passes`, `freecell_cells`, `spider_deal_empty`, `tripeaks_no_wrap`, `golf_wrap`, `golf_king_stops`) with hardcoded `"rules.*"` locale keys.
  - **Duplicate mapping**: `app/play.rs:35-44` (`screen_name(Screen)`) and `headless/actions.rs:15-24` (`screen_name(&UiSnapshot)`) duplicate the exact same six English screen-name phrases (`"the main menu"`, `"the game picker"`, `"the board"`, `"the settings screen"`, `"the statistics screen"`, `"the achievements screen"`).
- **Real consequence**:
  - Adding a new rule option that alters a How-to-Play sentence requires remembering `resolve.rs` alongside `OptionUi`. Note, however, that Golf combines two booleans (`golf_wrap` x `golf_king_stops`) into a 4-way key selection (`resolve.rs:74-79`), so replacing `resolve.rs` wholesale with per-option generic metadata would add complexity for little gain—moving `resolve.rs` with `how_to_play/pages` (if extracted in Section 2.2) is sufficient.
  - The 6-arm `screen_name` duplicate is harmless today and belongs in `P8-16` clean-code consolidation.

---

## 3. What Is Good and Must Stay

1. **Automated crate-DAG and rule enforcement (`tests/architecture/{main,rules}.rs`, `xtask/src/lint/mod.rs`)**:
   - Every workspace crate (`oxysol-core`, `oxysol-music`, `oxysol-mst`, `oxysol-audio`, `oxysol-tui`, `oxysol-snapshot`, `oxysol-mcp`, `oxysol`, `xtask`) has an explicit `ManifestRule` and `SourceRule`. `oxysol-core`, `oxysol-music`, and `oxysol-mst` are proven free of terminal, clock, network, and filesystem crates; `oxysol-core::games` is `pub(crate)`; `oxysol_core::deal` is restricted to `Session`; raw `ratatui::style::Color::` is confined to `theme/` (plus two documented exemptions in `RAW_COLOR_EXEMPT_FILES`).
2. **Engine isolation behind `Session` (`crates/core/src/session.rs`)**:
   - External crates create, mutate, undo, redo, serialize (`SessionRecord`), and query (`legal_moves`, `hint`, `forced_finish`) games through `Session` without touching per-game structs.
3. **Rule-driven catalog and option definitions (`O-185`: `crates/core/src/game/{names,rules,variant_spec}.rs`, `crates/tui/src/screens/{game_ui,option_ui,variant_ui}.rs`)**:
   - `game_list!`, `GameRules`, `OptionDef`, `SolverRecipe`, `BoardLayout`, `FamilyUi`, and `OptionUi` keep variant and rule tables in one compile-time-checked place. Keep these intact.
4. **Decoupled domain events and observers (`crates/tui/src/events/`)**:
   - `AppEvent` -> `Dispatcher` -> `CounterObserver`, `AchievementObserver`, and `LogObserver` cleanly separate counter updates (`counter_changes`), achievement unlock rules (`oxysol_core::achievements`), and UI `Outbox` notices from `BoardScreen` and `App` lifecycle code.
5. **Deterministic headless testing, export, and MCP isolation (`crates/tui/src/headless/`, `src/snapshot/`, `dev/snapshot/`, `dev/mcp-server/`)**:
   - `Headless` shares `terminal::step` with `terminal::drive` behind `Clock`. `dev/mcp-server` (`oxysol-mcp`) depends on zero project crates and mirrors only the bridge's `describe` wire JSON (`src/dev_bridge/offered.rs` vs `dev/mcp-server/src/offered.rs`), which is **intentional decoupling** and must not be merged into a shared project dependency.

---

## 4. Boundaries with Upcoming Clean-Code and Review Cards

To prevent duplicate or conflicting work across upcoming Phase 8 cards:

- **`P8-14` (`crates/core/src/**` clean code)**:
  - **Keep in `P8-14`**: Internal cleanups in `crates/core/src/` (shortening helpers, reducing intra-family duplication in `games/`, local style/nesting/comment fixes).
  - **Do not defer to `P8-14`**: Changing `Pyramid::draw_or_recycle` error semantics (`PassesExhausted` vs `StockEmpty`) and adding `Session::probe` (Section 2.1), because both alter observable engine behavior and the `architecture.md` `Session` contract.
- **`P8-15` (`crates/tui/src/screens/**` clean code)**:
  - **Keep in `P8-15`**: Internal refactoring of `BoardScreen` submodules (`board/moves.rs` vs `board/moves_reasons.rs` minor local `pair_removal` helpers, shortening `board/` and `settings/` functions, local UI state tidy-up).
  - **Handle separately as architecture cards**: Removing `passes_used_up` and `Session::restore` probes (Section 2.1), decoupling overlays from `&BoardScreen` (Section 2.2), moving `slow_to_prove` out of `VariantUi` (Section 2.4), and replacing `Modal::*` construction in `screens/board` with `Effect` (Section 2.5).
- **`P8-16` (rest of `crates/tui/src/**` clean code)**:
  - **Keep in `P8-16`**: Sharing `screen_name` between `crates/tui/src/app/play.rs:35-44` and `crates/tui/src/headless/actions.rs:15-24` (Section 2.7), plus local clean-code improvements inside `app/` and `widgets/` that do not alter module dependencies or traits.
  - **Handle separately**: `widgets <-> screens` cycle breaking (Section 2.2), `Storage` query methods (Section 2.3), `action -> app::Screen` (Section 2.5), and `settings <-> theme <-> card_style <-> glyphs` (Section 2.6).
- **`P8-43` (error handling review) and `P8-44` (logging review)**:
  - **Keep in `P8-43` / `P8-44`**: How `App` and observers (`app/persist.rs:132-135`, `app/records.rs:80-83`, `events/counters.rs:63-68`, `crates/audio/src/player.rs:94`, `dev/mcp-server/src/server.rs:97`) surface or log read/write/setup failures. Only the missing `Storage` point/aggregate query APIs (Section 2.3) are proposed here.

---

## 5. Proposed Cards

Card IDs are omitted and left for the orchestrator to assign. Items that modify a documented contract in `docs/tech/architecture.md` (or module placement documented in `docs/tech/game-rules.md`) are explicitly marked as needing the **owner's decision**.

### 1. Fix stock-exhaustion errors in `oxysol-core` and add `Session::probe` (Small)
- **Contract change**: **Needs owner decision** — adds `Session::probe(&self, mv: Move) -> Result<(), MoveError>` to the `Session` contract in `docs/tech/architecture.md` (`## Engine (oxysol-core)`).
- **Files**: `crates/core/src/session.rs`, `crates/core/src/games/pyramid/rules.rs`, `crates/core/src/games/pyramid/tests/rules.rs`, `crates/tui/src/screens/board/moves_reasons.rs`, `crates/tui/src/screens/board/play_code.rs`, `docs/tech/architecture.md`.
- **Scope**: Update `Pyramid::draw_or_recycle` to return `MoveError::PassesExhausted` when `!self.waste.is_empty()` and `!self.recycle_is_allowed()` (matching Klondike) and `MoveError::StockEmpty` when both stock and waste are empty. Expose `Session::probe` via `self.game.fork().apply(mv)`. Delete `passes_used_up` and `Session::restore` probe replays in `moves_reasons.rs`, update `stock_reason` to use `session.probe(Move::Stock)`, and update `play_code.rs` to use `session.probe`.
- **Acceptance**:
  - Golf, TriPeaks, Yukon, and empty-waste Pyramid report `"board.error.stock_empty"` on blocked `Move::Stock`; exhausted-pass Pyramid reports `"board.error.passes_exhausted"`.
  - Zero `Session::restore` calls remain in `moves_reasons.rs`, and `play_code.rs` no longer reaches into `session.game().fork()`.
  - `cargo xtask check --quick` passes with new tests covering Pyramid vs Golf/TriPeaks/Yukon stock errors.

### 2. Add targeted `game_counters` and `best_win` queries to `Storage` (Small)
- **Contract change**: **Needs owner decision** — extends `trait Storage` in `docs/tech/architecture.md` (`## TUI (oxysol-tui)`).
- **Files**: `crates/tui/src/storage.rs`, `crates/tui/src/storage/memory.rs`, `src/storage/sqlite.rs`, `src/storage/history.rs` (or `src/storage/counters.rs`), `crates/tui/src/app/persist.rs`, `crates/tui/src/app/records.rs`, `docs/tech/architecture.md`.
- **Scope**: Add `game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError>` and `best_win(&self, variant: Variant, undo_allowed: bool, exclude_id: GameId) -> Result<(Option<u64>, Option<u32>), StorageError>` to `Storage`. Implement them with direct SQL `WHERE` / `MIN(...)` queries in `SqliteStorage` and replace `Storage::history()` calls in `App::stored_counters` and `App::personal_best`.
- **Acceptance**:
  - `App::stored_counters` and `App::personal_best` never call `Storage::history()`.
  - `SqliteStorage` and `MemoryStorage` pass parity tests covering soft-deleted rows, unfinished/lost rows, and `exclude_id`.
  - `cargo xtask check --quick` passes.

### 3. Decouple `widgets::overlay` and `widgets::guide` from `BoardScreen` and `screens::board` (Medium)
- **Contract / doc note**: **Needs owner decision** if relocating `how_to_play/pages/data` (`FamilyUi::page`) or `BOARD_ENTRIES` changes module paths cited in `docs/tech/game-rules.md` or `docs/tech/architecture.md`.
- **Files**: `crates/tui/src/widgets/overlay/{mod,guide_window,quick_options,quick_buttons,win,win_layout}.rs`, `crates/tui/src/widgets/guide/keys.rs`, `crates/tui/src/screens/board/{mod,moves_panel,moves_panel/entries}.rs`, `crates/tui/src/screens/game_ui.rs`, plus affected `widgets/overlay/*_tests.rs`.
- **Scope**: Replace `&BoardScreen` arguments in `widgets/overlay` with small pure view structs (`GuideContent`, `QuickBoardView`, `WinSummary`, matching `MovesWindow`'s pattern). Pass pre-filtered/ordered entries into `Guide` or move `BOARD_ENTRIES`/`stock_label_key` into a leaf descriptor module below both `screens` and `widgets`; optionally lift `how_to_play/pages` data out of `widgets/overlay` so `screens/game_ui` does not import `widgets`.
- **Acceptance**:
  - Zero imports of `crate::screens::board` inside `crates/tui/src/widgets/`.
  - Overlay unit tests instantiate plain view structs rather than `BoardScreen::new()`.
  - `cargo xtask check --quick` passes and real screens checked over `--dev-bridge`.

### 4. Break `screens <-> solver` and `action` / `screens -> app` cycles in `crates/tui` (Small)
- **Contract change**: No architecture contract change; internal `oxysol-tui` layering cleanup.
- **Files**: `crates/tui/src/solver.rs`, `crates/tui/src/screens/variant_ui.rs`, `crates/tui/src/action.rs`, `crates/tui/src/app/screen.rs`, `crates/tui/src/app/modal.rs`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/board/{mod,commands}.rs`.
- **Scope**: Move `slow_to_prove(variant)` into `crates/tui/src/solver.rs` and drop `slow_to_prove` from `VariantUi`. Move `Screen` out of `app` into `action.rs` (or a leaf `screen_id` module). Replace direct `Modal::*` construction in `screens/board` with semantic `Effect` variants resolved in `app/modal.rs`.
- **Acceptance**:
  - Zero `crate::screens` imports in `solver.rs`, zero `crate::app` imports in `action.rs`, and zero `crate::app::Modal` imports in `crates/tui/src/screens/`.
  - `cargo xtask check --quick` passes.

### 5. Break intra-crate cycles in `tui::settings` and `audio::library <-> engine` (Small)
- **Contract change**: No external contract change (preserve serde field/variant names via re-exports in `crates/tui/src/settings.rs`).
- **Files**: `crates/tui/src/settings.rs`, `crates/tui/src/theme/mod.rs`, `crates/tui/src/card_style.rs`, `crates/tui/src/glyphs.rs`, `crates/audio/src/library.rs`, `crates/audio/src/engine.rs` (plus a small `clip` module in `crates/audio/src/`).
- **Scope**: Move `ColorVision`, `TableColour`, `CardBack`, `CardFaceTint` to `theme` and `GlyphMode` to `glyphs` (or a leaf `visual` module), re-exported from `settings`. Move `Clip` to a leaf data module in `oxysol-audio` imported one-way by `library` and `engine`.
- **Acceptance**:
  - Acyclic dependencies across `settings -> {theme, glyphs, card_style}` and `{library, engine} -> clip`.
  - Saved-settings JSON compatibility and audio playback tests pass under `cargo xtask check --quick`.

### 6. Enforce internal `oxysol-tui` and `oxysol-audio` module boundaries in `tests/architecture` (Small)
- **Contract change**: No contract change; extends existing architectural tests once Cards 3–5 land.
- **Files**: `tests/architecture/rules.rs`.
- **Scope**: Add `SourceRule` checks forbidding `crates/tui/src/widgets` from importing `crate::screens::board` or `crate::app::Modal`, `crates/tui/src/solver.rs` from importing `crate::screens`, `crates/tui/src/action.rs` from importing `crate::app`, and `crates/audio/src/library.rs` from importing `crate::engine`.
- **Acceptance**: The `tests/architecture` suite and `cargo xtask check --quick` pass and catch regressions if any removed cycle returns.
