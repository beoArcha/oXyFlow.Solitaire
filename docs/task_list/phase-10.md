# Phase 10 — Clean-up after the stable release

Goal: clean-up, small fixes and better tests after the stable 0.9 release. The plan and its version numbers end with phase 9
(R-25); this phase raises no minor by itself, and nothing in it may delay 0.9 (decision T-84). The owner decides when it starts.

Next to the clean-up it holds five features that the owner asked for on 2026-12-23: more of the music player, music for the
main menu and two winter wins (O-205 to O-209, decision T-109). They stand in the last section.

### P8-17 — Clean code: the application, the sound crates and `xtask`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-16, O-152
- **Files:** `src/**`, `crates/music/src/**`, `crates/mst/src/**`, `crates/audio/src/**`, `xtask/src/**`
- **Scope:** the rules for P8-14 to P8-17 in `phase-08.md`, section "Code review: Clean Code and Clean Architecture". In the synthesizer a number says what it sets and in which unit; in the storage each table, column and key name exists once, and migrations that were released are not edited.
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
- **Acceptance:** the table covers every variant; the moved family passes its tests unchanged, with the same deals and the
  same legal moves on seeds 0-199; the proposal gives the measured gain of step 3.

### O-195 — Idea: the Monte Carlo family, with its solver (DRAFT)

- **Owner:** Medium
- **Priority:** P4. An idea of the owner, 2026-12-17; DRAFT until the owner confirms the rules and the variants, as T-98 did
  for Canfield and La Belle Lucie.
- **Depends on:** O-194 (the parts and the pair rule are built there or here, whichever comes first), O-137
- **Files:** as in `docs/tech/architecture/games.md`, section 7, for a new family `monte_carlo`, with its solver in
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
- **Acceptance:** all tests pass unchanged; `App` has at most about 12 direct fields; the real screens over `--dev-bridge`
  look as before.

### O-201 — A failed replay in undo and redo is not "nothing to undo"

- **Owner:** Small
- **Priority:** P3. Architecture review 2026-12-18. A change of the `Session` contract: the owner decides first, and the
  orchestrator gives the decision ID in the card.
- **Depends on:** P9-34
- **Decision:** to be assigned (change of `Session::undo` and `Session::redo`)
- **Files:** `crates/core/src/session.rs`, `crates/core/src/session/tests.rs`, `crates/tui/src/**` (the callers of
  `undo` and `redo`), `docs/tech/architecture/**` (the `Session` contract), tests
- **Problem:** `Session::undo` returns `false` both at the start of the history and when the replay of the log fails
  (`let Ok(..) = replay(..) else { return false }`), and `redo` does the same when the logged move is refused. A failure
  means the log and the deal no longer agree, which is a broken rule of the engine; the interface shows it as "nothing to
  undo" and nothing is logged.
- **Scope:** `undo` and `redo` tell the two cases apart (for example `Result<bool, RestoreError>`, or an enum with a
  reason); the application logs the broken case once with `tracing` and shows the message it shows for a damaged save.
  The core stays free of logging.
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
- **Acceptance:** each module is in the table; the proposal names a real place in the code for each boundary it draws;
  nothing is proposed only because a book says so.

### O-204 — What the clean-code review of 0.8 left

- **Owner:** Small
- **Priority:** P4. Found in the reviews of P8-14 to P8-16 (2026-12-19).
- **Depends on:** P8-17
- **Files:** `xtask/src/curated_seeds/render.rs`, `crates/core/src/curated/table.rs` (generated), `crates/core/src/notation/tests/**`,
  `crates/core/src/{rng.rs,solver/hash.rs}`, `crates/tui/src/screens/variant_ui.rs`, `locales/*/board.toml`, `locales/*/*.toml`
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
- **Acceptance:** all tests pass unchanged; `locale-diff` clean; the curated table is byte-identical apart from its
  header.

## Player, menu music and winter wins (2026-12-23)

Decision T-109. Order: O-206 → O-207, since both change how the time of a piece is counted; O-205, O-208 and O-209 stand on their
own. A card with parts is one pull request per part, unless two parts are small. The rules of `AGENTS.md` for
keys, mouse, colour and ASCII hold for each new control, and each shows its keys as P9-81 does.

### O-205 — Equalizer

- **Owner:** Medium (a), Small (b)
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-81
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

### O-208 — Six pieces for the main menu, drawn by genre

- **Owner:** Small (a), Medium (b to f)
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** —
- **Files:** a: `crates/audio/src/**`, `crates/mst/src/rules/tags.rs`, `src/audio/**`, `docs/tech/architecture/audio.md`,
  `assets/audio/README.md`, tests; b to f: `assets/audio/music/menu_{2..7}.{mst,mid}`, `assets/audio/manifest.toml`
- **Problem:** the main menu has one piece, "First Deal", which plays again and again, whatever genres the player likes.
- **Scope:**
  - **a — The draw:** a menu piece may have a genre next to its tag `main-menu`. The menu draws from the pieces whose genre is switched on
    in the settings; "First Deal" has no genre and is always in the draw. The piece is drawn when the menu opens and again at its end, never
    the same one twice in a row when there is another. A genre switched off while its piece plays in the menu acts as it does in the
    game. The player window shows the genre and "Main menu".
  - **b — Pop**, one piece.
  - **c — Jazz**, one piece.
  - **d — Electro**, one piece.
  - **e — Calm**, one piece.
  - **f — Winter holidays**, two pieces: two old carols that are not among the eight of P9-66, named with their origin in the PR before they are
    written; the rules of P9-66 for melodies in the public domain hold.
  - The rules of "Every piece" (`phase-07.md`) hold for all six, and each may be calmer than a piece for the game: it stands behind reading
    and choosing.
- **Acceptance:** a: tests with every genre off but one, with a genre switched off meanwhile, and that a holiday piece never plays while its genre is
  off; the check that every genre has an in-game piece does not count a menu piece. b to f: `mst check` passes; each sheet
  is reviewed before it is built; WAV files in both timbres for the owner; the PR states the size change.

### O-209 — Two winter wins: Fireworks Eve and Eve of Yule

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-23.
- **Depends on:** P9-56
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/settings/**`,
  `crates/tui/src/screens/settings/**`, `crates/mst/src/rules/tags.rs`, `src/audio/**`, `assets/audio/win/**`,
  `assets/audio/manifest.toml`, `locales/*/{common,settings}.toml`, `docs/tech/architecture/**`, tests
- **Scope:**
  - **a — The choice:** Win celebration gets the value "Winter holidays", which draws one of the two. Random includes them only while the music
    genre "Winter holidays" is on, so nobody meets them unasked (T-104).
  - **b — Fireworks Eve:** the last seconds before midnight on a clock over a town in snow, then the fireworks. Every win already ends with
    fireworks, so the clock and the town are what makes this one different.
  - **c — Eve of Yule:** a fireplace with a burning log, stockings and snow behind the window. The fire moves, and the fireworks are seen through
    the window.
  - Each has its own win piece of 8 to 15 seconds under the rules of the other win pieces, its caption and its frames in Unicode (WGL4) and
    ASCII of the same width, with colours from theme tokens only. The animation lasts at most 4 seconds; with reduced motion the last frame
    stands at once.
  - The owner sees a sketch of the frames before the pieces are written.
- **Acceptance:** snapshots of both in Unicode and ASCII; tests for the choice, for Random with the genre on and off and for reduced motion; an
  old save keeps its celebration; the player window lists both pieces; a click or a key skips the animation as before.
