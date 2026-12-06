# Solver Review 2026-12: One Engine for Every Game, at Most 32 MiB (T-70)

Status: analysis and plan only; no code changed. Audited on `main` at `1761156`. Numbers are marked measured (with
source), calculated (from the code and the layouts on 64-bit targets) or estimated. This review follows
[solver-review.md](solver-review.md) (P8-23, T-60) and is recorded as decision T-70.

## Abstract

The solver of oXySol has one search trait, `Model`, and one packed store, `Store`, but every game family bypasses them
in its own way, so a new game copies boilerplate and a fault in one family (a missing dead test, an unbounded store)
hides from the others. The target is **one shared, deterministic search engine** in `oxysol-core`: a game supplies only
its rules, its state codec and its heuristic, and the engine owns the drivers, the visited set, the node store, the
stop signal and the completeness guarantee. The engine is reached by **strangler evolution** of the existing `Model`
and `Store`, one family per small pull request, never a rewrite in one step.

Memory stays within **32 MiB for both solver lanes together** (`Lane::Deals` and `Lane::Position`) without lowering any
node budget: `src/solver.rs` runs at most one heavy search at a time, and the guarantee is a static formula checked by a
test, so the node budget, and with it determinism, stays the only limit inside the engine. A search can be stopped
from outside; the interface shows one shared animation wherever the solver works.

The work fits phase 8 lane C as four new cards (P8-58 to P8-61) and narrowed or refined existing cards; phase 7 gets
no new card, and no new solver blocks the 0.8 or 0.9 release.

## Contents

- [1. Audit of the solver on `1761156`](#1-audit-of-the-solver-on-1761156)
- [2. Target: one engine, games supply rules, codec and heuristic](#2-target-one-engine-games-supply-rules-codec-and-heuristic)
- [3. Strangler evolution: how the engine is reached in small pull requests](#3-strangler-evolution-how-the-engine-is-reached-in-small-pull-requests)
- [4. Memory: byte budget at the real node budgets](#4-memory-byte-budget-at-the-real-node-budgets)
- [5. Two lanes within 32 MiB: one heavy search at a time](#5-two-lanes-within-32-mib-one-heavy-search-at-a-time)
- [6. Stop signal and the interface while the solver works](#6-stop-signal-and-the-interface-while-the-solver-works)
- [7. Completeness: when the engine may say Unwinnable](#7-completeness-when-the-engine-may-say-unwinnable)
- [8. Adding a new game](#8-adding-a-new-game)
- [9. Phases 7, 8 and 9: what moved and why](#9-phases-7-8-and-9-what-moved-and-why)
- [10. Rejected proposals](#10-rejected-proposals)

## 1. Audit of the solver on `1761156`

Size (counted on `1761156`): `crates/core/src/solver/` holds about 5,150 lines of production code (560 shared, 748 in
`search/`, 3,837 in the seven families) and about 3,540 lines of tests. No file passes the 300-line warning yet, but
`golf/exhaustive.rs` (294), `klondike/position.rs` (278), `yukon/position.rs` (276) and `crates/tui/src/solver.rs`
(256) are close, and P7-13 and the FreeCell variants would push them over.

Each family bypasses the shared contract differently:

| Family | Bypass on `main` | Effect |
|---|---|---|
| Klondike | private driver `run_depth_first_then_stored` (`klondike/mod.rs`), called past `Strategy` from `position_search.rs`; the only production user of `Store` | the depth-first pass and the packed store are not reusable |
| Spider 2 and 4 suits | own four-phase driver `spider/multi.rs`; `weighted_best_first.rs` keeps whole positions | 244-486 MiB in phase 4 (calculated, P8-23); a dead root answers `Unknown` instead of `Unwinnable` |
| Pyramid | `is_hopeless()` is hidden in step ordering, not in `Model::is_dead` | best-first never sees the dead test |
| TriPeaks | the dead test runs only inside `steps.rs`; `impl Model` does not delegate `is_dead` | about 11 % of positions are stored for nothing (measured in P6-16) |
| FreeCell | best-first over whole positions, no `is_dead`, `STEP_PENALTY = 0`, every run length onto an empty column | 30.8 MiB measured (P8-23) |
| Yukon family | `settle` and `may_finish` but no `score`, so plain depth-first; `fits()` builds `Card` values | Yukon 32 % and Australian Patience 34 % Unknown on seeds 0-49 (T-41) |
| Scorpion family | no model (`has_model` is false) | no winnable search, no check |

Engine-wide findings, all confirmed in the code:

- `search/best_first.rs` never calls `is_dead`; `weighted_best_first.rs` and `beam.rs` do. A dead child costs a stored
  node and a heap slot.
- Six `steps.rs` files allocate one or two new `Vec` per expanded node (up to 1.6 million allocation pairs for one Golf
  deal at its budget).
- The budget counts stored nodes: `seen.insert` comes before the budget check and every child enters `nodes` and the
  open set, so the budget is the size of the node arena.
- `std::collections::HashSet` grows by powers of two and holds the old and the new table during a rehash, a peak of
  about three times the live table (Golf at 1.6 M: 9 to 27.01 MiB, measured peak 27.01 MiB in T-45). `BinaryHeap` has
  the same growth spike, which the earlier design missed.
- Keys of the best-first families are 128-bit hashes (`PositionHash`, `hash.rs`), so `key | 1` as an "occupied" mark
  loses nothing measurable (2^-127). Golf, TriPeaks and Pyramid use exact `u64` keys (P6-16).
- `solver_perf.rs` measures two of seven families; `hint_perf.rs` prints without asserting; no test measures peak heap.
- About 380 production lines and 210 test lines are verbatim copies across families (foundations, column primitives,
  talon, `settle_once`, step ordering, `impl Model` delegation, `from_piles`, `engine_move`).

## 2. Target: one engine, games supply rules, codec and heuristic

The engine is generic (static dispatch, no `dyn` in the hot loop) and owns everything that is not a rule of a game:

| Engine part | Owned by the engine | Supplied by the game |
|---|---|---|
| Drivers | depth-first, best-first, weighted best-first, beam; a declarative plan per variant (`Complete` or `Pruned`) | which plan, its node budget |
| Visited set | `VisitedTable<K>` for high-budget depth-first families, `HashSet` with a reserve where it is as small | the key (`u32`, `u64` exact, or a 128-bit hash) |
| Node store | one `Store`/`StateCodec` for best-first, weighted best-first and beam; nodes in chunks with `u32` parents | `encode`, `decode`, `pack_step`/`unpack_step -> u16` |
| Steps | `StepBuf<S>`: one reused buffer, scored, sorted in place, truncated | `gen_steps` (complete) or ranked steps (pruned) |
| Moves | cold `replay` that turns the winning steps into engine `Move`s once | hot `apply` on the solver state, no `Vec<Move>` |
| Completeness | `Outcome::Exhausted` only from complete drivers and the root dead check | a sound `is_dead` |
| Stop | polls `&mut dyn SearchControl` or `&dyn Fn() -> bool` when `nodes >= next_poll` | nothing |
| Rules shared with the engine of the game | `rules.rs`: `fits_by_rule`, `freecell_run_capacity`, `rank_plays_onto` | which rule applies |
| Board parts | `solver/board/`: foundations, columns (`u8` lengths), talon, `settle_foundations` | the safety predicate `is_safe`, always a parameter |

Design points that the 2026-12 review corrected and that the cards now require:

- **Node layout.** A node is the stored code plus `parent: u32`, `depth: u16` and `step: u16`. That gives 16 B for an
  exact `u64` (Pyramid Relaxed), 24 B for `[u64; 2]` (Klondike, Yukon family), 32 B for `[u64; 3]` (FreeCell family,
  Klondike with any card on an empty column) and 104 B for the 96-byte flat Spider store. Without `pack_step` to `u16`
  a generic step would round a 24-byte node up to 32 B.
- **Hot and cold paths.** `apply` changes only the solver state; the engine `Move`s of a win come from `replay` after the
  search, so the hot loop never touches a `Vec<Move>`.
- **Context is optional.** A family may split the fixed data of the deal from the changing state through a
  `Position<'a>` that holds `&'a Deal`; it is not a precondition of the engine. Memory in best-first depends on the
  codec, not on the live state size.
- **Safety is a parameter.** Klondike, FreeCell and Yukon decide differently when a card is safe at home (by colour, by
  suit, or by `fits`, because a Yukon card drags its group). A shared `settle_foundations` takes `is_safe`; it never
  applies Klondike's rule to Yukon or Alaska.
- **Contract tests.** Generic tests check soundness only: every solver step expands to a legal sequence of engine moves
  that reaches the same state, and every stored code round-trips and finds a wrong bit. Completeness modulo dominance
  (supermoves, canonical talon, run lengths onto an empty column, auto-moves) needs a per-family oracle: one shared
  exhaustive oracle driver, with the position fixtures staying in each family.

## 3. Strangler evolution: how the engine is reached in small pull requests

The new parts grow beside the old ones inside `solver/search/` and `solver/board/`. Each family moves over in its own
pull request with the criterion "verdicts and node counts unchanged on the recorded seeds, except the ones the card
lists". The old paths go away only at the end (O-137). A full new trait for all seven families in one pull request was
rejected: it is not needed for the memory goals and a Medium model cannot review it.

| Step | Card | Changes verdicts or node counts? |
|---|---|---|
| Spider positions in chunks | P7-58 (phase 7) | no |
| Visited table, preallocated heap, `StepBuf`, memory and perf tests | P8-58 | no |
| Cooperative stop in `oxysol-core` | P8-59 | no, while not stopped |
| Engine contract: `is_dead` everywhere, private `Exhausted`, `pack_step`, `apply`/`replay`, shared rules, `board/`, contract tests | P8-60 | yes, listed: dead roots of Spider 2/4 become `Unwinnable`; TriPeaks and best-first node counts fall |
| Pyramid onto the engine | P6-15 | Unknown falls, no flips |
| Yukon family onto the engine | P8-61 | Unknown falls, no flips |
| Spider 2/4 stratified beam | P6-17 | Winnable rises, never `Unwinnable` |
| Solver for game options | P7-13 | new verdicts for non-default options |
| Remaining families, legacy removed, curated table regenerated | O-137 | curated table only |

Node counts that change before O-137 do not break `curated_seeds.rs`: each curated seed must be proven within
`PROOF_BUDGET_FACTOR` (40) times the default budget, which tolerates the transition; O-137 regenerates the table with
an `xtask` command and removes the factor.

## 4. Memory: byte budget at the real node budgets

The node budget stays the only limit inside the engine. The memory guarantee is a static formula, asserted in
`crates/core/tests/solver_memory.rs` by a counting `#[global_allocator]` (`harness = false`, so parallel tests do not
mix peaks; `// SAFETY:` on the `unsafe impl GlobalAlloc` and an entry in `.codacy.yml`):

```text
peak(variant) = budget × node_bytes            (arena, in chunks; plus one last chunk)
              + ceil(budget / α) × key_bytes   (visited set, α ≤ 0.7, allocated once)
              + budget × 8                     (open heap, BinaryHeap::with_capacity(budget))
              + step buffers and stack         (small, bounded by the branching factor)
```

A runtime byte guard was rejected: its result would depend on `size_of`, the growth policy of `Vec` and the target
(P8-24 builds 32-bit Windows), which breaks "the same input gives the same verdict and the same node count"
(`docs/tech/architecture.md`, solver contract).

Budgets are those of `crates/core/src/solver/mod.rs` on `1761156`; none is lowered. Calculated with α = 0.7 and a
preallocated heap (MiB = 2^20 bytes):

| Variant | Budget | Plan, node | Arena | Visited | Heap | Peak, one search | On `main` |
|---|---:|---|---:|---:|---:|---:|---:|
| Spider 2 and 4 suits | 150,000 | weighted best-first, 104 B | 14.88 + ≤ 0.41 | 3.27 | 1.14 | **≈ 19.7** | 244-486 (calculated) |
| Pyramid Relaxed | 500,000 | best-first, exact `u64`, 16 B | 7.63 | 5.45 | 3.81 | **≈ 16.9** | 87.2 (calculated) |
| Australian Patience | 300,000 | best-first, 24 B | 6.87 | 6.54 | 2.29 | **≈ 15.7** | 175.7 (calculated) |
| Golf | 1,600,000 | depth-first, `u32` key | — | 8.72 | — | **≈ 8.7** | 27.01 (measured, T-45) |
| TriPeaks | 600,000 | depth-first, `u64` key | — | 6.54 | — | **≈ 6.5** | — |
| Pyramid Classic | 500,000 | depth-first, `u64` key | — | 5.45 | — | **≈ 5.5** | — |
| FreeCell family, Klondike any empty | 100,000 | best-first, 32 B | 3.05 | 2.18 | 0.76 | **≈ 6.0** | 30.8 (measured, P8-23) |
| Klondike, Yukon family except Australian | 100,000 | best-first, 24 B | 2.29 | 2.18 | 0.76 | **≈ 5.2** | Yukon 59.1 (calculated) |
| Spider 1 suit | 60,000 | depth-first, 128-bit key | — | 1.31 | — | **≈ 1.3** | — |

Notes:

- **Pyramid Relaxed stores an exact `u64`** (59 bits of state). A `[u64; 2]` with check bits would cost 11.44 MiB of
  arena instead of 7.63 and protect only against a codec fault that the round-trip test already finds.
- **Spider keeps the full 150,000.** The earlier design reached a smaller figure only by cutting the weighted best-first
  phase to 110,000 nodes, which no card or decision allowed and which would lower the solve rate; P7-58 requires
  unchanged verdicts and node counts on seeds 0-49.
- **Linear probing at α ≤ 0.7** costs about 6 probes for a miss (about 13 at α = 0.8), and almost every depth-first insert
  is a miss. FastRange (Lemire) takes the high bits of the hash, so exact `u32`/`u64` keys pass through the `mix` of
  `hash.rs` first; otherwise every key falls into slot 0. A differential test against `HashSet` on random sequences
  guards against a false "already seen", which would mean a false `Unwinnable`.
- **`VisitedTable` pays off for Golf, TriPeaks and Pyramid**, where the budget is large. For a best-first family at
  100,000, `HashSet` with the existing reserve (`seen_with_budget`) needs about 2.1 MiB against 2.2 MiB and never
  rehashes, so those families keep it unless the PR measures a gain.
- The figures are solver heap, not process memory: the interface, audio synthesis, `rusqlite` page cache, two thread
  stacks and allocator fragmentation come on top. The "PC of the late 1990s" of T-60 is an ideal; the real constraints
  are the 32-bit target of P8-24 and cheap machines with little RAM.

## 5. Two lanes within 32 MiB: one heavy search at a time

`src/solver.rs` runs up to two searches at once, one per lane. With two heavy searches the solver heap could reach
about 40 MiB. Three ways out were weighed:

1. keep T-60 as it is, at most 32 MiB per run (up to about 45 MiB for the process with both lanes);
2. at most 32 MiB for both lanes together, by scheduling;
3. lower the budgets, which lowers the solve rate.

The owner chose the second. A **heavy search** is one whose calculated peak passes 10 MiB: Spider 2 and 4 suits,
Pyramid Relaxed and Australian Patience. `src/solver.rs` runs at most one heavy search at a time. When
`Lane::Position` needs a heavy search while `Lane::Deals` runs one, the position question wins: the deals search is
stopped through the cooperative stop of P8-59 and asked again afterwards. The worst pair is then one heavy search
(≈ 19.7 MiB) beside the largest light one (Golf, ≈ 8.7 MiB), about 28.4 MiB, within 32 MiB with room for step buffers
and stacks, and no deal loses budget. P8-31 implements the scheduling; `solver_memory.rs` checks the formula per
variant and the worst pair.

## 6. Stop signal and the interface while the solver works

Core (P8-59):

- Every driver polls a stop signal passed from outside, `&mut dyn SearchControl` or `&dyn Fn() -> bool`, consistent with
  the existing `Finisher = &dyn Fn` of `search/mod.rs`. It polls when `nodes >= next_poll`, never with
  `(nodes & 0x3FF) == 0`, which skips the poll when nodes grow in jumps (the bulk count of a depth-first probe, the
  budget carried between Spider phases).
- A stopped search answers `Unknown` with `stopped: true` and stores no proof. A search that is not stopped gives the
  same verdicts and node counts as before. `oxysol-core` gets no clock and no thread.

Runtime and interface (P8-31):

- `src/solver.rs` answers with `Answer { id, proof, moves, nodes, stopped }`; the cancel flag is an `AtomicU64` with the
  id of the question, read by the stop closure. P8-32 uses `moves` for the winning line and P9-26 uses `nodes` and
  `moves` for the difficulty.
- One `SolverWorkWidget` at all five places: the winnable-deal search, the header check of a chosen deal, the statistics
  check, the check of O-115 and the best move of P8-32. It moves with the interface tick, has an ASCII form and a word
  beside it, and stands still with reduced motion.
- The elapsed time is measured in `App`. There is no progress channel (`AtomicProgress` with several relaxed atomics
  gives torn reads) and no `Probe` budget mode, which would change the deal the search finds, the curated seeds and
  the node counts, and would need its own decision.

## 7. Completeness: when the engine may say Unwinnable

A win is always replayed on the engine, so a false `Winnable` cannot pass. The real risk is a false `Unwinnable`, from
four sources: incomplete step generation, an unsound `is_dead` or `settle`, a false hit in the visited set, and
deduplication across different rules. The engine closes them as follows:

- `Outcome::Exhausted` has a private constructor. Only the complete drivers (depth-first, best-first) and the shared
  root check for a sound `is_dead` build it; weighted best-first and beam cannot, so Spider 2/4 and any pruned plan never
  answer `Unwinnable` from an exhausted search.
- `is_dead` runs on the root and on every child in all four drivers, before the child is counted, stored or inserted.
  TriPeaks delegates its dead test to `Model::is_dead`, Pyramid moves `is_hopeless` there.
- A dead test depends on the options: with `spider_deal_empty` (P7-13) the Spider root test "stock left and fewer than
  ten cards on the table" is not sound and is switched off; with `tripeaks_no_wrap` the rank groups follow the rule
  without the wrap; with `golf_king_stops` the group bound uses the directed `rank_plays_onto`; with
  `klondike_any_empty` the position needs the 192-bit word.
- `VisitedTable` has a differential test against `HashSet`; every codec has a round-trip test with a damaged-bit check.
- Shared predicates (`fits_by_rule`, `freecell_run_capacity`, `rank_plays_onto`) are one definition for the engine of
  the game and for the solver. A run capacity that is too small in the solver would prune winnable lines; one that is
  too large only gives `Unknown` after the replay.

Expected verdict changes are listed in the card that makes them: P8-60 turns the dead Spider 2/4 roots of today from
`Unknown` to `Unwinnable` (the test in `spider/tests.rs` that expects `OutOfBudget` is updated knowingly) and lowers
node counts of TriPeaks and of every best-first family.

## 8. Adding a new game

With the engine in place, a new family supplies:

1. a state and a codec (`encode`, `decode`, `pack_step`, `unpack_step`), and a layout that fits 64, 128 or 192 bits or a
   flat store;
2. `gen_steps` (and ranked steps for a pruned plan), `apply`, `replay` and, when sound, `is_dead`, `settle`, `score`;
3. its safety predicate for `settle_foundations` and the shared rule predicates it needs;
4. a plan and a node budget, with the calculated peak from the formula of section 4; a peak above 10 MiB makes the
   variant heavy for the scheduling of section 5;
5. its fixtures for the shared contract tests and the exhaustive oracle.

Real families stay larger than a few hundred lines: Golf and TriPeaks already have 285-294 production lines for simpler
games. The realistic total after three more families is about 9,300-10,200 lines, not a reduction; the gain is that the
memory limit, the stop and the completeness rules hold for every family by construction.

New solvers never block a release: the Scorpion family is an optional tail of lane C in phase 8 or post-0.9 backlog;
Canfield (P8-05) and La Belle Lucie (P9-06) ship without a solver and their solvers are post-0.9 backlog. A game without
a solver keeps its winnable option off and has no difficulty level.

## 9. Phases 7, 8 and 9: what moved and why

**Phase 7** gets no new card and no DONE card changes. Three open cards are refined:

- P7-58 keeps ≤ 32 MiB per run with unchanged verdicts and node counts on seeds 0-49 and no budget cut. It shares the
  files `crates/core/src/solver/search/**` with P7-56, so it starts after P7-56 is merged and does not move `Chunks` out
  of `best_first.rs`.
- P7-56 keeps its scope: the `Word` trait and the 192-bit FreeCell word, a layout open to a cell-count or same-suit
  parameter, with the implementation of those in P7-10 and P7-11.
- P7-10 keeps the cell count (`1..=4`, default `4`) as `GameOptions::freecell_cells` (T-53, T-70) rather than a
  `Variant` parameter so `Variant::ALL` holds only named games; P7-10 models 1 to 4 cells in the FreeCell solver with
  one shared `freecell_run_capacity`, and P7-13 opens TUI `solver_covers` for 1 to 3 cells alongside the other
  `GameOptions`.

**Phase 8** lane C becomes small pull requests in this order: P8-58 → P8-59 → P8-60 → P6-15 (Pyramid only) → P8-61 (the
Yukon family, split off P6-15) → P6-17 → P7-13 → O-137 → P6-11 → P6-10. The runtime and interface half of P8-31 stays in
step 4 of lane A, after P8-30 and before P8-32. File conflicts that the plan now names: `quick_options.rs` (O-119, P6-10,
P8-31), `crates/tui/src/solver.rs` (P7-13, P6-10, P8-31), `session.rs` (P8-30 and P8-42), the keys and the board (P8-32
and P8-40 + P8-42). Timing limits (a hint below 5 ms, the circle search below 50 ms, a stop within 100 ms) are reported
by `#[ignore]` release benchmarks; the hard gates are verdicts, node counts and the memory test.

**Phase 9:** P9-26 depends on O-115, O-137 and P9-06, not on any new solver, uses `Answer { nodes, moves }`, and words a
full-deal answer differently from a mid-game answer of `solve_from`. The seven translations P9-18 to P9-24 wait for
P9-26, whose texts come last. The final review P8-02 and the sign-off F-03 include the memory test, zero verdict flips,
the node counts and a release performance summary with reported, not asserted, timings.

## 10. Rejected proposals

| Proposal | Why it was rejected |
|---|---|
| A new `SearchDomain` trait with all seven families migrated in one or two cards | big-bang change; not needed for the memory goals; too large for a Medium model to implement or review |
| ≤ 16 MiB per lane | holds only with lowered budgets (Spider 110,000, Pyramid 350,000, Australian 200,000) |
| Runtime byte guard `MemoryBudget` | breaks node-count determinism across targets; replaced by the static formula and `solver_memory.rs` |
| Pyramid Relaxed in `[u64; 2]` with check bits | +3.8 MiB for a check the round-trip test already makes |
| A universal test "solver steps equal `legal_moves()`" | solver steps are macro and pruned steps; only soundness is generic |
| `AtomicProgress` and `Solver::progress` | torn reads; P8-31 needs elapsed time only, measured in `App` |
| `Probe` budget mode for `Lane::Deals` | changes found deals, curated seeds and node counts; would need its own decision |
| Solvers for Canfield, La Belle Lucie and Scorpion on the release path | features in the last phases; they go to the tail of lane C or the post-0.9 backlog |
| Hard timing assertions in CI tests | flaky across machines; timings are reported by ignored release benchmarks |
