# Phase 7 (0.6) — Hungarian cards, Scorpion and the FreeCell family

Goal: the third new card style after phase 4 (Hungarian suits), the next new games (Scorpion, Wasp, Three Blind Mice and the
FreeCell family), and what a test release of the full game needs; alongside, the interface cards moved from phase 6.
Version 0.6.x; closing it raised the version to 0.7.0.

Exit criteria:

- P7-04, P7-05 and P7-57 are DONE, each with its rules confirmed by Opus and its names checked against a cited source;
- the screenshot renderer and batch runner P7-06 to P7-09 are DONE (decision T-43);
- the FreeCell family, P7-10 and P7-11, is DONE, after the packed words of P7-56 (decision T-69), with the game
  families and variant descriptors P7-59 and P7-60 between them (decision T-72);
- the memory of the Spider search, P7-58, is DONE (decisions T-60 and T-69);
- the cards moved from phase 8 (see "Moved from phase 8") are DONE (decision T-69);
- the SOLID findings with a present or latent bug, P7-62, P7-64 and P7-65, are DONE (decision T-73).

The other cards moved from phase 6 are not exit criteria. The achievements O-121, O-158 and O-159 (decision T-71)
run alongside after P8-57. The layout linter P8-06 went back to
phase 8 (T-69).

Order of work: the section "The test release first" below (decision T-69).

## Finishing the phase: state and agreements (2026-12-08)

This section is the hand-over for the orchestrator that finishes phase 7. It holds everything agreed so far that is not
already in a card; the cards and `docs/tech/decisions.md` stay the contract.

**State.** Done since 2026-12-07: P7-10, O-121, O-158, P7-59, P7-60, P7-61, P7-62 and P7-64 (#429), then P7-11 (#433),
P7-65 (#434), P7-69 (#435), P7-63 (#436), P7-66 (#437), P7-68 (#438) and P7-67 (#439). Every exit criterion is done.
Nothing runs. Not exit criteria, still planned in this phase: O-159, P7-70 and P7-71.
On 2026-12-09 (decision T-75) the QA before the release added the gate cards P7-75 (site and documents) and P7-76
(16-color contrast, Dutch and German guide labels); they run before the version bump to 0.7.

**Gate (2026-12-09).** P7-75 (#452) and P7-76 (#453) are done; every card of the phase is done (108). Version 0.7.0
(#454), then the 0.7.0 test release from `release` with the site redeployed by `release.yml`.

**Order.**

1. P7-70 (T-73; P7-63 and P7-68, which share `app/*` with it, are done).
2. O-159 after P7-70: both touch `app/event.rs` and `app/menu_cues.rs`, so they run one after another, and O-159 adds
   its screen to the one-owner-per-screen structure of P7-70. Its main-menu entry is one row of `main_menu/items.rs`
   (P7-68).
3. P7-71 last, after all of them.
4. The phase gate checks only the exit criteria above, which are all done, so it can run now and does not wait for 1-3;
   then the 0.7 test release.

**Agreements per card.**

- **P7-65 (done, #434):** owner, 2026-12-08, after the analysis: the stock action is "Turn stock" in every state,
  including when the key turns the waste over (option B; the card's sentence about keeping "Turn waste over" for the
  recycle is overruled), so the `recycle` label is gone from all nine locales; each surface keeps its casing (panel
  "Turn stock", `Do:` and the guide lower case). The text below is the state before the work.
- **P7-65 (history):** the owner decisions are in the card (waste rule from `variant.spec().waste_moves`, "Turn stock" everywhere,
  four extra files). Step a (analysis) is already done in the stopped run of 2026-12-07; its findings: Golf and TriPeaks
  list a dead `e` entry because `needs_missing_pile` checks that a waste pile exists, not that cards can leave it; "Turn
  waste over" is shown in single-pass games; `Select` and `Stock` give different reasons on an empty stock; `_` arms in
  `panel_key`, `same_move`, `guide/keys.rs` and `widgets/pile.rs`. P7-60 left Golf's `Do:` row offering "+/-: change run
  size" (`screens/board/guidance.rs`); P7-65 removes it with the table.
- **P7-11 (done, #433):** solver, seeds 0-49, budget 100 000: Eight Off 100 % winnable, Seahaven Towers 80 % winnable,
  18 % unwinnable, 2 % unknown (T-29). The solver reads the column count, the cell counts and the king-only empty column
  from `FreeCellRules`, so the rules live once. The text below is the brief it ran with.
- **P7-11 (history):** implementer Hydrogen (not DeepSeek Flash: the FreeCell solver model must cover 8 cells and Seahaven's
  same-suit building with kings only on empty columns; a capacity that is too small prunes winnable deals). Reuse
  `freecell_run_capacity` of P7-10 and the P7-56 codec. Solver measurements run alone: the implementer stops with
  `READY TO MEASURE`, the other lane pauses, then measures seeds 0-49 in a release build and writes the table into the PR
  and into T-29.
- **P7-64:** `q` asks and quits from every screen; while a text field has the focus it types the letter (owner,
  2026-12-07).
- **P7-71, sites left by the earlier cards** (from their reviews, each in its PR): `_` on `Action` in
  `Dir::from_action` (`screens/board/cursor.rs`, P7-66); two `_` arms on `Screen`/`Modal` in `app/menu_cues.rs` (P7-63,
  P7-68); whether the menu-cue dialog identity moves onto `Modal` (P7-63). Outside the TUI, for a later core card: a
  private `is_pyramid` duplicate in `crates/core/src/games/pyramid/moves.rs` (P7-66).
- **P7-67 (done, #439):** with Quick move off, the Possible moves panel now hides the waste row instead of listing it
  inactive, like the `Do:` row, the guide and Help (O-117: "its hints disappear"). `Drawn` holds the layout and its
  inputs, made in `draw`; the optional grouping of the carried state was not done.
- **P7-68 (done, #438):** its card's Files line names `app/menu_cues/**`, but the file is `app/menu_cues.rs`, and
  `app/snapshot.rs` was needed for passing data. Open, not blocking: whether `GameSelect::purpose()` stays `pub`.
- **P7-71:** replaces the source-scanning test `tui_production_code_has_no_wildcard_arms_on_variant_or_game_family`
  (`screens/variant_ui.rs`, P7-60) with a `syn`-based rule in `cargo xtask lint`, which reads the matched expression and
  so has no false positives.
- **T-73 cards (P7-61 to P7-71):** one card, one pull request, steps a to f; implementer Hydrogen or DeepSeek Flash,
  reviewer Opus or Neon. `_` stays only for open domains (`KeyCode`, characters, numbers, external enums).

**How the work runs.**

- Models: OpenCode Go only for DeepSeek Flash; medium and hard cards go to Gemini 4 Hydrogen (high), each in its own
  worktree; Gemini 4 Neon for solver cards, analyses and reviews. Antigravity work is reviewed by Claude, Claude work by
  Antigravity.
- A brief names the card, the start commands, the files (extra files in `crates/tui` only for visibility or passing data,
  named in the report; `crates/core`, `src/` or a new dependency means stop and ask), the files other running agents
  touch, the rules of `AGENTS.md`, and ends with `preflight`, `check --quick` in the foreground and a PR without
  auto-merge.
- Parallel cards that share files (for example `app/event.rs`) each keep to their own part; whoever merges later merges
  `origin/main` into the branch. Large conflicts go back to the author, who knows both sides.
- Merge: a PR that is behind gets `origin/main` merged locally and pushed, never GitHub's "Update branch" (its commit can
  block on the unattributed-changes rule); then `gh pr merge N --squash --auto --match-head-commit <SHA>`.
- `docs/task_list/README.md` is updated in batches by the orchestrator, never in a card PR.

**Pitfalls seen in this phase.**

- Tests that capture `tracing` output must not depend on callsite interest cached by parallel tests: run the scenario
  once to register the callsites, call `tracing::callsite::rebuild_interest_cache()`, then measure (O-158).
- A core type change (P7-10 made `Variant::FreeCell` a tuple variant) breaks tests in open PRs that merge later: run the
  check again after merging `origin/main`.
- `cargo xtask check --quick` takes 10 minutes or more while other agents build; run it in the foreground or wait for the
  background run, never end a turn while it runs.
- Files are CRLF; scripts that rewrite them keep the line endings.
- Codacy is not a required check. Its Semgrep rule `hard-coded-tokens` flags theme `Token::…` names as secrets (P7-69,
  `theme/vision.rs`); mark it a false positive in Codacy, do not change the code.
- A pause for a solver measurement reaches a delegated agent only as a message: ask each running agent to end its turn
  with `PAUSED`, give the go-ahead after all have answered, and resume them after the measurement.
- CI also runs `cargo clippy --no-default-features -p oxysol --all-targets -- -D warnings`, which `check --quick` does
  not: an item used only by tests or the `dev` feature is dead code there (P7-63); gate it with
  `#[cfg(any(test, feature = "dev"))]` and run that command before the push.


## The test release first (2026-12-05)

Owner, 2026-12-05, decision T-69: phase 7 ends with a test release of the full game, so it keeps what that release needs.
The solver speed-ups, the hint cards and O-119 moved to phase 8, where a faster computer takes them. The small cards of
phase 8 that make the checks faster or fix faults a tester meets came here.

| Lane | In this order | Why |
|---|---|---|
| A, the critical path | P7-56 → P7-10 → P7-59 → P7-60 → P7-11 | Eight Off and Seahaven Towers do not fit the FreeCell position of today; the 192-bit word of P7-56 holds them; P7-59 and P7-60 (T-72) make a new variant one place per layer before P7-11 adds two |
| B, small cards | **P8-45 + P8-46** → **P8-48 + P8-51** → O-152 → P8-57 → **P8-52 + P8-55** → O-153 | the faster checks first, because they shorten every later pull request, those of lane A too |
| B, after O-153 (T-73) | P7-64 → P7-65 → P7-62 → P7-63; beside them P7-61, P7-66 → P7-67, P7-68, P7-69, P7-70; P7-71 last | the cards with a present bug first; P7-68 before O-159 if it can, because O-159 adds a menu entry |
| Alongside | P7-58 after P7-56; after P8-57: O-121 and O-158 at the same time, then O-159 (T-71) | P7-56 and P7-58 both change `crates/core/src/solver/search/**` (T-70) |

A pair follows the rules of phase 8 ("Order of work and pairs"). A measurement of P7-56 or P7-58, or of a faster check,
runs alone: the other lane pauses for it.

### P7-04 — Card style: Hungarian suits (Unicode)

- **Owner:** Small
- **Depends on:** P6-04
- **Files:** `assets/cards/fronts/hungarian/style.toml` (new), `locales/*/cards.toml` (the style name key)
- **Shared files:** `locales/en-US/cards.toml`, `locales/pl-PL/cards.toml`
- **Scope:**
  - The fourth new card style: the Hungarian suits Makk, Tök, Zöld and Piros, drawn with Unicode symbols. The suit names
    and the court labels (Alsó, Felső, Király) are taken from a cited source named in the PR; the card does not rely on
    memory.
  - The same rules as P4-08 (symbol coverage, ASCII letters, colour tokens, no font glyphs needed).
- **Acceptance:** the same tests as P4-08 for this style; the cited source for every name is in the PR description; both
  locales carry the style name.

### P7-05 — Games: Scorpion and Wasp

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Depends on:** P6-05
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/scorpion/**` (new), `crates/core/src/game.rs`
  (`Variant::Scorpion(ScorpionRules)`) and every `match` on `Variant` the compiler points at,
  `crates/tui/src/screens/game_select/catalog.rs` (a new family), `crates/tui/src/layout/**` (seven columns, the stock
  and four foundations), `locales/*/{common,menu,rules}.toml`, `docs/wiki/rules/scorpion.md` (new),
  `docs/tech/architecture/**` (the games list), tests
- **Rules sources:** [Scorpion](https://en.wikipedia.org/wiki/Scorpion_(solitaire)) (with Wasp), PySolFC
  [Scorpion](https://pysolfc.sourceforge.io/doc/rules/scorpion.html) and [Wasp](https://pysolfc.sourceforge.io/doc/rules/wasp.html).
- **Rules:**
  - **Deal:** one deck, seven columns of seven cards. The first four columns have three face-down cards under four
    face-up ones, the other three columns are all face up. Three cards stay in the stock.
  - **Moves:** columns are built down in suit. Any face-up card may be moved together with all the cards on top of it,
    in any order; only the bottom card of the group has to fit. Nothing goes onto an ace. An exposed face-down card
    turns over.
  - **Empty column:** Scorpion takes only a king or a group with a king at the bottom; Wasp takes any card or group.
    This is the only difference between the two.
  - **Stock:** one deal of the three cards, face up, onto the first three columns. It is allowed at any time, also with
    an empty column (Wikipedia deals only when no move is left; PySolFC leaves the moment to the player, and so do we).
  - **Foundations:** a complete run of one suit from king to ace at the end of a column goes to a foundation by itself,
    as in Spider. No other move to or from a foundation.
  - **Win:** four runs on the foundations.
- **Scope:** one engine module with a rules parameter, not a copy per game, ready for the third member (P7-57); the menu
  family, the rules tab and the rules page. A solver is out of this card: everything that needs one (winnable search,
  curated seeds, the check of a deal) is off for the family, with the note the interface already uses for rule options.
- **Acceptance:** engine tests on scripted deals (legal and illegal moves, a group out of order, the face-down cards, the
  empty column in both games, the stock deal onto an empty column and one that completes a run, the foundations); the
  same seed gives the same deal; the variant is stored and read back; layout without overflow at 100 × 30, 130 × 40 and
  200 × 60; menu entry and rules tab in every offered locale.

### P7-57 — Game: Three Blind Mice

- **Owner:** Medium
- **Priority:** P2. Owner choice 2026-12-04 (decision T-63). Not an exit criterion of the phase.
- **Depends on:** P7-05
- **Files:** as P7-05
- **Rules sources:** [Scorpion, section Variants](https://en.wikipedia.org/wiki/Scorpion_(solitaire)), PySolFC
  [Three Blind Mice](https://pysolfc.sourceforge.io/doc/rules/threeblindmice.html).
- **Rules:** as Scorpion (a king only on an empty column), except:
  - **Deal:** ten columns of five cards. The last three columns have three face-down cards under two face-up ones, the
    other seven are all face up.
  - **Reserve:** the two cards that remain lie face up in two reserve places. Each may be played onto a column that takes
    it at any time. Nothing may be put into a reserve place.
  - There is no stock.
- **Scope:** a third value of `ScorpionRules`; the reserve is shown as `PileRef::Cell`, which accepts no card here; the
  layout with ten columns, two reserve places and four foundations.
- **Acceptance:** as P7-05, with tests that a reserve card can be played and that a reserve place refuses every card.

### P7-10 — FreeCell family: Baker's Game and a choice of 1 to 4 cells

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Priority:** P2. Owner request 2026-11-26 (the FreeCell family has a single game).
- **Depends on:** P6-05 (the pattern of a new variant), P6-12, P7-56
- **Refactor:** runs after P7-56 (the 192-bit word). It no longer waits for O-137, which moved to phase 8 and then
  covers the FreeCell family too (decision T-69).
- **Design notes (T-70):**
  - The cell count (`1..=4`, default `4`) stays a field of `GameOptions` (`GameOptions::freecell_cells`, T-53, T-70) and does
    not become a parameter of `Variant`, so `Variant::FreeCell(FreeCellRules)` holds only the named games (Classic,
    Baker's Game, Eight Off, Seahaven Towers) without multiplying `Variant::ALL`, menus, history or stats. The FreeCell
    solver models 1 to 4 cells and records seeds 0-49 in T-29; in the TUI, `solver_covers` (`crates/tui/src/solver.rs`)
    keeps non-default options (1 to 3 cells) off until P7-13 wires `GameOptions` into `solve_from` and opens
    `solver_covers` for all modeled options together.
  - The run limit is one function, `freecell_run_capacity`, called by the engine and by the solver, never two copies;
    P8-60 moves it to `crates/core/src/rules.rs` if it is not there yet. A capacity that is too small in the solver
    would prune winnable lines.
- **Files:** `crates/core/src/games/freecell/**` (the rules parameter), `crates/core/src/solver/freecell/**`, the
  variant list of `oxysol-core`, `crates/tui/src/screens/game_select/catalog.rs`,
  `crates/tui/src/screens/settings/{options,game_option_rows,descriptions}.rs`,
  `crates/tui/src/screens/board/header.rs`, `locales/*/{common,menu,rules,settings,board}.toml`,
  `docs/wiki/rules/freecell.md`, `docs/tech/architecture/**` (the games list), tests
- **Rules sources:** [Baker's Game](https://en.wikipedia.org/wiki/Baker%27s_Game), PySolFC [Baker's Game](https://pysolfc.sourceforge.io/doc/rules/bakersgame.html).
- **Rules:**
  - **Baker's Game:** the deal, cells, foundations and win of FreeCell; columns are built down **in the same suit**. An
    empty column takes any card or run, as in FreeCell.
  - **Cells:** FreeCell and Baker's Game are played with 1, 2, 3 or 4 cells, 4 by default.
  - **Run limit:** as today, (free cells + 1) × 2^(empty columns), an empty target column not counted.
- **Scope:**
  - One rules parameter of the FreeCell engine and solver, not a copy.
  - The cell count is a field of `GameOptions` (T-53) with its Settings row, the board header and the history column,
    like the P6-06 options; no separate per-variant mechanism.
  - Rules tab, menu entry under the FreeCell family, curated seeds (P5-06) for the default cell count, and the solver
    table for seeds 0-49 per variant and cell count in the PR.
- **Acceptance:** engine tests for same-suit building and for each cell count (including the run limit); the same seed
  gives the same deal; the solver verdicts for seeds 0-49 recorded in T-29 (for comparison: Wikipedia quotes 74.3 %
  winnable of 10 million Baker's Game deals with four cells); menu and rules in every offered locale.

### P7-59 — Core: game families and one descriptor per variant

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-07 (decision T-72).
- **Depends on:** P7-10
- **Files:** `crates/core/src/game.rs` (or a new `crates/core/src/game/variant_spec.rs` if `game.rs` grows past 300 lines),
  `crates/core/src/lib.rs`, `crates/core/src/solver/mod.rs`, `src/dev_bridge/input_map.rs`,
  `xtask/src/screenshots/stills.rs`, `docs/tech/architecture/**`, tests
- **Problem:** adding a game variant touches about 15 files, because many places hold their own `match` on `Variant`, and
  some of them end in `_` or `FreeCell(_)`, so a new variant compiles with silently wrong behaviour. The TUI repeats the
  family of a game three times (`Family`, `GameGroup`, `Rules`) because core has none. `stills.rs` picks games by a count
  of arrow presses in the menu, which no longer matches the menu since it has family headings.
- **Scope:**
  - **Two levels.** `pub enum GameFamily` (Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks) and
    `pub const fn family(self) -> GameFamily` on `Variant`. The serialized form of `Variant` does not change.
  - **One descriptor.** `pub const fn spec(self) -> VariantSpec`: one exhaustive `match` over every concrete variant,
    without `_` or `Family(_)` arms, with the domain facts of a variant: stable name and dev-bridge aliases, deck size,
    stock kind (none, draw to waste, deal rows), reserve, waste moves, runs, pair removal, foundation order.
    `has_stock`, `has_reserve` and the other per-variant facts in core read it.
  - **Slugs in core.** `Variant::from_slug` replaces the slug `match` in `src/dev_bridge/input_map.rs`; `"menu"` stays in
    the dev bridge.
  - **Solver data.** `SolveBudget::default_for` and `has_model` become one `default_budget(variant) -> Option<u64>`.
  - **Behaviour stays exhaustive.** `deal_with`, `GameOptions::for_variant` and `search_from_piles` keep their exhaustive
    matches; those that only differ per family match on `GameFamily`.
  - **`stills.rs`** finds a game by its `Variant`, not by a number of key presses.
- **Out of scope:** the TUI (P7-60); the solver engine (P8-60).
- **Acceptance:** no `_` or `Family(_)` arm in `spec`; a test that every variant in `Variant::ALL` has a unique stable name
  that `from_slug` reads back; the serialized form of every variant is unchanged (the existing JSON test); the stills
  pick the same games as named; all existing tests pass with no change of behaviour.

### P7-60 — TUI: one presentation table per variant, family-level matches

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-07 (decision T-72).
- **Depends on:** P7-59
- **Files:** `crates/tui/src/screens/variant_ui.rs` (new), `crates/tui/src/screens/mod.rs`,
  `crates/tui/src/screens/game_select/{catalog,hints}.rs`, `crates/tui/src/settings/modes.rs`,
  `crates/tui/src/screens/board/{marks,guidance,moves_panel,moves}.rs`, `crates/tui/src/widgets/guide/keys.rs`,
  `crates/tui/src/widgets/overlay/how_to_play/state.rs`, `crates/tui/src/layout/mod.rs`, `crates/tui/src/solver.rs`,
  `docs/tech/architecture/**`, tests
- **Problem:** labels, difficulty, hints, goals, rules pages, completion marks, stock verbs and the layout kind are each
  chosen by their own `match` on `Variant` in a different file, several with `_` arms.
- **Scope:**
  - **One presentation table.** `const fn variant_ui(variant) -> VariantUi`: one exhaustive `match` over every concrete
    variant with the label, difficulty, hint and goal keys and `slow_to_prove`. Keys stay literal strings, so the
    locale test still finds them.
  - **Family level.** The menu family and its group, the rules page, the completion mark and the layout kind follow
    `variant.family()`; `Family`, `GameGroup` and `Rules` map from `GameFamily` instead of repeating it.
  - **No silent arms.** The stock verb, the pair-removal fallback, waste moves and the layout dispatch read
    `Variant::spec()` or `GameFamily`, with no `_` arm on a project enum.
- **Out of scope:** the text of the locales; new games.
- **Acceptance:** no `_` arm on `Variant` or `GameFamily` in the TUI; adding a variant to an existing family needs a
  change only in `game.rs` and `variant_ui.rs` outside the game, solver and locale files (the PR shows it with a
  throwaway variant that is not committed); the screens are unchanged at 100 × 30 and 160 × 50 (scenario pictures
  before and after).

### P7-11 — FreeCell family: Eight Off and Seahaven Towers

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** P7-10, P7-60
- **Refactor:** runs after P7-56 (the 192-bit word). It no longer waits for O-137, which moved to phase 8 and then
  covers the FreeCell family too (decision T-69).
- **Files:** as P7-10, plus `crates/tui/src/layout/columns.rs` (eight cells or ten columns), tests
- **Rules sources:** [Eight Off](https://en.wikipedia.org/wiki/Eight_Off), [Seahaven Towers](https://en.wikipedia.org/wiki/Seahaven_Towers), PySolFC
  [Eight Off](https://pysolfc.sourceforge.io/doc/rules/eightoff.html) and [Seahaven Towers](https://pysolfc.sourceforge.io/doc/rules/seahaventowers.html).
- **Rules:**
  - **Eight Off:** eight columns of six cards, all face up; eight cells, of which the first four start filled.
  - **Seahaven Towers:** ten columns of five cards, all face up; four cells, of which the two in the middle start filled.
  - **Both:** columns are built down in suit; an empty column takes only a king or a run that starts with a king; the
    foundations and the win are those of FreeCell.
  - **Run limit:** free cells + 1. Empty columns do not raise it, because only a king may be put there; the FreeCell
    formula would allow moves that cannot be made card by card.
- **Scope:** both on the FreeCell engine with its rules parameters (cells, columns, the starting cells, the empty-column
  rule, the run limit); the cell count option of P7-10 does not apply to them; layout of the extra cells or columns at
  100 × 30 and wider.
- **Acceptance:** engine tests for each rule above, the run limit with an empty column included; deals by seed; layout
  without overflow at 100 × 30, 130 × 40 and 200 × 60; solver table for seeds 0-49; menu and rules in every offered
  locale.

### P7-12 — TriPeaks: an option without the King–Ace wrap

- **Owner:** Small
- **Status:** scope confirmed 2026-12-04 (decision T-63: Four Peaks is dropped)
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** P6-05
- **Files:** `crates/core/src/game.rs` (`GameOptions`), `crates/core/src/games/tripeaks/**`,
  `crates/tui/src/screens/settings/{options,game_option_rows,descriptions}.rs`,
  `crates/tui/src/screens/board/header.rs`, `crates/tui/src/widgets/overlay/how_to_play/**`,
  `locales/*/{settings,board,rules}.toml`, `docs/wiki/rules/tripeaks.md`, `docs/tech/architecture/**`, tests
- **Scope:** an option of TriPeaks where a king and an ace are not adjacent, which is harder; the default stays as today
  (they are adjacent). It is a field of `GameOptions` (T-53) with its Settings row, the board header and the history
  column, like the Golf options of P6-06, and replaces the constant `KING_ACE_ADJACENT` of TriPeaks. The solver-based
  aids are off for the option, as T-53 says, until P7-13 covers it.
- **Acceptance:** engine tests for both values (king on ace and ace on king); a game stored before the option reads back
  with the default; the rules tab follows the option; texts in every offered locale.

## Moved from phase 8 (2026-12-05)

Decision T-69: small cards that make the checks faster or fix faults that a tester meets. They keep their IDs and their
text; a pair or a step of phase 8 named in them now means lane B of "The test release first".

### P8-45 — `check`: no test runs twice

- **Owner:** Small
- **Priority:** P1. The first card of the phase.
- **Depends on:** P7-54
- **Files:** `xtask/src/check.rs`, `docs/tech/workflow.md`
- **Scope:**
  - `test --workspace --features xtask/art` already runs the tests of `oxysol-tui` with the feature `dev`. The step
    `dev-bridge` therefore runs only the tests of `oxysol` that depend on the feature `dev-bridge`: those of
    `src/dev_bridge`, the three tests of the command line and `tests/integration/dev_bridge.rs`, twelve in all.
  - A filter that matches nothing must not pass: the step fails when fewer tests ran than expected, or a test of `xtask`
    fails when a test of the bridge would not be selected.
  - A `cargo check -p oxysol-tui --all-targets` keeps proving that the package compiles without `dev`.
  - `check --pr` with single packages runs `oxysol-tui` once, with `dev`.
  - `mst check` runs before Clippy and the lint, because it takes 0.15 s.
- **Acceptance:** the list of tests that run in `check --quick` before and after is the same when each test is counted once;
  the step `dev-bridge` takes below 15 s with nothing changed; broken bridge code still fails the check.

### P8-46 — CI: less work before and after the check

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** P8-45
- **Files:** `.github/workflows/{pr,main}.yml`, `docs/tech/workflow.md`
- **Scope:**
  - `rust-cache` runs before "Detect a documentation-only change", so `xtask` is not built from nothing on every pull
    request. The rule stays in `xtask/src/affected.rs`; no copy of it in a shell script.
  - "Test without the audio feature" runs the tests of `src/audio` only. Two tests need this build; Clippy without the feature
    still compiles everything.
- **Acceptance:** a pull request with only documentation still skips the tests; the two tests without the feature `audio` are
  in the log; the times of the steps before and after, from at least three runs each.

### P8-48 — Sound: no second proof that the synthesizer repeats itself

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** P7-54
- **Files:** `src/audio/tests/kits.rs`
- **Scope:** `both_shipped_styles_render_the_unchanged_path_only` renders all embedded files twice in both styles, 148 full
  renders, to show that two renders are equal. `oxysol-music` proves that already (`output_is_deterministic`). What stays:
  the checks of both style files, the library with all files, every file read as a sequence, and one short sound per style
  rendered twice. The name of the test says what it proves.
- **Acceptance:** a broken MIDI file, a style with a cutoff or a sweep, and a synthesizer that does not repeat itself each
  still fail a named test; the test takes below 1 s.

### P8-51 — Smaller debug information, quicker engine tests

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** P7-54
- **Files:** `Cargo.toml`, `crates/core/src/games/pyramid/tests/legal.rs`, `crates/core/src/games/yukon/tests/moosehide.rs`,
  `crates/core/src/solver/yukon/exhaustive.rs`, `docs/tech/workflow.md`
- **Scope:**
  - `debug = "line-tables-only"` in the dev profile. A panic still names the file and the line. `workflow.md` says how to get the
    full information back for a debugger (`CARGO_PROFILE_DEV_DEBUG=2`).
  - The hint test of Moosehide looks up positions in a set; the Pyramid test clones the game only for moves that can be
    legal, and still tries the illegal ones; the exhaustive Yukon test is one test per rule set.
- **Acceptance:** a panic in a test shows file and line; the same positions and moves are checked; first build and build after a
  small change, before and after.

### O-152 — Storage: two windows keep each other's settings

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** none
- **Files:** `src/storage/mod.rs`, `src/storage/sqlite.rs`, `src/storage/settings_merge.rs`, `docs/tech/architecture/**`
- **Problem:** every change writes all settings, so a second window restores its old values over the first window's change, and an older version drops newer fields.
- **Scope:** the storage keeps the settings JSON it last read or wrote. A save reads the stored JSON in the same transaction, replaces only the keys that differ from the kept JSON (nested objects key by key, lists as a whole) and writes the result. Stored JSON that cannot be read is replaced as today.
- **Out of scope:** refreshing the other running window; the saved game.
- **Acceptance:** two storages on one file change different settings and both survive; the same key is won by the last writer; an unknown key survives a save; the first save into an empty database works.

### P8-57 — Six faults from the scenario pictures

- **Owner:** Small
- **Priority:** P3. Found in the pictures of P7-09, accepted by the owner 2026-12-04.
- **Depends on:** P7-09
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/widgets/card/rows.rs`, `crates/tui/src/screens/board/**`, tests
- **Scope:** each fault can be seen with the named scenario of `dev/scenarios/`.
  1. `help` at 160x50, docked, Command line: the descriptions of the options lose their column, and lines that were already
     wrapped wrap again, so single words stand alone. The text wraps once, to the real width.
  2. `help` at 100x30: the centered window covers the row `Now` and leaves a fragment of it beside the frame.
  3. `help` at 100x30 and 120x40: the title says "Dock: right" although the window stays centered, because docking needs 130
     columns. The title names what is on the screen.
  4. `help`, Rules: the active tab has brackets only, without the color and the underline that Keys and Command line have.
  5. `board_windows` at 120x40, possible moves: no space between the arrow of the focus and the bullet, and the row and the
     button Close look focused at the same time.
  6. `klondike` at 100x30: a column with one face-down card has no label `x1`, while the others have `x2`, `x3` and so on.
- **Acceptance:** one test per fault that fails without its fix, and the pictures before and after in the PR. A fault that turns
  out to be intended is left as it is, and the PR says why.
### P8-52 — Ctrl+C asks before it quits

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-04, decision T-67.
- **Depends on:** none
- **Files:** `crates/tui/src/app/event.rs`, `crates/tui/src/app/**` (tests), `crates/tui/src/widgets/overlay/**` (only if the dialog
  must know the key), `locales/*/help.toml` (the text of the key), `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** Ctrl+C ends the program at once, and the key lies beside those for undo (Ctrl+Z) and cut or paste.
- **Scope:**
  - Ctrl+C opens the existing dialog that asks whether to quit, on every screen and above every window, also while a text is
    typed, cards are carried or an animation runs. Closing the dialog returns to exactly that state.
  - Ctrl+C in this dialog quits, so the keyboard always leads out. In a window that is too small for a dialog it quits at once.
  - Ctrl+Z stays undo, Ctrl+Y stays redo, Ctrl+X stays without a meaning. The same on Windows, macOS and Linux.
  - Not part of the card: closing the terminal window and Ctrl+Break, which end the program from outside.
- **Acceptance:** tests for the board, the main menu, the settings, an open window, a search field and the too small window; the
  second Ctrl+C quits; the help names the new meaning in every offered language.

### P8-55 — New game: the search dialog does not flash

- **Owner:** Small
- **Priority:** P2. Owner report 2026-12-04.
- **Depends on:** none
- **Files:** `crates/tui/src/app/deals.rs`, `crates/tui/src/app/**` (tests), `docs/tech/architecture/**` (only if it describes the dialog)
- **Problem:** with "Winnable deals only" on, a new game opens the search dialog at once and closes it with the first proven
  deal. Mostly that takes a moment, so the dialog flashes and nobody can read it.
- **Scope:**
  - The dialog opens only when the search lasts longer than about 0.5 seconds. Once open, it stays for at least about 1 second,
    also when the deal is found earlier.
  - Esc cancels the search before the dialog opens, too. Other keys and clicks of this time do not reach the old game.
  - Both times are named constants and come from the clock that the tests control.
- **Acceptance:** tests for a quick search (no dialog), a slow one, one that ends just after the dialog opened, Esc before and
  after it opened, and a key pressed in between.

### O-153 — Light theme with color vision: a focus frame that is visible on dialogs

- **Owner:** Small
- **Priority:** P2. Accessibility: the frame is nearly invisible for the players the modes are made for.
- **Depends on:** none
- **Files:** `crates/tui/src/theme/**`, `assets/themes/light.toml`, `docs/tech/architecture/ui-inventory.md`, snapshots
- **Scope:**
  - In the light theme the color vision modes set `BorderFocus` to a light yellow or pink (`theme/vision.rs`). On the white
    `Surface` this is about 1.2:1 to 1.7:1. It is the frame of every dialog, of the docked windows, of the language list
    and of the focused card.
  - Add `BorderFocus` on `Surface` to `MARK_PAIRS`, so every theme and every color vision mode is tested at 3:1, then choose
    colors that reach 3:1 on `Surface` and on `Table`. The normal light theme already has such a color.
  - `Border` on `Background` is 2.88:1 in the light theme and no test covers it. Find where it is drawn. If it carries
    information there, raise it to 3:1 and test it; if not, say so in the report.
- **Acceptance:** the new pair fails before the color change and passes after it; the minimum color difference between
  the marks (`simulated_meaning_tokens_maintain_minimum_color_difference`) still holds; user themes that pass today are
  checked on the new pair, and the report says what a player sees when one fails.

## SOLID findings in the TUI (2026-12-07)

Owner, 2026-12-07, decision T-73: a wildcard arm or a repeated `matches!` on a project type is a signal of a problem
deeper down. Six analyses (Hydrogen twice, hy4, DeepSeek twice, GLM; no code changed) looked at every `_` in
`crates/tui`, area by area. Each finding is one card with steps a to f, in **one pull request**; the implementer is
Hydrogen or DeepSeek Flash, the reviewer Opus or Neon. The `Variant` matches are P7-59 and P7-60 (T-72); the split of
`Action` into navigation and per-screen commands is P8-62.

Present bugs are in P7-64 (`q` and `f`, the keyboard trap of the banner) and P7-65 (two names for the stock action),
latent ones in P7-62 (help loses its state between tabs). Those three are exit criteria of the phase; the other cards run
beside them and go to phase 8 if the test release comes first. P7-71 runs last.

### P7-61 — Settings: one row family per sub-enum, no silent label

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/settings/{aids,interface}.rs`, `crates/tui/src/app/font.rs`, `crates/tui/src/theme/table.rs`, tests
- **Problem:** `Field` is one flat enum of 46 variants that mixes four row families (aids, sound, game options, font) and one action
  (`ClearHistory`); each row property lives in its own module. There are 21 wildcard or `Option` sentinel arms and 12
  `matches!` checks. A row added without its label compiles and is shown and explained as **Language**
  (`options.rs:300`, `descriptions.rs:107`). `Option` means "not this family" in `options.rs:185,250`,
  `sound_rows.rs:37,51,98,106,140,177`, `listen.rs:29`, `game_option_rows.rs:32,43,67`, `font_rows.rs:25,43,49,66,68`,
  `descriptions.rs:41`, with dead arms behind early returns at `values.rs:188-192` and `change.rs:159-165`. `FIELDS`
  (`options.rs:66-119`) repeats the tab lists of `tab_fields.rs`; `is_interface` repeats `settings/interface.rs:111-136`;
  `is_action` is repeated at `key_line.rs:37`. The note of a card font state is written twice (`values.rs:201-203`,
  `font_rows.rs:55-58`), and the felt of a custom theme is chosen twice (`values.rs:67-70`, `notes.rs:55-60`). The next
  row, P8-33, costs 16 edits in 6 files. No bug is visible today. Report: Hydrogen, 2026-12-07.
- **Root fix:** `Field::Aid(Aid)`, `Field::Sound(SoundField)`, `Field::GameOption(GameOptionField)`, `Field::Font(FontField)`;
  `label_key`, `description_key`, `value_text_with` and `changed_for_facts` exhaustive without `_`; the order of rows only
  in `tab_fields.rs`; `CardFontState::note_key()`; one felt helper.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** no `_` arm on `Field` or its sub-enums; a new row without a label or description does not compile; P8-33's row needs
  edits only in its family and `tab_fields.rs`; the Settings screens look the same at 100 × 30 and 160 × 50.

### P7-62 — Help: one window with its tabs, no lost state

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/overlay/{mod,nav,dock,tabs,help_keys,command_line}.rs`, `crates/tui/src/widgets/overlay/dock/**`, `crates/tui/src/widgets/overlay/how_to_play/**`, `crates/tui/src/app/{modal,dock,event,effects}.rs`, tests
- **Problem:** The help window is three `Modal` variants (`Help`, `HowToPlay`, `CommandLine`) although it is one window with tabs,
  so every help and dock boundary puts it together again. The waste key is carried by hand into two variants
  (`app/modal.rs:115-130`, patched in `app/effects.rs:152,348` and `app/event.rs:204`). **Latent bugs:** Keys or Rules →
  Command line → back drops the waste key to `Automatic` in `overlay::handle_mouse_with_options` (`overlay/mod.rs:397-405`,
  masked today by `app/event.rs:204`); Rules → Command line → Rules forgets the chosen game and sets `from_help`. The
  tabs are compared in pairs (`nav.rs:58-64`, `_ => None`), and "this tab has sub-tabs" is decided in `nav.rs:80` and
  `dock.rs:209`; `tab_of` and `window_title` use `_` (`nav.rs:21,44`), `rules_of` too (`dock.rs:166`), and
  `dock_view.rs:45,222,316,334`. The row kinds of a rules page fall into `_` at `dock_view.rs:138-151`. Report: Hydrogen,
  2026-12-07.
- **Root fix:** `Modal::Help(HelpWindow)` with one `tab: HelpTab`, the keys, rules and command line parts and one `waste_key`;
  `HelpTab::has_sub_tabs()` and one action-to-tab mapping; `nav::tab_of`, `nav::modal_for`, `dock::rules_of`,
  `Modal::waste_key`/`set_waste_key` and the patch at `app/event.rs:204` go away; explicit row kinds in `dock_view.rs`.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** both latent bugs have a test that fails before the fix; switching tabs keeps the waste key, the chosen game and the
  scroll; no `_` arm on `Modal`, `HelpTab` or the rules row kind in the touched files; docked and centred help look
  the same as before.

### P7-63 — Dialogs: the win window and the text dialogs as their own types

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** P7-62
- **Files:** `crates/tui/src/widgets/overlay/{mod,win,win_controls,win_sound,dialog}.rs`, `crates/tui/src/app/{modal,effects,snapshot}.rs`, tests
- **Problem:** `Modal` mixes four custom windows and six text dialogs (`Pause`, `Confirm`, `GraphicsCheck`, `Alert`, `Search`,
  `NoMoves`), told apart by `text_of` returning `Option<Text>`. A new dialog that forgets an arm is sized and drawn as
  help, ignores Tab and closes on Enter with `Effect::None` (`overlay/mod.rs:143,156,180,208,221,243,483`). `Confirm`
  and `GraphicsCheck` invert `yes_focused` differently in `focused_index` and `focus_index` (`overlay/mod.rs:217-218` and
  `:467-468`). The win window keeps its fields directly on `Modal`, so `win.rs:59,120,215,255` match the whole enum.
  Five scrollable windows repeat the wheel and page-key handling. Report: Hydrogen, 2026-12-07.
- **Root fix:** `Modal::Win(WinDialog)` like the other custom windows; a `TextDialog` sub-enum for the six text dialogs so focus,
  Enter and Esc are one exhaustive match; one focus index for both callers; one scroll helper for the five windows.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** no `_` arm on `Modal` or `TextDialog`; a test walks one modal of every variant and checks its size, drawing, focus
  and Enter; the focus index of `Confirm` and `GraphicsCheck` is the same in both places; O-159's screen can add a dialog
  with compile errors at every place that must know it.

### P7-64 — Keys: each binding has a scope, Quit and the help tell the truth

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/action.rs`, `crates/tui/src/input/**`, `crates/tui/src/app/event.rs`, `crates/tui/src/widgets/overlay/help.rs`, `crates/tui/src/screens/{game_select,stats}.rs`, `crates/tui/src/screens/settings/controls.rs`, `crates/tui/src/screens/main_menu/{banner,mod}.rs`, `crates/tui/src/screens/main_menu.rs`, `locales/*/help.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** One `Action` enum carries four vocabularies, and each screen reads it on its own with `_`. **Present bugs:**
  `q` is shown as Quit on every screen (`input/table.rs:160`, `help.rs:120-146`) but does nothing on Game select,
  Settings and Statistics (`game_select.rs:363,375`, `settings/controls.rs:125`, `stats.rs:305`): only the main menu, the
  banner and the board turn it into `Effect::Quit`, while Help and Rules are global (`app/event.rs:124-130`). `f` is
  shown as "Finish game" everywhere (`action.rs:114`, `help.toml:37`) but toggles a favourite on Game select
  (`game_select.rs:328`, legend `search.rs:47`). **Keyboard trap:** on the first start, Right moves the focus to the
  low vision banner (`main_menu.rs:315-318`); Tab then only swaps Yes and Not now (`banner.rs:84-87`), and only Up or
  Down leaves it (`:92`); its `Quit` and `Back` arms are dead (`main_menu.rs:300-311` consume them first).
  `Action::ALL` has no user outside tests and only one direction is tested (`input/tests.rs:14-19`); keys are also read
  as raw `KeyCode` beside the table (`game_select.rs:51,310,314`, `stats.rs:296-304`, `help_keys.rs:107-111`). The same
  key means different things per screen (`u`, `p`, `[`, `]`), which the help does not say. Reports: DeepSeek (D, E),
  2026-12-07.
- **Root fix:** a `Scope` on every key table row, and the help, the footers and the dispatch filter by the current screen;
  `Quit` handled once beside Help and Rules (it asks, as Ctrl+C does after P8-52); the banner gets its own small input
  type so Tab leaves it; raw key checks go into the table; `Action::ALL` follows from the table or is tested both ways.
  The split of `Action` into navigation and one command enum per screen is P8-62.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** `q` quits (with the question) from every screen, except while a text field has the focus, where it types (owner decision 2026-12-07); the help shows for each key what it does on
  the current screen; Tab and Shift+Tab leave the banner; no raw `KeyCode` binding outside `input/table.rs` except text
  input; tests for each of these; all nine locales updated.

### P7-65 — Board: one table of the possible moves, one name per action

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/{moves_panel,guidance,counters,zoom}.rs`, `crates/tui/src/widgets/guide/keys.rs`, `crates/tui/src/widgets/pile.rs`, `locales/*/board.toml`, and (owner, 2026-12-08) `crates/tui/src/screens/board/{mod,view,guide_view}.rs` and `crates/tui/src/widgets/guide/mod.rs` so the guide gets the stock state, tests
- **Problem:** **Present bug:** in Klondike draw three, when the stock is empty and a pass is left, the `Do:` row and the guide say
  "turn stock" (`guidance.rs:34-39`, `guide/keys.rs:90-96`) and the possible moves panel says "Turn waste over"
  (`moves_panel.rs:57-63`): the name of one action is decided in three places, and the recycle state a fourth way
  (`counters.rs:44-51`). **Likely bug (check):** Golf and TriPeaks show an `e` entry in the panel that can never be used,
  because `needs_missing_pile` asks whether a waste pile exists, not whether cards leave it (`moves_panel.rs:48-55`); the
  guide hides it (`guide/keys.rs:35-40`). The 12 board actions are listed in `BOARD_ACTIONS` (`moves_panel.rs:33-46`) and
  again as arms with `_` in `entry_label` (`:101-127`, `:125`), `reason_of` (`:145-179`, `:178`, unreachable) and
  `needs_missing_pile` (`:52`); `:116` is dead. In `zoom.rs:31-35` `_` means "auto". Report: hy4, 2026-12-07.
- **Root fix:** one `BoardEntry` table (action, label rule, reason rule, required pile) that the panel, the guide and the `Do:` row
  read; one function names the stock action; "cards can leave the waste" from one query of the session, not from pile
  existence; `ZoomAuto` as an explicit arm.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Owner decisions (2026-12-08, after the analysis of step a):**
  - Whether cards can leave the waste stays a rule of `oxysol-core`: the TUI reads `variant.spec().waste_moves` (P7-59) and
    drops its own `has_waste_moves`; no new method in `Session`, because whether the waste is empty right now is read from the
    board.
  - The stock action is called "Turn stock" in all three places (Possible moves, `Do:` and the guide) in every state, in all
    nine locales; "Turn waste over" stays only for the recycle, where the waste really goes back.
- **Acceptance:** one name for the stock action in all three places, with a test for the state above; Golf and TriPeaks show no
  unusable `e`; adding a board action is one row in the table; no `_` on `Action` in `moves_panel.rs` and `zoom.rs`.

### P7-66 — Piles: the kind of a pile is a property of `PileRef`

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** P7-59
- **Files:** `crates/core/src/pile.rs` (or where `PileRef` lives), `crates/tui/src/screens/board/{mouse,choices,guidance,cursor,moves_panel}.rs`, `crates/tui/src/widgets/{pile,aura}.rs`, `crates/tui/src/layout/{pyramid,tripeaks}.rs`, tests
- **Problem:** `PileRef` is one enum for the piles of all games, and every consumer works out the kind of a pile again with
  `matches!` or `_`: only a tableau has depth (`cursor.rs:46`, `mouse.rs:60`), an empty pyramid place has no slot and no
  focus (`pile.rs:122`, `aura.rs:146`, `cursor.rs:41`), the target is a foundation (`guidance.rs:19,20,28,29`,
  `moves_panel.rs:137,142`, `choices.rs:49,52`), and `pile.rs:83`. In the layouts, `_` hides a real pile of the game:
  TriPeaks' waste (`tripeaks.rs:62`) and Pyramid's removed cards `Foundation(0)` (`pyramid.rs:53`); a new pile there would
  silently take another pile's slot and its mouse area. Reports: hy4 (C), GLM (F), 2026-12-07.
- **Root fix:** methods on `PileRef` in core (`is_tableau`, `is_foundation`, `is_pyramid`, `has_depth`), read by the TUI; the
  pyramid and tripeaks layouts name every pile they place and group only the piles of other games.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** no `_` arm on `PileRef` in the TUI; the slot of every pile of Pyramid and TriPeaks is named; the board screens look
  the same; a test per method.

### P7-67 — Board state: the effective waste key and the layout instead of copied settings

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** P7-65
- **Files:** `crates/tui/src/screens/board/{mod,commands,moves,moves_panel,guidance,mouse,view,guide_view}.rs`, `crates/tui/src/settings/waste_key.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/widgets/{guide/keys,aura,card/mod,card/rows}.rs`, tests
- **Problem:** `BoardScreen` has 35 fields; `follow` (`mod.rs:334-345`) copies 10 values from the settings and the theme, so the
  settings are read from three sources (`ctx.settings`, the copies, last-draw rectangles), and a click is tested against
  the stored `moves_map` and a fresh `chrome()` in one event (`moves_panel.rs:272,279`, `mouse.rs:105,118,125`); only the
  draw between events keeps them equal. The waste key `Off` is an `Option` (`settings/waste_key.rs:56-78`), the
  effective key is computed twice (`waste_key.rs:51-53`, `settings.rs:248-250`), and raw and effective values are mixed
  (`moves.rs:53,65,87-103`, `moves_panel.rs:84,111-117,159,165`, `guidance.rs:26`, dead `?`). The card face is tested
  five times with `_` (`card/mod.rs:89,101,109`, `card/rows.rs:37,62,68`). The carried state is spread over nine fields
  (`mod.rs:81-108`). Report: hy4, 2026-12-07.
- **Root fix:** the board keeps the effective waste key only; it keeps the derived layout (`Chrome`, board geometry) computed once in
  `draw` and used by drawing and every hit test; `follow` and the ten copies go away; `Face::is_up` and `is_slot`.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** no settings copy in `BoardScreen`; drawing and clicks read one layout; tests for a setting changed between two
  events; no `_` on `Face` or `WasteKey` in the touched files.

### P7-68 — Main menu: one game picker stage, focus as types, entries as one table

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/screens/main_menu.rs`, `crates/tui/src/screens/main_menu/**`, `crates/tui/src/screens/game_select.rs`, `crates/tui/src/screens/game_select/**`, `crates/tui/src/app/menu_cues/**`, tests
- **Problem:** `Stage::Game` and `Stage::Variants` hold the same picker and differ only in what a start means, which the picker
  already knows as `Purpose` (`game_select.rs:70-75`); they are handled alike in four places (`main_menu.rs:221-232,
  240-252,260,416`), `stages.rs:26,114` use `_`, and the `Items` arm of `back()` is dead. Focus is a pair of numbers with
  tags (`LIST`, `TOGGLE`, `WINNABLE`, `usize::MAX` ids, `ROW_LANGUAGE`, `ROW_BANNER_*`) decided in seven places
  (`game_select.rs:54-61,146,254,441,445,456,459`, `draw.rs:58,128,230-238`, `toggles.rs:44-60`, `stages.rs:44-53`);
  `self.folded` copies the folded families and is not filled in `new` (`game_select.rs:119-138`). A menu entry lives in
  four places (`main_menu.rs:56-71,81,94,403-409`); O-159 adds Achievements there. The seed screen decides "levels are
  offered" twice (`seed_screen/draw.rs:28-34`, `seed_screen.rs:308-313`). Report: DeepSeek (D), 2026-12-07.
- **Root fix:** one `Stage::Games(GameSelect)` that asks the picker for its purpose; `enum Focus { List, Undo, Winnable }` and a
  menu focus enum; the folded families passed in, not copied; `Item::effect` and `Item::opens` in one exhaustive match
  and one ordered list; the levels decision once.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** no `_` on `Stage` or focus; adding a menu entry or a stage is a compile error in every place that must know it; the
  menu cues keep their places (tests); the screens look the same.

### P7-69 — Theme: every token in one table of its contrast pairs

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/theme/{token_data,palette,low_vision,vision,table_feel}.rs`, `crates/tui/src/card_style.rs`, `crates/tui/src/theme/tests.rs`, `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** A token that is in none of `TEXT_PAIRS`, `GRAPHIC_PAIRS` or `MARK_PAIRS` (`palette.rs:97-136`) gets no contrast check,
  no low vision adjustment and no colour vision change, and no test notices: the tests over `Token::ALL` check only named
  colours (`theme/tests.rs:129-137,149-153`). `low_vision::remap` names about twenty fields by hand (`low_vision.rs:127-156`)
  and keeps the pair imports alive with `let _ = (TEXT_PAIRS, …)` (`:157`); colour vision remaps pass a new token through
  `..palette` (`vision.rs:115-149,154-188,192-218`); `Token::ALL` (`token_data.rs:9`) is not forced by the compiler.
  The rule "font mode without font glyphs falls back to Unicode" is written three times (`card_style.rs:97-103,173-179,186`).
  `TableFeel::Plain` is excluded by a comparison, so a new feel falls into `_ => continue` and draws nothing
  (`table_feel.rs:27,36`). Report: GLM (F), 2026-12-07.
- **Root fix:** one table in `token_data.rs` that gives each token its kind and pairs, the three pair lists derived from it or
  checked against it, and the generic part of `low_vision::remap` driven by it; one glyph resolver for the three card
  glyph kinds; an exhaustive `TableFeel` match.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** a token missing from the table fails a test; `let _ =` in `low_vision.rs` is gone; the contrast tables in
  `ui-inventory.md` are unchanged or updated with the reason; no `_` on `GlyphMode` or `TableFeel`.

### P7-70 — App: one owner per screen, effects that say what they are

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** —
- **Files:** `crates/tui/src/app/{event,draw,snapshot,effects,menu_cues,winnable,deals,persist}.rs`, `crates/tui/src/app/menu_cues/**`, `crates/tui/src/screens/mod.rs`, tests
- **Problem:** `App` holds a screen tag and five screens and asks the tag nine questions in nine exhaustive matches
  (`event.rs:132,167,178,256`, `menu_cues.rs:127,166,178`, `draw.rs:28`, `snapshot.rs:337`), each with its own default
  for a new screen. `acts()` (`menu_cues.rs:46-55`) is a negative `matches!`, so a new `Effect` counts as "the player
  acted". `Effect::Board(Action)` builds the action's key again and runs the whole input path (`effects.rs:63-71`,
  `input/table.rs:207-217`), and an action without a key is silently dropped (`effects.rs:67`). What the deal check knows
  is decided twice (`winnable.rs:116-122`, `:131-138`), and `Origin::Chosen if !solver_covers(..)` (`effects.rs:268`)
  repeats `effects.rs:223`. `apply` runs two or three times per input (`event.rs:69,74`, `effects.rs:69`), and a win is
  found only in `sync_board` (`persist.rs:24-33`), which matters for O-158. Report: DeepSeek (E), 2026-12-07.
- **Root fix:** one enum with the screens as payloads that answers all nine questions; `Effect::is_silent` as an exhaustive method;
  `Effect::Board` calls the board directly; one method for what the deal check knows; `Origin` carries its decision.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** `Screen` is matched in one place; a new `Effect` or screen is a compile error where it matters; a keyless board
  action from a button works (test); behaviour of the menu cues unchanged (tests).

### P7-71 — TUI: the remaining matches on project types are exhaustive

- **Owner:** Small (implementer Hydrogen or DeepSeek Flash; reviewer Opus or Neon)
- **Priority:** P2. Owner request 2026-12-07 (decision T-73).
- **Depends on:** P7-61, P7-62, P7-63, P7-64, P7-65, P7-66, P7-67, P7-68, P7-69, P7-70
- **Files:** `crates/tui/src/**` (only the arms that are left), `tests/architecture` or the existing lint in `xtask`, tests
- **Problem:** After the root fixes some `_` arms on project types remain where a default is right but should be written out (for
  example `UserTheme` accessors, `Rank` labels, `Option<Action>` in a widget). A lint or test should keep new silent
  arms from coming back.
- **Root fix:** each remaining `_` on a project enum becomes named arms, or stays with a one-line reason (`// reason:` is not allowed:
  a `#[allow]`-style list in the lint with the reason); open domains (`KeyCode`, `char`, numbers, external enums) stay.
- **Steps (one pull request, T-73):**
  - **a) Analysis.** Confirm every site and bug listed here against the code of the day, find the ones the report
    missed in the same files, and state the root cause in the PR body.
  - **b) Plan.** The change in the order of its commits, which arms and duplicate decisions disappear, and what the
    program does after each commit; in the PR body before the first code commit.
  - **c) Remedy.** The fix at the root as planned; every remaining match on a project type in the touched files is
    exhaustive, without `_`.
  - **d) Test optimisation.** Tests of the touched code that draw, build or loop more than they check get lighter.
  - **e) Low-signal tests out.** Tests that are flaky, repeat another test, or only restate the implementation are
    removed, each named with a reason in the PR body.
  - **f) Missing tests.** A test for each bug here (failing before the fix), and a test that makes the next member of
    the type a compile error or a red test instead of a silent default.
- **Acceptance:** the lint or test fails on a new `_ =>` over a project enum in `crates/tui` outside the allowed list; the list is
  short and every entry has a reason.

### P7-72 — Player documentation for 0.7: README, wiki and site (English base, then translations)

- **Owner:** Large (writes the English base); the translations follow on the same branch, one task per language.
- **Priority:** P2. Orchestrator request 2026-12-09, for the 0.7 test release.
- **Depends on:** O-159
- **Files:** `README.md`, `docs/wiki/**`, `docs/site/src/index.md`, `docs/site/src/features.md`, `docs/site/src/install.md`, `docs/site/src/gallery.md`, `docs/site/src/en/**`, `docs/site/landing.js` (the English description only), `docs/task_list/phase-07.md` and `docs/task_list/README.md` (this card only); in the translation commits `docs/site/src/de/**`, `docs/site/src/es/**`, `docs/site/src/fr/**`, `docs/site/src/it/**`, `docs/site/src/nl/**`, `docs/site/src/pl/**`, `docs/site/src/pt-br/**`, `docs/site/src/uk/**`
- **Problem:** the player documentation describes 0.6. It does not name Baker's Game, Eight Off and Seahaven Towers, the
  game options of the rules (FreeCell cells, TriPeaks and Golf King–Ace, Klondike passes and empty column, Spider deal),
  the winnable check during a game, the waste key setting, "Turn stock", `q` from every screen or the achievements; the
  site still speaks of fourteen games in six families.
- **Scope:**
  - **README:** description, the game list, the main features, installation, running, a short key summary, links to the
    wiki and the releases. Nothing that is not in the code.
  - **Wiki:** a rules page for every game the code offers; the game options on the pages of their games;
    `accessibility.md` for keyboard and mouse, focus and earned/not earned without colour, the `Now:` row and the
    achievements.
  - **Site (English):** `index.md`, `features.md`, `install.md`, `gallery.md` and `en/index.md`, kept plain so that
    translators can work from them; the report lists the English files that changed.
  - Every key, label and behaviour named is checked against `locales/en-US/*.toml`, the code or the dev bridge.
  - Missing screenshots are listed in the report when the scene list of `cargo xtask-art screenshots` lacks them.
- **Acceptance:** every game in `Variant::ALL` has its rules in the wiki; every key and label in the changed files
  exists in the program; no fact is stated twice across files where a link does; `cargo xtask check --quick` passes,
  the `site` checks included; the PR stays open for the translation commits.

### P7-73 — Help: the stock action is called "Turn stock"

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P3. Owner decision 2026-12-08 (P7-65).
- **Depends on:** P7-65
- **Files:** `locales/*/help.toml`, `crates/tui/src/widgets/overlay/help_rules_tests.rs`, `docs/task_list/phase-07.md` (this card)
- **Problem:** P7-65 gave the stock action one name, "Turn stock", in the possible moves, the `Do:` row and the guide, but
  the help key list still says "Stock": `Action::Stock` maps to `help.action.stock` (`crates/tui/src/action.rs:162`) and
  `locales/*/help.toml` line 30 holds a short noun in every language. One action has two names, and the help names a pile
  where the player looks for an action.
- **Fix:** in each `locales/<lang>/help.toml` set `stock` to exactly that locale's `turn_stock` from the `[moves.label]`
  section of `locales/<lang>/board.toml` — "Turn stock" (en-US), "Vom Talon ziehen" (de-DE), "Dobierz z talii" (pl-PL),
  copied rather than translated again. Update the help tests that assert the old label, and keep the help label and the
  moves label equal in every offered locale with one test.
- **Acceptance:** the help key list calls the stock action by the same name as the moves and the `Do:` row in all nine
  locales; `cargo xtask check --quick` passes; the help overlay still fits its columns at 130 × 40 and 100 × 30, in Unicode
  and with `--ascii` (checked with the dev bridge), or the overflow is reported instead of a shorter text.

### P7-74 — Quit: the question also under the size notice

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P3. Owner decision 2026-12-09.
- **Depends on:** P7-64
- **Files:** `crates/tui/src/app/event.rs`, `crates/tui/src/app/quit.rs`, `crates/tui/src/widgets/too_small.rs`,
  `locales/*/common.toml` (section `[size]`), tests
- **Problem:** P7-64 made `q` ask before it quits on every screen, but under the "Terminal too small" notice `q` and Ctrl+C
  quit at once (`App::run`, `ask_to_quit` and `force_quit` return `Effect::Quit` when `too_small()`), because a dialog has
  no room there. A player who presses `q` by accident in a small window loses the question every other screen gives.
- **Fix:** under the notice, `q` and Ctrl+C open the same quit question (`quit_asked`), drawn as lines inside the notice
  instead of a dialog: the question and its two buttons, No focused first, without color as the only mark of focus. The keys
  are the ones of the quit dialog (Left/Right/Tab move, Enter chooses, Esc and `n` answer No, a second Ctrl+C quits), and
  a mouse click on a button chooses it. When the window grows while the question is open, the ordinary quit dialog shows
  with the same focus. The notice's hint names the `q` key; text only through `[size]` keys in all nine locales.
- **Acceptance:** under the notice `q` asks and only Yes quits; Ctrl+C twice quits; Esc keeps the program running; tests for
  each key and for the window growing with the question open; checked with the dev bridge at 90 × 25 in Unicode and with
  `--ascii`.

### P7-75 — Gate: the site and the documents for 0.7

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P1, before the 0.7 release. QA of 2026-12-09 (decision T-75), findings QA-R7-16, -01, -07, -10, -08.
- **Depends on:** P7-72
- **Files:** `.github/workflows/site.yml`, `docs/site/src/uk/gallery.md`, `docs/site/src/uk/features.md`,
  `docs/site/src/pl/install.md`, `docs/site/src/features.md` and its eight translations `docs/site/src/*/features.md`,
  `README.md`
- **Problem:** the site deploy reads the newest full GitHub release (`site.yml:36`, `gh release view`), so after a 0.7
  release that is a pre-release the 0.7 pages link to the v0.6.101 builds. Two Ukrainian links jump nowhere, because mdBook
  0.4.52 keeps the case of a non-ASCII heading and emits `Теми-та-доступність` and `Опції-правил`. The Polish install page
  writes the file names as `oxysol-<wersja>-…`, so a reader types the word "wersja". `features.md:43` says every game has
  curated deals and `:47` says the Scorpion family has none. `README.md:77-78` (and the badge text at `:9`) says every
  build is a pre-release, while v0.6.101 is a full release.
- **Fix:** the deploy takes the tag of the release that triggered it, then `cargo xtask version --tag`, and the newest
  release only last; the two Ukrainian links use the ids mdBook emits; the Polish names use the same version form as the
  English page; line 43 names the exception in all nine languages; the README tells the reader to take the newest release
  of the list, pre-release or not.
- **Acceptance:** `mdbook build docs/site` passes; the built uk pages contain the ids the links name; a dry run of the
  workflow step (or its shell line run locally with a fake tag) prints the 0.7 tag; the live site is redeployed at the gate
  after the 0.7 tag (QA-R7-05).

### P7-76 — Gate: 16-color contrast, and the Dutch and German guide labels

- **Owner:** Medium (implementer Hydrogen for the palette, DeepSeek Flash for the strings, one pull request; reviewer Opus)
- **Priority:** P1, before the 0.7 release. QA of 2026-12-09 (decision T-75), findings QA-R5-01, QA-R5-02, QA-R6-01,
  QA-R6-02.
- **Depends on:** P7-69
- **Files:** `crates/tui/src/theme/palette.rs`, `crates/tui/src/theme/ansi.rs`, `crates/tui/src/theme/manifest.rs`,
  `crates/tui/src/theme/token_data.rs`, `crates/tui/src/theme/tests.rs`, `crates/tui/src/theme/manifest_tests.rs`,
  `assets/themes/dark.toml`, `assets/themes/light.toml`, `assets/themes/monokai.toml`, `assets/themes/dracula.toml`,
  `assets/themes/high_contrast.toml`, `locales/nl-NL/board.toml`, `locales/de-DE/board.toml`, tests
- **Owner decision (2026-12-09):** in 16 colors the felt of every theme is black (the reference green #0dbc79 has 3:1
  only against black, and a terminal's black is the same everywhere while its green is not); the marks take the bright
  colors (green slot outlines, yellow focus, cyan selection). Truecolor and 256 colors keep the green felt. The `ansi16`
  swatches live in `assets/themes/*.toml` (T-51), and `manifest_tests.rs` pins them.
- **Problem:** with 16 colors the Dark and Light themes break the 3:1 that `palette.rs` promises "including the marks that
  a 16-color terminal draws in its named colors": measured on the exporter's reference palette, the hint, focus and target
  marks are 1.8 to 2.1:1 on the felt, the selected border and the carried aura 1.06:1, the empty pile 1.24:1 (Dark) and
  2.47:1 (Light), and the card face and the preview labels 2.47:1. `every_mark_pair_reaches_three_to_one` checks only the
  RGB swatches. At 130 × 40 the Guide's key column takes the width of its longest key name, so in Dutch 35 labels and in
  German 19 are cut ("verp...", "Aufnehme...").
- **Fix:** 16-color swatches per theme that pass with the reference palette (Light gets its own felt and mark set), and a
  test that resolves `ColorDepth::Ansi16` for every pair of the P7-69 table; shorter values: nl `guide.arrows`
  "Pijltjes", `guide.select` "pakken / leggen", `guide.undo_redo` "ongedaan / weer"; de `guide.arrows` "Pfeile",
  `guide.select` "Nehmen / Legen", `guide.undo_redo` "Zurück / Vor", `moves.title` "Mögliche Züge ({key})". Capping the
  key column for every language is P9-03, not this card.
- **Acceptance:** the new test passes for Dark, Light, High contrast, Monokai and Dracula at 16 colors; the dev bridge
  with `colors=16` shows the empty foundations, the focus and the selection; nl and de at 130 × 40 show no cut label in the
  Guide or in Possible moves; truecolor results unchanged.

## Moved from phase 6 (review 2026-11-26)

These cards were planned for phase 6 and were not its exit criteria; they keep their IDs. On 2026-12-05 (decision T-69)
the solver cards after P7-56, the hint cards P6-11 and P6-10, and O-119 moved on to phase 8. What stays here:

1. Interface: O-116, O-117, O-120 and O-115 are done; the achievements are O-121, O-158 and O-159 (T-71), the rest of
   their list is O-160 in phase 8.
2. Solver (decision T-60, reasons and numbers in `docs/tech/solver-review.md`): P6-14, P8-23, P7-55 and P6-16 are done;
   P7-56 is lane A of "The test release first". The memory part of P6-17 is P7-58 here; P6-15, the beam of P6-17,
   P7-13 and O-137 are in phase 8.

### O-116 — The bottom bar: `a`, `e` and `s` by preference, only the ones that are available

- **Owner:** Medium
- **Priority:** P2. Owner report 2026-11-25 (follow-up of O-110); scope clarified by the owner 2026-11-26.
- **Depends on:** O-110
- **Files:** `crates/tui/src/screens/board/{moves_panel,guidance,guidance_parts,priority}.rs`, `locales/*/board.toml`
  (only if a label is missing), tests
- **Problem:** the `Do:` row has little room, and the quick move (`a`), the waste quick move (`e`, O-110) and the stock
  (`s`) are three keys for the same kind of thing: "play the obvious move" in different situations. Today they compete
  for the room by a fixed drop order (`QUICK = 9`, `STOCK = 10`, `WASTE_QUICK = 11`), so `e` is the first to go, and the
  row can spend its room on a key that does nothing at the moment.
- **Fix:**
  - The `Do:` row does not reserve room for all three. It offers **only the ones that are available now**, in the order
    of preference **`a` → `e` → `s`**, as many as fit after the other parts. A key that cannot do anything (no movable
    card under the cursor for `a`, no waste card with a target for `e`, a stock that cannot be dealt or turned for `s`)
    is not shown at all and leaves its room to the next one.
  - Two keys that would make the same move are shown once, by the first in the preference: when the cursor is on the
    waste, `a` already plays the waste card, so `e` is not shown.
  - The drop order follows the preference: `QUICK`, then `WASTE_QUICK`, then `STOCK` (`s` goes first when the row is
    narrow, then `e`, then `a`). The other numbers in `priority.rs` keep their relative order.
  - Quick move off (O-114) hides `a` and `e`; `s` then stands alone.
  - The possible moves panel and window (`v`) list the waste quick move with its key `e` when the waste card can move,
    and show it unavailable with the existing reasons otherwise (no waste card, no target, quick move off).
- **Acceptance:** tests for Klondike draw 1 and draw 3, Pyramid and Australian Patience: only available keys are shown;
  with all three available the row at 130 × 40 shows `a`, `e`, `s` in that order; at 100 × 30 and narrower `s` drops
  before `e` and `e` before `a`; with `a` not available, `e` and `s` take its room; with the cursor on the waste `e` is
  not shown; a stock that cannot be dealt or turned hides `s`; quick move off hides `a` and `e`; the moves panel and
  window list `e`; every offered locale fits.

### O-117 — A setting for `e`: off, semi-automatic (to the focused pile) or automatic

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** O-116, O-150
- **Files:** `crates/tui/src/settings.rs`, `crates/tui/src/settings/**` (the aids), `crates/tui/src/screens/settings/**`
  (Gameplay tab), `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/screens/board/{moves,commands,choices}.rs`
  and the guidance/moves panel files touched by O-116, `locales/*/{settings,board}.toml`, `docs/tech/architecture/**`,
  tests
- **Problem:** `e` always sends the waste card to the best target, like `a`. The owner also wants a way to take the waste
  card and play it exactly where the player is pointing.
- **Fix:** a setting **Waste key (`e`)** with three values, in the Gameplay tab and in Quick options (saved for all games,
  T-56). The row stands under Quick move and is blocked while Quick move is off:
  - **Off**: `e` does nothing (refused with a status line, like quick move off), and its hints disappear.
  - **Semi-automatic**: `e` takes the top card of the waste and drops it on the pile under the cursor (the focused
    pile) when that move is legal; when it is not, nothing moves and the status line says why (no waste card, or the
    focused pile does not accept it). The cursor does not move.
  - **Automatic** (default, today's behaviour): `e` sends the waste card to its best target, like `a`.
  - The labels in the `Do:` row, the guide, the moves panel/window and the help say what `e` does in the chosen mode
    (for example `e: waste to here` in semi-automatic). The general **Quick move** setting off (O-114) still turns `e`
    off whatever this setting says.
- **Acceptance:** tests for each mode in Klondike draw 1 and draw 3, Pyramid and Australian Patience: Off refuses;
  Semi-automatic plays onto a legal focused pile (column and foundation) and refuses an illegal one with the right
  reason, without moving the cursor; Automatic equals today's result; the labels change with the mode; an old settings
  file loads as Automatic; every offered locale fits at 100 × 30.

### O-120 — Settings: clear game history and statistics (soft delete)

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** —
- **Files:** `src/storage/{schema,sqlite,history}.rs`, the storage trait in `crates/tui` it implements,
  `crates/tui/src/screens/settings/**` (a row and its confirmation), `crates/tui/src/screens/stats.rs` (it reads only
  rows that are not deleted), `locales/*/settings.toml`, `tests/integration/migration.rs`, tests
- **Problem:** the player cannot clear the memory of played games and the statistics.
- **Fix:**
  - A **soft delete**, owner rule: no data migration. The `games` table gets one column
    `is_deleted INTEGER NOT NULL DEFAULT 0`, added by a single `ALTER TABLE ... ADD COLUMN` appended to `MIGRATIONS`
    (that list is the only way this schema adds a column). No row is rewritten, copied or removed, and nothing else in
    the schema changes.
  - **Clear history and statistics** sets `is_deleted = 1` on every game row in one statement. Every read of history,
    statistics, the played-seed marks and the stored proofs ignores deleted rows; new games are written as before.
  - The saved game in progress is not touched (Resume still works).
  - In Settings (Gameplay tab) a row **Clear history and statistics** opens a confirmation modal that says what is
    cleared and that the game cannot undo it; keyboard and mouse.
- **Acceptance:** tests: an old database opens and gets the column with every row not deleted; clearing marks every
  row; statistics, history, played-seed marks and proofs are empty afterwards and fill again with new games; the saved
  game survives; the confirmation can be cancelled; every offered locale fits at 100 × 30.

### O-121 — Achievements: counters, rules and their storage

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26, narrowed 2026-12-07 (decision T-71).
- **Depends on:** O-120
- **Decision:** T-71 (replaces the design part of T-50)
- **Files:** `crates/core/src/achievements/**` (new), `crates/core/src/lib.rs`, `src/storage/{mod,schema,sqlite}.rs`,
  `src/storage/counters.rs` (new), `crates/tui/src/storage.rs` and `crates/tui/src/storage/**` (the trait),
  `docs/tech/architecture/**`, `docs/tech/decisions.md` (T-71), tests
- **Problem:** the game has no achievements, and nothing counts what a player did over all games.
- **Scope:**
  - **Counters.** A table `counters (key TEXT PRIMARY KEY, value INTEGER NOT NULL)`. A key is a stable name that never
    changes: `games_started`, `wins`, `restarts`, `wins_after_restart`, `win_streak`, `best_win_streak`, and per variant
    `started.<name>` and `won.<name>`, where `<name>` is a stable name per variant that core defines in one exhaustive
    match. A new counter is a new key, not a new column.
  - **Counter changes as data.** A change is a key and an operation: add one, set to zero, or keep the maximum (for
    `best_win_streak`). Which event makes which changes is O-159, where the events of O-158 meet the counters.
  - **One statement per change.** The storage applies the changes in one transaction with
    `INSERT … ON CONFLICT DO UPDATE`, never read, add and write back, so two windows do not lose a change. It returns the
    new values of the changed counters.
  - **Achievements.** A table `achievements (id TEXT PRIMARY KEY, earned_at INTEGER NOT NULL)`, written with
    `INSERT OR IGNORE`, so an achievement is never earned twice. An id is a stable name that never changes.
  - **Rules on counters only.** `trait Achievement { fn id(&self) -> &'static str; fn earned(&self, counters: &Counters)
    -> bool; }` in core, with one shared type `Threshold { id, counter, at_least }` and a registry list. The check takes
    the counters and the ids already earned and returns the newly earned ones; it looks at no history.
  - **The first five:**

    | Id | Condition | Icon (Unicode, WGL4) | Icon (ASCII) |
    |---|---|---|---|
    | `first_game` | `games_started` ≥ 1 | `☺` | `:)` |
    | `first_win` | `wins` ≥ 1 | `☼` | `*` |
    | `first_restart` | `restarts` ≥ 1 | `◊` | `<>` |
    | `win_after_restart` | `wins_after_restart` ≥ 1 | `‼` | `!!` |
    | `ten_wins` | `wins` ≥ 10 | `∞` | `10` |

    The icons are data of the registry for O-159; this card only carries them.
  - **Forever.** Counters and achievements are never deleted by the game: clearing the history and statistics (O-120)
    and a new game keep them. Only deleting the database removes them.
  - **No backward compatibility before the release (T-71).** The two tables are created where the schema is created, so
    an existing database gets them at the next start; nothing is computed from the old history, counters start at zero.
    Ids and keys a newer version wrote and this one does not know stay in the tables and are ignored.
  - The `Storage` trait gets `apply_counters`, `counters`, `earned_achievements` and `record_achievement`.
- **Out of scope:** the events and the observer (O-158), the screen, the icons on screen and the menu entry (O-159), the
  rest of the list (O-160).
- **Acceptance:** core tests per rule; a test that adding a `Threshold` to the
  registry needs no change to the check; storage tests: two storages on one file both add one and the counter is 2; an
  achievement recorded twice is stored once; clearing the history keeps counters and achievements; an existing database
  without the tables starts and gets them.

### O-158 — Events: one observer interface, a log and notifications

- **Owner:** Medium
- **Priority:** P2. Decision T-71.
- **Depends on:** none (runs beside O-121)
- **Files:** `crates/tui/src/events/**` (new), `crates/tui/src/app/{event,effects}.rs`, `crates/tui/src/app/**` (tests),
  `crates/tui/src/screens/board/status.rs`, `crates/tui/src/screens/main_menu.rs`, `crates/tui/src/lib.rs`,
  `docs/tech/architecture/**`, tests
- **Problem:** every feature that reacts to what the player does would hook into the screens on its own.
- **Scope:**
  - **One event type.** `AppEvent` in the TUI with the game events: game started, won, restarted, abandoned, each with
    the variant, whether a restart came before a win, and whether a move was made before an abandon. Interface events (a
    screen shown, the menu opened) come later, when a feature needs them.
  - **One observer interface and a dispatcher.** `trait Observer { fn on_event(&mut self, event: &AppEvent, out: &mut
    Outbox); }`. The dispatcher holds a list of observers and calls them synchronously in a fixed order. An observer does
    not call another one; what it produces (a notice) goes into the `Outbox`, and the app handles the outbox after the
    event, so no observer runs inside another.
  - **One place where events are made:** where the app already applies the effects of an action (`app/event.rs`,
    `apply(effect)`), not in widgets. A win is found only in `sync_board` (`app/persist.rs`), which `apply` calls at its
    end, so the won event is made there; and `apply` runs two or three times for one input (`app/event.rs` and the
    nested call in `app/effects.rs`), so events are collected while effects are applied and the observers are called
    **once, at the end of `App::handle`**, where the outbox is drained (analysis E, 2026-12-07, T-73).
  - **The log observer.** Every event at `debug` (for the developer); what a client or the front desk needs to read in a
    release build at `info` (for this card: a notice shown; O-159 adds an achievement earned). No personal data.
  - **Notifications.** A queue of notices in the app: an icon, a localization key with arguments, and a time. A notice
    stands at the right end of the `Now:` row on the board and in the status line of the main menu for a named constant
    of about 4 s, from the clock the tests control. Several wait in order and never overwrite each other. The text is
    plain, so a screen reader reads it; the icon only adds to it.
- **Out of scope:** the achievement and counter observers (O-159); interface events.
- **Acceptance:** tests: observers run in their order; an observer's notice is shown after the event, not inside it; two
  notices are shown one after the other; a notice ends after its time; the log writes one `debug` line per event; the
  board and the menu show a notice at 100 × 30 in every offered locale.

### O-159 — Achievements: the screen, the icons and the menu entry

- **Owner:** Medium
- **Priority:** P2. Decision T-71.
- **Depends on:** O-121, O-158
- **Files:** `crates/tui/src/screens/achievements.rs` (new), `crates/tui/src/screens/{mod,main_menu}.rs`,
  `crates/tui/src/events/**` (the counter and achievement observers), `crates/tui/src/glyphs.rs` (the icons),
  `locales/*/achievements.toml` (new), `locales/*/menu.toml`, `tests/integration/{audio,dev_bridge}.rs` (they count the
  menu entries), `dev/scenarios/**` (a scenario for the screen), `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`,
  `docs/tech/decisions.md` (T-71), tests
- **Scope:**
  - **Observers.** A counter observer maps each game event to its counter changes (a game started: `games_started` and
    `started.<name>` add one; a win: `wins`, `won.<name>` and `win_streak` add one, `best_win_streak` keeps the maximum,
    and `wins_after_restart` adds one after a restart; a restart: `restarts` adds one; an abandoned game with a move:
    `win_streak` to zero) and applies them through the storage; an achievement
    observer checks the registry on the new values, records the new ones and puts a notice into the outbox: icon and
    name, once. A storage error is logged once, there, and the game goes on. An achievement earned is logged at `info`.
  - **Screen.** An **Achievements** entry in the main menu opens a screen with every achievement of the registry: icon,
    name, condition, and the date it was earned or "not yet". Earned and not earned differ by a sign (the icon against
    `·`, ASCII `-`) as well as by colour, and by the words. Keyboard and mouse; it scrolls when it does not fit.
  - **Icons** are one cell: Unicode mode uses only WGL4 characters, ASCII mode only printable ASCII (the table in O-121).
    Colours only through theme tokens.
- **Acceptance:** tests for the counter changes of every event; a win, a restart and a first game each earn their achievement once and show one notice; the screen lists
  earned and not earned with signs in every theme and glyph mode; every offered locale fits at 100 × 30; the menu tests
  find the new entry; pictures of the screen in the PR.

### P6-14 — Klondike solver: best-first, a canonical draw-1 talon, safe cards stay home

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 6, Klondike part).
- **Depends on:** P6-12
- **Refactor:** runs after O-134; O-137 follows this card.
- **Files:** `crates/core/src/solver/klondike/{mod,position,steps}.rs` (161, 231, 184; add `heuristic.rs` rather than
  grow `position.rs`), `crates/core/src/solver/mod.rs` (strategy choice), `solver/tests/api.rs`,
  `docs/tech/decisions.md` (T-29), tests
- **Fix:**
  - `score()` (work left: cards not home, face-down cards weighted by depth, buried next-foundation cards) and
    `Strategy::BestFirst` for Klondike. An exhausted best-first search is still complete, so `Unwinnable` stays a proof.
  - Draw 1 (unlimited passes): the talon key is the **set** of talon cards, not the stock/waste split, because every
    talon card stays reachable and a play does not reorder the others. Draw 3 keeps the full order.
  - No `Down` step for a card that `is_safe`. The rule on `main` was too weak for that (and for sending the card home at
    once): a card coming back from a foundation could need the safe card as a base. The corrected rule also asks for the
    other foundation of its own color to hold at least `r - 2` cards for a card of rank `r`, ace = 0 (T-29).
- **Check while implementing (review 2026-11-25):** confirm that Klondike draw 1 has no hidden limit on passes
  through the stock (today `stock_status().recycles_left` is `None`, so unlimited); the talon key as a set of cards is
  only correct under that condition.
- **Acceptance:** seeds 0-199 draw 1 and draw 3: no verdict flips between `Winnable` and `Unwinnable`; Unknown falls
  (target on seeds 0-49 at 100k: draw 1 below 15 %, draw 3 below 18 %); every `Winnable` replays; pinned node counts
  updated knowingly; best-first memory at 100k nodes reported.

### P8-23 — Solver review: every game, and the packed position where it fits

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decisions T-59 and T-60 (moved from phase 8, the ID stays).
- **Depends on:** P6-14
- **Files:** `docs/tech/solver-review.md` (new), `crates/core/src/solver/**`, `crates/core/tests/**`,
  `docs/tech/architecture/**`, `docs/tech/decisions.md`
- **Scope:** the analysis of stored positions, memory and processor load of every solver. The changes it proposes belong
  to the cards P7-55, P6-16, P7-56, P6-15, P6-17, P7-13 and O-137.
- **Acceptance:** `docs/tech/solver-review.md` says for every game what is calculated and what is measured.

### P7-55 — Klondike solver: no repeated talon steps, a short depth-first pass

- **Owner:** Small
- **Priority:** P2. Solver review P8-23, decision T-60.
- **Depends on:** P6-14
- **Files:** `crates/core/src/solver/klondike/{mod,steps}.rs`, `crates/core/src/solver/tests/**`,
  `crates/core/tests/**`, `docs/tech/decisions.md` (T-29), tests
- **Scope:**
  - In draw 3 `talon_plays` makes the same step many times when `waste_len % 3 != 0`. A `u32` mask over `waste_len` ends
    that; the order of the remaining steps stays.
  - A short depth-first pass before the best-first search, inside the same budget. Its length is measured on seeds 0-199
    (2k, 5k and 10k positions) and only the best one is kept; if none lowers Unknown, the pass is not added.
- **Acceptance:** the mask alone changes no verdict, node count or move; with the pass no verdict flips between
  `Winnable` and `Unwinnable` and Unknown falls (target in draw 3 on seeds 0-49: below 18 %); every `Winnable` replays;
  time and Unknown before and after are in the PR.

### P6-16 — Golf and TriPeaks solvers: exact 64-bit keys, a proof by rank groups, lower budgets

- **Owner:** Medium
- **Priority:** P3. Solver review 2026-11-25 (item 7, Golf part) and P8-23, decision T-60.
- **Depends on:** P6-12
- **Refactor:** runs before O-137; share rank-group counting with tripeaks in `crates/core/src/solver/face.rs`.
- **Files:** `crates/core/src/solver/{golf,tripeaks}/**`, `crates/core/src/solver/{hash,face,mod}.rs`,
  `crates/core/src/solver/search/**`, `docs/tech/decisions.md` (T-45), tests
- **Scope:**
  - **Keys, as the first PR (done 2026-12-03, #379):** the visited set holds the whole position in one exact `u64` (Golf 30 bits, TriPeaks 37)
    instead of a 128-bit hash. Verdicts, node counts and moves stay the same.
  - **Dead test of Golf:** a position is dead when the remaining tableau ranks form more contiguous rank groups than
    chains can still start (`groups > stock_len + can_start_now`, where `can_start_now` is 1 when the current waste rank
    is adjacent to some rank still on the table, else 0): a chain plays ranks one apart, so it stays inside one group,
    and each chain starts from the waste or a stock card. Rank groups follow the engine's `games::golf::ranks_adjacent`:
    in oXySol a king and an ace are **not** adjacent (T-45), so groups do not wrap from king to ace.
  - **Budgets:** the lowest default budgets of Golf and TriPeaks that keep their results.
- **Acceptance:** the dead test checked against an exhaustive engine search on 50 small constructed positions; seeds
  0-999 give the same verdicts as today, Golf with fewer nodes; with the lower budgets seeds 0-49 stay at 0 % Unknown;
  time and peak memory before and after are in the PR (calculated target: at most 13.5 MiB each).

### P7-56 — Solver: one trait for packed words, 192 bits for FreeCell

- **Owner:** Medium
- **Priority:** P2. Solver review P8-23, decision T-60.
- **Depends on:** P6-14
- **Files:** `crates/core/src/solver/packed.rs`, `crates/core/src/solver/klondike/**`,
  `crates/core/src/solver/freecell/**` (new `layout.rs`), `crates/core/src/solver/search/**`,
  `docs/tech/architecture/**`, `docs/tech/decisions.md` (T-29), tests
- **Scope:**
  - The trait `Word` (`BITS`, `ZERO`, `get`, `set`) from `docs/tech/solver-review.md` with one implementation each for
    `u64`, `[u64; 2]` and `[u64; 3]`; `Packed`, `Writer` and `Reader` are generic over it. There is no 256-bit word:
    Spider needs at least 523 bits and gets its own store in P6-17.
  - Klondike moves from `u128` to `[u64; 2]`, the same bits at the same places.
  - FreeCell (132 bits) keeps its best-first positions in 192 bits, the rest are check bits.
  - A word size that no solver uses yet is added by the card that needs it.
  - The FreeCell layout is open to a cell count of 1 to 4 and to same-suit building (fewer parent bits), but this card
    implements neither: P7-10 and P7-11 add them when they need them (T-70).
  - It shares `crates/core/src/solver/search/**` with P7-58, so P7-58 starts only after this card is merged (T-70).
- **Acceptance:** the same verdicts, node counts and moves on seeds 0-199 for Klondike and FreeCell; a round trip of
  every position met on these seeds; a wrong bit is found by the check bits; peak memory of FreeCell measured (30.8 MiB
  before, calculated target 7.5 MiB); the time is at most 5 % worse.

### P7-58 — Spider search: positions in chunks, at most 32 MiB

- **Owner:** Medium
- **Priority:** P1. The first PR of P6-17, split off on 2026-12-05 (decision T-69); the memory limit of T-60.
- **Depends on:** P7-56 (both change `crates/core/src/solver/search/**`; this card starts after it is merged, T-70)
- **Files:** `crates/core/src/solver/search/weighted_best_first.rs`, `crates/core/src/solver/spider/**` (only where it
  stores positions), `docs/tech/decisions.md` (T-29), tests
- **Problem:** Spider with 4 suits keeps 244-486 MiB of positions during one search. T-60 allows at most 32 MiB per run,
  and a player's weak computer feels it.
- **Fix:** `weighted_best_first.rs` keeps its positions in `Chunks`, with `u32` indices and a flat store of 96 bytes per
  position, so Spider with 4 suits falls to about 20 MiB (calculated in `docs/tech/solver-review.md`).
- **Limits (T-70):** the budget stays 150,000 for every phase of `spider/multi.rs`; no phase is cut (an earlier design cut
  the weighted best-first phase to 110,000, which would lower the solve rate). `Chunks` is used from `best_first.rs` as
  it is, without moving it; one shared store for all drivers is P8-60. The goal stays at most 32 MiB per run (T-60); the
  limit for both lanes together is reached by scheduling in P8-31, not here
  (`docs/tech/solver-review-2026-12.md`).
- **Acceptance:** the search order, the verdicts and the node counts on seeds 0-49 (Spider 1, 2 and 4 suits) stay the
  same; the peak memory is measured before and after, alone, with nothing else running `cargo`, and stands in the PR and
  in T-29; the time per deal is at most 5 % worse.

### O-115 — Is it winnable? A check for the deal and for the current position

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** P5-05 (merged); moved to phase 6 on 2026-11-25 (owner: new solver features go to the next phase)
- **Decision:** T-47
- **Files:** `crates/core/src/solver/mod.rs` and the per-game `Position::from_piles` paths it already uses (a new entry
  point that solves the current position), `crates/tui/src/solver.rs`, `crates/tui/src/app/deals.rs` or a new
  `crates/tui/src/app/winnable.rs`, `crates/tui/src/input/table.rs`, `crates/tui/src/widgets/guide/**`,
  `crates/tui/src/screens/board/{guide_view,moves_panel}.rs`, `crates/tui/src/widgets/overlay/{guide_window,moves_window}.rs`,
  `src/` (the worker that answers the new query), `docs/tech/architecture/**` (solver contract),
  `docs/tech/decisions.md` (T-47), `locales/*/{board,help}.toml`, tests
- **Shared files:** `crates/tui/src/input.rs` if the key table needs it, `locales/en-US/*.toml`, `docs/tech/decisions.md`
- **Problem:** the player cannot ask whether the deal is winnable, nor whether the game can still be won from where they
  are now.
- **Fix:**
  - One action **Check: winnable?** that answers two questions at once:
    - **This deal:** the stored proof of the deal (T-30) when there is one, otherwise a fresh check from the start.
    - **From here:** a check of the current position (core gets an entry point that solves from the current piles and
      counters, with the same models, budgets and replay rule as T-29).
  - Each answer is **winnable**, **not winnable** (only after an exhausted search) or **unknown** (budget reached), with a
    sign as well as colour (`✓`, `✗`, `?` and ASCII forms).
  - It runs in the background through the `Solver` trait and never blocks input; a move, undo or new game cancels the
    check of the old position and clears the answer. A variant without a solver says the check is not available.
  - Where: a button in the guide panel and window (`g`) and in the moves panel and window (`v`), and the key `w` on the
    board. The button and the key are listed in the guide, the help keys and the footer hints where they fit.
  - The text says that "winnable" means solvable with every card known (T-29), so it is not a promise for a player who
    cannot see the face-down cards.
- **Statistics (owner, 2026-12-04, T-67):** the check is general information. It does not mark the game and does not count as a
  hint.
- **State (2026-12-04):** part A, the engine (`solve_from`, `search_from_piles`), is merged in #403. Part B, the interface with
  the key `w`, is open. `solve_from` knows the default rules only, so the interface asks `solver_covers` first and says that
  the check is not available for a game with changed rules.
- **Plan (solver review 2026-11-25):** a core entry point `solve_from(variant, seed, played: &[Move], budget)`:
  deal, replay `played`, build the model from `piles()` (plus `stock_status()` for the Pyramid recycles; nothing else is
  missing: Klondike foundation slots and the talon order are in the piles), search, and verify by replaying `played`
  and the line on a fresh deal; `solve` becomes `solve_from(.., &[], ..)`. This avoids cloning a `Box<dyn Game>`.
  In-play queries use their own worker lane, so they never wait behind a winnable-deal batch.
- **Shared core for P6-10 (review 2026-11-25):** split an internal search over a model built from `Piles`
  (`search_from_piles(variant, &piles, stock_status, budget)`, which can also return the best first move found when a
  best-first search runs out of budget) from the public `solve_from(...)`, which adds the replay of `played` and the final
  verification on a fresh deal. P6-10 needs the internal one for synthetic (sampled) worlds that match no real seed.
- **Acceptance:** core tests: the new entry point returns the same verdict as `solve` on a fresh deal, finds a won line
  from a mid-game position and replays it on the engine, and returns unknown on a tiny budget; TUI tests: `w` and both
  buttons start the check, the answer appears with its sign, a move clears it, an answer for an old position is ignored;
  the input never waits for the solver; every complete locale.

## Developer testing infrastructure: screenshots and the batch regression runner

Owner request 2026-11-21, built on the dev bridge of phase 6 (P6-07 to P6-09). The bridge writes real SVG and PNG
screenshots of the interface. It does this in-process and headless, with no terminal, GUI or system fonts, so a
multimodal agent can look at the screen in WSL2, CI, Linux, Windows or macOS (decision T-43). A JSON-lines scenario
file runs as a batch with numbered frames, a log and a manifest. A pack of baseline scenarios covers every screen.

Two parts of this already exist in `xtask/src/screenshots/`, behind `cargo xtask-art screenshots`, which renders the
player-site images:
- a converter from a Ratatui `Buffer` to a colour grid that resolves truecolour, 256-colour and 16-colour values
  (`grid.rs`);
- a monospace SVG writer that draws box-drawing and block glyphs as shapes, so the grid holds in any font (`svg.rs`,
  `shapes.rs`).

It also has its own scripted driver (`driver.rs`), which does the same job as `Headless` from P6-07. These cards move
the renderer into the dev feature and make `xtask` use it and `Headless`. Nothing is written twice.

### P7-06 — Screenshots: one SVG renderer for the dev bridge and the player site

- **Owner:** Medium
- **Depends on:** P6-07
- **Files:**
  - `crates/tui/src/headless/svg/**` (new, feature `dev`; moved from `xtask/src/screenshots/{grid,shapes,svg}.rs`)
  - `xtask/Cargo.toml` (feature `art` enables `oxysol-tui/dev`)
  - `xtask/src/screenshots/**` (uses the moved renderer, and `Headless` instead of `driver.rs`)
  - `docs/site/src/img/**` (only if the regenerated images change)
  - `docs/tech/architecture/**`
  - tests
- **Scope:**
  - `svg::render(buffer, options) -> String` is a pure function, with no files and no clock:
    - the exact `cols × rows` geometry and a fixed cell size;
    - theme background and colours resolved from truecolour, 256 and 16 colours;
    - `bold`, `dim`, `underline` and `reversed`;
    - box-drawing and block elements drawn as shapes, and card suit glyphs and ASCII mode as text.
  - `options` holds the font family, defaulting to `"oXySol Mono"` with a monospace fallback stack, the cell size, and
    an optional title.
  - The output is byte-identical for the same buffer and options: elements and attributes come in a fixed order, and
    numbers are formatted the same way every time.
  - The player-site animations stay in `xtask` and call the shared still renderer frame by frame.
- **Acceptance:**
  - `cargo xtask-art screenshots` regenerates the site images. They are byte-identical, or every difference is shown
    in the PR and explained.
  - Tests:
    - the SVG of a known buffer has `cols × rows` cells of the stated size;
    - bold, dim, underline and reversed produce the expected attributes;
    - an indexed and a 16-colour cell resolve to the expected RGB;
    - two renders of the same buffer are byte-identical.
  - `xtask/src/screenshots/driver.rs` is gone.

### P7-07 — Screenshots: deterministic PNG and image paths in the bridge `snapshot`

- **Owner:** Medium
- **Depends on:** P7-06, P6-08
- **Files:**
  - `Cargo.toml` (feature `dev-bridge` adds `resvg`, which is already a workspace dependency, with its `text` feature)
  - `src/dev_bridge/**`
  - `deny.toml` (only if a new transitive licence must be allowed; say which)
  - `docs/tech/architecture/**`
  - `tests/integration/dev_bridge.rs`
  - tests
- **Scope:**
  - The SVG of P7-06 is rasterized to PNG with `resvg`. The font database holds only the embedded `oXySol Mono`
    (`assets/fonts/oXySolMono-Regular.ttf`, `include_bytes!`) and never system fonts, so the same frame gives the same
    pixels on every OS.
  - The image size is the fixed cell size times the grid size, at an optional integer scale.
  - `snapshot` accepts `"svg_path"` and/or `"png_path"`, plus an optional `"scale"`. Each file is written atomically:
    to a temporary file in the same folder, then renamed.
  - The response adds an `images` list: the resolved path, the format, and the width and height in pixels.
  - A path that cannot be written is a command error (`ok: false`), not a crash.
  - Optional per-step capture: a `"capture": {"svg_path": ..., "png_path": ...}` field on any command writes the frame
    after that step.
- **Acceptance:**
  - Tests:
    - the PNG starts with the PNG signature and has the stated pixel size;
    - the SVG parses and has the stated `viewBox`;
    - the same frame written twice gives identical SVG bytes and identical PNG dimensions;
    - a failed write gives `ok: false`.
  - The PNG of a Klondike deal is attached to the PR. The owner checks by eye that the layout and colours match the
    terminal.
  - `cargo deny` passes.

### P7-08 — Batch runner: `--dev-script` and `--dev-out`

- **Owner:** Medium
- **Depends on:** P7-07, P6-09
- **Files:** `src/cli.rs`, `src/dev_bridge/**`, `docs/tech/architecture/**`, `tests/integration/dev_bridge.rs`, tests
- **Scope:**
  - `oxysol --dev-script <scenario.jsonl> --dev-out <dir>` (dev builds only) runs the file through the same bridge
    engine as `--dev-bridge`, with no `stdin` and no terminal.
  - Every `snapshot` saves numbered frames, `<dir>/frames/0001-<name>.svg` and `.png`. The name comes from an optional
    `"name"` field, else the `frame_id`.
  - The full structured log (P6-09) goes to `<dir>/logs.jsonl`.
  - `<dir>/manifest.json` holds:
    - the scenario path, seed, viewport sizes, frame list (file, `frame_id`, size) and errors;
    - the elapsed virtual time;
    - the build version.
  - A scenario with a failing command still writes the manifest, records the error, and exits with a non-zero code.
  - Output is byte-identical across runs, except the PNG bytes, which are only required to keep the same dimensions.
- **Acceptance:**
  - Integration tests run a short scenario and find:
    - the frames, with valid SVG and PNG headers and non-zero sizes;
    - `logs.jsonl` and `manifest.json`, with the expected fields.
  - A second run gives identical SVG files and an identical manifest.
  - A failing scenario gives a manifest with the error and a non-zero exit.

### P7-09 — Baseline scenario pack and the viewport runner

- **Owner:** Medium
- **Depends on:** P7-08
- **Files:** `dev/scenarios/*.jsonl` (new), `dev/scenarios/README.md` (new), `xtask/src/scenarios.rs` (new, `cargo xtask
  scenarios`), `xtask/src/main.rs`, `docs/tech/workflow.md` (the command), `.gitignore` (the output folder), tests
- **Scope:**
  - Scenarios, all with fixed seeds:
    - main menu, plain and with the language list open;
    - Help centred, docked right and docked left, on `Keys`, `Rules` and `Command line`;
    - Settings, Statistics, Choose a game;
    - a game of Klondike, Spider, FreeCell, Pyramid and Yukon, each with the side panels open and with `Quick options`
      open.
  - `cargo xtask scenarios [--viewport <cols>x<rows>]... [--out <dir>]` runs the pack through `--dev-script`, using
    the dev build. It is an `xtask` command, not a shell script (T-08). The default viewports are:
    - `80×24`, `120×40` and `160×50` from the request;
    - `100×30`, the real minimum (T-11).

    At `80×24` every scenario shows the too-small notice. That is the expected baseline there.
  - The output goes to `target/scenarios/<viewport>/<scenario>/`, which is not committed.
- **Acceptance:**
  - `cargo xtask scenarios` runs the whole pack at the four viewports without errors.
  - A test runs one scenario at one viewport and checks its manifest.
  - Running the pack twice gives identical SVG files.
  - The README lists every scenario and what it shows.

## Settings and quick options (review 2026-12-02)

The owner's remarks on the Sound tab, a review by Opus, and the owner's answers: decision T-56. The design with the
mock-ups, the row states and the place of every setting is in `docs/tech/settings-review.md`; read it before any card here.

Order of work:

1. Done: O-143, O-145, O-146, O-147, O-149 and O-151. The cards that share `screens/settings/**` run one at a time.
2. O-117 (done), O-119 and P6-10, one after another: they share the quick options window.
3. Done: P7-44, O-150 and P7-21. Next: O-144.

Sound and the general settings are in this phase; O-148 (layout faults) and O-152 (two windows) are in phase 8 (owner,
2026-12-02).

### O-143 — Settings: five tabs, no card preview on Sound and Gameplay

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02 (screenshot of the Sound tab).
- **Depends on:** none
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/snapshot.rs`, `crates/tui/src/app/path_tests.rs`, `locales/*/settings.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Why:** the first tab is still called "Audio & Visual" although sound has its own tab, it has 23 rows and scrolls, and the card preview means nothing beside sound settings.
- **Scope, tabs:** `Popular` (default), `Cards`, `Screen`, `Sound`, `Gameplay`, in this order. Polish: Popularne, Karty, Ekran, Dźwięk, Rozgrywka.
- **Scope, rows in order** (names change in O-149, not here):
  - Popular: Language, Theme, Low vision, Card size, Front style, Master volume, Music, Auto-finish.
  - Cards: Front style, Card face, Four-color deck, Back style, Card back, Card size, Table colour, Table feel, Aura style, Aura color, Aura size, Aura, Target marks.
  - Screen: Language, Low vision, Theme, Color vision, Interface size, Symbols, Colors, Full screen, Window size, Console font, Font face, Font size, Process priority.
  - Sound: Master volume, Sound style, Music, Music level, Music plays, the five genres, Game effects, its level, Win effects, its level, Menu effects, its level, the three celebrations.
  - Gameplay: Guide panel, Possible moves panel, Auto-finish, Quick move, the five game rules, Clear history.
- **Scope, indents:** Aura color, Aura size and Aura stand two columns in under Aura style; the levels, "Music plays" and the genres under their switch.
- **Scope, rows without effect:** "Win animation" and "Reduced motion" leave the screen. The saved fields stay. P7-21 brings Reduced motion back on Screen.
- **Scope, preview:** Sound and Gameplay draw no card preview and no note about a hidden one, and their list is centered. The other three keep today's behavior.
- **Out of scope:** dimming and skipping (O-147), the combined sound row (O-146), the site screenshots.
- **Acceptance:** every setting is on exactly one tab besides Popular; no tab scrolls at 100 × 30 in any locale; tabs work by keyboard and by mouse; the dev bridge reports the new tab ids; old saves load unchanged; the site and wiki pages name the new tabs.

### O-145 — Sound: a saved switch for all sound

- **Owner:** Small
- **Priority:** P2. Follow-up of O-142.
- **Depends on:** O-142
- **Files:** `crates/tui/src/audio/options.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/app.rs`, `crates/tui/src/app/effects.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `docs/tech/architecture/**`
- **Problem:** quick options switch sound off by setting the master volume to 0 and remember the level only in memory. After a restart the player's level is gone.
- **Scope:** new saved field `AudioOptions::enabled`. `Settings::audio()` hands over master 0 while it is off, so `src/audio` does not change. The quick options switch uses it; `sound_restore`, `restore`, `prepare_quick` and `reset_sound_restore` go. Setting a level above 0 switches the sound on. Until O-146 the Master volume row in Settings shows 0% while the sound is off, as it does with O-142.
- **Scope, old saves:** without the field, a master level above 0 loads as on. A master level of 0 loads as off with the default level.
- **Acceptance:** off, restart, on gives the player's level; both old-save cases; a test that the audio output receives master 0 while off; the Settings slider switches sound on when it is moved above 0.

### O-146 — Settings and quick options: one row per sound

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02: an effect that is off must not show an active volume.
- **Depends on:** O-143, O-145
- **Files:** `crates/tui/src/widgets/slider.rs`, `crates/tui/src/widgets/sound_row.rs`, `crates/tui/src/widgets/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`
- **Scope:** sound, music, game effects, win effects and menu effects are one row each: the word On or Off, the track and the percentage. The same widget draws them on Sound, on Popular and in quick options, where one Sound row and one Music row replace O-142's two.
- **Scope, input:** Enter, Space or a click on the label or word switches. Left and Right change the level by 5%; on a row that is off they switch it on at its remembered level. Home and End set 0 and 100. A digit or a click on the percentage opens the typed field in place of the percentage (Settings only). A click or drag on the track sets the level. Setting a level switches the row on.
- **Scope, look:** off shows the word and a light track (`░`, in ASCII `:`). The second number `[50]` goes.
- **Scope, footer:** a sound row names the arrows, the tab keys, Enter as on/off, and Back. "Clear history" does not name the arrows.
- **Scope, storage:** an input that does not change the value writes nothing.
- **Acceptance:** every input above by keyboard and by mouse, for on and off; on and off are told apart without color, in ASCII too; a drag inside one step saves once; rows and footer fit 100 × 30 in every locale at every interface size; old saves load unchanged.

### O-147 — Settings: rows that depend on a switch

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02.
- **Depends on:** O-146
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `locales/*/settings.toml`, `docs/tech/architecture/**`
- **Scope, dependencies** (one function names the switch that blocks a row): Sound off blocks every other row of the tab except the celebrations. Music off blocks "Music plays" and the genres. Aura style "Marks only" blocks Aura color, Aura size and Aura.
- **Scope, look:** a blocked row is dimmed and its value is in parentheses, in the two columns the arrows use on a focused row. Values stay aligned.
- **Scope, input:** Up, Down and the wheel skip blocked rows and wrap between the first and last reachable rows. A click on a blocked row moves the focus to the switch that blocks it and changes nothing.
- **Scope, focus:** the remembered focus of a tab moves to the nearest reachable row above when its row is blocked, also after a scroll-bar drag. When a list scrolls, the last reachable row also shows the blocked rows after it.
- **Scope, unavailable rows:** rows this computer cannot change stay reachable, because their description says why.
- **Scope, text:** the descriptions of Sound, Music and Aura style say that the rows below are disabled too.
- **Acceptance:** tests by keyboard, wheel and mouse in both directions, also when the last rows are blocked; a row blocked from quick options while it holds the tab's focus; blocked, active and unavailable are told apart in a text-only snapshot; Music in quick options follows the Sound row.

### O-149 — Settings: clear names and descriptions

- **Owner:** Small
- **Priority:** P2. Owner remark 2026-12-02: the sound style and the genres look like one choice.
- **Depends on:** O-147
- **Files:** `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/screens/settings/tests/**`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Scope, names (English / Polish; the other locales follow the meaning):** Master volume → Sound / Dźwięk; Sound style → Timbre / Brzmienie; Music plays → Where it plays / Gdzie gra; Front style → Face style / Styl awersów; Card face → Face color / Kolor awersów; Card back → Back color / Kolor rewersów; Table colour → Table color / Kolor stołu; Table feel → Table texture / Faktura stołu; Aura → Aura scope / Zakres aury; Colors → Color depth / Liczba kolorów; Console font → oXySol font / Czcionka oXySol; Font face → Font / Czcionka.
- **Scope, timbre values:** the known style ids get localized names: `default` is Soft / Łagodne, `retro` is Retro / Retro. An unknown id keeps the name of its `style.toml`.
- **Scope, descriptions:** Timbre says it changes how every effect and piece sounds, while the genres choose which pieces play. Back color no longer promises a pattern. Texts that mention "Console font" use the new name. en-US uses American spelling throughout ("color", "gray").
- **Acceptance:** no setting has two names across Settings, Popular and quick options; every locale has every key; every row fits 100 × 30.

### O-150 — Quick options: one rule, saved for all games

- **Owner:** Medium
- **Priority:** P1. Owner decision 2026-12-02 (T-56): it replaces "this game only" of P3-27.
- **Depends on:** O-146
- **Files:** `crates/tui/src/app.rs`, `crates/tui/src/app/**`, `crates/tui/src/headless/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/board/**`, `crates/tui/src/widgets/overlay/**`, `locales/*/board.toml`, `docs/tech/architecture/**`
- **Problem:** aids changed in Settings do not reach a resumed game, and the quick options window mixes choices for this game with choices for all games.
- **Scope:** every row of quick options, and `g` and `v` on the board, change the settings at once and save them. `App::quick`, `App::running`, `Effect::Quick`, `Effect::SaveAids`, `reset_quick`, "Save as default" and its status text go. The board draws with the settings.
- **Scope, window:** the order is Sound, Music, Aura, Target marks, Guide panel, Possible moves panel, Auto-finish, Quick move; the focus starts on Sound. The note says that changes work at once and are saved for all games. Close is the only button until O-119. Without a sound device the sound rows are dimmed and the description gives the reason.
- **Acceptance:** a game is paused, an aid is changed in Settings, the same game is resumed and follows it; `o`, Enter mutes and `o`, Enter restores the level; `g` and `v` survive a restart; every row by keyboard and by mouse; the window fits 100 × 30 in every locale at every interface size.

### O-151 — Menu sounds: emit the two existing cues

- **Owner:** Small
- **Priority:** P3. "Menu effects" does nothing today.
- **Depends on:** none
- **Files:** `crates/tui/src/app/**`, `crates/tui/src/screens/**`, `crates/tui/src/widgets/overlay/**`, `docs/tech/architecture/**`
- **Scope:** `MenuMove` when the focus moves in a menu, in Settings or in a dialog; `MenuSelect` when a row or button is activated. At most one cue per input. The board keeps its own cues. Both cues already exist in both sound styles.
- **Acceptance:** a test per screen that each input emits one cue on the menu channel; no cue when the focus does not move; "Menu effects" off silences both.

### O-144 — Settings: listen to a sample on the Sound tab

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** O-147, P7-44
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/app/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/test_doubles.rs`, `crates/audio/**`, `src/audio/**`, `locales/*/settings.toml`, `locales/*/help.toml`, `docs/tech/architecture/**`
- **Why:** music does not play on the Settings screen by default, so a change of timbre, genre or level cannot be heard there.
- **Scope:** the key of `Action::Pause` (`p`) and a footer button "p Listen" play a sample for the focused row, with the levels and the timbre on the screen. No new action and no right pane.
  - Sound and Timbre: a card placed, then a short win phrase.
  - Game, win or menu effects: one typical effect of that channel.
  - Win celebration: its win piece, at most 5 seconds; Random picks one.
  - Music and Where it plays: up to 10 seconds of a piece of an allowed genre. A genre: a piece of that genre, also when it is off.
- **Scope, switches:** a sample of an effects or music row plays also when that row is off, so the player can listen first. While Sound is off nothing plays and the reason line says so.
- **Scope, stopping:** `p` again, another row, another tab or leaving the screen stops the sample. A level change while it plays is heard at once. Background music pauses for the sample and then goes on.
- **Acceptance:** works by keyboard and by mouse; only one sample at a time; nothing is saved by listening; without a device the button is dimmed and the reason is shown.

## Sound: music genres, channels and win celebrations

Owner request 2026-12-01, analysed by Kimi K3.1 Pro and confirmed with the owner the same day. These cards are not exit
criteria of phase 7; they run alongside the cards above. Every card carries its tests, its `architecture.md` contract
update and its locale keys in every offered locale; every new control works by keyboard and by mouse, and sound,
colour and motion are never the only carrier of information.

Terms used by every card:

- **Sound style** stays what it is today (`assets/audio/<style>/style.toml`): the timbres and the cue files. A **music
  genre** is a separate axis: jazz, pop, electro, calm (retro goes with P7-44). "Music style" is not used anywhere.
- **Channels:** a **master** level and five channels, each with its own on/off switch and level: **music**, **game
  effects** (card and board cues), **win effects**, **menu effects** (menu and Settings navigation). Decision **T-54**
  (assigned to P7-14) records this model.
- **Celebration:** one of four win variants, drum roll 1-2 and trumpets 1-2 (P7-20 shipped seven; P7-44 reduces them);
  one id ties the animation and its own win piece. Fireworks, seen and heard, belong to every win.
- The sound is chiptune by design (T-17 stays: no SoundFont); P7-15 added a noise source for drums and crackle.

**Revised 2026-12-02 (owner, decision T-55).** Scores become `.mst` text with a manifest, instruments become roles that
every sound style defines, and the sound code moves to three crates. The design, the findings behind it and the role table
are in `docs/tech/architecture/audio.md`; read it with every card from P7-35 on. Dropped: P7-22, P7-26, P7-28, P7-30, P7-32, P7-33 and
P7-34.

Order of work, at most three cards at once:

1. Done: P7-14 to P7-18 and P7-20.
2. Done: P7-35 to P7-45, P7-52 and all nine pieces.
3. Done: P7-21, P7-23, P7-24, P7-51 and P7-19. Next: O-144.

### P7-14 — Audio channels: master plus music, game, win and menu effects

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** —
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/app/**` (where audio settings are
  applied), `crates/tui/src/screens/settings/**` (the existing four rows only), `src/audio/{mod,mixer}.rs`,
  `src/audio/mixer/tests.rs`, `locales/*/settings.toml`, `docs/tech/architecture/**` (`AudioSettings`, `SoundCue`),
  `docs/tech/decisions.md` (T-54), tests
- **Scope:**
  - `AudioSettings` and the persisted `Settings` get one nested audio part: `master: u8` and `music`, `game`, `win`,
    `menu`, each `{ enabled: bool, level: u8 }` (0-100). Every `SoundCue` belongs to exactly one effects channel:
    `MenuMove` and `MenuSelect` to menu, `Win` to win, the rest to game.
  - The mixer applies the channel level, then master, then the existing soft clip. Turning a channel off stops only
    that channel; the fixed music trim stays. A new `Audio` operation stops the sound of one channel now (used by
    P7-21 to silence a playing win sound).
  - Old settings read without loss (`#[serde(default)]`, no SQLite migration): `volume` becomes master, `cues` sets
    game, win and menu, `music` sets music; new levels default to 100 so the loudness does not change.
  - The Settings rows keep working: Volume edits master, Sound cues switches the three effects channels. The full
    controls come in P7-18.
  - T-54 in `decisions.md` records: the master plus five-channel model, the genre axis next to the sound style, the
    celebration ids, the separate entertainment RNG (P7-17, P7-20) and that T-17 (no SoundFont) stays.
- **Acceptance:** mixer tests for every channel level, master, clamping and "off stops only its channel"; settings tests
  that an old JSON reads into the same audible result; `NullAudio` accepts every new operation; no allocation in
  `Mixer::fill` (as today).

### P7-15 — Synth: a noise source with a simple filter

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01 (drums, fireworks crackle).
- **Depends on:** —
- **Files:** `src/audio/synth.rs`, `src/audio/synth/voice.rs`, `src/audio/synth/tests.rs`, `src/audio/style.rs`
  (the `waveform` values of `[programs.<n>]`), `src/audio/style/tests.rs`, `assets/audio/README.md`,
  `docs/tech/architecture/**`
- **Scope:** a `noise` waveform (deterministic pseudo-random generator, seeded per voice, no allocation) and an optional
  one-pole low-pass `cutoff` per program in `style.toml`, so a program can sound like a snare, a hi-hat or a crackle.
  Existing programs sound exactly as before (no `cutoff` = no filter).
- **Acceptance:** `render` stays deterministic (same input, same samples); tests for the noise range, the filter on a
  known signal and that both shipped styles render byte-identical output to before; the README documents both keys.

### P7-16 — Score compiler: several channels, velocity and a dynamics envelope

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01; the music pieces and the win sounds need it.
- **Depends on:** —
- **Files:** `xtask/src/midi/{mod,parse,write}.rs`, `xtask/src/midi/tests.rs`, `assets/audio/README.md`
- **Scope:** the text score format of `assets/audio/*/scores/*.txt` gains, compatibly:
  - **parts:** several named parts, each with its own program and MIDI channel, played together (a melody, a bass, a
    drum part on the noise program of P7-15), written as format 1 or merged format 0;
  - **velocity** per note or per bar, and **dynamics marks** (`pp` … `ff`, crescendo and diminuendo over a span), so a
    win sound can start quietly, swell and fade out;
  - every existing score compiles to the same bytes as before;
  - `cargo xtask midi` also compiles the shared folders `assets/audio/music/` and `assets/audio/win/`.
  If O-129 has landed, the error constructor lives in `xtask/src/midi/error.rs`; this card uses it and adds no
  `token:` field literal elsewhere.
- **Acceptance:** tests: every existing score gives identical `.mid` bytes; a two-part score with velocity and a
  crescendo gives the expected events; a syntax error names the line and the word; the README documents the syntax
  with one short example.

### P7-17 — Music catalog by genre and a random playlist

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14
- **Files:** `assets/audio/music.toml` (new), `assets/audio/music/**` (new; the two old loops move here),
  `assets/audio/{default,retro}/{style.toml,music.mid,scores/music.txt}` (the `[music]` table and the loops leave),
  `build.rs`, `src/audio/{bank,style,mixer,mod}.rs` and their tests, `crates/tui/src/audio.rs`,
  `crates/tui/src/settings.rs`, `crates/tui/src/app/deps.rs`, `src/main.rs` (the seed), `locales/*/audio.toml` (the
  genre names), `docs/tech/architecture/**`
- **Scope:**
  - `assets/audio/music.toml` lists every piece: `id`, `file`, exactly one `genre` from a fixed list (`jazz`, `pop`,
    `electro`, `calm`, `retro`) with locale keys for the names. A piece plays with the timbres of the selected sound
    style. The two existing `music.mid` loops move to `assets/audio/music/` (with their scores) and become catalog
    pieces: the Default loop in `calm`, the Retro loop in `retro`.
  - `build.rs` embeds `assets/audio/music/*.mid` and treats `music/` and `win/` (P7-20) as shared folders, never as
    sound styles in the style list.
  - Settings: the set of allowed genres (all by default; an empty set means no music) and where music plays: **in a
    game only** (default, as the current Settings text says) or **everywhere**.
  - The mixer holds the playlist of the allowed pieces, built outside the audio callback when settings change; when a
    piece ends it picks the next at random, never the same piece twice in a row while two or more are allowed.
  - The random choice uses its own injected seed, separate from the deal seeds, so music never changes which deals are
    dealt.
  - The build checks the catalog: unique ids, known genres, existing files that parse as MIDI.
- **Acceptance:** tests with a fixed seed: the exact order of pieces, no immediate repeat, one allowed piece repeats,
  none allowed gives silence; genre and place changes apply at once; a broken catalog fails the build with the entry
  named; no allocation in `Mixer::fill`.

### P7-18 — Settings: a Sound tab with sliders, a typed value and every switch

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14, P7-17
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/**` (a slider widget, new),
  `crates/tui/src/settings.rs`, `crates/tui/src/app/**`, `locales/*/settings.toml`, `locales/*/help.toml`, tests
- **Scope:**
  - A new **Sound** tab; the audio rows leave the Audio & Visual tab. Rows: sound style; master; for music, game,
    win and menu effects each an on/off switch and a level; the allowed genres (one switch per genre); where music
    plays; the allowed celebration families (fireworks, drum roll, trumpets, at least one stays on); the win animation
    on/off; reduced motion.
  - **Slider widget** (reused by P7-21): a track with the percentage, steps of **5%**, Left/Right, Home/End for 0 and
    100, mouse click and drag on the track; focus visible without colour; ASCII fallback.
  - **Typed value:** next to each Settings slider a field takes a number from 0 to 100 (keyboard entry, Enter applies,
    Esc cancels, invalid input is refused with a visible message, not clamped silently). The win screen has the slider
    only (P7-21).
  - Unavailable audio keeps every row visible with the existing reason.
- **Acceptance:** tests for every row by keyboard and by mouse, the 5% steps and the bounds, typed values 0, 100, out of
  range and non-numeric, persistence after restart, and that every offered locale fits at 100 × 30.

### P7-19 — Menu sounds: emit the existing cues, add five per sound style

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-44, O-151
- **Files:** `assets/audio/default/*`, `assets/audio/retro/*`, `assets/audio/manifest.toml`, `crates/tui/src/audio.rs`, `crates/tui/src/app/**`, `crates/tui/src/screens/**`, `crates/tui/src/widgets/overlay/**`, `src/audio/**`
- **Scope:** five new cues as `.mst`, beside the two that O-151 emits, all with the
  tag `interface`: **open** (a menu, a modal or a tab), **back** (close, Esc), **toggle** (a switch changes), **step** (a
  slider or a value changes; it plays on the channel being adjusted, so the new level is heard), **unavailable** (an inert
  row or a disabled action). One short score per cue and per style, under 0.3 s, never louder than `menu_select`.
- **Acceptance:** both styles define every cue; tests that each cue is emitted by its action and plays on its channel only;
  every cue has a visible counterpart (sound is never the only feedback).

### P7-20 — Win celebrations: seven ids and a random choice

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14
- **Files:** `crates/tui/src/celebration/**` (new), `crates/tui/src/app/**`, `crates/tui/src/app/modal.rs`,
  `crates/tui/src/widgets/overlay/win.rs`, `crates/tui/src/audio.rs`, `src/audio/{bank,style}.rs`,
  `assets/audio/win/` (new, shared by both styles), `build.rs`, `docs/tech/architecture/**`, tests
- **Scope:**
  - `CelebrationId`: `Fireworks1..3`, `DrumRoll1..2`, `Trumpets1..2`. A registry maps each id to its frames, its
    caption key and its win sound. The seven win sounds are **shared** by both sound styles (`assets/audio/win/*.mid`)
    and play with the timbres of the selected style.
  - On a win `App` picks an id at random from the allowed families (P7-18 setting), never the same id twice in a row,
    with its own injected seed (not the deal seed); audio availability never changes the choice.
  - This card wires one variant end to end with a static frame and a placeholder sound; P7-21 animates, P7-22 to P7-24
    add the content.
- **Acceptance:** tests with a fixed seed: the exact sequence of ids, no immediate repeat, only allowed families; the win
  sound plays on the win channel; game effects never trigger it.

### P7-21 — Win screen: the animation, Skip and the win-sound controls

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-44
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/app/**`, `crates/tui/src/widgets/overlay/**`, `crates/tui/src/input/table.rs`, `crates/tui/src/action.rs`, `locales/*/common.toml`, `locales/*/help.toml`, `crates/tui/src/screens/settings/**`, `locales/*/settings.toml`
- **Scope:**
  - The celebration plays as short text frames on the existing 200 ms tick with the injected clock, for at most 4 s, then
    stands still. The "You won" text and the buttons are there from the first frame; nothing waits for the win piece.
    **Skip** (a button and Esc) ends the animation and stops the win sound; closing the dialog stops it too.
  - **Reduced motion:** the final static frame at once; the sound follows only its own switches. Its row returns on
    the Screen tab, after Interface size (O-143 hid it while it did nothing).
  - **Win-sound controls on the win screen**, each a button with a key shown in the help and the footer:
    - mute the win sound **now** (this game only, the setting is unchanged);
    - mute it **always** (turns the win channel off in Settings), and **on** again (the same key toggles back);
    - a **win volume** slider (the P7-18 widget, slider only, no typed value), saved to Settings; **Shift with +/-**
      changes it by 5%.
  - Proposed keys (the implementer checks them against `input/table.rs` and keeps help and footer in sync): `x` mute
    now, `X` win sound always off / on, `+` and `-` the win volume. Any change is named in the PR.
- **Acceptance:** headless tests on the virtual clock: frames advance, Skip by key and by mouse, the static path for
  reduced motion; every win-sound control by key and by mouse and its effect on the mixer and on Settings; core
  untouched; every offered locale fits at 100 × 30.

### P7-23 — Win animation: fireworks on every win

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-21
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `locales/*/common.toml`
- **Scope:** firework frames shown with each of the four celebrations, in Unicode and in ASCII, colours only through theme
  tokens, with a final static frame for reduced motion.
- **Acceptance:** deterministic snapshot tests at 100 × 30 and in the low-vision mode; readable without colour.

### P7-24 — Win animations: drum roll and trumpets, two variants each

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-23 (same registry file)
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `locales/*/common.toml`
- **Scope and acceptance:** opening frames for each of the four ids, before the fireworks; otherwise as P7-23.

### P7-35 — Sound output: survive device changes and small glitches

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** —
- **Files:** `src/audio/output.rs`, `src/audio/mod.rs`, `crates/tui/src/audio.rs`, `crates/tui/src/app/event.rs`, `tests/integration/audio.rs`, `docs/tech/architecture/**`
- **Scope:** `DeviceChanged`, `Xrun` and `RealtimeDenied` do not end the output. Any other error drops the stream. A new `Audio::tick` (default empty), called on `Input::Tick`, reopens the device at most every 2 s with the last settings.
- **Acceptance:** tests of the error classification, and of reopening and throttling with a fake opener. A manual device switch on Windows is described in the PR.

### P7-36 — Crate `oxysol-music`: sequence and synthesizer leave `src/`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** —
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/music/**`, `src/audio/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/architecture/**`, `docs/tech/workflow.md`
- **Scope:** a pure move, plus the `Role` and `Hit` enums with names and GM numbers. Also the dev `opt-level`, and narrower `assets/audio/` selection.
- **Acceptance:** the moved tests pass unchanged; architecture tests pin the dependencies.

### P7-37 — Synth for 4 to 8 parts

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-36
- **Files:** `crates/music/src/**`, `src/audio/mixer.rs`, `src/audio/style.rs`, `assets/audio/README.md`, `docs/tech/architecture/**`
- **Scope:** 32 voices; steal the quietest released voice, then the oldest; a 2 ms fade on every cut; band-limited saw; `sweep` and `sweep_time`; remove looping.
- **Acceptance:** every shipped cue renders bit-identically from an idle synth. The sample step of finding 6 is at most 0.03. Saw C6 has at most −28 dB of non-harmonic energy. `fill` does not allocate.

### P7-38 — Crate `oxysol-mst`: grammar, parser and MIDI compiler

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-36
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/mst/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/architecture/mst.md`, `docs/tech/architecture/**`, `docs/tech/workflow.md`
- **Scope:** the format of `docs/tech/architecture/audio.md` without formatter and rules; the specification moves to `docs/tech/architecture/mst.md`.
- **Acceptance:** the example compiles to the expected events. One run reports every problem with line and column. Random input never panics. Tempo limits are tested.

### P7-39 — `.mst` formatter and checker rules

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-38
- **Files:** `crates/mst/src/**`, `docs/tech/architecture/mst.md`
- **Acceptance:** formatting is idempotent, keeps comments and never changes compiled bytes. Each rule has a passing and a failing sheet.

### P7-40 — `cargo xtask mst`: fmt, build, check and the SHA-512 manifest

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-39
- **Files:** `Cargo.toml`, `Cargo.lock`, `xtask/Cargo.toml`, `xtask/src/main.rs`, `xtask/src/error.rs`, `xtask/src/check.rs`, `xtask/src/mst/**`, `.gitattributes`, `assets/audio/manifest.toml`, `docs/tech/workflow.md`, `docs/tech/architecture/**`
- **Scope:** `mst fmt [--check]`, `mst build`, `mst check`. `mst check` joins the static gates of every `cargo xtask check` mode. The new dependency is `sha2`, already in `Cargo.lock` at 0.10.9.
- **Acceptance:** fixtures prove that a changed sheet, `.mid`, hash or title, and an orphan, each fail with the file named.

### P7-41 — Roles in both styles; every score becomes `.mst`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-37, P7-40
- **Files:** `assets/audio/**`, `crates/music/src/**`, `crates/mst/src/rules.rs`, `src/audio/**`, `crates/tui/src/audio.rs`, `xtask/src/midi/**`, `xtask/src/main.rs`, `xtask/src/error.rs`, `.codacy.yml`, `docs/tech/architecture/**`
- **Scope:** `Kit` replaces `Programs`. The 18 cues, two loops and placeholder become `.mst` next to their `.mid`. `scores/`, `xtask midi`, `SoundCue::Win` and both per-style `win` cues go, since no screen emits `Win`.
- **Acceptance:** the PR quotes a one-off sample-by-sample comparison of all 18 cues. A permanent test pins each cue's notes and timbre. A style missing a role fails.

### P7-42 — Crate `oxysol-audio`, part 1: library, tags, settings and engine

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-41
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/audio/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/architecture/**`, `docs/tech/workflow.md`
- **Scope:** the `oxysol-audio` part of "Architecture" in `docs/tech/architecture/audio.md`, except the device. The game does not use it yet.
- **Acceptance:** tests for tag rules and levels, playlist order by seed, and scenes. Also: a style change keeps piece and position, a win fades the music out and resumes it, or leaves it playing when that setting is off, 20 cues never cut a win, and `fill` does not allocate.

### P7-43 — Crate `oxysol-audio`, part 2: device and switch-over

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-35, P7-42
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/audio/**`, `build.rs`, `src/audio/**`, `src/main.rs`, `tests/integration/audio.rs`, `tests/architecture/main.rs`, `assets/audio/music.toml`, `assets/audio/default/style.toml`, `assets/audio/retro/style.toml`, `assets/audio/README.md`, `xtask/src/affected.rs`, `xtask/src/check.rs`, `AGENTS.md`, `docs/tech/architecture/**`, `docs/tech/workflow.md`
- **Scope:** `Player` with the command queue, reopening from P7-35, and `build.rs` embedding what the manifest lists. The old mixer, bank, catalog and `[cues]` go. Check the sleep suspicion; if confirmed, pause the stream after 60 idle seconds (5 in the first version of this card; a Bluetooth or HDMI output may wake slowly and cut the start of a cue). Reopening the device must not block the interface thread; check repeated reopening without a device on Linux.
- **Acceptance:** every `SoundCue` resolves in every style; builds without `audio` still say `NotBuilt`; no mutex in the callback.

### P7-44 — Sound settings: four genres, four celebrations, menu music

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-43, O-147
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/celebration_tests.rs`, `src/audio/**`, `locales/*/audio.toml`, `locales/*/common.toml`, `locales/*/settings.toml`, `docs/tech/architecture/**`
- **Scope:** remove the retro genre and the fireworks family; `CelebrationId` has 4 values. At least one genre stays on: the last one refuses and the reason line says so. The two celebration switches become one row "Win celebration" with Random, Drum roll and Trumpets; the saved fields stay, and both families on means Random. `music_place` keeps its saved values but now means "game only" or "game and main menu". Menu music covers every screen outside the board. The saved field of "Win animation" goes; its row left the screen in O-143. New switch "Fades on a win" (Polish "Cichnie po wygranej") under Music, on by default: the music fades out for the win piece and returns after it.
- **Acceptance:** old saves load, with "Fades on a win" on. A save without any genre loads as all. The new switch works by keyboard and by mouse. A save that allowed only retro or only fireworks gets everything allowed. Every locale fits 100 × 30.

### P7-45 — Hear and measure a sheet: `mst render`, piece tests, author guide

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-42
- **Files:** `xtask/Cargo.toml`, `Cargo.lock`, `xtask/src/main.rs`, `xtask/src/affected.rs`, `xtask/src/mst/**`, `assets/audio/README.md`, `AGENTS.md`, `docs/tech/architecture/**`, `docs/tech/architecture/mst.md`, `docs/tech/workflow.md`
- **Scope:** `mst render <file> [--style <id>]` writes a WAV under `target/audio/` and prints length, voices, peak and loudness per section. Tests render every piece in every style. The guide covers write, fmt, check, build, render.
- **Acceptance:** tests require at most 32 voices, peak before the limiter at most 1.0, at most 4 dB between styles, and silence at the end.

### P7-52 — `.mst`: every piece says what it conveys

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-41
- **Files:** `crates/mst/src/**`, `xtask/src/mst/**`, `assets/audio/music/**`, `assets/audio/win/**`, `assets/audio/manifest.toml`, `docs/tech/architecture/mst.md`
- **Scope:** a header `description "<text>"` after `title`: one sentence about what the piece conveys. It is required for `music` and `win` and not allowed for `effect`, 20 to 160 characters. It changes no sound, so the version stays 1 and the `.mid` files do not change. `mst check` and `mst build` report two sheets with the same description. The two loops and the placeholder get one each.
- **Acceptance:** tests for a missing, doubled, too short, too long and not allowed description and for two equal ones; `fmt` puts it after `title`; the compiled bytes of a sheet are the same with any description.

### Every piece: P7-25, P7-27, P7-29, P7-31, P7-46 to P7-50

One PR per piece. The two pilots, P7-25 and P7-47, come first; the owner listens to both in both sound styles before the
other seven start.

- **Music structure:** intro, chorus, verse, chorus, verse, chorus, outro; 60-120 s; at least 4 instruments at once in
  every chorus and verse.
- **Win structure:** the solo instrument alone plays two short lines, then the rest joins for two main lines one after the
  other (at least 4 instruments and fireworks), and the solo instrument alone closes. 8-15 s, quiet start and end.
- **Sets:** a set is four in-game pieces, one per genre. This phase writes the first set, phase 8 the second (P8-09 to
  P8-12) and phase 9 the third and fourth (P9-08 to P9-15).
- **Description:** every card names one sentence about what the piece conveys. It is the goal of the composer: read it
  first, and choose tempo, harmony, rhythm, instruments and melody to serve it. The sheet carries the same sentence in its
  `description` header (P7-52). The owner may change a sentence until its card starts.
- **No copies:** read the sheets and descriptions of the earlier pieces of the same genre, or of all win pieces. The new
  piece has its own melody, chord order, bass and drum pattern, and a different tempo. The PR says in two or three
  sentences how the music serves its description and how it differs from those pieces.
- **Original music**, no quotation of an existing tune. Titles are working titles until the owner accepts them.
- **Acceptance (each):** `cargo xtask check --quick` and the piece tests pass; the PR attaches WAV files in both styles
  and states the size change.

### P7-25 — Jazz piece, the pilot

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-45, P7-52
- **Files:** `assets/audio/music/jazz_1.mst`, `assets/audio/music/jazz_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; working title "Blue Tableau".
- **Description:** "A small bar after midnight: one lamp over the table and an unhurried player who smiles at a good card."
- **Acceptance:** as "Every piece" above.

### P7-27 — Pop piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/pop_1.mst`, `assets/audio/music/pop_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; working title "Open Columns".
- **Description:** "The first empty column: the table opens, and suddenly everything is possible."
- **Acceptance:** as "Every piece" above.

### P7-29 — Electro piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/electro_1.mst`, `assets/audio/music/electro_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; working title "Stock Pulse".
- **Description:** "A machine that deals cards: precise and steady, until its rhythm carries the player along."
- **Acceptance:** as "Every piece" above.

### P7-31 — Calm piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/calm_1.mst`, `assets/audio/music/calm_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; working title "Quiet Foundation".
- **Description:** "A tidy table in the morning light: every card finds its place and the breath slows down."
- **Acceptance:** as "Every piece" above.

### P7-46 — Main-menu piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner; P7-44 to be heard in the game
- **Files:** `assets/audio/music/menu_1.mst`, `assets/audio/music/menu_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `main-menu`; working title "First Deal".
- **Description:** "A fresh deck on a clean table: a friendly welcome, some curiosity, and nothing decided yet."
- **Acceptance:** as "Every piece" above.

### P7-47 — Win piece: drum roll 1, the pilot

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44, P7-45, P7-52
- **Files:** `assets/audio/win/drum_roll_1.mst`, `assets/audio/win/drum_roll_1.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo snare roll; tag `drums`; working title "Full Table".
- **Description:** "A circus tent holds its breath, then the whole audience jumps up and cheers."
- **Acceptance:** as "Every piece" above.

### P7-48 — Win piece: drum roll 2

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/win/drum_roll_2.mst`, `assets/audio/win/drum_roll_2.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo snare roll; tag `drums`; working title "Last Card Home".
- **Description:** "A parade turns into its home street: relief and pride after a long way."
- **Acceptance:** as "Every piece" above.

### P7-49 — Win piece: trumpets 1

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/win/trumpets_1.mst`, `assets/audio/win/trumpets_1.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo trumpet (`brass`); tag `trumpets`; working title "Kings in Order".
- **Description:** "A royal court takes its places one by one: solemn, dignified, and proud of the order."
- **Acceptance:** as "Every piece" above.

### P7-50 — Win piece: trumpets 2

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner; P7-49
- **Files:** `assets/audio/win/trumpets_2.mst`, `assets/audio/win/trumpets_2.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo trumpet (`brass`); tag `trumpets`; working title "Royal Finish".
- **Description:** "Riders cross the finish line side by side: fast, out of breath, and laughing."
- **Acceptance:** as "Every piece" above.

### P7-51 — Remove the old loops and the placeholder

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** all nine pieces
- **Files:** `assets/audio/music/default.mst`, `assets/audio/music/default.mid`, `assets/audio/music/retro.mst`, `assets/audio/music/retro.mid`, `assets/audio/win/fireworks_1.mst`, `assets/audio/win/fireworks_1.mid`, `assets/audio/manifest.toml`, `assets/audio/README.md`, `build.rs`, `src/audio/**`, `crates/audio/src/library.rs` (the doc example), `xtask/src/mst/**`, `xtask/src/affected.rs`, `docs/tech/architecture/**`, `docs/tech/architecture/mst.md`, `docs/tech/architecture/audio.md`, `docs/tech/workflow.md`
- **Scope:** the old loops and the placeholder go, and the build fails when a music genre has no in-game piece.
- **Acceptance:** the `LEGACY` list and the placeholder fallback no longer exist; all checks pass.

### O-142 — Quick options: volume and sound off

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** none
- **Files:** `crates/tui/src/**`, `locales/**`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, `docs/task_list/phase-07.md`
- **Scope:** two rows in the quick options window: Sound (on or off) and Master volume (slider). Off sets the master volume to 0 and on restores the last level. Both work at once and are saved at once for every game; the aids stay choices of the running game.
- **Acceptance:** both rows work by keyboard and by mouse, including a drag; the level returns after off and on, also when the window was closed in between; the aids of the running game are not saved by a sound change; the window fits 100 x 30 at every interface size.

## Static analysis (Codacy, 2026-12-01)

Codacy reported 30 "critical" security findings. Three independent triages (Kimi K3.1 Pro, DeepSeek V4.1 Flash,
GLM-5.3), checked by the orchestrator, agree:

- 28 × "Hardcoded tokens" (rule `codacy.yaml.security.hard-coded-tokens`) are false positives: `Token` (theme palette,
  stats status line, card-style manifest) is the semantic colour-slot enum, the MIDI `token:` the offending score word of
  a syntax error, `id-token: write` the OIDC permission that Pages deploys and build attestations require. Approach
  (owner, 2026-12-01): the 24 recurring findings are isolated in data-only files — the only two paths a new central
  `.codacy.yml` excludes; the 4 single ones are dismissed in the Codacy UI and recorded in the same file. Card O-129.
- 2 × "use defusedxml" in `xtask/fonts/build_font.py` are true but negligible: a developer-only tool that parses
  repository SVGs. CPython's expat refuses external entities and limits entity amplification (checked on CPython 3.14.7,
  expat 2.8.2), but the SVG contract needs no DTD, so the reader rejects one. Card O-128.

### O-128 — Font builder: reject a DOCTYPE or an entity in a glyph SVG

- **Owner:** Small
- **Priority:** P3. Codacy findings of 2026-12-01 (Bandit B405/B314, Semgrep `use-defused-xml`).
- **Depends on:** none
- **Files:** `xtask/fonts/build_font.py`, `xtask/src/fonts/tests.rs`
- **Scope:**
  - `read_root` reads the file as bytes and raises `BuildError(path, ...)` naming the rule when the document contains
    `<!DOCTYPE` or `<!ENTITY` (ASCII, case-insensitive), before `ET.parse`; the `ET.ParseError` → `BuildError` mapping
    stays.
  - No new dependency: `defusedxml` is not added to `xtask/fonts/requirements.txt` (all glyph SVGs are repository files
    and the style guide allows only `<svg viewBox>` and `<path d fill>`).
- **Acceptance:**
  - `cargo xtask fonts` on the current tree builds the same glyph set (the same `built … card glyph(s)` count) and a
    byte-identical font.
  - A glyph SVG with `<!DOCTYPE svg [<!ENTITY a "M0 0">]>` makes the command fail with one line that names the file and
    the rule, a non-zero exit code and no font written; covered by a test next to the existing font-builder tests
    (ignored like them when Python is missing).
  - The two Codacy XML findings may stay open (the import is unchanged); the PR says so, and the owner marks them as
    fixed by mitigation.

### O-129 — Hardcoded tokens: data-only files and one central `.codacy.yml`

- **Owner:** Small — every change is a mechanical move (one `impl` block, one enum plus a constructor, rewritten call
  sites) with no behaviour change, and the existing theme and MIDI tests cover both areas unchanged.
- **Priority:** P3. Codacy findings of 2026-12-01 (rule `codacy.yaml.security.hard-coded-tokens`, a regex over `*token*`
  names).
- **Depends on:** none (may land before or after O-128)
- **Files:** `.codacy.yml` (new, repo root), `crates/tui/src/theme/token_data.rs` (new),
  `crates/tui/src/theme/palette.rs`, `crates/tui/src/theme/mod.rs`, `xtask/src/midi/error.rs` (new),
  `xtask/src/midi/mod.rs`, `xtask/src/midi/parse.rs`
- **Scope:**
  - **One central exceptions file.** `.codacy.yml` (leading `---`, as the Codacy spec requires) is the single place
    every Codacy exception and its reason lives — no inline `nosemgrep` comments anywhere. Its
    `engines.<engine>.exclude_paths` lists exactly two paths, each a file, never a directory or a glob:
    `crates/tui/src/theme/token_data.rs` and `xtask/src/midi/error.rs`. The engine key (expected `opengrep`: Codacy
    replaced Semgrep with Opengrep in 2026-02, and the rule fires across Rust and YAML, so not Bandit or Pylint) is
    confirmed by the implementer against the Codacy docs and the tool name on the finding, and recorded in the PR.
    Every exclusion carries a YAML comment with the rule id and message, the excluded file, why it is a false positive
    (`Token` is the semantic colour-slot enum of the theme, not a credential; the MIDI `token` is the offending score
    word a syntax error quotes), the rule "this file holds only inert data; do not add logic here", the date 2026-12-01,
    and when to revisit (when the token set or the score syntax changes, or when Codacy offers pattern-level config).
    A comment block "dismissed in the UI" records the four single findings with file, line context, rule and reason, so
    the record stays central although the dismissal happens in the Codacy UI. The PR notes that adding a config file
    makes Codacy ignore the repository's UI "Ignored files" settings.
  - **Theme, 19 findings (`crates/tui/src/theme/palette.rs` lines 64-87, the `Token::ALL` array).** `Token::ALL`
    (palette.rs:63-88) and `Token::name` (the name table, palette.rs:90-118) move into a new data-only file
    `crates/tui/src/theme/token_data.rs`, an inherent `impl Token` block in another module of the crate, so every
    `Token::…` path keeps working. Only these two move: they are the same kind of pure per-variant data table, and the
    name table is one heuristic tweak away from the same findings. `from_name` (palette.rs:120-123) is logic and stays;
    the contrast pairs `TEXT_PAIRS`, `GRAPHIC_PAIRS`, `MARK_PAIRS` (palette.rs:155-195) stay too — they are the palette
    contract, not the token vocabulary, and Codacy did not flag them. `theme/mod.rs` declares the new module in its
    alphabetical list. The new file opens with a `//!` doc comment: data only, excluded from one Codacy engine in
    `.codacy.yml`, no logic here.
  - **MIDI, 5 findings (`xtask/src/midi/parse.rs` lines 163, 170, 203, 230, 238, the `token:` of `MidiError::Syntax`).**
    `MidiError` moves from `xtask/src/midi/mod.rs` (the enum at lines 15-41, the `Syntax` variant at 16-22) into a new
    `xtask/src/midi/error.rs` that holds only the error enum and one constructor, for example
    `MidiError::syntax(path, line, token, message)`, which builds the `Syntax` variant. `mod.rs` re-exports it
    (`pub use error::MidiError;`), so `crate::midi::MidiError` (`xtask/src/error.rs:13`) and `super::MidiError`
    (`write.rs`, `parse.rs`, `tests.rs`) keep their paths. `parse.rs` calls the constructor at all twelve
    `MidiError::Syntax { … }` sites (parse.rs:160-258), so no `token:` field literal remains there. The field name
    `token` stays — it is interpolated into the `#[error]` message of the variant (mod.rs:16) and is the natural parser
    term; renaming a field to dodge a regex is worse than isolation unless the new name is genuinely clearer, and here it
    is not. The implementer confirms this or justifies a rename in the PR. The struct literal in
    `xtask/src/midi/tests.rs:172` was never flagged and stays. `error.rs` opens with the same kind of `//!` doc comment
    as the theme file.
  - **Single findings, no isolation.** `crates/tui/src/screens/stats/status.rs:44` and
    `crates/tui/src/card_style/manifest.rs:139` (`Token` again) and `.github/workflows/site.yml:19`,
    `.github/workflows/release.yml:138` (`id-token: write`) are not isolated and not path-excluded: the owner dismisses
    them one by one in the Codacy UI with the reasons recorded in `.codacy.yml`. The workflow permission cannot move
    out — a reusable workflow still needs the caller job to grant `id-token: write` — and excluding workflow files would
    silence the workflow-injection rules, which have real value there.
  - The XML findings in `xtask/fonts/build_font.py` belong to O-128 and are out of scope here.
- **Acceptance:**
  - No behaviour change: `cargo xtask check --quick` passes, and the existing theme tests
    (`crates/tui/src/theme/tests.rs`, `manifest_tests.rs`) and MIDI tests (`xtask/src/midi/tests.rs`) pass unchanged.
  - The two excluded files hold no functions with logic beyond trivial constructors — `token_data.rs` two const data
    tables, `error.rs` the enum and the `syntax` constructor — and both open with the `//!` data-only doc comment.
  - Every excluded path in `.codacy.yml` exists and is a file; no directory, no glob; each exclusion has its comment with
    rule, reason, date and revisit condition.
  - The file sizes of AGENTS.md hold (`palette.rs` shrinks from 269 lines; each new file stays far below 300).
  - After merge the owner runs a Codacy analysis: the 24 isolated findings are gone, the 4 single ones are dismissed in
    the UI with the reasons from `.codacy.yml`, and the XML findings of O-128 are unaffected.

## Code quality: Codacy round 2, test helpers and the solver refactor (2026-12-01)

A jscpd measurement at Codacy's 40-token setting finds 5.6% duplicated lines across 646 clones, with at least one
clone in 314 of 638 files (49%: 178/271 test files and 136/367 production files). Codacy's repository duplication metric
is that share of files with a clone, and its file complexity is the sum of function complexities — so its F and E grades
reflect file size and cross-game clones rather than complex functions (maximum production CCN across `games/**` and
`solver/**` is 19, and zero files or functions break `AGENTS.md` limits). Owner rules stay unchanged: exceptions live
only in `.codacy.yml`, recurring false positives are isolated into a dedicated file before excluding that exact file,
single ones are dismissed in the Codacy UI and listed in `.codacy.yml`, and no new dependency is added without owner
consent.

Order of work:

1. Codacy round 2 and test deduplication (independent of the solver wave): O-130 (xtask temp dirs), O-131 (player site
   dictionaries) → O-132 (console/priority `unsafe` audit and UI dismissals); O-139 (TUI test support split and
   `headless` deduplication) → O-140 (TUI scroll-bar test helpers); O-133 → O-141 (core test card, deal and flow
   helpers).
2. Solver and engine refactor Wave 1 (before the phase-6/7 solver cards): O-133 (bounded finish DFS and core test card
   helpers), O-134 (`solver/mod.rs` dispatch, search path/solution helpers and Spider scoring) → O-135
   (`WeightedBestFirst` and stratified `Beam` in `solver/search/` before P6-17), and O-136 (engine transfer, hint and
   adjacency helpers before P7-10..P7-12).
3. Solver cards: the order in "Moved from phase 6", step 2 (decision T-60).
4. Solver refactor Wave 2 (after all solver cards, and before P7-10/P7-11): O-137, then P7-10 → P7-11.

### O-130 — xtask tests: one helper for unique temp directories

- **Owner:** Small
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (group C).
- **Depends on:** none
- **Files:** `xtask/src/test_support.rs` (new, `#[cfg(test)]`), `xtask/src/main.rs`,
  `xtask/src/{check_result,fonts,locale_diff,midi,preflight,version_scheme,worktrees}/tests.rs`, `.codacy.yml`
- **Scope:**
  - Add one `#[cfg(test)]` helper in `xtask/src/test_support.rs` that creates a unique temporary directory using the
    process ID, an atomic counter and collision-safe `create_dir` retries, with cleanup after use. No `tempfile`
    dependency.
  - Replace all seven direct `std::env::temp_dir()` test paths (`check_result/tests.rs:41`, `fonts/tests.rs:28`,
    `locale_diff/tests.rs:108`, `midi/tests.rs:191`, `preflight/tests.rs:32`, `version_scheme/tests.rs:70`,
    `worktrees/tests.rs:35`) with calls to the helper.
  - Exclude only `xtask/src/test_support.rs` in `.codacy.yml` under `engines.opengrep.exclude_paths`, with a YAML comment
    in the file's style (rule, exact file, why test-only temp roots are safe, date, revisit condition). Never exclude
    `xtask/src/**` or a glob.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; xtask test count unchanged.
  - Concurrent test runs cannot collide on shared fixed names; no direct `temp_dir()` calls remain in the seven listed
    test modules.
  - `.codacy.yml` excludes only the exact `xtask/src/test_support.rs` path with its comment; no `tempfile` dependency
    added.

### O-131 — Player site: dictionaries without a prototype

- **Owner:** Small
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (group E).
- **Depends on:** none
- **Files:** `docs/site/landing.js`, `docs/site/landing.test.js`
- **Scope:**
  - Define `LANGUAGES` and `BY_LANGUAGE_PART` as null-prototype tables (`Object.create(null)`) or guard every external
    lookup with own-property checks; keep the `Object.prototype.hasOwnProperty.call` guard in `pickLanguage`
    (`docs/site/landing.js:60`).
  - Have `render` (`docs/site/landing.js:74-83`) check that `code` is an own key of `LANGUAGES` and fall back to
    `DEFAULT_LANGUAGE` before reading language data.
  - Make fake DOM `attrs` null-prototype (`Object.create(null)`) in `docs/site/landing.test.js:33` and add regression
    tests for `__proto__` and `constructor` inputs to `pickLanguage` and `render`.
  - No behaviour change for valid locale selection and page links.
- **Acceptance:**
  - `node docs/site/landing.test.js` and `cargo xtask check --quick` pass; existing checks remain intact alongside the
    new regression cases.
  - Adversarial `__proto__`, `constructor` and unknown-code inputs cannot resolve inherited properties or throw in
    `pickLanguage` or `render`; normal locale selection and page links continue to work.

### O-132 — Audit the console and priority `unsafe` blocks; record the Codacy dismissals

- **Owner:** Medium
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (groups A, B, D and `landing.js`).
- **Depends on:** O-131 (only the `data.pages[index]` false positive stays in `landing.js`; O-128 already merged)
- **Files:** `src/console.rs`, `src/console/display.rs`, `src/console/font.rs`, `src/priority/system.rs`, `.codacy.yml`
- **Scope:**
  - Audit all 20 `unsafe` blocks across `src/console.rs`, `src/console/display.rs`, `src/console/font.rs` and
    `src/priority/system.rs`: verify every existing `// SAFETY:` rationale against pointer validity, buffer sizes (such
    as `GetConsoleProcessList` capacity 2 at `src/console.rs:69`), handle lifetimes, ABI/layout and return-value checks
    across Windows and Unix `cfg`s; fix any defect or strengthen incomplete rationales. Do not exclude these functional
    files in `.codacy.yml`.
  - Record the "dismissed in the UI" entries in `.codacy.yml` for: group A (`xtask/fonts/build_font.py:76-90` Python
    XML rules despite O-128's pre-parse `<!DOCTYPE`/`<!ENTITY` rejection), group B (each audited FFI block), group D
    (`std::env::current_exe` at `src/paths.rs:89` and `src/new_window.rs:88`, `std::env::args` at `src/main.rs:32` and
    `xtask/src/main.rs:43`), and `docs/site/landing.js:90` (`data.pages[index]` bounded `forEach` index over fixed local
    page paths). The owner dismisses them in the Codacy UI.
- **Acceptance:**
  - `cargo xtask check --quick` passes; no behaviour change beyond any safety defect fixed during the audit.
  - Every `unsafe` block in the four listed files has a verified `// SAFETY:` contract covering pointers, sizes, handles
    and return values; no functional file is path-excluded in `.codacy.yml`.
  - `.codacy.yml` records every UI dismissal entry with file, line context, rule/topic and rationale.

### O-133 — Core: deduplicate bounded finish DFS and consolidate core test card helpers

- **Owner:** Small
- **Priority:** P3. Code quality and solver refactor (Wave 1).
- **Depends on:** none
- **Files:** `crates/core/src/lib.rs`, `crates/core/src/test_support.rs` (new, `#[cfg(test)]`),
  `crates/core/src/games/finish.rs`, `crates/core/src/games/{golf,pyramid,tripeaks}/finish.rs`,
  `crates/core/src/games/{freecell,golf,klondike,pyramid,spider,tripeaks,yukon}/tests.rs`,
  `crates/core/src/solver/tests/cards.rs`, `crates/core/src/solver/{freecell,klondike,spider,yukon}/tests.rs`
- **Scope:**
  - Add `bounded_finish_dfs` in `crates/core/src/games/finish.rs` and replace the three copied 5,000-node non-stock DFS
    loops in `games/{golf,pyramid,tripeaks}/finish.rs`, keeping exact move order and `verified_finish`.
  - Add `crates/core/src/test_support.rs` (`#[cfg(test)]`) with shared `card()`, `cards()` and `normalized()` helpers,
    removing the 8 copies of `card()`/`cards()` in `games/*/tests.rs` and `solver/tests/cards.rs` and the 4 copies of
    `normalized()` in `solver/{freecell,klondike,spider,yukon}/tests.rs`.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; core unit-test count unchanged; `forced_finish()` outputs unchanged; 0 lint
    warnings.

### O-134 — Solver: clean `solver/mod.rs` dispatch, share search helpers and split Spider scoring

- **Owner:** Small
- **Priority:** P3. Code quality and solver refactor (Wave 1 — before `P6-14`, `P6-17`, `O-115`).
- **Depends on:** none
- **Files:** `crates/core/src/solver/mod.rs`, `crates/core/src/solver/search/{mod,best_first}.rs`,
  `crates/core/src/solver/spider/{steps,multi,multi_moves}.rs`
- **Scope:**
  - Extract `solve_model<M: Model>` in `crates/core/src/solver/mod.rs` (`search_deal` CCN 16 → ≤ 9) while keeping static
    `<M: Model>` dispatch (no `dyn Model` on inner loops).
  - Expose `search::path_to` and `search::solution` in `crates/core/src/solver/search/mod.rs` and remove the duplicate
    `path_to_node`, `path_to_history` and `build_solution` copies in `spider/multi.rs` and `spider/multi_moves.rs`.
  - Split `spider/multi_moves.rs:score_candidate` (CCN 19 → ≤ 8, e.g. `validate_target` and `classify_run_score`) and
    `spider/steps.rs:score_run` (CCN 14 → ≤ 7).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; identical verdicts and exact node counts on `solver/tests/api.rs` (`WINNABLE`,
    `UNWINNABLE`) and recorded seeds 0-49; `solver_perf.rs` average time not slower than +5%; split scoring functions
    at CCN ≤ 8.

### O-135 — Solver: promote `WeightedBestFirst` and stratified `Beam` to `solver/search/`; split `scan_column`

- **Owner:** Medium
- **Priority:** P3. Code quality and solver refactor (Wave 1 — before `P6-17`).
- **Depends on:** O-134
- **Files:** `crates/core/src/solver/search/{mod,weighted_best_first,beam}.rs` (`weighted_best_first.rs` and `beam.rs`
  new), `crates/core/src/solver/spider/{multi,multi_moves,heuristic,mod}.rs`
- **Scope:**
  - Move generic `weighted_best_first` (`WeightedConfig`) and `beam` (`BeamConfig` with a `stratum` key function) from
    `solver/spider/multi.rs` into `crates/core/src/solver/search/`, keeping static `<M: Model>` dispatch and exact
    `seen_with_budget` allocation semantics (reserving `limit.saturating_sub(used)` per phase in `multi.rs`).
  - Remove the duplicate `multi_moves::may_finish` and split `spider/heuristic.rs:scan_column` (CCN 11 → ≤ 6).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; identical Spider 1/2/4 verdicts and exact `WINNABLE` node counts (`SPIDER_2`
    3579, `SPIDER_4` 12756) and seeds 0-49 vs `T-29`; `solver_perf.rs` Spider average time not slower than +5%;
    `spider/multi.rs` ≤ 100 LOC.

### O-136 — Core engine: share pile transfer, hint rule scan and rank-adjacency helpers

- **Owner:** Medium
- **Priority:** P3. Code quality and engine refactor (Wave 1 — before `P7-10..P7-12`).
- **Depends on:** none
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/{freecell,klondike,yukon,spider}/{rules,moves}.rs`,
  `crates/core/src/games/{golf,tripeaks}/{mod,rules}.rs`
- **Scope:**
  - Share `check_pile_transfer`, `split_transfer`, `transfers_from`, `first_matching_hint` and `ranks_adjacent_with` in
    `crates/core/src/games/mod.rs`.
  - Split `accepts` in `games/{freecell,klondike,yukon}/rules.rs` (CCN 12/11/10 → ≤ 6) into per-target helpers
    (`accepts_foundation`, `accepts_tableau`, `accepts_cell`).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes (including `flows/*` and `playout.rs`); identical `legal_moves()`, `apply()`
    errors and `hint()` on seeds 0-49; all `rules.rs` max function CCN ≤ 7.

### O-139 — TUI test support: split the file and remove the copy in `headless`

- **Owner:** Medium
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** none
- **Files:** `crates/tui/src/lib.rs`, `crates/tui/src/test_support/mod.rs` (replacing `crates/tui/src/test_support.rs`
  with focused submodules), `crates/tui/src/headless/mod.rs`, shared doubles module under
  `#[cfg(any(test, feature = "dev"))]`
- **Scope:**
  - Split `crates/tui/src/test_support.rs` (584 raw lines) into focused submodules under `crates/tui/src/test_support/`,
    each below 300 lines, with `test_support/mod.rs` re-exporting all existing public test helpers so caller paths stay
    unchanged.
  - Extract the duplicated doubles shared with `crates/tui/src/headless/mod.rs` (`SharedStorage`/`SharedMemoryStorage`,
    recording clipboard wrapper, `sound_styles`/`default_sound_styles`) into one module compiled under
    `#[cfg(any(test, feature = "dev"))]` (respecting that `headless` is under feature `dev` and `test_support` under
    `cfg(test)`).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes (both default tests and `--features dev`); TUI test count unchanged.
  - Every new or modified file in `test_support/` and `headless/` is under 300 lines; the 47-line clone pair between
    `test_support` and `headless/mod.rs` is removed; 0 lint warnings.

### O-140 — TUI tests: shared scroll-bar test helpers

- **Owner:** Small
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** O-139
- **Files:** `crates/tui/src/test_support/**` (scroll-bar helper submodule),
  `crates/tui/src/screens/game_select/fold_scroll_tests.rs`, `crates/tui/src/screens/settings/tests/scrollbar.rs`
- **Scope:**
  - Extract one shared scroll-bar test helper set (`bar_x`, `bar_column`, wheel dispatch, focused-row lookup and harness
    setup) into `crates/tui/src/test_support/` and use it in both `fold_scroll_tests.rs` and `settings/tests/scrollbar.rs`,
    removing the 72-line clone pair.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; TUI test count unchanged; no duplicated `bar_x`/`bar_column` helpers remain
    between the two modules; 0 lint warnings.

### O-141 — Core tests: shared deal and flow helpers

- **Owner:** Small
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** O-133
- **Files:** `crates/core/src/test_support.rs`, `crates/core/src/games/{klondike,spider,golf,tripeaks}/tests/deal.rs`,
  `crates/core/tests/flows/common.rs`, `crates/core/tests/flows/{golf,tripeaks}.rs`
- **Scope:**
  - Add shared deal-check helpers (pile-order/length assertions, unique deck checks, seed determinism checks) to
    `crates/core/src/test_support.rs` (from O-133) and call them from `games/{klondike,spider}/tests/deal.rs` and
    `games/{golf,tripeaks}/tests/deal.rs`.
  - Move the duplicated `pile_len`, `waste_top` and stock/restore checks from `crates/core/tests/flows/golf.rs` and
    `crates/core/tests/flows/tripeaks.rs` into the existing `crates/core/tests/flows/common.rs`.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; core unit-test and integration-test counts unchanged; the listed deal and flow
    clone pairs are removed; 0 lint warnings.

### O-157 — Settings: `p` on "Fades on a win" plays the fade itself

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-04.
- **Depends on:** O-144
- **Files:** `crates/tui/src/screens/settings/listen.rs`, `crates/tui/src/audio/**`, `crates/audio/src/**`, `src/` (the sound adapter),
  `locales/*/settings.toml` (only if the description changes), tests
- **Problem:** the row "Fades on a win" decides how the music and the win piece meet, and the player cannot hear that without
  winning a game.
- **Scope:**
  - `p` on the row plays a short sequence: music, its fade, the win piece, and the music that fades in again. With the setting
    off, it plays the same sequence without the fades, so both can be compared.
  - It uses the same fade code as a real win, not a copy. Leaving the row or the screen, or `p` again, stops it, and the music
    of the game is then as it was before.
- **Acceptance:** tests of the order of the sequence with the setting on and off, and of the stop. The PR names the steps with
  which the owner can listen to it.

## Interface inventory (2026-12-03)

O-153, O-154 and O-155 moved to phase 8 on 2026-12-04 and keep their IDs.

### O-156 — Shortcuts work with Caps Lock on

- **Owner:** Medium
- **Priority:** P1. Owner report 2026-12-03.
- **Depends on:** none
- **Files:** `crates/tui/src/input.rs`, `crates/tui/src/input/**`, `crates/tui/src/app.rs`,
  `crates/tui/src/app/{event,menu_cues,caps_lock_tests}.rs`, `crates/tui/src/screens/game_select.rs`,
  `crates/tui/src/test_support/**`, `src/dev_bridge/input_map.rs`, `tests/integration/**`, `docs/tech/architecture/**`,
  `docs/tech/architecture/dev-bridge.md`, `docs/task_list/{phase-7,README}.md`
- **Problem:** a key is compared with its case. With Caps Lock on, `h` arrives as `H` and does nothing, and `r` arrives as
  `R` and means Restart instead of Redo.
- **Scope:**
  - Before a key is looked up, its letter follows Shift and not Caps Lock: upper case with Shift for the letters that have
    an own meaning with Shift (`R`, `W`, `X`), lower case otherwise. Ctrl+Shift stays as it is.
  - Typed text (search, seed) keeps its case.
  - The test helpers and the dev bridge send Shift with an upper-case letter, as a terminal does.
  - Limit, to be named in the documentation: a Unix terminal reports only the letter, so there `r`, `w` and `x` with
    Caps Lock on still act as with Shift.
- **Acceptance:** tests on the board (`H` without Shift is a hint, `R` without Shift is redo, `R` with Shift is restart),
  in the statistics (`w` and `W`), in the win dialog (`x` and `X`) and in a text field (the case is kept).

## Test review (2026-12-03)

Owner request 2026-12-03, decision T-58. This phase only reviews and measures; no test and no code changes. Phase 8 changes
the architecture, e2e and integration tests (P8-22). What happens to the unit tests is decided after P7-54.

State on 2026-12-03, counted by `#[test]`: 16 architecture tests, 6 e2e tests and 48 integration tests in `tests/`, of about
2,760 in the repository. About 1,690 are in `crates/tui` (845 in `screens/`, 311 in `widgets/`, 174 in `app/`) and about 500
in `crates/core`.

### P7-53 — Test review: architecture, e2e and integration tests

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-03.
- **Depends on:** P7-43
- **Files:** `docs/tech/test-review.md` (new)
- **Scope:** every test in `tests/architecture`, `tests/e2e`, `tests/integration` and `crates/core/tests`.
  - For each test: what fault it catches, and one verdict: keep, improve, merge, move to another level, or remove. "Remove" names the test that catches the same fault.
  - What is missing: the boundaries in `AGENTS.md` and `architecture.md` that no architecture test holds; the paths from the start of the program to a saved and resumed game that no e2e or integration test covers; the migrations and errors of the storage.
  - Tests that can fail by chance: real time, threads, order, shared files, the machine.
  - The E2E harness P7-01 stays in phase 9. The review says which gaps wait for it and which do not.
  - Rules for the later review of the unit tests: when a test is kept, merged or removed.
- **Acceptance:** every test has a verdict with a reason; every gap names a fault a player or a developer would meet; the proposed changes are ordered by value and are ready to become the scope of P8-22.

### P7-54 — Test review: where the time of the unit tests goes

- **Owner:** Medium (the only card that runs cargo at that time, or the measurements are worthless)
- **Priority:** P2. Owner request 2026-12-03.
- **Depends on:** P7-53
- **Files:** `docs/tech/test-review.md`
- **Scope:**
  - Split the time of `cargo xtask check --quick` and of `check --pr` in CI: compiling, linking, running. Do the same for each package and each test binary. Compare a first build with a build after a small change in `core`, `tui` and `audio`.
  - The time of the single tests: the slowest 50, and the sum per module. Measure in the dev profile that `check` uses, three runs, with the machine, the number of threads and the spread.
  - Why the slow ones are slow: repeated renders, every locale times every theme times every size, solver searches, synthesis, waiting, files. Say which of them test different things and which repeat the same one.
  - The e2e, architecture and integration tests get their times in the table of P7-53.
  - Proposals with the expected gain in seconds and what is lost: fewer combinations, a shared fixture, another profile, fewer test binaries, tests that run only in CI.
- **Acceptance:** every number comes from a command that is named; the proposals are ordered by seconds saved; none removes the only test of a fault; the report says how much can be gained without removing any test.

## Done before the 2026-11 replan

### O-30 — Player site: screenshots, both languages, latest release, build from source

- **Owner:** Sonnet
- **Depends on:** —
- **Files:** `docs/site/**`, `xtask/**` (a screenshot command), `.github/workflows/release.yml` (site job only),
  `docs/tech/workflow.md`, `README.md` (install section only)
- **Scope:** owner request 2026-11-19: the GitHub Pages site (`docs/site`, mdBook) becomes a real landing page:
  several screenshots and a few short animations of the game (generated reproducibly from the TUI, e.g. by an
  `xtask` command that renders scripted scenes to SVG; vector per AGENTS.md), English and Polish with a language
  switch on every page, a link to the newest build (pre-releases included, injected at build time), and for
  Windows, Linux and macOS how to download the latest source with `curl` in a terminal and build it, stating that
  Rust (rustup, the toolchain in `rust-toolchain.toml`; on Windows the MSVC Build Tools) is required.
- **Acceptance:** `mdbook build docs/site` succeeds locally; the screenshots regenerate with one command; every
  page exists in both languages; the build commands verified on Windows (say how) and written for Linux and
  macOS; the release link resolves to the newest pre-release.
- **Done:** #110
- **Scope added (owner, 2026-11-19):** the build instructions use the `release` branch; a Features section (themes, High Contrast for low vision, color never the only signal, languages); the main README rewritten as a GitHub landing page.
- **Deviation (accepted):** `xtask` depends on the workspace crates `oxysol-tui`, `oxysol-core` and `ratatui` for the screenshot command; animations are CSS-animated SVG; the rules pages link to the English wiki; Linux and macOS commands are marked not verified.
