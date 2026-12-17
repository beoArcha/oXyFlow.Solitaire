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
