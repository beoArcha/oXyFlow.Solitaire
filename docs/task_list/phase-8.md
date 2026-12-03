# Phase 8 (0.8) — Player documentation, Russian cards and Canfield

Goal: the player documentation (the wiki pages and the player site) and the stable release procedure are written against the features built so far; the Russian card style and the Canfield game are added. Version 0.8.x.

Exit criteria:

- P7-02 and P7-03 are DONE, and the micro cards M-30, M-31, M-32 and M-33 are DONE (M-32 covers the card styles);
- P8-04 and P8-05 are DONE;
- the layout linter and the MCP wrapper P8-06, P8-07 and P8-08 are DONE (decision T-44);
- the second set of music, P8-09 to P8-12, is DONE (decision T-55);
- the rest of the Settings review, O-148 and O-152, is DONE (decision T-56);
- the code review, P8-13 to P8-17, and the release files and installers, P8-18 to P8-21, are DONE (decision T-57);
- the build scripts and the download page, P8-24 and P8-25, are DONE (decision T-61);
- the changes to the architecture, e2e and integration tests, P8-22, are DONE (decision T-58).

Order of work: the documentation cards first, because they describe what the game does; the micro cards M-30…M-33 (`micro.md`) run alongside them. The card style and the game follow. The installers P8-18 to P8-21, the build scripts P8-24 and the download page P8-25 come before P7-02, which describes them. P8-22 comes before P8-14, so that the code review relies on the better tests. The code review P8-13 to P8-17 comes last.

Micro cards in this phase (micro.md): M-30, M-31 and M-33 (READY), M-32 (DRAFT until P5-02 is merged, which phase 4 does).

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
- **Depends on:** P7-05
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

## Developer testing infrastructure: layout linter and a thin MCP wrapper

Owner request 2026-11-21, built on the dev bridge (phase 6, P6-07 to P6-09) and the screenshots (phase 7, P7-06 to
P7-09); decision T-44. Every dev frame is checked by structural lint rules that target the regression classes this
project has actually shipped. O-69 (the window height jumped between tabs), O-70 (a tooltip stayed under a window),
O-73 (two panes both looked focused) and O-84 (footer text ran onto the `Now:` row) each become a rule. A small,
separate MCP server lets AI agents drive play sessions through `--dev-bridge`.

The linter belongs to the dev-gated interface layer, `oxysol-tui` behind the `dev` feature, not to `oxysol-core`.
The engine knows nothing about the screen (AGENTS.md, architecture boundaries). The MCP server is its own package, and
the game binary never depends on it.

### P8-06 — Layout linter: frame trace and the six rules

- **Owner:** Medium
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
    as a new visual-fix card.
  - A default build contains no trace code.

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
- **Depends on:** P8-05, P8-13, O-137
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

### P8-22 — Tests: apply the review to the architecture, e2e and integration tests

- **Owner:** Medium
- **Status:** DRAFT (the scope is the section "Proposed Scope for P8-22" of `docs/tech/test-review.md`; the owner still confirms what is removed)
- **Priority:** P2. Owner request 2026-12-03, decision T-58.
- **Depends on:** P7-53
- **Files:** `tests/**`, `crates/core/tests/**`, `docs/tech/test-review.md`
- **Scope:** the accepted points of the review: add what is missing, improve, merge and remove. One PR per suite: integration, core, architecture, e2e. No change outside the tests; a fault found on the way becomes its own card.
- **Acceptance:** for every removed test the PR breaks the code on purpose once and shows which other test fails; the same is shown for every new test; the number of tests and their time before and after.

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
