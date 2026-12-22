# Logging Review and Fix Plan (P8-44)

## Abstract

This review audits `oxysol.log` diagnostics across `oXyFlow.Solitaire` against card `P8-44`, [`AGENTS.md`](../../../AGENTS.md), and [`docs/tech/architecture/`](../architecture/README.md), complementary to [`docs/tech/reviews/code-review.md`](code-review.md) (`P8-13`) and [`docs/tech/reviews/error-review.md`](error-review.md) (`P8-43`).

Static audit of every `tracing` callsite, `src/logging.rs`, and `src/panic_hook.rs` shows three strong defaults: illegal moves (`MoveError`) are never logged as errors, nothing logs per redraw (`App::draw`), and `tracing` macros avoid allocating or formatting disabled-level fields. However, five material gaps undermine fault reports and user privacy: (1) of the five real user faults, `oxysol.log` at default `info` level completely misses **slow solver** activity and **successful/failed resume context**, misses **silent audio modes** (`RemoteSession`, `NotBuilt`, muted settings) and **non-classic terminal font state**, and drops `#[source]` causes (`MoveError`, `Fault`, `TuiError`, `PriorityError`) because callsites format `%error` instead of `error = &error as &dyn Error`; (2) `open_log` truncates `oxysol.log` above 1 MiB only at startup and imposes no cap during a run, so a crash after a large log is erased on the very next launch while a `debug` run can grow unbounded; (3) every normal launch logs the user's OS account name inside `data_dir` (and `exe`, `theme.toml`, and `snapshots/` paths); (4) `ConsoleWindow` and `App::display` double-log console refusals at `info`, while `reopen.rs` spams `debug` every 2 seconds when no audio device exists; and (5) field names (`write_error`, `refused`, `problem` vs `error`) and severity (`error` vs `warn` for recoverable audio loss) are inconsistent. Fixes are grouped into four small pull requests (at most ~280 LOC each), marking `architecture.md` contract changes as needing the owner's decision.

## Table of Contents

- [1. Scope, Baseline, and Relationship to `P8-13` and `P8-43`](#1-scope-baseline-and-relationship-to-p8-13-and-p8-43)
- [2. Five Real Faults: Does `oxysol.log` at `info` Show the Cause?](#2-five-real-faults-does-oxysollog-at-info-show-the-cause)
  - [2.1 Fault 1: A Game Does Not Resume](#21-fault-1-a-game-does-not-resume)
  - [2.2 Fault 2: No Sound](#22-fault-2-no-sound)
  - [2.3 Fault 3: Wrong Font](#23-fault-3-wrong-font)
  - [2.4 Fault 4: Crash](#24-fault-4-crash)
  - [2.5 Fault 5: Slow Solver](#25-fault-5-slow-solver)
- [3. Levels, Places, Deduplication, and Field Consistency](#3-levels-places-deduplication-and-field-consistency)
  - [3.1 Single-Place Logging, Illegal Moves, and Tick/Redraw Hygiene](#31-single-place-logging-illegal-moves-and-tickredraw-hygiene)
  - [3.2 Severity, Field Names, and Lost Error Causes (`%error` vs `&dyn Error`)](#32-severity-field-names-and-lost-error-causes-error-vs-dyn-error)
- [4. Log Size and Crash Survival (`src/logging.rs` and `src/panic_hook.rs`)](#4-log-size-and-crash-survival-srcloggingrs-and-srcpanic_hookrs)
- [5. Privacy in Public Bug Reports](#5-privacy-in-public-bug-reports)
- [6. Cost When Log Levels Are Disabled](#6-cost-when-log-levels-are-disabled)
- [7. Findings Ranked by Harm](#7-findings-ranked-by-harm)
- [8. Proposed Fix Pull Requests and Decision Boundaries](#8-proposed-fix-pull-requests-and-decision-boundaries)
  - [8.1 Changes Requiring Owner Decision](#81-changes-requiring-owner-decision)
  - [8.2 Small Pull Requests](#82-small-pull-requests)

---

## 1. Scope, Baseline, and Relationship to `P8-13` and `P8-43`

This document fulfills card `P8-44` in [`docs/task_list/phase-08.md`](../../task_list/phase-08.md#L1140-L1158) against `origin/main` (`b4c77658`), using read-only inspection of source files and git history (no `cargo` builds or test executions were run).

Configuration audited:

- [`src/logging.rs`](../../../src/logging.rs#L16-L67): `tracing_subscriber::fmt()` plain-text subscriber (`with_ansi(false)`), default level `Level::INFO`, overridden by `OXYSOL_LOG` (`error`, `warn`, `info`, `debug`, `trace`), single startup truncation above `MAX_LOG_BYTES = 1024 * 1024`.
- [`src/panic_hook.rs`](../../../src/panic_hook.rs#L19-L92): restores terminal, prints `cli.panic` to stderr, writes `ERROR oxysol::critical` (plus `Backtrace::capture()` if enabled) via a cloned `File` handle.
- Every `tracing` callsite across `src/`, `crates/tui/src/`, and `crates/audio/src/` (`crates/core`, `crates/music`, `crates/mst`, `oxysol-snapshot`, and `oxysol-mcp` do not depend on `tracing`).

Findings already owned by [`docs/tech/reviews/code-review.md`](code-review.md) (`P8-13`) and [`docs/tech/reviews/error-review.md`](error-review.md) (`P8-43`) are referenced rather than repeated:

- **DB quarantine & `MemoryStorage` fallback** (`open_database` vs `main::start`): `P8-43` F-02.
- **Autosave `write_failed` latch reset, `settings_write_failed` split, and `Modal::Win` suppression**: `P8-43` F-01, F-03, F-04.
- **`start_logging` hiding `LoggingError` on stderr and `refresh_menu_history` repeating `warn!` per navigation**: `P8-43` F-07.
- **Solver & audio reopen thread disconnect handling**: `P8-43` F-05, F-06.
- **Missing `tracing::debug!` in `src/console/sizing.rs:46`, `sizing/win.rs:233`, `card_font.rs:101`, `font.rs:109,112`**: `P8-43` F-08 / PR-4.
- **`moves_reasons.rs` `Session::restore` probes**: `P8-13` §2.1 and `P8-43` F-09.

---

## 2. Five Real Faults: Does `oxysol.log` at `info` Show the Cause?

| Fault | Verdict at default `info` level | What `oxysol.log` records today | What is missing to diagnose the fault |
| :--- | :--- | :--- | :--- |
| **1. Game does not resume** | **Partial** | `load_game` error (with `StorageError` chain); `Session::restore` `warn!`; `main::start` `oxysol::critical` on DB open error | `RestoreError::MoveRejected` drops `MoveError` (`#[source]`) and omits `id`, `variant`, `seed`, `cursor`, `moves.len()`; DB open `Fault` drops `io::Error`/`rusqlite::Error` source; successful `resume_game` and game outcomes (`Won`/`Abandoned`) log nothing at `info` (contrary to `T-24`) |
| **2. No sound** | **Partial** | Startup `PlayerError` (`warn!`), `LibraryError` (`error!`), runtime `audio output stopped` (`error!`), `sound output reopened` (`info!`) | Completely silent when disabled by `RemoteSession` (SSH) or `NotBuilt` (`--no-default-features`), when `sound_style` falls back to `"default"`, or when muted/0%/`InGameOnly` in settings |
| **3. Wrong font** | **Partial** | Classic console font refusal / not-registered (`info!`), `card_style` problem (`warn!`) | `TerminalKind` is unlogged unless `full_screen` hits `Decision::Hint`; `apply_face` says `"card font"` even for `Settings::console_face` without naming requested/actual face; `use_size` omits `height`; unknown `front_style`/`back_style` and `Font` -> `Unicode` fallbacks are silent |
| **4. Crash** | **Fragile** | `panic_hook` writes `oxysol::critical` + optional backtrace; `TuiError` logs `error!` | Next launch truncates `oxysol.log` if `> 1 MiB`, destroying the crash log; background-thread panic restores terminal over live TUI; `TuiError::Io` drops `io::Error` source; panic timestamp uses raw Unix seconds |
| **5. Slow solver** | **Blind** | `warn!` only if solver thread fails to spawn or channel send fails | Zero `info`/`debug` logs for winnable-deal searches, deal checks, position checks, elapsed durations, or active process/solver-thread priority (`priority.rs` logs applied priorities at `debug` only) |

### 2.1 Fault 1: A Game Does Not Resume

- **[L-01] `Session::restore` failure drops `MoveError` and game context**
  - **Where:** [`crates/tui/src/app/effects/lifecycle.rs:141`](../../../crates/tui/src/app/effects/lifecycle.rs#L141), [`crates/core/src/session.rs:34-43`](../../../crates/core/src/session.rs#L34-L43).
  - **Consequence:** `tracing::warn!(%error, "the saved game could not be restored; removing it")` uses `Display` (`%error`). Because `RestoreError::MoveRejected { index, #[source] source: MoveError }` prints only `"recorded move {index} was rejected while replaying"`, the underlying `MoveError` (`InvalidSequence`, `TargetRejects`, `FaceDown`, etc.) is dropped, and the log omits `id`, `variant`, `seed`, `cursor`, and `moves.len()` right before `discard_unusable_save` deletes the save.
  - **Smallest fix:** Log `id = id.0, ?variant, seed, cursor = moves_made, moves_len, error = &error as &dyn std::error::Error` (saving those fields from `saved` before moving `saved.record` into `Session::restore`).

- **[L-02] Normal resumes and game outcomes are invisible at `info` (diverges from `T-24`)**
  - **Where:** [`crates/tui/src/app/effects/lifecycle.rs:109-139`](../../../crates/tui/src/app/effects/lifecycle.rs#L109-L139), [`crates/tui/src/app/persist.rs:84-105, 140-155`](../../../crates/tui/src/app/persist.rs#L84-L105), [`crates/tui/src/events/log.rs:11-28`](../../../crates/tui/src/events/log.rs#L11-L28), [`docs/tech/decisions.md:134`](../decisions.md#L134).
  - **Consequence:** `begin_game` logs `"new game dealt"` at `info` (`lifecycle.rs:64`), whereas `resume_game` on `Ok(session)` logs nothing, and `finish_won` / `abandon_saved` log nothing at `info` (`LogObserver` logs events at `debug`). If a player says *"I resumed or closed my game and now it won't resume"*, `oxysol.log` cannot confirm whether a save existed at startup (`load_game` returning `Ok(None)` vs `Ok(Some)`), whether it was resumed, or whether it was already closed as `Won`/`Abandoned`. (Note: `T-24` also states *"moves at `debug`"*, which is unimplemented; see §8.1.)
  - **Smallest fix:** Log startup `saved_game` presence (`has_saved: self.saved.is_some()`, plus `variant`/`moves` when present) in `build.rs`, log `info!(id = id.0, ?variant, seed, moves, "saved game resumed")` in `resume_game`, and log `info!(id = id.0, ?variant, ?outcome, moves, "game finished")` when `finish_game` closes a game (or promote `LogObserver` `GameStarted`/`GameWon`/`GameAbandoned` if preferred—keeping one place per event).

- **[L-03] Database open failure drops `Fault` cause at `main::start`**
  - **Where:** [`src/main.rs:118-121`](../../../src/main.rs#L118-L121), [`src/storage/error.rs:9-20`](../../../src/storage/error.rs#L9-L20).
  - **Consequence:** `tracing::error!(target: "oxysol::critical", %error, "the database cannot be opened")` formats `Fault` via `Display`, which only prints `"file system operation failed"` (`Fault::Io`) or `"SQLite operation failed"` (`Fault::Sqlite`) without the OS or SQLite error (`#[source]` is omitted, unlike `StorageError`'s `describe(&fault)`).
  - **Smallest fix:** Log `error = &error as &dyn std::error::Error` at `src/main.rs:119` so `tracing_subscriber::fmt` emits `.sources` with the underlying OS/SQLite reason.

### 2.2 Fault 2: No Sound

- **[L-04] Silent `RemoteSession`, `NotBuilt`, fallback `sound_style`, and audio configuration**
  - **Where:** [`src/audio/mod.rs:51-55, 70-73`](../../../src/audio/mod.rs#L51-L55), [`crates/tui/src/app/build.rs:113, 124-132`](../../../crates/tui/src/app/build.rs#L113).
  - **Consequence:** When `caps.remote` is true (`SSH_CONNECTION`/`SSH_TTY` set -> `AudioStatus::RemoteSession`), or when built without feature `audio` (`AudioStatus::NotBuilt`, as on static Linux musl releases per `T-18`), `audio::create_with_seed` returns `NullAudio` with zero log lines. Likewise, if saved `audio.enabled` is `false`, `master == 0`, `music_place == InGameOnly` on the menu, or an unknown `sound_style` silently falls back to `"default"` (`build.rs:129-131`), `oxysol.log` gives no indication why no sound is heard.
  - **Smallest fix:** Emit one `info!` line after `fit_sound_style` and initial audio configuration in `App::new` (or in `audio::create_with_seed` + `fit_sound_style`) recording `status = ?audio.status()`, `enabled = settings.audio.enabled`, `master = settings.audio.master`, `style = %settings.sound_style`, and a `warn!` if `fit_sound_style` falls back.

### 2.3 Fault 3: Wrong Font

- **[L-05] Missing `TerminalKind` and glyph/style fallback logs at startup**
  - **Where:** [`src/main.rs:186-194`](../../../src/main.rs#L186-L194), [`crates/tui/src/app/display.rs:154-160`](../../../crates/tui/src/app/display.rs#L154-L160), [`crates/tui/src/app/build.rs:135-143`](../../../crates/tui/src/app/build.rs#L135-L143).
  - **Consequence:** `console_font(kind)` silently selects `NullConsoleFont` whenever `kind != TerminalKind::ClassicConsole` (e.g. `WT_SESSION` set -> Windows Terminal, or Linux/macOS). Because `facts.kind` is only logged inside `sync_full_screen`'s `Decision::Hint` branch (`display.rs:154`), setting `full_screen = Off` or `Windowed` leaves `oxysol.log` without any record of the detected terminal kind, `glyph_mode` (`Font` falling back to `Unicode` when `!font_confirmed`), or unknown `front_style`/`back_style` fallbacks (`fit_card_styles`).
  - **Smallest fix:** Log one startup `info!` line with `terminal = ?facts.kind`, `owns_window = facts.owns_window`, `glyph_mode = ?settings.drawn_glyph_mode(...)`, `color = ?caps.color`, `unicode = caps.unicode`, and log `warn!` when `fit_card_styles` replaces an unknown style ID.

- **[L-06] `card_font::apply_face` misnames user-chosen faces and omits face/size fields**
  - **Where:** [`src/console/card_font.rs:68, 77, 82`](../../../src/console/card_font.rs#L68), [`src/console/font.rs:130-142, 162`](../../../src/console/font.rs#L130-L142).
  - **Consequence:** `FontZoom::use_face` (used for `Settings::console_face`: `Consolas`, `LucidaConsole`, `CascadiaMono`) delegates to `card_font::apply_face`. Its log lines hardcode `"the card font is not registered in this console"` (`card_font.rs:77`) and `"the console refused the card font"` (`card_font.rs:68`) without logging `face = name` or the read-back `face_name(&now.face)`. Similarly, `FontZoom::use_size` (`font.rs:162`) omits `height` on refusal, and `use_face` returning early when `card_active == true` (`font.rs:131-133`) is silent even at `debug`.
  - **Smallest fix:** Include `face = name` (and `actual = %face_name(&now.face)` on read-back mismatch) in `apply_face` messages, include `height` in `use_size`, and add `debug!` when `use_face`/`use_size` succeed or defer to `card_active`.

### 2.4 Fault 4: Crash

- **[L-07] Crash log wiped on next start, background-thread panic corrupts live TUI, and `TuiError` drops `io::Error` source**
  - **Where:** [`src/logging.rs:46-48`](../../../src/logging.rs#L46-L48), [`src/panic_hook.rs:20-36, 85-92`](../../../src/panic_hook.rs#L20-L36), [`src/main.rs:143`](../../../src/main.rs#L143), [`crates/tui/src/terminal.rs:25-28`](../../../crates/tui/src/terminal.rs#L25-L28).
  - **Consequence:**
    1. If `oxysol.log` exceeds 1 MiB (including after appending a panic + backtrace), the next launch calls `file.set_len(0)` (`logging.rs:47`) and erases the crash log (analyzed fully in §4).
    2. `panic_hook::install` calls `oxysol_tui::restore_terminal()` and writes `cli.panic` to stderr unconditionally (`panic_hook.rs:21, 30`). If a worker thread (`oxysol-solver`, `oxysol-solver-position`, `oxysol-audio-reopen`) panics while the main UI thread is still running, the hook tears down raw mode / alternate screen and writes to stderr over the live TUI (violating [`docs/tech/architecture/tui.md`](../architecture/tui.md)).
    3. `format_record` (`panic_hook.rs:86`) emits raw Unix seconds (`1797070530`) rather than matching `tracing_subscriber`'s timestamp format, and holds a standalone `File` handle that would miss mid-run log rotation.
    4. When `terminal::run` exits with `Err(error)` (`main.rs:143`), `%error` on `TuiError::Io` only logs `"terminal input or output failed"` and drops the inner `io::Error`.
  - **Smallest fix:** Rotate `oxysol.log` -> `oxysol.prev.log` via a shared writer (§4); capture `main_thread = std::thread::current().id()` in `panic_hook::install` so only main-thread panics call `restore_terminal()` and write stderr (worker panics still log to `oxysol.log`); switch `main.rs:143` to `error = &error as &dyn std::error::Error`.

### 2.5 Fault 5: Slow Solver

- **[L-08] Zero solver timing, search outcome, or process-priority visibility at `info`**
  - **Where:** [`src/solver.rs:33-50`](../../../src/solver.rs#L33-L50), [`crates/tui/src/app/deals.rs:64-70, 128-148, 241-254`](../../../crates/tui/src/app/deals.rs#L64-L70), [`crates/tui/src/app/winnable.rs:92-136`](../../../crates/tui/src/app/winnable.rs#L92-L136), [`src/priority.rs:93, 116`](../../../src/priority.rs#L93).
  - **Consequence:** When a player reports a slow or stalled winnable-deal search or position check, `oxysol.log` at `info` shows nothing at all about the solver: no search start/end/cancellation, no variant or seed count tried, no per-call duration, and not even whether `ProcessControl::apply` set `low`/`lowest` priority or `lower_solver_thread` succeeded (`priority.rs:93, 116` log `Ok(())` at `debug` only).
  - **Smallest fix:**
    - Log one `info!` summary when a winnable-deal search (`deals.rs`) finishes, hits `SEED_CAP`, or is cancelled (`variant`, `tried`, `outcome`, `elapsed_ms`), without logging every individual seed of the 40-seed batch.
    - In `src/solver.rs:work`, measure `prove(&job.query)` duration and log `warn!(lane, id = job.query.id, variant = ?job.query.variant, elapsed_ms, ?proof, "solver query took unusually long")` when `elapsed_ms >= SLOW_SOLVE_WARN_MS` (e.g., `2000`), and `debug!` otherwise (guarding `Instant::now()` when `!tracing::enabled!(Level::DEBUG)` only if slow warning is disabled—or keep the single `Instant::now()` per job since each `prove()` runs up to ~0.5 s).
    - Log `ProcessControl::apply` at `info!` when `level != ProcessPriority::Normal` (`src/priority.rs:93`). *(Needs owner sign-off only if modifying `architecture.md:1386`, which currently says `"reported at info"` for `lower_current_thread` error.)*

---

## 3. Levels, Places, Deduplication, and Field Consistency

### 3.1 Single-Place Logging, Illegal Moves, and Tick/Redraw Hygiene

Auditing every `tracing` call against [`docs/tech/architecture/tui.md`](../architecture/tui.md):

- **Illegal moves (Verified clean):** `crates/core` has no `tracing` dependency, and [`crates/tui/src/screens/board/moves.rs`](../../../crates/tui/src/screens/board/moves.rs#L230-L263) and [`play_code.rs`](../../../crates/tui/src/screens/board/play_code.rs#L54-L62) route `MoveError` exclusively to UI status text and `SoundCue::Illegal`.
- **Per-redraw (Verified clean):** [`crates/tui/src/app/draw.rs`](../../../crates/tui/src/app/draw.rs) and screen/widget draw paths contain zero log calls.
- **Violations found:**

1. **[L-09] Double-logging at `info` for full-screen and window-size refusals**
   - **Where:** [`src/console/display.rs:38, 46`](../../../src/console/display.rs#L38) paired with [`crates/tui/src/app/display.rs:147, 185`](../../../crates/tui/src/app/display.rs#L147).
   - **Consequence:** A single refused full-screen toggle logs both `"the console refused to switch full screen"` (`display.rs:38`) and `"the console refused full screen; naming its key instead"` (`app/display.rs:147`) at `info`—and `Decision::Enter` in `app/display.rs:147` lacks the `!state.hinted` latch used by `Decision::Hint` (`app/display.rs:153`). Likewise, a refused window resize logs both `"the console window size request"` (`display.rs:46`, logged even on `applied = true` or `false`) and `"the console kept its window size"` (`app/display.rs:185`).
   - **Smallest fix:** Remove the redundant `info!` logs in `src/console/display.rs:38, 46` (keep only `applied == true` or `debug!` on `ConsoleWindow`), and guard `app/display.rs:147` with `if !state.hinted`.

2. **[L-10] `reopen.rs` repeats `debug!` every 2 seconds when no audio device exists**
   - **Where:** [`crates/audio/src/player/reopen.rs:30, 35-46`](../../../crates/audio/src/player/reopen.rs#L30).
   - **Consequence:** When `OXYSOL_LOG=debug` is enabled on a system with `NoDevice`, `maybe_start_reopen` fires every `REOPEN_INTERVAL` (2 s) on `Input::Tick` (`app/event.rs:64`) and logs `"sound output reopen failed"` every 2 seconds without deduplication (~1,800 lines/hour). Contrast `LossLog::lost` (`loss.rs:45`), which deduplicates identical losses.
   - **Smallest fix:** Track `last_reopen_error: Option<String>` (or `NoticeKind` / discriminant) in `LossLog` (cleared on `reopened` / `recovered`) and log `"sound output reopen failed"` at `debug!` only when the failure changes.

### 3.2 Severity, Field Names, and Lost Error Causes (`%error` vs `&dyn Error`)

- **[L-11] Severity mismatch for recoverable audio device loss**
  - **Where:** [`crates/audio/src/player/loss.rs:49`](../../../crates/audio/src/player/loss.rs#L49) (`error!`) vs [`crates/audio/src/player.rs:94`](../../../crates/audio/src/player.rs#L94) (`warn!`).
  - **Consequence:** Both represent the identical recoverable condition under [`architecture.md:1402`, now `architecture/tui.md`](../architecture/tui.md) (no working audio output; game continues silently and retries reopen every 2 s). Runtime device unplug logs `error!`, making it look critical alongside `oxysol::critical` panics and broken embedded assets.
  - **Smallest fix:** Change `loss.rs:49` to `tracing::warn!`.

- **[L-12] Inconsistent error field names (`write_error`, `refused`, `problem` vs `error`)**
  - **Where:** [`src/main.rs:255`](../../../src/main.rs#L255) (`%write_error`), [`src/dev_bridge/entry.rs:65`](../../../src/dev_bridge/entry.rs#L65) (`%write_error`), [`src/console/display.rs:113`](../../../src/console/display.rs#L113) (`%refused`), [`crates/tui/src/card_style.rs:300`](../../../crates/tui/src/card_style.rs#L300) (`%problem`).
  - **Consequence:** Every other error-logging site uses the field name `error`. Searching or filtering `oxysol.log` for `error=` misses these four sites.
  - **Smallest fix:** Rename those fields to `error = %write_error` / `error = %refused` / `error = %problem` (or `error = &... as &dyn Error`).

- **[L-13] `%error` drops `#[source]` on `thiserror` types with non-transparent wrappers**
  - **Where:** [`src/main.rs:119, 143`](../../../src/main.rs#L119) (`Fault`, `TuiError`), [`crates/tui/src/app/effects/lifecycle.rs:141`](../../../crates/tui/src/app/effects/lifecycle.rs#L141) (`RestoreError`), [`src/priority.rs:101, 105, 117`](../../../src/priority.rs#L101) (`PriorityError`), [`crates/tui/src/i18n.rs:79`](../../../crates/tui/src/i18n.rs#L79) (`I18nError`).
  - **Consequence:** `tracing`'s `%error` formats only `Display`, never `Error::source()`. Unlike `crates/audio/src/player.rs:94` (which uses `error = &error as &dyn Error`, causing `tracing_subscriber::fmt`'s `DefaultFields::record_error` to print `error.sources=...`) and `navigation.rs:136` (which allocates via `cause_chain`), these six callsites discard the root cause.
  - **Smallest fix:** Replace `%error` with `error = &error as &dyn std::error::Error` at all six sites (and replace `cause_chain(&error)` in [`crates/tui/src/app/effects/navigation.rs:9-18, 136`](../../../crates/tui/src/app/effects/navigation.rs#L9-L18) with `&error as &dyn std::error::Error`).

---

## 4. Log Size and Crash Survival (`src/logging.rs` and `src/panic_hook.rs`)

- **[L-14] Startup-only truncation erases crash logs on restart and allows unbounded in-run growth**
  - **Where:** [`src/logging.rs:19, 32-60`](../../../src/logging.rs#L19), [`src/panic_hook.rs:19-37`](../../../src/panic_hook.rs#L19-L37), [`src/main.rs:72-80, 93-98`](../../../src/main.rs#L72-L80).
  - **Consequence:**
    1. `open_log` checks `file.metadata()?.len() > MAX_LOG_BYTES` (1 MiB) once at startup and calls `file.set_len(0)?`. If a run crashes when `oxysol.log` was already near or above 1 MiB (or the panic + backtrace pushes it past 1 MiB), launching `oxysol` again deletes the crash log before it can be read or attached to a report.
    2. During a run, `tracing_subscriber` writes directly to `Mutex<File>` with no byte tracking or cap, so a long run with `OXYSOL_LOG=debug` or `trace` grows `oxysol.log` without limit.
    3. Holding an independent `File` handle in `panic_hook` breaks if `oxysol.log` is rotated mid-run (the hook would write to the stale rotated file).
    4. In `src/main.rs:72-80`, `--new-window` (`relaunch`) calls `start_logging` right before spawning the child process, which immediately calls `start_logging` again; unconditional startup rotation would let the child overwrite the crashed run with the parent's 1-line relaunch log.
  - **Smallest rule that keeps the last run (including crashes) and caps in-run growth (pure `std`, no new dependency):**
    - Maintain two files: **`oxysol.log`** (active run) and **`oxysol.prev.log`** (previous run or previous half on mid-run rotation), each capped at **`MAX_LOG_BYTES = 512 * 1024`** (512 KiB per file, keeping the existing **1 MiB total ceiling** on disk).
    - **At startup** (`main::start`, `rotate = true`): if `oxysol.log` exists and has `len() > 0`, rename `oxysol.log` -> `oxysol.prev.log` (overwriting any older backup), then create/open a fresh `oxysol.log`. In `main::relaunch` (`--new-window`), pass `rotate = false` (append without rotating) so the previous run in `oxysol.log` is preserved for `start()` or remains untouched while `--new-window` hands off.
    - **During a run** (`RotatingLogWriter` behind `Arc<Mutex<RotatingLogWriter>>` shared by `tracing_subscriber` and `panic_hook`): track `written: u64`. Before writing `buf`, if `self.written > 0 && self.written + buf.len() as u64 > MAX_LOG_BYTES`, flush, close/replace `oxysol.log` -> `oxysol.prev.log` (`fs::rename`, falling back to `set_len(0)` if rename fails), open a fresh `oxysol.log`, and reset `written = 0`.
    - **On panic**: `panic_hook` acquires the shared writer via `try_lock()` (recovering from poison, or falling back to `OpenOptions::new().append(true).open(&log_path)` only if locked by the panicking thread itself) so the panic record always lands in the active `oxysol.log`.
    - **Contract note:** Updating [`docs/tech/architecture/tui.md`](../architecture/tui.md) (`Logs go only to oxysol.log`) to document `oxysol.prev.log` **needs the owner's decision**.

---

## 5. Privacy in Public Bug Reports

Players attach `oxysol.log` directly to public bug reports. Today, normal runs leak the following host/user data:

- **[L-15] OS username and home directory paths logged on every startup and in file warnings**
  - **Where:**
    - [`src/main.rs:104`](../../../src/main.rs#L104): `data_dir = %paths.data_dir().display()` — on every standard run, logs `C:\Users\<username>\AppData\Roaming\oXyFlow\oXySol\data`, `/home/<username>/.local/share/oxysol`, or `/Users/<username>/Library/Application Support/oXyFlow.oXySol` at `info`! *(Note: [`tests/e2e/main.rs:163-166`](../../../tests/e2e/main.rs#L163-L166) currently asserts `log.contains(&data_dir.display().to_string())` and must be updated alongside this fix.)*
    - [`src/main.rs:77`](../../../src/main.rs#L77) & [`src/new_window.rs:242`](../../../src/new_window.rs#L242): `exe = %context.exe.display()` (at `info`) and `program = %plan.label()` (at `debug` on Windows) log the full path to `oxysol.exe` (e.g. `C:\Users\<username>\Downloads\...`).
    - [`src/theme.rs:20, 23`](../../../src/theme.rs#L20) -> [`crates/tui/src/app/build.rs:198, 210`](../../../crates/tui/src/app/build.rs#L198): `%path` logs `<data_dir>/theme.toml` at `warn` when user theme parsing or contrast fails.
    - [`src/snapshot/file.rs:137`](../../../src/snapshot/file.rs#L137) & [`src/dev_bridge/images.rs:115`](../../../src/dev_bridge/images.rs#L115): `path = %path.display()` / `path = %temp.display()` log full `<data_dir>/snapshots/...` or temp paths at `warn`.
  - **Consequence:** Every uploaded `oxysol.log` exposes the player's real OS account name (often their full legal name).
  - **Smallest fix:** In `src/main.rs:104`, log `storage_mode` (`"home_override"`, `"portable"`, or `"standard"`) instead of the raw `data_dir` path; in `main.rs:77` and `new_window.rs:242`, log only the executable file name (or `<exe>`); in `build.rs`, `file.rs`, and `images.rs`, log only the file name (`theme.toml`, `<game>-....json`) instead of the parent directory.

- **Terminal & environment (Verified safe):** `TerminalKind` (`ClassicConsole`, `WindowsTerminal`, `Linux`, `MacOs`), `owns_window`, `ColorDepth`, and `unicode` expose no hostname, username, or SSH IP/TTY (`SSH_CONNECTION` and `SSH_TTY` values are never logged).
- **Audio devices (`cpal` backend messages — low/moderate risk, owner choice):** [`crates/audio/src/player.rs:94`](../../../crates/audio/src/player.rs#L94) and [`loss.rs:49`](../../../crates/audio/src/player/loss.rs#L49) log backend `cpal::Error` strings (truncated to 160 bytes in `shared.rs:8`). On Windows/macOS, backend messages can occasionally include an output device name (such as a user's Bluetooth headset name, e.g. `"Alice's AirPods"`). Flagged in §8.1 for owner preference (keep hardware error text for audio debugging vs restrict `info`/`warn` to `NoticeKind` and `debug` to backend detail).
- **Panic backtraces:** Normal runs without `RUST_BACKTRACE=1` emit only workspace-relative `Location::file():line()` (`src/panic_hook.rs:64`). If a user enables `RUST_BACKTRACE=1`, dependency/host paths in `Backtrace::capture()` (`panic_hook.rs:80`) are not redacted; acceptable for opt-in backtraces, or redact `data_dir`/home prefix in `format_record` if desired.

---

## 6. Cost When Log Levels Are Disabled

Because [`src/logging.rs:59`](../../../src/logging.rs#L59) installs `with_max_level(level)`, `tracing` evaluates macro field arguments (`%error`, `?variant`, `paths.data_dir().display()`, `cause_chain(&error)`) only after the global `LevelFilter` passes. Auditing all `tracing::debug!` sites confirms zero string formatting or heap allocation happens when `OXYSOL_LOG` is at default `info`, with two minor exceptions:

- **[L-16] `ActiveStream::log_transient_notices` polls atomics on every 200 ms tick when `debug` is off**
  - **Where:** [`crates/audio/src/player/active.rs:69-75`](../../../crates/audio/src/player/active.rs#L69-L75), called from [`crates/audio/src/player.rs:197`](../../../crates/audio/src/player.rs#L197) on every `Input::Tick`.
  - **Consequence:** Minor — performs two `Relaxed` atomic loads and `NoticeKind::from_u8` every 200 ms even when `DEBUG` is disabled (no allocation).
  - **Smallest fix:** Return early at the top of `log_transient_notices` when `!tracing::enabled!(tracing::Level::DEBUG)`.

- *(Note on `navigation.rs:136`: `cause_chain(&error)` is already inside `tracing::warn!`, so it runs only when `WARN` is enabled; switching to `error = &error as &dyn std::error::Error` per [L-13] eliminates the temporary `String` allocation on `warn` as well.)*

---

## 7. Findings Ranked by Harm

| ID | Severity | Area | File & Line | Summary |
| :--- | :--- | :--- | :--- | :--- |
| **[L-14]** | **High** | Size & Crash | [`src/logging.rs:46-48`](../../../src/logging.rs#L46-L48), [`src/panic_hook.rs:19-37`](../../../src/panic_hook.rs#L19-L37) | Startup-only truncation wipes crash logs > 1 MiB on restart; unbounded growth during `debug` runs; `--new-window` double-start hazard |
| **[L-15]** | **High** | Privacy | [`src/main.rs:77, 104`](../../../src/main.rs#L104), [`crates/tui/src/app/build.rs:198, 210`](../../../crates/tui/src/app/build.rs#L198), [`src/snapshot/file.rs:137`](../../../src/snapshot/file.rs#L137) | OS account username logged in `data_dir` on every startup and in `exe`/`theme.toml`/`snapshots` warnings |
| **[L-07]** | **High** | Crash | [`src/panic_hook.rs:21, 30, 86`](../../../src/panic_hook.rs#L21), [`src/main.rs:143`](../../../src/main.rs#L143) | Background-thread panic restores terminal and writes stderr over live TUI; `TuiError` drops `io::Error` source; raw epoch seconds |
| **[L-01]** | **Medium** | Resume | [`crates/tui/src/app/effects/lifecycle.rs:141`](../../../crates/tui/src/app/effects/lifecycle.rs#L141) | `Session::restore` failure drops `MoveError` source and omits `id`/`variant`/`seed`/`cursor`/`moves.len()` |
| **[L-03]** | **Medium** | Resume / DB | [`src/main.rs:119`](../../../src/main.rs#L119) | `Fault` logged with `%error` drops OS/SQLite root cause |
| **[L-08]** | **Medium** | Slow Solver | [`src/solver.rs:33-50`](../../../src/solver.rs#L33-L50), [`crates/tui/src/app/deals.rs:64-70`](../../../crates/tui/src/app/deals.rs#L64-L70), [`src/priority.rs:93`](../../../src/priority.rs#L93) | Zero `info` diagnostics for winnable-deal search batches, slow `prove()` calls, or non-default process priority |
| **[L-04]** | **Medium** | No Sound | [`src/audio/mod.rs:51-55, 70-73`](../../../src/audio/mod.rs#L51-L55), [`crates/tui/src/app/build.rs:124-132`](../../../crates/tui/src/app/build.rs#L124-L132) | `RemoteSession`, `NotBuilt`, fallback `sound_style`, and audio mute/volume state invisible in `oxysol.log` |
| **[L-05]** | **Medium** | Wrong Font | [`src/main.rs:186-194`](../../../src/main.rs#L186-L194), [`crates/tui/src/app/display.rs:154`](../../../crates/tui/src/app/display.rs#L154), [`crates/tui/src/app/build.rs:135-143`](../../../crates/tui/src/app/build.rs#L135-L143) | `TerminalKind`, `drawn_glyph_mode`, and card-style fallback missing at startup `info` |
| **[L-06]** | **Medium** | Wrong Font | [`src/console/card_font.rs:68, 77, 82`](../../../src/console/card_font.rs#L68), [`src/console/font.rs:162`](../../../src/console/font.rs#L162) | `apply_face` logs `"card font"` without requested or actual face name; `use_size` omits `height` |
| **[L-02]** | **Low–Med** | Resume / `T-24` | [`crates/tui/src/app/effects/lifecycle.rs:109-139`](../../../crates/tui/src/app/effects/lifecycle.rs#L109-L139), [`crates/tui/src/app/persist.rs:84-105`](../../../crates/tui/src/app/persist.rs#L84-L105) | Successful resume, startup save presence, and game outcomes missing at `info` (`T-24`) |
| **[L-13]** | **Low–Med** | Causes | [`src/priority.rs:101, 105, 117`](../../../src/priority.rs#L101), [`crates/tui/src/i18n.rs:79`](../../../crates/tui/src/i18n.rs#L79), [`navigation.rs:136`](../../../crates/tui/src/app/effects/navigation.rs#L136) | `%error` drops `#[source]` on `PriorityError` and `I18nError`; `navigation.rs` allocates `cause_chain` string |
| **[L-10]** | **Low** | Spam | [`crates/audio/src/player/reopen.rs:30`](../../../crates/audio/src/player/reopen.rs#L30) | Repeats `"sound output reopen failed"` every 2 s at `debug` when no audio device exists |
| **[L-09]** | **Low** | Places | [`src/console/display.rs:38, 46`](../../../src/console/display.rs#L38), [`crates/tui/src/app/display.rs:147, 185`](../../../crates/tui/src/app/display.rs#L147) | Full-screen and window-size refusals logged twice at `info`; `Decision::Enter` unlatched |
| **[L-11]** | **Low** | Levels | [`crates/audio/src/player/loss.rs:49`](../../../crates/audio/src/player/loss.rs#L49) | Recoverable audio device loss logged at `error` instead of `warn` |
| **[L-12]** | **Low** | Fields | [`src/main.rs:255`](../../../src/main.rs#L255), [`entry.rs:65`](../../../src/dev_bridge/entry.rs#L65), [`display.rs:113`](../../../src/console/display.rs#L113), [`card_style.rs:300`](../../../crates/tui/src/card_style.rs#L300) | Error fields named `write_error`, `refused`, `problem` instead of `error` |
| **[L-16]** | **Low** | Cost | [`crates/audio/src/player/active.rs:69-75`](../../../crates/audio/src/player/active.rs#L69-L75) | `transient_snapshot()` loads atomics every 200 ms tick even when `debug` is off |

---

## 8. Proposed Fix Pull Requests and Decision Boundaries

### 8.1 Changes Requiring Owner Decision

1. **Two-file log rotation (`oxysol.log` + `oxysol.prev.log`) [L-14]**:
   - **Contract change in [`docs/tech/architecture/tui.md`](../architecture/tui.md):** Change `"Logs go only to oxysol.log"` to describe `oxysol.log` (active run) and `oxysol.prev.log` (previous run / previous rotated segment), each capped at 512 KiB (1 MiB combined).
2. **`T-24` and `info`-level lifecycle/priority alignment [L-02, L-08]**:
   - **Contract / decision note in [`docs/tech/decisions.md:134`](../decisions.md#L134) (`T-24`) and [`docs/tech/architecture/tui.md`](../architecture/tui.md):** Confirm logging resumes, game outcomes (`Won`/`Abandoned`), and non-default process priority at `info` (retiring `T-24`'s unimplemented *"moves at `debug`"* clause if move-by-move logging is not wanted).
3. **Audio backend error string privacy [§5]**:
   - Confirm whether `cpal::Error` / `CallbackShared::fatal_error` backend messages stay in `oxysol.log` at `warn` (useful for hardware faults, may include Bluetooth device names) or log only `NoticeKind` at `warn` and full backend detail at `debug`.

### 8.2 Small Pull Requests

Each PR stays under ~280 LOC, compiles and passes `cargo xtask check --quick` independently, and avoids files owned by `P8-43` PRs (`persist.rs` latch logic, `navigation.rs` `refresh_menu_history`, `player/worker.rs` disconnect):

| PR | Scope & Exact Files | Owner Decision? | Est. LOC |
| :--- | :--- | :--- | :--- |
| **PR-1: Bounded rotating log (`oxysol.log` + `oxysol.prev.log`) and panic-hook safety** *(Fixes L-14, L-07)* | Add `PREV_LOG_FILE` in `src/paths.rs`; implement `RotatingLogWriter` (`MAX_LOG_BYTES = 512 * 1024`) with startup `rotate` flag (`start` rotates non-empty `oxysol.log` -> `oxysol.prev.log`, `relaunch` appends) and in-run rotation in `src/logging.rs`; share writer sink with `src/panic_hook.rs`, guard `restore_terminal()` + `stderr` by main thread ID, align panic timestamp/format, and switch `TuiError` in `src/main.rs:143` to `&dyn Error`. **Acceptance tests:** (1) E2E test in `tests/e2e/main.rs`: crash run 1 (`OXYSOL_TEST_PANIC=1`) then launch run 2 -> `oxysol.prev.log` preserves run 1's `"oXySol starting"` and `"oxysol::critical"` record; (2) unit test in `src/logging.rs`: writing `> MAX_LOG_BYTES` during one run keeps `oxysol.log <= MAX_LOG_BYTES` and `oxysol.log + oxysol.prev.log <= 2 * MAX_LOG_BYTES`. Update [`docs/tech/architecture/`](../architecture/tui.md). | **Yes** *(Contract: `oxysol.prev.log`)* | ~240 |
| **PR-2: Redact user paths from `oxysol.log`** *(Fixes L-15)* | Replace `data_dir` path in `src/main.rs:104` with non-PII `storage_mode` (`home_override` / `portable` / `standard`); log file name only in `src/main.rs:77`, `src/new_window.rs:242`, `src/snapshot/file.rs:137`, `src/dev_bridge/images.rs:115`, and `src/theme.rs` / `crates/tui/src/app/build.rs:198, 210`. Update `a_portable_copy_keeps_its_data_beside_the_marker` in `tests/e2e/main.rs:163-166` and add a check that `data_dir` path does not appear in `oxysol.log`. | **No** *(Implementation fix)* | ~130 |
| **PR-3: Diagnostic visibility for the five real faults & error source chains** *(Fixes L-01..L-06, L-08, L-13)* | Log `error = &error as &dyn std::error::Error` for `Fault` (`src/main.rs:119`), `RestoreError` + save metadata (`crates/tui/src/app/effects/lifecycle.rs:141`), `PriorityError` (`src/priority.rs`), `I18nError` (`crates/tui/src/i18n.rs:79`), and `ExportError` (`crates/tui/src/app/effects/navigation.rs:136`, removing `cause_chain`). Add startup `info` summary for saved-game presence, `AudioStatus`/settings, `TerminalKind`/`drawn_glyph_mode`, and fallback `warn!` in `build.rs` (`fit_sound_style`, `fit_card_styles`). Add `face` / read-back / `height` to `src/console/{card_font,font}.rs`. Add `info` resume/finish logs, winnable-search summary (`deals.rs`), slow-solve `warn!` (`SLOW_SOLVE_WARN_MS` in `src/solver.rs`), and non-default priority `info!` (`src/priority.rs`). Add unit/capture tests for `RestoreError` source logging, audio/font startup logs, and slow-solve warning threshold. | **Yes** *(If updating `T-24` / `architecture.md:1386`)* | ~280 |
| **PR-4: Log hygiene — single-place logs, consistent fields, reopen dedup, and tick guard** *(Fixes L-09..L-12, L-16)* | Remove duplicate `info!` logs in `src/console/display.rs:38, 46` and guard `Decision::Enter` in `crates/tui/src/app/display.rs:147` with `!state.hinted`; deduplicate `reopen.rs:30` `debug!` in `crates/audio/src/player/loss.rs`; lower `loss.rs:49` to `warn!`; rename `write_error`/`refused`/`problem` to `error` (`src/main.rs:255`, `src/dev_bridge/entry.rs:65`, `src/console/display.rs:113`, `crates/tui/src/card_style.rs:300`); guard `log_transient_notices` (`crates/audio/src/player/active.rs:69`) with `tracing::enabled!(Level::DEBUG)`. Add tests for reopen debug deduplication and single-log display refusal. | **No** *(Implementation fix)* | ~140 |
