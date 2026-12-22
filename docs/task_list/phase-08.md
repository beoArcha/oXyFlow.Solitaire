# Phase 8 (0.8) — Faster checks, better hints and Russian cards

Goal: the checks, the developer tools and the tests become faster and better; the settings, the hints and the end of a game are improved; a JSON snapshot describes a game; the Russian and Portuguese card styles, two themes and the first part of five languages are added; the code is reviewed and cleaned, and the technical documentation describes it. The player site, the release files and the installers moved to phase 9 on 2026-12-04 (T-68). Version 0.8.x.

Exit criteria:

- P7-03 is DONE;
- P8-04 is DONE;
- the layout linter P8-06, its strict gate P8-07, the snapshot crate P8-69 and the MCP server P8-08 are DONE (decisions T-44,
  T-76 and T-78);
- the second set of music, P8-09 to P8-12, is DONE (decision T-55);
- the rest of the Settings review, O-148, is DONE (decision T-56);
- the code review, P8-13 to P8-16, is DONE (decision T-57);
- the nine small cards from phase 9, P7-01, P9-05, P9-07 and P9-17 to P9-22, are DONE (decision T-84);
- the listen buttons of the Sound tab, P8-72 and P8-73, are DONE (decision T-86);
- the MCP cards P8-74 to P8-78 and P8-86 and the analysis O-185 are DONE (decisions T-87 and T-90);
- the cards for one place that knows the games, P8-79 to P8-85, are DONE (decision T-88);
- the changes to the integration, e2e, architecture and engine tests, P8-22 and P8-26 to P8-28, are DONE (decisions T-58 and T-64);
- the faster checks P8-47, P8-49 and P8-50 are DONE (decision T-66);
- the solver and hint cards from phase 7, P6-15, P6-17, P7-13, O-137, P6-11 and P6-10, and O-119, are DONE (decisions
  T-60 and T-69);
- the solver engine cards P8-58 to P8-61 are DONE, and `crates/core/tests/solver_memory.rs` shows at most 32 MiB for both
  solver lanes together at the real node budgets (decision T-70);
- the hints and the end of a game, P8-29 to P8-31 and P8-33, are DONE (decision T-64);
- the snapshot, P8-34, P8-35, P8-37, P8-40, P8-41 and P8-70 (decisions T-77 and T-79), and the reviews of errors and logging, P8-43 and P8-44, are DONE (decision T-65);
- the rest of the interface inventory, O-154 and O-155, is DONE;
- the owner's remarks on the settings and on new games, P8-53, P8-54, P8-56 and P8-71, are DONE.

On 2026-12-05 (decision T-69) P8-45, P8-46, P8-48, P8-51, P8-52, P8-55, P8-57, O-152 and O-153 moved to phase 7, and
P6-10, P6-11, P6-15, P6-17, P7-13, O-119, O-137 and P8-06 came here from phase 7.

On 2026-12-06 (decision T-70, `docs/tech/solver-review-2026-12.md`) lane C became small pull requests towards one shared
solver engine: the new cards P8-58 to P8-61, P6-15 narrowed to Pyramid with the Yukon family split off as P8-61, and the
core half of P8-31 split off as P8-59. Solvers of new games are not on the phase 8 path: the Scorpion family and
Canfield get theirs in phase 9 (P9-27, P9-28, decision T-82), and La Belle Lucie's is post-0.9 backlog.

On 2026-12-12 (decision T-84) three medium cards left this phase, P8-05 and P8-32 for phase 9 and P8-17 for phase 10, and
nine small ones came from phase 9: P7-01, P9-05, P9-07 and P9-17 to P9-22.

Order of work: the section "Order of work and pairs" below (decision T-68).

This phase has no micro cards.

## Order of work and pairs

Owner, 2026-12-04, decision T-68: the phase takes as little time as possible. The cards that make every later card cheaper come
first (checks, developer tools, tests), and small cards that touch the same files share one pull request, because the branch,
the review and the CI cost the same for a small change as for a large one. The 52 cards became 39 pull requests. On
2026-12-05 (T-69) nine small cards went to phase 7 and eight cards came from phase 7, so the phase had 51 cards; on
2026-12-06 (T-70) four solver engine cards were added, so it has 55; on 2026-12-07 (T-71) O-160 was added, so it had 56; on 2026-12-07 (T-73) P8-62 was added, so it had 57; on 2026-12-09 (T-74) P8-63 was added, so it had 58; on 2026-12-09 (T-75) the QA cards P8-64 to P8-68 and O-161 were added, so it had 64; on 2026-12-09 (T-76) P8-69 was added, so it had 65; on 2026-12-10 (T-77) the snapshot went from nine cards to five, P8-38 and P8-39 into P8-37 and P8-36 and P8-42 to the post-0.9 backlog, so it had 61; on 2026-12-10 (T-79) P8-70 was added, so it had 62; on 2026-12-10 (T-80) O-165 was added, so it had 63; on 2026-12-10 (T-81) the xtask test review added O-169 to O-179, so it had 74; on 2026-12-11 O-183 was added, so it had 75; on 2026-12-12 (T-83) P8-71 was added, so it had 76; on 2026-12-12 (T-84) three cards left and nine came, so it had 82; on 2026-12-12 (T-86) P8-72, P8-73 and O-184 were added, so it had 85; on 2026-12-12 (T-87) P8-74 to P8-78 and O-185 were added, so it had 91; on 2026-12-12 (T-88) P8-79 to P8-85 were added, so it has 98.

**Three places.** Two lanes, A and B, change code. The third place is for cards that only write a document and run no `cargo`:
P8-13 during step 4 (P8-34 was settled by decision T-77). A lane that
waits takes the next card of the list "Fillers".

**Lane C**, from 2026-12-05 (T-69), on the faster computer when it is there: the solver and hint cards, since 2026-12-06
in the order of T-70, during steps 1 to 3. Lane A starts P8-29 only after them. Since 2026-12-12 (T-88) P8-79, P8-80 and P8-81 come
first in this lane: they give every game its solver recipe, and P6-15 starts after them.

| Lane C, in this order | What it does | Verdicts or node counts |
|---|---|---|
| P8-79 → P8-80 → P8-81 | one list of games, each family describes itself with its options and its recipe (T-88); before P6-15 | unchanged |
| P8-58 | visited table, preallocated heap, `StepBuf`, memory and perf tests | unchanged |
| P8-59 | cooperative stop in `oxysol-core` (the core half of P8-31) | unchanged while not stopped |
| P8-60 | the engine contract: dead tests everywhere, private `Exhausted`, step codes, shared rules, `board/`, contract tests | changed, listed in the card |
| P6-15 | Pyramid onto the engine | Unknown lower, no flips |
| P8-61 | the Yukon family onto the engine (split off P6-15) | Unknown lower, no flips |
| P6-17 | Spider 2 and 4 suits: the stratified beam | Winnable higher, never Unwinnable |
| O-137, part 1 | the rest onto the engine, legacy paths removed (T-99) | unchanged, exact node counts |
| P7-13 | the solver for the game options, on the shared engine (T-99) | new tables per option |
| O-137, part 2 | the curated table again, by its stable keys | curated table only |
| P6-11 → P6-10 | hints off the redraw path; what a hint may know | — |
| optional tail | none: the Scorpion family solver moved to phase 9 as P9-27 (T-82) | — |

Every card of lane C changes `crates/core/src/solver/**`, so they run one after another, never two at once. Each measures
alone, with nothing else running `cargo`.

| Step | Lane A, in this order | Lane B, in this order | Why here |
|---|---|---|---|
| 1. Developer tools, lighter tests | P8-06 → P8-49 → P8-07 | P8-47 → P8-50 → P8-69 → P8-08 (after P8-06) | the layout linter with its strict gate, the MCP server and lighter interface tests help every interface card |
| 2. Tests | P8-22 → P8-27 | after P8-22: P8-26 → P8-28 | later cards write their tests with the shared helpers |
| 3. Interface | **O-148 + P8-54** → P8-53 → **P8-56 + P8-33** | O-154 → O-155 → O-119 | small, visible, and before the super hint and the snapshot change the same screens |
| 4. Engine and snapshot | P8-29 → P8-30 → P8-31 | P8-35 → **P8-37 + P8-41** → P8-40 → P8-70 | the hints wait for lane C |
| 5. Clean code | P8-43 → P8-44 → P8-14 → P8-15 → P8-16 | P8-04 → **P8-09 + P8-10** → **P8-11 + P8-12** | the clean code changes all sources, so beside it run only cards that change none: a card style and music |
| 6. End | P7-03, then the gate | | the documentation describes the final code |

**Fillers**, for a lane that waits in step 1 to 4: the cards of lane B in step 5, and the cards from phase 9 (T-84).

**P8-63** (code size, T-74): group 1 runs first in lane B, before P8-47, because the interface cards of step 3, P8-62 and
O-160 change those files; groups 2 and 3 are fillers.

Rules for a pair:

- One branch and one pull request, named after the first card; the title has both IDs. Each card is its own commit, and the report has
  a part for each.
- `cargo xtask preflight` runs once for each card. Its warnings about files of the other card are expected.
- A card that gets stuck leaves the pair, and the other one is merged alone.

Never at the same time, although the lanes would allow it:

- O-119, P6-10 and P8-31 (and P8-33): all change `crates/tui/src/widgets/overlay/quick_options.rs`; O-119 goes first,
  then P6-10, then P8-31 (T-70).
- P7-13, P6-10 and P8-31: all change `crates/tui/src/solver.rs` (the `solver_covers` gate, the shared path to the solver,
  the `Answer`); in this order.
- P8-31, P8-40, O-154 and O-155: they change `crates/tui/src/screens/board/**` (the header and the
  winnable line); never two of them at once.
- A measurement of a faster check and anything else that runs `cargo`. The other lane pauses for it.

## Moved from phase 7 (2026-12-05)

Decision T-69. The cards keep their IDs and their text; P6-17 gave its memory part to P7-58, and P7-10 and P7-11 no longer
wait for O-137. They run in lane C and in step 3 of "Order of work and pairs"; P8-06 runs in step 1 before its strict
gate P8-07.

### P8-06 — Layout linter: frame trace and the six rules

- **Owner:** Medium
- **Priority:** P1. Moved to phase 7 on 2026-12-04 (decision T-67) and back to phase 8 on 2026-12-05 (T-69); decision T-44.
- **Depends on:** P6-09
- **Files:**
  - `crates/tui/src/headless/lint/**` (new, feature `dev`);
  - `crates/tui/src/headless/trace.rs` (new, feature `dev`);
  - the draw calls that record into the trace: footer, status line (`Now:` row), card columns, overlays, docked panes
    and the language tooltip, each with `#[cfg(feature = "dev")]` and nothing else changed;
  - `src/dev_bridge/**` (the `warnings` field);
  - `docs/tech/architecture/**`;
  - tests.
- **Scope:**
  - A dev-only `LayoutTrace` is filled during each draw. Each widget records its assigned `Rect`, the width of the text
    it wanted to draw, whether it shows a primary focus highlight, and its role (footer, status, column, modal,
    tooltip, pane). With the feature off the calls compile to nothing.
  - After each step the linter reads four inputs: the trace, the `UiSnapshot`, the buffer and the previous frame's
    snapshot. From these it returns warnings, each shaped as `{code, severity, message, rect, frame_id}`.
  - The rules:
    - `OVERLAY_TOOLTIP_LEAK`: a tooltip or hover element of the background is visible while an overlay is active.
    - `DUAL_ACTIVE_FOCUS`: two independent panes, such as the main view and docked Help, both draw a primary focus
      highlight.
    - `RECT_CLIP_OR_OVERFLOW`: a widget's text or cells do not fit its assigned `Rect` or the viewport. Typical
      offenders are the footer, the status line, a card column and a modal.
    - `MODAL_GEOMETRY_JUMP`: switching tabs inside the same modal changes its outer `Rect`.
    - `STICKY_HOVER_AFTER_KEY`: a mouse hover highlight is still drawn after a later keyboard navigation step.
    - `STATUS_FOOTER_COLLISION`: status or error text and footer shortcuts overlap, or bleed onto the wrong row.
  - Severity is `error` or `warning`, fixed per rule and documented. Warnings appear in every bridge response, in the
    `--dev-log` and, for batch runs, in `manifest.json`.
- **Acceptance:**
  - For each rule, a test feeds a crafted trace and snapshot and finds exactly that code. Where it is reproducible
    through the bridge, a scenario gives the same result. The pre-fix behaviour of O-69, O-70, O-73 and O-84 serves as
    the reference cases.
  - The baseline scenario pack (P7-09) runs with no `error`-level warnings, or each remaining one is listed in the PR
    as a new visual-fix card. When this card comes before P7-09, the PR of P7-09 shows it.
  - A default build contains no trace code.

### O-119 — Quick options always offer New game, Restart and the winnable check

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** O-115 (the check), O-117 and O-150 (they edit the same dialog first)
- **Files:** `crates/tui/src/widgets/overlay/quick_options.rs` (237 LOC; split the buttons out if it passes 300),
  `crates/tui/src/widgets/overlay/{dialog,render_tests,focus_tests}.rs`, `crates/tui/src/screens/board/commands.rs`,
  `locales/*/board.toml`, tests
- **Problem:** the `Do:` row drops Restart and New game when it is narrow, and the quick options dialog (`o`) offers
  only its settings and Close, so there is no one place where these are always reachable.
- **Fix:** the quick options dialog always has three action buttons in one row with Close:
  - **New game (`n`)**: the same confirmation as `n` on the board.
  - **Restart (`R`)**: the same confirmation as `R` on the board (`r` is Redo).
  - **Winnable? (`w`)**: the check of O-115, both questions at once: **this deal** (can the seed be won) and **from
    here** (can the current position still be won). The answers appear in the dialog with their signs (`✓`, `✗`, `?` and
    the ASCII forms) and the wording of O-115; a variant without a solver says the check is not available. The check
    runs in the background and the dialog stays responsive; closing the dialog does not cancel it, a move does.
  - The buttons join the focus ring (Tab, arrows) and have mouse targets; the keys `n`, `R` and `w` work while the
    dialog is open.
- **Acceptance:** tests: the three buttons are always present, at 100 × 30 too, in every variant; each starts the same
  effect as its board key; the winnable answers appear for the deal and for the position with their signs; a variant
  without a solver shows "not available"; focus order and mouse targets; every offered locale fits.

### P6-15 — Pyramid: an exact 64-bit store, the dead test in the model, best-first for Relaxed

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 6, Pyramid part); narrowed to Pyramid on 2026-12-06 (decision T-70),
  the Yukon family is P8-61.
- **Depends on:** P6-12, P6-14 (same approach), P7-56 (the packed words), P8-60 (the engine contract), P8-81 (the solver recipe)
- **Refactor:** the first family that moves onto the shared engine of T-70; O-137 follows.
- **Files:** `crates/core/src/solver/pyramid/**`, `crates/core/src/solver/{packed,hash,mod}.rs`,
  `crates/core/src/solver/search/**`, `solver/tests/api.rs`, `crates/core/tests/solver_memory.rs` (the Pyramid rows),
  `docs/tech/decisions.md` (T-29), tests
- **Fix:**
  - `is_hopeless()` leaves the step ordering and becomes `Model::is_dead`, so every driver sees it.
  - Pyramid Relaxed uses best-first on the shared engine where it lowers Unknown; Pyramid Classic stays depth-first.
  - The position knows the root order of the talon and is one exact `u64` (59 bits): the visited key and the stored
    code, 16 bytes per node with the parent, depth and step code. No `[u64; 2]` with check bits; the round-trip test
    guards the codec.
- **Memory (T-70):** the budget stays 500,000 for both rules; Pyramid Relaxed is a heavy search, calculated about
  16.9 MiB, and the PR measures it in `solver_memory.rs`.
- **Acceptance:** seeds 0-199: no verdict flips; Unknown of Pyramid Relaxed on seeds 0-49 lower than 22 %; the peak
  within the formula of `docs/tech/solver-review-2026-12.md`; time and peak memory before and after are in the PR; the
  Pyramid rows of T-29 replaced.

### P6-17 — Spider 2 and 4 suits: a beam stratified by deals left

- **Owner:** Medium
- **Priority:** P3. Solver review 2026-11-25 (item 7, Spider part).
- **Depends on:** P7-58 (the memory of the search), P8-60 (the engine contract and the dead root)
- **Refactor:** uses the shared `beam` driver of O-135 in `solver/search/beam.rs`; no `spider/beam.rs`. The weighted
  best-first store belongs to P7-58 and is not changed here.
- **Files:** `crates/core/src/solver/spider/**` (`multi.rs`, 70 LOC on `1761156`, and `multi_moves.rs`),
  `crates/core/src/solver/search/{beam.rs,store.rs}`, `crates/core/src/games/spider/family.rs` (the budget),
  `crates/core/tests/solver_memory.rs`, `solver/tests/api.rs`, `docs/tech/decisions.md` (T-29), tests
- **Fix (as done, owner goal 2026-12-16: fewest `Unknown` within time and memory limits instead of a fixed budget):**
  - The beam keeps codes only for the level it expands; every kept position becomes an 8-byte back link, and its
    visited set is a table of 64-bit folded keys. Same verdicts and node counts as before at the old widths.
  - The freed memory buys width: phase 2 a beam 150 wide with 7 children, phase 3 1,000 wide with 10 children, the
    last best-first phase capped at 120,000 positions, budget 1,000,000. Spider 2/4 still never answers `Unwinnable`
    from an exhausted search. Strata by deals left were tried (Hydrogen) and lost on seeds 50-199.
- **Memory:** `solver_memory` takes the largest phase for Spider 2/4; the worst lane pair stays under 32 MiB (T-70).
- **Acceptance:** Spider 4 and Spider 2 have fewer `Unknown` than `main` on seeds 0-49 and 50-199 (Spider 2 on 0-49
  has none to lose), 0 flips, the other variants unchanged, every win replays, p90 at most 5 s and the slowest deal at
  most 10 s per deal (release, one thread).

### P7-13 — Solver for the game options of P6-06

- **Owner:** Medium
- **Priority:** P2. Follow-up of P6-06 (owner rule 2026-11-25: new solver features go to the next phase).
- **Depends on:** P6-06, P6-14, P6-16, P6-17, P7-10, P7-12, P7-55, P7-56, P8-60, P8-81 (the recipe says which options it covers),
  O-137 part 1 (T-99)
- **Refactor:** runs between the two parts of O-137 (T-99): after part 1 every family it changes is on the shared engine, so each
  option and each safety rule is added once, in the shared plan, and never to a legacy driver; part 2 then generates the curated
  table with the final solvers.
- **Files:** `crates/core/src/solver/{klondike,freecell,spider,golf,tripeaks}/**`, `crates/core/src/solver/mod.rs` (the entry with
  options), `crates/core/src/rules.rs` (only the direction of `rank_plays_onto`), `crates/tui/src/solver.rs` (the
  `solver_covers` gate), `crates/tui/src/app/deals.rs`, `crates/tui/src/screens/game_select/**` (the "winnable search is
  off" note goes away for options the solver covers), `crates/core/tests/solver_perf.rs`,
  `docs/tech/architecture/**` (the `solve_from` contract), `docs/tech/decisions.md` (T-29), tests
- **Scope:** the solver models every option of `GameOptions` (Klondike passes through the stock and any card on an
  empty column, FreeCell and Baker's Game cell counts `1..=4` via `GameOptions::freecell_cells` [ignored by Eight Off
  and Seahaven Towers], Spider deal with an empty column, Golf King-to-Ace wrap and a Queen on a King, TriPeaks without
  the King–Ace wrap), so the winnable-deals search, the winnable check and the solver hints work for non-default options
  too (opening `solver_covers` for 1 to 3 FreeCell cells as well). Curated seeds stay for the default
  options only. Limited passes add 2 bits to the Klondike position, so it still fits 128 bits (119). The option of P7-12
  is `GameOptions::tripeaks_no_wrap`.
- **Safety rules (T-70):** an option may make a dead test or a layout unsound, and an unsound dead test gives a false
  `Unwinnable`. Four rules are required:
  - `klondike_any_empty`: the position uses the 192-bit word of P7-56 (32 bytes per node);
  - `spider_deal_empty`: the Spider dead test "stock left and fewer than ten cards on the table" is off, because a deal
    onto an empty column is then legal;
  - `golf_king_stops`: the rank-group bound of P6-16 uses a directed test, not the symmetric adjacency. The shared
    `rank_plays_onto` of P8-60 is symmetric, so this card adds the direction;
  - `tripeaks_no_wrap`: `Model::is_dead` of TriPeaks (about 11 % of the positions, measured in P6-16) builds its rank
    groups without the King–Ace wrap.
- **Contract:** `docs/tech/architecture/**` says today that `solve_from` covers only the default `GameOptions`; this PR
  changes that text in the same PR.
- **Acceptance:** model tests against the engine move by move for every option; a test per safety rule with a position
  that the rule keeps from being called lost; the solver table for seeds 0-49 per option recorded in T-29; the game
  choice offers the winnable search for every option the solver covers.
- **Done (2026-12-18):** options in the solver (#667), TriPeaks (#671), Klondike (#673) and its budget for limited passes
  (#674), Spider (#675), Golf (#676), FreeCell and Baker's Game (#677); every option is covered and the T-29 table is
  recorded. The note of the game choice needed no code of its own: it already asks `solver_covers`, so it went away with
  each family; the key `menu.winnable.options_hint` stays for a later recipe that covers fewer options.

### O-137 — Solver: the rest onto the shared engine, legacy paths removed, the curated table again

- **Owner:** Medium
- **Priority:** P3. Code quality and solver refactor, the last solver card of lane C (since T-69 after `P7-10..P7-11`, so
  it covers their variants too; since T-70 the end of the strangler migration). It takes in the former O-138 (decision
  T-60). It does not wait for any new game's solver.
- **Depends on:** O-134, P6-14, P6-15, P6-16, P6-17, P7-55, P7-56, P7-10, P7-11, P8-60, P8-61; part 2 also on P7-13 (T-99)
- **Files:** `crates/core/src/solver/**`, `crates/core/src/curated/{mod,table}.rs`, `crates/core/tests/curated_seeds.rs`,
  `xtask/src/**` (the command that writes the curated table), `docs/tech/architecture/**` (the solver contract),
  `docs/tech/decisions.md` (T-29, T-49), tests
- **Scope:** two parts, each one or more PRs, with P7-13 between them (T-99). **Part 1** is the first two items below and
  changes no behaviour; **part 2** is the curated table and its key.
  - **The rest onto the engine:** the families that P6-15, P8-61 and P6-17 did not move (Klondike, the FreeCell family,
    Golf, TriPeaks, Spider 1 suit) use the shared plan, store and `StepBuf` of P8-60. The legacy bypasses go: the
    private Klondike driver `run_depth_first_then_stored` becomes a plan, and the family copies of foundations, columns,
    talon and `settle_once` go. Each family keeps its own `is_safe`. The contract tests and the oracle driver already
    cover every family (#549).
  - **The `board/` parts**, which only the Yukon family uses after P8-60 (#552): Klondike takes foundations, columns and
    the talon, which first needs redeals, draw 3 and a settle loop that can leave the waste alone; the FreeCell family
    takes foundations and columns, and needs a settle loop without a talon that covers the cells; Spider takes the
    columns, for all suit counts together, because they share one position. Golf, TriPeaks and Pyramid take none: they
    have no foundations.
  - **Curated table:** generated again with the final solvers by a `cargo xtask` command, never by hand, because draw 3
    seed 22 ("easy") needs 33 times the default budget, and because the depth-first pass of P7-55 changes both measures
    of the score in T-49: the positions (E) and the length of the solution (L). Check on some deals of each level that
    the order still makes sense to a player; if it does not, propose another measure in the report instead of changing
    T-49. Then `PROOF_BUDGET_FACTOR` in `curated_seeds.rs` goes away.
  - **The key of the curated table** (from P8-85, decision T-90): the generated table names a variant by its stable key
    (`"yukon_russian"`), so the two matches in `xtask/src/curated_seeds/render.rs` go. A test finds the variant of every key.
- **Acceptance:**
  - The first PR changes no behaviour: identical verdicts and exact node counts across all variants and options on the
    recorded seeds; `size_of` of every stored code not larger than before (asserted in tests); `solver_perf.rs` average
    time not slower than +5 %; `solver_memory.rs` still passes.
  - Every `solver/*` file sum-CCN ≤ 30, max function CCN ≤ 8, `from_piles` and `settle_once` CCN ≤ 6.
  - Cross-module duplication (T-101): required below 30 % for the whole `solver` module and below 45 % for every
    `solver/*` file; the aim is below 15 % and below 30 %. Below the aim, only easy and obvious deduplications.
    The per-file levels skip small files (under 100 production lines) that only put shared parts together, and
    configuration files (constants, tables, recipes, model lists, `mod.rs` with only declarations).
  - The clean-up PRs of part 1 run the tests and the parity check; `solver_perf` and `solver_memory` run once at the end of
    part 1 (T-101).
  - Every curated deal is proven at the default budget.
- **Progress:** part 1 started 2026-12-16 on the shared board: Spider (#646), the FreeCell family (#648), the board split and the talon prepared for Klondike (#650), all behaviour-neutral. Then Klondike (#652), the legacy Klondike path removed (#653), Golf and TriPeaks on a shared waste (#654). Then the shared board steps and layouts for Klondike (#657, #658), Golf, TriPeaks and Pyramid (#659), Spider (#660), FreeCell (#661) and Yukon (#662) under the CCN limits; the solver module is at 12.6 % duplication. Part 1 was closed by the owner on 2026-12-17 without the quiet-machine timing (the busy-machine runs were noisy; memory unchanged, worst lane pair 29.55 MiB). Part 2 starts after P7-13, which is done (2026-12-18).
- **Done (2026-12-18):** part 2: the curated table names a variant by its stable key (#679) and was generated again with the final solvers, every curated deal proven at the default budget, `PROOF_BUDGET_FACTOR` gone (#680).

### P6-11 — Hints off the redraw path, and no repeated positions

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 2).
- **Depends on:** P5-07
- **Files:** `crates/tui/src/screens/board/guidance.rs` (355 LOC, over the warning: split the hint part out),
  `crates/tui/src/screens/board/{mod,commands}.rs`, `crates/core/src/session.rs` (205 LOC),
  `crates/core/src/games/progress.rs` (270 LOC), tests
- **Problem:** `Board::guidance()` runs on every redraw (`view.rs:119`) and calls `legal_moves()` and `hint()`
  (`guidance.rs:246`, `:276`), so a hint must stay near a millisecond and can never use the solver. Following the hints
  repeats positions (seeds 0-199: Klondike 103, FreeCell 113, Pyramid Relaxed 111 runs end in a repeat), mostly turning
  the stock round with nothing to play.
- **Fix:**
  - The footer asks only whether a hint exists, cached per session revision (move count plus undo position); the hint
    itself is computed when `h` is pressed or the revision changes, never per frame.
  - `Session` keeps a short ring of recent position keys (the engine's `piles()` hashed), rolled back by undo;
    `Game::hint` stays pure, and the session-level hint skips a move whose result is in the ring, falling back to the
    next ranked move. A full stock cycle with no play in between counts as a repeat.
- **Interface between `Game` and `Session` (review 2026-11-25):** `Game` stays stateless, but a single
  `Option<Move>` is not enough: if `Session` rejects a looping move the player would get no hint although a second good
  move exists. `Game` therefore offers its ranked candidates (`hint_candidates()`, best first; `hint()` is the first of
  them), and `Session` takes the first candidate whose result is not in its ring of recent positions.
- **Acceptance:** redraws call neither `hint()` nor `legal_moves()` more than once per revision (test with a counting
  fake game); the hints-only benchmark (`crates/core/tests/hint_perf.rs`), driven through the `Session` hint with its filter (not `Game::hint` alone), shows repeats at most 5 of 200 per variant and
  no variant wins fewer deals than in T-48; undo restores the ring.

### P6-10 — Hint and in-play check knowledge: full, or the player's with a stock memory

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** P5-07 (hint profiles, `HintKnowledge`), O-115 (in-play winnable check), O-150 (the quick options window)
- **Decision:** the orchestrator assigns one at dispatch
- **Files:** `crates/core/src/games/progress.rs`, `crates/core/src/game.rs` (a hint call that takes the knowledge),
  `crates/core/src/solver/**` (only the in-play position check of O-115), `crates/tui/src/settings.rs`,
  `crates/tui/src/screens/settings/**` (Gameplay section), `crates/tui/src/widgets/overlay/quick_options.rs`,
  the board hint call, `locales/*/{settings,board}.toml`, `docs/tech/architecture/**`, `docs/tech/decisions.md`, tests
- **Shared files:** `crates/tui/src/settings.rs`, `crates/tui/src/screens/settings/**`, `locales/en-US/*.toml`
- **Problem:** a hint in play (P5-07) always uses the player's knowledge with a fixed stock memory of 3; the owner wants
  it to be a choice.
- **Fix:**
  - Judging a seed, before or after a game (winnable deals, statistics check, the "this deal" answer of O-115), always
    uses full knowledge. Unchanged.
  - In play (hints and the "from here" answer of O-115) a setting chooses: **full knowledge** (every card, stock order
    included) or **the player's knowledge** with a **stock memory** of 1 to N cards (default 3): the hint may use the
    identity of at most that many stock cards the player has already seen, and nothing else hidden.
  - A stock with fewer cards than the memory, or no stock at all, is handled: the memory is capped by what was seen.
  - The setting is in Settings (Gameplay) and Quick options; an old settings file reads as the player's knowledge, 3.
    The stock memory stands under the knowledge row and is blocked for full knowledge (`docs/tech/settings-review.md`).
- **Plan (solver review 2026-11-25):** depends also on P6-11. `Full` (and any position with nothing unknown, such
  as FreeCell) asks `solve_from` with a small budget in the background and offers its first move.
  `Player { stock_memory }`: the session keeps a FIFO of the last N stock cards the player saw (empty without a stock,
  capped by a short stock); the hint samples K completions of the unknown cards with a deterministic PRNG seeded only by
  a hash of the visible state (never the deal seed), solves each, and votes on the first move. Target: FreeCell hints
  win most deals, Spider 2/4 above 0 %.
- **Sampled worlds and stock memory (review 2026-11-25):**
  - Each sampled world is searched with `search_from_piles` of O-115 on the determinised `Piles`; the voted first move is
    checked against `game.legal_moves()` of the real game before it is offered.
  - The session's `StockMemory` records, for each of the last N stock cards seen, its identity **and its position in the
    talon**, so Klondike draw 3 keeps the phase of its triples when the unknown cards are sampled.
  - Undo also rolls back `StockMemory` (a snapshot per move beside the position history), so undoing a stock draw never
    leaves a card "from the future" in the memory; the no-leak test covers undo.
- **Acceptance:** core tests: with the player's knowledge no hint depends on a face-down card or an unseen stock card
  (two deals that differ only in hidden cards give the same hint); the memory of 1, 3 and N with a long, short and
  empty stock; full knowledge may differ. TUI tests: the setting changes the hint; every complete locale. The hints-only
  table of T-48 measured for both knowledge modes.
- **Done (2026-12-18), decision T-102:** the knowledge per session (#681), the setting (#682), solver hints with full knowledge or nothing hidden (#683), sampled worlds and the stock memory for the player's knowledge (#684), the hints-only benchmark of three modes (#687), a quorum and a margin so the player's knowledge never wins fewer deals than the rules (#689), and the third value "rules only" (#693). The owner chose the player's knowledge as the default and full knowledge for the in-play "from here" answer.

## Solver engine: lane C (2026-12-06)

Decision T-70, `docs/tech/solver-review-2026-12.md`. One shared search engine in `oxysol-core`, reached by strangler
evolution of `Model` and `Store`: the new parts grow beside the old ones, each family moves in its own pull request, and
the old paths go last (O-137). The order of lane C is in "Order of work and pairs". Every card keeps the node budgets of
`crates/core/src/solver/mod.rs` and lists in its PR each verdict or node count it changes.

### P8-58 — Solver engine: visited table, preallocated heap, step buffers, memory test

- **Owner:** Medium
- **Priority:** P2. Decision T-70.
- **Depends on:** P7-56, P7-58 (the same `crates/core/src/solver/search/**` files)
- **Files:** `crates/core/src/solver/search/**` (new `visited.rs` and `step_buf.rs`), `crates/core/src/solver/hash.rs`,
  `crates/core/src/solver/{golf,tripeaks,pyramid}/**` (only the visited set), `crates/core/src/solver/*/steps.rs` (the
  step buffer), `crates/core/tests/solver_memory.rs` (new), `crates/core/tests/solver_perf.rs`, `crates/core/Cargo.toml`
  (only the `[[test]]` entry of `solver_memory` with `harness = false`), `.codacy.yml` (the note for the counting
  allocator), `docs/tech/decisions.md` (T-29), tests
- **Scope:** two PRs.
  - **Visited set and memory test:** `VisitedTable<K>`, pure `std` and safe code, open addressing with linear probing at
    a load of at most 0.7, sized once from the budget; the key passes through `mix` of `hash.rs` before Lemire's
    FastRange, so exact `u32`/`u64` keys spread. It replaces `Seen` in the high-budget depth-first families (Golf,
    TriPeaks, Pyramid); a best-first family keeps `HashSet` with its reserve unless the PR measures a gain. The open
    heap of best-first is `BinaryHeap::with_capacity(budget)`, so it never grows with a copy at its peak.
    `solver_memory.rs` counts allocated bytes with a `#[global_allocator]` (`// SAFETY:` on the `unsafe impl`) and checks
    the static formula of the review per variant and for the worst pair of lanes.
  - **Step buffers and perf:** `StepBuf<S>`, one reused buffer per search, filled, scored, sorted in place and truncated,
    replaces the new `Vec` per node in the six `steps.rs` files. `solver_perf.rs` covers every family with a solver.
- **Acceptance:**
  - identical verdicts and node counts on seeds 0-199 for every variant;
  - a differential test of `VisitedTable` against `HashSet` on random sequences, with keys that differ only in low bits;
  - `solver_memory.rs` passes and stands in the PR with the calculated and the measured peak per variant (Golf from
    27.01 MiB to about 8.7 MiB); the time per deal is not worse than +5 %; timings are reported, not asserted.

### P8-59 — Solver engine: a cooperative stop in `oxysol-core`

- **Owner:** Medium
- **Priority:** P1. The core half of P8-31, split off on 2026-12-06 (decision T-70).
- **Depends on:** P8-58 (the same files)
- **Files:** `crates/core/src/solver/search/**`, `crates/core/src/solver/{mod,position_search}.rs`,
  `crates/core/src/solver/spider/multi.rs`, `crates/core/src/lib.rs` (the exports), `docs/tech/architecture/**` (the
  solver contract), tests
- **Scope:**
  - All four drivers (depth-first, best-first, weighted best-first, beam) poll a stop signal passed in from outside,
    `&mut dyn SearchControl` or `&dyn Fn() -> bool` like the `Finisher` of `search/mod.rs`. They poll when
    `nodes >= next_poll`, never with a bit mask on the node count, which skips a poll when nodes grow in jumps.
  - A stopped search answers `Unknown`, says `stopped: true` in its report and stores no proof. The existing entry
    points keep their behaviour; the stoppable entry is added beside them and named in `architecture.md`.
  - `oxysol-core` gets no clock, no thread and no atomic; the caller builds the signal.
- **Acceptance:** identical verdicts and node counts on seeds 0-49 for every variant when not stopped; a test per driver
  with a signal that stops after N polls ends within one poll interval and answers `Unknown`; the interval is a named
  constant; a test with jumps in the node count (a depth-first probe, a Spider phase change) still stops.

### P8-60 — Solver engine: one contract, dead tests everywhere, shared rules and board parts

- **Owner:** Medium
- **Priority:** P2. Decision T-70.
- **Depends on:** P8-59 (the same files), P7-10 and P7-11 (they define the run limit of the FreeCell family)
- **Files:** `crates/core/src/solver/search/**`, `crates/core/src/solver/board/**` (new),
  `crates/core/src/solver/{mod,position_search,packed}.rs`, `crates/core/src/solver/*/{mod,steps,position}.rs` (only the
  contract methods), `crates/core/src/rules.rs`, `crates/core/src/games/{freecell,yukon,golf,tripeaks}/**` (only the calls
  of the shared rules), `crates/core/src/solver/tests/**` (new `contract.rs`, `oracle.rs`), `docs/tech/architecture/**`
  (the solver contract), `docs/tech/decisions.md` (T-29), tests
- **Result (2026-12-12):** done in eight PRs, #542, #544, #546 and #548 to #552. `search::Finisher` is now `Hooks`. A stored
  node is 24 or 32 bytes for Klondike and FreeCell and 104 for Spider, whose code alone is 96. The dead test of Pyramid
  still sits in its step ordering; P6-15 moves it.
- **Scope:** three PRs.
  - **Completeness:** `best_first.rs` calls `is_dead` on every child, and every driver calls it on the root, before a
    node is counted, stored or inserted. `Outcome::Exhausted` gets a private constructor: only the complete drivers
    (depth-first, best-first) and the root dead check build it, so a pruned plan can never answer `Unwinnable` from an
    exhausted search. TriPeaks delegates its dead test to `Model::is_dead`.
  - **Codec and steps:** one `Store`/`StateCodec` for best-first, weighted best-first and beam, with
    `pack_step`/`unpack_step` to a `u16`, so a node is 24 or 32 bytes with a `[u64; 2]` or `[u64; 3]` code. `apply` on
    the hot path changes only the solver state; a cold `replay` turns the winning steps into engine `Move`s once. A
    family may use a `Position<'a>` that holds `&'a Deal`; no family must.
  - **Shared rules, board parts and tests:** `fits_by_rule`, `freecell_run_capacity` and `rank_plays_onto` in
    `rules.rs`, one definition for the engine of the game and for the solver. `solver/board/` holds foundations,
    columns with `u8` lengths, a talon and `settle_foundations`, which takes `is_safe` as a parameter: Klondike's rule is
    never applied to Yukon or Alaska. Generic contract tests check soundness (every solver step expands to legal engine
    moves and reaches the same state; every code round-trips and finds a wrong bit); one shared exhaustive oracle driver
    runs on fixtures that stay in each family.
  - **Naming:** `search::Finisher` carries both the finishing moves and the stop signal since P8-59; it gets a name for
    what it is (for example `Hooks`) in the PR that touches the family `mod.rs` files.
- **Expected changes:** the dead roots of Spider 2 and 4 suits answer `Unwinnable` instead of `Unknown` (the test in
  `spider/tests.rs` that expects `OutOfBudget` is updated knowingly; sound with the default rules only, P7-13 switches
  it off for `spider_deal_empty`); node counts fall for TriPeaks and for every best-first family. No other verdict
  changes.
- **Acceptance:** seeds 0-199: no `Winnable`↔`Unwinnable` flip, every changed verdict and node count listed in the PR and
  in T-29; the second and third PRs change no verdict and no node count; a test that a pruned driver cannot build
  `Exhausted`; the contract tests and the oracle pass for every family with a solver.

### P8-61 — Yukon family onto the engine: best-first, one comparison for a fit

- **Owner:** Medium
- **Priority:** P2. Split off P6-15 on 2026-12-06 (decision T-70); solver review 2026-11-25 (item 6, Yukon part).
- **Depends on:** P6-15 (the same `search/**` files and the pattern of a migration), P8-60
- **Files:** `crates/core/src/solver/yukon/**` (new `heuristic.rs`, `layout.rs`), `crates/core/src/solver/mod.rs` (the
  budgets), `solver/tests/api.rs`, `crates/core/tests/solver_memory.rs` (the Yukon rows), `docs/tech/decisions.md`
  (T-29, T-41), tests
- **Fix:**
  - `score()` and best-first on the shared engine for Yukon, Russian Solitaire, Alaska, Moosehide and Australian
    Patience; the stored code is 128 bits, 192 where a variant does not fit.
  - Done in P8-60: `fits()` uses the shared rule of `rules.rs` (#548).
  - The `Down` step goes only for the same-suit-down variants, Russian Solitaire and Australian Patience: a card moved
    back could only take the lower card of its suit, which is already home. Yukon, Alaska and Moosehide keep `Down`,
    where a group can build onto it, but not for a card that is safe at home.
  - Done in P8-60: `settle_foundations` gets the Yukon `is_safe`, never Klondike's (#552).
- **Memory (T-70):** the budgets stay (100,000; Australian Patience 300,000, a heavy search of about 15.7 MiB).
- **Acceptance:** seeds 0-199: no verdict flips; Unknown on seeds 0-49 lower for Yukon (32 %) and Australian Patience
  (34 %); the peak within the formula of the review; time and peak memory before and after are in the PR; the Yukon
  rows of T-29 and the T-41 table replaced.

## Documentation, card style and game

### P7-03 — Technical documentation and README

- **Owner:** Small
- **Depends on:** the clean-code cards P8-14 to P8-16
- **Files:** `README.md`, `AGENTS.md` (the architecture boundaries only), `docs/tech/{architecture,workflow,dev-bridge,game-rules,snapshot,mst,sound}.md`
- **State 2026-12-14:** a first comparison found 21 errors, mostly in numbers, tables and examples; they are corrected
  (#612). This card repeats the comparison at the end of the phase, when the code is final.
- **Scope:** compare every path, module, type, signature, command, limit and number in these documents with the code, and
  correct what is wrong, missing or said twice. Each contract has one home, and the other documents link to it. No new
  `conventions.md` and no `testing.md`: the code rules are in `AGENTS.md`, the commands and the kinds of tests in
  `workflow.md`. A number that the next game would make wrong is left out, except in the README.
- **Acceptance:** a table of the findings, each with its place in the document and in the code; `README.md` describes only what
  the current version does, and its tables match the argument parser and the key table; `cargo xtask docs` passes.

### P8-04 — Card style: Russian suits (Unicode)

- **Owner:** Small
- **Depends on:** P7-04
- **Files:** `assets/cards/fronts/russian/style.toml` (new), `locales/*/cards.toml` (the style name key)
- **Shared files:** `locales/en-US/cards.toml`, `locales/pl-PL/cards.toml`
- **Scope:**
  - The fifth new card style: the Russian suit names Крести, Пики, Черви and Бубны, with the court labels Валет, Дама and
    Король. The names and labels are checked against a cited source named in the PR. The suit symbols may be the French
    symbols when the symbols are the same; the style is then distinct by its names and labels, which is the point of it.
  - The same rules as P4-08 (ASCII letters, colour tokens, no font glyphs needed, colour never the only signal).
- **Acceptance:** the same tests as P4-08; the cited source is in the PR description; both locales carry the style name.

## Developer testing infrastructure: the strict gate and MCP inside the game

The linter itself, P8-06, moved to phase 7 on 2026-12-04 (decision T-67).

Owner request 2026-11-21, built on the dev bridge (phase 6, P6-07 to P6-09) and the screenshots (phase 7, P7-06 to
P7-09); decision T-44. Every dev frame is checked by structural lint rules that target the regression classes this
project has actually shipped. O-69 (the window height jumped between tabs), O-70 (a tooltip stayed under a window),
O-73 (two panes both looked focused) and O-84 (footer text ran onto the `Now:` row) each become a rule. A small,
MCP server inside the game, `--dev-mcp` (T-78), lets AI agents drive play sessions with the commands of `--dev-bridge`.

The linter belongs to the dev-gated interface layer, `oxysol-tui` behind the `dev` feature, not to `oxysol-core`.
The engine knows nothing about the screen (AGENTS.md, architecture boundaries). The MCP protocol is its own package, `oxysol-mcp`; only the
composition root `oxysol` uses it, under the feature `dev-mcp`, and default and release builds never build it.

### P8-07 — Layout linter: `--dev-strict` gate

- **Owner:** Small
- **Depends on:** P8-06, P7-08
- **Files:**
  - `src/cli.rs`;
  - `src/dev_bridge/**`;
  - `xtask/src/scenarios.rs` (a `--strict` switch that passes the flag through);
  - `docs/tech/workflow.md`;
  - `tests/integration/dev_bridge.rs`;
  - tests.
- **Scope:**
  - `--dev-strict` (dev builds only, with `--dev-script`) makes the run exit with a non-zero code when any `error`- or
    `warning`-level lint issue occurs.
  - The run still writes all frames, the log and the manifest. The manifest lists the issues and the exit reason.
- **Acceptance:**
  - With `--dev-strict`, a scenario that triggers a rule exits non-zero and its manifest names the code.
  - With `--dev-strict`, a clean scenario exits zero.
  - Without the flag, a run exits zero and still reports the warnings.

### P8-69 — Snapshot crate: the SVG and PNG pictures as an injected tool

- **Owner:** Medium (implementer Hydrogen; reviewer Opus)
- **Priority:** P2. Owner request 2026-12-09 (decision T-76). Runs before P8-08, which returns its PNG images.
- **Depends on:** P8-06 (the trace calls in the board view must stay where they are)
- **Files:** `dev/snapshot/**` (new workspace package `oxysol-snapshot`, `publish = false`); the root `Cargo.toml` (the
  workspace member); `crates/tui/src/headless/svg/**` (moved out); `crates/tui/src/headless/mod.rs`; `crates/tui/src/lib.rs`
  and `crates/tui/Cargo.toml` (only what the move needs); `src/dev_bridge/images.rs` and its tests; `Cargo.toml` of
  `oxysol` and `xtask` (the optional dependency behind `dev-bridge` and `art`); `xtask/src/screenshots/**`,
  `xtask/src/icon/render.rs`; `tests/architecture/main.rs`; `AGENTS.md` (the boundary and the dependency direction);
  `docs/tech/architecture/**`; `docs/tech/architecture/dev-bridge.md`; tests
- **Problem:** the pictures of the developer tools live in three places: `oxysol-tui` renders a `Buffer` to SVG under
  feature `dev` (`headless/svg`, reading `Theme` only for the default text and background colours), the dev bridge
  rasterizes the SVG to PNG with the embedded font (`src/dev_bridge/images.rs`), and `xtask` has a second rasterizer for
  the icon (`xtask/src/icon/render.rs`). Product code carries tooling, and the PNG path exists twice.
- **Fix (T-76):**
  - New package `oxysol-snapshot` in `dev/snapshot`: `Buffer` → SVG (the current renderer, unchanged output) and SVG →
    PNG with the embedded oXySol Mono font, deterministic on every system. Its `Options` take resolved RGB colours,
    never a game type. Dependencies: `ratatui` (the buffer and style types only), `resvg`, `thiserror`; no project
    package, no files, terminal, clock or localization. Errors are its own `thiserror` types.
  - `oxysol-tui` keeps no picture code. It offers the default text and background colour of a theme as plain RGB
    through its own API (no snapshot type), so the composition roots can fill `Options`.
  - The composition roots inject: `oxysol` under feature `dev-bridge` (bridge `capture` and `snapshot`, script frames)
    and `xtask` under feature `art` (screenshots, animations, icon) depend on `oxysol-snapshot`; the icon uses the same
    rasterizer, so the second copy goes.
  - `AGENTS.md` and `architecture.md` name the package, its boundary and the direction `oxysol` → `oxysol-snapshot`,
    `xtask` → `oxysol-snapshot`; no product package depends on it.
  - `tests/architecture/main.rs`: `oxysol-snapshot` depends on no project package, and no product package depends on
    `oxysol-snapshot` or `oxysol-mcp`.
- **Acceptance:** the SVG files of the scenario pack and of `cargo xtask-art screenshots` are byte-identical before and
  after (the PR shows the comparison); PNGs keep their dimensions; `cargo tree -p oxysol` (default features) and
  `cargo tree -p oxysol-tui --features dev` contain no `oxysol-snapshot` and no `resvg`; the architecture tests pass and
  fail on a deliberately added forbidden dependency; `cargo xtask check --quick` and the no-default-features clippy pass.

### P8-08 — MCP inside the game: `--dev-mcp`

- **Owner:** Medium, in three parts on one branch and one draft pull request (owner, 2026-12-10, decision T-78): part 1
  Medium (Hydrogen), part 2 Small (DeepSeek Flash), part 3 Large (Neon); the orchestrator checks part 1 before part 2 starts
  and reviews the whole.
- **Depends on:** P8-06, P7-07, P8-69
- **Files:**
  - `dev/mcp-server/**` (new workspace package `oxysol-mcp`, `publish = false`) with its `README.md`;
  - the root `Cargo.toml` (the workspace member, the feature `dev-mcp` of `oxysol` that turns on `dev-bridge` and
    `dep:oxysol-mcp`, and the new workspace dependencies `rmcp`, `tokio`, `base64` with exact versions);
  - `src/cli.rs`, `src/main.rs` and `src/dev_bridge/**` (only what the second transport needs: the flag and the shared
    command handler);
  - `deny.toml` (only if a new licence must be allowed; say which);
  - `tests/architecture/main.rs`, `tests/integration/**` (the MCP session test);
  - `AGENTS.md` (the package and the dependency direction), `docs/tech/architecture/**`, `docs/tech/architecture/dev-bridge.md`,
    `docs/tech/workflow.md`;
  - tests.
- **What it is (T-78):** `oxysol --dev-mcp` serves the game over MCP on stdio: the same commands, the same session and the
  same log as `--dev-bridge`, which stays as it is. An MCP tool becomes a bridge command and the bridge answer becomes the
  tool result, so there is one command handler and two transports. One process is one game; the MCP client starts the
  process, so there are no child processes to manage. The package `oxysol-mcp` holds the protocol (`rmcp` on a `tokio`
  runtime, `base64` for images); it depends on no project package and gets a handler from `oxysol` that takes and returns
  the bridge's JSON. Default and release builds do not know the flag and do not build the package.
- **Tools:** `new_game(cols, rows, game, seed, theme, lang, ascii)` (the state and the text frame); `step(actions[])` (one
  action or a short batch of `key`, `mouse`, `resize` and `tick`; the latest state, the `warnings` and, optionally, the text
  frame); `capture_screenshot(format = "png")` (the PNG of `oxysol-snapshot` as MCP image content, the path of the file and
  the state with its warnings); `get_logs(tail = 50, warnings_only = false)`; `quit`.
- **Parts:**
  - **Part 1, the base (Hydrogen):** the package, the dependencies (passing `cargo deny`), the feature and the flag, the
    MCP server over stdio wired to the bridge handler, the tools `new_game` and `quit`, and an integration test that
    starts `oxysol --dev-mcp`, plays `new_game`, quits and finds the process ended. Push after each step; if the budget
    ends, push a `wip` commit and report what is done.
  - **Part 2, the middle (DeepSeek Flash):** `step`, `capture_screenshot` and `get_logs` on the pattern of part 1; the full
    test of the acceptance; the README that shows how to register the server in VS Code, Antigravity, Claude Code and
    Gemini CLI; the documents.
  - **Part 3, the end (Neon):** a review of parts 1 and 2 and its fixes: the process ends cleanly on end of input and on an
    error, every error is a typed error of its module, the tool descriptions say what an AI needs; QA-R1-14 (under the
    size notice the quit question has no `overlay_rect` in the state); the PR is marked ready.
- **Acceptance:**
  - An integration test starts `oxysol --dev-mcp` and runs a multi-step session through MCP: a new game, keys, a mouse
    click, a resize and a tick; it captures a PNG and checks the header of the image content, reads the warnings and the
    logs, quits, and finds the process ended.
  - `cargo tree -p oxysol` (default features) contains no `oxysol-mcp`, `rmcp` or `tokio`, shown in the PR; the
    architecture test fails when a product package depends on `oxysol-mcp` or `oxysol-mcp` on a project package.
  - `--dev-bridge` answers exactly as before (its tests unchanged).

## Music: the second set

One PR per piece. The rules, the structure and the acceptance are in `phase-07.md`, section "Every piece"; the format is in
`docs/tech/architecture/mst.md` (P7-38).

### P8-09 — Jazz piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/jazz_2.mst`, `assets/audio/music/jazz_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "A sunny café on a Sunday morning: coffee, small talk, and a quick game between two jokes."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P8-10 — Pop piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/pop_2.mst`, `assets/audio/music/pop_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "A drive to the sea with friends: the windows are down and everybody sings."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P8-11 — Electro piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/electro_2.mst`, `assets/audio/music/electro_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own: "Raise the Floor".
- **Description:** "A dance floor wakes up: the beat pulls everybody in, holds its breath, and lifts off."
- **Changed (T-83):** the first piece for this card, about a city at night, sounded calm and not electro to the owner. It
  became P9-11, and this card got a new description.
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P8-12 — Calm piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/calm_2.mst`, `assets/audio/music/calm_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own.
- **Description:** "A lake at dawn: the mist rises slowly and nobody has to be anywhere."
- **Acceptance:** as "Every piece" in `phase-07.md`.

## Settings: the rest of the review of 2026-12-02

The findings are in `docs/tech/settings-review.md`. The other cards of the review are in phase 7.

### O-148 — Settings: a list that stays in place and notes that fit

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** O-147
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `locales/*/settings.toml`
- **Scope:**
  - The label column is as wide as the longest label of the active tab.
  - The list width uses the widest value each row can take, so the list and the pane stay still while a value changes.
  - "(low contrast)" moves from the value of the table color to the reason line. That note has at most 100 columns in every locale.
  - The "sound is not available" line shows only while a sound row has the focus.
- **Acceptance:** a test steps every row of every tab through its values and the list does not move; no note is cut at 100 × 30 in any locale; the preview stands beside the Cards list at 100 × 30 where it fits.

## Code review: Clean Code and Clean Architecture

Owner request 2026-12-02, decision T-57. These cards run after the other code cards of this phase, because they touch
every crate. They run one at a time, in this order: P8-13, P8-14, P8-15, P8-16.
P8-17 (the application, the sound crates and `xtask`) follows the same rules in phase 10 (T-84).

Rules for P8-14 to P8-17 (P8-17 is in `phase-10.md`):

- **No behavior change.** No expected value in a test changes, no public contract changes, no new dependency.
- **Comments:** remove each one that repeats the code, including `///` and `//!`. Keep what describes a public API, the meaning of a constant, the reason behind a non-trivial solution, a `// SAFETY:` or a TODO. Correct a kept comment that is no longer true.
- **Magic numbers and strings:** a literal that carries a meaning becomes a constant named after the meaning, not after the value (`MIN_TERMINAL_COLUMNS`, never `ONE_HUNDRED`). A value used in more than one place has one constant. A literal that explains itself stays: 0, 1, an index, the halves of a centered box, a `tracing` message, test data.
- **Names and functions:** a function that does several things is split only where the parts get clear names. No new layers, traits or helpers with one caller that only move lines.
- A card that would pass about 600 changed lines becomes several PRs, one per directory, each compiling on its own.

### P8-13 — Architecture review: dependencies, layers and responsibilities

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-43
- **Files:** `docs/tech/reviews/code-review.md` (new)
- **Scope:**
  - Compare the code with the boundaries in `AGENTS.md` and `architecture.md`: game rules outside `oxysol-core`, state changed outside `Session`, storage or audio details in the interface, types that know too much, modules that depend on each other in a circle, the same knowledge kept in two places.
  - Rank the findings by the harm they do, each with file, line, the smallest fix and what it costs. Say also what is good and stays.
  - Propose cards for the findings worth fixing. The orchestrator adds them; the owner decides about every change of a contract.
- **Acceptance:** every finding names a real place in the code and a real consequence; nothing is proposed only because a book says so.
- **Outcome:** the owner accepted all six proposals; they are the phase 9 cards P9-34 to P9-39, the sixth replaced by the cycle check P9-39 (T-95, T-97).

### P8-14 — Clean code: `oxysol-core`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-13, O-137, P8-44, P8-81
- **Files:** `crates/core/src/**`
- **Scope:** the rules above, for the engine, the games and the solver. In the solver the macro `waste_model!` of `solver/waste/`
  (O-137, #659), which writes the whole `Model`, `FromStart` and recipe code of Golf and TriPeaks, gives way to plain `impl`
  blocks in `golf/` and `tripeaks/` that call the shared functions of `waste/`, so each game reads and navigates like the others
  (owner 2026-12-17). The list of heavy searches of T-70, today `is_heavy_search` in `crates/tui/src/solver.rs` (P8-31, #685)
  beside the measured threshold of `solver_memory.rs`, becomes part of the solver recipe in `oxysol-core`, so one source
  says which search is heavy (review 2026-12-18; the TUI side changes with it).
- **Acceptance:** all tests pass unchanged, with the same solver node counts; `solver_perf.rs` is at most 5% slower; the PR lists the comments that were wrong; no macro writes a `Model` implementation.

### P8-15 — Clean code: the screens of `oxysol-tui`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-14, P8-06, O-148
- **Files:** `crates/tui/src/screens/**`
- **Scope:** the rules above. Sizes and distances of the layout get names that say what they are for.
- **Acceptance:** all tests pass unchanged, including the snapshots in every locale.

### P8-16 — Clean code: the rest of `oxysol-tui`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-15
- **Files:** `crates/tui/src/**`
- **Scope:** the 200 ms interface tick is named once: today `TICK` in `terminal.rs` and `INTERFACE_TICK` in
  `widgets/solver_work.rs` (P8-31, #686) say the same (review 2026-12-18). Then the rules above, for everything outside `screens/`: the application, widgets, themes, card styles, input, mouse and localization. Localization keys used in more than one place get one constant.
- **Acceptance:** as P8-15.

## Tests

Owner requests 2026-12-03 and 2026-12-04, decisions T-58 and T-64. The findings are in `docs/tech/test-review.md`, the times
in the part that P7-54 adds to it. The cards change the tests themselves, one suite at a time, in this order: P8-22, P8-26,
P8-27, P8-28. The cards that make the checks faster, P8-45 to P8-51, have their own section below.

Rules for these four:

- **Two kinds of PR.** First the structure (shared helpers, deduplication, speed) with every assertion unchanged, then the
  content (new, stricter, merged and removed tests). A card may have more PRs, never one that mixes the two.
- **Removing:** the removals and merges of the review are approved (owner, 2026-12-04). Another test is removed only when a
  named test catches the same fault. The PR breaks the code once and shows which test fails.
- **A new or stricter test** is shown to fail once on broken code.
- **No silent pass:** a helper that cannot prepare its data fails the test that called it. It neither returns early nor calls
  `std::process::abort`, which kills the other tests of the binary and hides their results.
- **Small improvements** on the way are welcome inside the files of the card: names that say what is proved, a doc comment
  that became wrong, a wait on a condition instead of a wall clock.
- No change outside the tests. A fault found in the game becomes its own card.
- The PR gives the number of tests and the time of the suite before and after, measured as P7-54 did.

### P8-22 — Integration tests: one shared harness, the missing storage tests

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P7-53, P7-54
- **Files:** `tests/integration/**`, `docs/tech/test-review.md`
- **Scope:**
  - **Large improvement:** one module `tests/integration/support/` for what each file now writes for itself: the temporary
    home with its paths and an open storage or connection (`autosave`, `sqlite_storage`, `migration`, `guide_setting`), the
    `App` with test dependencies and the key presses (`autosave`, `audio`), and a step to a menu entry or a tab **by its
    name**, so that a new menu entry (O-121) breaks no test that counts key presses.
  - **Deduplication:** the databases of versions 1 to 6 in `migration.rs` come from one list of schema steps and one function
    that stops at a version. What each version test checks stays.
  - **From the review:** the two tests that return early; corrupt rows in `settings` and `games`; a migration that fails
    half-way; a saved game and settings that survive the migration from version 1; an orphaned `saved_game`; a `.corrupt`
    file that exists already; the invalid and the low-contrast `theme.toml`; `App` with `ThreadSolver` and `SqliteStorage`;
    all three values of a proof. `guide_setting.rs` goes, with the merges and the removal of the review.
  - **Optimization:** `tick_until` waits for the worker and not for two seconds of a busy machine; a database is written once
    and copied where several tests start from the same one.
- **Acceptance:** the rules above; no file of the suite has an own copy of a shared helper; no file above 300 lines.

### P8-26 — E2E tests of the binary: nothing passes silently, the missing error paths

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** P8-22
- **Files:** `tests/e2e/**`, `docs/tech/test-review.md`
- **Scope:**
  - **Deduplication and the silent pass:** all six tests start with the same lines, which pass when the temporary folder
    cannot be made. One helper makes the home, starts the program, fails with a clear message and returns the exit code and
    both outputs as text.
  - The child process gets a fixed language and no variable of the host that the game reads.
  - **Optimization:** the two `--version` tests become one, and one run of `--help` serves the checks on its text, so fewer
    processes start.
  - **From the review:** the other options in the help text; a wrong value (`--seed abc`, `--colors 8`) ends with code 2; a
    home that cannot be written ends with code 1 and says why; a copy of the program beside `oxysol.portable` keeps its data
    in that folder.
  - The helper is written so that the journeys of P7-01 (phase 9) can use it. They are not built here.
- **Acceptance:** the rules above; the suite passes on Windows and Linux in CI, also with `LANG` set to another language.

### P8-27 — Architecture tests: the rules as data, all boundaries of `AGENTS.md`

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-22
- **Files:** `tests/architecture/**`, `docs/tech/test-review.md`
- **Scope:**
  - **Large improvement:** one table per kind of rule instead of one function with its own reading and checking per crate: which
    dependencies a crate may have in each section of its manifest, and which names its sources may not use. A new crate is
    one row, and a crate of the workspace without a row fails the test.
  - **From the review:** an allowlist for `oxysol-tui` instead of the list of eight forbidden crates; the dev and build
    sections of `oxysol-core`; `xtask` uses `oxysol-audio` without `device`; `dev-bridge` is not a default feature; the
    sources of `oxysol-tui` use no files, network, processes or printing, no raw colors outside the theme, and deal only
    through `Session`; `print!`, `eprint!`, grouped imports and `pub use games` are found too.
  - The check looks at code, not at comments, strings or test modules. It uses no new dependency; if it cannot be done
    reliably without one, the report says so.
  - **Optimization:** each source file is read once for all rules.
- **Acceptance:** the rules above; every boundary named in `AGENTS.md` ("Architecture boundaries") is a row or is listed in
  the report with the reason why it cannot be tested; a message names the file, the line and the rule.

### P8-28 — Engine tests of `crates/core/tests`: every variant pinned, every option played

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-22
- **Files:** `crates/core/tests/**`, `docs/tech/test-review.md`
- **Scope:**
  - **From the review:** the golden deals cover `Variant::ALL`, and a variant without one fails the test; the TriPeaks flow
    really checks that a card is uncovered and covered again; the saved JSON pins every kind of move and pile; the random
    playout also plays with options that are not the default and replays `forced_finish()`; the stale numbers in
    `curated_seeds.rs`; the five proven duplicates go.
  - **Deduplication:** `golden.rs` is one list of variants and layouts with one test that names the variant in its message;
    the two manual benchmarks `solver_perf` and `hint_perf` share their table and their timing.
  - **Large improvement:** a fast check of curated deals that runs without `--ignored`: one very easy deal per variant is
    solved and replayed. The full table stays a manual run.
  - **Optimization:** the playout plays the fewest seeds and steps that still reach every kind of move in every variant;
    the PR shows that with a count and the time.
- **Acceptance:** the rules above; a new variant without a golden deal, or a new option without a playout, fails a test.

## Faster checks

Owner decision 2026-12-04 (T-66), from the measurements of P7-54. The reasons, the numbers and the estimates are in
`docs/tech/test-review.md`, first in its section "Decisions After the Review". Today `cargo xtask check --quick` takes 271 s
with nothing changed; the aim is 50 to 70 s. The order is in "Order of work and pairs".

Rules for all seven:

- **Nothing is checked less** than the card says. A combination goes only when the code does not branch on it, and the PR
  names the line that shows this. A test is removed only as in T-58.
- A changed test is shown to fail once on broken code.
- The PR gives the time before and after, three runs each on the same machine with nothing else running, and the number
  of tests that ran.
- An estimate that does not come true is reported, not forced by dropping more.

### P8-47 — `xtask`: music pieces in parallel, the lint reads a file once

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P7-54
- **Files:** `xtask/src/mst/render.rs`, `xtask/src/mst/render/**`, `xtask/src/mst/tests/**`, `xtask/src/lint/**`,
  `xtask/src/worktrees/tests.rs`
- **Scope:**
  - The test of all pieces in all styles runs the pieces in parallel. Every piece is still checked in every style.
  - A WAV file is encoded only when somebody wants it.
  - The four lint rules that need a syntax tree share one, parsed once per file.
  - The tests of `worktrees` build their Git repository once and copy it.
- **Acceptance:** the lint reports the same findings on the repository and in its tests; the same pieces, styles and limits are
  checked; `cargo xtask lint` takes below 8 s on the machine where it took 17 s.

### P8-49 — Interface tests of the board: draw only what is checked

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P7-54
- **Files:** `crates/tui/src/screens/board/tests/{yukon_hints,now_row,face_down,footer,layout}.rs`,
  `crates/tui/src/accessibility_tests/board.rs`, shared helpers of these tests
- **Scope:**
  - `yukon_hints` keeps all 40 seeds and every card. It asks the guidance of the board, and draws the whole screen only for one
    card of each kind (movable, blocked, face down) per variant.
  - `now_row`: the two tests go through the same 864 cases, so they become one pass with both assertions.
  - `accessibility_tests::board` searches on one board per variant instead of a new program for every step; `face_down` plays
    its moves in one program instead of restoring the game after each.
  - `footer` and `layout`: every variant, every language, every size and every glyph mode stays, but not each with each where
    the code does not combine them. No second drawing of an unchanged screen.
- **Acceptance:** the PR lists for each test the combinations before and after and the line of code behind each one that went;
  the slowest of these tests takes below 5 s.

### P8-50 — Interface tests of the settings and windows: move without drawing

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P7-54
- **Files:** `crates/tui/src/screens/settings/tests.rs`, `crates/tui/src/screens/settings/tests/**`,
  `crates/tui/src/screens/game_select/fold_scroll_tests.rs`, `crates/tui/src/layout/scale_tests.rs`,
  `crates/tui/src/widgets/card/tests/styles.rs`, `crates/tui/src/widgets/overlay/tab_focus_tests.rs`,
  `crates/tui/src/widgets/overlay/dock/keys_tests.rs`, shared helpers of these tests
- **Scope:**
  - The helpers that go to a tab or a row read the state instead of drawing the screen after every key. One test still goes
    from the main menu to the settings by what is drawn.
  - `fold_scroll_tests` draws an unchanged screen once; `dock::keys_tests` scrolls by pages and still sees every line.
  - `tab_focus_tests` keeps every theme, color-vision mode, color depth and glyph mode; only repeated drawings go.
  - `card::styles` and `scale_tests`: the combinations of the review that the code does not know (a front with fixed ranks in
    every language, a window that does not depend on the game) go.
- **Acceptance:** as in P8-49.

## Hints and the end of a game

Owner request 2026-12-04, decision T-64. In a Klondike game the win needed a card back from a foundation, but the hint only
said to draw from the stock, where one card was left. The reasons are in the code: the ranked rules of Klondike never take a
card off a foundation, the look ahead sees it as a loss of 100 points for the card and stops two moves later, and the stock is
the answer whenever nothing else fits, also when turning it changes nothing.

These cards build on P6-11 (ranked candidates, no repeated positions), O-115 (a check of the current position) and P6-10 (what
a hint may know) of phase 7. Order: P8-29 → P8-30 → P8-31, then P8-32 in phase 9 (T-84); P8-33 goes with P8-56.

### P8-29 — Hints: a ranking per game, the stock last, cards back from a foundation

- **Owner:** Medium
- **Priority:** P1. Owner report 2026-12-04.
- **Depends on:** P6-11, P6-10, O-137
- **Files:** `crates/core/src/games/*/moves.rs`, `crates/core/src/games/progress.rs`, `crates/core/tests/hint_perf.rs`,
  `docs/tech/decisions.md` (T-48), tests
- **Scope:**
  - **The stock is the lowest rank.** Drawing or turning the stock is offered only when no other candidate is of use. It is
    of use itself only when it can bring a card that can be played now or after another move; otherwise it is no candidate.
  - **A card back from a foundation** is a candidate when it makes a move possible that could not be made without it and that
    gains something: a face-down card turns over, a column becomes empty, or a waste card finds a place. It ranks below every
    move that gains directly and above the stock. The card that was just taken back is not offered to go home at once, and
    the other way round.
  - **A ranking per game:** for every game of the menu the list of its kinds of moves from best to worst, with the reason for
    each place, in T-48. Moves that change nothing (a king between empty columns, a card back and forth) are no candidates.
  - The ranking is measured, not guessed: the hints-only benchmark over seeds 0-199 before and after. A change stays only
    when its game wins at least as many deals.
- **Acceptance:** a test with the position of the report: one card in the stock that fits nowhere, a win only through a card
  off a foundation; the hint offers that card and following the hints wins. The same with Yukon rules. No game wins fewer
  deals than before, Klondike draw 1 and 3 win more; the table is in T-48. A hint stays below 5 ms in a release build,
  reported by an `#[ignore]` release benchmark, not asserted in the check (T-70).

### P8-30 — Hints: say when the game can no longer be won

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-04.
- **Depends on:** P8-29
- **Files:** `crates/core/src/session.rs`, `crates/core/src/games/progress.rs`, `crates/tui/src/screens/board/**` (the hint, the
  status line, the guide), `locales/*/board.toml`, `docs/tech/architecture/**`, tests
- **Scope:**
  - Today the game sees a dead end only when no move is legal at all. With a stock that may be turned again, or a card that
    can go back and forth, there is always a legal move.
  - When the player asks for a hint and no candidate brings anything new, the engine follows all legal moves from here. If
    they only lead round in a closed circle without a win, the hint says **No win is possible from here**, with undo, restart
    and new game as the ways on, and marks no card.
  - It is said only when the whole circle was searched. When the limit of positions is reached first, the hint offers its best
    candidate as before and says nothing about winning. The limit is a named constant and keeps the answer below 50 ms in a
    release build, reported by an `#[ignore]` release benchmark, not asserted in the check (T-70); the result is kept
    until the next move or undo.
  - The search uses only what the player can know: a move that turns over an unknown card ends the circle, and then nothing is
    claimed. A stock that has been turned through once is known.
- **Acceptance:** tests with a closed circle over the stock, over two columns and over a foundation, and with positions where
  one move out of twenty leads out of the circle; over seeds 0-199 of every variant no position that the solver can still
  win is called lost; texts in every offered locale fit at 100 × 30.

### P8-31 — Solver at work: an animation and a real stop

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-04. The runtime and interface half since 2026-12-06; the core stop is P8-59
  (decision T-70).
- **Depends on:** O-115, O-137, P8-59
- **Files:** `src/solver.rs`, `crates/tui/src/solver.rs`, `crates/tui/src/app/{deals,search}.rs`,
  `crates/tui/src/widgets/overlay/**`, `crates/tui/src/screens/{board,stats}/**`, `crates/tui/src/glyphs/**`,
  `locales/*/{board,stats,common}.toml`, `docs/tech/architecture/**` (the solver contract), tests
- **Problem:** while the solver works the screen stands still, and cancelling only drops the answer: the running search goes
  on to the end of its budget and the next question waits behind it.
- **Scope:**
  - **Stop:** `src/solver.rs` keeps the id of the current question in an `AtomicU64`; the stop signal of P8-59 reads it,
    so cancelling or a new question ends the running search. The answer is
    `Answer { id, proof, moves, nodes, stopped }`; a stopped search stores no proof.
  - **Memory (T-70):** at most one heavy search (Spider 2 and 4 suits, Pyramid Relaxed, Australian Patience) runs at a
    time. When `Lane::Position` needs one while `Lane::Deals` runs one, the deals search is stopped and asked again
    after the position answer. Both lanes together stay within 32 MiB of solver heap with no budget cut.
  - **Animation:** one `SolverWorkWidget`, the same at all four places where the solver works: the search for a winnable
    deal, the check of a chosen deal in the header, the check in the statistics and the check of O-115. P8-32 (phase 9) uses
    it for the best move. It moves with the tick of the interface (200 ms), in Unicode and ASCII, always with a word beside it. With
    reduced motion it is a still sign with the text.
  - **When it takes long:** after about one second the line also says how to stop it (`Esc` in a dialog; a key or button where
    there is none) and how long it has worked; `App` measures the time. Stopping works at any time and by mouse too.
  - No progress channel and no change of the budgets of `Lane::Deals` (no `Probe` mode); either would need its own
    decision.
- **Acceptance:** a stopped search ends within 100 ms in a release build, reported by an `#[ignore]` release benchmark, and
  the next question starts at once; a test that a heavy deals search is stopped for a heavy position question and asked
  again; the solver table of seeds 0-49 is unchanged and at most 2 % slower; tests with a held solver for every place:
  the animation moves, stands still with reduced motion, the stop is offered and works by keyboard and mouse.
- **Done (2026-12-18):** a real stop and at most one heavy search (#685), one `SolverWorkWidget` at the four places (#686), the time worked and how to stop after one second (#688), and the stop key `t` in the key table with a deterministic preemption test (#691). The stop ends within 1.5-3.5 ms, the solver table of seeds 0-49 is 0.57 % slower, the two lanes stay at 30.50 MiB measured.

### P8-33 — Settings: the "No moves left" dialog can be switched off

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** none
- **Files:** `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/screens/board/{moves,guidance_parts}.rs`,
  `locales/*/{settings,board}.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, tests
- **Scope:**
  - A switch **No moves dialog** in Settings (Gameplay) and in the quick options, on by default, saved for all games (T-56).
  - Off: nothing opens by itself. The status line and the guide say that the game can no longer be won and name undo, restart
    and new game, and the dialog opens when the player asks for a hint. The sound stays.
  - The switch changes only what opens by itself; the answer of P8-30 to a hint always comes.
- **Acceptance:** tests for both values in a game without legal moves, with and without undo; an old settings file reads as on;
  nothing is said by color alone; every offered locale fits at 100 × 30.

## Snapshot: the state of a game as text

Owner request 2026-12-04 (T-65), narrowed on 2026-12-10 (T-77). The program exports the game being played as text that a person
can read and that is written for an AI: the AI can explain a position or look for a move, and a fault report can show the exact
position. The export is in English only. JSON is the base format and TOML an option. Both formats are written from one serde
structure with the workspace crates `serde_json` and `toml`, so no new dependency and no hand-written conversion. The default
**player view** hides what the player cannot see. The **full view** is an option for a fault report.

A saved game stays as T-03 has it: variant, seed, move log and cursor, so undo, statistics and achievements keep working after a
load. The packed code made from the solver words (the former P8-36) and the code as a quick save (the former P8-42) are
post-0.9 backlog (T-77). The meta files and the JSON Schema of the former P8-38 and P8-39 went into P8-37, as text inside the
export.

Order: P8-35 → P8-37 → P8-41 and P8-40 (P8-40 also after P8-62) → P8-70 (after P8-41 and P8-08).

### P8-34 — Snapshot: the decisions

- **Owner:** orchestrator with the owner (2026-12-10). The analysis was replaced by decision T-77, and this list is the
  contract for P8-35, P8-37, P8-40 and P8-41.
- **Codes**, one character set for all of them: printable ASCII that is safe in a shell, a URL and a chat.
  - Rank `A 2 3 4 5 6 7 8 9 T J Q K`, so that every card has two characters; suit `S H D C`; a card is rank then suit (`AS`,
    `TH`). A face-down card in the player view is `XX`.
  - A pile is the letter of its kind and a one-based index where a game has more than one: `T1` … tableau, `F1` …
    foundation, `C1` … free cell, `R` reserve, `S` stock, `W` waste. Pyramid and the TriPeaks family name their positions
    in the same way. P8-35 lists every code it uses for each game, taken from the piles of the engine.
  - A move is `<from>-<to>`, with `x<n>` when it moves more than one card (`T3-F1`, `T2-T5x3`). A move with no target
    has its own word (`S` turns the stock; a Pyramid pair or removal is named by its places). P8-35 lists them all with a
    description.
  - The codes of `crates/core/tests/flows/common.rs` (with `10` for a ten) are changed to these.
- **The fields**, in this order: `format` (the version of the format, starting at 1; a field that is renamed or removed
  raises it, a new optional field does not), `game` (the stable name of the variant), `options` (the rule options),
  `view` (`player` or `full`), `counters` (moves, passes or deals left, elapsed seconds), `piles` (each pile code with its
  cards from the bottom to the top), `legal_moves` (move codes), `rules` (a short English text of this game's rules) and
  `guide` (a short text for an AI: what the codes mean, how to name a move, and what it cannot know in the player view).
  The full view adds `seed` and `moves`, the moves from the start.
- **Player view** (the default): face-down cards are `XX`, the stock gives only its count, and there is no seed, no move
  log and no redo tail. **Full view** (an option): every card, the stock in order, the seed and the moves.
- **Where it lives:** the codes in `oxysol-core` (module `notation`: writing, reading and descriptions, no serde_json and no
  files); the export in `oxysol` (`src/snapshot/`); the interface asks for it through a trait and knows neither files, JSON
  nor TOML. No new dependency direction.
- **No JSON Schema file and no separate meta files.** Golden files and a round trip (written, read back, the same
  structure) keep the format honest. The rules and the guide are inside every export.
- **In the game:** a board command (named in P8-40 from the command table of P8-62) writes the export into the folder
  `snapshots` beside the database, as `<game>-<date>-<time>.json` (or `.toml`), never over an existing file. A status line
  says where it is. The format and the view are settings. Clipboard copy is not part of this phase.

### P8-35 — Snapshot: codes of cards, piles and moves

- **Owner:** Small
- **Depends on:** — (the contract is P8-34, decision T-77)
- **Files:** `crates/core/src/notation.rs` and `crates/core/src/notation/**` (new), `crates/core/src/lib.rs`,
  `crates/core/tests/flows/common.rs`, `docs/tech/architecture/**`, tests
- **Scope:** writing and reading of every code of P8-34, each with its description, for every game of the menu, and an error
  type that names the wrong place in the text. The golden deals of the tests use these codes instead of their own.
- **Acceptance:** every card, pile and move is read back as it was written; no two things of one game share a code; wrong
  text gives an error and never a panic; the PR lists the pile and move codes of each game.

### P8-37 — Snapshot: the export of a game, JSON or TOML

- **Owner:** Small
- **Depends on:** P8-35
- **Files:** `src/snapshot.rs` and `src/snapshot/**` (new), `src/lib.rs`, `assets/snapshot/**` (new: the rules text of each
  game and the guide), `docs/tech/architecture/snapshot.md` (new, a short description of the format), `docs/tech/architecture/**`, tests
- **Scope:**
  - A pure function that makes the export from a `Session`, a view (player or full) and a format (JSON or TOML), with the
    fields of P8-34 in their order. The same game gives the same bytes.
  - One serde structure for both formats; JSON through `serde_json`, TOML through `toml`. A value TOML cannot hold (an
    absent field) is left out, never written as an empty placeholder.
  - The rules text of each game comes from `docs/wiki/rules/**`, shortened, never from memory; the guide explains the codes
    and the views. Both are built into the program.
- **Acceptance:** golden files for one game of each family in both formats; JSON and TOML read back into the same structure;
  the player view holds no hidden card in any field, checked by two deals that differ only in hidden cards and give the
  same player export; the moves of a full export replayed from the seed give its state; a variant without a rules text
  fails a test; the PR shows the answers of an AI that got only one player export and was asked for the top cards and the
  legal moves, checked against the export.

### P8-40 — Snapshot: export the game from the board

- **Owner:** Small
- **Depends on:** P8-37, P8-62
- **Files:** `crates/tui/src/{action,input,settings,storage}.rs`, `crates/tui/src/input/**`, `crates/tui/src/settings/**`,
  `crates/tui/src/app/**`, `crates/tui/src/screens/{board,settings}/**`, `crates/tui/src/widgets/overlay/**`, `src/**` (the file),
  `locales/*/{board,help,settings}.toml`, tests
- **Scope:** a board command that writes the export as P8-34 says, with a status line that names the file. The format (JSON
  or TOML) and the view (player or full) are settings, player view and JSON by default. The interface asks through a trait
  and knows neither files, JSON nor TOML.
- **Acceptance:** tests by key and by mouse; a folder that cannot be written gives a message and the game goes on; an
  existing file is never overwritten; the help lists the command; every offered locale fits at 100 × 30.
- **State (2026-12-12):** two pull requests. The first is merged (#534): the command `x`, the file and the status line,
  always with the player view and JSON. The second adds the two settings, view and format.

### P8-41 — Snapshot: the export beside the pictures of the developer tools

- **Owner:** Small
- **Depends on:** P8-37, P7-08
- **Files:** `src/dev_bridge/**`, `docs/tech/architecture/dev-bridge.md`, `tests/integration/dev_bridge.rs`
- **Scope:** `snapshot` of the bridge accepts `json_path` beside `svg_path` and `png_path`, with the view (full by default
  for the developer tools); a batch run writes a `.json` with the same name beside each picture and lists it in the
  manifest.
- **Acceptance:** the JSON and the picture of one frame belong to the same `frame_id`; two runs give identical files; a path
  that cannot be written gives `ok: false`.

### P8-70 — MCP: the state of the game as a tool

- **Owner:** Small
- **Depends on:** P8-37, P8-41, P8-08 (decision T-79)
- **Files:** `src/dev_bridge/**`, `dev/mcp-server/src/**`, `dev/mcp-server/README.md`, `docs/tech/architecture/dev-bridge.md`,
  `tests/integration/dev_bridge.rs`, `tests/integration/dev_mcp.rs`
- **Problem:** through `--dev-mcp` an AI sees the text frame and the interface state, but not the game itself in the codes of
  P8-34, so it reads cards off a drawing and cannot name a move the way the export does.
- **Scope:**
  - A bridge command `export` with `view` (`player` by default, or `full`) and `format` (`json` by default, or `toml`) that
    answers with the export of P8-37 as text in the response, the same bytes as the function of P8-37 for that session. It
    does not advance a frame.
  - The MCP tool `get_state(view, format)` maps onto it, as every tool of P8-08 maps onto a bridge command, and returns the
    export as text content with the state and its `warnings`. `oxysol-mcp` still depends on no project package.
  - The tool description says what the views hide, that the player view is the default, and that the moves it lists can be
    played with `step`.
- **Acceptance:** an integration test plays a few moves through MCP and gets the same export as P8-37 gives for the same
  session; the player view holds no hidden card; the full view comes only on request; a wrong `view` or `format` gives an
  error without a bridge call; the `frame_id` does not change; the PR shows the answers of an AI that got only `get_state`
  and was asked for the legal moves, checked against the export.

## Errors and logging

Owner request 2026-12-04, decision T-65. Each card first writes its review as a document and then fixes what it found, in
separate PRs. The orchestrator confirms the list before the fixes start; the owner decides about texts for the player and about
every change of a contract. Both run before the clean code cards P8-14 to P8-16, which change no behavior.

### P8-43 — Review of the error handling

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-13
- **Files:** `docs/tech/reviews/error-review.md` (new); for the fixes `src/**`, `crates/*/src/**`, `locales/*/common.toml`,
  `docs/tech/architecture/**`, tests
- **Scope:**
  - **Every error from its source to its end:** database, files, audio device, clipboard, console, fonts, solver thread, command
    line, themes, music files, the panic hook. Who decides, what the player sees, what is logged, and whether the game goes on
    with correct data.
  - **Lost errors:** `.ok()`, `let _ =`, `unwrap_or_default()` and empty arms outside the tests (about 160 places). Each is
    intended and harmless, or a finding.
  - **Types:** one concrete type per module with its `source`, no text as an error, no variant that nobody produces or
    tells apart.
  - **Messages:** does the player learn what happened, what it means for the game and what to do? An alert that repeats, or one
    for something without consequence, is a finding.
  - **Missing tests:** an error path with harm for the player that no test covers.
- **Acceptance:** every finding has file, line, how to cause it and what the player loses; they are ordered by harm; after the
  fixes each has a test that failed before. What stays as it is has a reason.
- **Outcome:** the fixes are not made here; they are the phase 9 cards P9-40 to P9-43 and part of P9-47 (T-95).

### P8-44 — Review of the logging

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-43
- **Files:** `docs/tech/reviews/logging-review.md` (new); for the fixes `src/logging.rs`, `src/panic_hook.rs` and the log calls in `src/**`
  and `crates/*/src/**`, `docs/tech/architecture/**`, tests
- **Scope:**
  - **Is a fault report enough?** Take five real faults (a game that does not resume, no sound, a wrong font, a crash, a slow
    solver) and say for each whether `oxysol.log` at the normal level shows the cause.
  - **Levels and places:** an error is logged once, where it is decided; an illegal move is never an error; nothing repeats on
    every tick or redraw; the same thing has the same field names.
  - **Size:** the file is emptied only at the start and only above 1 MB. A long run can grow without a limit, and a start after a
    crash can throw away the log of that crash. Propose the smallest rule that keeps the last run.
  - **Privacy:** what the log says about the computer and the player (paths with the user name, terminal, devices), because
    people attach it to a public report.
  - **Cost:** a log call that computes its values although its level is off.
- **Acceptance:** as P8-43; a test shows that the log of a crashed run is still there after the next start, and one that the size
  stays limited during a run.
- **Outcome:** the fixes and the two tests are not made here; they are the phase 9 cards P9-44 to P9-47 (T-96).

## Interface inventory (moved from phase 7)

Found when `docs/tech/architecture/ui-inventory.md` was compared with the code (#385); moved from phase 7 on 2026-12-04. O-153 first, then
O-154, because both change code of the theme; O-155 goes with P8-57.

### O-154 — WGL4 test: the real character set; old comments of the interface code

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** O-153
- **Files:** `crates/tui/src/glyphs/**`, `crates/tui/src/glyphs.rs`, `crates/tui/src/celebration/**`,
  `crates/tui/src/settings.rs`, `crates/tui/src/settings/aids.rs`, `crates/tui/src/theme/{contrast,ansi}.rs`,
  `crates/tui/src/widgets/card/**`, `crates/tui/src/widgets/guide/legend.rs`, `docs/tech/architecture/ui-inventory.md`, snapshots
- **Scope:**
  - `is_wgl4` accepts `✓`, `✗` and `★`. Compare the whole list with the published WGL4 table and remove what is not in it.
    Replace such a character where the game draws it as text, unless the classic Windows console fonts are shown to have
    it; then name the exception and its reason in the test.
  - Comments that describe older code: `///` in `aids.rs`, the module comments of `contrast.rs` and `ansi.rs`, "P7-21
    consumes this setting" in `settings.rs`, the mosaic comments of the card backs, the count of marks in `legend.rs`.
    Delete a comment that only repeats the code.
- **Acceptance:** the report lists every difference between `is_wgl4` and the published table; no behavior change apart
  from replaced characters.

### O-155 — Seed screen: the reason stays after a mouse click

- **Owner:** Small
- **Priority:** P3. Found in the review of P7-19 (#384).
- **Depends on:** P7-19
- **Files:** `crates/tui/src/screens/main_menu/seed_screen.rs`, `crates/tui/src/screens/main_menu/seed_flow_tests.rs`
- **Scope:** an option of the seed screen that cannot open says why under the list. Every mouse event clears this text, also
  the release of the button, so after a click the reason shows only while the button is held. Only the next key press,
  button press or wheel turn clears it; a release or a move does not.
- **Acceptance:** a test clicks "Played seeds" without any played game (press and release) and moves the mouse: the reason
  is still there, and the next key clears it. The test fails before the change.

## Settings, new games and the scenario pictures (2026-12-04)

Remarks of the owner while playing, and faults seen in the pictures of `cargo xtask-art scenarios` (P7-09). The cards that
share `crates/tui/src/screens/settings/**` (O-148, P8-33, P8-53, P8-54 and P8-56) run in one lane.

### P8-53 — Settings, Sound: an icon to listen to every sample

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** O-148
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/sound_row.rs`, `crates/tui/src/glyphs.rs` and `crates/tui/src/glyphs/**`,
  `locales/*/{settings,help}.toml`, `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** a sample plays only with `p`, which the footer names. A player with a mouse has nothing to click, and nothing on
  the screen says that a sample is playing.
- **Scope:**
  - Every row of the Sound tab that has a sample shows a listen icon. A click on it plays the sample, as `p` does.
  - While the sample plays, the icon changes its color and its shape, or moves. It never changes by color alone, and the ASCII
    set has its own two forms. With reduced motion it only changes its shape.
  - A second click, or `p` again, stops the sample. At its end the icon returns to the first form by itself.
  - A row that is not available, or a build without sound, shows no icon that can be clicked.
- **Acceptance:** tests for click, `p`, stop, the end of the sample, another row while one plays, ASCII and a build without
  sound. Every symbol is in the character set that the glyph tests allow. Pictures of both states are in the PR.

### P8-54 — Settings: the preview follows the table color and the table feel

- **Owner:** Small
- **Priority:** P2. Fault reported by the owner 2026-12-04.
- **Depends on:** none
- **Files:** `crates/tui/src/screens/settings/preview.rs`, `crates/tui/src/screens/settings/tests/preview.rs`
- **Problem:** after a change of the table color the cards of the preview stay on green.
- **Cause:** `preview.rs::draw` never calls `Theme::with_table(settings.table_colour)`, as `screens/board/view.rs` does, and does
  not draw the table feel (`table_feel::draw`). The list `PREVIEWED` of the tests has neither `TableColour` nor `TableFeel`.
- **Scope:** the preview draws its table through the same code as the board. Both fields join `PREVIEWED`.
- **Acceptance:** the test fails without the fix; pictures of two colors and two feels are in the PR.

### P8-56 — "Winnable deals only": a row in the settings and a readable switch

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** O-148
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/screens/game_select/**`, `locales/*/{settings,menu}.toml`,
  `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** the setting `winnable_only` is saved but can be changed only in "Choose a game". There it reads
  `[ w Winnable deals only: off ]`: the key looks like a part of the name, and nothing shows that this is a switch.
- **Scope:**
  - Settings, Gameplay gets the row "Winnable deals only" with On and Off. Its description says that every new game is then
    checked by the solver, that a typed seed is dealt as typed, and that games with changed rules are not searched.
  - It is the same value as in "Choose a game": a change in one place shows in the other.
  - "Choose a game" shows a switch with both answers and its key, for example `Winnable deals only (w):  [Yes]  No`. The chosen
    answer is marked by its shape too, not by color alone. The switch for undo above it gets the same look.
  - The same words for the two states in both places, in every language.
- **Acceptance:** tests for keyboard and mouse in both places, for the shared value, for ASCII, for the longest translation at
  the smallest supported size, and for a game with changed rules. Pictures of both screens are in the PR.

### P8-71 — "Choose a game": the winnable note speaks of the chosen game

- **Owner:** Small
- **Priority:** P3. Found in the review of P8-56 (decision T-83).
- **Depends on:** P8-56
- **Files:** `crates/tui/src/screens/game_select.rs`, `crates/tui/src/screens/game_select/**`, tests
- **Problem:** the note under the switch "Winnable deals only" asks whether any rule option is changed
  (`options.is_default()` in `winnable_hint`), but the search asks only about the options of the chosen game
  (`is_default_for(variant)` in `crates/tui/src/solver.rs`). With a changed Golf rule the note warns under Klondike too,
  which is still searched. The mark "no search for winnable deals" in the list has the opposite gap: it does not look at
  the options, so a game with changed rules looks as if it were searched.
- **Scope:** the note and the mark use the same question as the search. No new text if the existing keys say it.
- **Acceptance:** tests with one changed option: the game it belongs to shows the mark and the note, and a game it does
  not belong to shows neither; they fail without the fix.

### P8-72 — Settings, Sound: fewer and clearer listen buttons

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-12 (decision T-86).
- **Depends on:** P8-53
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/glyphs.rs`, `crates/tui/src/glyphs/**`,
  `crates/tui/src/app/listen.rs`, `crates/tui/src/app/listen_tests.rs`, `crates/tui/src/app/listen_tests/**`,
  `crates/tui/src/app/menu_cues/**`, `locales/*/settings.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`
- **Problem:** all 13 rows end with the same `[►]`, which is also the focus marker and the value arrow, so every row looks as if
  it played. The 13 buttons have 10 different samples: Sound plays the same as Timbre, Where it plays the same as Music, Win
  effects the same as Win celebration. The footer says "Listen" while the same key stops. At a level of 0% the button shows
  that it plays and nothing is heard. Each step of the Music level plays a menu tick over the music sample.
- **Scope:**
  - A button stands only on rows that change which music is heard or how it sounds: Timbre, Music, the four genres, Fades on a
    win and Win celebration. Sound, Where it plays and the three effects rows have none; an effect is heard when its level moves.
  - The button is `[♪]` when silent and `[■]` while playing; in ASCII `[p]` and `[#]`.
  - The footer says "Listen" or "Stop". On a row without a button it does not name `p`, and `p` plays the unavailable cue.
  - With the master level at 0%, or the level the sample uses at 0%, there is no button, and the reason line says that the
    volume is 0%.
  - A step of the Music level plays no menu cue while a sample plays.
- **Acceptance:** tests for the rows with and without a button, both signs in both glyph sets, the footer in each state, `p` on a
  row without a button, a level of 0%, and a level step during a sample. No row moves. The key line fits at 100 × 30 in every
  locale. Pictures of both states are in the PR.

### P8-73 — Sound: a sample names its piece, and every row has its own turn

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-12 (decision T-86).
- **Depends on:** P8-72
- **Files:** `crates/audio/src/library.rs`, `crates/audio/src/library/**`, `crates/audio/src/engine/listen.rs`,
  `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/app/**`, `crates/tui/src/screens/mod.rs`,
  `crates/tui/src/screens/settings/**`, `crates/tui/src/test_doubles.rs`, `src/audio/**`, `locales/*/settings.toml`,
  `docs/tech/architecture/**`
- **Problem:** the library reads the titles of the manifest and drops them, so nobody knows which piece plays. All rows share one
  counter (`src/audio/sample.rs`), so going back and forth between two genres with two pieces always plays the same piece of each.
  The sample of "Fades on a win" starts the menu music again from its beginning, where O-157 asked for "as it was before".
- **Scope:**
  - The library lists its music and win pieces with id, title, tags and length.
  - The `Audio` trait offers this list and the piece that plays now. The contract text changes in the same PR.
  - Each genre, Music and Win celebration has its own turn: a new sample of a row is the next piece of that row.
  - The line under the list shows "Playing: <title> (<genre>, 1 of 2)" while a sample plays. Titles are names and stay in
    English in every language (T-86); the rest of the line is a localization key.
  - After the sample of "Fades on a win" the menu music goes on from where it was (its own commit).
- **Acceptance:** a test that switches between two genres hears every piece of both; every music and win piece has a title and a
  length above zero; the line disappears at the end and on stop, and fits at 100 × 30 in every locale; the architecture test
  passes.

## Commands per screen (2026-12-07)

### P8-62 — Input: navigation and one command enum per screen

- **Owner:** Medium (implementer Hydrogen; reviewer Opus or Neon)
- **Priority:** P3. Owner request 2026-12-07 (decision T-73).
- **Depends on:** P7-64, P7-70
- **Files:** `crates/tui/src/action.rs`, `crates/tui/src/input/**`, `crates/tui/src/app/event.rs`, `crates/tui/src/screens/**` (the `handle` functions), `crates/tui/src/widgets/overlay/**` (the handlers), tests
- **Problem:** `Action` mixes navigation, game moves, interface toggles and dialogs; `f`, `u`, `p`, `[` and `]` mean
  different things on different screens, and every screen ignores most actions with `_`. P7-64 makes the help and the
  dispatch honest with a scope per binding; the meaning overload stays.
- **Root fix:** a small shared navigation enum (`Up`, `Down`, `Left`, `Right`, focus, `Select`, `Back`, `Help`, `Rules`,
  `Quit`, `ForceQuit`) and one command enum per screen, so each screen's match is exhaustive without `_`.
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
- **Acceptance:** no `_` on an input enum in a screen or window handler; the key table maps a key to a scoped command;
  the help is generated from the same table; all screens behave as before (tests).

## Navigation by name (2026-12-10)

### O-165 — Scripts choose an action by its name, never by a count of key presses

- **Owner:** Medium (reviewer Opus)
- **Priority:** P2. Owner request 2026-12-10 (decision T-80).
- **Depends on:** P8-62, P8-68 (its scenes)
- **Files:** `crates/tui/src/headless/**`, `crates/tui/src/screens/{main_menu,settings}/**` (the list of entries made
  readable), `src/dev_bridge/**`, `docs/tech/architecture/dev-bridge.md`, `dev/scenarios/**`, `xtask/src/screenshots/**`,
  `tests/integration/support/**`, the tests that walk a menu, `docs/tech/test-review.md`
- **Problem:** a script that reaches a menu entry by pressing Down a fixed number of times breaks silently when the menu
  changes. The screenshot scene `settings` pressed Down three times; after Statistics and Achievements were added it opened
  Achievements, and only P8-68 found it. `tests/integration/support/menu.rs` already steps by name, but it keeps its own
  copy of the order of the menu.
- **Steps (finding card, two pull requests):**
  - **a) Review.** Every script that navigates by counted keys: the scenes of `xtask/src/screenshots/**`, the scenarios
    of `dev/scenarios/**`, the bridge tests, `tests/integration/**` and the interface tests. A table in
    `docs/tech/test-review.md`: where, what it reaches, how it reaches it.
  - **b) Plan.** In the first PR body: which ids exist and where they come from.
  - **c) Remedy, PR 1.** An entry of a menu or a tab of the settings is chosen by a stable id taken from the program's own
    list (the action names the snapshot already reports), never from a copy: a `Headless` call that selects and opens it
    through the same input path as a key, and a bridge command (`action` with `id`) that MCP `step` can use too. An
    unknown id is an error that lists the valid ones.
  - **d–f) PR 2.** Every script of the review uses the ids; the copied list in `tests/integration/support/menu.rs` goes;
    tests that only restated a key count are removed with a reason; a test shows that a new menu entry breaks no scene.
- **Acceptance:** no script or scene reaches a menu entry or a tab by counting key presses (the review table shows each
  one moved); the screenshot `settings` still shows Settings; an unknown id fails with the list of ids; the arrow keys
  themselves are still tested where a test is about navigation.

## xtask tests: the review of O-168 (2026-12-10)

Decision T-81. O-168 (#499) fixed the flaky `worktrees` test and reviewed every test under `xtask/` for isolation,
repeatability, Arrange-Act-Assert and whether it can fail. The pure-logic suites (`lint/*`, `affected`, `docs`,
`check_result`, `report`) are in good shape; these cards fix the rest. All of them change test code only, except O-173 (a
generator bug) and O-174 (a path made injectable). Test code and data count less toward the size of a pull request.

### O-169 — xtask: git fixtures can fail, and ignore the host's git config

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Review finding 1 and 2 of O-168.
- **Depends on:** O-168
- **Files:** `xtask/src/test_support.rs` (or `xtask/src/test_support/git.rs`), `xtask/src/version_scheme/tests.rs`,
  `xtask/src/preflight/tests.rs`, `xtask/src/worktrees/tests.rs`
- **Problem:** the seven git tests of `version_scheme` return silently when `TempRepo::new()` fails (`let Some(repo) = …
  else { return; }`), and the shallow-clone test returns when `git clone --depth 1 file://…` fails, so they can pass
  without testing anything; `.ok() == Some(…)` hides the error. `preflight/tests.rs` does not shield its repos from the
  host's git config (signing, hooks, global and system config), so it can fail on a developer machine.
- **Fix:** one shared git fixture helper: `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL` set to the null device, a test
  identity, `commit.gpgsign=false`, `gc.auto=0`, `maintenance.auto=false`, written into the repo config where a push
  starts a remote command (see O-168). `version_scheme`, `preflight` and `worktrees` use it; a fixture that cannot be made
  fails with git's stderr instead of returning; the shallow clone passes `-c protocol.file.allow=always`;
  `.ok() == Some(…)` becomes an assertion on the value.
- **Acceptance:** no git test returns early; each fixture failure names the git command and its stderr; the tests pass with a
  global git config that requires signing (show it once with a scratch config).

### O-170 — xtask: `locale_diff` tested on its own repository

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 2 of O-168.
- **Depends on:** O-169 (the git helper)
- **Files:** `xtask/src/locale_diff/tests.rs`
- **Problem:** `locale_diff/tests.rs:86` runs `git show` against the real repository and never tests a valid `--ref`.
- **Fix:** a temporary repository: a valid `--ref`, an unknown `--ref`, a missing locale file (`Io`), and several locales
  that differ (`Differs { count }`).
- **Acceptance:** no `locale_diff` test reads the real repository's history; each case pins its variant.

### O-171 — xtask: the worktrees template leaves no folder behind

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 3 of O-168.
- **Depends on:** O-168
- **Files:** `xtask/src/worktrees/tests.rs`
- **Problem:** the template lives in a `static OnceLock`, so its `TempDir` is never dropped and every test run leaves one
  `oxysol-xtask-worktrees-template-<pid>-<n>` folder in the temp folder (65 had piled up on one machine).
- **Fix:** the template folder is removed when the test run ends (for example the template is built inside a scoped
  helper, or owned by a guard that is dropped at the end of the run), so a run leaves nothing behind. Removing stale
  folders of finished processes before building a new template may be added as a fallback for runs that were killed, but
  is not the fix on its own. Say which and why in the PR.
- **Acceptance:** after a finished test run no template folder of that run is left in the temp folder.

### O-172 — xtask: tests for the lint exceptions and the flag parsers

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 4 of O-168.
- **Depends on:** —
- **Files:** `xtask/src/lint/mod.rs` (its test module), `xtask/src/lint/tests.rs` if new, `xtask/src/main.rs` (its test
  module) or a new `xtask/src/cli_tests.rs`
- **Problem:** `load_exceptions` (missing reason, missing rule or path, invalid TOML), `is_excepted`, `read_text` (NUL and
  non-UTF-8 files skipped), `is_test_path` (`*_tests/`, `test_support/`) and `text_findings` have no test; neither have the
  flag parsers of `main.rs` (`parse_check`, `parse_base`, `parse_flag`, `parse_version_flags`).
- **Fix:** unit tests for each, error paths included.
- **Acceptance:** every function named above has a test that fails when its rule is broken (show one per function).

### O-173 — xtask: the curated seed table can be generated for Scorpion

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Bug found by the O-168 review.
- **Depends on:** —
- **Files:** `xtask/src/curated_seeds/render.rs`, `xtask/src/curated_seeds/tests.rs`
- **Problem:** `variant_expr` writes `Variant::Scorpion(ScorpionRules::…)`, but the generated header (`TABLE_HEAD`) does
  not import `ScorpionRules`, so a table with a Scorpion entry does not compile. `table`, `summary_line` and `report` have
  no test, which is why nobody saw it.
- **Fix:** the header imports what `variant_expr` can write (or the expressions use full paths); tests for `table`,
  `summary_line` and `report`, including one that checks every type named by `variant_expr` for `Variant::ALL` is imported.
- **Acceptance:** the new test fails on today's header; a table rendered for every variant names only imported types.

### O-174 — xtask: the error paths of `sync_metadata`

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 4 of O-168.
- **Depends on:** —
- **Files:** `xtask/src/sync_metadata.rs` (a `run_at(root)` beside `run`, and its test module)
- **Problem:** `ParseCargo`, `ParseMetadata`, `InvalidWorkspace`, `InvalidWorkspacePackage` and `run` on a temporary root
  (`OutOfSync`, and the write) have no test.
- **Fix:** `run` takes the root through `run_at(root)` (about 20 production lines); one test per error and both outcomes.
- **Acceptance:** each error variant is produced by a test and pinned.

### O-175 — xtask: the missing branches of `worktrees` and `check_capture`

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 4 of O-168.
- **Depends on:** O-171
- **Files:** `xtask/src/worktrees/tests.rs`, `xtask/src/check_capture.rs` (its test module), `xtask/src/fonts/tests.rs`
- **Problem:** no test for `remove_merged(…, force = true)` or for an orphan folder beside `main`; `check_capture` has no
  test of its tail truncation (`TAIL_LINES`) or of a command that cannot start; the three `build()` tests of `fonts` are
  all `#[ignore]`, so CI never runs `build_font.py` or its errors.
- **Fix:** tests for the two `worktrees` branches and the two `check_capture` paths; for `fonts`, either a fast test of the
  error paths that runs by default, or the reason in the PR why they stay ignored.
- **Acceptance:** each branch named above is reached by a test that fails when the branch is removed.

### O-176 — xtask: unit tests that do not depend on live repository data

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 5 of O-168.
- **Depends on:** —
- **Files:** `xtask/src/fonts/registry.rs` (its tests), `xtask/src/fonts/tests.rs`, `xtask/src/mst/tests.rs`
- **Problem:** `fonts/registry.rs:129` asserts exactly 25 glyphs in the real `assets/cards/codepoints.toml`, so adding a
  glyph breaks a unit test; `mst/tests.rs:65` mixes a synthetic test with a live-repository gate and calls `check_at` twice;
  `fonts/tests.rs:72,92` read the shared fixture folder instead of a temporary one.
- **Fix:** the glyph test checks the parse and the core keys (an exact count only on a synthetic fixture); the `mst` test
  is split in two; the two `fonts` tests use a `TempDir` like their neighbours. Real repository gates stay, named as gates.
- **Acceptance:** adding a glyph to the real registry breaks no unit test; each split test names one behaviour.

### O-177 — xtask: sharper assertions and honest test names

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 6 of O-168.
- **Depends on:** —
- **Files:** `xtask/src/check/bridge.rs`, `xtask/src/sync_metadata.rs`, `xtask/src/check_result/tests.rs`,
  `xtask/src/scenarios/tests.rs`, `xtask/src/icon/tests.rs`, `xtask/src/locale_diff/tests.rs`,
  `xtask/src/screenshots/tests.rs`, `xtask/src/curated_seeds/tests.rs`, `xtask/src/mst/tests.rs` (test modules only)
- **Problem:** `check/bridge.rs:91` compares with its own constant; the test at `:102` is named for the opposite of its
  second assertion; `sync_metadata.rs:199` compares `Option<usize>` values, so a missing key passes; bare `.is_err()` /
  `.is_ok()` without the variant in `check_result`, `scenarios`, `icon` and `locale_diff`; `unwrap_or_default()` hides a
  missing SVG in `screenshots`; `curated_seeds/tests.rs:29` checks only levels 0 and 4; `mst/tests.rs:335` does not say
  which rule fired.
- **Fix:** each assertion pins the value, variant or rule; the misnamed test is split and renamed.
- **Acceptance:** each changed assertion fails on a scratch break of what it now pins (one per file).

### O-178 — xtask: one behaviour per test

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Review finding 7 of O-168.
- **Depends on:** O-177 (same files)
- **Files:** `xtask/src/mst/tests.rs`, `xtask/src/mst/tests/render.rs`, `xtask/src/mst/tests/render_errors.rs`,
  `xtask/src/scenarios/tests.rs`, `xtask/src/check.rs`, `xtask/src/sync_metadata.rs`, `xtask/src/affected.rs`,
  `xtask/src/version.rs` (test modules only)
- **Problem:** several tests check three or four independent scenarios (`mst/tests.rs:176-239` and `:242-273`,
  `render.rs:173-255`, `render_errors.rs:39-83`, `scenarios/tests.rs:155-201`, `check.rs:289-310`,
  `sync_metadata.rs:245-301`); `affected.rs:196` repeats `:192`; `version.rs:76` and `:85` test nearly the same shape.
- **Fix:** split into named single-behaviour tests (Arrange, Act, Assert visible); remove the duplicates with a reason.
- **Acceptance:** no test in these files checks more than one scenario; the count of behaviours covered does not drop.

### O-179 — Test-only modules follow the file naming of the tests

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Found by P8-27 (#496).
- **Depends on:** P8-27 PR 1b (#496)
- **Files:** the ten files in `KNOWN_CFG_TEST_MOD_VIOLATIONS` of `tests/architecture/rules.rs` and the `mod` lines that
  name them (`test_support.rs` of core, music and audio; `exhaustive.rs` of the Golf, Klondike and Yukon solvers;
  `player/fake_device.rs`, `player/log_capture.rs`, `src/audio/genre_pieces.rs`, `src/priority/fake.rs`)
- **Problem:** these `#[cfg(test)] mod …;` files are test code, but their names do not follow `AGENTS.md` (`tests.rs`,
  `*_tests.rs`, or under `tests/`, `*_tests/`, `test_support/`), so the size limits and the source rules treat them as
  production code.
- **Fix:** rename or move each to a conventional path (e.g. `test_support/mod.rs`, `exhaustive_tests.rs`), and empty
  `KNOWN_CFG_TEST_MOD_VIOLATIONS`.
- **Acceptance:** the list is empty and the architecture test passes.

### O-183 — Preflight: a wrapped `Files` line and `{a,b}` in a path

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Found on 2026-12-11 by O-169, O-172 and O-177: preflight warned about files the card names.
- **Depends on:** —
- **Files:** `xtask/src/preflight/card.rs`, `xtask/src/preflight/glob.rs`, `xtask/src/preflight/tests.rs`,
  `docs/tech/workflow.md` (only if it describes the `Files` line)
- **Problem:** `card::parse` reads only the bullet line that starts with `**Files:**`; the paths on its wrapped
  continuation lines (indented lines of the same bullet) are dropped, so `cargo xtask preflight` warns about files the card
  does name. `glob::matches` knows `*`, `?` and `**` but not the `{a,b}` alternatives that many cards use (for example
  `crates/core/src/solver/{packed,hash,mod}.rs`), so those paths never match either.
- **Fix:** the `Files` value runs until the next bullet, blank line or heading of the card; a path segment may hold one
  `{a,b,…}` group whose alternatives are tried in turn (no nesting needed). `**Shared files:**` gets the same treatment.
- **Acceptance:** tests: a card whose `Files` bullet wraps over two and three lines yields every path; a following bullet
  (`- **Problem:**`) is not read as files; `{a,b}` matches each alternative and nothing else, also beside `*` and `**`;
  running preflight on the cards O-169 and O-177 against their merged changes gives no warning for a named file.

## Achievements: the rest of the list (2026-12-07)

Decision T-71: phase 7 gets the counters, the first five achievements, the events and the screen (O-121, O-158, O-159).
The rest of the list of 2026-12-04 comes here.

### O-160 — Achievements: the rest of the list and the latest one in the corner

- **Owner:** Medium
- **Priority:** P3. Owner list 2026-12-04, split off O-121 on 2026-12-07 (decision T-71).
- **Depends on:** O-159
- **Files:** `crates/core/src/achievements/**`, `crates/tui/src/events/**`, `crates/tui/src/screens/board/header.rs`,
  `crates/tui/src/screens/main_menu.rs`, `crates/tui/src/screens/achievements.rs`, `crates/tui/src/glyphs.rs`,
  `locales/*/achievements.toml`, `docs/tech/architecture/**`, tests
- **Scope:**
  - **New counters and rules** in the registry of O-121, each a condition on counters: every variant of a family won
    (one per family), every variant started, wins in a row 3, 5 and 10 (`best_win_streak`), wins in total 50, 100 and 500,
    a win without help (needs counters of hints shown and undos made per game).
  - **The corner:** the latest earned achievement (icon and name) in the top right corner of the main menu and the board
    header when there is room; it is the first thing dropped when there is not.
  - An achievement stays earned when its family gets another variant.
- **Acceptance:** core tests per new rule; the corner shows the latest one and is dropped first at 100 × 30; every offered
  locale fits.

## Code size (2026-12-09)

Decision T-74: production files keep 300 / 500 code lines, test files get 600 / 1000. After it 25 production files are
over 300 lines, five of them within 20 lines of the error; the next feature in one of them fails the lint.

### P8-63 — Code size: split the production files over 300 lines

- **Owner:** Medium (implementer Hydrogen or DeepSeek Flash, one pull request per group; reviewer Opus)
- **Priority:** P2 for the first group, P3 for the rest. Owner request 2026-12-09 (decision T-74).
- **Depends on:** —; the first group goes before O-160 and P8-62, which change `main_menu.rs` and the game menu (Group 2's
  `achievements.rs` is also changed by O-160).
- **Files:** the files below, the new modules split off them, `lint-exceptions.toml` (a reasoned entry for a data-only table), `docs/tech/architecture/**` where a module path in a contract
  changes, tests that move with their code
- **Problem:** `cargo xtask lint` on 2026-12-09 (code lines, warning above 300, error above 500):
  - **near the error:** `crates/tui/src/app/snapshot.rs` 499, `crates/tui/src/storage/memory.rs` 492,
    `crates/tui/src/screens/game_select.rs` 487, `crates/tui/src/screens/game_select/list.rs` 482,
    `crates/tui/src/screens/main_menu.rs` 480;
  - **400 to 450:** `crates/tui/src/app.rs` 446, `crates/tui/src/app/effects.rs` 424,
    `crates/tui/src/screens/achievements.rs` 420, `crates/tui/src/screens/board/moves_panel/entries.rs` 404;
  - **300 to 400:** `crates/tui/src/input/table.rs` 389, `src/console/font.rs` 384, `xtask/src/lint/wildcard_arms.rs` 367,
    `crates/tui/src/widgets/overlay/how_to_play/pages.rs` 365, `src/console.rs` 363, `crates/tui/src/glyphs/wgl4.rs` 357,
    `crates/tui/src/screens/board/mod.rs` 355, `crates/tui/src/widgets/overlay/win_controls.rs` 348,
    `crates/tui/src/glyphs.rs` 337, `crates/tui/src/screens/stats.rs` 330, `crates/tui/src/theme/token_data.rs` 328,
    `crates/tui/src/screens/main_menu/seed_screen.rs` 323, `crates/mst/src/headers/fields.rs` 320,
    `crates/music/src/synth/voice.rs` 306, `src/main.rs` 305, `crates/tui/src/widgets/overlay/dock/dock_view.rs` 301.
- **Fix:** split each file along its responsibilities (drawing, input, state, data tables), not by line count: a new
  module has one reason to change and a name that says it. Move inline `#[cfg(test)]` modules out to a test file first —
  that alone drops `storage/memory.rs`, `src/console/font.rs`, `wgl4.rs`, `glyphs.rs` and `src/main.rs` under 300 lines.
  Data-only tables (`token_data.rs`, `table.rs`) may stay one file when splitting would only scatter one table; such a
  file gets an entry with its reason in `lint-exceptions.toml` instead. Behaviour does not change; tests move with their code.
  - **Group 1 (P2):** the five files near the error.
  - **Group 2:** 400 to 450. **Group 3:** the rest, a few files per pull request.
  - **Done (2026-12-09):** group 1 (#456), group 2 (#463) and group 3 in four parts: 3a the application `src/`
    (#464), 3b glyphs and data tables (#465; `theme/token_data.rs` stays whole with a reasoned entry in the new
    `lint-exceptions.toml`), 3c the interface screens and windows (#466), 3d `mst`, `music` and the wildcard lint (#467).
    No production file is over 300 code lines outside that exception.
- **Steps (each pull request):** a) analysis of the responsibilities in the file; b) plan of the new modules in the PR
  body; c) the split; d) to f) as in T-73 for the tests of the touched code.
- **Acceptance:** no production file above 300 code lines outside a reasoned exception; `cargo xtask check --quick`
  passes after each pull request; no behaviour change (the existing tests pass unchanged apart from moved paths).

### O-196 — `xtask lint` checks the cyclomatic complexity and the duplication

- **Owner:** Medium (DeepSeek Flash; reviewer Opus)
- **Priority:** P2. Owner request 2026-12-17, after O-137 part 1: the limits of T-101 were measured by hand in every pull
  request, each agent with its own script, so the numbers of two PRs could not be compared and a file could slip back.
- **Depends on:** —
- **Files:** `xtask/src/lint/{mod,ccn,duplication}.rs` (two new rules beside `nesting.rs`), `xtask/src/lint/tests.rs` or
  test files of the new modules, `lint-exceptions.toml`, `docs/tech/architecture/**` (the definitions used by `xtask lint`),
  `AGENTS.md` (the code rules name the two limits), `docs/tech/decisions.md` only if the orchestrator gives a decision ID
- **Scope:**
  - **CCN**, on the `syn` tree as `nesting.rs` does: per function 1 + one for each `if`, `while`, `for`, `loop`, `match`
    arm (`=>`), `&&`, `||` and `?`, as the O-137 pull requests counted; a closure counts towards its function. Per file the sum over its functions.
    Code under `#[cfg(test)]` and test files are skipped.
  - **Duplication:** production tokens only (no comments, no string contents, no tests); a token counts as duplicated when
    a window of 25 tokens around it occurs in another top-level module of the same crate directory. Reported per file
    and per module (a top-level directory such as `crates/core/src/solver/`). The method is the one of the O-137 pull
    requests, so their numbers stay comparable.
  - **Limits (T-101):** function CCN above 8, file CCN above 30, file duplication above 45 % and module duplication
    above 30 % are errors in `crates/core/src/solver/**`; the aims (file 30 %, module 15 %) are warnings there. The
    per-file duplication limit skips files under 100 production lines that only put shared parts together and
    configuration files (constants, tables, recipes, lists, a `mod.rs` with only declarations), as T-101 says.
  - **Everywhere else** the same limits are warnings for now, so the check can land without a wave of fixes; the
    clean-code cards P8-14 to P8-17 turn their crates to errors when they are done. The first run's list of warnings,
    per crate, goes into the PR body.
  - A reasoned entry in `lint-exceptions.toml` silences one file or function, as for the line limit.
  - The run stays fast: the duplication index is built once per run, and `cargo xtask check --quick` gets at most a few
    seconds longer (measure it and say so in the PR).
- **Acceptance:** tests with small sources for each counted construct, for a closure, for code under `#[cfg(test)]`, for
  a window that repeats across modules and one that repeats inside one module (not counted), for both exemptions and for
  an exception entry; on today's `main` the solver has no error (O-137 part 1 brought every file under the limits) and
  the numbers for `crates/core/src/solver/` agree with the O-137 tables within one point; `cargo xtask check --quick`
  passes.

## QA findings (2026-12-09)

Decision T-75. Seven QA runs before the 0.7 release (menus, boards, gameplay, windows and resizing, settings and
contrast, nine languages, site and wiki) found no crash, freeze or engine error. The critical findings are the phase 7
gate cards P7-75 and P7-76. The findings below go to new cards here or are added to existing ones; the finding IDs
(QA-R1-01 …) point into the run reports, whose text the cards repeat where it matters.

**Added to existing cards of this phase:**

- P8-62 (input): the empty Statistics show keys that do nothing (QA-R1-03); the low-vision banner: Esc opens the quit
  question, its buttons are reachable only with Left/Right, and it closes without a word (QA-R1-05 to -07); back from a game
  the focus is on New game, not Resume (QA-R1-08); the menu row Quit quits without the question (QA-R1-15); Delete does
  nothing in the seed field although the hint names it (QA-R1-13, QA-R6-10); Esc with a carried card while Possible moves
  has the focus only leaves the panel (QA-R3-02); the first Esc after the win dialog does nothing, and the moves window
  closes after each move (QA-R3-08, -09).
- O-148 (settings): the banner still asks after Low vision was turned on in Settings (QA-R5-05); Clear history says
  nothing when done (QA-R5-06); two "Change" hints in the footer, only one clickable (QA-R5-07).
- O-160 (achievements): the "First win" notice never shows behind the status of the last move (QA-R3-01); the table
  widens when a date replaces "Not yet" (QA-R1-04).
- O-154 (WGL4): the PNG font lacks ★ and ✗ (QA-R2-02); the Help title uses U+00B7 in ASCII mode (QA-R4-04).
- P8-44 (logging): a declined graphics check is logged as an engine error and sets `last_error` (QA-R5-04).
- P8-29 (hints): the Yukon hint names the bottom card of the group and not its pile (QA-R3-06).
- P8-56 (winnable row): the toggle widens the centred game list by 15 columns (QA-R1-02).
- P7-13 (solver options): "winnable only" deals a random Scorpion deal (QA-R1-09).
- P8-08 (MCP server): under the size notice the quit question has no `overlay_rect` in the snapshot (QA-R1-14).
- P8-22 (integration tests): the audio player tests time out under load ("reopen timed out").

### P8-64 — Game menu: the title and the search stay in place

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P2. QA-R1-01.
- **Depends on:** P8-63 (group 1 splits `game_select.rs` and `game_select/list.rs`)
- **Files:** `crates/tui/src/screens/game_select.rs`, `crates/tui/src/screens/game_select/**`, tests
- **Problem:** the whole block of the game menu is centred again as the search filters the list: on the first typed letter
  the title moves from row 0 to row 5 and the search field from row 2 to row 7, so the caret jumps while the player types.
- **Fix:** the title, the search field and the hint rows keep their rows; only the list area shrinks.
- **Acceptance:** a test types into the search and checks that the title and field rows do not move; the dev bridge at
  100 × 30 and 130 × 40.

### P8-65 — Board messages: the right reason for every refusal

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P3. QA-R2-04, QA-R2-05, QA-R3-03, QA-R3-04, QA-R3-05.
- **Depends on:** P8-62
- **Files:** `crates/tui/src/screens/board/moves_reasons.rs`, `crates/tui/src/screens/board/moves_panel/entries.rs`,
  `locales/*/board.toml`, tests
- **Problem:** Possible moves says "Nothing to pick up here" for a card that exists but has no target; FreeCell never names
  the run limit (no text for `NotEnoughSpace`); Pyramid shows "Pick up" where its guide says pick / remove, and "the stock
  is empty" after the last pass instead of "no passes left"; "Turn stock" is listed twice, once for `s` and once for
  Enter.
- **Fix:** one reason per refusal, taken from the `MoveError` the engine returns; the Pyramid labels of its guide; one
  "Turn stock" row. Texts in all nine languages.
- **Acceptance:** a test per reason and game; the dev bridge on Klondike, FreeCell and Pyramid Relaxed.

### P8-66 — Windows, docking and resizing

- **Owner:** Medium (implementer Hydrogen; reviewer Opus)
- **Priority:** P2. QA-R4-01, -02, -03, -05, QA-R3-07, QA-R6-42, QA-R6-43.
- **Depends on:** P8-62
- **Files:** `crates/tui/src/app/dock.rs`, `crates/tui/src/widgets/overlay/dock/**`, `crates/tui/src/widgets/overlay/scroll.rs`,
  `crates/tui/src/widgets/overlay/dialog.rs`, `crates/tui/src/widgets/overlay/help.rs`, `crates/tui/src/widgets/overlay/pause.rs`,
  `crates/tui/src/screens/board/view.rs`, tests
- **Problem:** with Help docked beside the board at 160 × 50 the board keeps drawing its card focus while the docked
  Help has the focus; the layout linter of P8-06 reports it as `DUAL_ACTIVE_FOCUS` (seven frames of the `help`
  scenario, the only issues of the baseline pack, so `cargo xtask-art scenarios --strict` fails on them until this is
  fixed). After a resize a Guide or moves window stays and its side panel is drawn too, so it shows twice; the docked
  Help title is cut to "Rul" and runs into the dock label at 130 columns; the Help scroll position jumps to the middle of
  the page on a resize; below 130 columns `d` changes the remembered side with no visible change; Pause hides the board
  but leaves the Guide title; the quit dialog over the board leaves card borders next to its frame when a translated title
  is longer (de, es, fr, nl); in pl and it the Help window is one column narrower and the flag shows through.
- **Fix:** the board draws no card focus while a docked pane has the focus (as O-73 did for the main menu); one place decides window or panel after a resize; titles shorten before they collide; the scroll keeps its
  first visible line; `d` below the threshold says what it does; Pause hides every panel; a dialog clears an opaque
  rectangle; the Help window keeps the English width.
- **Acceptance:** a test per finding; the dev bridge resizes 160 × 50 → 130 × 40 → 100 × 30 with each window open.

### P8-67 — One word per concept in every language

- **Owner:** Small (implementer DeepSeek Flash, one task per language on one branch; reviewer Opus)
- **Priority:** P3. QA-R6-11 to QA-R6-41, QA-R6-34, QA-R6-44, QA-R6-45, and the notes of the P7-72 translators.
- **Depends on:** P8-65 (it changes board texts)
- **Files:** `locales/{de-DE,es-ES,fr-FR,it-IT,nl-NL,pl-PL,pt-BR,uk-UA}/*.toml`, and in every locale (hidden ones
  included) `help.toml`, `board.toml` and `menu.toml` for the key-name placeholders, the code that fills them,
  `docs/tech/glossaries/*.md` and `docs/tech/pl-glossary.md` (the words of the term table), tests
- **Problem:** one concept has several words in a language: "deal" (it four words, de three, es, pt-BR, uk, pl),
  "winnable" (it), "foundation" (nl, it), the stock action named like the pile (de, uk), goal and target the same word
  (de, nl, pl), hint and help the same word (it), the Settings name (fr), column headings of Statistics (nl, pl, uk, fr),
  the French space before a colon in 54 values. Key names such as PgUp/PgDn and Backspace/Delete are written into values
  and differ per language.
- **Fix:** the term table `docs/tech/glossaries/one-word-per-concept.md` is the source (the R6 report is not in the
  repository); key names come from placeholders, in a first commit before any language. Owner decisions: Dutch keeps
  "Hint" (QA-R6-44), Ukrainian keeps J/Q/K (QA-R6-45).
- **Acceptance:** `cargo xtask-art locale-diff` clean; the dev bridge on the board, the game menu and Statistics in each
  language.

### P8-68 — Player site: pictures of every family, the Pyramid winnable deals

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P3. QA-R7-09, QA-R7-11, QA-R7-12.
- **Depends on:** O-154 (the font glyphs in the pictures)
- **Files:** `docs/site/src/gallery.md` and its translations, `docs/site/src/img/**`, `docs/wiki/rules/pyramid.md`,
  `README.md`
- **Problem:** the gallery shows Klondike, Spider, FreeCell and Pyramid only: no Scorpion, Wasp, Three Blind Mice, Golf,
  TriPeaks or achievements; the theme stills are only on the features page; the Pyramid wiki page has no "Winnable deals"
  section although the curated table has Pyramid seeds.
- **Fix:** stills made with `cargo xtask-art screenshots`; the wiki section like the other games.
- **Acceptance:** `mdbook build` passes; every family has a still.

### O-161 — Site CI: the landing test, fragments, wiki and README links

- **Owner:** Small (implementer DeepSeek Flash; reviewer Opus)
- **Priority:** P3. QA-R7-13, QA-R7-14, QA-R7-15.
- **Depends on:** —
- **Files:** `.github/workflows/pr.yml`, `.github/workflows/site.yml`, the link check script
- **Problem:** no workflow runs `landing.test.js`; the link check strips `#…` and only checks that a file exists, so broken
  fragments (QA-R7-01) pass; only changes under `docs/site/` start the site job, so wiki and README links are never checked.
- **Fix:** run the landing test; check fragments against the built ids; start the check on changes to `docs/wiki/` and
  `README.md`.
- **Acceptance:** a branch with a broken fragment fails the job; the current tree passes.

### O-184 — One focus beside docked Help on every screen; the German moves footer fits

- **Owner:** Small
- **Priority:** P3. Found while working on P8-66.
- **Depends on:** P8-66
- **Files:** `crates/tui/src/screens/main_menu/**` (the seed screen), `crates/tui/src/screens/{game_select,settings,stats,achievements}/**`,
  `crates/tui/src/app/screen.rs`, `crates/tui/src/widgets/overlay/moves_window.rs`, `locales/de-DE/board.toml`, tests,
  `tests/integration/dev_bridge*.rs`
- **Problem:** with Help docked and focused, the seed screen still draws its own focus (`DUAL_ACTIVE_FOCUS` at 160 × 50). The game
  picker, Settings, Statistics and Achievements do the same, but emit no pane trace, so the linter is silent. In German at
  100 × 30 the footer of the possible moves window is 56 columns wide in a row of 50 (`RECT_CLIP_OR_OVERFLOW`, Klondike, seed 42, `v`).
- **Fix:** every screen mutes its focus while a docked pane has it, as the board and the main menu do, and emits the trace. The
  German footer fits. The tests that use the seed screen as the example of a layout warning get another, permanent trigger.
- **Acceptance:** a test over all screens with Help docked and focused, without `DUAL_ACTIVE_FOCUS`; the footer of the moves window
  fits at 100 × 30 in every locale.

### O-186 — Every theme keeps its contrast with 256 colors

- **Owner:** Small
- **Priority:** P2. Found by the review of #615.
- **Depends on:** P9-07
- **Files:** `crates/tui/src/theme/**`, `assets/themes/*.toml` (only if a color has to move), `docs/tech/{architecture,ui-inventory}.md`
- **Problem:** the tests check the contrast of the true colors and of the 16 colors. With 256 colors each color is replaced by the
  nearest of the fixed list (`Swatch::resolve`), and nothing checks the result. Six of the seven themes then miss a limit, also
  the default one: for example 3.91 instead of 4.5 for the text on the table of Dark, 3.59 for the error text of Dracula on its
  surface, and 2.50 instead of 3 for a card back on the table of Light. Only High contrast passes.
- **Fix:** the simplest way that keeps the true colors and the 16 colors as they are. First compare two ways in the plan: the
  conversion takes the nearest color that keeps the limits of its pairs, or a theme may name a 256-color index for a token.
- **Acceptance:** the pair tests of the theme run on the resolved colors of all three depths, for every built-in theme, also with the
  color-vision modes and the low-vision mode; no limit is lowered; pictures of the board of Dark, Light and Nord with 256 colors.

### O-187 — One unknown setting does not reset all the others

- **Owner:** Small
- **Priority:** P2. Found by the review of #615.
- **Depends on:** —
- **Files:** `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `src/storage/**`, `docs/tech/architecture/**`, tests
- **Problem:** the settings are one JSON row that is read as a whole. One value that this version does not know, such as a theme of
  a newer version after going back to an older one, makes the whole row unreadable: the game starts with the defaults, and the next
  change of any setting writes these defaults over the row (`merged_json` without a kept value). All other settings are lost.
- **Fix:** a value that cannot be read counts as missing for its own key only, with one log line that names the key. The row keeps the
  unknown value until the player changes that setting, so going forward again restores it. A row that is no JSON object behaves as
  today.
- **Acceptance:** a row with an unknown theme, an unknown language and a wrong type inside the sound settings keeps every other
  setting; saving another setting leaves the unknown values in the row; the merge between two windows (O-152) works as before;
  an old settings row still reads as before.

### O-188 — The moves panel is the only focus on the board

- **Owner:** Small
- **Priority:** P3. Found while working on O-184.
- **Depends on:** O-184
- **Files:** `crates/tui/src/screens/board/view.rs`, `crates/tui/src/widgets/moves.rs`, tests, `tests/integration/dev_bridge*.rs`,
  `crates/tui/src/headless/action_tests.rs`
- **Problem:** when the possible-moves panel beside the board has the keyboard focus, the board's pane trace still reports the
  primary focus (`board_pane`), and the panel is traced once per active entry plus once more. The layout linter then reports
  `DUAL_ACTIVE_FOCUS` (Klondike, seed 12345, 200 × 60, Right × 6, Tab). O-184 uses this frame as the trigger of the tests of
  the warning plumbing.
- **Fix:** the board's trace is primary only while the board itself has the focus; the panel emits one pane trace. The tests of
  the warning plumbing get another trigger that is not a bug: a synthetic trace in the headless tests, and for the bridge tests
  the simplest real frame that the plan names.
- **Acceptance:** focusing the moves panel gives no `DUAL_ACTIVE_FOCUS` and exactly one primary pane; the warning plumbing tests
  pass with the new trigger.
- **State 2026-12-16:** done (#628). The bridge trigger is now the language tooltip, which O-190 looks at.

### O-189 — Every theme keeps its contrast with 16 colors, or says which pair it cannot

- **Owner:** Small
- **Priority:** P3. Found by O-186 (#624), which made the 256 colors pass and listed what the 16 colors still miss.
- **Depends on:** O-186
- **Files:** `crates/tui/src/theme/**`, `assets/themes/*.toml` (only if a 16-color choice has to move), `docs/tech/{architecture,ui-inventory}.md`
- **Problem:** with 16 named colors some pairs stay under their limit: Tritanopia Light, Accent 2.80, Success 2.47 and
  FocusFg on FocusBg 2.80; Monochrome Light, Border on Surface 1.26; the fixed card reds on a White face 5.15 and on a Light
  gray face 4.09. The low-vision limit of 7:1 is not reached by every named-color pair (High contrast, Error 5.88 and
  CardRed on CardFace 5.15). Nothing tells the player.
- **Fix:** first choose, in the plan, between other named colors for the pairs that can pass, and a documented exception list for
  the pairs that cannot, which the tests read instead of lowering a limit; low-vision pairs follow the same per-pair choice.
- **Acceptance:** the pair tests run on the resolved 16 colors of every built-in theme with the color-vision modes and low vision;
  every pair passes or is named in the exception list with its reason; architecture.md names the list; pictures of Tritanopia
  Light and Monochrome Light with 16 colors in the PR.

### O-190 — The tooltip of the language selector is no sticky hover while the mouse stays on it

- **Owner:** Small
- **Priority:** P3. Found by O-188 (#628).
- **Depends on:** O-188
- **Files:** `crates/tui/src/headless/lint/**`, `crates/tui/src/widgets/language_picker/**` (only if the plan finds the picker
  wrong), `tests/integration/dev_bridge*.rs`, `crates/tui/src/headless/action_tests.rs`, tests
- **Problem:** on the main menu, with the mouse on the language selector (cell 2, 1), a key clears the pointer of the app, but
  the picker keeps its own pointer and still draws its tooltip. The mouse has not moved, so the tooltip is right, yet the
  layout linter reports `STICKY_HOVER_AFTER_KEY`. O-188 made this frame the permanent trigger of the warning-plumbing tests
  of the dev bridge (`warning_trigger()` in `tests/integration/dev_bridge_warnings.rs`).
- **Fix:** first say in the plan which side is wrong: the rule, which does not see the pointer the picker keeps, or the
  picker, which keeps a pointer the app has cleared. Fix that side only, so that the frame gives no finding. The bridge
  tests then need another trigger: a real frame whose finding is not a bug, or, if none exists, a test-only way to put a
  synthetic trace into a bridge frame (behind the feature `dev-bridge`, never in a release build). The plan names which.
- **Acceptance:** the frame of the problem gives no finding; the warning-plumbing tests of the bridge pass with the new
  trigger, still in one helper; a hover that really stays after the mouse left is still reported (a test).

### O-191 — The MCP server removes the copy of the game also when Windows still holds it

- **Owner:** Opus (orchestrator), 2026-12-16
- **Priority:** P2. The `Main` workflow on `main` failed once on Windows (run 49838496870, commit `5977f84`).
- **Depends on:** —
- **Files:** `dev/mcp-server/src/process/child.rs`
- **Problem:** the test `end_of_input_stops_the_server_and_removes_the_private_program_folder` found the private copy
  folder still there after the game had exited. The folder went with the drop of its `TempDir`, which tries once and hides
  the error; Windows can keep the program file of a process that has just ended open for a moment.
- **Fix:** after the game has exited, the folder is removed explicitly and tried again for about one second; if it still
  cannot go, the error is written to stderr instead of being lost.
- **Acceptance:** two unit tests (a folder with its program file goes, a folder already gone is no error); the real-game
  tests of the server pass.

### O-192 — CI pulls the Ubuntu image from a mirror without Docker Hub limits

- **Owner:** Small
- **Priority:** P3. Found on #645 and #646 (2026-12-16).
- **Depends on:** —
- **Files:** `.github/workflows/*.yml`, `docs/task_list/phase-08.md` (this card)
- **Problem:** `install-scripts-lint` pulls `ubuntu:24.04` from Docker Hub; anonymous pulls fail with 429 or an authentication error, so the job fails for reasons outside the code.
- **Fix:** pull the official image from `public.ecr.aws/ubuntu/ubuntu:24.04`; the step checks the same output.
- **Acceptance:** `install-scripts-lint` passes on the PR; no workflow pulls an anonymous Docker Hub image where an official mirror exists.

### O-197 — CodeRabbit reviews on request, as an advisory reviewer

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-17.
- **Depends on:** —
- **Files:** `.coderabbit.yaml` (new), `docs/tech/workflow.md`, `docs/task_list/phase-08.md` (this card)
- **Problem:** the CodeRabbit app is installed but skips every PR ("fewer than 10 stars"), and with no
  configuration it would review in its own language and style, without the rules of `AGENTS.md`.
- **Fix:** `.coderabbit.yaml` with auto-review off (the allowance is 1 to 10 reviews an hour, so it goes to code PRs), English, per-path
  instructions from `AGENTS.md`, generated files filtered out, Clippy, ShellCheck, actionlint, yamllint
  and Gitleaks on. `workflow.md` says how to ask for a review and that auto-merge never waits for it.
  The CodeRabbit Verify environment (build with `dev-bridge`, the game in tmux, ttyd on port 7681) is
  kept in CodeRabbit, not in the repository.
- **Acceptance:** the file passes CodeRabbit's schema v2; `@coderabbitai review` on a PR starts a review.

## MCP for our agents, and one list of games (2026-12-12)

Decision T-87. The MCP server works (P8-08, P8-70), but no agent uses it, and a play session through it still has gaps. The five small
cards below close them one by one. Order (T-89): P8-74 → P8-75 → P8-76 → P8-78, and P8-77 last, after P8-79 to P8-81.
O-185 is an analysis beside them: the whole program should know its games, their variants and their options from one place.

### P8-74 — MCP: our agents can start the server

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Owner request 2026-12-12 (decision T-87).
- **Depends on:** P8-08
- **Files:** `.mcp.json` (new), `dev/mcp-server/README.md`, `docs/tech/architecture/dev-bridge.md`, `docs/tech/workflow.md`
- **Problem:** the README shows how to register the server, but the repository registers nothing, so every agent drives the game through
  `--dev-bridge` in a shell and looks at pictures by reading files.
- **Scope:**
  - A project `.mcp.json` that starts `oxysol --dev-mcp` with the feature `dev-mcp`, with no machine path in it. It builds into its own
    target folder under `target/`, because a running server keeps its program file open on Windows and would block every other build.
  - The README says how long the first start takes, how to build before it when the client gives up waiting, and that the server
    shows the code of the moment it was started, so it must be restarted after a change.
  - A trial: one real check of the interface done only through MCP, with a short list of what helped and what was missing in the PR.
- **Acceptance:** a client started in a fresh checkout lists the tools; `cargo xtask check --quick` passes while the server
  runs; the list from the trial is in the PR.

### P8-75 — MCP: the list of games comes from the program

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Owner request 2026-12-12 (decision T-87).
- **Depends on:** P8-74
- **Files:** `dev/mcp-server/src/**`, `src/dev_bridge/**`, `docs/tech/architecture/**`, `docs/tech/architecture/dev-bridge.md`,
  `tests/integration/dev_mcp.rs`
- **Problem:** `new_game` accepts all 21 variants, because the bridge asks `Variant::from_slug`, but its description names 15: it is a
  copy typed by hand in `dev/mcp-server/src/tools.rs`. The names of the themes there are a copy too.
- **Fix:** `oxysol` hands the server what it can offer (games, themes, languages) when it starts it, beside the command handler. The
  server puts these names into the input schema of `new_game` as the allowed values. `oxysol-mcp` still depends on no project
  package and names no game. The bridge's error for an unknown game lists the same names.
- **Acceptance:** a test compares the schema that the running server sends with `Variant::ALL`, the themes and the offered locales;
  no name of a game, theme or language is left in `dev/mcp-server/src` outside its tests.

### P8-76 — MCP: the text of the screen on request

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Owner request 2026-12-12 (decision T-87).
- **Depends on:** P8-75
- **Files:** `dev/mcp-server/src/**`, `dev/mcp-server/README.md`, `docs/tech/architecture/dev-bridge.md`, `tests/integration/dev_mcp.rs`
- **Problem:** the text frame comes only with `new_game` and, on request, with `step`. Between two steps a model must ask for a picture.
- **Fix:** a tool `get_screen` that answers with the text frame as text content and with the state and warnings as the structured
  result, through the bridge's `snapshot` command, without advancing the frame.
- **Acceptance:** two calls in a row give the same text and the same `frame_id`; the text equals the one of the `step` before it.

### P8-77 — MCP and the bridge: a game starts with chosen rule options

- **Owner:** Small (reviewer Opus)
- **Priority:** P3. Owner request 2026-12-12 (decision T-87).
- **Depends on:** P8-78, P8-81 (the names and values of the options come from their definitions, `OptionDef`)
- **Files:** `src/dev_bridge/**`, `crates/tui/src/headless/**`, `dev/mcp-server/src/**`, `docs/tech/architecture/dev-bridge.md`,
  `tests/integration/dev_bridge*.rs`, `tests/integration/dev_mcp.rs`
- **Problem:** a game with other rules (three passes in Klondike, two free cells) can only be reached by clicking through the settings.
- **Fix:** `start` and `new_game` take `options`, an object in the serialized form of `GameOptions`, and `undo` (default true). An
  unknown option, and one that does not belong to the variant, is an error that names the options that do. The game is dealt through
  the same path as a game from the menu. The option names in the schema come from the program, as in P8-75.
- **Acceptance:** a test per option: the started game has it and the exported state shows it; both errors are tested; a `start`
  without `options` answers as before.

### P8-78 — MCP and the bridge: a move is played by its code

- **Owner:** Small (reviewer Opus)
- **Priority:** P2. Owner request 2026-12-12 (decision T-87).
- **Depends on:** P8-76
- **Files:** `src/dev_bridge/**`, `crates/tui/src/headless/**`, `crates/tui/src/screens/board/**` (one entry point), `crates/tui/src/app.rs`,
  `crates/tui/src/app/{event,play}.rs`, `dev/mcp-server/src/**`, `docs/tech/architecture/dev-bridge.md`, `tests/integration/main.rs`,
  `tests/integration/dev_bridge*.rs`, `tests/integration/dev_mcp.rs`
- **Two pull requests:** the bridge command `play`, then the `step` action of the MCP server.
- **Problem:** `get_state` lists the legal moves in the codes of the snapshot, but none can be played by its code. The model must find the
  card on the screen and click it.
- **Fix:** a bridge command and a `step` action `play` with a move code, read by `notation::read_move`. It goes the way of a move chosen
  in the possible moves window, so counters, sounds, save and win are the same as for a player. An unreadable code and
  an illegal move are errors with their reason and change nothing. The description of `get_state` stops explaining the detour.
- **Acceptance:** a test plays a won game to its end only with codes from `get_state`; the two errors; a played move counts as made by
  hand; `play` outside the board is an error.

### O-185 — Analysis: one place that knows the games, their variants and their options

- **Owner:** Small (inventory: a small model; conclusions and design: Opus; the owner decides)
- **Priority:** P2. Owner request 2026-12-12 (decision T-87).
- **Depends on:** —; before P8-13, P8-14 and P7-13, and before the next game (P8-05)
- **Files:** `docs/tech/game-catalog-review.md` (new); no code
- **Question of the owner:** there should be one list, of families and their variants. Every other list of games should be unnecessary, and
  the rest of the program should simply ask the configuration of the game. The options of a game belong to it too. One structure,
  composed of parts and handed to its users (dependency injection), following SOLID.
- **What is there (T-72):** `Variant::ALL` with `Variant::spec()` in the core and `variant_ui()` in the interface. Known places beside them:
  `GameOptions` (one flat structure for all games, with `for_variant`), `game_option_rows.rs`, the family enums of
  `settings/modes.rs`, `how_to_play/state.rs` and `game_select/catalog.rs`, `src/snapshot/rules.rs`, the budgets and the dispatch of
  `solver/`, the curated table, `layout/mod.rs`, `notation/pile.rs`, the lists in `xtask`, and the names in `dev/mcp-server`.
- **Scope:**
  - **a) Inventory.** Every list, enum, `match` and text table over games, variants or options in `crates/`, `src/`, `dev/` and `xtask/`:
    where, what it says, who asks it, and which kind it is: a copy, derived from the one list, or real behaviour of a game.
  - **b) Judgement.** What can go at once, what can be derived, and what must stay an exhaustive `match` so that a forgotten game is a
    compile error.
  - **c) Design.** At least two ways: to finish the tables of T-72, and a description of a family composed of parts (deal, rules,
    hints, solver recipe, options with their allowed values, presentation) that a composition root builds and injects. For
    each: what the core may know (no locale keys, no terminal), who owns the options and how a game describes its own, tests with a made-up
    game, the cost at run time, and which design patterns earn their place and which do not. The form of the saved games does not change.
  - **d) Measure.** The number of files to touch to add a variant, a family and an option: today and in each way.
  - **e) Proposal.** One way with reasons, and the change as small cards that each leave a working program.
- **Acceptance:** a second search with other patterns finds no list that the inventory misses; every row has a file and a line; the owner can
  decide from the document alone; what it changes in T-72 is said openly.

## One place that knows the games (2026-12-12)

Decision T-88, from the analysis O-185 (`docs/tech/game-catalog-review.md`, section 13 has the shape). Families and variants
are enums, written once; each rule set answers one trait, `GameRules`, and is put together from parts; the interface has its
own trait for the board. These seven cards replace the nine of section 11 of the analysis: the same work, cut by family
instead of by layer, so that a small model can do most of it.

Order: **P8-79 → P8-80 → P8-81**, and only then the solver cards of lane C, from P6-15 on. P8-82 → P8-83 → P8-84 change only
the interface: P8-82 waits for nothing and can run beside P8-79; P8-83 and P8-84 wait for P8-81 and run beside the solver
cards. P8-85 is the last and, since T-90, no longer waits for O-137. Since T-89 the MCP cards, with P8-77 right after P8-81, and then P8-86, come
before P8-82 to P8-85; a card that is ready may still merge earlier.

### How these cards are worked

A large model writes the shape once; a small model fills it in, in small steps that are checked at once.

- **One card, one branch, one pull request,** unless the card names more: a card above about 400 lines of production code is cut
  into several. The steps of a card (a, b, c …) are commits on that branch. Each commit
  compiles, passes the tests of the crates it touches and leaves a working program.
- **After each step** the implementer pushes the commit, ends the turn and reports: the commit, the files, the last lines of
  the tests, and anything that did not fit the pattern. It does not start the next step and opens no pull request.
- **The orchestrator answers every step**: it reviews the commit itself, or gives it to the large model. A step marked
  **[large]** always goes to the large model. Findings are fixed in a new commit before the next step, never by rewriting
  history.
- **The pull request comes last**, when every step is accepted: rebase on `main`, `cargo xtask preflight`,
  `cargo xtask check --quick`, one pull request for the whole card. The last review looks only at how the steps fit
  together. Cards P8-80 and P8-81 may grow past 400 lines for this reason.
- **The review rules** are the checklist that P8-79 writes into `docs/tech/architecture/games.md`. A step that cannot follow the
  pattern is a question to the orchestrator, never a new pattern of the implementer.
- **Nothing changes for the player** in all seven cards: the same deals, hints, verdicts, node counts, texts, and saved data.

### P8-79 — The shape: the list of names, the trait, two families as a pattern

- **Owner:** Large
- **Priority:** P1. Everything below and the solver cards wait for it.
- **Depends on:** O-185
- **Files:** `docs/tech/architecture/games.md` (new), `docs/tech/architecture/**`, `crates/core/src/game.rs`,
  `crates/core/src/game/**`, `crates/core/src/games/{yukon,golf}/**`, `crates/core/src/solver/{mod,recipe}.rs`,
  `crates/core/src/solver/{yukon,golf}/mod.rs`, `crates/core/src/lib.rs`, the tests of `crates/core/src/{solver,achievements}`,
  `xtask/src/lint/wildcard_arms/**` (the lint has to find the enums that the macro writes)
- **Scope:** the types and the rules, not the mass of the work. Two pull requests are fine (a and b, then c to e).
  - **a) Pin the saved texts** before anything moves: a test with the saved form of every variant, of `GameOptions` with every
    option changed, of the folded groups, of the achievement ids, and the old `"free_cell"`. Most of it exists; add what is missing.
  - **b) One list of names.** `game_list!` writes `GameFamily`, `Variant`, both `ALL` lists and the enum that reads saves. A
    rule set value that is missing from the list does not compile. `game.rs` (401 lines) is split by topic.
  - **c) The trait `GameRules`**, without any default method: family, stable key, facts, options, deal, solver recipe. With it
    the types it needs: `OptionId` and `OptionDef` (name in a save, values, get, set), and `SolverRecipe` (budget, covered
    options, the search with its model and strategy already chosen). Decide here what is `pub` and what is `pub(crate)`.
  - **d) Two patterns, complete:** Yukon, a family whose variants differ only in their parts, and Golf, a family with one variant
    and two options. Each has `games/<family>/family.rs`. The old tables stay and stay in use; a test compares every answer
    of the trait with the old table for the families that have moved. The one exception (T-89): a family that has moved is solved
    through its recipe, so its arm of the solver dispatch changes at once; its verdicts and node counts are pinned in step a.
  - **e) `docs/tech/architecture/games.md`**, short: the file tree after all seven cards; what belongs into which file; the trait with the
    meaning of each method; the signature of the interface traits and tables for P8-83 and P8-84 (`BoardLayout`,
    `FamilyUi`, `OptionUi`); a worked example "add a variant" and "add a family"; and **the review checklist**, where every line can be answered
    with yes or no by reading the diff.
- **Not in this card:** the other six families, and any switch of a caller to the trait.
- **Acceptance:** the saved texts are unchanged; a test or a compile-fail note shows that a variant left out of the list is
  an error; the checklist has been applied to Yukon and Golf themselves; a small model can do step a of P8-80 from
  `game-rules.md` and `games/golf/family.rs` alone.

### P8-80 — Six families describe themselves

- **Owner:** Small
- **Priority:** P1.
- **Depends on:** P8-79
- **Files:** `crates/core/src/games/{tripeaks,pyramid,scorpion,freecell,klondike,spider}/**`,
  `crates/core/src/solver/{tripeaks,pyramid,freecell,klondike,spider}/mod.rs` (reading a start position),
  `crates/core/src/solver/{mod,recipe}.rs`, the tests of `crates/core/src/solver`, the comparison test of P8-79
- **Scope:** for each family a `family.rs` with its implementation of `GameRules`, after the pattern of P8-79, and the family
  added to the comparison test. Each family switches its own arm of the solver dispatch to its recipe, after its verdicts and node
  counts are pinned (T-89). The other old tables stay in use. One family is one step, from the simplest to the hardest:
  - **a) TriPeaks** (one variant, one option; the twin of Golf);
  - **b) Pyramid** (two rule sets, no option; its solver needs the recycles left);
  - **c) Scorpion** (three rule sets, no solver: `None`; `has_stock` follows from the deal; its own copy of `EmptyColumn` goes);
  - **d) FreeCell** (four rule sets; the cell count is an option only of FreeCell and Baker's Game);
  - **e) Klondike** (two options; the recipe holds its own search as it is, through the constructor `custom`
    that this step adds) **[large]**;
  - **f) Spider** (one option; plain search for one suit, pruned search for two and four, through the constructor
    `pruned` that this step adds) **[large]**.
- **Acceptance:** the comparison test covers all 21 variants; no file outside the list changed; node counts are unchanged.

### P8-81 — The engine asks the rules: switch over, old tables removed

- **Owner:** Small
- **Priority:** P1. The solver cards of lane C start after it.
- **Depends on:** P8-80
- **Files:** `crates/core/src/game/**`, `crates/core/src/solver/{mod,recipe,position_search}.rs`,
  `crates/core/src/solver/freecell/{mod,layout}.rs`, `crates/core/src/solver/klondike/position.rs`,
  `crates/core/src/achievements/**`, `crates/core/src/notation/pile.rs`, `crates/core/tests/playout/options.rs`, the solver tests that name
  a deleted constant,
  `crates/tui/src/solver.rs`, callers that the compiler names because a function is no longer `const`, `docs/tech/architecture/**`
- **Scope:**
  - **a) One dispatch.** `Variant::rules()`, written by the list of names, is the only `match` from a variant to its rules;
    `spec()`, `family()`, `from_slug` and `deal_with` ask it. The long `match` of `variant_spec.rs` goes. **[large]**
  - **b) The solver.** The `match` of `search_from_piles`, whose arms already use the recipes, goes; `default_budget`, `has_model`
    and `solver_covers` ask the recipe. The verdicts and node
    counts of the contract tests are identical. **[large]**
  - **c) The options.** `for_variant`, `is_default_for` and the option sets of the playouts follow from the definitions. A new field
    of `GameOptions` without a definition does not compile in the test.
  - **d) The achievements of the families** are built from `GameFamily::ALL`, with the same ids, names and icons.
  - **e) What is left over:** the comparison test and rows 15, 19, 24, 25 and 27 of the inventory in O-185.
- **Acceptance:** the second opinion of the tests (rows 70 to 72 and 74 of the inventory) is untouched and passes;
  `solver_perf.rs` is at most 5 % slower; a search for `match` on a variant or family in `crates/core/src` finds only the
  places that `game-rules.md` allows; `architecture.md` describes the result.

### P8-82 — Interface: a family has one name

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/screens/game_select/**`, `crates/tui/src/settings/modes.rs`,
  `crates/tui/src/settings.rs`, `crates/tui/src/screens/variant_ui.rs` (its test), `crates/tui/src/headless/snapshot_tests.rs`,
  `locales/*/rules.toml`
- **Scope:**
  - **a)** `Rules` of the rules window becomes `GameFamily`; `Rules::ALL` and `from_family` go.
  - **b)** The wrapper `Family` of the game menu goes; `GameFamily` is used directly.
  - **c)** `GameGroup` becomes "favourites, or a `GameFamily`", saved exactly as before; a test pins every saved text first.
  - **d)** The keys `rules.game.freecell` and `rules.game.tripeaks` become `free_cell` and `tri_peaks` in all nine locales, like
    `menu.family` and the saved names, so that a family has one key everywhere. No text changes.
- **Acceptance:** settings saved before the change load the same; no enum in `crates/tui` lists the eight families.

### P8-83 — Interface: texts by key, one table per family, boards behind a trait

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** P8-81, P8-82
- **Files:** `crates/tui/src/screens/{game_ui,variant_ui,mod}.rs`, `crates/tui/src/screens/game_select/{catalog,rows}.rs`,
  `crates/tui/src/screens/board/{state,zoom}.rs`, the callers of the old key functions,
  `crates/tui/src/widgets/overlay/how_to_play/**`, `crates/tui/src/layout/**`, `crates/tui/src/events/achievements.rs`,
  `docs/tech/architecture/**`
- **Scope:**
  - **a) Names by key.** The name of a variant is `common.variant.<key>` and of a family `menu.family.<key>` and
    `rules.game.<key>`, put together in one function each; `label_key`, `title_key` and `name_key` go. First a test that every such key
    has a text in every offered locale, because the compiler does not see a key that is put together.
  - **b) The board.** The trait `BoardLayout` with three implementations, columns, pyramid and peaks, over the code of today; the
    family names its board. **[large]**
  - **c) `family_ui`**: the board, the star and the rules page in one exhaustive table. The keys of an achievement are put together
    from its identifier, as in step a.
  - **d)** The fanned waste of Klondike asks the facts how many cards are drawn, and names no game.
- **Two pull requests:** step a, then steps b to d.
- **Structure:** signatures and tables are in `docs/tech/architecture/games.md`, section 6.
- **Acceptance:** the snapshots of every screen are unchanged in every locale; the real board looks the same for one variant of
  each family at 100 × 30 and 160 × 50 (`--dev-bridge`).

### P8-84 — Interface: the options come from the games

- **Owner:** Small
- **Priority:** P2.
- **Depends on:** P8-81, P8-82
- **Files:** `crates/tui/src/screens/settings/{game_option_rows,tab_fields,options,values,change,descriptions}.rs` and the settings
  tests, `crates/tui/src/screens/board/header.rs`, `crates/tui/src/screens/{option_ui,mod}.rs`, `docs/tech/architecture/**`
- **Scope:** the options stay in the Gameplay tab (owner, T-88).
  - **a) `option_ui`**: label, description, value and header keys of each option in one exhaustive table, with a test that an option has as
    many value texts as values.
  - **b)** The rows of the tab, their values and the change to the next value come from the option definitions; `GameOptionField`
    and its lists go.
  - **c)** The header of the board shows the options that differ from their default, from the same definitions.
- **Structure:** `docs/tech/architecture/games.md`, section 6. `option_ui` has a file of its own, `screens/option_ui.rs`.
- **Acceptance:** the same rows in the same order with the same texts; no file of the interface lists the seven options except `option_ui`
  and the one test that pins the order of the rows (`settings/tests/hints.rs`).

### P8-85 — The list of games as a value, and the copies in the tests

- **Owner:** Small
- **Priority:** P3. May wait without harm.
- **Depends on:** P8-83, P8-84
- **Files:** `crates/core/src/game/catalog.rs` (new), `crates/tui/src/app/deps.rs`,
  `crates/tui/src/screens/{game_select/rows,stats/summary}.rs`, `xtask/src/curated_seeds/**` (the scan over all games), tests
- **Scope:**
  - **a)** `Catalog`, a small value with the families, handed by the composition root to the code that walks over all games (menu,
    statistics, curated scan). Code that has one game in its hand keeps asking the variant.
  - **b)** The copies in the tests, rows 73, 75, 77, 79, 80, 80b and 80c of the inventory.
- **Acceptance:** the inventory of O-185 is searched again with its own patterns, and the report names every list that is left and why.

### P8-86 — MCP: the server answers before the client gives up

- **Owner:** PR 1 Small, PR 2 Large, PR 3 Small (reviewer Opus)
- **Priority:** P1 after P8-81 and P8-77, before the other cards of this section. Owner request 2026-12-13 (decisions T-90 and T-91).
- **Depends on:** P8-77
- **Files:** `dev/mcp-server/**`, `.mcp.json`, `src/dev_bridge/**`, `src/cli.rs`, `src/cli/tests.rs`, `Cargo.toml`, `Cargo.lock`,
  `xtask/src/affected.rs`, `xtask/src/check.rs`, `xtask/src/check/bridge.rs`, `tests/architecture/**`, `tests/integration/main.rs`,
  `tests/integration/dev_bridge*.rs`, `tests/integration/dev_mcp.rs`, `tests/integration/dev_mcp/**`, `AGENTS.md`,
  `docs/tech/{architecture,dev-bridge,workflow}.md`
- **Problem:** `.mcp.json` starts the server with `cargo run`, so the client waits for the build of the whole game. Claude Code gives up
  after 30 seconds. Three things go wrong (2026-12-13):
  - after a morning of merges the build took 1 min 49 s;
  - the build in `target/mcp` then ended with link errors in `oxysol-core` at every start, most likely because the client had stopped
    the compiler in the middle of its work. Until this card is done, `cargo clean -p oxysol-core --target-dir target/mcp` and one build
    by hand repair it;
  - on Windows a running server keeps `oxysol.exe` open, so the game cannot be built again while a client is connected.
- **Measured (Windows, 2026-12-13):**

  | Build | Server inside the game | `oxysol-mcp` alone | Game with the bridge, without audio |
  |---|---|---|---|
  | nothing changed | 1.3 s | 0.5 to 1 s | 0.9 s |
  | `crates/core` marked as changed | 19 to 32 s | 0.5 to 1 s | 11 to 15 s |
  | empty target folder | 461 s | 72 s | 208 s |

- **Solution (T-91):** `oxysol-mcp` is a program of its own. It answers the client at once, builds the game behind it and drives it over
  `--dev-bridge`.
  - **Build.** The server starts `cargo build -q --no-default-features --features dev-bridge --target-dir target/mcp` when it starts and again
    at every `new_game`, so a new game always runs the code of today; cargo itself knows whether there is anything to do. It never
    stops a build that runs, also not when the client goes away.
  - **Waiting.** A tool call waits for the build for at most 20 seconds. Then it answers with an error that says the game is being built, for
    how long so far, and that the call can be repeated. A build that fails gives the last lines of the compiler.
  - **Game.** The server runs a copy of the built program from its private temp folder, so a build is never blocked. A game that
    runs is replaced only by `new_game`, and only after the new program has accepted the start: a wrong name, a failed build or a
    program that does not answer leaves the old game as it was.
  - **Schema.** The names of games, themes, languages and rule options come from the new bridge command `describe` and are kept in
    `target/mcp/offered.json` for the next start. They can be older than the code, so they are only suggestions: the arguments are
    plain text, the names stand in their descriptions, and the schema never refuses a name. The game alone decides, and answers a wrong
    name with the valid ones, as today. This replaces the list of allowed values of P8-75. After every successful build the
    server asks again and replaces the names, for the running connection as well as in the file; a client sees them when it next
    lists the tools, and is not notified.
  - **Which code.** The answer of `new_game` has `build` with the short commit and whether the working tree had changes.
- **Three pull requests**, each leaves a working server:
  - **1)** The bridge command `describe`: what a `start` offers, before any game and without a frame.
  - **2)** The program `oxysol-mcp`, and `.mcp.json` starts it. **[large]**
  - **3)** `--dev-mcp`, the feature `dev-mcp` and the dependency of `oxysol` on `oxysol-mcp` go; the tests move to
    `dev/mcp-server/tests/`; `AGENTS.md`, `architecture.md`, `dev-bridge.md` and `workflow.md` describe the new arrangement.
- **Acceptance:** after a change in `crates/core`, a client with a limit of 30 seconds connects and lists the tools; `new_game` then runs
  the new code; a build that fails reaches the client as a clear error and the next `new_game` tries again; nothing but the protocol
  is written to `stdout`; after `quit` or the end of input no game process is left. In a fresh checkout the first connection may
  still fail, because the server itself has to be built once; the README says how to do that beforehand.
- **Tests:** no test starts a real build. The builder is injected, so the waiting, the failure, the repeat and the replacement of the game are
  tested with a fake one.

### P8-87 — Scripts that build the developer version

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-13.
- **Depends on:** P8-86
- **Files:** `build/build-dev.ps1` (new), `build/build-dev.sh` (new), `build/README.md`, `.github/workflows/pr.yml`,
  `docs/tech/workflow.md`, `dev/mcp-server/README.md`
- **Problem:** in a fresh checkout the first connection to the MCP server can fail, because the server and the game behind it have to be
  built first, and nothing says what that build needs.
- **Scope:** one small script for Windows and one for Linux and macOS. Each does two things and has no options:
  1. checks that the needed programs are there: `cargo`, `git` and, on Linux and macOS, `cc`. It names everything that is missing in one go,
     points to `build/install.ps1 --list` or `build/install.sh --list` and ends with an error;
  2. builds `oxysol-mcp` and the game with the bridge, with the same arguments and into the same target folders as `.mcp.json` and the
     server use, so that the first connection finds both ready.
- **Not in scope (owner):** the scripts install nothing, ask nothing and leave `~/.cargo/bin` alone; a release has no developer files.
  Whoever wants the developer version builds it in a checkout. The game is built without audio, so ALSA is not checked.
- **Simple on purpose:** a developer reads the whole script in a minute. The long search for MSVC in `install.ps1` is
  not copied: when the linker is missing, `rustc` says so, the build fails, and the script points to the list.
- **Acceptance:** each script works from any folder; after it, `.mcp.json` starts a server whose first `new_game` compiles nothing; a
  missing program gives a clear message and a non-zero exit code.
- **Tests:** the lint job runs ShellCheck and PSScriptAnalyzer on them. The `install-scripts` job runs them on the three systems with a
  stand-in for `cargo` that only records its arguments, and once without `cargo`. The real build is checked by hand and quoted in the
  report.

## From phase 9 (2026-12-12)

Decision T-84. Nine small cards that wait for nothing in phase 9; they keep their IDs. P9-17 runs before the five translations.
The translations are best after O-160, P8-67, P8-72 and P8-73, which still change texts. Each new glossary names the commit of
`locales/en-US` that was translated, so that P9-29 finds every text that changed after it.

### P7-01 — E2E harness and core scenarios

- **Owner:** Small
- **Depends on:** P3-09, P4-02
- **Files:** `tests/e2e/**`
- **Scope:** in-process tests (decision T-12): a `Harness` combining `App`, a 120 × 40
  `TestBackend`, `SqliteStorage` in a temp dir, a recording `Audio` double and a fixed seed, with
  helpers to press keys, click cells and read the screen. Core scenarios:
  1. start → menu → quit;
  2. Klondike: new game → legal moves → undo → redo → hint;
  3. an illegal move shows a message and leaves the board unchanged;
  4. save → new instance → resume the same game; the same seed gives the same deal;
  5. a corrupt save → alert → menu;
  6. pause stops the clock;
  7. binary smoke test: `--version`, `--help`, `--seed`, an unknown argument (exit code 2).
  Finalize micro cards M-28 and M-29 with a worked example and mark them `READY`.
- **Acceptance:** all scenarios pass in `main.yml` on the three systems; tests depend neither on
  real time nor on the home directory.

### P9-05 — Card style: Portuguese suits (Unicode)

- **Owner:** Small
- **Depends on:** P8-04
- **Files:** `assets/cards/fronts/portuguese/style.toml` (new), `locales/*/cards.toml` (the style name key)
- **Shared files:** `locales/en-US/cards.toml`, `locales/pl-PL/cards.toml`
- **Scope:** the last new card style of the plan: the Portuguese suits Copas, Espadas, Ouros and Paus, with the court
  labels Sota, Cavalo and Rei (S, C, R; the owner's choice of 2026-12-15, as in Portuguese-suited packs, in place of Valete, Dama and Rei). The names and labels are checked against a cited source named in the PR. The same rules as
  P4-08.
- **Acceptance:** the same tests as P4-08; the cited source is in the PR description; both locales carry the style name.

### P9-07 — New themes

- **Owner:** Small
- **Depends on:** P3-36
- **Files:** `assets/themes/{nord,gruvbox}.toml` (new), `crates/tui/src/theme/**` (the list of the themes, if it
  needs an entry; tests), `locales/*/settings.toml` (the theme names), `docs/tech/decisions.md` (the credit, as T-32 gives it)
- **Scope:** owner request, phase 9: two more themes, **Nord** and **Gruvbox** (dark), after the themes-as-data change of P3-36, each based on a public colour
  scheme whose licence allows the use (Nord: github.com/nordtheme/nord, MIT; Gruvbox:
  github.com/morhetz/gruvbox, MIT/X11 as its README states; checked 2026-12-12), credited in `decisions.md` as T-32 credits Monokai and Dracula. Each theme maps every
  token, including the card faces, the aura, the 16-color fallback and the four-colour deck.
- **Acceptance:** both themes selectable and remembered; the contrast tests pass for them; renders of the board in both
  themes; the names in every offered locale.
- **State 2026-12-15:** done. The themes came with #615, their pictures and site pages with #617.
- **State 2026-12-14:** the themes are in the game (#615). Left is a second pull request: the pictures of both themes
  (`xtask/src/screenshots/{stills,labels}.rs`, `docs/site/src/img/**`), the pages of the site that count or show the themes, in
  nine languages, and the list of the pictures in `docs/tech/workflow.md`.

### P9-17 — Seven new languages: the list, plural rules and flags

- **Owner:** Small
- **Depends on:** none
- **Files:** `crates/tui/src/i18n/**`, `crates/tui/src/widgets/language_picker/**`, `locales/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO,zh-CN,ja-JP}/**` (new),
  `crates/tui/src/glyphs/wgl4.rs` (tests), `docs/tech/architecture/**`
- **Scope:**
  - The seven locales as incomplete copies of `en-US`, as T-36 describes, with the CLDR plural rules for whole numbers: Czech
    one/few/other, Romanian one/few/other with its own ranges, Swedish and Turkish one/other, Indonesian, Chinese and
    Japanese only other.
  - Flags and two-letter codes. The language list holds sixteen entries at 100 × 30 and scrolls where it must.
  - The language of the system: `zh` with a traditional script or region (`zh-TW`, `zh-HK`, `zh-Hant`) does not choose
    Simplified Chinese.
  - The search in the game list works with the Turkish dotted and dotless i.
  - Say in the report which letters of the seven languages the fonts of the classic Windows console lack (Romanian ș and ț,
    Chinese, Japanese), what the player sees there, and how the game can warn before such a language is chosen.
- **Acceptance:** tests for each plural rule at its borders and for the choice by system language; none of the seven is
  offered yet.

### P9-18 — Translation: Czech (`cs-CZ`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17
- **Files:** `locales/cs-CZ/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts the game has now in natural language, not word by word. The language stays off (`complete = false`): the texts that
  change later, and `complete = true`, belong to P9-29.
- **Acceptance:** `cargo xtask locale-diff cs-CZ` reports no difference; the fit tests pass in a run with the language switched on; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-19 — Translation: Swedish (`sv-SE`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17
- **Files:** `locales/sv-SE/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts the game has now in natural language, not word by word. The language stays off (`complete = false`): the texts that
  change later, and `complete = true`, belong to P9-29. Plain words that readers of Danish and Norwegian know too, where Swedish offers the choice.
- **Acceptance:** `cargo xtask locale-diff sv-SE` reports no difference; the fit tests pass in a run with the language switched on; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-20 — Translation: Turkish (`tr-TR`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17
- **Files:** `locales/tr-TR/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts the game has now in natural language, not word by word. The language stays off (`complete = false`): the texts that
  change later, and `complete = true`, belong to P9-29.
- **Acceptance:** `cargo xtask locale-diff tr-TR` reports no difference; the fit tests pass in a run with the language switched on; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-21 — Translation: Indonesian (`id-ID`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17
- **Files:** `locales/id-ID/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts the game has now in natural language, not word by word. The language stays off (`complete = false`): the texts that
  change later, and `complete = true`, belong to P9-29.
- **Acceptance:** `cargo xtask locale-diff id-ID` reports no difference; the fit tests pass in a run with the language switched on; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-22 — Translation: Romanian (`ro-RO`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17
- **Files:** `locales/ro-RO/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts the game has now in natural language, not word by word. The language stays off (`complete = false`): the texts that
  change later, and `complete = true`, belong to P9-29. Use ș and ț with a comma below, not with a cedilla.
- **Acceptance:** `cargo xtask locale-diff ro-RO` reports no difference; the fit tests pass in a run with the language switched on; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.
