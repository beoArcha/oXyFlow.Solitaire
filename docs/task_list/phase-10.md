# Phase 10 — Clean-up after the stable release

Goal: clean-up, small fixes and better tests after the stable 0.9 release. The plan and its version numbers end with phase 9
(R-25); this phase raises no minor by itself, and nothing in it may delay 0.9 (decision T-84). The owner decides when it starts.

### P8-17 — Clean code: the application, the sound crates and `xtask`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-16, O-152
- **Files:** `src/**`, `crates/music/src/**`, `crates/mst/src/**`, `crates/audio/src/**`, `xtask/src/**`
- **Scope:** the rules for P8-14 to P8-17 in `phase-8.md`, section "Code review: Clean Code and Clean Architecture". In the synthesizer a number says what it sets and in which unit; in the storage each table, column and key name exists once, and migrations that were released are not edited.
- **Acceptance:** all tests pass unchanged; two renders of the same piece, before and after on the same machine, are identical; a database of 0.7 opens.

### O-193 — Solver: Klondike and Yukon once more, and a look at Golf and TriPeaks

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-17, after O-137 part 1.
- **Depends on:** O-137, P7-13, P8-14
- **Files:** `crates/core/src/solver/{board,klondike,yukon,golf,tripeaks,waste}/**`, `crates/core/tests/solver_perf.rs`, tests
- **Problem:** after O-137 part 1 the steps of Klondike and Yukon are still close copies of each other:
  `klondike/steps/mod.rs` (121 lines, 48 % cross-module duplication) and `yukon/steps/mod.rs` (121 lines, 46 %), the only
  files of more than 100 lines above the 45 % of T-101. Both games build on one board of columns, foundations and talon and
  differ in what may move onto a column (a run in Klondike, any group in Yukon) and in the talon.
- **Scope:**
  - Klondike and Yukon: the step lists, the step packing and the step scores that the two games share move into `board/`,
    with what differs passed in by each game, as `is_safe` is passed to `settle_foundations` today. A part that only looks
    alike stays where it is (T-101).
  - Golf and TriPeaks: their code already meets the CCN and duplication aims (Golf 165 lines, 24.5 %; TriPeaks 189 lines,
    22.3 %). Measure their `Unknown` count and time on seeds 0-199 against T-100 and change them only if that shows a gain
    in verdicts or time; otherwise the PR says so and leaves them alone.
- **Acceptance:** identical verdicts and node counts on seeds 0-199 for every variant it touches; `size_of` of every stored
  code not larger; `solver_perf.rs` at most 5 % slower by median; `solver_memory.rs` passes; no `solver/*` file of 100 lines
  or more above 45 % duplication.

### O-194 — Game engine: a library of parts, with the rules of each game passed in

- **Owner:** Large (analysis and the design), Medium (the moves)
- **Priority:** P3. Owner request 2026-12-17.
- **Depends on:** P8-05, P9-06 (the first games built from shared parts), O-193
- **Files:** `docs/tech/game-parts.md` (new), `crates/core/src/games/**`, `crates/core/src/rules.rs`, `docs/tech/architecture.md`,
  tests
- **Problem:** most games of the menu are points in one space of a few rules: the deal, how cards build on a column (down
  in alternating colours, in suit, round the corner), what may move (one card, a correct run, any group, a run limited by free
  cells), what may fill an empty column, where the foundations start, the stock (draw one or three, passes), and extras such
  as cells, a reserve or fans. Golf and TriPeaks share a second space, Pyramid a third. Each family still has its own code for
  the parts they share.
- **Scope:**
  1. A table in `docs/tech/game-parts.md` of every game and variant of the menu against these rules, with the parts it needs.
  2. A design of the parts and of how a game passes its rules in: generic types and constants checked at compile time,
     never `dyn` on a path the solver or the hints call often; a part exists only when two games use it (`AGENTS.md`).
  3. One family moved onto the parts (Klondike or Yukon first), with the line count and the CCN before and after.
  4. A proposal: which families to move next and what it gains, for a decision of the owner; the moves are their own cards.
  The solver keeps its own compact code per game (the 32 MiB of T-70); this card changes the game engine only.
- **Acceptance:** the table covers every variant; the moved family passes its tests unchanged, with the same deals and the
  same legal moves on seeds 0-199; the proposal gives the measured gain of step 3.

### O-195 — Idea: the Monte Carlo family, with its solver (DRAFT)

- **Owner:** Medium
- **Priority:** P4. An idea of the owner, 2026-12-17; DRAFT until the owner confirms the rules and the variants, as T-98 did
  for Canfield and La Belle Lucie.
- **Depends on:** O-194 (the parts and the pair rule are built there or here, whichever comes first), O-137
- **Files:** as in `docs/tech/game-rules.md`, section 7, for a new family `monte_carlo`, with its solver in
  `crates/core/src/solver/monte_carlo/**` (new), `crates/core/src/games/parts/**`, tests
- **Idea:** a game of pairs, related to Pyramid. 25 cards lie in a grid of 5 × 5; two cards of the same rank that touch,
  across or diagonally, are taken off together; then the cards close the gaps in reading order and the stock fills the grid
  again. The game is won when the whole pack is paired off.
- **Variants to check:** names and rules from memory, to be confirmed against public, dated sources (as `Foster's Complete
  Hoyle` for Canfield) before the card leaves DRAFT: Monte Carlo Thirteens (pairs that add up to 13, as in Pyramid),
  Weddings, Simple Carlo, Nestor (pairs of the same rank in columns).
- **Shared part:** one pair rule passed in (same rank, or a sum of 13) serves Monte Carlo, its variants and Pyramid (O-194).
- **Solver:** the family gets its solver on the shared engine in the same card or a card of its own: a model with its
  compact code, its steps and its dead test, so the winnable deals, the hints and the winnable check cover it from the
  start. The luck of the deal is large, so the share of winnable deals per variant is measured on seeds 0-199 and shown
  in the PR.
- **Acceptance:** as for every new family (engine tests per rule and option, golden deal and playout, every offered locale
  at 100 × 30, pictures of the board), plus the solver table of seeds 0-199 per variant within T-100.
