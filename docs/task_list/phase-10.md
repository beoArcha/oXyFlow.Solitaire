# Phase 10 (0.9) — Seasons, comfort and clean-up

Goal: the seasons as a whole with the first three of them, the Monte Carlo family, more comfort, a clearer look and a cleaner code after the stable 0.8 release. The phase starts right after that release, runs as 0.9.x and
ends with the stable 0.9 release, planned for about the beginning of January 2027 (decisions T-111, T-113 and T-129).

Exit criteria:

- every card of the map is DONE, or the owner moved it to a later phase or rejected it;
- the reviews of the code and architecture, CI and CD, the interface, the games, the translations, and the site with the README are done (O-265 to O-270), and
  nothing they call a blocker is open;
- the new site is online in all sixteen languages (O-271, O-272);
- the tasks of phase 11, the phase of repairs after the release and of the other seasons, are written and agreed (O-273);
- a stable `v0.9.<patch>` is released (O-274).

## Map of the phase

Every card with more than one pull request names them **a** to **n**; **n1…nn** stands for a number that is known only after an earlier part.
The phase started after the stable 0.8.164. Lines do not wait for each other. A ✓ in the picture is a finished card (state of 2027-01-02); the status that counts is in
[README.md](README.md).

The arrows below lead from a card to the cards that wait for it. A thick arrow is the longest way to the release. Cards without an open dependency can start at once.

```mermaid
flowchart TD
    subgraph seasons["Seasons"]
        O210["✓ O-210<br/>time from one place"] ==> O230["✓ O-230<br/>switch and tab"]
        O230 ==> O232["✓ O-232<br/>font oXySol Symbols"]
        O233["✓ O-233<br/>list of pictures, owner"] --> O232
        O232 ==> S["3 international seasons<br/>✓ O-235, O-242; open: O-241"]
    end
    subgraph carlo["Monte Carlo"]
        O228["✓ O-228<br/>safe saves"] --> O195["✓ O-195<br/>Monte Carlo"]
        O195 --> O275["✓ O-275<br/>Thirteens"]
        O195 --> O276["✓ O-276<br/>Nestor"]
        O275 --> O277["✓ O-277<br/>options"]
        O276 --> O277
        O277 --> O278["✓ O-278<br/>solver"]
        O278 --> O279["✓ O-279<br/>documents"]
    end
    subgraph look["Windows"]
        O217["✓ O-217<br/>one style"] --> W["window by window<br/>✓ O-219, O-220, O-222, O-223; open: O-221, O-261"]
    end
    subgraph board["Board, saves, clock"]
        P1001["✓ P10-01<br/>row to row"] --> P1003["✓ P10-03<br/>a wrong drop"]
        O224["✓ O-224<br/>files by kind"] --> O264["✓ O-264<br/>a deal for each game"]
        O263["O-263<br/>fair clock"]
    end
    subgraph sound["Sound"]
        O229["✓ O-229<br/>five sliders"] --> O205["✓ O-205<br/>equalizer"]
        O206["✓ O-206<br/>seeking"] --> O207["✓ O-207<br/>speed"]
        O295["✓ O-295<br/>origin of the music"] --> O300["O-300<br/>ids, three digits"]
        O295 --> O301["O-301<br/>themes of borrowed melodies"]
    end
    subgraph code["Code, solver, terminal"]
        P817["✓ P8-17<br/>clean code"] --> O204["✓ O-204<br/>what was left"]
        O199["✓ O-199<br/>small surface"] --> O200["✓ O-200<br/>state in parts"] --> O203["✓ O-203<br/>split, analysis"]
        O193["✓ O-193<br/>Klondike, Yukon"] --> O194["✓ O-194<br/>library of parts"]
        O193 --> O202["✓ O-202<br/>same moves"] --> BF01["✓ BF-01<br/>Spider verdict"]
        O211["O-211<br/>own key types"] --> O212["O-212<br/>terminal feature"]
    end
    subgraph tools["Developer tools for the wins"]
        O296["✓ O-296<br/>bridge: any win"] --> O297["✓ O-297<br/>MCP: any win"] --> O298["✓ O-298<br/>film strip"]
        O297 --> O299["O-299<br/>its piece, on time"]
        P1104["P11-04<br/>MCP: sheets"] --> O299
    end
    O302["O-302<br/>wins of a season"] -. before step 4 .-> S
    O298 -. before step 4 .-> S
    O300 -. before the menu pieces .-> S
    subgraph alone["On their own"]
        A["open: O-260<br/>✓ O-259, O-294, O-262, O-293, O-198, O-201, O-208, O-213 to O-216, O-226, O-231, O-234,<br/>✓ O-281, O-282, O-285 to O-290, O-292, P10-02, P10-04"]
    end
    O210 --> O263
    REV["Reviews side by side<br/>✓ O-266; open: O-265, O-267 to O-269"]
    S ==> REV
    carlo --> REV
    look --> REV
    board --> REV
    sound --> REV
    code --> REV
    alone --> REV
    REV ==> O271["O-271<br/>new site, English"] ==> O270["O-270<br/>review of the site"] ==> O272["O-272<br/>translation"]
    O272 ==> O273["O-273<br/>plan of phase 11"] ==> O274["O-274<br/>stable 0.9"]
```

What the picture cannot show, such as cards that must not run side by side, is in the table.

| Line | Order |
|---|---|
| **Seasons (the longest)** | O-210 → O-230 → O-232 (also needs O-233) → O-235, O-242, O-241, which needs part a of O-294 (done); O-234 beside it; the other seasons are in phase 11 (T-119, T-128) |
| Saves | O-228 first of all; O-224 → O-264 |
| Look | O-213 to O-216 on their own; O-217 → O-219 to O-223, O-261 |
| Site | P10-04 on its own |
| Leftovers | O-286, O-287, O-288, O-289, O-290 and O-292 on their own; O-288 before the first season card with a back |
| Comfort | P10-01 → P10-03; O-259, O-260, O-262 on their own; O-210 → O-263 |
| Settings | P10-02, O-226, O-231 and O-282 on their own; O-281 before O-277; O-280 is rejected |
| Sound | O-229 → O-205; O-206 → O-207; O-208 on its own; O-295 → O-300, which comes before the menu pieces of O-241; O-295 → O-301, not beside O-300; O-219 not beside O-205 to O-207 |
| Terminal | O-211 → O-212; O-211 while no other card of `oxysol-tui` is open |
| Code | P8-17 → O-204; O-199 → O-200 → O-203; O-198 and O-201 on their own |
| Monte Carlo | O-228 → O-195 → O-275 and O-276 → O-277 → O-279; the parts of the solver O-278 follow the game they solve |
| Wins of a season | O-302 before step 4 of O-241 |
| Developer tools | O-296 → O-297 → O-298 (done), which the wins of O-241 needed; P11-04 → O-299, which wait for the owner |
| Solver and engine | O-193 → O-194; O-193 → O-202 → BF-01 |
| **End of the phase** | O-265 to O-269 side by side → O-271 → O-270 → O-272 → O-273 → O-274 |

### P8-17 — Clean code: the application, the sound crates and `xtask`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-16, O-152
- **Files:** `src/**`, `crates/music/src/**`, `crates/mst/src/**`, `crates/audio/src/**`, `xtask/src/**`
- **Scope:** the rules for P8-14 to P8-17 in `phase-08.md`, section "Code review: Clean Code and Clean Architecture". In the synthesizer a number says what it sets and in which unit; in the storage each table, column and key name exists once, and migrations that were released are not edited.
- **Pull requests (done):** **a** the application `src/` (#984, #985, #987, #989); **b** `crates/music` and `crates/mst` (#990, #991); **c** `crates/audio` (#997);
  **d** `xtask` (#998, #999), where `xtask mst build` on Windows also keeps the line ends of a file that did not change. The comments with card and decision IDs in the other crates went with O-204.
- **Acceptance:** all tests pass unchanged; two renders of the same piece, before and after on the same machine, are identical; a database of 0.7 opens.

### O-193 — Solver: Klondike and Yukon once more, and a look at Golf and TriPeaks

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-17, after O-137 part 1.
- **Depends on:** O-137, P7-13, P8-14
- **Files:** `crates/core/src/solver_models/{board,klondike,yukon,golf,tripeaks,waste}/**`, `crates/core/tests/solver_perf.rs`, tests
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
- **Pull requests (estimate):** **a** the shared steps of Klondike and Yukon (done); **b** the measurement of Golf and TriPeaks (done: dead
  positions are cut by an exact count of the ranks that are left, so both games need fewer steps; judged by steps, not by time).
- **Acceptance:** identical verdicts and node counts on seeds 0-199 for every variant it touches; `size_of` of every stored
  code not larger; `solver_perf.rs` at most 5 % slower by median; `solver_memory.rs` passes; no `solver_models/*` file of 100 lines
  or more above 45 % duplication.

### O-194 — Game engine: a library of parts, with the rules of each game passed in

- **Owner:** Large (analysis and the design), Medium (the moves)
- **Priority:** P3. Owner request 2026-12-17.
- **Depends on:** P8-05, P9-06 (the first games built from shared parts), O-193
- **Files:** `docs/tech/game-parts.md` (new), `crates/core/src/games/**`, `crates/core/src/rules.rs`, `docs/tech/architecture/**`,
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
- **Pull requests (estimate):** **a** the table and the design; **b** the first family and the proposal; **n1…nn** one for each further family, as
  cards of their own after the owner's decision.
- **State on 2026-12-30:** done (#1040, #1055, #1060). The next step, `Column` and the shared finish for Scorpion and Spider (40 to 50 lines less), waits for a decision of the owner.
- **Acceptance:** the table covers every variant; the moved family passes its tests unchanged, with the same deals and the
  same legal moves on seeds 0-199; the proposal gives the measured gain of step 3.

## The Monte Carlo family (2026-12-26)

Owner request 2026-12-17, confirmed for this phase and split into cards on 2026-12-26. One main game, two variants, the options together, one large solver card, and
the documents. Order: O-228 → O-195 → O-275 and O-276 → O-277 → O-279; O-278 follows each of them with its parts.

**Rules, confirmed by the owner on 2026-12-26 (T-114):**

| Game | Rules | Source |
|---|---|---|
| **Monte Carlo** | 25 cards in five rows of five, 27 in the stock. Two cards of the same rank that touch, also at a corner, go off together. The player closes the gaps when they like, once a pair is gone: the cards move up in reading order and the stock fills the rest. No second pass. Won when all 52 cards are gone | Whiter, *The Encyclopedia of Games* (2000), p. 79, and Galt, *101 Great Card Games* (1999), p. 85, as cited by Wikipedia; PySolFC; SolSuite |
| **Monte Carlo Thirteens** | the same board; pairs add up to 13 (Jack 11, Queen 12), a King goes alone | Wikipedia; SolSuite |
| **Nestor** | eight columns of six open cards, no rank twice in a column, and four open cards beside them. Two free cards of the same rank go off together; free are the last card of a column and the four | Hoffmann, *The Illustrated Book of Patience Games* (1892), pp. 18–19, public domain |

| Option, off by default | Holds for | Source |
|---|---|---|
| **Gaps close by themselves** after each pair | Monte Carlo, Thirteens | PySolFC does so in its related games |
| **Reserve in a row**: only the last of the four cards is free | Nestor | Wikipedia, variations of Nestor |

Refused: Simple Carlo (every pair counts, PySolFC calls it extremely easy), Fourteens in rows and columns (200 of 200 deals can be won, almost without a choice), Weddings (another name of Monte
Carlo in some sources and another way to close gaps in others), pairs only side by side (no source found, and 28 of 200 deals can be won).

A throwaway search over 200 random deals of each game, with all cards known and its own shuffle (not the seeds of the game), gave the first numbers:

| Game | Can be won | Positions, median / p90 / most |
|---|---|---|
| Monte Carlo | 178 of 200 | 103 / 1,626 / 197,626 |
| Monte Carlo, gaps close by themselves | 173 of 200 | 105 / 400 / 12,306 |
| Monte Carlo Thirteens | 199 of 200 | 111 / 134 / 1,266 |
| Nestor | 100 of 200 | 340 / 2,098 / 4,420 |

### O-195 — Monte Carlo: the game

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-17.
- **Decision:** T-114
- **Depends on:** O-228 (the first new variant of 0.9); O-194 only for shared parts, whichever comes first
- **Files:** as in `docs/tech/architecture/games.md`, section 7, for a new family `monte_carlo`; `crates/core/src/games/parts/**`, `crates/tui/src/layout/**`, tests
- **Pull requests:**
  - **a — Engine (done):** the family with Monte Carlo on the game contract; the pair rule (same rank, or a sum) and the grid that closes its gaps are parts of their own in
    `games/parts/`. Golden deal, playout, save and restore, undo over a closing of the gaps, statistics, the JSON snapshot.
  - **b — Board (done):** five by five cards at 100 × 30 and larger, keys and mouse (one card, then its neighbour; the neighbours that fit are marked), a key and a button to close the gaps, the
    number of cards in the stock, hints by rule, the guide, the end of a game.
  - **c — Texts (done):** game list, rules page, help and achievements in all sixteen languages, `assets/snapshot/rules/`, scenarios.
- **Acceptance:** as for every new family: a test for each rule, golden deal and playout; the board fits in every language; the owner has seen the pictures. Until O-278 the winnable
  check is off for the family.

### O-275 — Monte Carlo Thirteens

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-195
- **Files:** as in `docs/tech/architecture/games.md`, section 7, "Add a variant to an existing family", locales, tests
- **Scope:** only what differs: the sum of 13 and the King that goes alone with one key or click. One pull request, with rules page, texts, golden deal and playout.
- **Acceptance:** a test for each of the seven kinds of removal and for a pair that is refused; the message says that the cards do not add up to 13.

### O-276 — Nestor

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-195 (the pair rule)
- **Files:** as in `docs/tech/architecture/games.md`, section 7, locales, tests
- **Scope:** only what differs: another board, columns and four single cards, no stock and nothing to close.
- **Pull requests:** **a** (done, #952) engine with a deal that puts no rank twice in a column, the same for the same seed on every system; **b** (done, #967) board, texts, rules page and scenario.
- **Acceptance:** 10,000 seeds deal without a rank twice in a column and without a deal that never ends; golden deal, playout, pictures.

### O-277 — The options of the Monte Carlo family

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-26.
- **Depends on:** O-195, O-275, O-276
- **Files:** the `OptionDef` list of the family, the tab Rules of the settings, locales, tests
- **Scope:** the two options of the table above in one pull request, off by default; saved with the game, named in the rules, the guide and the snapshot.
- **Pull request (done):** #977
- **Acceptance:** a pinned deal for each option in which the option alone decides whether a move is allowed; an old save loads with both off.

### O-278 — Solver of the Monte Carlo family

- **Owner:** Medium (Large for h)
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-137; each part on the game it solves
- **Files:** `crates/core/src/solver_models/monte_carlo/**` (new), `crates/core/src/games/monte_carlo/family.rs`, `crates/core/src/curated/**`,
  `crates/core/tests/{solver_memory,solver_perf,solver_stop,no_win_claims}.rs`, `crates/core/src/solver_models/tests/walk.rs`, `docs/tech/architecture/**`, tests
- **What makes it small:** closing the gaps never changes the order of the cards, so a position is the set of the cards that are left (52 bits) and the pairs taken since the gaps were last closed
  (25 bits); with gaps that close by themselves the 52 bits are enough. The order of pairs between two closings does not matter, so one order is searched. Nestor is only
  the height of its columns and which of the four cards are left (28 bits).
- **Pull requests:**
  - **a — Reference:** a slow, plain search in the tests, written from the rules and not from the model, with the verdicts of 200 pinned seeds. Every later part is compared with it.
  - **b — Monte Carlo:** state, steps and replay on the shared engine; one order for pairs that do not touch each other's choice.
  - **c — Dead positions and order of search:** a sound test for a position that cannot be won, and which pairs to try first. Each is measured alone and stays only when it helps.
  - **d — Monte Carlo Thirteens:** the pair rule passed in; a free King goes at once, shown to be safe or not done.
  - **e — Nestor:** a model of its own for the columns and the four cards.
  - **f — Options:** both options in the model, in the key of the visited positions and in the stored answers; no answer of one option is used for another.
  - **g — In the game:** the question "winnable?" from the start and from the middle, the best move, hints that do not look into the stock (the player's view) and those that may, only winnable
    deals, stop at any time.
  - **h — Optimisation:** positions, time and memory over seeds 0-199 of every variant and option; budget chosen from the measurements; the slowest ten deals looked at one by one.
  - **i — Detailed tests:** every step equals the engine for every variant and option along random games (O-202); no wrong verdict against a on small and full decks; every "winnable" is played to
    its end on the engine; an undone and a closed-gap position; the stop; the memory with the worst pair of searches; pinned node counts.
  - **j — Deals and levels:** three chosen deals for each of the five levels per variant, the limits of the levels, and the table for the documents.
- **Goals:** no `Unknown` on seeds 0-199 in any variant and option; p90 below 0.1 s and the slowest deal below 1 s in a release build; far inside the 32 MiB of T-70. T-100 is the outer limit; the goals
  come from the numbers above and are corrected by part h when they are wrong.
- **Done on 2026-12-31:** a to e (#1039, #1044, #1050, #1058, #1063), f (#1069), g with the chosen deals and the limits of j (#1070), h (#1076) and i (#1077). Thirteens with gaps that close by themselves gets no levels ("not rated"), because its wins are too much alike.
- **Acceptance:** the goals, or the reason why not, in a table per variant and option; all other solvers keep their verdicts and node counts.

### O-279 — Monte Carlo in the documents, the instructions, the site and the README

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-275 to O-278
- **Files:** `docs/site/**`, `docs/wiki/rules/**`, `README.md`, `docs/tech/architecture/{games,ui-inventory}.md`, `docs/tech/ui-test-plan.md`, `xtask/src/{screenshots,site_pages}/**`
- **Pull requests:** **a** the technical documents and the journeys of the test plan; **b** the English site and the README: number of games and families, rules pages, options, which
  games have a solver, pictures; **c** the pages of the site that changed, in the fifteen other languages, unless O-272 comes first and takes them.
- **Also (owner, 2026-12-31):** the rest of the documentation is compared with the code and corrected, and the task list and the decisions are brought up to date, in a pull request of their own.
- **Done:** the technical documents (#1096), the task list and the decisions (#1097), the English site and the README with a test of the numbers (#1098), and the fifteen other languages.
- **Acceptance:** no place still says twenty-three games in ten families; every number comes from the game or is tested against it; `xtask docs` and the tests of the site pass.

## Architecture review 2026-12-18

A high-level review of the code and the architecture on `main` at `ed8cd3db` (owner request 2026-12-18). What P8-13
already found is in P9-34 to P9-39 and is not repeated here; these cards cover the rest. Order: O-198 any time, O-199 →
O-200 → O-203, O-201 and O-202 on their own.

### O-198 — One place for the dependency direction, and a layout by directory

- **Owner:** Small
- **Priority:** P3. Architecture review 2026-12-18.
- **Depends on:** —
- **Files:** `AGENTS.md`, `docs/tech/architecture/**`, `docs/tech/archive/**` (new), the moved review documents
- **Problem:** the dependency direction is written twice, in `AGENTS.md` and in `architecture.md`, and the two copies
  differ already: `AGENTS.md` leaves out `xtask` → `oxysol-mst`, which `architecture.md` and `xtask/Cargo.toml` have. The
  section "Layout" of `architecture.md` names single files, so every split of a file makes it wrong. `docs/tech/` holds
  closed one-off reviews next to the living contracts, and an agent cannot tell which ones still bind.
- **Scope:**
  - `AGENTS.md` keeps the short rules of the boundaries and points to the table of `architecture.md` for the full
    direction; the direction itself is written once. The missing edge is added.
  - "Layout" says what each directory holds, not which files it has; a file is named only when a contract refers to it.
  - The reviews whose cards are all done move to `docs/tech/archive/`, and each link to them is updated. The PR lists
    which documents moved and why.
- **Done:** 2026-12-28.
- **Acceptance:** the direction exists once and matches every `Cargo.toml` (the check of `tests/architecture/` passes); no
  link to a moved document is broken; `Status:` of `architecture.md` is untouched.

### O-199 — `oxysol-tui` shows only what `oxysol` uses

- **Owner:** Small
- **Priority:** P3. Architecture review 2026-12-18.
- **Depends on:** P8-16, P9-36b, P9-37, P9-38
- **Files:** `crates/tui/src/lib.rs`, the `pub` items of `crates/tui/src/**` that no other crate uses, tests
- **Problem:** `oxysol-tui` makes 24 modules `pub mod`, next to its re-exports. Each `pub` item is a contract that nobody
  checks, and the dead-code lint cannot see an item that is unused outside the crate.
- **Scope:** modules become `pub(crate)` or private; `lib.rs` re-exports what `src/`, `xtask` (feature `art`) and the
  integration tests really use. An item that is then dead is removed in the same PR, or the PR says why it stays.
  `screens` still re-exports `Effect` and `ViewCtx` for its own code and for tests; both are imported from `effect` and `view`, and the
  re-exports go.
- **Pull requests (done):** the re-exports of `Effect` and `ViewCtx` (#1017); the smaller surface, and the dead code it showed (#1018), with the test of
  `text::fit`, which nothing used any more.
- **Acceptance:** `lib.rs` has no `pub mod` that only exists for re-exports; the workspace builds with every feature; the
  PR lists the items that became private and those it removed.

### O-200 — `App` keeps its state in a few named parts

- **Owner:** Medium
- **Priority:** P3. Architecture review 2026-12-18.
- **Depends on:** O-199, P8-16, P9-38
- **Files:** `crates/tui/src/app.rs`, `crates/tui/src/app/**`, tests of `app/`
- **Problem:** `App` (`crates/tui/src/app.rs`) has about 45 fields: the services (`storage`, `audio`, `clipboard`,
  `exporter`, `solver`, `seeds`), the solver state (`search`, `check`, `winnable`, `next_query`), the state of the saves
  (`saved`, `write_failed`, `settings_write_failed`, `assist_written`), the view (`theme`, `glyphs`, `caps`, `area`,
  `pointer`) and loose flags (`game_restarted`, `quit`). Every `impl App` block in `app/` sees all of them, so nothing
  shows which part of the state a function changes.
- **Scope:** the fields go into a few structs named after what they hold, for example services, solver state, save
  status and view; each `app/*.rs` file takes the part it needs where that is possible without new traits. No behavior
  change (the rules of P8-14 to P8-17 in `phase-08.md`). More than about 400 changed lines become several PRs, one part each.
- **Pull requests (done):** **a** services (#1026); **b** solver state (#1027); **c** save status (#1029); **d** view, overlays and events (#1031).
  `App` has 11 fields; the tests changed only in the paths to the fields and in imports.
- **Acceptance:** all tests pass unchanged; `App` has at most about 12 direct fields; the real screens over `--dev-bridge`
  look as before.

### O-201 — A failed replay in undo and redo is not "nothing to undo"

- **Owner:** Small
- **Priority:** P3. Architecture review 2026-12-18. A change of the `Session` contract: the owner decides first, and the
  orchestrator gives the decision ID in the card.
- **Depends on:** P9-34
- **Decision:** T-120
- **Files:** `crates/core/src/session.rs`, `crates/core/src/session/tests.rs`, `crates/tui/src/**` (the callers of
  `undo` and `redo`), `docs/tech/architecture/**` (the `Session` contract), tests
- **Problem:** `Session::undo` returns `false` both at the start of the history and when the replay of the log fails
  (`let Ok(..) = replay(..) else { return false }`), and `redo` does the same when the logged move is refused. A failure
  means the log and the deal no longer agree, which is a broken rule of the engine; the interface shows it as "nothing to
  undo" and nothing is logged.
- **Scope:** `undo` and `redo` tell the two cases apart (for example `Result<bool, RestoreError>`, or an enum with a
  reason); the application logs the broken case once with `tracing` and shows the message it shows for a damaged save.
  The core stays free of logging.
  - The same for `Session::rebuild_stock_memories`, which ignores a failed replay too (final review of 0.8).
- **Pull request (done):** #975
- **Acceptance:** a test with a dealer that refuses a logged move gets the error from both `undo` and `redo`, and the
  game is unchanged; at the start and at the end of the history the result is the same as today.

### O-202 — Solver: every model gives the moves of the engine, in every variant and option

- **Owner:** Medium
- **Priority:** P3. Architecture review 2026-12-18. A solver card: waits for the owner (solver line).
- **Depends on:** O-193, P8-14
- **Files:** `crates/core/src/solver_models/tests/walk.rs`, `crates/core/src/solver_models/*/tests.rs`, tests
- **Problem:** a "Winnable" verdict is safe, because its moves are replayed on the engine. An "Unwinnable" verdict cannot be
  checked that way: a model that misses a legal move answers "unwinnable" for a deal that can be won, against the goal of
  no wrong verdicts. `same_moves` over the random playouts of `walk` compares each model with the engine, but each family
  walks one variant with its default options (`Variant::Klondike`, `Variant::FreeCell`, ...); the other variants of the
  family and the game options (draw three, one and two suits, cells, passes, wrap) are not walked.
- **Scope:**
  - The PR first lists, per variant and option, which model is compared with the engine today.
  - `walk` runs over every variant with a model and over the values of each option that changes the rules, with the
    `same_moves` check of its family. A move that a model leaves out on purpose (a forced or pruned move) is named in
    one list per family with its reason, and the check allows only those.
  - A difference found becomes its own fix card; this card only adds the check.
- **Pull requests:** **a** the check over every variant and option; **n1…nn** one fix for each difference found, as cards of their own.
- **Done:** 2027-01-01 (#1114), for 25 variants and 54 sets of rules. It found one fault, in Spider: BF-01. The late game is compared mostly under the default rules, along known wins.
- **Acceptance:** every variant with `has_model` and every rule option is walked; the suite time grows by at most 10 %
  (measured as P7-54 did); the check is shown to fail once on a model with one move removed.

### O-203 — Analysis: split the application out of `oxysol-tui` (DRAFT)

- **Owner:** Large (analysis and the design only, no cargo)
- **Priority:** P4. Architecture review 2026-12-18. DRAFT until the owner decides; a change of the contract in
  `architecture.md`.
- **Depends on:** O-199, O-200, P9-39
- **Files:** `docs/tech/app-split.md` (new)
- **Problem:** `oxysol-tui` has about 110 000 lines (51 000 outside the tests), more than all other crates together. Besides
  rendering, layout and input it holds the settings, the `Storage`, `Audio`, `Clipboard` and `Exporter` contracts, the
  events and the achievement counters, the queue policy of the solver, the export and the celebrations: the application
  logic, not only the interface. Every change rebuilds the largest crate, and the boundary "the TUI renders and turns input
  into commands" (`AGENTS.md`) holds only by convention.
- **Scope:**
  1. A table of the top-level modules of `oxysol-tui` with their lines, what they depend on, and whether they belong to the
     application (state, rules of the interface flow, contracts) or to the terminal (Ratatui, layout, widgets, themes,
     input mapping).
  2. A proposal for a crate `oxysol-app` between `oxysol` and `oxysol-tui`, or a reason against it: the new dependency
     direction, where `App`, `Settings`, the events and the solver queries go, and what stays generic.
  3. The measured gain: the build time of a change in a widget and in the application, before and in an estimate after.
  4. The PRs it would take, in order, each leaving a working program, for a decision of the owner; the moves are their own
     cards.
- **Pull requests:** **a** the analysis; **n1…nn** the moves, as cards of their own after the owner's decision.
- **Acceptance:** each module is in the table; the proposal names a real place in the code for each boundary it draws;
  nothing is proposed only because a book says so.

### O-204 — What the clean-code review of 0.8 left

- **Owner:** Small
- **Priority:** P4. Found in the reviews of P8-14 to P8-16 (2026-12-19).
- **Depends on:** P8-17
- **Files:** `xtask/src/curated_seeds/render.rs`, `crates/core/src/curated/table.rs` (generated), `crates/core/src/notation/tests/**`,
  `crates/core/src/{rng.rs,solver_models/hash.rs}`, `crates/tui/src/game_ui/variant_ui.rs`, `locales/*/board.toml`, `locales/*/*.toml`
  (the duplicate keys), `docs/tech/architecture/**`, tests
- **Scope:**
  - The generated header of the curated table names no decision ID; the renderer writes the reason in words and the table
    is generated again.
  - The notation tests name no card ID.
  - One SplitMix64 step serves the deck and the solver hash.
  - The Yukon family's goal key is named for Yukon, not `board.guide.goal.freecell`, in every locale.
  - The 97 localization keys outside settings and i18n that hold the same text as another key (listed in PR #724) become
    one key each where they mean the same thing; keys that only look alike stay.
  - `architecture.md` says how a move entry that is not possible looks, as the code draws it, instead of "dimmed".
  - From the final review of 0.8 (P8-02): `midly` goes from `xtask/Cargo.toml`, with its places in `packages.md` and `tests/architecture/rules.rs`;
    `HintProfile::Step`, which no game uses, goes with its `allow`; about 50 comments, nearly all in `crates/`, still name card or decision IDs (counted again after P8-17), and a lint keeps
    new ones out; `screens/board/moves.rs` asks `Session::probe` for the two refusals it now decides itself.
  - From the review of the defaults (#894): two windows that opened a settings file of an older version overwrite each other's change of a value that the file did not
    name (`src/storage/settings_{read,merge}.rs`); the test `startup_summary_logs_audio_…` depends on which log test ran before it.
- **Pull requests (estimate):** **a** the core and `xtask`; **b** the duplicate texts; **c** the comments and their lint; **d** the two
  windows that overwrite each other's settings, on its own because it changes what is saved (owner, 2026-12-29).
- **State on 2026-12-31:** done. a (#1053), d (#1061), most of b and c (#1083 to #1086), and the last part (#1101, #1103, #1104, #1107, #1108): a lint against card and decision IDs in Rust comments;
  47 of the 52 repeated key literals joined, while the 5 in `overlay/help/site_keys.rs` stay on purpose, so that Help does not depend on the screens; a test helper `run_with_stdin` that no longer fails
  on a closed pipe; and a goal key of its own for the Yukon family.
- **Acceptance:** all tests pass unchanged; `locale-diff` clean; the curated table is byte-identical apart from its
  header.

## Player and menu music (2026-12-23)

Decision T-109. Order: O-206 → O-207, since both change how the time of a piece is counted; O-205 and O-208 stand on their
own. A card with parts is one pull request per part, unless two parts are small. The rules of `AGENTS.md` for
keys, mouse, colour and ASCII hold for each new control, and each shows its keys as P9-81 does.

### O-205 — Equalizer

- **Owner:** Medium (a), Small (b)
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-81, O-229
- **Files:** `crates/audio/src/**`, `src/audio/**`, `crates/tui/src/{audio,settings}/**`,
  `crates/tui/src/widgets/overlay/player_window/**`, `locales/*/settings.toml`, `docs/tech/architecture/**`, tests
- **Problem:** the player can choose between two timbres and a level, but cannot make the music darker, brighter or deeper.
- **Scope:**
  - **a — Engine:** five bands from bass to treble, −12 to +12 dB each, on music and win pieces, not on the short effects. All bands
    at 0 leave the signal as it is, sample for sample. A change is gradual, without a click, and boosted bands cannot
    overload the output.
  - **b — Interface:** a row Equalizer in the player window with the presets Flat (the default), Bass, Treble and Soft, and Custom,
    which opens the five sliders. The setting is saved and holds for the whole game, as Timbre does. A change is heard at once and
    does not start the piece again.
- **Out of scope:** moving bars that show the sound; an equalizer per genre.
- **Acceptance:** engine tests for each band with a sine inside and outside it, for the unchanged signal at 0, for the limit and for a
  change while a piece plays; the cost per audio block is measured and in the PR; an old save loads as Flat; every
  control works by key and by mouse; the window still fits at 100 × 30.

### O-206 — Move inside a piece with Left and Right

- **Owner:** Medium (a), Small (b)
- **Priority:** P3. Owner request 2026-12-23. P9-30 had left it out.
- **Depends on:** P9-81
- **Files:** `crates/audio/src/{engine,player}.rs`, `crates/audio/src/{engine,player}/**`, `src/audio/**`, `crates/tui/src/audio/**`,
  `crates/tui/src/app/player.rs`, `crates/tui/src/widgets/overlay/player_window/**`, `locales/*/settings.toml`,
  `docs/tech/architecture/**`, tests
- **Scope:**
  - **a — Engine:** a command that moves the playing piece of the window to a place. `Synth::start_at` already starts at a sample; notes
    that began before the place and still sound there must be heard too, or a long pad is missing until its next note.
  - **b — Interface:** a progress bar beside the time. Left and Right move 5 seconds back and on while the focus is on the list or on the
    bar; on Timbre, Sound and the buttons they keep their present meaning. A click or a drag on the bar goes to that place.
    The key line names the keys. Before the start it stops at 0:00; past the end the piece ends as if it had played to its end.
- **Out of scope:** moving inside the music of the game outside the window.
- **Pull requests (done):** **a** the engine (#1028); **b** the interface (#1032).
- **Changed by the owner (2026-12-30):** the bar stands in a row of its own, Position, under Maximum volume, and not beside the time: beside the time it made the window
  up to 17 columns wider. A click or a drag moves in steps of 5 % of the piece.
- **Acceptance:** engine tests for the start, the middle, the end and a held note; interface tests by key, click and drag, with nothing
  playing, and with a key held down; no click at the jump.

### O-207 — Speed of a piece on a slider

- **Owner:** Medium
- **Priority:** P4. Owner request 2026-12-23.
- **Depends on:** O-206
- **Files:** `crates/music/src/**`, `crates/audio/src/**`, `src/audio/**`, `crates/tui/src/audio/**`,
  `crates/tui/src/widgets/overlay/player_window/**`, `locales/*/settings.toml`, `docs/tech/architecture/**`, tests
- **Scope:** a row Speed in the player window, a slider from 50 % to 150 % in steps of 5 %, 100 % at the start. The pitch stays: the
  synthesizer plays the notes of a piece, so the time between them changes and not the sound. The change takes effect at once and
  keeps the place. It holds for the window only: it is not saved, and the music of the game always plays at 100 %. The time and
  the length shown are those of the piece at 100 %, so that the progress bar keeps its places.
- **Acceptance:** the pitch of a tone is the same at 50, 100 and 150 %; the length at 50 % is double; at 100 % the output is sample for sample
  as before; a change in the middle keeps the place; closing the window brings back 100 %; by key and by mouse.

### O-208 — Four pieces for the main menu

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-83 (the menu draws its piece by genre)
- **Files:** `assets/audio/music/menu_*.{mst,mid}`, `assets/audio/manifest.toml`
- **Problem:** P9-83 lets the menu draw a piece from the genres that are on, but only the holiday genre has pieces of its own there. Whoever
  leaves that genre off still hears only "First Deal".
- **Scope:** one piece for each of the other genres, one pull request each.
  Each piece carries the tag of its genre in the manifest, so the menu draws it only while that genre is on. The rules of "Every
  piece" (`phase-07.md`) hold, and each may be calmer than a piece for the game: it stands behind reading and choosing.
- **Pull requests (done):** **a** Electro, "Standby" (#1022); **b** Calm, "Still in the Box" (#1023); **c** Jazz, "Before the Doors Open" (#1024); **d** Pop,
  "Pull Up a Chair" (#1025). The owner heard samples of all four, and a second round of them, before the full pieces were written.
- **Acceptance:** with only one of the four genres on, the menu plays the piece of that genre (a test for each); `mst check` passes; each sheet is
  reviewed before it is built; WAV files in both timbres for the owner; the PR states the size change.

## Ready for another terminal (2026-12-23)

Owner request 2026-12-23. Three cards that each make the code simpler to test or to build by itself, and that together take away the
largest obstacles of a build for the browser. Such a build is no part of this phase: no canvas, no worker, no browser storage and
no check for wasm in CI. Order: O-211 → O-212; O-210 on its own. The numbers below were counted on 2026-12-24.

### O-210 — The time comes from one place

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-48
- **Files:** `crates/tui/src/clock.rs`, `crates/tui/src/app/build.rs`, `crates/tui/src/screens/board/state.rs`, the other files of
  `crates/tui/src/**` that import `std::time::Instant`, `tests/architecture/**`, `docs/tech/architecture/tui.md`
- **Problem:** `clock.rs` has the trait `Clock`, and `terminal::step` gives its time to the application. Two places still read the system
  clock by themselves: `App` when it is built (`now` in `app/build.rs`) and the board when it is opened (`work_now` in
  `screens/board/state.rs`). A test with a virtual clock therefore starts with a real time, and `std::time::Instant` stops the
  program with a panic in a browser. About 20 production files name that type directly.
- **Scope:**
  - `App` and the board get the current time from their caller, as every input does already.
  - `Instant` is named in `clock.rs` only, and the other production files of the crate import it from there, so that it can be exchanged in
    one line.
  - An architecture test forbids `std::time::Instant`, `Instant::now` and `SystemTime` in the production code of `oxysol-tui` outside
    `clock.rs`.
- **Out of scope:** another type of clock; `src/`, which owns the system and may read its clock.
- **Acceptance:** the new test fails on a file with `Instant::now()` and passes on the code; a test builds `App` with a virtual clock and finds
  exactly that time in the application and on a new board; the frames of the scenarios are identical.

### O-211 — Key and mouse types of our own

- **Owner:** Medium (a), Small (b and later)
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-48; it runs while no other card of `oxysol-tui` is open, because it touches most files
- **Files:** `crates/tui/src/input/**` (the new types), `crates/tui/src/terminal.rs`, `crates/tui/src/lib.rs`, every file that imports
  `ratatui::crossterm` or `oxysol_tui::crossterm` in `crates/tui/src/**`, `src/dev_bridge/**`, `xtask/src/{screenshots,site_pages}/**` and
  `tests/**`, `docs/tech/architecture/tui.md`
- **Problem:** `Input` carries the event types of Crossterm, so 57 production files and about 180 test files of `oxysol-tui` depend on the library that
  drives the real terminal, and `lib.rs` hands it on to every caller. Crossterm 0.29 has its terminal functions only for Unix
  and Windows, so nothing with these types builds for another target.
- **Scope:** several pull requests, each leaving a working program.
  - **a — The types:** `KeyCode`, `KeyEvent`, `KeyEventKind`, `KeyModifiers`, `MouseEvent`, `MouseEventKind` and `MouseButton` in a module of `input`, with the names
    and only the variants the game uses, so that the rest is an exchange of imports. `terminal::translate` is the only place that turns an
    event of Crossterm into ours; an event the game does not know becomes the same input as today. `Input` changes to the new types.
  - **b and later — The exchange** of the imports, split by folder where `a` allows it, and at the end the public
    `oxysol_tui::crossterm` goes.
  - An architecture test allows the word `crossterm` in `oxysol-tui` only in `terminal.rs` and its tests.
- **Out of scope:** new keys, another key table, a change of what a key does.
- **Acceptance:** tests of `translate` for every key, modifier, button and wheel direction in the key table, and for an unknown key; the
  help and the key table are unchanged; the frames of the scenarios are identical; the dev bridge takes the same names of keys as before; a
  try on a real terminal on Windows with keyboard, mouse, drag and wheel is in the report.

### O-212 — The real terminal behind a Cargo feature

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** O-211
- **Files:** `crates/tui/src/terminal.rs`, `crates/tui/src/terminal/**`, `crates/tui/src/lib.rs`, `Cargo.toml`, `crates/tui/Cargo.toml`,
  `dev/snapshot/Cargo.toml`, `xtask/src/check/**` (one more build), `docs/tech/architecture/{tui,tooling}.md`, tests
- **Problem:** `terminal.rs` holds two things: the loop that every driver needs (`step`, `drive`) and the real terminal (`TerminalGuard`, `read_input`,
  `run`, `restore_terminal`, `TuiError`). Who only wants to draw into a buffer, as the pictures and the headless tests do, builds
  Crossterm as well.
- **Scope:**
  - Two modules: the loop, always there, and the real terminal, only with the new feature `terminal` of `oxysol-tui`. `oxysol` switches it
    on; it is not a default feature.
  - `ratatui` comes without its default features, with the ones the project uses named, and its Crossterm backend only through the
    feature `terminal`. The pull request lists which default features were dropped and why nothing misses them.
  - `cargo xtask check` also builds `oxysol-tui` without the feature, so that it cannot rot.
- **Out of scope:** a second backend; a build for wasm.
- **Acceptance:** `cargo tree -p oxysol-tui --no-default-features -e normal` shows no Crossterm; all tests pass; the size and the start of the released
  program do not change by more than the noise; a panic still gives the terminal back.

## Readability and look of the interface (2026-12-25)

Owner decision 2026-12-25. Before the 0.8 release two independent reviews judged about 1100 pictures of the game for readability,
hierarchy, consistency, guidance and use of space. The plain faults were fixed in P8-01; what changes the look is here. The cards cover the
board, and just as much the settings, the player and every other window and screen. The section is open: the owner adds more cards.

Order: O-213 to O-216 on their own. O-217 sets the rules for key lines, buttons and headings, so it comes before O-219 to O-223, which
apply them screen by screen. The settings screen itself (once O-218 and O-227) is rebuilt in phase 9 with P8-02.

Rules for each card of this section:

- The pull request shows pictures before and after, at 100 × 30 and 200 × 60, in Dark, Light and High contrast. The owner agrees to
  the look of O-213, O-214 and O-217 before the code is finished.
- Unicode and ASCII, 16 colors, the color-vision modes and low vision stay readable; no information is carried by color alone.
- Everything fits at 100 × 30 in all sixteen languages, and every action keeps its key and its mouse target.
- The pictures of the site are made again once, after the last card of the section.

### O-213 — Suits that are told apart at a glance

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** P9-75
- **Files:** `crates/tui/src/widgets/card/art.rs`, `crates/tui/src/widgets/card/art/**`, `crates/tui/src/widgets/card/tests/**`
- **Problem:** in the middle of a medium card the club looks like the letter A, the diamond like a cross, and the spade like a cross with
  a broad base. TriPeaks at 100 × 30, the win scenes and the preview of the settings show it best. On large cards the spade looks
  like a fir tree. Only the signs in the corners are clear.
- **Scope:** new drawings of the four suits for the medium card, and of the spade for the large card: three lobes on the club, a
  pointed diamond with slanted sides, a round spade on a narrow stem. Each size in Unicode and in ASCII. The other card styles are looked
  at in the same sizes and changed only where a suit cannot be recognised.
- **Acceptance:** two people or models that do not know the card name every suit of every size from a picture without the corners; no
  card changes its size.

### O-214 — The focused card keeps its white face

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/card/{frame,face,paint}.rs`, `crates/tui/src/widgets/aura.rs`, `crates/tui/src/theme/**`, tests,
  `docs/tech/architecture/tui.md`
- **Problem:** the frame of a focused, carried or hinted card is drawn on a dark ground, except behind the two corner signs. The card
  looks torn, on the board and in the preview of the settings. The Light theme keeps the paper white and looks clean.
- **Scope:** the paper of the card goes on behind its frame in every theme; the frame, its marks and the aura say that the card is focused,
  carried or a target. The three states stay different from each other without color.
- **Also:** an empty pile with the focus looks like a blank card; it gets the frame only, without a filled face.
- **Pull request (done):** #979
- **Acceptance:** the contrast of the frame against the paper is tested for every theme and depth; the three states can be told apart in
  the monochrome mode and in ASCII; the owner agreed to the pictures.

### O-215 — One face-down card has its number too

- **Owner:** Small
- **Priority:** P3
- **Depends on:** —
- **Files:** `crates/tui/src/layout/**`, `crates/tui/src/widgets/card/rows.rs`, tests, `docs/tech/architecture/tui.md`
- **Problem:** at 100 × 30 the columns of Klondike and Yukon show `x2` to `x6` on their face-down cards, and the column with one
  face-down card shows an empty strip that looks like a drawing fault.
- **Scope:** a column that starts with one face-down card in a single row shows `x1`, like its neighbours. Where face-down cards are drawn
  one by one nothing changes.
- **Acceptance:** tests for one, two and no face-down card at each card size; the fan of no column moves.

### O-216 — A message is shown once

- **Owner:** Small
- **Priority:** P3
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/{latest,controls}.rs`, `crates/tui/src/widgets/overlay/no_moves.rs`, `locales/*/menu.toml`,
  `locales/*/board.toml`, tests, `docs/tech/architecture/tui.md`
- **Scope:**
  - A new achievement stands in the message at the bottom and in the corner at the same time: the corner waits until the message is gone.
  - Under the window "No moves left" the row still says `Cards moved.` as a success: the message goes when the window opens.
  - "Games you have played in this game" on the page of the played seeds: a clear sentence, for example "Deals you have played".
  - The sign for "winnable" is `√`, which reads as a root sign. Look for a better sign that the consoles of Windows can draw; if there is none,
    the sign stays and the pull request says why.
- **Pull request (done):** #982. The better sign `✓` is drawn only where the font of the game is in use; elsewhere `√` stays, because the consoles of Windows draw it.
- **Acceptance:** a test for each point; the texts in all sixteen languages.

### O-217 — One style of key lines, buttons and headings

- **Owner:** Medium (the rules and the shared widget), Small (the screens)
- **Priority:** P2
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/footer.rs`, `crates/tui/src/widgets/overlay/**`, `crates/tui/src/screens/**`, `locales/**`, tests,
  `docs/tech/architecture/tui.md`
- **Problem:** the reviews counted seven forms of the key line (`Enter Change`, `Tab: tab`, `Tab: Next field`, with commas, with bars, all
  grey, half colored), three of buttons (`[ Yes ]`, `► Close [Esc] ◄`, `Stop [p]`) and eight of headings. Some keys stand twice, as in
  `Esc: close` right above `Close [Esc]`. Restart is `[R]` in one window and `Shift+R` in another.
- **Scope:** three pull requests.
  - **a — Rules:** one form each for a key with its label, a button, a button with the focus, the title of a screen, of a window and of a section,
    written down in `tui.md`, with pictures for the owner. The `Do:` row of the board may stay as it is.
  - **b — Windows:** quick options, possible moves, player, help, how to play, guide, pause, questions, the end of a game.
  - **c — Screens:** menu, game list, seed pages, settings with all five tabs, statistics, achievements.
  - A key that a button names is not repeated in the key line, and a key has one spelling everywhere. Keys that do nothing now are left
    out, such as scrolling where everything is in view.
- **Also:** a page with an empty list, such as levels of a game without chosen deals, does not offer `Enter Play`.
- **Pull requests (done):** **a** the rules and the shared widget (#976); **b** the windows (#981, #983); **c** the screens (#993, #994, #996).
- **Accepted by the owner (2026-12-30):** at 100 columns the row of a changed volume names `Enter: Change` without `Left/Right`; the arrows around the value show the other two keys.
- **Acceptance:** all key lines and buttons are drawn by the shared widget, and a test says so; every key named works on that screen;
  nothing loses its mouse target.

### O-219 — Player window: what plays, what is allowed, what Enter does

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-217; before O-205 to O-207 or after them, not beside them
- **Files:** `crates/tui/src/widgets/overlay/player_window/**`, `crates/tui/src/app/player.rs`, `locales/*/settings.toml`, tests,
  `docs/tech/architecture/tui.md`
- **Problem:** the piece that plays has the sign `■`, which means stop, the column Allowed says Off for it, and the key line still offers
  `Enter: Play`. The player has to guess whether it plays.
- **Scope:** a sign that means "plays now"; Enter says what it does on the piece that plays; the column says in words what it is about (whether the
  game may choose this piece by itself), and why it is Off when music as a whole is off. The title of the settings does not look out above the
  window.
- **Pull request (done):** #1020
- **Acceptance:** tests for a piece that plays, one that is stopped and one that is not allowed; by key and by mouse; fits in all languages.

### O-220 — Help, guide, possible moves, quick options and pause: air and useful content

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-217
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/widgets/guide/**`, `crates/tui/src/widgets/moves/**`, `locales/**`, tests,
  `docs/tech/architecture/tui.md`
- **Scope:**
  - All windows have the same inner margin. The keys page of the help touches the frame today; in French it has no free column at the
    default size, so its columns need a new division first.
  - A free row before each heading of the keys page, where there is room.
  - Help opened from the menu names no key of a game and leaves half of the window empty: it also shows the main keys of a game.
  - Command line: a heading does not stand alone at the end of a page.
  - The legend of the guide shows the signs of focus and of a picked card as the board draws them.
  - Possible moves: one sign in front of the focused row, not two.
- **Pull requests (estimate):** **a** help and guide; **b** possible moves, quick options and pause.
- **Acceptance:** pictures of every window at both sizes; the pages that do not scroll today do not scroll after it.

### O-221 — The win window celebrates first

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-217
- **Files:** `crates/tui/src/widgets/overlay/{win,win_layout,win_sound,win_controls}.rs`, `crates/tui/src/widgets/overlay/win_controls/**`,
  `locales/**`, tests, `docs/tech/architecture/tui.md`
- **Problem:** under the scene stand five rows of controls: a volume bar, two ways to mute, Skip, a key line and three buttons. Skip and
  Esc stand there twice. They take the eye from the scene and from New game.
- **Scope:** the scene, then the result, then the three buttons. The sound controls take one quiet row. Skip is shown once, and only while there
  is something to skip. Cards that look out under the window are covered or the window stands elsewhere.
- **Also:** Left and Right stay among the three buttons instead of running into the slider; the buttons have keys (`n`, `r`, `m`); after `Esc` the result can be
  opened again from the won board.
- **Acceptance:** each control still works by key and by mouse; all scenes at both sizes; the owner sees the pictures.

### O-222 — Statistics, titles and large windows

- **Owner:** Small
- **Priority:** P4
- **Depends on:** O-217
- **Files:** `crates/tui/src/screens/{stats,achievements}.rs`, `crates/tui/src/screens/{stats,achievements,main_menu}/**`, tests,
  `docs/tech/architecture/tui.md`
- **Scope:**
  - Statistics with a short history: the legend and the buttons follow the table, instead of an empty half between them.
  - Titles stand on the first row on some screens and in the middle on others, and on the seed pages they move from page to page: one rule.
  - On a large window the menu, the seed pages and the statistics leave most of the screen empty: a wider table, a summary per game, or
    content in the middle, whatever is simplest.
  - `Played 1` above `Game 1 of 2`: say that a game in progress is not counted.
- **Done:** statistics and achievements (#1059); the menu and the seed pages on large windows, and one rule for the titles (#1082).
- **Acceptance:** pictures at 100 × 30, 130 × 40 and 200 × 60.

### O-223 — Main menu, language list and game list

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-217
- **Files:** `crates/tui/src/screens/{main_menu,game_select}/**`, `crates/tui/src/screens/game_select.rs`,
  `crates/tui/src/widgets/language_picker/**`, `locales/**`, tests, `docs/tech/architecture/tui.md`
- **Scope:**
  - Language list: white stripes of a flag vanish on the white ground of the Light theme, so flags get an edge or a ground of their own; the
    selector does not show three arrows while its list is open; the key line also names the keys that move and choose.
  - Main menu: the player sees how to reach Yes and Not now of the low-vision offer by key, and the offer is not made when the theme is
    High contrast already.
  - Game list: a free row between the search and the first family; the dot of a game that is no favorite goes; On and Off do not look like a
    button; undo and winnable deals are explained once, not three times. On a large window the list may use two columns.
  - The bar of the chosen entry is as wide as the list in the menu and on the seed pages.
- **Pull requests (estimate):** **a** the language list; **b** the main menu; **c** the game list.
- **Acceptance:** the flags of all sixteen languages in every theme; the game list shows no fewer games at 100 × 30 than today.

### O-226 — Settings in the other fifteen languages: faults and small corrections

- **Owner:** Small (one task for each language)
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** the new arrangement of the settings tabs made with P8-02
- **Files:** `locales/*/settings.toml`, the glossaries when a term changes
- **Problem:** the settings are redesigned and checked with the English texts only.
- **Scope:** every tab, the quick options, the player window and the questions of the settings are looked at in each language on real screens:
  cut or wrapped texts, a wrong or unclear word, a name that differs between two screens, the wrong form of address. Faults of the
  layout that show in one language only are fixed for all.
- **Pull requests:** Polish alone, then four packages by the owner's wish of 2026-12-28: German, Dutch and Swedish; Spanish, Portuguese, French and
  Italian; Czech, Ukrainian and Romanian; Japanese, Chinese, Turkish and Indonesian. All are done. What they found outside the settings is O-287.
- **Acceptance:** pictures of every tab at 100 × 30 in each language, looked at; the tests for text widths pass; a list of what was changed.

## Comfort of playing (2026-12-26)

From two reviews of the whole game without its settings, by Opus and Neon. The faults that both confirmed are repaired in phase 9 (P8-02).

### O-259 — Fewer keys for a move in Golf, TriPeaks, Pyramid, FreeCell and La Belle Lucie

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/**`, `crates/tui/src/board_entries/**`, `crates/tui/src/widgets/guide/{keys,tests}.rs`, `crates/tui/src/game_ui/pages/{controls,data}.rs`, `locales/**`, `tests/e2e/{golf,tripeaks}.rs`, `docs/site/src/**`, `docs/tech/architecture/tui.md`
- **Problem:** Golf and TriPeaks ask for a target although the waste is the only one. In Pyramid Up and Down skip every other row. In FreeCell it takes up to
  seven Up to reach a free cell, and Home and End do nothing on the board although the help names them.
- **Scope:**
  - Golf and TriPeaks: `Enter` or one click plays the card, as a lone king already goes in Pyramid.
  - Pyramid: Up and Down go row by row, and after a removal the focus goes to a free card.
  - ~~Home and End go to the first and last pile~~ (already done by P10-01 as the ends of the row); ~~Tab goes between the groups of piles (columns, cells or stock, foundations)~~ (owner, 2027-01-02: PgUp and Shift+Up already reach the free cells at once).
  - La Belle Lucie: `s` deals again, as in every other game; `Shift+D` stays.
  - TriPeaks: Up and Down go row by row, matching Pyramid.
- **Pull requests (estimate):** **a** Golf and TriPeaks; **b** Pyramid; **c** La Belle Lucie `s`; **d** TriPeaks row by row.
- **Acceptance:** a test of the number of keys for each case; every pile can still be reached by arrows; the keys page and the guide say the same.

### O-260 — Carrying a card and the hint lead to the target

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/**`, `crates/tui/src/board_entries/**`, `locales/**`, tests, `docs/tech/architecture/tui.md`
- **Problem:** while a card is carried, arrows and Tab visit every pile. The hint names only the target, leaves the focus where it was, and shows the same move
  again on the next press.
- **Scope:** while carrying, Left, Right and Tab go from target to target by default, with a Gameplay setting (`CarryNavigation`: **Legal targets only**, default, or **Every pile** for the earlier behaviour, T-133). The hint says from where to where, puts the focus on the card, and a further `h`
  shows the next good move until a move is made. Messages after a move, a quick move and an undo say what moved and where to.
- **Pull requests (estimate):** **a** from target to target; **b** the hint; **c** the messages.
- **Acceptance:** a carried card reaches any target with one key per target; the hint followed by `Enter` picks the hinted card up in every game.

### O-261 — Windows, questions and the way out behave alike

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-217
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/screens/{board,main_menu}/**`, `crates/tui/src/board_entries/**`, `locales/**`, tests, `docs/tech/architecture/tui.md`
- **Problem:** some windows close with their own key, some do not; a click outside closes only the language list. `y` and `n` do not answer a question. `Esc` leaves
  the game right after a refused pick, and in the menu one Up and one Right change the language of everything.
- **Scope:**
  - The key that opens a window closes it; a click outside closes every window that asks nothing. `y` and `n` answer every question.
  - Pause also has a Menu button.
  - An `Esc` that follows at once on "put back" is ignored; going back to a game restores the focus.
  - The language changes only with `Enter` or a click.
  - The `Do:` row at 100 × 30 names undo and hint before options and pause, and the arrows on the first deal.
  - The `Do:` row names `g` for the guide whenever the guide panel is hidden, at 130 × 40 and wider too.
  - The buttons of the questions, of the pause and of the search show their keys, so that a player learns them (owner, 2026-12-29).
- **Pull requests (estimate):** **a** closing, `y` and `n`, Pause; **b** `Esc`, the language and the `Do:` row.
- **Acceptance:** one test goes through all windows and questions; no way out disappears; the row fits in all sixteen languages.

### O-262 — Find a game, type a seed, share a deal

- **Owner:** Small
- **Priority:** P3
- **Depends on:** —
- **Files:** `crates/tui/src/screens/{game_select,main_menu,stats}/**`, `crates/tui/src/export.rs`, `src/**`, `locales/**`, tests, `docs/tech/architecture/{tui,application}.md`
- **Problem:** during a search `f` is typed as a letter, and the search stays after a start. A seed can be corrected only from its end. `c` copies the number
  without the game, the export does not say where its file is, and played deals of a level have no mark.
- **Scope:** a favorite can be set from the search by key; the search is empty after a start. The seed field has a caret (Left, Right, Home, End, Delete) and takes
  digits only. The copy holds game and seed, and the seed field accepts it. The export shows the folder. Levels mark played and won deals.
- **Pull requests:** **a** the search and the seed field (done, #1035); **b** the copy and the paste (done, #1066); **c** the export and the marks (done, #1067).
- **Accepted by the owner (2026-12-30):** `Ctrl+F` sets a favorite from the search. The terminal inside VS Code keeps that key for its own search.
- **Acceptance:** each part by key and by mouse; a copied deal pasted into the seed field starts the same deal; paths show no more than the player needs.

**Done on 2026-12-30** (#1035, #1066, #1067). The copied line is `<variant key> <seed>`, without the game options (owner, 2026-12-30): the line stays short, and the
deal is played by the options of the player who pastes it.

### O-263 — Player and possible moves within reach, and a fair clock

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-210 (for the clock)
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/widgets/moves/**`, `crates/tui/src/app/**`, `locales/**`, tests, `docs/tech/architecture/tui.md`
- **Problem:** the music player opens only from the settings. At 130 columns the docked possible moves cannot be reached by key. An hour away from the
  keyboard counts as playing time.
- **Scope:** quick options open the player; the docked possible moves take the focus in the way of the docked help; the game pauses after some minutes without
  any input, and the minutes without input do not count.
- **Pull requests (estimate):** **a** the player and the possible moves; **b** the clock.
- **Acceptance:** tests with a set clock; a solver that is thinking is no input; nothing pauses during an animation.

### O-264 — One unfinished deal for each game

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-224
- **Files:** `src/persistence/**`, `crates/tui/src/{app,storage}/**`, `crates/tui/src/screens/{main_menu,game_select}/**`, `locales/**`, tests, `docs/tech/architecture/**`
- **Problem:** there is one save for all games, so a look at another game costs the running one. Since 0.8 the game at least asks first.
- **Scope:** each game keeps its own unfinished deal. The menu resumes the last one, and the game list marks the games with a deal that waits. The question
  comes only when the same game is dealt anew.
- **Pull requests (estimate):** **a** the storage; **b** the menu and the game list.
- **Acceptance:** an old save is taken over; two games stopped in turn both come back with cards, time and moves; the streak counts as before.

### P10-01 — Moving on the board: from row to row at once

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-26.
- **Depends on:** O-283
- **Decision:** T-115
- **Files:** `crates/tui/src/input/table.rs`, `crates/tui/src/input/table/bindings.rs`, `crates/tui/src/action/**`, `crates/tui/src/screens/board/**`, `locales/*/`, `docs/tech/architecture/tui.md`, the wiki pages of the keys, tests
- **Problem:** the way from a deep card of a column to the piles above leads through every card, and at the end of a row the arrows go nowhere.
- **Scope:**
  - `Shift+Up` and `Shift+Down`, and also `PgUp` and `PgDn` because some terminals do not pass on Shift with an arrow, go straight to the row of piles above or below.
    Coming back leads to the same column.
  - `Left` on the first pile of a row goes to the last pile of the same row, and `Right` on the last one to the first.
  - `Home` and `End` go to the first and the last pile of the row.
  - `PgUp`, `PgDn`, `Home` and `End` already move in lists and windows. The board gets its own entries in the key table with their own words in the help, so no text
    speaks of a page where a row is meant.
  - `Up`, `Down`, `-`, `+` and `a` stay as they are: `Down` on the last card takes the whole run, `a` is the quick move.
- **Acceptance:** a test over every variant for each new key, also with a card in hand, with the moves panel open and in Pyramid, TriPeaks and Golf, whose piles are not in two
  plain rows; the key help and the generated pages of the keys name the keys; the four keys do nothing new in lists.

### P10-02 — Settings: PgUp and PgDn go from section to section

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** the settings part of P8-02
- **Decision:** T-115
- **Files:** `crates/tui/src/screens/settings/**`, `docs/tech/architecture/tui.md`, tests
- **Problem:** a tab usually fits on the screen as a whole, so a page is the whole list and `PgUp` and `PgDn` do the same as `Home` and `End`.
- **Scope:** `PgDn` goes to the first row of the next section, `PgUp` to the first row of this section and then of the one before. `Home` and `End` go to the ends of the
  list. A group without a heading, set off by an empty line, counts as a section. Other lists keep moving by a page.
- **Acceptance:** tests on a tab that fits and on one that scrolls; at the last section `PgDn` goes to the last row, so no key is dead.

### P10-03 — A card dropped in a wrong place: goes back or stays in hand

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** P10-01 (the same files of the board)
- **Decision:** T-115
- **Files:** `crates/tui/src/settings/**`, `crates/tui/src/screens/{board,settings}/**`, `locales/*/settings.toml`, `docs/tech/architecture/tui.md`, tests
- **Scope:** a row in Settings `Gameplay`: after a drag that ends where the card may not lie, the card **goes back** (the default) or **stays in hand**, ready for a click on
  another pile. Moves by key do not change.
- **Pull request (done):** #972
- **Acceptance:** both values tested with a drop on a wrong pile and beside every pile; an older settings file reads as the default; the default stands in the one place of T-112.

### P10-04 — The player site shows the icon of the game

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** —
- **Files:** `docs/site/build.js`, `docs/site/site-book.test.js`, `docs/tech/workflow.md`, `assets/icon/README.md`
- **Problem:** the browser tab shows the stock icon of mdBook.
- **Scope:** the build takes the icon from `assets/icon`, so there is one source and no copy in the repository.
- **Acceptance:** a test over the built site finds the icon of the game on every page of every language.

## Seasons (2026-12-26)

### O-230 — Seasons: one switch, first for Winter Holidays

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-210 (the time comes from one place), the new settings of P8-02
- **Decision:** T-116, which changes T-104
- **Files:** `crates/tui/src/{settings,app}/**`, `crates/tui/src/screens/{main_menu,settings}/**`, `src/main.rs`, `locales/*/{menu,settings}.toml`,
  `docs/tech/architecture/**`, tests
- **Problem:** Winter Holidays in full takes 48 key presses on three tabs, and to turn it off the player must remember nine old values.
- **Scope:**
  - A season is data, all of it in one place: its name, first and last day (also over the end of a year), and the list of the settings it
    changes with their values: theme, card back, music genre, win celebration. The two commands, turn on and turn off, only carry out
    this list, so a new season needs an entry and texts, no change of the code.
  - **A tab Seasons in the settings** lists all seasons with their dates and what each of them changes. Every player can have every
    season: a button turns it on or off now, on any day of the year. When a season begins, its row decides: **Ask** (the default),
    **Automatic** (on at its first day, off after its last) or **Off**.
  - **Who is asked**, one choice for all: **Local** (the default: international seasons and those of the language of the game) or **All**.
  - **Quick row for all seasons at once:** all on Automatic, all Off, back to the defaults. The defaults stand in the one place of all
    defaults (T-112). Popular stays the left one of the two middle tabs.
  - **The question to turn a season off comes always** when its last day is over and it is still on, however it was turned on and whatever
    its language; it comes again at the next start until it is answered. Only Automatic turns off by itself, with a message.
  - Example: from 7 December to 6 January the main menu offers Winter Holidays; one key or click turns it on. After 6 January the menu
    offers in the same way to turn it off. Nothing changes without an answer, and "Not now" to turning on holds until the next season.
  - The season lies over the player's own settings and does not overwrite them, so turning it off gives them back; a value that the player
    changes meanwhile stays changed. Two seasons can be on at the same time (O-233).
- **Pull requests:** **a** the data of a season and the switch; **b** the tab Seasons with the quick row; **c** the questions in the
  menu, and Automatic. All are done.
- **Acceptance:** tests with a set clock for the day before, the first, the last and the day after, over the new year and in a leap year; a
  clock that goes back does no harm; on, off and a restart between them give back every earlier value; an old save loads without a season.

### O-232 — A picture font for the seasons: oXySol Symbols

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-26.
- **Depends on:** O-230, O-233 (the list of the seasons and of their pictures)
- **Decision:** T-118, which changes T-16 (code points) and D-06 (fonts)
- **Files:** `assets/cards/**`, `assets/fonts/**`, `xtask/src/fonts/**`, `crates/tui/src/{glyphs,card_style}/**`, `packaging/**`,
  `docs/tech/architecture/**`, tests
- **Built once:** the pictures of every season of O-233 are drawn and built in this card, before the season cards start, so that no season needs a new font
  on the machine of a player. How the fonts reach the player is O-234.
- **Scope:** a second font made of pictures only, in the way of Wingdings: snowman, pumpkin, Christmas tree, fireworks, croissant and the rest of the
  list of O-233, drawn in SVG by this project. A player of Windows Terminal adds it behind a font of their own.
  - The classic console shows one font at a time, so oXySol Mono holds the same pictures at the same code points.
  - `assets/cards/codepoints.toml` has 25 code points left, and a card back takes five: the card first says how many the list needs and, if they are
    too few, which further range of the Private Use Area is free of the usual icon fonts.
  - Unicode and ASCII get a drawing of plain characters, so that a player without the fonts sees the season too.
- **Pull requests:** **a** the code points and the build; **b** the pictures of the international seasons; **c** the pictures of the
  seasons of one language; **d** the drawings in Unicode and ASCII, in `assets/cards/seasons/plain.toml`. All are done, and the owner accepted the
  pictures on 2026-12-28.
- **Acceptance:** `cargo xtask fonts` builds the same files twice; pictures of every new glyph at three font sizes; no code point changes its
  meaning; the licence stands with both fonts; the size change is in the pull request.

### O-233 — The list of seasons, then the list of their pictures

- **Owner:** the owner decides, the orchestrator prepares
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** —
- **Files:** this file, `docs/tech/decisions.md`
- **Scope:** in this order: **a** the seasons (confirmed by the owner 2026-12-26, below); **b** for each season its pictures (proposed below), theme, card
  back, wins and music. The fonts (O-232) start when both are done.
- **Rules of the list:**
  - The days of a season stand in its card, by the rules of T-128.
  - A season is international or of one language, never both, even when it comes from one country. International ones ask everybody.
  - Spooky Season and Día de Muertos are two seasons that can be on together: their music and wins join in the draw, and the theme and the card
    back come from the one that was turned on last. The same rule holds for any two seasons.
  - A second source checks each season of a country before it is drawn, so that a joke does not offend.

| International | Pictures (proposed) |
|---|---|
| Winter Holidays | snowman, Christmas tree, bauble, snowflake, fireworks, present |
| Lunar New Year | lantern, red envelope, dragon, coin |
| Valentine's Day | heart, arrow, rose, letter |
| Carnival | mask, feather, drum, confetti |
| Hanami | cherry blossom, petal, branch, tea cup |
| Easter | bunny, painted egg, chick, basket |
| Midsummer: Midsommar and Noc Kupały | maypole, wreath, bonfire, fern flower |
| Spooky Season | pumpkin, ghost, bat, spider web, witch's hat |
| Día de Muertos | sugar skull, marigold, candle, paper banner |

| Of one language | Season | Pictures (proposed) |
|---|---|---|
| Polish | Croissant Day, Saint Martin in Poznań: charity and sweets | croissant, half a cloak, horseshoe |
| English | Independence Day as a joke without pathos: saucers, not flags; nothing from the film of that name | flying saucer, alien, beam with a cow |
| Spanish | Toreador, a comic one: the bull wins | bull, red cape, fan |
| Dutch | Tulips | tulip, windmill, clog |
| French | Ratatouille: the dish, no rat as a cook | aubergine, tomato, pot |
| Ukrainian | Sunflowers | sunflower, bee, seed |
| Swedish | Cinnamon Bun Day | cinnamon bun, coffee cup |
| German | Oktoberfest | pretzel, mug, gingerbread heart |
| Romanian | Mărțișor | red and white cord, snowdrop |
| Czech | Night of the Witches | witch on a broom, cauldron |
| Chinese | Mid-Autumn | moon cake, full moon, jade rabbit |
| Portuguese (Brazil) | Festa Junina | bunting, straw hat, maize |
| Italian | Ferragosto | ice cream, umbrella, watermelon |
| Turkish | Kites | kite, bow of its tail |
| Indonesian | Batik Day | two batik patterns |
| Japanese | Tanabata, because Hanami is international | bamboo with wishes, star |

- **Order of work:** Winter Holidays (O-235), Carnival (O-242) and Valentine's Day (O-241) in this phase, all others in phase 11 by their first day (`phase-11.md`, T-128). Every season is made in the steps of "Every season"; an international one has twice the music and wins of one of a single language.
- **Done:** the owner confirmed the seasons on 2026-12-26 and their pictures on 2026-12-28.
- **Acceptance:** the owner has confirmed both lists; each season has a card of its own (O-235, O-241 and O-242 here, the others in `phase-11.md`).

### O-234 — The fonts install with the game, and go away again

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** — (oXySol Mono first; oXySol Symbols of O-232 is then one more entry in the list)
- **Files:** `packaging/**`, `build/{install,windows-installer,test-windows-installer}.{ps1,sh}`, `xtask/src/**`, `site/**`, `docs/tech/architecture/tooling.md`, tests
- **Problem:** the Windows installer and the Linux packages install oXySol Mono. The scripts `install.ps1` and `install.sh` do not speak of it, and the
  portable archive has the font only as a file. The Windows uninstaller leaves the font behind.
- **Scope:** one list names the font files; every way to install reads it.
  - **a — Portable archive (done):** a small `fonts.ps1` or `fonts.sh` next to the game installs or removes the fonts for the current user, without administrator
    rights. It says what it will do and asks first.
  - **b — `install.ps1` and `install.sh` (done):** after the game they ask whether to install the fonts too; only Yes does it. They call the script of part a.
  - **c — Installer and packages (done):** they read the same list, with the same choice as today; the uninstaller asks whether to remove the fonts.
  - **d — oXySol Symbols (done):** the second font is an entry of the list, so every way to install brings both. Texts that name only the first one are O-286.
  - A newer version of a font replaces the older one. A font that is in use is reported, not forced.
  - The fonts are built once, by `cargo xtask fonts`, and committed; nothing builds them on the machine of a player.
- **Acceptance:** install, install again, update and remove are tested on Windows and Linux in CI, and on macOS as far as CI allows; a No changes
  nothing; only the files of oXySol are removed; no administrator rights for one user.

### Every season — the steps that all season cards share

Each season has a card of its own, and all of them are made in the same five steps. A card names only what is special to its season. Every step has one goal, and the next one that needs it
starts only when the owner has said yes.

| Step | Goal | What the owner gets | The owner decides | Needs |
|---|---|---|---|---|
| **1 — Idea** | everybody knows what the season is about, and why | two or three directions, then the table of motifs | the direction, then each motif | — |
| **2 — Music** | the season can be heard | a sample of every piece, in both timbres | yes, change or out, piece by piece | 1 |
| **3 — Look** | the season can be seen | pictures of the board in both themes, with the card back | yes or change, for each theme and the back | 1 |
| **4 — Wins** | each win tells a small story of the season | sketches of the frames, then the moving win with its piece | the sketches, before anything is animated | 1 for the sketches, 2 for the animations |
| **5 — Switching on** | the player meets the whole season at once | the season in the game, on one of its days | the release of the season | 2, 3, 4 |

Steps 2 and 3 run side by side. The sketches of step 4 can be shown as soon as the idea stands.

#### Step 1 — Idea

It has two rounds, and nothing is composed or drawn for the game before the second one ends.

**Round one: the direction.** The lead asks the owner the questions below. None is asked empty: each comes with two or three proposals, one of them recommended with a reason.

| Question | Example of an answer |
|---|---|
| What is the season about, in one sentence? | Carnival: two carnivals, a loud one by day and a secret one by night |
| Which two sides or moods does it have? | Carnival: Rio de Janeiro and Venice. They carry the light and the dark theme, the music and the wins |
| How does it sound: which styles, which old melodies, which folk songs? | Valentine's Day: romantic classics and folk songs in the styles of today |
| Which pictures does everybody know, and which small story can each tell in a win? | Valentine's Day: arrow, rose, letter, heart |
| What must it not be? | no copy of an earlier season, no caricature, no heart that looks like the suit |

A proposal for a direction is short: a name, one sentence, two moods, three examples of music, the colors of both themes and an idea for the wins. Earlier seasons are a model for the steps, never for
the ideas.

**Round two: the motifs.** When the direction stands, every motif gets a row in one table, so that it is plain what is accepted and what for:

| Motif | Used for | Why it belongs to the season | Source or origin | State |
|---|---|---|---|---|
| *what it is* | *piece, menu piece, theme, card back or win* | *one sentence* | *custom, old print, author* | *proposed, accepted, changed, out* |

The table has a row for every part that the season needs (see "How much"). A motif that is out stays in the table with the reason, so that nobody proposes it again. Dates and customs are confirmed
by two independent sources.

An old melody is proposed only from the public domain. Every author, also the one of the words, died at least 70 years ago, and an old print that is free in the USA too has been opened and read. Only the
melody is taken, never the words or the work of a later editor. Its origin is named in the document and in the pull request (P9-66). Only the owner allows an exception.

**Result:** `docs/tech/seasons/<season>/preparation.md` with the direction, the table of motifs, the dates and the decisions of the owner. Trial rounds and measurements of samples do not belong in it.

#### Step 2 — Music

1. Samples of all pieces: for the game, for the menu and for the wins. They are not a pull request. The owner listens once to all of them, and only what was not accepted comes back.
2. The genre of the season, off by default, with its name in all languages and the first half of the pieces.
3. The other half and the pieces for the menu. In a season of one language this is one pull request together with the one before. The pieces of the wins are finished in step 4, with the animation they
   belong to.

The full pieces for the game and the menu are made two at a time (owner, 2027-01-02). Opus writes both, one after the other, and a script compares a borrowed melody with its source. Neon reviews the pair, as
often as needed until Neon has nothing left; then the owner listens to both, and only after that the next pair begins. A piece that the owner accepts stays as it is; only the other one comes back. The four
pieces of the wins last about 15 seconds each, together less than one piece for the game, so they are written, reviewed and heard all four at once.

A borrowed melody starts from a score that already exists as text, not from reading a picture (owner, 2027-01-02):

1. Look for a ready score in MusicXML, LilyPond or ABC, for example in the OpenScore Lieder Corpus, the Mutopia Project or Wikipedia. Only one under CC0 or in the public domain is a source; one under another
   license serves for comparison only. The credits still name the old print.
2. Compare its melody with the old print, bar by bar: pitch, rhythm and grace notes. A ready score can have errors or follow another edition.
3. Only what nobody has written down is read from the picture, by eye and the melody alone. Nobody writes a program of our own to recognise notes.

Opus arranges from that score, and a script compares the melody of the sheet with it.

The number in the id of a piece has three digits (T-132). Every piece, our own ones too, gets its entry in `assets/audio/credits.toml` in the same pull request; a borrowed melody names there its original author or its country and the old print. For the full
pieces the rules of "Every piece" (`phase-07.md`) hold, except that a season may use an old melody. Each sheet is reviewed before it is built.

#### Step 3 — Look

One pull request: a light and a dark theme, the card back and the pictures of the season. The back has a variant for each theme, a small and a large drawing, a form in Unicode and in ASCII, and a
`style.toml` that connects it. The pictures are in the fonts and in `assets/cards/seasons/plain.toml` already (O-232); this step corrects them where the idea asks for it. The themes pass the contrast tests of every other theme, and the look is checked in 16 and 256 colors and in the modes for color vision.

#### Step 4 — Wins

First a sketch of the frames of every win: the beginning, the turn and the last picture, in Unicode and ASCII, with one sentence that tells the story. When the owner agrees, the animations are made,
two in one pull request, each with its piece. The tag of the wins differs from the id of the genre. These pull requests follow the last one of step 2, because both write `manifest.toml` and
`credits.toml`. The rules of P9-82 hold: Unicode and ASCII, at most 4 seconds, reduced motion, chosen by Random only while the genre is on.

#### Step 5 — Switching on

The entry in the list of seasons comes last, so that no player sees half a season. With it come the texts in all languages, the test that the season has all its parts and that the switch gives all of it
back, the order beside a season that shares days with it, the site with its pictures, and the change of the size.

#### How much

| | Pieces for the game | For the menu | Wins | Themes | Card back | Pull requests |
|---|---|---|---|---|---|---|
| International | 8 | 2 | 4 | 2 | 1, in both variants | 7: idea 1, music 2, look 1, wins 2, switching on 1 |
| Of one language | 4 | 1 | 2 | 2 | 1, in both variants | 5: one for each step |

A pull request that gets too large for a review may be split; the card then says why.

#### Who does what

| Step | Opus makes | A small model makes, Opus checks | Neon tests |
|---|---|---|---|
| 1 | questions, proposals, motifs | — | sources, rights, holes and contradictions in the plan |
| 2 | samples and sheets | the search for a ready score and its comparison with the old print, the genre in the code, the texts, the credits | sheets, origins, the music settings in the running game |
| 3 | colors and drawings | lists, tests, texts | both themes and the back in the running game, in every glyph and color mode |
| 4 | sketches and animations | texts, settings, tests | one win played to its end in the running game, and the frames of every win in Unicode, ASCII and with reduced motion |
| 5 | the last look at the whole | entry, texts, site | a day before the season, its first and last day, the day after, and a season that shares its days |

Opus creates and Neon tests (T-131). Neon reads the change and also plays the game through the dev bridge; what it finds goes back to Opus. No model can judge the sound: that is for the ear of the owner.
The days are tried with `date` at the start, and the day after with `tick` across midnight.

- **Acceptance of every season card:** a player who did not turn the season on meets nothing of it; the season is added without a change of the code
  of the switch; `mst check` passes; every motif in the table is accepted or out; the owner has agreed to the pictures and the sound.

### O-235 — Season: Winter Holidays, the missing parts

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 7 December – 6 January
- **Pictures:** snowman, Christmas tree, bauble, snowflake, fireworks, present
- **Scope:** every part of a season, made in the steps used before T-131; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Pull requests (done):** the season pictures in the settings and the main menu, with the card back in both variants (#959); the win *The Snowman's Bow* with the *March* from *The Nutcracker*
  (#960); the win *Skaters on the Pond* with Waldteufel's *Les Patineurs* (#962); tests that the season has all its parts and four wins (#963).
- **Acceptance:** as in "Every season".

### O-241 — Season: Valentine's Day

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, O-294
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 7 – 14 February, one week as an exception to the 2 weeks of an international season (owner, 2026-12-31, T-128)
- **Pictures:** heart, arrow, rose, letter
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Special:** the heart of the season must not be mistaken for the suit.
- **Done:** step 1, the idea with its motifs and sources, in `docs/tech/seasons/valentines-day/preparation.md` (#1123); step 3, the themes Rose Garden and Chocolate Box and the card back Love letters (#1127).
  The look went before the music, which takes longer. The owner accepted the titles of all 14 pieces.
- **Under way:** step 2. The genre and the first two pieces, after Schubert's *Ständchen* and Chopin's *Fantaisie-Impromptu*, are accepted by the owner and wait on the branch `feat/O-241-valentine-music`
  for the rest of their half. On that branch `credits.toml` also gets the field `arrangement`, which says that a piece is an arrangement and of what kind; it becomes required when the older pieces have it,
  in a pull request of its own.
- **Open:** six pieces for the game and two for the menu, step 4 with four wins and their pieces, step 5. Further pieces and step 4 start when the owner says so.
- **Acceptance:** as in "Every season".

### O-242 — Season: Carnival

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `docs/site/**`, `docs/tech/architecture/**`, tests
- **Days:** 28 January – 10 February, fixed in 0.9 (owner, 2026-12-31). Both carnivals end on Shrove Tuesday, 9 February in 2027; from P11-01 on the days follow it
- **Pictures:** mask, feather, drum, confetti
- **Scope:** every part of a season, made in the steps used before T-131; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Special:** the first season after Winter Holidays, so it proves that the switch and the steps are general; what does not fit is corrected in "Every season" before the next season starts.
- **Done:** all steps. The pieces, their sources, the themes, the card back, the four wins and the plan of the steps are in `docs/tech/seasons/carnival/preparation.md` (#1071).
  Merged too: more than one season genre (#1072), the themes (#1073), the card back (#1074), the music (#1079, #1088 to #1090), the wins (#1091, #1092), the entry in the list of seasons
  (#1093) and the site (#1099).
- **Acceptance:** as in "Every season".

## Mouse (2026-12-26)

### O-231 — A block mouse pointer as in MS-DOS

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-26: only if it is painless.
- **Depends on:** —
- **Files:** `crates/tui/src/{app,widgets,settings}/**`, `locales/*/settings.toml`, tests
- **Scope:** a setting Mouse pointer: System (the default) or Block. Block shows the cell under the mouse with its colors swapped, as programs for
  MS-DOS did. The arrow of the system stays on top of it, because a terminal program cannot hide or change it everywhere; a picture of an
  arrow as in Windows 95 is therefore out of scope.
- **Pull request (done):** #971. The arrow of the terminal stays on top; a two-cell character has no block.
- **Acceptance:** the block follows the mouse without a trail in the classic console and in Windows Terminal, goes when a key is used, and
  costs no extra drawing while the mouse rests. If one of these fails, the card is closed with the reason.

### O-280 — The mouse pointer says what is under it

- **Owner:** Small
- **Priority:** P3. Owner idea 2026-12-26, beside O-231.
- **Status:** rejected by the owner on 2026-12-29. Windows Terminal, WezTerm and Alacritty do not support it, so it would be 200 to 400 lines for a few terminals. The card stays as a record.
- **Depends on:** —
- **Files:** `crates/tui/src/{app,caps,terminal}/**`, `crates/tui/src/widgets/**`, `docs/tech/architecture/tui.md`, tests
- **Scope:** a hand over what can be clicked (buttons, rows, cards that can be taken), a closed hand while a card is dragged, "not allowed" over a pile that
  refuses the dragged card, a text pointer in a text field, the usual arrow elsewhere. The terminal is asked with the sequence OSC 22 and
  the CSS names of the pointers. Kitty and Ghostty document it; the names differ between terminals, so the game writes it only
  to terminals known to understand it. Windows Terminal and the classic console: check first whether they do; there the arrow stays.
- **Out of scope:** pictures of pointers of our own, which no terminal offers; the pointer is never the only sign of anything.
- **Acceptance:** the pointer is written only when it changes; it is back to normal after leaving the game, also after a panic; a terminal
  that does not know the sequence shows no stray characters. If Windows shows none of it, the owner decides whether the card is worth its work.

### O-282 — A console font that fits the screen

- **Owner:** Small
- **Priority:** P3. Found by the review of the new settings, 2026-12-26.
- **Depends on:** —
- **Files:** `src/console/**`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`, tests
- **Problem:** in the classic Windows console on a small screen a font of 28 or 32 px can leave fewer than 100 × 30 cells. The game then shows only the size notice, and since
  settings are saved at once it does so at every start. The notice names Ctrl+Minus, which helps, so nobody is locked out.
- **Scope:** a size that leaves fewer cells than the minimum is not offered, or the largest one that fits is taken, and the player is told. The trait `Console` gets the size of the
  screen in cells for a font; today it does not know it.
- **Pull request (done):** #970. Tested with a simulated console; no trial in a classic console on a small screen is recorded.
- **Acceptance:** tests with a small and a large screen; tried by hand in a classic console, because the bridge has none.

### O-281 — Settings: the Rules tab reads more easily

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-26, after the pictures of the new settings.
- **Depends on:** the new settings of P8-02; before O-277, which adds rows to this tab
- **Files:** `crates/tui/src/screens/settings/**`, `locales/*/settings.toml`, `docs/tech/architecture/tui.md`, tests
- **Scope:** the owner names the points before the start. Proposed: one heading for each game family instead of the name of the game before every row; the family of
  the running or last played game marked or first; values that say what happens ("King goes on Ace") instead of "Adjacent"; the row that differs from the usual rules
  is seen at once; the description names the games a row applies to, also at "Winnable deals only".
- **Acceptance:** the owner agreed to a picture; no scrolling at 100 × 30, or the headings stay with their rows; every language fits; old settings files load.

## Sound (2026-12-26)

### O-229 — Five sliders: maximum volume, music in the game, in the menu and on a win, effects

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** the new settings of P8-02; before O-205, which adds rows to the same window
- **Files:** `crates/audio/src/**`, `src/audio/**`, `crates/tui/src/{audio,settings}/**`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/widgets/**`, `locales/*/settings.toml`, `docs/tech/architecture/**`, tests
- **Problem:** music has one level and a separate row for where it plays, while effects have three levels, and the piece of a win shares its level
  with the effects of the win.
- **Scope:** one pull request for each part.
  - **a — Channels (done):** maximum volume, game music, menu music, win music and effects. The effects of the board, the menus and the wins become one
    channel; the piece of a win leaves the effects. The levels of the single sounds are set so that the menu stays quiet beside the board.
  - **b — Interface (done):** the maximum is the anchor: each other level is a percentage of it, so one move makes everything quieter and
    keeps the balance. Every row has a mute button by key and by mouse; the level is remembered. Muting the maximum silences all and
    leaves the other buttons as they are. The row Where it plays goes: the mute of the menu music replaces it. Settings, quick options,
    the player window and the win window show the same.
- **Acceptance:** an old save is never louder than before in any channel, and what was off stays off, with tests for each older shape of the
  file; the defaults stay in the one place of T-112; nothing clips with every level at 100; every mute works by key and by mouse and is seen
  without color; all of it fits at 100 × 30.

## Storage (2026-12-26)

### O-228 — A save of a newer version is safe from an older game

- **Owner:** Small
- **Priority:** P1: before the first new game variant of 0.9. Found by the final review of 0.8 (P8-02).
- **Depends on:** —
- **Files:** `src/storage/**`, `docs/tech/architecture/**`, `docs/tech/workflow.md`, tests
- **Problem:** when 0.9 adds a variant without raising `user_version`, a player who goes back to 0.8 loses the saved game and sees no
  history, because 0.8 does not know the variant. Released copies of 0.8 cannot be changed.
- **Scope:** each release that adds a variant, or another value that older versions cannot read, raises `user_version`, and an older game then
  refuses the file instead of changing it. A test fails when a variant is added without the raise. The rule stands in the release steps.
- **Acceptance:** a file with a newer version is left byte for byte as it was, and the player is told why.

### O-224 — Storage in files by kind of data

- **Owner:** Small
- **Priority:** P3. Agreed with the owner 2026-12-26.
- **Depends on:** —
- **Files:** `src/storage/**`
- **Problem:** `src/storage/sqlite.rs` holds the reads and writes of settings, the saved game and the history next to the trait. The query
  `SELECT json FROM settings WHERE id = 1` stands there three times, and the check for a row that is not there four times (`close_game`,
  `bump_restarts`, `write_assist`, `write_proof`).
- **Scope:** no change of behavior, one pull request.
  - `settings.rs`: read, write and `saved_locale_id`, with one shared query; `settings_read.rs` and `settings_merge.rs` stay.
  - `saved_game.rs`: read, write and delete.
  - `history.rs`: every read and write of `games`, with one shared update by id that reports a missing row.
  - `counters.rs` stays; `sqlite.rs` is only a thin `impl Storage` that maps `Fault` to `StorageError`.
- **Out of scope:** the `Storage` trait, the schema, migrations, the data format, separate repository objects.
- **Done:** 2026-12-28.
- **Acceptance:** every write is still in a transaction and two windows still merge their settings; the storage, integration and end-to-end
  tests pass with the same assertions; a missing game row gives the same error, with a test if there is none.

## Developer tools for the wins (2027-01-02)

The owner asked on 2027-01-02 for a way to open any win at once. Four cards and P11-04, which came from phase 11, make it. The rule for all of them: **what the dev bridge can do, the MCP server can do too**,
each with a test and its place in the documents. Nothing of it is in the normal build, so no player meets it. O-296 to O-298, which the wins of Valentine's Day need (O-241, step 4), are done; P11-04 and O-299 wait for the owner.

### O-296 — The dev bridge: any win screen by its id

- **Owner:** Medium
- **Priority:** P1. Owner request 2027-01-02.
- **Depends on:** —
- **Files:** `crates/tui/src/headless/**`, `crates/tui/src/app/**`, `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/widgets/overlay/win.rs`, `src/dev_bridge/**`, `dev/scenarios/**`,
  `docs/tech/architecture/dev-bridge.md`, tests
- **Problem:** to see a win an agent has to play a whole deal, and the picker then chooses the win. The seed of the picker is fixed in the bridge, so every session begins with the same one.
- **Scope:**
  - **The command** `win` with `id` opens the real win screen over the running game, on the first frame of its animation; `tick` moves it on. It takes the fields that every stepping command takes, also
    `capture`. An id that does not exist is answered with the valid ones. Without a running game, or while another window is open, it is refused with a clear error, and nothing changes.
  - **It is a picture, not a victory:** no statistics, history, achievement, save or export changes, no `game_won` event is reported, and the picker draws the same wins afterwards as without it. Closing the
    screen leads back to the game as it was.
  - **Any win, also of a season that is off.** The command does not look at the settings of the families.
  - **The list** in the answer of `describe`: for every win its id, family, title in English, number of frames and length in milliseconds. It comes from `CelebrationId::ALL`, so a new win appears by itself.
  - **The state** says while a win screen is open, after a real win too: the id, the frame, the number of frames and whether the animation is over.
  - **Reduced motion** as a field of `start`, off by default. Today only the settings reach it.
  - **A scenario** with the first, a middle and the last picture of every win. A test fails when a win is missing in it.
- **Out of scope:** the MCP server (O-297), several frames in one picture (O-298), the music (O-299).
- **Pull request (done):** #1126
- **Acceptance:** every win opens by its id in Unicode, in ASCII and with reduced motion, with and without `sound`; two runs give the same answers; tests for each refusal and for everything that must not
  change; the normal build holds nothing of it.

### O-297 — The MCP server: any win screen, and the list of names

- **Owner:** Small
- **Priority:** P1. Owner request 2027-01-02.
- **Depends on:** O-296
- **Files:** `dev/mcp-server/**`, `docs/tech/architecture/dev-bridge.md`, `docs/task_list/phase-10.md`, tests
- **Scope:**
  - An action `win` with `id` in `step`, and `reduced_motion` in `new_game`.
  - A tool that lists the names the game accepts, from the `describe` of the bridge: wins, games, themes, languages and rule options. It can be asked for one kind only. It works before the first `new_game`;
    while the game is being built it says so. This is the first point of P11-05, which is struck out there.
  - The short text of an answer names the open win and its frame.
  - The sentence in "Every season" that the bridge cannot open a chosen win goes, and the test of Neon in step 4 covers every win.
- **Pull request (done):** #1128
- **Acceptance:** an agent without the repository finds the list, opens a win, moves it on and takes a screenshot; an unknown id gives the valid ones; an older `offered.json` without wins is still read.

### O-298 — The film strip of a win: several frames in one picture

- **Owner:** Medium
- **Priority:** P1. Owner request 2027-01-02.
- **Depends on:** O-296, O-297
- **Files:** `dev/snapshot/**`, `crates/tui/src/headless/**`, `src/dev_bridge/**`, `dev/mcp-server/**`, `dev/scenarios/**`, `docs/tech/architecture/dev-bridge.md`, tests
- **Problem:** one picture does not show a movement, and sixteen screenshots cost an agent many calls.
- **Scope:**
  - A command that draws a win as **one picture with 4, 8 or 16 frames, 8 by default**, in reading order, at even times, always with the first and the last frame. Only the win screen is drawn and not the
    whole terminal. Under each frame stand its number and its time.
  - An animation with fewer frames gives all it has, and with reduced motion there is one.
  - The same as **SVG and as PNG**: a model sees a PNG but reads an SVG only as text. It works in the bridge and in the MCP server, where the PNG comes back as an image and the SVG as the path of its file.
  - Theme, colors, ASCII and language are those of the session. The session does not change: the strip is drawn beside it.
- **Pull request (done):** #1129
- **Acceptance:** the strip of every win in Unicode and ASCII; twice the same file; a wrong number of frames is refused with the valid ones; the size of the PNG with 16 frames and its time are in the pull request.

### O-299 — Which piece a win plays, and where it is

- **Owner:** Medium
- **Priority:** P2. Owner request 2027-01-02.
- **Depends on:** O-297, P11-04
- **Files:** `xtask/src/mst/**`, `crates/mst/src/**`, `crates/tui/src/{audio.rs,audio/**,headless/**}`, `src/dev_bridge/**`, `dev/mcp-server/**`, `docs/tech/architecture/{dev-bridge,mst,packages}.md`, tests
- **Problem:** with `sound` the bridge has sound controls but does not say what plays. Nobody can compare the moment of a picture with the moment of the music, for example the arrow that hits on beat four.
- **Scope:**
  - **With `sound`** the state of a win names its piece: id, title, length and position. **Without it** the state says that there is no sound. A win and its piece have the same id.
  - **The timeline of a sheet:** `cargo xtask mst timeline <id>` prints for a piece every section and every bar with its start in milliseconds, the beat, and the parts that play there.
  - **Both together** in the MCP server: for a win the frames and the music on one time axis, and at any moment the section, the bar, the beat and the parts that play now.
  - `oxysol` never links `oxysol-mst` and the server depends on no package of the project. So the timeline comes from `xtask`: the bridge gives the piece and its position, and the server joins them. The card
    checks this way first and reports a simpler one if there is one.
- **Out of scope:** a WAV or other audio data; the music of a game and of the menu (P11-03).
- **Acceptance:** the last bar of the timeline ends where the piece ends; for two wins the bar on which the last picture appears is in the pull request; a piece with a time of 6/8 and one of 3/4 are right.

### P11-04 — The MCP server: the music sheets and their explanation

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-31; moved from phase 11 by the owner on 2027-01-02.
- **Depends on:** O-294
- **Files:** `dev/mcp-server/**`, `AGENTS.md`, `docs/tech/architecture/{dev-bridge,packages}.md`, tests
- **Problem:** an agent that works on the music has to search the repository for a sheet and for the meaning of its lines.
- **Scope:**
  - The list of the pieces from `assets/audio/manifest.toml`, and the `.mst` source of one piece by its id. The manifest names the `.mid` file; the sheet stands beside it under the same name.
  - The explanation of the format from one source, `docs/tech/architecture/mst.md`, without a second copy. An MCP resource is the first choice, a tool the way out for clients without resources.
  - The server reads these files as text and does not depend on `oxysol-mst`. To read the manifest it may add `toml.workspace = true` to `dev/mcp-server/Cargo.toml`; `AGENTS.md` and
    `packages.md` list the dependencies and change with it. The server takes only ids of the manifest, never a path.
  - **How to read a sheet,** in a few lines first: the headers, the parts, a section, a bar and a note, on one short example, and then the whole explanation.
  - Where a piece is at a moment is O-299.
- **Acceptance:** a client gets from the id of a piece to its sheet and to the meaning of its lines without reading the repository; an unknown id and a
  path are refused with a clear error.

## The ids of the music (2027-01-02)

### O-300 — Three digits in the ids of the music

- **Owner:** Small
- **Priority:** P2. Owner request 2027-01-02 (T-132).
- **Depends on:** O-295. Before the two new pieces for the main menu from O-241, which would be the tenth and the eleventh, and not beside another pull request that writes `manifest.toml` or `credits.toml`.
- **Files:** `assets/audio/**`, `xtask/src/**`, `crates/{audio,tui}/src/**`, `crates/audio/tests/**`, `src/audio/**`, `docs/tech/architecture/mst.md`, tests
- **Problem:** the manifest is sorted by id as text. With one digit `menu_10` comes before `menu_2`, so the order breaks at the tenth piece of a series. The menu has nine.
- **The rule:**
  - The id of a piece in a numbered series is `<series>_<number>`, in lower case, and the number always has **three digits**, from `001`: `menu_001`, `jazz_004`, `valentine_010`. Two digits would do today; three leave room for more than 99 pieces.
  - The name of the `.mst` and of the `.mid` file is the id.
  - A number belongs to its piece for good. A new piece gets the next number after the highest one, and the number of a piece that was removed is not given again.
  - The number says nothing about the music. The title of the arrangement is in `manifest.toml`; the original, its author and the kind of arrangement are in `credits.toml`.
  - The piece of a win keeps the id of its win, such as `snowman_bow` or `trumpets_1`, because the code, the dev bridge and the scenarios name the win by it. Effects keep their ids too.
- **Scope:**
  - Rename all pieces of the game and of the menu: `calm`, `carnival`, `electro`, `holiday`, `jazz`, `menu`, `pop`, and `valentine`, which is on the branch of O-241 until that is merged. Whoever merges second renames it.
  - `cargo xtask mst check` refuses an id of the game or the menu that breaks the rule, and its message shows the right form.
  - `mst.md` states the rule. The texts of finished cards in the older phases stay as they are.
- **Out of scope:** titles, notes, and the field `arrangement` of the older pieces.
- **Acceptance:** every `.mid` is byte for byte the one from before, under its new name, and its checksum in the manifest is the same; manifest and credits are in the order of the numbers; the order in which the
  player window shows the pieces has not changed; nothing that the game stores for a player holds an old id, or it is still understood, with a test; tests of the check with one, two, three and four digits and
  with the piece of a win.

### O-301 — The theme of a borrowed melody is in the repository

- **Owner:** Small
- **Priority:** P2. Owner request 2027-01-02.
- **Depends on:** O-295. Not beside O-300 or another pull request that writes `credits.toml`.
- **Files:** `assets/audio/themes/**`, `assets/audio/credits.toml`, `assets/audio/README.md`, `xtask/src/mst/**`, `docs/tech/architecture/mst.md`, `docs/tech/architecture/tooling.md`, tests
- **Problem:** `credits.toml` says where a borrowed melody comes from, but its notes are nowhere in the project. Whether an arrangement still holds the melody can only be checked by ear or with files outside
  the repository.
- **Scope:**
  - `assets/audio/themes/<tune>.abc`: the first 8 to 16 notes of the melody, or a whole short folk tune, as one voice in ABC. The head gives the title, the author or the country, the print with the page or the
    number, and who wrote the notes down: our own reading, or a score under CC0 or in the public domain. Notes from a score under another license do not go in.
  - The file has the name of the tune, not the id of a piece, so two arrangements can share it and O-300 does not rename it. A piece names it in `credits.toml` with the new, optional field `theme`.
  - `cargo xtask mst check` compares the sheet of every piece that has a `theme` with that theme. Key, octave, tempo and repeated notes do not matter, and short extra notes count little. A theme that is not
    found is a **warning** with the id, the theme and the best place; the check still passes, because an arrangement may change a melody on purpose.
  - A missing or unreadable theme file, a `theme` on a piece with `origin = "own"`, and a theme file that no piece names are **errors**.
  - The reader knows only the ABC that these files need: the head, notes, lengths, accidentals, rests, bar lines and repeats. Any other sign is an error that names the line.
  - First files: the borrowed melodies that are in the game now, as far as their theme can be read from the print or from a clean score. The pull request lists those that are left. The tunes of Valentine's Day
    come with their pieces (O-241).
- **Out of scope:** whole scores and other people's files, reading MusicXML, MIDI or LilyPond, reading notes from pictures, changes to the arrangements. Nothing of it is in the game: the files are for the
  check only.
- **Acceptance:** tests with the theme as it is, in another key and octave, with grace notes, with a wrong note, and with another tune; the limit of the warning is a named constant, and the pull request shows the
  result for every piece that has a theme; no `.mst` and no `.mid` changes; the release build does not hold the themes; `mst.md` and `README.md` explain the files and the field.

### O-302 — The win choice follows the seasons

- **Owner:** Medium
- **Priority:** P1. Bug found by the owner on 2027-01-02. Before the wins of Valentine's Day (O-241, step 4), which add a family to the same code.
- **Depends on:** O-230, O-242
- **Files:** `crates/tui/src/settings/{celebration,defaults,file}.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/seasons/**`, `crates/tui/src/celebration/family.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/**`, `src/audio/**`,
  `src/dev_bridge/**` if it names the choices, `locales/*/settings.toml`, `docs/tech/architecture/{tui,audio,ui-inventory}.md`, `docs/tech/ui-test-plan.md`, tests
- **Problem:** the row Win celebration offers Random, Drum roll, Trumpets, Winter holidays and Carnival all year. With a season on it can say Random although only the wins of the season play; choosing Random there draws from the
  general and the season's wins; the general wins alone cannot be chosen; and a season's wins can be chosen outside the season.
- **Scope (T-134):**
  - **No season on:** General (default), Drum roll, Trumpets. General is what Random was without a season. No win of a season plays, even while the music genre of that season is on.
  - **A season with wins on:** Season (default), Season and general, General, Drum roll, Trumpets. Season means the wins of all seasons that are on. A season that changes no wins does not count.
  - The choice in a season is a value of its own. It never changes the player's own choice, lasts until the last season goes off, and starts as Season the next time.
  - `Settings::win_families()` stays the one answer for the win itself, the samples and the player window. `CelebrationFamily::genre` goes if nothing else needs it.
  - Adding a season must need no change of the list of choices.
  - **Saves:** an own choice of Winter holidays or Carnival loads as General. An old note that a season leaves the wins alone is dropped, so that season starts with Season. Nothing fails to load.
  - The description of the row says what the focused choice does; the line that names the season of a row stays right. New texts in all 16 languages, with the words of `docs/tech/glossaries/`; texts that nothing uses go.
- **Out of scope:** new wins, the music genres, the days of a season.
- **Acceptance:** tests for no season, one season and two seasons, each with every choice: the options shown, the families drawn, and the own choice after the season goes off; old saves load as above; both tests by keyboard and by mouse;
  the row looked at through the dev bridge at 100 × 30 with and without a season. Changed expectations of older tests are listed in the pull request, old and new.

## Leftovers of the first weeks (2026-12-28)

### O-285 — A log capture in a test no longer loses events to other tests

- **Owner:** Small
- **Priority:** P2. Found by the full check of a stack, 2026-12-28.
- **Depends on:** —
- **Files:** `crates/tui/src/test_support/log.rs`, `src/test_support/**`, the tests that read the log
- **Problem:** `cargo test` runs the tests of a package as threads of one process, and `tracing` remembers for the whole process whether anybody listens to a log
  call. A test could lose its events to another one, so the full check failed now and then without a fault in the game.
- **Done:** two dispatchers that live as long as the test process close the race, and each package has one capture helper. 30 runs in a row passed in both packages.

### O-286 — The texts and the site name both fonts

- **Owner:** Small
- **Priority:** P2
- **Depends on:** O-234
- **Files:** `locales/*/settings.toml`, `docs/site/src/*/looks.md`, `docs/site/text/*.json`, tests
- **Problem:** the installers bring oXySol Mono and oXySol Symbols, but the hint for Windows Terminal in the settings and the pages of the site about looks and about
  removing the game speak of oXySol Mono only.
- **Scope:** say which font is for what: Mono for the classic console and as a whole font, Symbols behind a font of the player. The names of the fonts are not translated.
- **Pull request (done):** #966
- **Acceptance:** each place names the fonts it means, in all sixteen languages; the texts fit at 100 × 30; the tests of the site pass.

### O-287 — Words that differ between the screens of one language

- **Owner:** Small
- **Priority:** P3. Found by the four packages of O-226.
- **Depends on:** O-226
- **Files:** `locales/{uk-UA,zh-CN,es-ES,fr-FR,it-IT,pt-BR}/*.toml`, `docs/tech/glossaries/**`, the generated pages of the site
- **Scope:**
  - Ukrainian: a column of the table is `стовпець`; the rules and the header of the board still say `колона` or `колонка`.
  - Spanish, French and Italian: one name for each key. The key table and the settings say Enter and Esc, other screens Entrée, Échap or Invio.
  - Chinese: `win_sound_on` in `common.toml` uses another word for winning than the settings, and the value `partial_column` another one than its description.
  - Portuguese: `control.select` in `rules.toml` says `pilha` for a pile, the glossary says `monte`.
  - Indonesian: the glossary names the tabs of the settings as the game does.
- **Pull request (done):** #978
- **Acceptance:** `locale-diff` is clean, the texts fit at 100 × 30, and each glossary has the word that was chosen.

### O-288 — The build says nothing about a card back that is only drawn

- **Owner:** Small
- **Priority:** P3
- **Depends on:** O-232
- **Files:** `crates/tui/build.rs`, tests
- **Problem:** the backs of 24 seasons are drawn before their season cards start, so every build prints a warning for each folder without a `style.toml`.
- **Scope:** a folder that holds only `glyphs/` is skipped in silence; a folder with other files and without a `style.toml` still warns.
- **Pull request (done):** #965
- **Acceptance:** a build of `main` prints no such warning, and a test covers both cases.

### O-289 — A build from source accepts a newer Rust and prints no warnings of Cargo

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-29.
- **Depends on:** —
- **Files:** `build/install.{sh,ps1}`, `build/README.md`, `Cargo.toml`, `Cargo.lock`
- **Problem:** the install scripts ask for exactly the version of `rust-toolchain.toml` and refuse Rust 1.100. Cargo warns about four yanked crates and
  about a field of the workspace that no package uses.
- **Scope:** the version of `rust-toolchain.toml` is the lowest one that is accepted, compared as numbers; the yanked crates are updated; the
  description of the program stands in one place.
- **Acceptance:** 1.99.1, 1.100.0 and a nightly pass, 1.98.0 and 1.9.9 do not, in both scripts; `cargo build` prints neither warning.

### O-290 — The language selector of the main menu names the way back

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-29.
- **Depends on:** —
- **Files:** `crates/tui/src/screens/main_menu/**`, `locales/*/menu.toml`, `docs/tech/architecture/tui.md`
- **Problem:** the key line says `Tab Language` on the list, but on the language selector it does not say that Tab goes back.
- **Scope:** `Tab Menu` in the key line of the selector, in all sixteen languages.
- **Acceptance:** the line shows it exactly while the selector has the focus, and Tab does what it says, also with an offer on the screen.

### O-292 — An icon that starts the game, on Windows and macOS

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-30.
- **Depends on:** O-234
- **Files:** `packaging/{windows,macos}/**`, `build/{macos-package,test-macos-package}.sh`, `build/{windows-installer,test-windows-installer}.ps1`, `assets/icon/**` and
  `xtask/src/icon/**` when the icon of macOS needs them, `.github/workflows/release.yml`, `build/README.md`, `README.md`, `docs/tech/{workflow.md,architecture/tooling.md}`,
  `docs/site/src/**` (the install pages)
- **Problem:** the Windows installer puts the game into the Start menu only. The macOS package only adds the command `oxysol`, so a player who does not know Terminal
  finds nothing to click.
- **Scope:**
  - **Windows:** a third box in the installer, "Create a desktop shortcut", not ticked at first. An upgrade keeps the earlier choice; the uninstaller removes the shortcut.
  - **macOS:** `oXySol.app` in the folder Applications, with the icon of the game, opens Terminal with the game in it. No icon on the desktop: a player can drag it there or to the Dock.
    The command `oxysol` stays. The documented way to remove the game removes the app too.
- **Out of scope:** Linux, whose packages already have an entry in the application menu; signing and notarization.
- **Pull requests (done):** **a** Windows (#1016); **b** macOS (#1021). An upgrade removes a shortcut only if the installer made it: one that the player made stays.
- **Not checked:** the look of `oXySol.app` and its start in Terminal on a real Mac. The owner has none; the package test on GitHub passed.
- **Test release:** a dry run on 2026-12-30 built and tested the packages of all seven targets.
- **Acceptance:** the test of the Windows installer covers a silent install without the shortcut, one with it, an upgrade and the removal; the test of the macOS package checks the
  app, its icon and its start command, and that nothing is left after the removal; a dry run of the release passes. The look on a real Mac is checked by a person, or the card says that nobody did.

## Reviews, the site and the end of the phase (2026-12-26)

Owner request 2026-12-26. The reviews start when the cards they look at are done, and run side by side. Order: O-265 to O-269 → O-271 → O-270 → O-272 → O-273 → O-274.
A review reports first; what must be repaired before the release becomes parts of the same card, the rest goes to phase 11 through O-273.

### O-265 — Review: code and architecture, from above

- **Owner:** Large
- **Priority:** P1
- **Depends on:** every other card of the phase that changes what it looks at
- **Files:** `docs/tech/reviews/architecture-0.9.md` (new)
- **Scope:** the whole workspace, not single lines: boundaries and direction of the crates, size and duties of the large modules, the contracts in
  `docs/tech/architecture/` against the code, data formats and what an older version does with them, error handling and logging, dependencies, `unsafe` and
  every exception, the tests as a whole. Two models read independently; a finding that only one of them has is checked in the code first.
- **Pull requests:** **a** the report; **n1…nn** the repairs that cannot wait for phase 11.
- **Acceptance:** each finding has a place in the code, a consequence and a size; each is repaired, or stands in O-273, or is refused with a reason.

### O-266 — Review: CI and CD

- **Owner:** Medium
- **Priority:** P1
- **Depends on:** O-234 (the installers change with it)
- **Files:** `docs/tech/reviews/ci-0.9.md` (new), `.github/**`, `build/**`, `packaging/**`, `docs/tech/workflow.md`
- **Scope:** from a pull request to the file that a player downloads: what each workflow checks and how long it takes, what runs twice, what fails for reasons
  outside the project (Docker limits, macOS runners), rights and secrets, pinned actions, caches, promotion to `release`, tags, checksums, provenance, the
  installers on each system, the way back from a bad release.
- **Pull requests (done):** **a** the report `docs/tech/reviews/ci-0.9.md` (#1001). The repairs:
  - The Windows check reuses the cache of `main` (#1002); macOS has its own workflow, and the install scripts are checked only when their files change (#1003).
  - `deny` covers all seven release targets (#1005); every script of `build/` and `packaging/` is linted (#1006); the portable Linux archives are started on Alpine before a
    release (#1007); small repairs of the packages and documents (#1008); the one-line install takes its script from `release` (#1009).
  - A documentation-only pull request compiles nothing (#1010); the job `site` of a release can be run again (#1011); the e2e journeys that do not test durability run
    on a database without sync, a little over twice as fast on a Windows computer (#1013).
- **Left as it is on purpose (owner, 2026-12-30):** the Windows check of a pull request stays complete, and a release repeats the full check that `main` has passed.
- **Test release:** a dry run on 2026-12-30 built and tested the packages of all seven targets. The macOS test passed on its second attempt, because GitHub gave no
  runner at first. Publishing and the deployment of the site are not part of a dry run.
- **Times of the required checks:** `check-windows` had a median of 16m55s over the 30 runs of the report and 12m30s over the 13 pull requests that ran with the shared cache on
  2026-12-29 and 2026-12-30. The e2e tests there took 225 to 447 s in the report and 39 s in #1013. `check` on Ubuntu did not get shorter: 5m35s before, about 7 minutes in the same 13 runs.
- **Acceptance:** the time of the required checks before and after; no check is dropped without a reason; a test release runs from start to end.

### O-267 — Review: look, comfort and clarity of the interface

- **Owner:** Large
- **Priority:** P1
- **Depends on:** every other card of the phase that changes what it looks at
- **Files:** `docs/tech/reviews/ui-0.9.md` (new)
- **Scope:** every screen, window and settings tab, by keyboard only and by mouse only, at the three sizes, in the main themes, ASCII, low vision and the color-vision
  modes, with a season on and off. Two models work independently and play whole tasks, as in the reviews before 0.8; both judge look, comfort and whether a new
  player understands it without help. English first.
- **Pull requests:** **a** the report with pictures; **n1…nn** the repairs that cannot wait.
- **Acceptance:** every finding of the reviews before 0.8 is checked again: done, still there, or dropped with a reason.

### O-268 — Review: the games

- **Owner:** Large
- **Priority:** P1
- **Depends on:** O-193 to O-195, O-202, O-259, O-260, O-275 to O-278, BF-01
- **Files:** `docs/tech/reviews/games-0.9.md` (new)
- **Scope:** all games and variants: the rules against public sources that are named, every option, scoring and statistics, the end of a game, hints and best
  move, the winnable check and the curated deals. Each variant is played to a win and into a dead end. Solver: verdicts, times and memory against
  the goals of T-70 and T-100, measured alone on the machine.
- **Pull requests:** **a** the report with a table of all variants; **n1…nn** the repairs. A wrong rule or a wrong verdict is repaired before the release.
- **Acceptance:** no variant without a played win or a stated reason; the solver numbers stand beside those of 0.8.

### O-269 — Review: translations

- **Owner:** Small (one language each), Medium (terms)
- **Priority:** P1
- **Depends on:** O-226, the texts of all other cards
- **Files:** `locales/**`, `docs/tech/glossaries/**`, `docs/tech/reviews/translations-0.9.md` (new)
- **Scope:** all texts of the game in the fifteen languages next to English, on real screens and not only in the files: meaning, natural wording, the glossary,
  one form of address, plural forms, names of seasons and customs, cut texts at 100 × 30. The season of a language is also judged by its custom.
- **Pull requests:** **a…o** one for each language.
- **Acceptance:** `locale-diff` clean; the review of a language is not made by the model that translated it; the report names what no native speaker has seen.

### O-271 — New version of the site, in English

- **Owner:** Medium
- **Priority:** P1
- **Depends on:** O-267, O-268 (no picture grows old while it is made)
- **Files:** `docs/site/**`, `xtask/src/{screenshots,site_pages}/**`
- **Scope:** the site is written anew around what a visitor wants: see the game, download it, learn a game, find an answer. The new parts of 0.9 get their place:
  seasons with a picture of each, the fonts and how to install or remove them, the music, the comfort settings.
- **Pull requests:** **a** a sketch of the pages and of the start page, for the owner; **b** structure and look; **c** the texts; **d** pictures and animations.
- **Acceptance:** the owner agreed to the sketch before b; every number, list and key comes from the game or is tested against it; readable on a phone, by
  keyboard and without color; no broken link; nothing goes online before the release.

### O-270 — Review: site and README

- **Owner:** Medium
- **Priority:** P1
- **Depends on:** O-271
- **Files:** `docs/site/**`, `README.md`, `docs/wiki/**`, `docs/tech/reviews/site-0.9.md` (new)
- **Scope:** the new English site and the README read against the game, claim by claim; the way of a visitor who has never used a terminal; downloads and install steps
  for each system; speed, accessibility and search preview of the pages; README and site do not contradict each other. It comes before the translation, so that
  a fault is not translated fifteen times.
- **Pull requests:** **a** the report and the repairs; more when they are large.
- **Acceptance:** each claim is true for 0.9; the steps were followed on a clean Windows.

### O-272 — Translation of the new site

- **Owner:** Small (one language each)
- **Priority:** P1
- **Depends on:** O-269 (terms), O-270
- **Files:** `docs/site/**`
- **Scope:** all pages and texts of the site in the fifteen other languages, with the pictures of each language.
- **Pull requests:** **a…o** one for each language; **p** the pictures of all languages in one run.
- **Acceptance:** same headings, lists, links and pictures as in English (checked by a test); each language read by another model than its translator; no page
  falls back to English unnoticed.

### O-273 — The tasks of phase 11, the phase of repairs after the release

- **Owner:** Large + User
- **Priority:** P1
- **Depends on:** O-265 to O-270
- **Files:** `docs/task_list/phase-11.md`, `docs/task_list/README.md`, `docs/tech/decisions.md`
- **Scope:** what the reviews found and what does not hold up the release becomes cards with files, steps and acceptance, in the form of this phase: parts a to n, a map
  and an order. Added to it: the reports of players, a way to sort them, and what 0.9 leaves open. Phase 11 brings repairs, the other seasons (T-128) and no new games. `phase-11.md` exists
  already with those seasons; this card adds the rest.
- **Acceptance:** no finding of a review is without a card, a repair or a refusal; the owner agreed to the list.

### O-274 — Stable 0.9 release that ends the phase

- **Owner:** Small + User
- **Priority:** P1
- **Depends on:** O-265 to O-273
- **Files:** `metadata.toml`, `Cargo.toml`, `Cargo.lock` (after the release)
- **Decision:** T-113
- **Scope:** the steps of `docs/tech/workflow.md` for a stable release, as in P8-03, with the new site. Afterwards the version becomes 0.10.0 and phase 11 starts.
- **Pull requests:** **a** what the release still needs (texts, notes); **b** the version after it.
- **Before the release:** the macOS package is tested once on a real Mac or on a runner of GitHub, because the trials of O-234 got no runner; the questions of the
  Windows uninstaller are answered once by hand, because the test runs it silently.
- **Acceptance:** tag `v0.9.<patch>` (stable) with all files; the owner installed it on Windows, with the fonts, and removed it again; the site is online in
  sixteen languages.

### O-293 — A new window taken over by Windows Terminal

- **Owner:** Medium
- **Priority:** P1
- **Depends on:** —
- **Files:** `src/console/**`, `crates/tui/src/{terminal.rs,app/**,settings/**}`, `src/main.rs`, tests, `docs/tech/architecture/application.md`
- **Problem:** when Windows Terminal is the default terminal and takes over a console created with `CREATE_NEW_CONSOLE` (`--new-window` or a double-click), `WT_SESSION` is absent. The game treated the window as the classic console, attempted to widen it and enter full screen, and accepted a reported full-screen switch that did not change the mode. A resize returning to the previous size between frames also left ratatui's previous buffer out of sync with the terminal.
- **Scope:** recognize Windows Terminal by the console window class (`PseudoConsoleWindow`) and the classic console by `ConsoleWindowClass` even when `WT_SESSION` is inherited; keep startup widening, full screen, window size and console font off in Windows Terminal; verify `GetConsoleDisplayMode` after `SetConsoleDisplayMode`; request a full redraw through `redraw_all` on every resize (at most one clear per frame).
- **Acceptance:** unit tests cover window-class recognition in both directions, mode verification, owned Windows Terminal settings/hints, and redraw after a resize back to the same size; `cargo xtask preflight --card O-293` and `cargo xtask check --quick` pass.

### O-294 — The MCP server: date, sound and colors of a new game, and shorter answers

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-31. Before O-241 and the seasons of phase 11; O-242 did not wait for it.
- **Depends on:** —
- **Files:** `dev/mcp-server/**`, `docs/tech/architecture/dev-bridge.md`, tests
- **Problem:** the `start` command of the dev bridge takes `date`, `sound` and `colors`, but `new_game` of the MCP server offers none of them, so an agent cannot look at a season on its days, at the
  sound controls, or at the game in 16 and 256 colors. The answers of `new_game`, `step`, `capture_screenshot`, `get_logs` and `quit` also carry the same JSON twice: as text in `content` and in
  `structuredContent`. A `step` is about 7 kB, a `new_game` about 21 kB.
- **Scope:**
  - **The fields:** `date`, `sound` and `colors` in `NewGameArgs`, with the values that the bridge accepts. The server passes them on, and an error is the message of the bridge.
  - **The answers:** a short text in `content` in place of the copy of the JSON, as far as the MCP specification and common clients allow it. Check first whether a client that reads only `content`
    would lose what it needs, and say in the pull request what was decided. `get_state` and `get_screen` already put only their text there.
- **Out of scope:** SVG and the scale of screenshots. They are in P11-02 (`phase-11.md`).
- **Pull requests:** **a** the fields (done, #1112); **b** the answers.
- **Acceptance:** a season is seen on one of its days and not on the day before; a start with 16 colors gives a different picture; the size of a `step` answer before and after is in the pull request;
  the server still knows no game types.

### O-295 — Where the melody of every piece comes from

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-31.
- **Depends on:** —
- **Files:** `assets/audio/credits.toml` (new), `assets/audio/README.md`, `xtask/src/mst/tests.rs`, `xtask/src/mst/tests/credits.rs` (new)
- **Problem:** some pieces of music use an old melody. Who wrote it, when, and where it was read stands in comments of the sheets, in task cards, in a document of a season and in descriptions
  of pull requests. `assets/audio/manifest.toml` cannot hold it, because it is generated.
- **Scope:**
  - One file written by hand, keyed by the id of the manifest, with every piece of music and every win and no effects. The title stays in the manifest.
  - The kind of origin: our own, a folk tune, traditional with an unknown author, a known composer, or only attributed to one. For an old melody also the work, the composer with years of life or the
    country, the earliest date that was found, the sources with links, and a note where something is uncertain. An unknown value is left out, never guessed.
  - Every fact is looked up again, not copied from our documents.
  - Tests in `xtask`: one entry for each piece, none without a piece, the fields that each kind needs, no unknown field. The file is not embedded in the game; that is P11-06.
- **Acceptance:** the tests pass; the README of the folder explains the fields and asks for an entry in the pull request that brings a new piece; what is uncertain is said in the file and in the pull
  request. No piece is changed or removed by this card.

## Bug fixes

### BF-01 — Spider: the solver calls a table that can be won "unwinnable"

- **Owner:** Large, reviewed by another model
- **Priority:** P1. Found by O-202 on 2027-01-01. A wrong verdict is repaired before the release (O-268).
- **Depends on:** O-202
- **Files:** `crates/core/src/solver_models/spider/**`, `crates/core/src/solver_models/recipe.rs`, `crates/core/src/solver_models/search/**`,
  `crates/core/src/solver_models/tests/same_moves.rs`, `crates/core/src/curated/**`, `crates/core/src/solver/tests/api.rs`,
  `crates/core/tests/{curated_seeds,solver_memory,solver_perf,solver_stop}.rs`, `crates/core/tests/support/**`, `docs/tech/curated-seeds.md`, `docs/tech/architecture/engine.md`, `docs/tech/decisions.md`, `docs/task_list/phase-10.md`, tests
- **What the player notices:** with one suit the game can say that a table cannot be won although it can. With two and four suits the search proves no such thing, except for a table that is dead
  at once, so there it can only miss a win.
- **Cause:** the model takes all columns for alike while the stock still has cards. The stock deals one particular card onto each column, so their order matters. Three places:
  - `Position::key` in `position.rs` ignores the order of the columns, so a table with two columns swapped counts as visited;
  - `direct` and `swaps_columns` in `steps/mod.rs` skip every empty column but the first, and a whole column that moves onto an empty one;
  - `multi_moves/mod.rs` does the same for two and four suits.
- **How to see it:** one suit, default options, five runs home, all table cards face up, the next card of the stock last:

  ```
  Stock 3 A J J J 3 6 9 6 K
  T0 8 7 | T1 8 | T2 8 A | T3 6 4 10 | T4 2 Q 2 10 | T5 4 Q 2 A 5 | T6 4 5 7 3 | T7 9 7 5 | T8 K K | T9 Q 9 10
  ```

  `solve_from_piles` answers `Unwinnable` after 2 nodes. Moving the 7 from T0 to T1 starts a win of 36 moves. A search on the plain table of the Spider tests, without the model, finds a win too. All
  104 cards are there; nobody has traced the table back to a deal yet.
- **Scope** (changed by the owner on 2027-01-02, after one complete search for everything lost 83 of 185 wins with one suit and 54 of 200 with two): **two passes.** With one suit the fast search,
  which takes the columns for alike, runs first, and a win it finds stands. When it is exhausted without a win, a complete search runs with the rest of the same budget; there the columns that still
  get a stock card keep their place, in the key and in the steps, as `fixed_columns` does in Scorpion. Only the complete search may answer `Unwinnable`. With an empty stock one pass is enough.
  The second pass is a general ability of the recipe, not a case for Spider in the engine; it shares the budget and the stop signal, and the memory of the first pass is freed before it starts.
  Two and four suits keep their pruned search as it is: it can miss a win, but it never proves a loss. The open difference of Spider in `same_moves.rs` goes, and so do the comments that say that
  the order of the columns never matters.
- **Out of scope:** another order of the search, another budget, more wins with two and four suits.
- **Other games:** only Scorpion and Wasp also deal the stock onto columns, and their model already does it right.
- **Acceptance:** the table above is a test that fails before the repair, and its win is played on the plain rules; the comparison of O-202 passes without an exception for Spider; verdicts and
  positions of seeds 0-199 for one, two and four suits, with and without `spider_deal_empty`, before and after, in the pull request; every deal won before is still won; curated deals and limits of
  the levels do not change; the second pass runs only after an exhausted first one, a budget that ends in it gives `Unknown`, and a stop in it is obeyed, each with a test; `solver_memory.rs` passes.
