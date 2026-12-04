# Phase 8 (0.8) — Player documentation, Russian cards and Canfield

Goal: the player documentation (the wiki pages and the player site) and the stable release procedure are written against the features built so far; the Russian card style and the Canfield game are added. Version 0.8.x.

Exit criteria:

- P7-02 and P7-03 are DONE, and the micro cards M-30, M-31, M-32 and M-33 are DONE (M-32 covers the card styles);
- P8-04 and P8-05 are DONE;
- the strict gate of the layout linter P8-07 and the MCP wrapper P8-08 are DONE (decision T-44);
- the second set of music, P8-09 to P8-12, is DONE (decision T-55);
- the rest of the Settings review, O-148 and O-152, is DONE (decision T-56);
- the code review, P8-13 to P8-17, and the release files and installers, P8-18 to P8-21, are DONE (decision T-57);
- the build scripts and the download page, P8-24 and P8-25, are DONE (decision T-61);
- the changes to the integration, e2e, architecture and engine tests, P8-22 and P8-26 to P8-28, are DONE (decisions T-58 and T-64);
- the faster checks, P8-45 to P8-51, are DONE (decision T-66);
- the question before Ctrl+C quits, P8-52, is DONE (decision T-67);
- the hints and the end of a game, P8-29 to P8-33, are DONE (decision T-64);
- the JSON snapshot, P8-34 to P8-42, and the reviews of errors and logging, P8-43 and P8-44, are DONE (decision T-65);
- the rest of the interface inventory, O-153 to O-155, is DONE;
- the owner's remarks on the settings and on new games, P8-53 to P8-56, and the faults from the scenario pictures, P8-57, are DONE.

Order of work: the section "Order of work and pairs" below (decision T-68).

Micro cards in this phase (micro.md): M-30, M-31 and M-33 (READY), M-32 (DRAFT until P5-02 is merged, which phase 4 does).

## Order of work and pairs

Owner, 2026-12-04, decision T-68: the phase takes as little time as possible. The cards that make every later card cheaper come
first (checks, developer tools, tests), and small cards that touch the same files share one pull request, because the branch,
the review and the CI cost the same for a small change as for a large one. The 59 cards become 46 pull requests.

**Three places.** Two lanes, A and B, change code. The third place is for cards that only write a document and run no `cargo`:
P8-34 and P8-18 during step 1, P8-13 during step 4. The orchestrator finalizes the draft of P8-05 by the end of step 2. A lane that
waits takes the next card of the list "Fillers".

| Step | Lane A, in this order | Lane B, in this order | Why here |
|---|---|---|---|
| 1. Faster checks, developer tools | **P8-45 + P8-46** → P8-49 → P8-07 | after P8-45 + P8-46: P8-47 → **P8-48 + P8-51** → P8-50 → P8-08 | every later check is shorter; the strict linter and the MCP wrapper help every interface card |
| 2. Tests | P8-22 → P8-27 | after P8-22: P8-26 → P8-28 | later cards write their tests with the shared helpers |
| 3. Interface | **O-148 + P8-54** → P8-53 → **P8-56 + P8-33** | **O-153 + O-154** → **P8-57 + O-155** → **P8-52 + P8-55** | small, visible, and before the super hint and the snapshot change the same screens |
| 4. Engine and snapshot | P8-05 → P8-29 → P8-30 → P8-31 → P8-32 | **P8-35 + P8-36** → **P8-37 + P8-41** → **P8-38 + P8-39** → **P8-40 + P8-42** | Canfield first, so that the hints and the meta files know it |
| 5. Clean code, release | P8-43 → P8-44 → P8-14 → P8-15 → P8-16 → P8-17 | P8-19 → P8-20 → P8-21 → P8-24 → P8-25 → P7-02 | the clean code changes all sources, so beside it run only cards that change none |
| 6. End | P7-03, then the gate | | the documentation describes the final code |

**Fillers**, for a lane that waits in step 1 to 4: O-152 (after P8-22), P8-04, **P8-09 + P8-10**, **P8-11 + P8-12**, and the micro cards.

Rules for a pair:

- One branch and one pull request, named after the first card; the title has both IDs. Each card is its own commit, and the report has
  a part for each.
- `cargo xtask preflight` runs once for each card. Its warnings about files of the other card are expected.
- A card that gets stuck leaves the pair, and the other one is merged alone.

Never at the same time, although the lanes would allow it:

- P8-32 and P8-40 + P8-42: both change the keys, the settings and the board.
- P8-30 and P8-42: both change `crates/core/src/session.rs`.
- A measurement of a faster check and anything else that runs `cargo`. The other lane pauses for it.

## Documentation, card style and game

### P7-02 — Player site and stable release procedure

- **Owner:** Small
- **Depends on:** P0-04, P5-01, M-30…M-33, P8-25
- **Files:** `docs/site/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`
- **Scope:** the build, tag and release pipeline already exists (P0-04). Grow `docs/site/` into the
  player wiki (rules from `docs/wiki/rules/`, installation, controls, decks, accessibility, FAQ),
  add the card fonts to the release assets, and describe the stable release procedure in
  `workflow.md`: version in `metadata.toml` → `main` → promotion → `release.yml` with `stable: true`.
- **Acceptance:** the site builds locally with mdBook; the font files appear in a pre-release made
  from the PR's merge; state plainly what was observed on GitHub.
- **Out of scope:** a browser version of the game.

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
  foundation rule as in the confirmed rules text. A solver only if it stays within the budget of T-29; otherwise the
  winnable option stays off for Canfield and the PR says so. Entry, rules tab and rules page as in P4-10.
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

### P8-08 — Thin MCP wrapper over `--dev-bridge`

- **Owner:** Medium
- **Depends on:** P8-06, P7-07
- **Files:**
  - `dev/mcp-server/**` (new workspace package `oxysol-mcp`, `publish = false`);
  - the root `Cargo.toml` (the workspace member and the new workspace dependencies `rmcp`, `tokio`, `base64`);
  - `deny.toml` (only if a new licence must be allowed; say which);
  - `dev/mcp-server/README.md`;
  - `docs/tech/architecture.md` (package list and dependency direction);
  - `docs/tech/workflow.md`;
  - tests.
- **Scope:**
  - A minimal MCP server over stdio, built on the official Rust MCP SDK (`rmcp`, with `tokio`). It spawns and manages
    `oxysol --dev-bridge` child processes, one per session, built with the dev feature. The game packages never
    depend on this package.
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
  - Every child is killed when the server exits, including on end of input and on error, so no `oxysol` process is
    left behind.
  - Dependencies follow the industry standard (owner 2026-11-21): `rmcp` for the protocol, `tokio` for the process
    and stdio handling, `base64` for image content, `serde` and `serde_json` from the workspace. None of them is
    rewritten by hand. They are added to `[workspace.dependencies]` with exact versions and must pass `cargo deny`.
  - The README shows how to register the server in local agent and IDE configurations: VS Code, Antigravity, Claude
    Code and Gemini CLI.
- **Acceptance:**
  - An integration test starts the server and runs a multi-step session through it: start, keys, a mouse click, a
    resize and a tick. It then captures a PNG and checks the image content's header. It reads the warnings and the
    logs, closes the session, and finds no `oxysol` child still running.
  - `cargo build -p oxysol` and the release build do not build `oxysol-mcp` or pull in its dependencies (shown in the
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

### O-152 — Storage: two windows keep each other's settings

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** none
- **Files:** `src/storage/mod.rs`, `src/storage/sqlite.rs`, `src/storage/settings_merge.rs`, `docs/tech/architecture.md`
- **Problem:** every change writes all settings, so a second window restores its old values over the first window's change, and an older version drops newer fields.
- **Scope:** the storage keeps the settings JSON it last read or wrote. A save reads the stored JSON in the same transaction, replaces only the keys that differ from the kept JSON (nested objects key by key, lists as a whole) and writes the result. Stored JSON that cannot be read is replaced as today.
- **Out of scope:** refreshing the other running window; the saved game.
- **Acceptance:** two storages on one file change different settings and both survive; the same key is won by the last writer; an unknown key survives a save; the first save into an empty database works.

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
  deals than before, Klondike draw 1 and 3 win more; the table is in T-48. A hint stays below 5 ms in a release build.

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
    release build; the result is kept until the next move or undo.
  - The search uses only what the player can know: a move that turns over an unknown card ends the circle, and then nothing is
    claimed. A stock that has been turned through once is known.
- **Acceptance:** tests with a closed circle over the stock, over two columns and over a foundation, and with positions where
  one move out of twenty leads out of the circle; over seeds 0-199 of every variant no position that the solver can still
  win is called lost; texts in every offered locale fit at 100 × 30.

### P8-31 — Solver at work: an animation and a real stop

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-04.
- **Depends on:** O-115, O-137
- **Files:** `crates/core/src/solver/**` (the stop signal only), `src/solver.rs`, `crates/tui/src/solver.rs`,
  `crates/tui/src/app/{deals,search}.rs`, `crates/tui/src/widgets/overlay/**`, `crates/tui/src/screens/{board,stats}/**`,
  `crates/tui/src/glyphs/**`, `locales/*/{board,stats,common}.toml`, `docs/tech/architecture.md` (the solver contract), tests
- **Problem:** while the solver works the screen stands still, and cancelling only drops the answer: the running search goes
  on to the end of its budget and the next question waits behind it.
- **Scope:**
  - **Stop:** the search asks a stop signal from time to time and ends as `Unknown`. The signal comes from outside, so the
    engine still has no clock and no thread, and a search that is not stopped gives the same verdicts and the same numbers of
    positions as before. A stopped search stores no proof.
  - **Animation:** one small widget, the same at every place where the solver works: the search for a winnable deal, the check
    of a chosen deal in the header, the check in the statistics, the check of O-115 and the best move of P8-32. It moves with
    the tick of the interface (200 ms), in Unicode and ASCII, always with a word beside it. With reduced motion it is a still
    sign with the text.
  - **When it takes long:** after about one second the line also says how to stop it (`Esc` in a dialog; a key or button where
    there is none) and how long it has worked. Stopping works at any time and by mouse too.
- **Acceptance:** a stopped search ends within 100 ms in a release build and the next question starts at once; the solver table
  of seeds 0-49 is unchanged and at most 2 % slower; tests with a held solver for every place: the animation moves, stands
  still with reduced motion, the stop is offered and works by keyboard and mouse.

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

## Keyboard

### P8-52 — Ctrl+C asks before it quits

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-04, decision T-67.
- **Depends on:** none
- **Files:** `crates/tui/src/app/event.rs`, `crates/tui/src/app/**` (tests), `crates/tui/src/widgets/overlay/**` (only if the dialog
  must know the key), `locales/*/help.toml` (the text of the key), `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`, tests
- **Problem:** Ctrl+C ends the program at once, and the key lies beside those for undo (Ctrl+Z) and cut or paste.
- **Scope:**
  - Ctrl+C opens the existing dialog that asks whether to quit, on every screen and above every window, also while a text is
    typed, cards are carried or an animation runs. Closing the dialog returns to exactly that state.
  - Ctrl+C in this dialog quits, so the keyboard always leads out. In a window that is too small for a dialog it quits at once.
  - Ctrl+Z stays undo, Ctrl+Y stays redo, Ctrl+X stays without a meaning. The same on Windows, macOS and Linux.
  - Not part of the card: closing the terminal window and Ctrl+Break, which end the program from outside.
- **Acceptance:** tests for the board, the main menu, the settings, an open window, a search field and the too small window; the
  second Ctrl+C quits; the help names the new meaning in every offered language.

## Interface inventory (moved from phase 7)

Found when `docs/tech/ui-inventory.md` was compared with the code (#385); moved from phase 7 on 2026-12-04. O-153 first, then
O-154, because both change code of the theme; O-155 goes with P8-57.

### O-153 — Light theme with color vision: a focus frame that is visible on dialogs

- **Owner:** Small
- **Priority:** P2. Accessibility: the frame is nearly invisible for the players the modes are made for.
- **Depends on:** none
- **Files:** `crates/tui/src/theme/**`, `assets/themes/light.toml`, `docs/tech/ui-inventory.md`, snapshots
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

### P8-55 — New game: the search dialog does not flash

- **Owner:** Small
- **Priority:** P2. Owner report 2026-12-04.
- **Depends on:** none
- **Files:** `crates/tui/src/app/deals.rs`, `crates/tui/src/app/**` (tests), `docs/tech/architecture.md` (only if it describes the dialog)
- **Problem:** with "Winnable deals only" on, a new game opens the search dialog at once and closes it with the first proven
  deal. Mostly that takes a moment, so the dialog flashes and nobody can read it.
- **Scope:**
  - The dialog opens only when the search lasts longer than about 0.5 seconds. Once open, it stays for at least about 1 second,
    also when the deal is found earlier.
  - Esc cancels the search before the dialog opens, too. Other keys and clicks of this time do not reach the old game.
  - Both times are named constants and come from the clock that the tests control.
- **Acceptance:** tests for a quick search (no dialog), a slow one, one that ends just after the dialog opened, Esc before and
  after it opened, and a key pressed in between.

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

## Release files and installers

Owner request 2026-12-02, decision T-57. State of 0.6.23: four targets, each with a normal and a `-portable` archive that
differ only in the file `oxysol.portable`, and no installer. The order is P8-18, then P8-19, P8-20 and P8-21 one at a time,
because they all change `release.yml`, then P8-24 and P8-25 (T-61), and then P7-02, which describes the result.

Files of a release after these cards (owner 2026-12-02):

| System | Processors | Installer | Portable archive |
|---|---|---|---|
| Windows | x86-64, ARM64 (new) | yes | yes |
| Linux | x86-64, ARM64 | `.deb` and `.rpm`, with sound | yes, static, without sound (T-18) |
| macOS | ARM64 only | yes | yes |

Beside them stay `SHA256SUMS`, the attestations and the SBOM files. The normal archive repeats the portable one, so each of
the cards P8-19 to P8-21 removes it for its system, together with its links on the site and in the README.

### P8-18 — Review of the release files and choice of the tools

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** none
- **Files:** `docs/tech/release-files.md` (new)
- **Scope:**
  - Download the files of the latest release and check each: name, contents, size, licenses, fonts, checksum and attestation. Say how the list can get shorter and clearer for a player, for example where the SBOM files go. The goal is an installer and a portable build for each of the five systems (T-61): Windows, Linux and macOS on ARM64, Windows and Linux on x86-64.
  - Choose the tools, with the present facts and licenses. Windows: Inno Setup or WiX (MSI). Linux: `.deb` and `.rpm`. macOS: `.pkg`, a Homebrew tap, or both. The game runs in a terminal, so each choice says how the player starts it: a menu entry that opens a terminal, the PATH, or both.
  - **Signing costs nothing and needs little work (owner).** Windows: check whether the project can get free signing for open source, such as the SignPath Foundation, what it asks for and what the work in CI is. macOS: check what is possible without the paid Apple program, what the player then sees, and whether a Homebrew tap avoids the warning. Where nothing is free, the file stays unsigned and the installation page says what the player sees.
  - Check that GitHub's free runners build and test Windows on ARM64.
- **Acceptance:** every statement about a released file comes from that file; every statement about a tool or a service has a link and a date; the choices are recorded in T-57 before P8-19 starts.

### P8-19 — Windows: ARM64 build and installers

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-18
- **Files:** `packaging/windows/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/tech/decisions.md`, `docs/site/src/**`, `README.md`
- **Scope:**
  - A new target `aarch64-pc-windows-msvc` in the release matrix, built with sound like x86-64 (updates T-25).
  - An installer for each processor, made with the tool chosen in P8-18. It installs for the current user without administrator rights, and adds a Start menu entry that opens the game in a terminal, an entry in "Installed apps" and, as options, the PATH and the card font.
  - An update installs over the old version. Saved games, statistics and settings stay after an update and after removal, and the text of the uninstaller says where they are.
  - The portable archive stays and never touches the system folders. The normal archive goes.
  - Checksums and attestations like the other files, and signing if P8-18 found a free way.
- **Acceptance:** CI installs silently on both processors, runs `oxysol --version` and removes the program, and the game's data is still there; the owner tries the x86-64 installer on a real Windows before the stable release.

### P8-20 — Linux: `.deb` and `.rpm` packages with sound

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-19
- **Files:** `packaging/linux/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/tech/decisions.md`, `docs/site/src/**`, `README.md`
- **Scope:**
  - Packages for x86-64 and ARM64 with the program, a menu entry with `Terminal=true` and an icon, the licenses and the card font.
  - The packages have sound (updates T-18): a glibc build that depends on the system's ALSA library, built on a system old enough for the supported versions of Debian, Ubuntu and Fedora. The PR names the oldest ones.
  - The static portable archive stays for other distributions, still without sound, and the installation page says so. The normal archive goes.
- **Acceptance:** CI installs each package in a clean container of its distribution, runs `oxysol --version` and removes it; the package names its dependencies correctly; without a sound device the game starts and shows that sound is not available.

### P8-21 — macOS: installer

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-20
- **Files:** `packaging/macos/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/site/src/**`, `README.md`
- **Scope:** the form chosen in P8-18, for ARM64 only. Without a paid certificate the installation page says what macOS shows and how the player opens the file. The portable archive stays, the normal archive goes.
- **Acceptance:** CI installs it on a macOS runner, runs `oxysol --version` and removes it. Nobody here has a Mac, so the PR says plainly what was not tried by hand.

### P8-24 — Build scripts: every portable build, also for systems without a release

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decision T-61.
- **Depends on:** P8-21
- **Files:** `build/**`, `.github/workflows/{release,main}.yml`, `docs/tech/workflow.md`, `docs/site/src/**`
- **Scope:**
  - `build/install.sh` and `build/install.ps1` already check the dependencies. The check grows: the Rust version is the one
    in `rust-toolchain.toml`, the chosen target is installed, and everything else that target needs is there (C compiler,
    linker, ALSA headers, musl tools). It names each missing part and the command that installs it.
  - New scripts `build/portable.sh` and `build/portable.ps1` make the portable archive for a named target. Targets: the five
    released ones, and three that are never released: macOS on x86-64, Windows on 32-bit x86 and FreeBSD on x86-64. Each
    script builds what its system can build and says for the others which system is needed.
  - `release.yml` makes its portable archives with the same scripts, so the contents are described in one place.
  - `build/README.md` is written for someone who has never built a program: which script for which system, what the check
    prints, how long it takes, where the result is, a table of all eight targets (released or not, sound or not, tested or
    not), and the usual errors with their solutions.
- **Acceptance:** CI builds the five released targets with the scripts and starts each program with `--version`; macOS on
  x86-64 and 32-bit Windows are built in CI at least once, and FreeBSD in a virtual machine if a free one is available. The
  README says for each target what was really tested. A missing dependency gives a clear message and a non-zero exit code.

### P8-25 — Player site: a download page for people who have never used a terminal

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decision T-61.
- **Depends on:** P8-24
- **Files:** `docs/site/**`, `.github/workflows/release.yml`, `README.md`, `docs/tech/workflow.md`
- **Scope:**
  - The landing page has a download link. The download page shows first the file for the visitor's system, with all
    others below it; without JavaScript the full list is there. Where the browser does not tell the processor, the page
    helps the visitor to choose.
  - Every button downloads the file itself, not the release page. The release workflow inserts the version into the links
    and fails when a linked file is not in the release.
  - Two choices in plain words: "Install" (the game appears among the programs and is removed like any other) and
    "Without installing" (unpack the folder and start the game; everything stays in that folder, also on a USB stick).
    Target names such as `x86_64-pc-windows-msvc` are not in the text.
  - For each system: numbered steps from the click to the first game, with the warning the system shows for this file and
    what to do then, how to update and how to remove. Linux says which package fits which distribution and that the
    portable build has no sound.
  - The part about building from source moves to its own page and links to `build/README.md`. All nine languages.
- **Acceptance:** every link is checked against a real release; the page works with the keyboard and at phone width; the
  owner follows the Windows steps on a real computer.
