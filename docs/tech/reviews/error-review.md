# Error Handling Review and Fix Plan (P8-43)

## Abstract

This review audits error propagation, logging, player-facing messages, error types, lost errors (`.ok()`, `let _ =`, `unwrap_or_default()`, empty match arms, and `.unwrap_or()`), and error-path test coverage across the `oXyFlow.Solitaire` workspace (`src/`, `crates/`, `dev/`). No production code contains `unwrap()`, `expect()`, or `panic!()`, all 38 domain error types use concrete `thiserror` definitions, and most runtime subsystems degrade gracefully without halting play. Ten actionable gaps remain, led by silently suppressed database write alerts when winning a game (`finish_won` runs while `Modal::Win` is open and permanently locks out `write_failed` session alerts), an unreachable recovery path for quarantined corrupt databases at startup, lost secondary startup alerts via `get_or_insert` paired with modal clobbering in `persist_settings`, a misleading storage alert on `clear_history` failure, and hung solver/audio worker polls when a background thread panics. Fixes are grouped into six small pull requests (under ~350 LOC each), with every `docs/tech/architecture.md` contract change and player-facing locale string addition flagged as needing an owner decision.

## Table of Contents

- [1. Scope, Method, and Relationship to Architecture Review P8-13](#1-scope-method-and-relationship-to-architecture-review-p8-13)
- [2. End-to-End Error Flows From Source to Player and Log](#2-end-to-end-error-flows-from-source-to-player-and-log)
- [3. Error Types and Player-Facing Messages](#3-error-types-and-player-facing-messages)
  - [3.1 Concrete Error Types, Source Preservation, and Structural Rules](#31-concrete-error-types-source-preservation-and-structural-rules)
  - [3.2 Player-Facing Error Messages: Clarity, Recovery Guidance, and Alert Hygiene](#32-player-facing-error-messages-clarity-recovery-guidance-and-alert-hygiene)
- [4. Classification of Lost Errors and Fallback Sites](#4-classification-of-lost-errors-and-fallback-sites)
  - [4.1 Wrong: Lost or Silenced Errors With Real Harm](#41-wrong-lost-or-silenced-errors-with-real-harm)
  - [4.2 Needs Comment or Debug Log: Intentional Discards Without Rationale](#42-needs-comment-or-debug-log-intentional-discards-without-rationale)
  - [4.3 Right: Valid Ignored Results, Bounds Saturations, and UI Fallbacks](#43-right-valid-ignored-results-bounds-saturations-and-ui-fallbacks)
- [5. Findings Ranked by Harm and Missing Error Tests](#5-findings-ranked-by-harm-and-missing-error-tests)
  - [5.1 Findings Ordered From Highest to Lowest Harm](#51-findings-ordered-from-highest-to-lowest-harm)
  - [5.2 Untested Error Paths With Real Harm](#52-untested-error-paths-with-real-harm)
- [6. Proposed Fix Pull Requests and Decision Boundaries](#6-proposed-fix-pull-requests-and-decision-boundaries)
  - [6.1 Changes Requiring Owner Decision](#61-changes-requiring-owner-decision)
  - [6.2 Small Pull Requests](#62-small-pull-requests)

---

## 1. Scope, Method, and Relationship to Architecture Review P8-13

This document fulfills card `P8-43` in [`docs/task_list/phase-8.md`](../../task_list/phase-8.md#L1119-L1139) against repository baseline `origin/main` (`1de12bb4`), checked statically against [`AGENTS.md`](../../../AGENTS.md) and [`docs/tech/architecture.md`](../architecture.md).

Method:

- Read-only trace of every error source across all workspace crates (`oxysol`, `oxysol-core`, `oxysol-tui`, `oxysol-audio`, `oxysol-music`, `oxysol-mst`, `oxysol-snapshot`, `oxysol-mcp`) from origin through logging, state recovery, and UI presentation.
- Repository-wide scan of 547 non-test `.rs` files (excluding `tests/`, `*_tests/`, `test_support/`, and `#[cfg(test)]` blocks) for `.ok()`, `let _ =`, `unwrap_or_default()`, `.unwrap_or()`, `.unwrap_or_else()`, empty match arms (`=> {}` / `=> ()`), `unwrap()`/`expect()`, `#[allow(...)]`, and `thiserror` enums/structs. Zero `unwrap()` or `expect()` calls exist in production code (the 7 matches returned by path-based filtering live inside test-helper submodules under `crates/tui/src/events_tests/` and `crates/tui/src/app/listen_tests/`).
- No `cargo` builds or test binaries were run during this analysis; existing coverage claims are based directly on reading the test modules.

Overlap with P8-13 (`docs/tech/reviews/code-review.md` on `origin/docs/P8-13-architecture-review`, PR #630):

- P8-13 §2.1 already covers `Pyramid::draw_or_recycle` returning `MoveError::StockEmpty` when passes are exhausted (`crates/core/src/games/pyramid/rules.rs`) and the resulting duplicate simulation probes in [`crates/tui/src/screens/board/moves_reasons.rs`](../../../crates/tui/src/screens/board/moves_reasons.rs#L160). This review does not repeat P8-13's engine finding and cites only the `.ok()?` error-discard aspect on `Session::restore` in §4.1.
- P8-13 §2.3 covers `Storage::history()` cloning the full history vector on every query; this review adds only the error-logging and alert behavior around failed `history()` calls.

---

## 2. End-to-End Error Flows From Source to Player and Log

The table below traces every subsystem from error origin to final disposition, followed by specific path notes where subtlety exists.

| Subsystem | Origin | Who Decides | What Player Sees | What Is Logged | Game Data After Error |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **DB open & migrate** | [`open_database`](../../../src/storage/open.rs#L17-L28), [`SqliteStorage::open`](../../../src/storage/sqlite.rs) | [`main::start`](../../../src/main.rs#L118-L121) | Localized `cli.storage_failed` + `--log` path on stderr; exits `1` | `oxysol::critical` `error!` (`"the database cannot be opened"`) | Corrupt file moved to `<db>.corrupt`; app stops (does not fall back to `MemoryStorage`) |
| **Startup settings / save / latest** | [`App::load_stored_state`](../../../crates/tui/src/app/build.rs#L147-L184) | `App` | `common.error.settings_load` or `common.error.resume` alert (secondary alerts dropped) | `warn!` once per failed read | Defaults used; corrupt/incompatible save deleted from DB via `discard_unusable_save` |
| **Runtime autosave / finish / restart** | [`persist.rs`](../../../crates/tui/src/app/persist.rs#L53-L189), [`lifecycle.rs`](../../../crates/tui/src/app/effects/lifecycle.rs#L65-L81) | `App::note_write` | First failure opens `common.error.storage` **unless a modal is open** | `warn!` once until `write_failed` stays `true` forever | Continues in memory; if `start_game` failed, `id` is `None` so history/save never persist |
| **Settings save / Clear history** | [`settings.rs`](../../../crates/tui/src/app/effects/settings.rs#L74-L90), [`navigation.rs`](../../../crates/tui/src/app/effects/navigation.rs#L75-L86) | `App` | Unconditional `Modal::alert("common.error.storage")` (overwrites open modal) | `warn!` once until settings save succeeds (or per click for clear) | Holds in memory for settings; old history stays on disk on clear failure |
| **Stats / Achievements / Menu history read** | [`navigation.rs`](../../../crates/tui/src/app/effects/navigation.rs#L53-L100), [`records.rs`](../../../crates/tui/src/app/records.rs#L77-L84) | `App` + Screen | Inline `Token::Error` text on Stats/Achievements; zero on MainMenu/personal best | `warn!` per load/navigation (`refresh_menu_history` repeats) | Read-only screens stay empty/zero; gameplay unaffected |
| **Counters & Achievement observers** | [`counters.rs`](../../../crates/tui/src/events/counters.rs#L58-L69), [`achievements.rs`](../../../crates/tui/src/events/achievements.rs#L129-L176) | Observers | Nothing | `warn!` once per observer (`error_logged`) | Remaining counters/achievements stay unpersisted for the session |
| **CLI, Paths, `--new-window`, Logging** | [`cli.rs`](../../../src/cli.rs), [`paths.rs`](../../../src/paths.rs), [`new_window.rs`](../../../src/new_window.rs), [`logging.rs`](../../../src/logging.rs) | `main` (`run` / `start`) | Usage/window exits `2` (`cli.*` on stderr); missing paths exits `1`; log failure warns stderr & continues | `logging` skipped silently (only stderr notice) when log cannot open | Fails fast cleanly before UI except logging, which continues without file log |
| **Panic hook & Terminal loop** | [`panic_hook.rs`](../../../src/panic_hook.rs), [`terminal.rs`](../../../crates/tui/src/terminal.rs) | Hook / `main::start` | Terminal restored cleanly; panic banner + log path on stderr; loop error prints `cli.run_failed` (`1`) | Panic logged via `tracing::error!` / flushed handle; `TuiError` logged `error!` | Process exits; last autosave before panic remains in SQLite |
| **Board / Stats Export** | [`FileExporter`](../../../src/snapshot/file.rs), [`app/export`](../../../crates/tui/src/app/effects/navigation.rs) | `Board` / `App` | Short status message (`board.status.export_failed`) inside `Now:` row | `warn!` (`"game snapshot could not be exported"`) | Game continues untouched; nothing written unless file created cleanly |
| **Audio (library, device, reopen)** | [`crates/audio/src/player.rs`](../../../crates/audio/src/player.rs), [`reopen.rs`](../../../crates/audio/src/player/reopen.rs), [`worker.rs`](../../../crates/audio/src/player/worker.rs) | `audio::create_with_seed` + `Player` | Audio toggles show `(Unavailable)` (`AudioStatus::NoDevice` or `StyleFailed`) | `warn!` on init/device loss/reopen failure | Game plays muted; background reopen retries every 2 s if device was lost |
| **Clipboard (Win32 / OSC 52)** | [`src/clipboard.rs`](../../../src/clipboard.rs) | Board / Stats screen | Inline status error (`board.status.seed_copy_failed` / `stats.copy_failed`) | `warn!` on clipboard write failure | System clipboard unchanged; game continues |
| **Console, Display, Sizing, Font, Priority** | [`src/console/`](../../../src/console.rs), [`src/priority.rs`](../../../src/priority.rs), [`app/display.rs`](../../../crates/tui/src/app/display.rs), [`app/font.rs`](../../../crates/tui/src/app/font.rs), [`app/priority.rs`](../../../crates/tui/src/app/priority.rs) | `App` + Console backend | Font shows `Unavailable`/`Refused`/`NotRegistered` in Settings; fullscreen/priority note mismatch or disable cleanly | `warn!` on font/fullscreen/priority failure; sizing ignores failure | Original console state restored on exit; failed `restore_face` keeps `before` face |
| **Solver threads** | [`src/solver.rs`](../../../src/solver.rs), [`app/winnable.rs`](../../../crates/tui/src/app/winnable.rs), [`app/search.rs`](../../../crates/tui/src/app/search.rs) | `ThreadSolver` + `App` | Spawn failure uses `NoopSolver` (`Unknown`); thread death after submit **hangs search/check** | `warn!` on spawn or `send` failure | `winnable` remains unknown; in-flight queries stall if thread panics |
| **Themes, Card styles, i18n, Celebrations** | [`src/theme.rs`](../../../src/theme.rs), [`theme/manifest.rs`](../../../crates/tui/src/theme/manifest.rs), [`card_style/manifest.rs`](../../../crates/tui/src/card_style/manifest.rs), [`i18n.rs`](../../../crates/tui/src/i18n.rs) | `App::new` / boot checks | `settings.theme.user_missing` / `user_unreadable` / `user_low_contrast` alert (if slot free) | `warn!` on user theme issue; built-in assets & i18n keys validated by tests | Built-in fallback theme keeps UI legible (`Dark`) |
| **Core Engine, Board Rules, Dev-Bridge, MCP** | [`crates/core`](../../../crates/core/src/moves.rs), [`play_code.rs`](../../../crates/tui/src/screens/board/play_code.rs), [`src/dev_bridge/`](../../../src/dev_bridge/error.rs), [`dev/mcp-server/`](../../../dev/mcp-server/src/error.rs) | `BoardScreen` / Bridge / MCP | `MoveError` mapped to status/guide explanation; Bridge/MCP return structured JSON errors | `MoveError` never logged as `ERROR`; Bridge protocol errors logged to diagnostic event buffer / stderr | Engine invariant preserved; illegal moves mutate nothing |

Key flow observations:

1. **Corrupt database recovery is half-wired (`open_database` vs `main::start`)**: [`open_database`](../../../src/storage/open.rs#L17-L28) specifically quarantines a corrupt SQLite file to `<name>.corrupt` so *"the next open starts empty"*, yet it still returns `Err(fault)`. [`main::start`](../../../src/main.rs#L118-L121) treats every `SqliteStorage::open` error as fatal (`AppError::Storage`, exit `1`). On launch 1, the user sees a fatal error and exit even though the file was already quarantined; on launch 2, the game silently opens a fresh database with no alert telling the user their old data was quarantined. Meanwhile, [`crates/tui/src/storage/memory.rs`](../../../crates/tui/src/storage/memory.rs#L1) explicitly documents itself as *"the fallback when no database opens"*, yet `src/main.rs` never falls back to `MemoryStorage`.
2. **Win-time autosave errors collide with `Modal::Win` (`effects.rs`, `moves.rs`, `persist.rs`)**: `BoardScreen::settle` opens `Modal::Win` immediately as an `Effect::Open` inside [`effects::apply`](../../../crates/tui/src/app/effects.rs#L25-L33). Immediately afterwards, line 32 calls `self.sync_board()`, which triggers [`App::finish_won`](../../../crates/tui/src/app/persist.rs#L84-L105). Because `self.modal` is already `Some(Modal::Win(_))`, `note_write`'s check `if self.modal.is_none()` at [`persist.rs:186`](../../../crates/tui/src/app/persist.rs#L186) suppresses `Modal::alert("common.error.storage")` while still setting `self.write_failed = true` — silently hiding the win-save / `clear_game` failure and disabling all future persistence alerts for the session.
3. **`start_logging` drops its underlying `LoggingError` (`main.rs:82-90`)**: When `logging::start` fails, [`start_logging`](../../../src/main.rs#L82-L90) ignores the `LoggingError` value (`Err(_) =>`) and prints only `cli.log_unavailable` with the path, giving neither stderr nor tests visibility into *why* log setup failed (permissions vs directory creation vs existing file error).
4. **Spawn order in audio startup (`player.rs:79`)**: [`crates/audio/src/player.rs`](../../../crates/audio/src/player.rs#L79) spawns `ReopenWorker` before verifying the initial style/library build, so a permanent `PlayerError::Library` creates and immediately drops the background reopen worker thread.

---

## 3. Error Types and Player Messages

### 3.1 Concrete Error Types, Source Preservation, and Structural Rules

Across the 547 non-test `.rs` files, there are **38 error enums/structs** using `thiserror` (plus 1 serializable DTO `dev/bridge::manifest::ErrorEntry`). Compliance with [`AGENTS.md`](../../../AGENTS.md):

- **No `anyhow` or `Box<dyn Error>` in APIs**: Verified clean.
- **`String` as an error type**: Every public API returns a concrete `thiserror` type. One crate-internal helper, [`dev/mcp-server/src/tools.rs`](../../../dev/mcp-server/src/tools.rs#L197) (`pub(crate) fn validate(&self) -> Result<(), String>`), uses `Result<(), String>` inside MCP argument validation (wrapped by `McpError` / JSON-RPC tool error at the boundary). Low risk; worth replacing with a small internal `ValidationError` enum only if touched.
- **`source()` preservation across boundaries**:
  - Within `src/` and all library crates, `#[from]` / `#[source]` chains are preserved cleanly (`AppError`, `Fault`, `BridgeError`, `ImageError`, `PlayerError`, `LibraryError`, `SequenceError`, `BuildError`, `ProcessError`, `McpError`, `SnapshotError`).
  - **Intentional boundary**: [`StorageError`](../../../crates/tui/src/storage.rs#L94-L104) maps `Fault::Sqlite` and `Fault::Json` to `Backend { message: String }` and `Corrupt { reason: String }` via [`describe(&fault)`](../../../src/storage/error.rs#L38-L62), keeping `rusqlite` and `serde_json` out of `oxysol-tui`. That boundary satisfies `AGENTS.md` architecture rules cleanly.
- **Unused / un-distinguished variants**:
  - A workspace usage scan confirmed all `thiserror` variants are constructed directly or via `#[from]`.
  - [`StorageError::Io`](../../../crates/tui/src/storage.rs#L97) is distinguished explicitly in storage integration tests (`tests/integration/sqlite_storage/files.rs`), while [`App`](../../../crates/tui/src/app/persist.rs#L177) handles all `StorageError` variants identically via `note_write` except [`load_stored_state`](../../../crates/tui/src/app/build.rs#L168-L172), which matches `Corrupt | Incompatible` before calling `discard_unusable_save`. This distinction is useful and sound.

### 3.2 Player-Facing Error Messages: Clarity, Recovery Guidance, and Alert Hygiene

Checking [`locales/en-US/common.toml`](../../../locales/en-US/common.toml#L90-L94), [`locales/en-US/cli.toml`](../../../locales/en-US/cli.toml), and [`locales/en-US/settings.toml`](../../../locales/en-US/settings.toml):

- **Good messages (clear cause, effect, and recovery)**:
  - `common.error.settings_load` (`"Stored settings could not be read. Defaults are used."`)
  - `common.error.storage` (`"Saving to the database failed. The game continues without saving."`) — accurate *only* for writes during play/settings.
  - `cli.log_unavailable` (`"oXySol cannot write its log file {path}. It continues without a log."`)
  - `settings.desc.console_font_wt`, `console_font_other`, `console_font_missing`, `console_font_refused` — clearly tell the player what works in their terminal vs why a font was blocked.
  - `stats.load_failed`, `achievements.load_failed`, `board.status.export_failed`, `board.status.seed_copy_failed`.
- **Weak / misleading messages or alert behavior**:
  1. **Misleading `clear_history` alert**: [`App::clear_history`](../../../crates/tui/src/app/effects/navigation.rs#L75-L81) reuses `Modal::alert("common.error.storage")` when deleting history fails. Telling the player *"Saving to the database failed. The game continues without saving."* when they clicked **Clear history** misstates both what failed (deletion, not saving) and what state remains (old history is still stored).
  2. **Two independent flags for the same `common.error.storage` modal**: `App` tracks `self.write_failed` in [`persist.rs:181-188`](../../../crates/tui/src/app/persist.rs#L181-L188) (never reset on subsequent `Ok(())`) alongside `self.settings_write_failed` in [`effects/settings.rs:80-90`](../../../crates/tui/src/app/effects/settings.rs#L80-L90) (reset on `Ok(())`). If storage turns read-only globally, the player sees `"Saving to the database failed..."` twice (once on board write, once on settings write); conversely, if a transient board write fails once and later recovers, `write_failed` stays `true` forever and conceals a later permanent failure.
  3. **Dropped startup alerts and modal clobbering**: [`load_stored_state`](../../../crates/tui/src/app/build.rs#L157-L166) and [`check_user_theme`](../../../crates/tui/src/app/build.rs#L186-L221) use `.get_or_insert(...)`, silently dropping secondary alerts (`common.error.resume` or `settings.theme.user_*`) if `common.error.settings_load` already claimed `self.modal`. In the opposite direction, [`persist_settings`](../../../crates/tui/src/app/effects/settings.rs#L89) calls `self.open_modal(...)` unconditionally; changing a quick-option toggle inside `Modal::Quick` or muting in `Modal::Win` when a write fails overwrites the player's active dialog (see [`quick.rs:9-37`](../../../crates/tui/src/app/quick.rs#L9-L37)).
  4. **Repetitive `history()` warnings on Main Menu**: [`App::refresh_menu_history`](../../../crates/tui/src/app/effects/navigation.rs#L91-L95) emits `tracing::warn!` every time the player returns to the main menu while history is unreadable, rather than latching like `CounterObserver` / `AchievementObserver`.
  5. **Collapsed audio failure reason**: Both `PlayerError::Format`, `Config`, and `Build` collapse to `AudioStatus::NoDevice`, while only `PlayerError::Library` maps to `AudioStatus::StyleFailed`. In Settings (`values.rs`), both disable audio rows with `(Unavailable)`, without surfacing which sound style failed when `StyleFailed` occurred (acceptable since detailed cause is in the log, though worth noting).

---

## 4. Classification of Lost Errors and Fallback Sites

Every `.ok()`, `let _ =`, `unwrap_or_default()`, empty match arm (`=> {}` / `=> ()`), and semantic `.unwrap_or()` outside tests (`tests/`, `*_tests/`, `test_support/`, `#[cfg(test)]`) is classified below.

> **Path note:** `crates/tui/src/accessibility_tests/`, `crates/tui/src/events_tests/`, and `crates/tui/src/app/listen_tests/` hold non-test-named support modules under `*_tests/` directories (`board.rs`, `footer.rs`, `ends.rs`, `icon.rs`, etc.). They are test-only modules compiled under `#[cfg(test)]` and are excluded from production defects.

### 4.1 Wrong: Lost or Silenced Errors With Real Harm

1. **Modal guard swallows win-time DB failure and latches `write_failed` ([`crates/tui/src/app/persist.rs:186`](../../../crates/tui/src/app/persist.rs#L186))**:
   When `finish_won` fails while `Modal::Win` is open, `if self.modal.is_none()` suppresses `WRITE_FAILED_ALERT` while `self.write_failed` stays `true`. Wrong — player is never told their win or saved-game removal failed, and subsequent session saves never alert.
2. **Thread panic / channel disconnect silently ignored in solver `poll()` ([`src/solver.rs:113`](../../../src/solver.rs#L113))**:
   `while let Ok(answer) = self.answers.try_recv()` ignores `TryRecvError::Disconnected`. Contrary to [`ThreadSolver`'s contract](../../../src/solver.rs#L121-L122), if a worker panics while evaluating an already-submitted job, `poll()` returns `Vec::new()` instead of `Proof::Unknown` for in-flight IDs, leaving winnable-deal searches ([`search.rs`](../../../crates/tui/src/app/search.rs)) and position checks stuck indefinitely until user cancellation.
3. **Reopen worker channel disconnect silently ignored ([`crates/audio/src/player/worker.rs:103`](../../../crates/audio/src/player/worker.rs#L103))**:
   `self.res_rx.try_recv().ok()` discards `TryRecvError::Disconnected`. Coupled with [`reopen.rs`](../../../crates/audio/src/player/reopen.rs), a crashed audio-reopen thread stays unnoticed and `maybe_start_reopen` keeps attempting `req_tx.send` every 2 seconds without logging disconnect or stopping retries.
4. **Lost `start_game` error identity in `lifecycle.rs` ([`crates/tui/src/app/effects/lifecycle.rs:69`](../../../crates/tui/src/app/effects/lifecycle.rs#L69))**:
   `let id = recorded.as_ref().ok().copied();` discards the `Err` side temporarily before line 81 calls `self.note_write(recorded.map(drop), ...)`. While `note_write` does inspect the result, if `Modal::Quick` or another modal is open (or if `write_failed` was previously latched by an unrelated failure), the `start_game` failure alert is dropped while the new game runs with `game_id == None` (meaning zero autosave and zero history recording on win). Partially mitigated once [`persist.rs:186`](../../../crates/tui/src/app/persist.rs#L186) is fixed with an alert queue.
5. **Startup alert suppression via `.get_or_insert(...)` ([`crates/tui/src/app/build.rs:165, 193, 199, 217`](../../../crates/tui/src/app/build.rs#L165))**:
   Secondary startup alerts (`common.error.resume`, `settings.theme.user_*`) are discarded without queuing if `common.error.settings_load` opened first.
6. **Dropped `RestoreError` in board hint probe ([`crates/tui/src/screens/board/moves_reasons.rs:160, 240`](../../../crates/tui/src/screens/board/moves_reasons.rs#L160))**:
   `Session::restore(session.record()).ok()?` discards any `RestoreError` from cloning/replaying the active session for Pyramid's reason probe. Already flagged structurally in P8-13 §2.1; any remaining helper probe that calls `Session::restore` should at minimum log or debug-assert on unexpected `Err`.
7. **Quarantine-then-abort & ignored `LoggingError` ([`src/storage/open.rs:22-25`](../../../src/storage/open.rs#L22-L25), [`src/main.rs:85, 118-121`](../../../src/main.rs#L85))**:
   `start_logging` discards `Err(LoggingError)` without printing its reason on stderr (`Err(_) =>`), and `open_database` quarantines a corrupt DB yet still aborts `main::start` instead of alerting in-TUI or allowing immediate fresh recovery (needs owner decision; see §6.1).

### 4.2 Needs Comment or Debug Log: Intentional Discards Without Rationale

These discards behave acceptably in practice, so the game keeps working, but lack an explanatory `tracing::debug!` log or brief rationale (recall [`AGENTS.md`](../../../AGENTS.md) forbids ordinary comments inside function bodies unless using `///` on helpers or structured tracing):

| Location | Expression | Actual Effect | Recommended Addition |
| :--- | :--- | :--- | :--- |
| [`src/console/sizing.rs:46`](../../../src/console/sizing.rs#L46) | `let _ = win::apply_window_size(&handle, target, false);` | Best-effort initial console widening; terminal stays usable at existing size if resize fails | Log `tracing::debug!` or helper-doc `apply_window_size` when `Err` / `false` |
| [`src/console/sizing/win.rs:233`](../../../src/console/sizing/win.rs#L233) | `let _ = resize_with_vt(handle.stdout.0, target);` | Best-effort VT fallback after `SetConsoleWindowInfo` succeeds/fails | Log `tracing::debug!` on VT write failure |
| [`src/console/card_font.rs:101`](../../../src/console/card_font.rs#L101) | `Err(_) => before` in `restore_face` | Restores original font dimensions if current font size cannot be read on exit | Log `tracing::debug!(%error, ...)` on `Err(error)` |
| [`src/console/font.rs:109, 112`](../../../src/console/font.rs#L109) | `.ok()` in `FontZoom::cell_size` | Returns `None` if Win32 console font size cannot be queried (`CardFontState::Unavailable`) | Log `tracing::debug!` on API error so Windows Terminal / ConPTY diagnosis is in the log |
| [`src/paths.rs:90`](../../../src/paths.rs#L90) | `std::env::current_exe().ok()?` | Falls back from portable check to OS data directory cleanly | Add `///` on `executable_dir` noting non-portable fallback when executable path is unavailable |
| [`src/logging.rs:54-55`](../../../src/logging.rs#L54) | `.parse::<Level>().ok().unwrap_or(Level::INFO)` | Unknown `OXYSOL_LOG` env level defaults to `INFO` | Acceptable; note `///` or `eprintln!` only if user explicitly sets bogus env value (optional) |
| [`src/dev_bridge/script.rs:254`](../../../src/dev_bridge/script.rs#L254) | `response.error.unwrap_or_default()` | Maps missing error string on failed bridge step to `""` | Provide a non-empty fallback constant like `"command failed without message"` |
| [`crates/tui/src/app/snapshot/screen.rs:244`](../../../crates/tui/src/app/snapshot/screen.rs#L244) | `action.label_key().strip_prefix("help.action.").unwrap_or_default()` | Returns `""` if a help key lacks the expected prefix | Keep or enforce prefix in action tests |

### 4.3 Right: Valid Ignored Results, Bounds Saturations, and UI Fallbacks

All remaining occurrences from the 547-file scan are correct by design:

- **Last-ditch shutdown / panic / destructor cleanups**:
  - [`src/panic_hook.rs:58`](../../../src/panic_hook.rs#L58) (`let _ = out.write_all(...)` inside panic hook — panicking inside panic handler would abort).
  - [`src/console/sizing/win.rs:87`](../../../src/console/sizing/win.rs#L87) (`let _ = CloseHandle(self.0)` in RAII `Drop`).
  - [`src/console/sizing/win.rs:103`](../../../src/console/sizing/win.rs#L103) (`u16::try_from` for Win32 negative coordinates before bounds check).
- **Optional environment / CLI / input parsing that returns `Option` or explicit errors**:
  - [`src/cli.rs:95-96`](../../../src/cli.rs#L95-L96) (`parse_size` returns `Option`, turned into `CliError::InvalidSize`).
  - [`src/main.rs:74, 96, 169, 207, 238`](../../../src/main.rs#L74), [`src/new_window.rs:93, 95`](../../../src/new_window.rs#L93): optional env vars (`std::env::var(...).ok()`).
  - [`src/dev_bridge/input_map.rs:208`](../../../src/dev_bridge/input_map.rs#L208), [`src/dev_bridge/offered.rs:84`](../../../src/dev_bridge/offered.rs#L84), [`src/dev_bridge/script.rs:313, 319`](../../../src/dev_bridge/script.rs#L313): `input_map` returns `None` -> `ProtocolError`; `offered.rs:84` feeds `.ok_or(ProtocolError::UnnameableTheme(theme))`; `script.rs:319` probes JSON status line.
  - [`crates/tui/src/card_style/manifest.rs:31`](../../../crates/tui/src/card_style/manifest.rs#L31): feeds `.ok_or_else(|| CardStyleError::RegistryCode { ... })?` immediately at line 34.
  - [`crates/audio/src/style.rs:36`](../../../crates/audio/src/style.rs#L36) & [`crates/tui/src/i18n/locale.rs:198`](../../../crates/tui/src/i18n/locale.rs#L198): partial parser probes with safe fallback.
- **No-op `let _ =` in trait default / null platform stub**:
  - [`crates/tui/src/app/font.rs:94, 102, 109`](../../../crates/tui/src/app/font.rs#L94): `NullConsoleFont` no-op trait impl for non-console terminals.
  - [`crates/tui/src/widgets/language_picker/draw.rs:277`](../../../crates/tui/src/widgets/language_picker/draw.rs#L277): unused parameter stub.
- **Collision loop in exporter**:
  - [`src/snapshot/file.rs:107`](../../../src/snapshot/file.rs#L107): `Err(error) if error.kind() == ErrorKind::AlreadyExists => {}` probes `<stem>-1..N` until free slot or `ExportError::NoFreeName`.
- **Intentional non-error `unwrap_or` / `unwrap_or_default` in core, music, audio, and UI rendering**:
  - **Engine & Solver (`crates/core`)**: [`Session`](../../../crates/core/src/session.rs#L149) slice `.get(..cursor).unwrap_or_default()`, solver `u8`/`u32`/`usize` bit-packing and heuristic clamps in `crates/core/src/solver/**`, `crates/core/src/games/{finish,progress,mod}.rs`, `crates/core/src/rules.rs:112-114`, `crates/core/src/notation/pile.rs:65`, `crates/core/src/achievements/counters.rs:93`. All operate on valid in-memory snapshots or explicit `?` / `0` bounds where overflow saturates safely.
  - **MST & Music (`crates/mst`, `crates/music`, `crates/audio`)**: optional header tag probes in `crates/mst/src/headers/{fields,time_order}.rs`, `bars/item.rs`, `compile.rs`, `playlist.rs:78`, `manifest.rs:197,221`. Every actual syntax or semantic error returns `MstProblem` / `SequenceError` / `LibraryError`.
  - **UI formatting & keybinding lookups (`crates/tui`)**: `primary_key(...).unwrap_or_default()` across overlays/footer/help/dock renders an empty key label when unbound; `marks.rs:86-87`, `moves_panel.rs`, `moves_panel/entries.rs:232`, `guidance.rs:172` (checked fallbacks on focused cursor/pick), `celebration/picker.rs:79,89`, `stats/format.rs`, `slider.rs:31`, `theme/{builder,low_vision,mod,resolve}.rs`, `storage/memory.rs:82,158`, `headless/actions.rs:78,145`, `stats/check.rs:49`, `main_menu/seed_played.rs:85-86`, `settings/arrows.rs:26`, `app/search.rs:112`.
  - **`dev/mcp-server`**: [`build/cargo.rs:126-162`](../../../dev/mcp-server/src/build/cargo.rs#L126-L162) treats missing `git` metadata as optional `None`; [`offered.rs:100,139,269-284`](../../../dev/mcp-server/src/offered.rs#L100), [`server.rs`](../../../dev/mcp-server/src/server.rs#L117-L403), [`managed/responses.rs:69`](../../../dev/mcp-server/src/managed/responses.rs#L69), [`tools.rs:199,209`](../../../dev/mcp-server/src/tools.rs#L199) safely fall back on optional JSON args / validation guards.
  - **Intentional exhaustive empty match arms**: All remaining 44 matches in `src/storage/settings_merge.rs:19`, `crates/audio/src/engine/{control,listen}.rs`, `crates/core/`, `crates/mst/`, `crates/music/`, `crates/tui/`, and `dev/mcp-server/` are intentional state-machine or UI-event no-ops (documented by pattern name or type).

---

## 5. Findings Ranked by Harm and Missing Error Tests

### 5.1 Findings Ordered From Highest to Lowest Harm

1. **[F-01 · High · Bug] Win-time DB write failure is silenced behind `Modal::Win` and locks out future write alerts**
   - **Location:** [`crates/tui/src/screens/board/moves.rs:287-296`](../../../crates/tui/src/screens/board/moves.rs#L287-L296), [`crates/tui/src/app/effects.rs:25-33`](../../../crates/tui/src/app/effects.rs#L25-L33), [`crates/tui/src/app/persist.rs:84-105, 177-189`](../../../crates/tui/src/app/persist.rs#L84-L105)
   - **How to cause it:** Play to a win when SQLite is read-only, locked, or fails on `write_assist` / `finish_game` / `clear_game` (`settle()` returns `Effect::Open(Modal::win())`, then `effects::apply` runs `sync_board()` -> `finish_won()` while `self.modal` is already `Some(Modal::Win(_))`).
   - **What the player loses:** `note_write` sees `self.modal.is_none() == false`, silently drops `Modal::alert("common.error.storage")`, and sets `self.write_failed = true`. The player believes their win is recorded and saved game cleared, while `games` / `saved_game` remain stale on disk and every later autosave failure in that run is muted too.
   - **Smallest fix:** Enqueue storage alerts into a small `VecDeque<Modal>` when a modal is already open, drain the queue in `close_modal()`, and do not set `write_failed = true` permanently without showing the alert. (**Implementation fix** — behavior already matches `architecture.md`.)

2. **[F-02 · High · Contract/UX] Corrupt database quarantines the file (`*.corrupt`) yet exits with fatal code `1` instead of recovering cleanly**
   - **Location:** [`src/storage/open.rs:17-28`](../../../src/storage/open.rs#L17-L28), [`src/main.rs:118-121`](../../../src/main.rs#L118-L121), [`docs/tech/architecture.md:1327-1328`](../architecture.md#L1327-L1328)
   - **How to cause it:** Corrupt `oxysol.db` on disk and launch `oxysol`.
   - **What the player loses:** On first launch after corruption, `open_database` renames `oxysol.db` to `oxysol.db.corrupt` and *still* returns `Err`, terminating the game with exit code `1`. On second launch, `oxysol` silently opens a brand-new empty DB with zero warning that settings, history, and achievements were moved aside. Similarly, `MemoryStorage` exists in [`crates/tui/src/storage/memory.rs`](../../../crates/tui/src/storage/memory.rs#L1) as a documented fallback when no database opens, yet is never wired in `main.rs`.
   - **Smallest fix:** Either (a) re-open a fresh DB immediately after quarantine and pass a `RecoveredFromCorrupt` flag into `AppDeps` to show an in-TUI alert (`common.error.corrupt_quarantined`), or (b) keep fatal exit on `Corrupt` without silently hiding the quarantine on next launch. (**Needs owner decision** — updates `architecture.md` Persistence contract + new locale key.)

3. **[F-03 · High · Bug] Startup alerts drop secondary errors (`get_or_insert`) while `persist_settings` clobbers open dialogs**
   - **Location:** [`crates/tui/src/app/build.rs:157, 165, 193, 199, 217`](../../../crates/tui/src/app/build.rs#L157), [`crates/tui/src/app/effects/settings.rs:88-89`](../../../crates/tui/src/app/effects/settings.rs#L88-L89), [`crates/tui/src/app/quick.rs:9-37`](../../../crates/tui/src/app/quick.rs#L9-L37)
   - **How to cause it:** (a) Launch with unreadable settings *and* an unreadable save or unreadable `theme.toml`. (b) Toggle audio/aid inside Quick Options (`Modal::Quick`) or mute on `Modal::Win` while `save_settings` fails.
   - **What the player loses:** In (a), the player gets only `common.error.settings_load` and is never told their saved game was discarded or their user theme failed contrast/parsing. In (b), `open_modal(Modal::alert("common.error.storage"))` abruptly destroys their open Win/Quick dialog instead of queuing the notice.
   - **Smallest fix:** Share a single FIFO alert queue on `App` (`push_alert`) used by `build.rs`, `note_write`, `persist_settings`, and `clear_history`, draining the next alert when `close_modal()` closes the current modal. (**Implementation fix**, shared with F-01.)

4. **[F-04 · Medium · Contract/UX] `clear_history` failure displays the wrong alert, and dual `write_failed` flags cause inconsistent alerts**
   - **Location:** [`crates/tui/src/app/effects/navigation.rs:75-81`](../../../crates/tui/src/app/effects/navigation.rs#L75-L81), [`crates/tui/src/app/persist.rs:181-189`](../../../crates/tui/src/app/persist.rs#L181-L189), [`crates/tui/src/app/effects/settings.rs:80-90`](../../../crates/tui/src/app/effects/settings.rs#L80-L90), [`locales/en-US/common.toml:91`](../../../locales/en-US/common.toml#L91)
   - **How to cause it:** Trigger Clear History when SQLite fails (`clear_history` -> `common.error.storage`), or fail a board write once followed by a later recovery and second failure (or fail both board save and settings save).
   - **What the player loses:** Clearing history says *"Saving to the database failed. The game continues without saving"*, leaving the player confused about whether history is intact. Separately, a transient board write locks `write_failed = true` for the rest of the session (unlike `settings_write_failed`, which resets on `Ok(())`), while simultaneous read-only failure shows two identical alerts.
   - **Smallest fix:** Reset `write_failed = false` on successful `save_game` / `finish_game` / `start_game` / `record_restart` / `clear_game` (matching `settings.rs:81` and `architecture.md:1405`, or unify both flags); add a dedicated `common.error.clear_history` key for clear-history failure. (Flag reset/unification = **Implementation fix**; new locale key = **Needs owner decision**.)

5. **[F-05 · Medium · Bug] Solver thread panic leaves in-flight deal searches and winnable checks hung indefinitely**
   - **Location:** [`src/solver.rs:111-117`](../../../src/solver.rs#L111-L117) (contradicts doc on lines [`121-122`](../../../src/solver.rs#L121-L122))
   - **How to cause it:** Any panic inside `prove(&job.query)` after a query was sent drops `answer_sender` inside `work()`. Subsequent calls to `Worker::poll()` see `TryRecvError::Disconnected` and return an empty `Vec`.
   - **What the player loses:** Searching for a winnable deal ([`search.rs`](../../../crates/tui/src/app/search.rs)) freezes forever on `"Seeds tried: N of 40"`, and board/stats winnable checks stay stuck on checking until cancelled manually.
   - **Smallest fix:** Track `in_flight: Vec<(u64, u64)>` (id, generation) inside `Worker` (cleared on `cancel`, removed when an answer arrives); when `try_recv()` returns `Err(TryRecvError::Disconnected)`, log `tracing::warn!` once and emit `Answer { id, proof: Proof::Unknown }` for all remaining current-generation IDs in `in_flight`. (**Implementation fix**.)

6. **[F-06 · Medium · Bug] Audio reopen worker crash leaves `ReopenWorker` silently spinning every 2 seconds**
   - **Location:** [`crates/audio/src/player/worker.rs:102-104`](../../../crates/audio/src/player/worker.rs#L102-L104), [`crates/audio/src/player/reopen.rs:45-53`](../../../crates/audio/src/player/reopen.rs#L45-L53), [`crates/audio/src/player.rs:79`](../../../crates/audio/src/player.rs#L79)
   - **How to cause it:** Reopen worker thread fails to spawn or panics while reopening a lost audio device.
   - **What the player loses:** Minor CPU wakeups + lost diagnostics — `ReopenWorker::try_recv` returns `None` on `Disconnected`, `maybe_start_reopen` never learns the worker is gone and retries `req_tx.send` every 2 s (`request()` returns `false`, only flipping `reopen_in_flight` silently). Also, `Player::start_with` spawns `ReopenWorker` before checking `first` for `PlayerError::Library`.
   - **Smallest fix:** Distinguish `TryRecvError::Empty` vs `Disconnected` in `ReopenWorker::try_recv`, log `warn!` once and disable reopen polling if disconnected; start `ReopenWorker` only after initial library build succeeds. (**Implementation fix**.)

7. **[F-07 · Low · Diagnostics] `refresh_menu_history` repeats warnings on every menu visit; `start_logging` hides `LoggingError` cause**
   - **Location:** [`crates/tui/src/app/effects/navigation.rs:91-95`](../../../crates/tui/src/app/effects/navigation.rs#L91-L95), [`src/main.rs:82-90`](../../../src/main.rs#L82-L90)
   - **How to cause it:** Return to the Main Menu multiple times while history queries fail, or fail log creation on startup.
   - **What the player loses:** Log spam on every navigation to MainMenu; missing cause detail on stderr when log file cannot open.
   - **Smallest fix:** Latch `history_read_failed` inside `App` (reset on `Ok`) matching `architecture.md:1405`; include `{error}` on stderr or debug details in `start_logging`. (Stderr text change = **Needs owner decision**; log latch = **Implementation fix**.)

8. **[F-08 · Low · Maintainability/Observability] Intentional console & dev-bridge discards lack debug logging or non-empty message**
   - **Location:** [`src/console/sizing.rs:46`](../../../src/console/sizing.rs#L46), [`src/console/sizing/win.rs:233`](../../../src/console/sizing/win.rs#L233), [`src/console/card_font.rs:101`](../../../src/console/card_font.rs#L101), [`src/console/font.rs:109, 112`](../../../src/console/font.rs#L109), [`src/dev_bridge/script.rs:254`](../../../src/dev_bridge/script.rs#L254)
   - **Smallest fix:** Add `tracing::debug!` on console sizing / font query / `restore_face` failures and a non-empty fallback error description in `script.rs:254`. (**Implementation fix**.)

9. **[F-09 · Low · Reference to P8-13] `moves_reasons.rs` probes silently discard `RestoreError`**
   - **Location:** [`crates/tui/src/screens/board/moves_reasons.rs:160, 240`](../../../crates/tui/src/screens/board/moves_reasons.rs#L160)
   - **Note:** Structural fix belongs to P8-13 (`Pyramid::draw_or_recycle` returning a specific pass-limit error instead of replaying `Session`). Do not duplicate P8-13 work here; keep only as a reminder when P8-13 removes those probes.

### 5.2 Untested Error Paths With Real Harm

Direct inspection of `tests/`, `crates/tui/src/**`, `src/main_tests.rs`, and `crates/audio` shows strong coverage for corrupt/incompatible SQLite opens (`tests/integration/sqlite_storage/files.rs`), startup resume failure (`tests/e2e/scenarios.rs:246`), mid-game/start-game autosave failure (`persist_tests.rs`, `tests/integration/autosave/failing.rs`), settings save/clear-history failures (`screens/settings/tests/`), board export failure (`screens/board/tests/export.rs:211-237`), and log unavailability formatting (`src/main_tests.rs:49`). The following harmful error paths currently **lack tests**:

1. **Win-time storage failure in `App` ([F-01])**: Neither `persist_tests.rs` nor `tests/integration/autosave.rs` fails `finish_game(..., Outcome::Won, ...)` or `clear_game()` after settling a winning move.
2. **Multiple simultaneous startup errors & modal clobbering during `Quick`/`Win` settings save ([F-03])**: No test exercises `load_settings` + `load_game` + `UserTheme` all failing together, nor `save_settings` failing while `Modal::Quick` or `Modal::Win` is open.
3. **`StatsScreen` and `AchievementsScreen` `load_failed` wiring inside `App`**: [`screens/achievements/tests.rs:395`](../../../crates/tui/src/screens/achievements/tests.rs#L395) tests `screen.show_failure()` in isolation, and no `App` test drives `Storage::history()` or `Storage::earned_achievements()` returning `Err` on navigation to Stats/Achievements.
4. **Solver worker dying *after* `submit` ([F-05])**: `src/solver.rs` tests `Worker::stopped()` (dead before `submit`), not a panicked/disconnected worker thread leaving an already-submitted query in flight.
5. **Reopen worker channel disconnect ([F-06])**: No test simulates `ReopenWorker` thread panic/disconnect during device recovery.
6. **Binary/startup handling after corrupt-DB quarantine ([F-02])**: No test exercises launch #1 + launch #2 behavior across `open_database` -> `main::start` -> `App::new`.

---

## 6. Proposed Fix Pull Requests and Decision Boundaries

### 6.1 Changes Requiring Owner Decision

Implement only after explicit owner sign-off on contract / copy:

1. **Corrupt DB startup & fallback policy ([F-02])**:
   - Contract change in [`docs/tech/architecture.md`](../architecture.md#L1327-L1328): decide whether quarantined corrupt databases recover automatically on the same launch with an in-TUI alert (`common.error.corrupt_quarantined`) instead of exiting with code `1`, and whether other DB open errors (`Io`/`Incompatible`/`Backend`) remain fatal (`1`) or fall back to read-only/in-memory play (`MemoryStorage`).
   - Requires new localized alert key(s) in `locales/*/common.toml`.
2. **Clear-history alert copy ([F-04])**:
   - New localization key `common.error.clear_history` in `locales/en-US/common.toml` (plus translations) so `clear_history` failure explains that stored history could not be deleted rather than blaming game saving.
3. **Logging stderr error detail ([F-07])**:
   - Optional extension of `cli.log_unavailable` in `locales/*/cli.toml` if displaying `{reason}` to the user on stderr is desired.

### 6.2 Small Pull Requests

Each PR stays under ~350 code lines, compiles cleanly on its own, and can be implemented by a small model:

| PR | Scope & Exact Files | Owner Decision? | Est. LOC |
| :--- | :--- | :--- | :--- |
| **PR-1: Alert queue, win-save visibility, and write-latch reset** *(Fixes F-01, F-03, F-04 latch, adds tests)* | Add `pending_alerts: VecDeque<Modal>` on `App` drained in `close_modal()`; queue startup alerts in `crates/tui/src/app/build.rs`, `note_write` in `crates/tui/src/app/persist.rs`, and `persist_settings` in `crates/tui/src/app/effects/settings.rs` instead of `get_or_insert` or overwriting open `Win`/`Quick` dialogs; unify/reset `write_failed` on write success (or unify with `settings_write_failed` behind one `"storage save"` policy). Add tests in `crates/tui/src/app/persist_tests.rs`, `crates/tui/src/screens/settings/tests.rs`. | **No** *(Implementation fix)* | ~220 |
| **PR-2: Solver in-flight disconnect recovery & audio reopen disconnect handling** *(Fixes F-05, F-06)* | Track `(id, generation)` in `Worker::in_flight` inside `src/solver.rs` and emit `Proof::Unknown` + `warn!` on `TryRecvError::Disconnected`; distinguish `Disconnected` in `crates/audio/src/player/worker.rs` and stop 2 s spin in `crates/audio/src/player/reopen.rs`; move `ReopenWorker::spawn` after initial library check in `crates/audio/src/player.rs`. Add disconnect tests in `src/solver/tests.rs` and `crates/audio`. | **No** *(Implementation fix)* | ~200 |
| **PR-3: Stats/Achievements/MainMenu read-error wiring tests & warn latch** *(Fixes F-07 latch + missing App tests)* | Add one-shot warn latch in `crates/tui/src/app/effects/navigation.rs` (`refresh_menu_history`, reset on `Ok`) and add `App`-level error tests for Stats `history()` failure, Achievements `earned_achievements()` failure, and repeated `refresh_menu_history` failures. | **No** *(Implementation fix)* | ~140 |
| **PR-4: Console & dev-bridge diagnostic polish** *(Fixes F-08 + §4.2 comments/debug logs)* | Add `tracing::debug!` in `src/console/sizing.rs`, `src/console/sizing/win.rs`, `src/console/card_font.rs`, `src/console/font.rs`, doc note on `src/paths.rs:88`, and non-empty fallback message in `src/dev_bridge/script.rs:254`. | **No** *(Implementation fix)* | ~60 |
| **PR-5: Clear-history alert localization** *(Fixes F-04 message)* | Add `common.error.clear_history` across `locales/*/common.toml` and switch `crates/tui/src/app/effects/navigation.rs:79` to use it; update `crates/tui/src/screens/settings/tests/clear_history.rs`. | **Yes** *(New player-facing text)* | ~50 |
| **PR-6: Startup corrupt-DB recovery & quarantine notice** *(Fixes F-02)* | Update [`docs/tech/architecture.md`](../architecture.md#L1327-L1328) contract; in `src/storage/open.rs` & `src/main.rs` + `crates/tui/src/app/build.rs`, surface quarantine (`oxysol.db.corrupt`) to `App` as a startup alert instead of exiting silently before next launch; add startup integration test in `tests/integration/sqlite_storage/files.rs`. | **Yes** *(Contract + locale change)* | ~200 |
