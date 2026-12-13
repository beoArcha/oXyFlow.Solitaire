# Game rules, variants, options and solver recipes

Guide and review checklist for cards P8-79 to P8-85 (decisions [T-88](decisions.md) and [T-89](decisions.md), from the analysis in [`game-catalog-review.md`](game-catalog-review.md)).

## Abstract

One macro (`game_list!`) names every solitaire family and variant once. Each family describes itself in its own `family.rs` by implementing `GameRules` without default methods: its family, stable key, explicit domain `Facts`, per-game `OptionDef`s, deal entry point and `SolverRecipe`. The solver engine stays universal while each family supplies its own model, budget and strategy. Presentation stays in `oxysol-tui` behind `BoardLayout`, `FamilyUi` and `OptionUi`, meeting the core only through `GameFamily`, `Variant::rules().key()` and `OptionId`. Three adjustments to section 13 of `game-catalog-review.md` are recorded in decision [T-89](decisions.md).

## Contents

- [1. File tree after P8-79 to P8-85](#1-file-tree-after-p8-79-to-p8-85)
- [2. Core contracts (`GameRules`, `OptionDef`, `SolverRecipe`)](#2-core-contracts-gamerules-optiondef-solverrecipe)
- [3. Future `SolverRecipe` and `Start` extensions](#3-future-solverrecipe-and-start-extensions)
- [4. How to move one family in P8-80](#4-how-to-move-one-family-in-p8-80)
- [5. Reading options from outside `oxysol-core` (P8-77)](#5-reading-options-from-outside-oxysol-core-p8-77)
- [6. Interface contracts for P8-83 and P8-84](#6-interface-contracts-for-p8-83-and-p8-84)
- [7. Worked examples](#7-worked-examples)
- [8. Review checklist](#8-review-checklist)

---

## 1. File tree after P8-79 to P8-85

```text
crates/core/src/
  game.rs                      re-exports, StockStatus, Game trait, deal, deal_with
  game/
    names.rs                   rule-set enums, game_list! (GameFamily, Variant, ALL, family, rules, VariantWire), legacy "free_cell"
    options.rs                 FreeCellCells, StockPasses, GameOptions, OptionId, OptionValues, OptionDef
    rules.rs                   PyramidKind, Facts, GameRules
    variant_spec.rs            SINGLE_DECK_SIZE, DOUBLE_DECK_SIZE, StockKind, FoundationOrder, VariantSpec (built from rules())
    catalog.rs                 Catalog value walking families/variants/options (P8-85)
    tests.rs                   saved-text pins (Variant, GameOptions, legacy "free_cell") and deal invariants
    variant_spec_tests.rs      second-opinion tests of VariantSpec against fresh deals and rules
  games/<family>/
    family.rs                  GameRules impl, Plan/budget constants, family OptionDef constants
    setup.rs                   deal grids / rule parameters shared by the family (Yukon, Scorpion, FreeCell)
    mod.rs rules.rs moves.rs   game state and move rules (reads only its own options)
  solver/
    mod.rs                     public solver API (delegates to Variant::rules().solver())
    recipe.rs                  Start, FromStart, PrunedPlan, SolverRecipe
    <family>/mod.rs            Model impl, FromStart impl, pub(crate) const fn recipe(...) -> SolverRecipe

crates/tui/src/
  layout/mod.rs                BoardLayout trait + ColumnsLayout, PyramidLayout, PeaksLayout (P8-83)
  screens/game_ui.rs           FamilyUi, family_ui(GameFamily), OptionUi, option_ui(OptionId) (P8-83, P8-84)
  screens/variant_ui.rs        variant_ui(Variant): difficulty, hint, goal, slow_to_prove (names derived by key in P8-83)
```

**What belongs where:**

- **Core (`oxysol-core`):** names, domain facts, option definitions and serialization names, dealing, move rules, solver recipes and budgets, achievement rules. Never locale keys, colours, terminal types, clocks or files.
- **Interface (`oxysol-tui`):** `BoardLayout`, `FamilyUi`, `OptionUi`, `variant_ui`, localization prefixes (`common.variant.<key>`, `menu.family.<key>`, `rules.game.<key>`). Never game rules or copies of `GameFamily` / `OptionId`.
- **Allowed `match` sites on `Variant`, `GameFamily` or rule-set enums in `crates/core/src`:**
  1. `game/names.rs` (`game_list!` expansion and the legacy `"free_cell"` shim);
  2. `games/<family>/family.rs` (one family matching on its own rule-set enum);
  3. `games/<family>/**` and `solver/<family>/**` (matching on that family's own rule-set enum, or `Variant::<Family>(rules)` in `FromStart`);
  4. Test second-opinion tables (`game/tests.rs`, `game/variant_spec_tests.rs`, `solver/tests/{models,contract,api}.rs`, `tests/solver_memory.rs`, `tests/flows/golden.rs`, `tests/playout/`).

---

## 2. Core contracts (`GameRules`, `OptionDef`, `SolverRecipe`)

### `GameRules` and `Facts` (`crates/core/src/game/rules.rs`)

`GameRules` has **no default methods**: every variant must answer all six questions. `Facts` has **no `..BASE` structs**: every field is written explicitly in `facts()`.

| Method | Meaning |
|---|---|
| `family(&self) -> GameFamily` | Top-level family owning this variant. |
| `key(&self) -> &'static str` | Stable snake_case identifier (`"yukon_russian"`, `"golf"`). Used for saves, counters, exports and localization suffixes (`common.variant.<key>`). |
| `facts(&self) -> Facts` | Explicit domain facts: `aliases`, `deck_size`, `stock`, `draw_count` (`0` for `StockKind::None`, `1`/`3` for draw-to-waste, row size for deal-rows), `has_reserve`, `waste_moves`, `runs`, `pair_removal`, `foundation`, `pyramid` (`PyramidKind::{None, Pyramid, Peak}`). |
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

### `SolverRecipe` (`crates/core/src/solver/recipe.rs`)

- `SolverRecipe` is `pub` with private fields (`budget: u64`, `search: SearchFn`), `pub const fn budget(&self) -> u64`, and `pub fn covers(&self, variant_options: GameOptions) -> bool` (expects options already narrowed via `GameOptions::for_variant`).
- `Start<'a>` and `FromStart` stay `pub(in crate::solver)`: solver internals never leak into `games/` or outside `oxysol-core`.
- Each solver family exposes `pub(crate) const fn recipe(...) -> SolverRecipe` in `crates/core/src/solver/<family>/mod.rs`. Inside the bound search function the model type is concrete, so the search loop is statically monomorphized with zero dynamic dispatch.

---

## 3. Future `SolverRecipe` and `Start` extensions

Add each extension only in the card that first calls it (so Clippy `-D warnings` stays clean with no `#[allow]`):

| Card | File | Addition |
|---|---|---|
| **P8-80b** (Pyramid) | `crates/core/src/solver/recipe.rs` | Add `pub stock: Option<StockStatus>` to `Start<'a>` (passed from `position_search.rs::run_recipe`). |
| **P8-80e** (Klondike `[large]`) | `crates/core/src/solver/recipe.rs` | Add `run_from_start` and `SolverRecipe::custom`: |
| **P8-80f** (Spider `[large]`) | `crates/core/src/solver/recipe.rs` | Add `PrunedPlan` and `SolverRecipe::pruned`: |
| **P7-13** (solver options) | `crates/core/src/solver/recipe.rs` | Add `pub options: GameOptions` to `Start<'a>`, a `covers: fn(GameOptions) -> bool` field to `SolverRecipe`, and `SolverRecipe::with_covers`: |

```rust
// P8-80e (Klondike): legacy multi-stage search until O-137 turns it into a shared plan
pub(in crate::solver) fn run_from_start<M: FromStart>(
    start: &Start<'_>,
    budget: u64,
    hooks: Hooks<'_>,
    search: impl FnOnce(&M, u64, Hooks<'_>) -> Searched,
) -> Searched {
    match M::from_start(start) {
        Some(position) => search(&position, budget, hooks),
        None => unknown(),
    }
}

impl SolverRecipe {
    pub(in crate::solver) const fn custom(budget: u64, search: SearchFn) -> Self {
        Self { budget, search }
    }
}

// P8-80f (Spider 2 and 4 suits): preserves P8-60's compile-time PrunedSearched guarantee
pub(in crate::solver) trait PrunedPlan {
    type Model: FromStart;
    fn run(root: &Self::Model, prefix: &[Move], budget: u64, hooks: Hooks<'_>) -> PrunedSearched;
}

impl SolverRecipe {
    pub(in crate::solver) const fn pruned<P: PrunedPlan>(budget: u64) -> Self;
}

// P7-13 (solver for GameOptions): widens covers per family from default-only
impl SolverRecipe {
    pub(in crate::solver) const fn with_covers(
        self,
        covers: fn(GameOptions) -> bool,
    ) -> Self;
}
```

---

## 4. How to move one family in P8-80

Follow these steps in order for each family (one commit per family, starting from `games/golf/family.rs` or `games/yukon/family.rs` as template):

1. **Pin solver verdicts and node counts first** *(skip if the family has no solver)*:
   - Check `crates/core/src/solver/tests/api.rs`. Every variant in the family must already have a winnable deal with exact node count in `WINNABLE`, **plus** one position after moves (`solve_stoppable` with exact `nodes` and `replays_to_win`) and one bounded run (`solve_report` at a fixed cap yielding `Verdict::Unknown` and `report.nodes == cap`).
   - Measure the missing numbers against today's code **before** changing `position_search.rs`, then pin them in `solver/tests/api.rs`.
2. **Write `crates/core/src/games/<family>/family.rs`** and add `mod family;` to `games/<family>/mod.rs`:
   - Implement all six `GameRules` methods for the family's rule-set enum (or single-variant marker struct).
   - State every field of `Facts` explicitly (no `..BASE`).
   - Define the family's options with `OptionDef::bool` or `OptionDef::choice` (default value at index `0`).
   - Move the family's solver budget constant(s) here together with the measurement/decision reason comment (`T-29`, `T-52`, etc.).
3. **Add `FromStart` and `recipe` in `crates/core/src/solver/<family>/mod.rs`** *(skip if no solver)*:
   - Expose `pub(crate) mod <family>;` in `crates/core/src/solver/mod.rs`.
   - Implement `FromStart for Position` and `pub(crate) const fn recipe(...) -> SolverRecipe`.
4. **Switch only this family's arm in `crates/core/src/solver/position_search.rs`**:
   - Replace the family's arm with `run_recipe(...)` and remove the now-unused `use crate::solver::<family>` import.
5. **Register the family in `crates/core/src/game/rules_comparison_tests.rs`**:
   - Add the `GameFamily` to `MOVED_FAMILIES`.
   - Move its arm in `moved_rules` from `None` to `Some(rules)` (or `Some(&TriPeaksRules)`).
6. **Delete family-local duplicates only**:
   - Remove redundant matches inside `games/<family>/` that `Plan` now owns (e.g. Scorpion's duplicate `EmptyColumn` and `has_stock`).
   - Do **not** remove `variant_spec.rs`, `GameOptions::for_variant`, `deal_with` or `solver::default_budget` — P8-81 switched those over to `Variant::rules()` and deleted the hand-written tables behind them; the wrappers stay.
7. **Verify:** `cargo fmt --all -- --check`, `cargo clippy -p oxysol-core --all-targets -- -D warnings`, `cargo test -p oxysol-core --tests`, `cargo check --workspace --all-targets`, and `cargo xtask lint`. All step-1 pinned node counts must pass untouched.

### Special notes per family in P8-80

| Step | Family | What is special |
|---|---|---|
| **a** | **TriPeaks** | Twin of Golf: marker `TriPeaksRules`, one bool option `OptionId::TriPeaksNoWrap` (`"tripeaks_no_wrap"`), `aliases: &["tripeaks"]`, `pyramid: PyramidKind::Peak`, depth-first budget `600_000` (T-52, lowered in P6-16). |
| **b** | **Pyramid** | Two rule sets (`Relaxed`, `Classic`), no options, `pair_removal: true`, `foundation: FoundationOrder::PairsToThirteen`, `pyramid: PyramidKind::Pyramid`, `waste_moves: true`, `runs: false`, depth-first budget `500_000` (T-29). **Needs `recycles_left`**: add `pub stock: Option<StockStatus>` to `Start<'a>` in `solver/recipe.rs` and pass `stock_status` into `run_recipe` in `position_search.rs`. |
| **c** | **Scorpion** | Three rule sets (`Classic`, `Wasp`, `ThreeBlindMice`), **no solver** (`solver()` returns `None`; skip steps 1, 3 and 4). Derive `has_stock` from `plan.deal.stock > 0` (`ThreeBlindMice`: `StockKind::None`, `draw_count: 0`, `has_reserve: true`; `Classic`/`Wasp`: `StockKind::DealRows`, `draw_count: 3`, `has_reserve: false`). Delete `games/scorpion/setup.rs`'s duplicate `EmptyColumn` and reuse `crate::rules::EmptyColumn`. |
| **d** | **FreeCell** | Four rule sets (`Classic`, `BakersGame`, `EightOff`, `SeahavenTowers`), `Strategy::BestFirst` (`100_000`, T-29 / P7-10 / P7-11), `FromStart` reads cell count via `Position::cells_in_piles(start.piles)`. Multi-choice `OptionDef::choice` for `OptionId::FreeCellCells` (`"freecell_cells"`, `&["four", "three", "two", "one"]` — default first!) returned **only** by `Classic` and `BakersGame`; `EightOff` and `SeahavenTowers` return `&[]`. |
| **e** | **Klondike `[large]`** | Two rule sets (`DrawCount::One`, `Three`), `draw_count` is `1` or `3`, two options: `OptionDef::choice` for `OptionId::KlondikePasses` (`"klondike_passes"`, `&["unlimited", "three", "one"]`) and `OptionDef::bool` for `OptionId::KlondikeAnyEmpty` (`"klondike_any_empty"`). Budget `100_000` (T-29, P7-55). Add `run_from_start` and `SolverRecipe::custom` to `solver/recipe.rs` so Klondike keeps `klondike::search` until O-137. |
| **f** | **Spider `[large]`** | Three rule sets (`SuitCount::One`, `Two`, `Four`), `deck_size: DOUBLE_DECK_SIZE`, `stock: StockKind::DealRows`, `draw_count: 10`, `foundation: FoundationOrder::KingDown`, one bool option `OptionId::SpiderDealEmpty` (`"spider_deal_empty"`). Add `PrunedPlan` and `SolverRecipe::pruned` to `solver/recipe.rs`. `solver::spider::recipe(suits, budget)` uses `complete(Strategy::DepthFirst, 60_000)` for `One` and `pruned::<MultiPlan>(150_000)` for `Two | Four` (T-29, P5-05, P7-58). |

---

## 5. Reading options from outside `oxysol-core` (P8-77)

`Variant::rules(&self) -> &dyn GameRules` exists since P8-81. Any caller outside core (such as `src/dev_bridge/` and MCP schema generation) uses only public types:

1. **Options of one variant:** `variant.rules().options()` yields `&'static [OptionDef]`. Each entry gives its serialized JSON field name (`opt.name`) and allowed values (`opt.values` / `opt.values.as_strs()`).
2. **Schema type of one option:** match `opt.values`:
   - `OptionValues::Bool` → JSON Schema `{"type": "boolean"}` (`false` = index `0`, `true` = index `1`);
   - `OptionValues::Choices(choices)` → JSON Schema `{"type": "string", "enum": choices}` (default is `choices[0]`).
3. **Unknown option vs. option of another game:** walk `Variant::ALL`, collecting every `opt` from `v.rules().options()` deduplicated by `opt.id` (this also yields all options in Gameplay tab order). For each incoming `(key, value)` in a `start` / `new_game` request for `variant`:
   - If `key` is not in the global set → **unknown option** error listing known names.
   - If `key` is in the global set but not in `variant.rules().options()` → **option does not belong to this variant** error listing the names in `variant.rules().options()`.
   - Otherwise map `value` to an index (`bool` -> `usize::from(b)` for `Bool`, position in `choices` for `Choices`), reject any other JSON type or string, and require `opt.apply(&mut options, index)` to return `true`.

---

## 6. Interface contracts for P8-83 and P8-84

Core knows no text keys and no screen geometry. The interface joins its tables to core by `GameFamily`, `Variant::rules().key()` and `OptionId`.

### `BoardLayout` (`crates/tui/src/layout/mod.rs`, P8-83b)

```rust
pub trait BoardLayout: Sync {
    fn compute(
        &self,
        variant: Variant,
        piles: &[PileSnapshot],
        area: Rect,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry;
}
```

Three unit-struct implementations (`ColumnsLayout`, `PyramidLayout`, `PeaksLayout`) wrap today's `columns::compute`, `pyramid::compute` and `tripeaks::compute`. `columns::compute` checks `facts.stock == StockKind::DrawToWaste && facts.draw_count > 1` for the fanned waste instead of naming Klondike.

### `FamilyUi` and `OptionUi` (`crates/tui/src/screens/game_ui.rs`, P8-83c and P8-84a)

```rust
pub struct FamilyUi {
    pub popular: bool,
    pub board: &'static dyn BoardLayout,
    pub page: &'static Page,
    pub achievement_keys: (&'static str, &'static str),
}

pub fn family_ui(family: GameFamily) -> &'static FamilyUi { /* exhaustive match on GameFamily */ }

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

Variant and family display names are built from their stable keys (`common.variant.<key>`, `menu.family.<key>`, `rules.game.<key>`), guarded by a test checking every constructed key exists in every offered locale (P8-83a). A test checks that every `OptionDef` has `value_keys.len() == header_keys.len() == def.values.as_strs().len()` (P8-84a).

---

## 7. Worked examples

### Add a variant to an existing family (e.g. a new Yukon variant)

1. Add the enum variant to `YukonRules` and to `[...]` in `game_list!` (`crates/core/src/game/names.rs`). Omitting it from `game_list!` fails to compile (`E0004`).
2. Add its `Plan` arm in `crates/core/src/games/yukon/family.rs` (key, aliases, build rule, deal, budget).
3. Add its `VariantUi` arm in `crates/tui/src/screens/variant_ui.rs`, its `common.variant.<key>` text in `locales/*/common.toml`, and regenerate `crates/core/src/curated/table.rs` if it has a solver.

### Add a new family without a solver (e.g. Canfield)

1. Add the rule-set enum (or marker) and one line to `game_list!` in `crates/core/src/game/names.rs`.
2. Create `crates/core/src/games/<family>/{mod,rules,moves,family}.rs` (with `solver()` returning `None`) and declare `pub(crate) mod <family>;` in `crates/core/src/games/mod.rs`.
3. Follow compiler errors into the exhaustive tables: `family_ui` (`crates/tui/src/screens/game_ui.rs`), `variant_ui` (`crates/tui/src/screens/variant_ui.rs`), the rules page (`how_to_play/pages/data.rs`), the export rules text (`src/snapshot/rules.rs`), and the locale files (`common.toml`, `menu.toml`, `rules.toml`, `achievements.toml`).

---

## 8. Review checklist

Every item can be answered **yes** or **no** from the diff alone:

1. Are verdicts and exact node counts (winnable, after moves, bounded run) pinned in `solver/tests/api.rs` before the family's arm in `position_search.rs` changes, and do they pass untouched?
2. Does `games/<family>/family.rs` implement all six `GameRules` methods with no `..BASE` shortcut in `Facts`?
3. Does `facts()` derive `stock` / `waste_moves` / `draw_count` from the deal plan where variants differ only by deal (no second `has_stock` table)?
4. Does every option use `OptionDef::bool` or `OptionDef::choice`, with the default value at index `0`, and return `false` without mutating on an out-of-range index?
5. Does every solver budget constant in `family.rs` carry a `///` comment stating its measurement or decision rationale?
6. Is `FromStart` + `pub(crate) const fn recipe(...) -> SolverRecipe` placed in `solver/<family>/mod.rs` (keeping `Model`, `Hooks`, `Searched` and `Start` inside `crate::solver`)?
7. Does `position_search.rs` switch only the moved family's arm to `run_recipe` and drop its unused solver module import?
8. Is the family added to both `MOVED_FAMILIES` and `moved_rules` in `game/rules_comparison_tests.rs`?
9. Are there zero comments inside function bodies, zero `unwrap`/`expect`/`panic` outside tests, zero `#[allow]` attributes, zero `_` arms on project enums, and zero production files above 300 code lines?
10. Are all `family.rs` doc comments and neighboring module docs (such as `games/<family>/mod.rs`) free of stale references to moved tables?
11. Does `oxysol-core` remain free of locale keys, terminal types, clocks and I/O?
12. Do `cargo fmt --all -- --check`, `cargo clippy -p oxysol-core --all-targets -- -D warnings`, `cargo test -p oxysol-core --tests`, `cargo check --workspace --all-targets` and `cargo xtask lint` all pass?
