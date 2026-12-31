# Game rules, variants, options and solver recipes

Guide and review checklist for cards P8-79 to P8-85 (decisions [T-88](../decisions.md) and [T-89](../decisions.md), from the analysis O-185).

## Abstract

One macro (`game_list!`) names every solitaire family and variant once. Each family describes itself in its own `family.rs` by implementing `GameRules` without default methods: its family, stable key, explicit domain `Facts`, per-game `OptionDef`s, deal entry point and `SolverRecipe`. The solver engine stays universal while each family supplies its own model, budget and strategy. Presentation stays in `oxysol-tui` behind `BoardLayout`, `FamilyUi` and `OptionUi`, meeting the core only through `GameFamily`, `Variant::rules().key()` and `OptionId`. Three adjustments to the design of the analysis O-185 are recorded in decision [T-89](../decisions.md).

## Contents

- [1. File tree after P8-79 to P8-85](#1-file-tree-after-p8-79-to-p8-85)
- [2. Core contracts (`GameRules`, `OptionDef`, `SolverRecipe`)](#2-core-contracts-gamerules-optiondef-solverrecipe)
- [3. Solver options and heavy searches](#3-solver-options-and-heavy-searches)
- [4. How to add a family](#4-how-to-add-a-family)
- [5. Reading options from outside `oxysol-core` (P8-77)](#5-reading-options-from-outside-oxysol-core-p8-77)
- [6. Interface contracts for P8-83 and P8-84](#6-interface-contracts-for-p8-83-and-p8-84)
- [7. Worked examples](#7-worked-examples)
- [8. Review checklist](#8-review-checklist)

---

## 1. File tree after P8-79 to P8-85

```text
crates/core/src/
  variant/                     the shared words below `game` and the solver models; asks no `GameRules`
    mod.rs                     SINGLE_DECK_SIZE, DOUBLE_DECK_SIZE, StockStatus
    names.rs                   rule-set enums, game_list! (GameFamily, Variant, ALL, VariantWire), legacy "free_cell"
    options.rs                 FreeCellCells, StockPasses, GameOptions
    parameters.rs              what a rule set fixes for its rules and its solver model alike: BuildRule, EmptyColumn, numbers of piles (FreeCell, Scorpion, Yukon), cards per draw (Klondike, Canfield)
  game.rs                      re-exports (also of `variant`), Game trait, deal, deal_with
  game/
    options.rs                 OptionId, OptionValues, OptionDef, GameOptions::{for_variant, is_default_for}
    rules.rs                   PyramidKind, Facts, GameRules, Variant::{rules, family}
    variant_spec.rs            StockKind, FoundationOrder, VariantSpec (built from rules())
    catalog.rs                 Catalog value walking families/variants/options (P8-85)
    hint_knowledge.rs          HintKnowledge: what a hint may know
    tests.rs                   saved-text pins (Variant, GameOptions, legacy "free_cell") and deal invariants
    variant_spec_tests.rs      second-opinion tests of VariantSpec against fresh deals and rules
  table_shape.rs               table constants that the rules and the solver model of a game share (Golf, TriPeaks)
  games/<family>/
    family.rs                  GameRules impl, Plan/budget constants, family OptionDef constants
    setup.rs                   deals and setup that only the family uses (Scorpion, FreeCell)
    mod.rs rules.rs moves.rs finish.rs  game state, move rules and forced finish (reads only its own options)
    mod.rs hints.rs            Klondike and Yukon instead: the rules they pass to the ladder, and their own hint rules
  games/parts/                 what games are built from: Column, Talon, BaseFoundations, Reserve, Fans, Grid and others
    ladder/                    Ladder<R> and LadderRules, the whole table of Klondike and Yukon
  solver/
    mod.rs                     public solver API (delegates to Variant::rules().solver())
    position_search.rs         the search of one position, given as piles
  solver_models/               what the solver searches with; knows neither the engine nor the games
    recipe.rs                  Start, FromStart, PrunedPlan, SolverRecipe, HEAVY_THRESHOLD_BYTES
    board/                     what the models share: columns, foundations, talon
    <family>/mod.rs            Model impl, FromStart impl, pub(crate) const fn recipe(...) -> SolverRecipe

crates/tui/src/
  layout/mod.rs                BoardLayout trait + ColumnsLayout, PyramidLayout, PeaksLayout, FansLayout, GridLayout (P8-83)
  game_ui.rs                   names by key, FamilyUi, family_ui(GameFamily) (P8-83)
  game_ui/option_ui.rs         OptionUi, option_ui(OptionId) (P8-84)
  game_ui/pages/data.rs        the rules page of every family (P8-83)
  game_ui/variant_ui.rs        variant_ui(Variant): difficulty, hint, goal (names derived by key in game_ui.rs)
```

**What belongs where:**

- **Core (`oxysol-core`):** names, domain facts, option definitions and serialization names, dealing, move rules, solver recipes and budgets, achievement rules. Never locale keys, colours, terminal types, clocks or files.
- **Interface (`oxysol-tui`):** `BoardLayout`, `FamilyUi`, `OptionUi`, `variant_ui`, localization prefixes (`common.variant.<key>`, `menu.family.<key>`, `rules.game.<key>`). Never game rules or copies of `GameFamily` / `OptionId`.
- **Allowed `match` sites on `Variant`, `GameFamily` or rule-set enums in `crates/core/src`:**
  1. `variant/names.rs` (`game_list!` expansion and the legacy `"free_cell"` shim) and `game/rules.rs` (`Variant::rules`, the one match from a variant to its rules);
  2. `variant/parameters.rs` and `games/<family>/family.rs` (one family matching on its own rule-set enum);
  3. `games/<family>/**` and `solver_models/<family>/**` (matching on that family's own rule-set enum, or `Variant::<Family>(rules)` in `FromStart`);
  4. Test second-opinion tables (`game/tests.rs`, `game/variant_spec_tests.rs`, `solver/tests/api.rs`, `solver_models/tests/{models,contract}.rs`, `tests/solver_memory.rs`, `tests/flows/golden.rs`, `tests/playout/`);
  5. `achievements/registry.rs` (`family_achievement`, one exhaustive match on `GameFamily`).

---

## 2. Core contracts (`GameRules`, `OptionDef`, `SolverRecipe`)

### `GameRules` and `Facts` (`crates/core/src/game/rules.rs`)

`GameRules` has **no default methods**: every variant must answer all six questions. `Facts` has **no `..BASE` structs**: every field is written explicitly in `facts()`.

| Method | Meaning |
|---|---|
| `family(&self) -> GameFamily` | Top-level family owning this variant. |
| `key(&self) -> &'static str` | Stable snake_case identifier (`"yukon_russian"`, `"golf"`). Used for saves, counters, exports and localization suffixes (`common.variant.<key>`). |
| `facts(&self) -> Facts` | Explicit domain facts: `aliases`, `deck_size`, `stock`, `draw_count` (`0` for `StockKind::None`, `1`/`3` for draw-to-waste, row size for deal-rows), `has_reserve`, `has_redeal`, `waste_moves`, `runs`, `pair_removal`, `foundation`, `pyramid` (`PyramidKind::{None, Pyramid, Peak}`). |
| `options(&self) -> &'static [OptionDef]` | Per-game options that apply to this concrete variant (empty slice if none). |
| `deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game>` | Deals a fresh game from `seed`, reading only this variant's own fields in `options`. |
| `solver(&self) -> Option<SolverRecipe>` | Search recipe for this variant, or `None` when the solver has no model for it. |

Reference implementations:
- Multi-variant family composed from parts: `crates/core/src/games/yukon/family.rs`.
- Single-variant family with options: `crates/core/src/games/golf/family.rs`.

### `OptionId`, `OptionValues`, `OptionDef` (`crates/core/src/game/options.rs`)

- `OptionId` lists every option once so `oxysol-tui` matches on it exhaustively (`option_ui`).
- `OptionValues` is `Bool` (`as_strs() == &["false", "true"]`) or `Choices(&'static [&'static str])` — always **default at index `0`**.
- `OptionDef` is constructed with `OptionDef::bool(id, name, get, set)` (for booleans) or `OptionDef::choice(id, name, choices, get, set)` (for enums).
- `index(&self, &GameOptions) -> usize` reads the current index; `#[must_use] apply(&self, &mut GameOptions, usize) -> bool` returns `false` without mutating on any out-of-range index; `is_default(&self, &GameOptions) -> bool` checks index `0`; `value_str(&self, &GameOptions) -> Option<&'static str>` returns `None` if an index is out of range.

### `SolverRecipe` (`crates/core/src/solver_models/recipe.rs`)

- `SolverRecipe` is `pub` with private fields (`budget: u64`, `budget_for: BudgetFn`, `covers: CoversFn`, `heavy: HeavyFn`, `search: SearchFn`), `pub const fn budget(&self) -> u64`, `pub fn budget_for(&self, variant_options: GameOptions) -> u64`, `pub fn covers(&self, variant_options: GameOptions) -> bool`, and `pub fn is_heavy(&self, variant_options: GameOptions) -> bool` (each option method expects options already narrowed via `GameOptions::for_variant`).
- `FromStart` and `Model` stay inside `solver_models`; `Start<'a>`, `Hooks`, `Searched` and `Outcome` are `pub(crate)` for `crate::solver`, which starts the search and reads its result. Solver internals never leak into `games/` or outside `oxysol-core`.
- A recipe is made in one of four ways: `complete::<M>(strategy, budget)` for a complete depth-first or best-first search, `best_first_table::<M>(budget)` for a complete best-first search backed by an open-addressed visited table, `probe_then_best_first::<M, PROBE>(budget)` for a depth-first probe followed by best-first (used by Klondike and Yukon Classic/Alaska/Moosehide), and `pruned::<P>(budget)` for a plan that drops positions, whose own failure therefore never proves that a deal is lost (Spider with 2 and 4 suits).
- `Start::options` carries the narrowed `GameOptions` and `Start::stock` carries the state of the stock for the models that need it.
- Each solver family exposes `pub(crate) const fn recipe(...) -> SolverRecipe` in `crates/core/src/solver_models/<family>/mod.rs`. Inside the bound search function the model type is concrete, so the search loop is statically monomorphized with zero dynamic dispatch.

---

## 3. Solver options and heavy searches

All solver extensions for per-game options and memory scheduling are implemented in `crates/core/src/solver_models/recipe.rs`:

- `Start::options: GameOptions` passes the variant-narrowed options into every `FromStart` implementation.
- `SolverRecipe::with_covers(covers)` lets each family state which option combinations its model supports; every solver now accepts all rule options of its own family (`crates/core/src/solver_models/{freecell,golf,spider,tripeaks}/mod.rs` and `crates/core/src/solver_models/klondike/position.rs`).
- `SolverRecipe::with_budget(budget_for)` adjusts the node budget for options (for example Klondike uses `LIMITED_PASSES_BUDGET = 350_000` when `klondike_passes` is `Three` or `One`).
- `SolverRecipe::with_heavy(heavy)` marks searches whose heap can exceed `HEAVY_THRESHOLD_BYTES` (10 MiB) so only one heavy search runs at a time.
- Curated deals remain offered only with each variant's default rules (`crates/tui/src/screens/main_menu/seed_screen.rs`).

---

## 4. How to add a family

P8-80 moved the first eight families this way. Follow these steps in order for a new family (starting from `games/golf/family.rs` or `games/yukon/family.rs` as template):

1. **Pin solver verdicts and node counts when the family's solver is written** *(skip if the family has no solver)*:
   - Check `crates/core/src/solver/tests/api.rs`. Every variant in the family gets a winnable deal with exact node count in `WINNABLE`, **plus** one position after moves (`solve_stoppable` with exact `nodes` and `replays_to_win`) and one bounded run (`solve_report` at a fixed cap yielding `Verdict::Unknown` and `report.nodes == cap`).
   - Measure the numbers against the solver as written, then pin them in `solver/tests/api.rs`.
2. **Write `crates/core/src/games/<family>/family.rs`** and add `mod family;` to `games/<family>/mod.rs`:
   - Implement all six `GameRules` methods for the family's rule-set enum (or single-variant marker struct).
   - State every field of `Facts` explicitly (no `..BASE`).
   - Define the family's options with `OptionDef::bool` or `OptionDef::choice` (default value at index `0`).
   - State the family's solver budget constant here together with a `///` comment explaining the measurement or rationale in words (without decision or card IDs).
3. **Add `FromStart` and `recipe` in `crates/core/src/solver_models/<family>/mod.rs`** *(skip if no solver)*:
   - Expose `pub(crate) mod <family>;` in `crates/core/src/solver_models/mod.rs`.
   - Implement `FromStart for Position` and `pub(crate) const fn recipe(...) -> SolverRecipe`.
4. **Enter the family in `game_list!`**:
   - The search asks `variant.rules().solver()`; there is no arm to switch in `position_search.rs`.
   - Add the rule-set enum (or marker) and one line to `game_list!` in `variant/names.rs`, and an arm to `Variant::rules()` in `game/rules.rs`. The compiler names a missing arm and every exhaustive table that needs the new family.
5. **Verify:** `cargo fmt --all -- --check`, `cargo clippy -p oxysol-core --all-targets -- -D warnings`, `cargo test -p oxysol-core --tests`, `cargo check --workspace --all-targets`, and `cargo xtask lint`. All step-1 pinned node counts must pass untouched.

---

## 5. Reading options from outside `oxysol-core` (P8-77)

`Variant::rules(&self) -> &dyn GameRules` exists since P8-81. Any caller outside core (such as `src/dev_bridge/` and MCP schema generation) uses only public types:

1. **Options of one variant:** `variant.rules().options()` yields `&'static [OptionDef]`. Each entry gives its serialized JSON field name (`opt.name`) and allowed values (`opt.values` / `opt.values.as_strs()`).
2. **Schema type of one option:** match `opt.values`:
   - `OptionValues::Bool` → JSON Schema `{"type": "boolean"}` (`false` = index `0`, `true` = index `1`);
   - `OptionValues::Choices(choices)` → JSON Schema `{"type": "string", "enum": choices}` (default is `choices[0]`).
3. **Unknown option vs. option of another game:** walk `Variant::ALL`, collecting every `opt` from `v.rules().options()` deduplicated by `opt.id` (this also yields all options in Rules tab order). For each incoming `(key, value)` in a `start` / `new_game` request for `variant`:
   - If `key` is not in the global set → **unknown option** error listing known names.
   - If `key` is in the global set but not in `variant.rules().options()` → **option does not belong to this variant** error listing the names in `variant.rules().options()`.
   - Otherwise map `value` to an index (`bool` -> `usize::from(b)` for `Bool`, position in `choices` for `Choices`), reject any other JSON type or string, and require `opt.apply(&mut options, index)` to return `true`.

---

## 6. Interface contracts for P8-83 and P8-84

Core knows no text keys and no screen geometry. The interface joins its tables to core by `GameFamily`, `Variant::rules().key()` and `OptionId`.

### Names by key (`crates/tui/src/game_ui.rs`)

```rust
pub fn variant_label_key(variant: Variant) -> String;   // common.variant.<key>
pub fn family_title_key(family: GameFamily) -> String;  // menu.family.<key>
pub fn rules_name_key(family: GameFamily) -> String;    // rules.game.<key>
```

- They replace `VariantUi::label_key`, the `variant_label_key` of `screens/mod.rs`, `title_key` of `game_select/catalog.rs` and `name_key` of `how_to_play/state.rs`. The callers pass `&key` to `t`; `Heading::title_key` becomes a `Cow`, because the favourites heading keeps a fixed key.
- No locale key is renamed: every offered locale already has these keys for every variant and family.
- The achievements work the same way: every achievement key is `achievements.item.<id>.name` or `achievements.item.<id>.condition`. `ACHIEVEMENT_KEYS` in `events/achievements.rs` goes; the two functions ask `find(id)` and put the key together, so an unknown identifier still gives `None`.
- The test comes first: in every `Locale::offered()` each key put together has a text that is not the key itself, and the names of two variants or two families differ. A missing text shows on screen as its key, and no snapshot in another language would notice.

### `BoardLayout` (`crates/tui/src/layout/mod.rs`, P8-83b)

```rust
pub trait BoardLayout: Sync {
    fn compute(
        &self,
        variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry;
}
```

- Five unit structs, `ColumnsLayout`, `PyramidLayout`, `PeaksLayout`, `FansLayout` and `GridLayout`, wrap `columns::compute`, `pyramid::compute`, `tripeaks::compute`, `fans::compute` and `grid::compute`. `GridLayout` gives Nestor, which has columns, to `columns::compute`.
- `layout` never imports `screens`. `compute_for_scale` takes a `&dyn BoardLayout` in place of its `match` on the family, calls it and clamps the result; its two callers, `board/state.rs` and `board/zoom.rs`, pass `family_ui(variant.family()).board`.
- `compute`, `compute_within` and `compute_with` are called by tests only. They move to the test support.
- The call through the trait happens once for each drawn frame, which costs nothing that can be measured.

### The fanned waste (`crates/tui/src/layout/columns.rs`, P8-83d)

`facts.stock == StockKind::DrawToWaste && facts.draw_count > 1` takes the place of the comparison with Klondike. Only Klondike with three cards meets it today. A test covers that variant with three cards in the waste, and one game that draws one card.

### `FamilyUi` (`crates/tui/src/game_ui.rs`, P8-83c)

```rust
pub struct FamilyUi {
    pub popular: bool,
    pub board: &'static dyn BoardLayout,
    pub page: &'static Page,
}

pub fn family_ui(family: GameFamily) -> &'static FamilyUi { /* exhaustive match on GameFamily */ }
```

| Family | `popular` | `board` |
|---|---|---|
| Klondike, Spider, FreeCell | yes | columns |
| Pyramid | yes | pyramid |
| Yukon, Scorpion, Golf, Canfield | no | columns |
| TriPeaks | no | peaks |
| La Belle Lucie | no | fans |
| Monte Carlo | no | grid (Nestor: columns) |

`page` is the rules page of the family in `crates/tui/src/game_ui/pages/data.rs`. The table replaces `is_popular` in `game_select/catalog.rs`, the `match` of `layout/mod.rs` and `page()` in `crates/tui/src/game_ui/pages.rs`.

### `OptionUi` (`crates/tui/src/game_ui/option_ui.rs`, P8-84a)

```rust
pub struct OptionUi {
    pub label_key: &'static str,
    pub description_key: &'static str,
    /// One key per value in `OptionDef::values.as_strs()`, default at index 0.
    pub value_keys: &'static [&'static str],
    /// Header badge key per value (`None` at index 0 for the default).
    pub header_keys: &'static [Option<&'static str>],
}

pub const fn option_ui(id: OptionId) -> &'static OptionUi { /* exhaustive match on OptionId */ }
```

| Option | Saved name (`values`, default first) | Row (`settings.row.*`, `settings.desc.*`) | Values (`settings.game_option.*`) | Header (`board.header.option.*`) |
|---|---|---|---|---|
| `KlondikePasses` | `klondike_passes` (`"unlimited"`, `"three"`, `"one"`) | `klondike_passes` | `passes_unlimited`, `passes_three`, `passes_one` | –, `passes_three`, `passes_one` |
| `KlondikeAnyEmpty` | `klondike_any_empty` (`false`, `true`) | `klondike_empty_column` | `king_only`, `any_card` | –, `any_empty` |
| `SpiderDealEmpty` | `spider_deal_empty` (`false`, `true`) | `spider_deal` | `columns_filled`, `any_time` | –, `spider_deal` |
| `FreeCellCells` | `freecell_cells` (`"four"`, `"three"`, `"two"`, `"one"`) | `freecell_cells` | `cells_four`, `cells_three`, `cells_two`, `cells_one` | –, `freecell_cells_three`, `freecell_cells_two`, `freecell_cells_one` |
| `GolfWrap` | `golf_wrap` (`false`, `true`) | `golf_wrap` | `not_adjacent`, `adjacent` | –, `golf_wrap` |
| `GolfKingStops` | `golf_king_stops` (`false`, `true`) | `golf_king_stops` | `queen_follows`, `nothing_follows` | –, `golf_king_stops` |
| `TriPeaksNoWrap` | `tripeaks_no_wrap` (`false`, `true`) | `tripeaks_wrap` | `adjacent`, `not_adjacent` | –, `tripeaks_no_wrap` |
| `CanfieldDrawOne` | `canfield_draw_one` (`false`, `true`) | `canfield_draw_one` | `draw_three`, `draw_one` | –, `canfield_draw_one` |
| `CanfieldPartialMove` | `canfield_partial_move` (`false`, `true`) | `canfield_partial_move` | `whole_column`, `partial_column` | –, `canfield_partial_move` |
| `BelleLucieMerci` | `belle_lucie_merci` (`false`, `true`) | `belle_lucie_merci` | `merci_off`, `merci_on` | –, `belle_lucie_merci` |
| `MonteCarloAutoClose` | `monte_carlo_auto_close` (`false`, `true`) | `monte_carlo_auto_close` | `gaps_manual`, `gaps_auto` | –, `monte_carlo_auto_close` |
| `NestorReserveRow` | `nestor_reserve_row` (`false`, `true`) | `nestor_reserve_row` | `reserve_all_open`, `reserve_last_only` | –, `nestor_reserve_row` |

### Settings and header from the definitions (P8-84b and c)

- `Field::GameOption(OptionId)` takes the place of `GameOptionField`, which goes together with its lists of values.
- The rows of the Rules tab are the definitions of all games in the order of `Variant::ALL`, each option once.
- The next value is `(index + 1) % count` and the previous one `(index + count - 1) % count`, applied with `OptionDef::apply`. The order of the definitions is the order the tab steps through today.
- The header asks the options of the variant on the table and shows `header_keys[index]` when there is one, so an option of another game can never appear.

### What a snapshot does not show

- A wrong order in `value_keys` or `header_keys` compiles and passes the snapshots of the default settings. A test checks the text of every value, not only of the default.
- The snapshots of a fresh deal have an empty waste, so they say nothing about the fan.
- One variant of each family is looked at on the real board at 100 × 30 and 160 × 50 (`--dev-bridge`).

---

## 7. Worked examples

### Add a variant to an existing family (e.g. a new Yukon variant)

1. Add the enum variant to `YukonRules` and to `[...]` in `game_list!` (`crates/core/src/variant/names.rs`). Omitting it from `game_list!` fails to compile (`E0004`).
2. Add its `Plan` arm in `crates/core/src/games/yukon/family.rs` (key, aliases, deal, budget) and its arm of `YukonRules::build` in `crates/core/src/variant/parameters.rs` (building rule).
3. Add its `VariantUi` arm in `crates/tui/src/game_ui/variant_ui.rs`, its `common.variant.<key>` text in `locales/*/common.toml`, and regenerate `crates/core/src/curated/table.rs` if it has a solver.

### Add a new family without a solver (e.g. La Belle Lucie)

1. Add the rule-set enum (or marker) and one line to `game_list!` in `crates/core/src/variant/names.rs`, and an arm to `Variant::rules()` in `crates/core/src/game/rules.rs`.
2. Create `crates/core/src/games/<family>/{mod,rules,moves,family}.rs` (with `solver()` returning `None`) and declare `pub(crate) mod <family>;` in `crates/core/src/games/mod.rs`.
3. Follow compiler errors into the exhaustive tables: `family_ui` (`crates/tui/src/game_ui.rs`), `variant_ui` (`crates/tui/src/game_ui/variant_ui.rs`), the rules page (`crates/tui/src/game_ui/pages/data.rs`), the export rules text (`src/snapshot/rules.rs`), and the locale files (`common.toml`, `menu.toml`, `rules.toml`, `achievements.toml`).

---

## 8. Review checklist

Every item can be answered **yes** or **no** from the diff alone:

1. Are verdicts and exact node counts (winnable, after moves, bounded run) pinned in `solver/tests/api.rs` when the family's solver was written, and do they pass untouched?
2. Does `games/<family>/family.rs` implement all six `GameRules` methods with no `..BASE` shortcut in `Facts`?
3. Does `facts()` derive `stock` / `waste_moves` / `draw_count` from the deal plan where variants differ only by deal (no second `has_stock` table)?
4. Does every option use `OptionDef::bool` or `OptionDef::choice`, with the default value at index `0`, and return `false` without mutating on an out-of-range index?
5. Does every solver budget constant in `family.rs` carry a `///` comment stating its measurement or rationale in words (without decision or card IDs)?
6. Is `FromStart` + `pub(crate) const fn recipe(...) -> SolverRecipe` placed in `solver_models/<family>/mod.rs` (keeping `Model` inside `crate::solver_models`, and `Hooks`, `Searched` and `Start` out of `games/`)?
7. Does the family reach the solver only through `Variant::rules().solver()` (entered in `game_list!`), with no arm to switch in `position_search.rs`?
8. Are there zero comments inside function bodies, zero `unwrap`/`expect`/`panic` outside tests, zero unjustified `#[allow]` attributes, zero `_` arms on project enums, and zero production files above 300 code lines?
9. Are all `family.rs` doc comments and neighboring module docs (such as `games/<family>/mod.rs`) free of stale references to deleted tables?
10. Does `oxysol-core` remain free of locale keys, terminal types, clocks and I/O?
11. Do `cargo fmt --all -- --check`, `cargo clippy -p oxysol-core --all-targets -- -D warnings`, `cargo test -p oxysol-core --tests`, `cargo check --workspace --all-targets` and `cargo xtask lint` all pass?
