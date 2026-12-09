# Phase 8 (0.8) — Faster checks, better hints, Russian cards and Canfield

Goal: the checks, the developer tools and the tests become faster and better; the settings, the hints and the end of a game are improved; a JSON snapshot describes a game; the Russian card style and the Canfield game are added; the code is reviewed and cleaned, and the technical documentation describes it. The player site, the release files and the installers moved to phase 9 on 2026-12-04 (T-68). Version 0.8.x.

Exit criteria:

- P7-03 is DONE;
- P8-04 and P8-05 are DONE;
- the layout linter P8-06, its strict gate P8-07, the snapshot crates P8-69 and the MCP wrapper P8-08 are DONE (decisions T-44
  and T-76);
- the second set of music, P8-09 to P8-12, is DONE (decision T-55);
- the rest of the Settings review, O-148, is DONE (decision T-56);
- the code review, P8-13 to P8-17, is DONE (decision T-57);
- the changes to the integration, e2e, architecture and engine tests, P8-22 and P8-26 to P8-28, are DONE (decisions T-58 and T-64);
- the faster checks P8-47, P8-49 and P8-50 are DONE (decision T-66);
- the solver and hint cards from phase 7, P6-15, P6-17, P7-13, O-137, P6-11 and P6-10, and O-119, are DONE (decisions
  T-60 and T-69);
- the solver engine cards P8-58 to P8-61 are DONE, and `crates/core/tests/solver_memory.rs` shows at most 32 MiB for both
  solver lanes together at the real node budgets (decision T-70);
- the hints and the end of a game, P8-29 to P8-33, are DONE (decision T-64);
- the JSON snapshot, P8-34 to P8-42, and the reviews of errors and logging, P8-43 and P8-44, are DONE (decision T-65);
- the rest of the interface inventory, O-154 and O-155, is DONE;
- the owner's remarks on the settings and on new games, P8-53, P8-54 and P8-56, are DONE.

On 2026-12-05 (decision T-69) P8-45, P8-46, P8-48, P8-51, P8-52, P8-55, P8-57, O-152 and O-153 moved to phase 7, and
P6-10, P6-11, P6-15, P6-17, P7-13, O-119, O-137 and P8-06 came here from phase 7.

On 2026-12-06 (decision T-70, `docs/tech/solver-review-2026-12.md`) lane C became small pull requests towards one shared
solver engine: the new cards P8-58 to P8-61, P6-15 narrowed to Pyramid with the Yukon family split off as P8-61, and the
core half of P8-31 split off as P8-59. Solvers of new games are not on the release path: the Scorpion family is an
optional tail of lane C, Canfield and La Belle Lucie are post-0.9 backlog.

Order of work: the section "Order of work and pairs" below (decision T-68).

This phase has no micro cards: M-30 to M-33 moved to phase 9 with the player site (T-68).

## Order of work and pairs

Owner, 2026-12-04, decision T-68: the phase takes as little time as possible. The cards that make every later card cheaper come
first (checks, developer tools, tests), and small cards that touch the same files share one pull request, because the branch,
the review and the CI cost the same for a small change as for a large one. The 52 cards became 39 pull requests. On
2026-12-05 (T-69) nine small cards went to phase 7 and eight cards came from phase 7, so the phase had 51 cards; on
2026-12-06 (T-70) four solver engine cards were added, so it has 55; on 2026-12-07 (T-71) O-160 was added, so it had 56; on 2026-12-07 (T-73) P8-62 was added, so it had 57; on 2026-12-09 (T-74) P8-63 was added, so it had 58; on 2026-12-09 (T-75) the QA cards P8-64 to P8-68 and O-161 were added, so it had 64; on 2026-12-09 (T-76) P8-69 was added, so it has 65.

**Three places.** Two lanes, A and B, change code. The third place is for cards that only write a document and run no `cargo`:
P8-34 during step 1, P8-13 during step 4. The orchestrator finalizes the draft of P8-05 by the end of step 2. A lane that
waits takes the next card of the list "Fillers".

**Lane C**, from 2026-12-05 (T-69), on the faster computer when it is there: the solver and hint cards, since 2026-12-06
in the order of T-70, during steps 1 to 3. Lane A starts P8-29 only after them.

| Lane C, in this order | What it does | Verdicts or node counts |
|---|---|---|
| P8-58 | visited table, preallocated heap, `StepBuf`, memory and perf tests | unchanged |
| P8-59 | cooperative stop in `oxysol-core` (the core half of P8-31) | unchanged while not stopped |
| P8-60 | the engine contract: dead tests everywhere, private `Exhausted`, step codes, shared rules, `board/`, contract tests | changed, listed in the card |
| P6-15 | Pyramid onto the engine | Unknown lower, no flips |
| P8-61 | the Yukon family onto the engine (split off P6-15) | Unknown lower, no flips |
| P6-17 | Spider 2 and 4 suits: the stratified beam | Winnable higher, never Unwinnable |
| P7-13 | the solver for the game options | new tables per option |
| O-137 | the rest onto the engine, legacy paths removed, the curated table again | curated table only |
| P6-11 → P6-10 | hints off the redraw path; what a hint may know | — |
| optional tail | a Scorpion family solver, only when the lane has time; otherwise post-0.9 backlog | — |

Every card of lane C changes `crates/core/src/solver/**`, so they run one after another, never two at once. Each measures
alone, with nothing else running `cargo`.

| Step | Lane A, in this order | Lane B, in this order | Why here |
|---|---|---|---|
| 1. Developer tools, lighter tests | P8-06 → P8-49 → P8-07 | P8-47 → P8-50 → P8-69 → P8-08 (after P8-06) | the layout linter with its strict gate, the MCP wrapper and lighter interface tests help every interface card |
| 2. Tests | P8-22 → P8-27 | after P8-22: P8-26 → P8-28 | later cards write their tests with the shared helpers |
| 3. Interface | **O-148 + P8-54** → P8-53 → **P8-56 + P8-33** | O-154 → O-155 → O-119 | small, visible, and before the super hint and the snapshot change the same screens |
| 4. Engine and snapshot | P8-05 → P8-29 → P8-30 → P8-31 → P8-32 | **P8-35 + P8-36** → **P8-37 + P8-41** → **P8-38 + P8-39** → **P8-40 + P8-42** | Canfield first, so that the hints and the meta files know it |
| 5. Clean code | P8-43 → P8-44 → P8-14 → P8-15 → P8-16 → P8-17 | P8-04 → **P8-09 + P8-10** → **P8-11 + P8-12** | the clean code changes all sources, so beside it run only cards that change none: a card style and music |
| 6. End | P7-03, then the gate | | the documentation describes the final code |

**Fillers**, for a lane that waits in step 1 to 4: the cards of lane B in step 5.

**P8-63** (code size, T-74): group 1 runs first in lane B, before P8-47, because the interface cards of step 3, P8-62 and
O-160 change those files; groups 2 and 3 are fillers.

Rules for a pair:

- One branch and one pull request, named after the first card; the title has both IDs. Each card is its own commit, and the report has
  a part for each.
- `cargo xtask preflight` runs once for each card. Its warnings about files of the other card are expected.
- A card that gets stuck leaves the pair, and the other one is merged alone.

Never at the same time, although the lanes would allow it:

- P8-32 and P8-40 + P8-42: both change the keys, the settings and the board.
- P8-30 and P8-42: both change `crates/core/src/session.rs`.
- O-119, P6-10 and P8-31 (and P8-33): all change `crates/tui/src/widgets/overlay/quick_options.rs`; O-119 goes first,
  then P6-10, then P8-31 (T-70).
- P7-13, P6-10 and P8-31: all change `crates/tui/src/solver.rs` (the `solver_covers` gate, the shared path to the solver,
  the `Answer`); in this order.
- P8-31 and P8-32, P8-40 + P8-42, O-154 and O-155: they change `crates/tui/src/screens/board/**` (the header and the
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
  - `docs/tech/architecture.md`;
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
- **Depends on:** P6-12, P6-14 (same approach), P7-56 (the packed words), P8-60 (the engine contract)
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
  `crates/core/src/solver/search/beam.rs` (sorting by index), `solver/tests/api.rs`, `docs/tech/decisions.md` (T-29),
  tests
- **Fix:**
  - The beam keeps its width per stratum of deals left, `stock_len / 10` (0 to 5), so positions that dealt early do not
    crowd out ones that still hold the stock. Spider 2/4 still never answers `Unwinnable` from an exhausted search.
  - The beam sorts an index array of (score, stratum, slot), not whole candidates; candidates hold the flat stored code.
- **Memory:** the first PR of this card became P7-58 in phase 7 (decision T-69). The budget stays 150,000 with no phase
  cut (T-70).
- **Acceptance:** seeds 0-49 at 150k: Spider 4 suits Winnable up from 80 % (target about 90 %), Spider 2 stays 100 %,
  average time not higher than today; pinned node counts updated knowingly.

### P7-13 — Solver for the game options of P6-06

- **Owner:** Medium
- **Priority:** P2. Follow-up of P6-06 (owner rule 2026-11-25: new solver features go to the next phase).
- **Depends on:** P6-06, P6-14, P6-16, P6-17, P7-10, P7-12, P7-55, P7-56, P8-60
- **Refactor:** runs before O-137, on the engine contract of P8-60.
- **Files:** `crates/core/src/solver/{klondike,freecell,spider,golf,tripeaks}/**`, `crates/core/src/solver/mod.rs` (the entry with
  options), `crates/core/src/rules.rs` (only `rank_plays_onto`, if P8-60 left it out), `crates/tui/src/solver.rs` (the
  `solver_covers` gate), `crates/tui/src/app/deals.rs`, `crates/tui/src/screens/game_select/**` (the "winnable search is
  off" note goes away for options the solver covers), `crates/core/tests/solver_perf.rs`,
  `docs/tech/architecture.md` (the `solve_from` contract), `docs/tech/decisions.md` (T-29), tests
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
  - `golf_king_stops`: the rank-group bound of P6-16 uses the directed `rank_plays_onto`, not the symmetric adjacency;
  - `tripeaks_no_wrap`: `Model::is_dead` of TriPeaks (about 11 % of the positions, measured in P6-16) builds its rank
    groups without the King–Ace wrap.
- **Contract:** `docs/tech/architecture.md` says today that `solve_from` covers only the default `GameOptions`; this PR
  changes that text in the same PR.
- **Acceptance:** model tests against the engine move by move for every option; a test per safety rule with a position
  that the rule keeps from being called lost; the solver table for seeds 0-49 per option recorded in T-29; the game
  choice offers the winnable search for every option the solver covers.

### O-137 — Solver: the rest onto the shared engine, legacy paths removed, the curated table again

- **Owner:** Medium
- **Priority:** P3. Code quality and solver refactor, the last solver card of lane C (since T-69 after `P7-10..P7-11`, so
  it covers their variants too; since T-70 the end of the strangler migration). It takes in the former O-138 (decision
  T-60). It does not wait for any new game's solver.
- **Depends on:** O-134, P6-14, P6-15, P6-16, P6-17, P7-13, P7-55, P7-56, P7-10, P7-11, P8-60, P8-61
- **Files:** `crates/core/src/solver/**`, `crates/core/src/curated/table.rs`, `crates/core/tests/curated_seeds.rs`,
  `xtask/src/**` (the command that writes the curated table), `docs/tech/architecture.md` (the solver contract),
  `docs/tech/decisions.md` (T-29, T-49), tests
- **Scope:** two PRs.
  - **The rest onto the engine:** the families that P6-15, P8-61 and P6-17 did not move (Klondike, the FreeCell family,
    Golf, TriPeaks, Spider 1 suit) use the shared plan, store, `StepBuf`, `board/` parts and contract tests of P8-60.
    The legacy bypasses go: the private Klondike driver `run_depth_first_then_stored` becomes a plan, the family copies
    of foundations, columns, talon and `settle_once` go, and the family `exhaustive.rs` files keep only their fixtures on
    the shared oracle driver. Each family keeps its own `is_safe`.
  - **Curated table:** generated again with the final solvers by a `cargo xtask` command, never by hand, because draw 3
    seed 22 ("easy") needs 33 times the default budget, and because the depth-first pass of P7-55 changes both measures
    of the score in T-49: the positions (E) and the length of the solution (L). Check on some deals of each level that
    the order still makes sense to a player; if it does not, propose another measure in the report instead of changing
    T-49. Then `PROOF_BUDGET_FACTOR` in `curated_seeds.rs` goes away.
- **Acceptance:**
  - The first PR changes no behaviour: identical verdicts and exact node counts across all variants and options on the
    recorded seeds; `size_of` of every stored code not larger than before (asserted in tests); `solver_perf.rs` average
    time not slower than +5 %; `solver_memory.rs` still passes.
  - Every `solver/*` file sum-CCN ≤ 30, max function CCN ≤ 8, `from_piles` and `settle_once` CCN ≤ 6, cross-module
    duplication < 15 %.
  - Every curated deal is proven at the default budget.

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
  the board hint call, `locales/*/{settings,board}.toml`, `docs/tech/architecture.md`, `docs/tech/decisions.md`, tests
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
  `crates/core/src/solver/spider/multi.rs`, `crates/core/src/lib.rs` (the exports), `docs/tech/architecture.md` (the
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
  of the shared rules), `crates/core/src/solver/tests/**` (new `contract.rs`, `oracle.rs`), `docs/tech/architecture.md`
  (the solver contract), `docs/tech/decisions.md` (T-29), tests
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
  - `fits()` uses `fits_by_rule` of `rules.rs`: one integer comparison, no `Card` values.
  - The `Down` step goes only for the same-suit-down variants, Russian Solitaire and Australian Patience: a card moved
    back could only take the lower card of its suit, which is already home. Yukon, Alaska and Moosehide keep `Down`,
    where a group can build onto it, but not for a card that is safe at home.
  - `settle_foundations` gets the Yukon `is_safe`, which follows `fits`, never Klondike's.
- **Memory (T-70):** the budgets stay (100,000; Australian Patience 300,000, a heavy search of about 15.7 MiB).
- **Acceptance:** seeds 0-199: no verdict flips; Unknown on seeds 0-49 lower for Yukon (32 %) and Australian Patience
  (34 %); the peak within the formula of the review; time and peak memory before and after are in the PR; the Yukon
  rows of T-29 and the T-41 table replaced.

## Documentation, card style and game

### P7-03 — Technical documentation and README

- **Owner:** Small
- **Depends on:** P3-09
- **Files:** `docs/tech/**` (except `master_prompt.md` and `spikes/`), `README.md`
- **Scope:** reconcile `architecture.md` with the code (signatures, layout). Add `conventions.md`
  (code rules, error handling, localization, themes, accessibility rules, lint exceptions) and
  `testing.md` (test categories, what runs on a PR and what on `main`, how to run each locally).
  Keep `decisions.md` current. `README`: description, installation, running, key summary, links to
  the wiki and releases.
- **Acceptance:** every signature and path in the documents exists in the code; nothing is stated
  twice across files; `README` promises nothing outside MVP.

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

### P8-05 — Game: Canfield

- **Owner:** Medium
- **Status:** DRAFT (the rules text is confirmed by Opus before dispatch, from a public-domain rules source the owner names)
- **Depends on:** P7-05, P8-28 (a new variant then needs its golden deal and its playout)
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/canfield/**`, `crates/core/src/solver/canfield*` (only if
  the solver is in this card), the variant list of `oxysol-core` where the games are matched,
  `crates/tui/src/screens/main_menu/**` (the entry only), `locales/*/rules.toml`, `locales/*/menu.toml`,
  `docs/wiki/rules/canfield.md` (new), `docs/tech/architecture.md` (the games list)
- **Shared files:** `locales/en-US/menu.toml`, `locales/pl-PL/menu.toml`
- **Scope:** Canfield as a module of `oxysol-core` on the game contract, with its reserve pile, its stock and the
  foundation rule as in the confirmed rules text. No solver in this card: the Canfield solver is post-0.9 backlog
  (decision T-70), so the winnable option stays off for Canfield. Entry, rules tab and rules page as in P4-10.
- **Acceptance:** engine tests for the reserve, the stock and the foundations; the same seed gives the same deal; the
  variant is stored and read back; both locales.

## Developer testing infrastructure: the strict gate and a thin MCP wrapper

The linter itself, P8-06, moved to phase 7 on 2026-12-04 (decision T-67).

Owner request 2026-11-21, built on the dev bridge (phase 6, P6-07 to P6-09) and the screenshots (phase 7, P7-06 to
P7-09); decision T-44. Every dev frame is checked by structural lint rules that target the regression classes this
project has actually shipped. O-69 (the window height jumped between tabs), O-70 (a tooltip stayed under a window),
O-73 (two panes both looked focused) and O-84 (footer text ran onto the `Now:` row) each become a rule. A small,
separate MCP server lets AI agents drive play sessions through `--dev-bridge`.

The linter belongs to the dev-gated interface layer, `oxysol-tui` behind the `dev` feature, not to `oxysol-core`.
The engine knows nothing about the screen (AGENTS.md, architecture boundaries). The MCP server is its own package, and
the game binary never depends on it.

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

### P8-69 — Snapshot crates: the SVG and PNG pictures as injected monokit tools

- **Owner:** Medium (implementer Hydrogen; reviewer Opus)
- **Priority:** P2. Owner request 2026-12-09 (decisions T-76, T-77). Runs before P8-08, which returns its PNG images.
- **Depends on:** P8-06 (the trace calls in the board view must stay where they are)
- **Files:** `monokit/snapshot/svg/**` and `monokit/snapshot/png/**` (new workspace packages `monokit-snapshot-svg` and
  `monokit-snapshot-png`, `publish = false`, each with a short `README.md`); the root `Cargo.toml` (the workspace
  members); `crates/tui/src/headless/svg/**` (moved out); `crates/tui/src/headless/mod.rs`; `crates/tui/src/lib.rs` and
  `crates/tui/Cargo.toml` (only what the move needs); `src/dev_bridge/images.rs` and its tests; `Cargo.toml` of `oxysol`
  and `xtask` (the optional dependencies behind `dev-bridge` and `art`); `xtask/src/screenshots/**`,
  `xtask/src/icon/render.rs`; `tests/architecture/main.rs`; `AGENTS.md` (the boundary and the dependency direction);
  `docs/tech/architecture.md`; `docs/tech/dev-bridge.md`; tests
- **Problem:** the pictures of the developer tools live in three places: `oxysol-tui` renders a `Buffer` to SVG under
  feature `dev` (`headless/svg`, reading `Theme` only for the default text and background colours), the dev bridge
  rasterizes the SVG to PNG with the embedded font (`src/dev_bridge/images.rs`), and `xtask` has a second rasterizer for
  the icon (`xtask/src/icon/render.rs`). Product code carries tooling, and the PNG path exists twice.
- **Fix (T-76, T-77):**
  - `monokit-snapshot-svg` (`monokit/snapshot/svg`): a Ratatui `Buffer` → SVG, the current renderer with unchanged
    output. Its `Options` take resolved RGB colours and a font family name, never a game type. Dependencies: `ratatui`
    (the buffer and style types only) and `thiserror`.
  - `monokit-snapshot-png` (`monokit/snapshot/png`): SVG → PNG, deterministic on every system. The caller injects the
    font as bytes plus its family name; the package embeds no font and no other asset. Dependencies: `resvg` and
    `thiserror`. It does not depend on `monokit-snapshot-svg`, so it also rasterizes the icon.
  - Both packages are generic monokit tools (T-77): no oXySol name, asset, path or type, no project package, no files,
    terminal, clock or localization. Errors are their own `thiserror` types.
  - `oxysol-tui` keeps no picture code. It offers the default text and background colour of a theme as plain RGB
    through its own API (no snapshot type), so the composition roots can fill `Options`.
  - The composition roots inject: `oxysol` under feature `dev-bridge` (bridge `capture` and `snapshot`, script frames)
    and `xtask` under feature `art` (screenshots, animations, icon) depend on the two packages and pass the oXySol Mono
    font bytes from `assets/fonts`; the icon uses the same rasterizer, so the second copy goes.
  - `AGENTS.md` and `architecture.md` name the packages, their boundary and the directions `oxysol` →
    `monokit-snapshot-*`, `xtask` → `monokit-snapshot-*`; no product package depends on them.
  - `tests/architecture/main.rs`: a `monokit-*` package depends on no `oxysol-*` package, and no product package depends
    on a `monokit-*` package.
- **Acceptance:** the SVG files of the scenario pack and of `cargo xtask-art screenshots` are byte-identical before and
  after (the PR shows the comparison); PNGs keep their dimensions; `cargo tree -p oxysol` (default features) and
  `cargo tree -p oxysol-tui --features dev` contain no `monokit-snapshot-*` and no `resvg`; the architecture tests pass
  and fail on a deliberately added forbidden dependency; `cargo xtask check --quick` and the no-default-features clippy
  pass.

### P8-08 — Thin MCP wrapper over `--dev-bridge`

- **Owner:** Medium
- **Depends on:** P8-06, P7-07, P8-69
- **Files:**
  - `monokit/mcp/**` (new workspace package `monokit-mcp`, `publish = false`);
  - the root `Cargo.toml` (the workspace member and the new workspace dependencies `rmcp`, `tokio`, `base64`);
  - `deny.toml` (only if a new licence must be allowed; say which);
  - `monokit/mcp/README.md`;
  - `docs/tech/architecture.md` (package list and dependency direction);
  - `docs/tech/workflow.md`;
  - tests.
- **Scope:**
  - A minimal MCP server over stdio, built on the official Rust MCP SDK (`rmcp`, with `tokio`). It spawns and manages
    bridge child processes, one per session. It is a generic monokit tool (T-77): the command and arguments that start
    the bridge are configuration (for oXySol `oxysol --dev-bridge`, built with the dev feature), and nothing in the
    package names oXySol. The game packages never depend on it (T-76): it depends on no project package either and
    talks to the bridge only through the bridge's JSON protocol; its PNG images are the ones the bridge writes with
    `monokit-snapshot-png` (P8-69).
  - Tools:
    - `start_session(cols, rows, game, seed, theme, lang, ascii)` returns a `session_id`, the initial state and the
      text frame.
    - `step(session_id, actions[])` runs one action or a short batch of `key`, `mouse`, `resize` and `tick` actions.
      It returns the latest state, the `warnings` and, optionally, the text frame.
    - `capture_screenshot(session_id, format = "png")` takes a bridge snapshot to a temporary file. It returns the
      path, the image as MCP image content (base64) and the current state with its warnings.
    - `get_logs(session_id, tail = 50, warnings_only = false)` returns recent entries of the session's `--dev-log`.
    - `close_session(session_id)` sends `quit`, waits for the child with a timeout and kills it after the timeout. It
      also removes the session's temporary files.
  - Every child is killed when the server exits, including on end of input and on error, so no bridge process is
    left behind.
  - Dependencies follow the industry standard (owner 2026-11-21): `rmcp` for the protocol, `tokio` for the process
    and stdio handling, `base64` for image content, `serde` and `serde_json` from the workspace. None of them is
    rewritten by hand. They are added to `[workspace.dependencies]` with exact versions and must pass `cargo deny`.
  - The README shows how to register the server in local agent and IDE configurations: VS Code, Antigravity, Claude
    Code and Gemini CLI, with oXySol as the example application.
- **Acceptance:**
  - An integration test starts the server and runs a multi-step session through it: start, keys, a mouse click, a
    resize and a tick. It then captures a PNG and checks the image content's header. It reads the warnings and the
    logs, closes the session, and finds no `oxysol` child still running.
  - `cargo build -p oxysol` and the release build do not build `monokit-mcp` or pull in its dependencies (shown in the
    PR with `cargo tree -p oxysol`).

## Music: the second set

One PR per piece. The rules, the structure and the acceptance are in `phase-7.md`, section "Every piece"; the format is in
`docs/tech/mst.md` (P7-38).

### P8-09 — Jazz piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/jazz_2.mst`, `assets/audio/music/jazz_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "A sunny café on a Sunday morning: coffee, small talk, and a quick game between two jokes."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P8-10 — Pop piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/pop_2.mst`, `assets/audio/music/pop_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "A drive to the sea with friends: the windows are down and everybody sings."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P8-11 — Electro piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/electro_2.mst`, `assets/audio/music/electro_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own.
- **Description:** "A city seen from a car at night: neon on wet asphalt, always moving, never in a hurry."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P8-12 — Calm piece 2

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P7-51
- **Files:** `assets/audio/music/calm_2.mst`, `assets/audio/music/calm_2.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own.
- **Description:** "A lake at dawn: the mist rises slowly and nobody has to be anywhere."
- **Acceptance:** as "Every piece" in `phase-7.md`.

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
every crate. They run one at a time, in this order: P8-13, P8-14, P8-15, P8-16, P8-17.

Rules for P8-14 to P8-17:

- **No behavior change.** No expected value in a test changes, no public contract changes, no new dependency.
- **Comments:** remove each one that repeats the code, including `///` and `//!`. Keep what describes a public API, the meaning of a constant, the reason behind a non-trivial solution, a `// SAFETY:` or a TODO. Correct a kept comment that is no longer true.
- **Magic numbers and strings:** a literal that carries a meaning becomes a constant named after the meaning, not after the value (`MIN_TERMINAL_COLUMNS`, never `ONE_HUNDRED`). A value used in more than one place has one constant. A literal that explains itself stays: 0, 1, an index, the halves of a centered box, a `tracing` message, test data.
- **Names and functions:** a function that does several things is split only where the parts get clear names. No new layers, traits or helpers with one caller that only move lines.
- A card that would pass about 600 changed lines becomes several PRs, one per directory, each compiling on its own.

### P8-13 — Architecture review: dependencies, layers and responsibilities

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-43
- **Files:** `docs/tech/code-review.md` (new)
- **Scope:**
  - Compare the code with the boundaries in `AGENTS.md` and `architecture.md`: game rules outside `oxysol-core`, state changed outside `Session`, storage or audio details in the interface, types that know too much, modules that depend on each other in a circle, the same knowledge kept in two places.
  - Rank the findings by the harm they do, each with file, line, the smallest fix and what it costs. Say also what is good and stays.
  - Propose cards for the findings worth fixing. The orchestrator adds them; the owner decides about every change of a contract.
- **Acceptance:** every finding names a real place in the code and a real consequence; nothing is proposed only because a book says so.

### P8-14 — Clean code: `oxysol-core`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-05, P8-13, O-137, P8-44
- **Files:** `crates/core/src/**`
- **Scope:** the rules above, for the engine, the games and the solver.
- **Acceptance:** all tests pass unchanged, with the same solver node counts; `solver_perf.rs` is at most 5% slower; the PR lists the comments that were wrong.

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
- **Scope:** the rules above, for everything outside `screens/`: the application, widgets, themes, card styles, input, mouse and localization. Localization keys used in more than one place get one constant.
- **Acceptance:** as P8-15.

### P8-17 — Clean code: the application, the sound crates and `xtask`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-16, O-152
- **Files:** `src/**`, `crates/music/src/**`, `crates/mst/src/**`, `crates/audio/src/**`, `xtask/src/**`
- **Scope:** the rules above. In the synthesizer a number says what it sets and in which unit; in the storage each table, column and key name exists once, and migrations that were released are not edited.
- **Acceptance:** all tests pass unchanged; two renders of the same piece, before and after on the same machine, are identical; a database of 0.7 opens.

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
a hint may know) of phase 7. Order: P8-29 → P8-30 → P8-31 → P8-32; P8-33 goes with P8-56.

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
  status line, the guide), `locales/*/board.toml`, `docs/tech/architecture.md`, tests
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
  `locales/*/{board,stats,common}.toml`, `docs/tech/architecture.md` (the solver contract), tests
- **Problem:** while the solver works the screen stands still, and cancelling only drops the answer: the running search goes
  on to the end of its budget and the next question waits behind it.
- **Scope:**
  - **Stop:** `src/solver.rs` keeps the id of the current question in an `AtomicU64`; the stop signal of P8-59 reads it,
    so cancelling or a new question ends the running search. The answer is
    `Answer { id, proof, moves, nodes, stopped }`; a stopped search stores no proof.
  - **Memory (T-70):** at most one heavy search (Spider 2 and 4 suits, Pyramid Relaxed, Australian Patience) runs at a
    time. When `Lane::Position` needs one while `Lane::Deals` runs one, the deals search is stopped and asked again
    after the position answer. Both lanes together stay within 32 MiB of solver heap with no budget cut.
  - **Animation:** one `SolverWorkWidget`, the same at all five places where the solver works: the search for a winnable
    deal, the check of a chosen deal in the header, the check in the statistics, the check of O-115 and the best move of
    P8-32. It moves with the tick of the interface (200 ms), in Unicode and ASCII, always with a word beside it. With
    reduced motion it is a still sign with the text.
  - **When it takes long:** after about one second the line also says how to stop it (`Esc` in a dialog; a key or button where
    there is none) and how long it has worked; `App` measures the time. Stopping works at any time and by mouse too.
  - No progress channel and no change of the budgets of `Lane::Deals` (no `Probe` mode); either would need its own
    decision.
- **Acceptance:** a stopped search ends within 100 ms in a release build, reported by an `#[ignore]` release benchmark, and
  the next question starts at once; a test that a heavy deals search is stopped for a heavy position question and asked
  again; the solver table of seeds 0-49 is unchanged and at most 2 % slower; tests with a held solver for every place:
  the animation moves, stands still with reduced motion, the stop is offered and works by keyboard and mouse.

### P8-32 — Super hint: the best move, found by the solver

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** P8-30, P8-31
- **Files:** `crates/tui/src/app/**` (the question to the solver), `crates/tui/src/solver.rs`, `src/solver.rs`,
  `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/{action,input}.rs`, `crates/tui/src/input/**`, `crates/tui/src/screens/board/**`,
  `crates/tui/src/widgets/{guide,overlay}/**`, `locales/*/{board,help,settings}.toml`, `docs/tech/architecture.md`, tests
- **Scope:**
  - A new action **Best move** on the key `b` (free today), in the guide, in the help and as a button of the quick options. It
    solves the current position with the search of O-115, in the background, with the animation and the stop of P8-31.
  - **Answers:** the first move of a proven winning line, marked like a hint; **No win is possible from here**, only after a
    complete search; or **Not found**, when the budget ran out, and then the normal hint is offered.
  - The winning line is kept: while the player follows it, the next best move comes at once without a new search. Another move,
    an undo or a new game drops it.
  - It knows every card, also the face-down ones, so the text says that it looks at the hidden cards. It counts as a hint
    everywhere a hint counts (O-121, "Win without help").
  - A game or rule option without a solver says that the best move is not available, and the normal hint still works.
  - A switch **Best move** in Settings (Gameplay) and in the quick options, on by default. Off: the key is refused with a line
    that names the setting, the action leaves the guide, the help hints and the quick options, and no search starts.
  - The full knowledge of P6-10 and this action share one path to the solver. There is no second one.
  - The winning line is `Answer.moves` of P8-31, and a position already checked by O-115 reuses that cached answer
    instead of a new search (T-70).
- **Acceptance:** following only best moves wins every deal of seeds 0-49 that the solver proves winnable, in every variant with
  a solver; tests for each answer, for following and leaving the line, for a move while it thinks, for the stop, for the
  switch off, and for a variant without a solver; an old settings file reads as on; every offered locale fits at 100 × 30.

### P8-33 — Settings: the "No moves left" dialog can be switched off

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** none
- **Files:** `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/screens/board/{moves,guidance_parts}.rs`,
  `locales/*/{settings,board}.toml`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`, tests
- **Scope:**
  - A switch **No moves dialog** in Settings (Gameplay) and in the quick options, on by default, saved for all games (T-56).
  - Off: nothing opens by itself. The status line and the guide say that the game can no longer be won and name undo, restart
    and new game, and the dialog opens when the player asks for a hint. The sound stays.
  - The switch changes only what opens by itself; the answer of P8-30 to a hint always comes.
- **Acceptance:** tests for both values in a game without legal moves, with and without undo; an old settings file reads as on;
  nothing is said by color alone; every offered locale fits at 100 × 30.

## JSON snapshot: the state of a game as text

Owner request 2026-12-04, decision T-65. Beside the picture of the screen there is a snapshot of the game as JSON: the layout
at this moment, and if wanted the moves so far and the layout at the start. A person can read it, but it is written for an AI,
which can then explain a position, look for a move or reproduce a fault. Everything in it is in English only.

A fixed language of codes stands behind it: every card, suit, pile and move has one code and one description. The same codes
write a whole layout in one line, which also works as a quick save. Two kinds of files explain a snapshot to somebody who has
never seen the game: a meta file per game, and a JSON Schema with instructions, both printed by the program.

Only the first card is large. It decides everything, so that the others are small and run one after another:
P8-34 → P8-35 → P8-36 → P8-37 → P8-38 → P8-39 → P8-40 → P8-41 → P8-42.

### P8-34 — Snapshot: the language, the levels and the files (analysis)

- **Owner:** Medium, at high effort (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** none
- **Files:** `docs/tech/snapshot.md` (new)
- **Scope:** the complete specification, with one finished example for each game of the menu, taken from a real seed:
  - **Codes** for suits, ranks, cards (`AS`, `TH`), a face-down card, an empty place, every pile and every move, each with its
    description. One character set for all: ASCII, safe in a shell, a URL and a chat. Compare with the codes of
    `crates/core/tests/flows/common.rs` and with the usual notations, and say why each was chosen. Spider has the same card
    twice.
  - **Levels:** what each prints. At least: the state; the state with the moves and the layout at the start; all of it with the
    schema and the instructions inside, for an AI that has no other file. Which is the default.
  - **Hidden cards:** what the snapshot of a running game says about face-down cards and the stock. An AI that helps the player
    must not see them by accident, and a fault report needs them. Propose a view for the player and a full view, and say what
    the one-line code does in each. A seed gives the whole deal away.
  - **The JSON:** names, order, types, what is optional, the version of the format and the rule for changing it. The counters
    (recycles, deals left, time, moves), the options of the rules, the legal moves.
  - **The meta file of a game:** piles, goal, rules, kinds of moves, what each field means there, rule options.
  - **The packed code:** the layout in one line uses the packed words of the solver (64, 128 or 192 bits, `solver/packed.rs`, P7-56)
    and no new packing. For every game: which field list, which word, what the solver leaves out because it plays safe cards at
    once, and the flat form over several 64-bit words for what does not fit.
  - **The code as a quick save:** a layout alone has no history, and `Session` rebuilds a game from its seed and moves (T-03).
    Compare a code of seed, options and moves with a code of the layout: length in real games, what undo, statistics, the
    solver and achievements can do after loading. Recommend one or both.
  - **Where it lives:** which part belongs to `oxysol-core` (codes, no JSON, no files) and which to `oxysol`, without a new
    dependency direction. Whether the schema is written by hand or generated, how a test checks a snapshot against it, and
    whether that needs a new dev dependency.
  - **In the game:** the key or button, where the file goes, its name, copying to the clipboard, the settings.
- **Acceptance:** the examples are complete and agree with each other; a reader who knows only the document can write the next
  layout after a given move; each later card finds its contract here; open questions for the owner are listed with a proposal.
  The orchestrator corrects the cards P8-35 to P8-42 after the owner's answers.

### P8-35 — Snapshot: codes of cards, piles and moves

- **Owner:** Small
- **Depends on:** P8-34
- **Files:** `crates/core/src/notation.rs` and `crates/core/src/notation/**` (new), `crates/core/src/lib.rs`,
  `crates/core/tests/flows/common.rs`, `docs/tech/architecture.md`, tests
- **Scope:** writing and reading of every code of P8-34, with its description, and an error type that names the wrong place in
  the text. The golden deals of the tests use these codes instead of their own where they are the same.
- **Acceptance:** every card, pile and move is read back as it was written; no two things share a code; wrong text gives an
  error and never a panic.

### P8-36 — Snapshot: a whole layout as a packed code

- **Owner:** Small
- **Depends on:** P8-35, O-137
- **Files:** `crates/core/src/solver/packed.rs` (moves to a place that both use), `crates/core/src/solver/*/layout.rs`,
  `crates/core/src/notation/**`, `docs/tech/architecture.md`, tests
- **Scope:**
  - The code uses the packed positions that the solver has (T-60): the trait `Word` of 64, 128 and 192 bits, `Writer`, `Reader`,
    the check bits and the field lists of the games. The smallest word that the game needs is taken. There is no second
    packing and no copy of a field list; the shared part moves out of the solver and the solver uses it from there.
  - A solver layout is relative to the deal it started from. The code therefore names its format, the game, the rule options and
    the seed, and then holds the word relative to the dealt layout.
  - Where one word is not enough (Spider needs 523 bits and more, and a position that a solver layout does not take, such as an
    ace left on a column), the same `Writer` fills several words of 64 bits with the flat form that P8-34 defines.
  - The words are written as text in the character set of P8-34, with the check that finds a wrong or missing character.
- **Acceptance:** the code of every position of a random playout in every variant and with every rule option is read back as the
  same piles in the same order; one changed character is found; the solver table of seeds 0-49 is unchanged and not slower; the
  PR shows the length of the code per game; the examples of P8-34 are tests.

### P8-37 — Snapshot: the JSON of a game

- **Owner:** Small
- **Depends on:** P8-36
- **Files:** `src/snapshot.rs` and `src/snapshot/**` (new), `src/lib.rs`, `docs/tech/architecture.md`, tests
- **Scope:** a pure function that makes the JSON from a `Session`, a level and a view, with the moves and the layout at the start
  where the level has them. Stable order of the fields; the same game gives the same bytes.
- **Acceptance:** the examples of P8-34 are golden files; the view for the player contains no hidden card in any field, checked
  by comparing two deals that differ only in hidden cards; the moves replayed from the start give the state.

### P8-38 — Snapshot: a meta file for every game

- **Owner:** Small
- **Depends on:** P8-37
- **Files:** `assets/snapshot/games/**` (new), `src/snapshot/**`, tests
- **Scope:** one fixed file per game of the menu as P8-34 defines it, built into the program. The rules come from
  `docs/wiki/rules/**` and not from memory.
- **Acceptance:** a variant without a meta file fails a test; the piles, their numbers and the rule options in the file are
  compared with the engine; every pile and kind of move that occurs in a playout is described.

### P8-39 — Snapshot: JSON Schema and instructions, printed by the program

- **Owner:** Small
- **Depends on:** P8-38
- **Files:** `assets/snapshot/schema.json`, `assets/snapshot/guide.md` (new), `src/cli.rs`, `src/main.rs`, `src/snapshot/**`,
  `locales/*/cli.toml`, `docs/tech/snapshot.md`, tests
- **Scope:** command-line options that print the schema, the meta file of a game and the instructions to standard output and
  end. The instructions contain a ready prompt that can be given to an AI together with a snapshot: it explains how the format
  works, what the codes mean, how to read a layout, how to name a move, how the packed code is built and that the readable fields
  are to be used instead of unpacking it, and what the AI cannot know. The fullest level puts all of it into the snapshot.
- **Acceptance:** every snapshot of the tests is valid against the schema, and a snapshot with a wrong field is not; each code of
  P8-35 occurs in the instructions; the PR shows the answers of two different AI models that got only the prompt and a snapshot
  and were asked for the top cards, the legal moves and the layout after one move, checked against the engine; the help text in every offered locale names the options.

### P8-40 — Snapshot: save and copy it in the game

- **Owner:** Small
- **Depends on:** P8-39
- **Files:** `crates/tui/src/{action,input,settings,storage}.rs`, `crates/tui/src/input/**`, `crates/tui/src/settings/**`,
  `crates/tui/src/app/**`, `crates/tui/src/screens/{board,settings}/**`, `crates/tui/src/widgets/overlay/**`, `src/**` (the file),
  `locales/*/{board,help,settings}.toml`, tests
- **Scope:** an action on the board that writes the snapshot to a file or copies it, as P8-34 decides, with a line that says where
  it is. The level, the view and the moves are settings. The interface asks through a trait and knows neither files nor JSON.
- **Acceptance:** tests by key and by mouse; a folder that cannot be written gives a message and the game goes on; an existing
  file is never overwritten; every offered locale fits at 100 × 30.

### P8-41 — Snapshot: JSON beside the pictures of the developer tools

- **Owner:** Small
- **Depends on:** P8-37, P7-08
- **Files:** `src/dev_bridge/**`, `docs/tech/dev-bridge.md`, `tests/integration/dev_bridge.rs`
- **Scope:** `snapshot` of the bridge accepts `json_path` beside `svg_path` and `png_path`, with the level and the view, and a
  batch run writes a `.json` with the same name beside each picture and lists it in the manifest.
- **Acceptance:** the JSON and the picture of one frame belong to the same `frame_id`; two runs give identical files; a path that
  cannot be written gives `ok: false`.

### P8-42 — Snapshot: the code as a quick save

- **Owner:** Small
- **Depends on:** P8-40
- **Files:** `crates/core/src/notation/**`, `crates/core/src/session.rs`, `crates/tui/src/screens/main_menu/**` (the seed screen),
  `crates/tui/src/app/**`, `src/cli.rs`, `locales/*/{menu,cli}.toml`, `docs/tech/architecture.md`, tests
- **Scope:** the code that P8-34 recommends for saving is in every snapshot, can be copied alone, and opens the game again: typed
  or pasted on the seed screen, or given on the command line. What such a game can do (undo, statistics) follows P8-34. It is
  an addition; the automatic save stays as it is.
- **Acceptance:** for every variant a game in the middle is copied, opened again and has the same layout, options and counters; a
  wrong, cut or newer code is refused with the reason and changes nothing; a running game is not lost without a question.

## Errors and logging

Owner request 2026-12-04, decision T-65. Each card first writes its review as a document and then fixes what it found, in
separate PRs. The orchestrator confirms the list before the fixes start; the owner decides about texts for the player and about
every change of a contract. Both run before the clean code cards P8-14 to P8-17, which change no behavior.

### P8-43 — Review of the error handling

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-13
- **Files:** `docs/tech/error-review.md` (new); for the fixes `src/**`, `crates/*/src/**`, `locales/*/common.toml`,
  `docs/tech/architecture.md`, tests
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

### P8-44 — Review of the logging

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** P8-43
- **Files:** `docs/tech/logging-review.md` (new); for the fixes `src/logging.rs`, `src/panic_hook.rs` and the log calls in `src/**`
  and `crates/*/src/**`, `docs/tech/architecture.md`, tests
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

## Interface inventory (moved from phase 7)

Found when `docs/tech/ui-inventory.md` was compared with the code (#385); moved from phase 7 on 2026-12-04. O-153 first, then
O-154, because both change code of the theme; O-155 goes with P8-57.

### O-154 — WGL4 test: the real character set; old comments of the interface code

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** O-153
- **Files:** `crates/tui/src/glyphs/**`, `crates/tui/src/glyphs.rs`, `crates/tui/src/celebration/**`,
  `crates/tui/src/settings.rs`, `crates/tui/src/settings/aids.rs`, `crates/tui/src/theme/{contrast,ansi}.rs`,
  `crates/tui/src/widgets/card/**`, `crates/tui/src/widgets/guide/legend.rs`, `docs/tech/ui-inventory.md`, snapshots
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

Remarks of the owner while playing, and faults seen in the pictures of `cargo xtask scenarios` (P7-09). The cards that
share `crates/tui/src/screens/settings/**` (O-148, P8-33, P8-53, P8-54 and P8-56) run in one lane.

### P8-53 — Settings, Sound: an icon to listen to every sample

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** O-148
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/sound_row.rs`, `crates/tui/src/glyphs.rs` and `crates/tui/src/glyphs/**`,
  `locales/*/{settings,help}.toml`, `docs/tech/ui-inventory.md`, tests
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
  `docs/tech/ui-inventory.md`, tests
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

## Achievements: the rest of the list (2026-12-07)

Decision T-71: phase 7 gets the counters, the first five achievements, the events and the screen (O-121, O-158, O-159).
The rest of the list of 2026-12-04 comes here.

### O-160 — Achievements: the rest of the list and the latest one in the corner

- **Owner:** Medium
- **Priority:** P3. Owner list 2026-12-04, split off O-121 on 2026-12-07 (decision T-71).
- **Depends on:** O-159
- **Files:** `crates/core/src/achievements/**`, `crates/tui/src/events/**`, `crates/tui/src/screens/board/header.rs`,
  `crates/tui/src/screens/main_menu.rs`, `crates/tui/src/screens/achievements.rs`, `crates/tui/src/glyphs.rs`,
  `locales/*/achievements.toml`, `docs/tech/architecture.md`, tests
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
- **Files:** the files below, the new modules split off them, `lint-exceptions.toml` (a reasoned entry for a data-only table), `docs/tech/architecture.md` where a module path in a contract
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
- P8-08 (MCP wrapper): under the size notice the quit question has no `overlay_rect` in the snapshot (QA-R1-14).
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
  scenario, the only issues of the baseline pack, so `cargo xtask scenarios --strict` fails on them until this is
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
- **Files:** `locales/{de-DE,es-ES,fr-FR,it-IT,nl-NL,pl-PL,pt-BR,uk-UA}/*.toml`, `locales/en-US/help.toml` and
  `board.toml` and `menu.toml` for the key-name placeholders, the code that fills them, tests
- **Problem:** one concept has several words in a language: "deal" (it four words, de three, es, pt-BR, uk, pl),
  "winnable" (it), "foundation" (nl, it), the stock action named like the pile (de, uk), goal and target the same word
  (de, nl, pl), hint and help the same word (it), the Settings name (fr), column headings of Statistics (nl, pl, uk, fr),
  the French space before a colon in 54 values. Key names such as PgUp/PgDn and Backspace/Delete are written into values
  and differ per language.
- **Fix:** the term table per language of the R6 report is the source; key names come from placeholders. The owner decides
  QA-R6-44 (nl "Hint") and QA-R6-45 (uk J/Q/K) first.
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
