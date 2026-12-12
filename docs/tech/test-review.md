# Test Review and Timing Analysis (P7-53, P7-54)

Status: suite review at commit `e301feb` (P7-53) and timing measurements at commit `70fb31d` (P7-54) on `main`. Decision T-58.

## Abstract: Main Results and What to Do

**Suite quality (P7-53, 102 tests across `architecture`, `e2e`, `integration`, `crates/core/tests`):**
- Verdicts: 70 keep, 22 improve, 3 merge, 1 move, 6 remove (every removal/merge names the surviving assertion).
- Key defects and gaps: 10 silent-pass or hollow-assertion tests (`e2e`, `sqlite_storage`, `autosave`, `tripeaks`), untested corrupt SQLite rows and failed-migration rollback, 4 missing Yukon golden deals, and an incomplete `crates/tui` dependency blocklist. All approved for Phase 8 cards `P8-22`, `P8-26`, `P8-27`, and `P8-28` (decision T-64).

**Where the time goes (P7-54, 2,940 tests, `cargo xtask check --quick` = 271.09 s no-op; CI `main` = 315–416 s, `pr` = 359–493 s):**
- **Duplicate gate work is the #1 waste (124.16 s = 45.8 % of local `check --quick`; ~80–120 s in CI):** `dev-bridge` re-runs all 1,804 `oxysol-tui` tests (already run with `dev` via `xtask/art`) plus 191 non-bridge `oxysol` tests, and drops `xtask` feature unification (rebuilding 63 crates cold = 86.22 s, +8–17 s per edit), while only **12 tests** (1.39 s) depend on `dev-bridge`. Linux CI repeats `oxysol` a third time for 2 `not(feature = "audio")` tests (27.5–30.0 s), and `pr.yml` builds `xtask` uncached before `rust-cache` (24–38 s).
- **1.7 % of tests take 70.7 % of all CPU:** the top 50 tests consume 224.14 s of 316.84 s (1t). Three single-test stragglers dominate wall time and defeat parallelism: `yukon_hints` (#1: 40.52 s of `oxysol-tui`'s 72.20 s), `xtask` `pieces` (#2: 24.86 s of `xtask`'s 26.00 s), and `oxysol` `kits` (#3: 15.72 s of `oxysol`'s 16.01 s).
- **Root causes in `oxysol-tui` (68.1 % of test CPU):** navigation helpers (`settings_menu_index`, `switch_to_tab`, `focus_in_tab`) and naive loops (`yukon_hints`, `accessibility_tests::board`, `face_down`, `now_row`, `dock::keys_tests`) trigger tens of thousands of redundant full-screen `TestBackend` draws, plus orthogonal cross-products (`locales × fronts`, `themes × visions × depths`).
- **Build & link levers:** switching Windows linker to `lld-link` brings nothing (1.17 s vs 1.08 s on `oxysol.exe`; linking is only 22.94 s across 18 targets). Setting `opt-level = 1` on `oxysol-tui` is a net loss (+33.6 s build vs -19.8 s run). By contrast, `debug = "line-tables-only"` cuts `oxysol-tui` full compile+link by 41 % (57.91 s → 34.29 s) while keeping file:line backtraces.

**What to do first:**
1. **Zero-weakening wins (~160–175 s estimate saved locally on `check --quick`, from 271 s to ~95–110 s; ~140–185 s estimate in CI):** run `oxysol-tui` once and filter `dev-bridge` to its 12 `oxysol` tests (measured: 124.16 s → 8.91 s / 2.17 s warm), parallelise `xtask` `pieces` + skip unused WAV encoding + parse AST once in `xtask lint`, run `rust-cache` before the docs-only detection of `pr.yml`, and remove redundant helper/BFS/loop renders in `oxysol-tui` without shrinking any test matrix.
2. **T-58-safe combination reductions (~35–50 s estimate further locally):** trim redundant repetitions in `yukon_hints`, `now_row`, `kits.rs`, `tab_focus_tests`, `card::styles`, and settings/board fit tests where the code does not branch on the multiplied axis, bringing local `check --quick` down to **~50–70 s estimate**.

## Decisions After the Review (2026-12-04)

The owner accepted the proposals with the changes below (decision T-66). Where a later section says something else, this one counts.

- **The gains of the two interface cards overlap.** Their single estimates add up to 65–83 s, but the `oxysol-tui` binary runs for 72.20 s altogether. Both together can save about 50–57 s (estimate), so `check --quick` ends near 50–70 s.
- **Docs-only check in `pr.yml`:** the step moves behind `rust-cache`. The rule stays in `xtask/src/affected.rs` alone and is not copied into a shell script. The gain is therefore smaller than the 24 s and 38 s of the whole step, and is measured in the card.
- **Yukon hints:** all 40 seeds and all cards stay. The test reads `guidance()` and draws a full screen only a few times per variant, so nothing is checked less.
- **`tab_focus_tests`:** every theme, color-vision mode, color depth and glyph mode stays, because accessibility is a requirement and a theme may set modifiers. Only the repeated draws of an unchanged frame go.
- **Debug information:** `debug = "line-tables-only"` is accepted.

## Table of Contents

- [Abstract: Main Results and What to Do](#abstract-main-results-and-what-to-do)
- [Decisions After the Review (2026-12-04)](#decisions-after-the-review-2026-12-04)
- [P7-53 Quality Review: Summary of the Four Suites](#p7-53-quality-review-summary-of-the-four-suites)
- [Suite 1: `tests/architecture` (16 Tests, 0.04 s)](#suite-1-testsarchitecture-16-tests-004-s)
- [Suite 2: `tests/e2e` (6 Tests, 0.11 s)](#suite-2-testse2e-6-tests-011-s)
- [Suite 3: `tests/integration` (48 Tests, 1.80 s + 1.30 s `dev-bridge`)](#suite-3-testsintegration-48-tests-180-s--130-s-dev-bridge)
- [Suite 4: `crates/core/tests` (32 Tests, 7.73 s `playout` + 0.02 s `flows`)](#suite-4-cratescoretests-32-tests-773-s-playout--002-s-flows)
- [Ignored and Slow Targets Across Workflows](#ignored-and-slow-targets-across-workflows)
- [Chance Failures and Runtime Risks](#chance-failures-and-runtime-risks)
- [Coverage Gaps Ordered by Harm](#coverage-gaps-ordered-by-harm)
- [Rules for Reviewing Unit Tests](#rules-for-reviewing-unit-tests)
- [Approved Scope for Phase 8 Cleanup (P8-22, P8-26 to P8-28)](#approved-scope-for-phase-8-cleanup-p8-22-p8-26-to-p8-28)
- [P7-54 Measurement Conditions and Commands](#p7-54-measurement-conditions-and-commands)
- [Build, Link, and `check --quick` Timings](#build-link-and-check---quick-timings)
- [Per-Binary Compile, Link, and Run Timings](#per-binary-compile-link-and-run-timings)
- [CI Timings Across the Last Ten Successful Runs](#ci-timings-across-the-last-ten-successful-runs)
- [Slowest 50 Tests Across the Workspace](#slowest-50-tests-across-the-workspace)
- [One-Thread Time Sum by Package and Module](#one-thread-time-sum-by-package-and-module)
- [Why the Time Goes Where It Does](#why-the-time-goes-where-it-does)
- [Proposals Ordered by Seconds Saved](#proposals-ordered-by-seconds-saved)
- [Evaluation of Every Candidate Lever](#evaluation-of-every-candidate-lever)
- [Gain Without Removing or Weakening Any Test](#gain-without-removing-or-weakening-any-test)
- [Pull-Request Cards (P8-45 to P8-51)](#pull-request-cards-p8-45-to-p8-51)
- [Navigation by Counted Keys (O-165)](#navigation-by-counted-keys-o-165)

## P7-53 Quality Review: Summary of the Four Suites

1. Reviewed all 102 tests across four suites: 16 in `tests/architecture`, 6 in `tests/e2e`, 48 in `tests/integration`, and 32 in `crates/core/tests` (102 rows in the tables below matching 102 `#[test]` attributes in the files).
2. Verdicts across the 102 tests: 70 keep, 22 improve, 3 merge, 1 move, and 6 remove.
3. No test is marked remove or merge without naming the surviving test and assertion that catches the same fault; all 6 removals and 3 merges are verified against the surviving code.
4. Ten tests carry silent-pass or hollow-assertion defects: all 6 tests in `tests/e2e/main.rs` and 2 tests in `tests/integration/sqlite_storage.rs` return early without failing on setup or query errors, `tests/integration/autosave.rs:366` never tests the invalid-theme alert named in its title, and `crates/core/tests/flows/tripeaks.rs:22` never asserts uncovering or re-covering a parent card.
5. Highest-harm storage gaps: no test checks corrupt `settings` or `games` rows in SQLite, failed-migration transaction rollback, or a saved game and settings surviving v1-to-v7 schema migrations.
6. Highest-harm engine gap: `crates/core/tests/flows/golden.rs` pins only 11 of 15 variants, omitting Russian, Alaska, Moosehide, and Australian Patience (whose 28-plus-24 stock deal is distinct).
7. Highest-harm architecture gaps: `crates/tui/Cargo.toml` uses an 8-crate blocklist instead of an allowlist, `xtask/Cargo.toml` is not checked to keep `oxysol-audio` without `device`, and `crates/tui/src` has no check for non-test I/O, raw colors outside theme and flag drawing, or bypassing `Session`.
8. Full interactive player journeys from startup to win, save, resume, and pause over real `SqliteStorage` and `TestBackend` wait for the phase-9 E2E harness (P7-01); storage, architecture, golden-deal, CLI-error, and `ThreadSolver`-to-SQLite gaps do not wait for P7-01 and belong in P8-22.
9. All four ignored core/audio suites (`curated_seeds`, `solver_perf`, `hint_perf`, and hardware audio) run in neither `.github/workflows` nor `xtask`; only `playout` runs automatically.
10. Suite counts check: 16 + 6 + 48 + 32 = 102 table rows against 102 `#[test]` attributes across the 17 test files with tests (plus 3 helper/module files with 0 tests).

## Suite 1: `tests/architecture` (16 Tests, 0.04 s)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `core_dependencies_contain_only_serde_and_thiserror` | `tests/architecture/main.rs:22` | 0.00 / 0.00 | Disallowed crate in `crates/core` `[dependencies]` | improve | Also forbid `[build-dependencies]` and restrict `[dev-dependencies]` to `serde_json` so UI or I/O crates cannot enter via other sections. |
| `tui_dependencies_contain_no_disallowed_crates` | `tests/architecture/main.rs:27` | 0.00 / 0.00 | One of 8 named crates in `crates/tui` `[dependencies]` | improve | Replace the incomplete 8-crate blocklist (missing `arboard`, `time`, `resvg`, and future I/O crates) with an allowlist matching `architecture.md` across all manifest sections. |
| `music_dependencies_contain_only_midly_serde_and_thiserror` | `tests/architecture/main.rs:86` | 0.00 / 0.00 | Unexpected dependency or dev/build section in `crates/music` | keep | Enforces the strict allowlist and empty dev/build sections of `oxysol-music`. |
| `audio_dependencies_contain_only_allowed_crates` | `tests/architecture/main.rs:98` | 0.00 / 0.00 | Disallowed crate, dev/build section, or non-optional `cpal` in `crates/audio` | keep | Enforces the `oxysol-audio` allowlist and keeps `cpal` optional behind feature `device`. |
| `mst_dependencies_contain_only_oxysol_music_midly_and_thiserror` | `tests/architecture/main.rs:131` | 0.00 / 0.00 | Unexpected dependency or dev/build section in `crates/mst` | keep | Enforces the strict dependency boundary of `oxysol-mst`. |
| `core_and_tui_do_not_depend_on_music_or_audio` | `tests/architecture/main.rs:146` | 0.00 / 0.00 | `core` or `tui` adding `oxysol-music` or `oxysol-audio` in any manifest section | keep | Currently the only check covering `dev-dependencies` and `build-dependencies` of `core` and `tui`; could merge once the two tests above cover all sections. |
| `root_does_not_depend_on_cpal_or_runtime_music` | `tests/architecture/main.rs:161` | 0.00 / 0.00 | Root `Cargo.toml` pulling `cpal` directly or `oxysol-music` outside dev-deps | keep | Keeps device and synth wiring behind `oxysol-audio` while allowing root dev-deps for audio tests. |
| `game_packages_do_not_depend_on_mst` | `tests/architecture/main.rs:178` | 0.00 / 0.00 | Any game crate linking `oxysol-mst` in any manifest section | keep | Enforces the `AGENTS.md` rule that `oxysol-mst` is never linked into `oxysol` or its libraries. |
| `core_source_contains_no_io_time_process_or_printing` | `tests/architecture/main.rs:197` | 0.03 / 0.03 | `crates/core/src` referencing forbidden `std::*` modules or `println`/`eprintln` | improve | Also reject `print`/`eprint` macros and grouped `std::{fs, io}` imports so engine purity cannot be bypassed by import syntax. |
| `music_source_contains_no_io_time_process_or_printing` | `tests/architecture/main.rs:202` | 0.00 / 0.00 | `crates/music/src` using I/O, clock, threads, process, or `println`/`eprintln` | improve | Apply the same shared helper hardening for `print`/`eprint` and grouped `std::{...}` imports. |
| `mst_source_contains_no_io_time_process_or_printing` | `tests/architecture/main.rs:207` | 0.01 / 0.01 | `crates/mst/src` using I/O, clock, threads, process, or `println`/`eprintln` | improve | Apply the same shared helper hardening so `.mst` parsing stays free of system access. |
| `audio_source_contains_no_io_fs_env_net_process_or_printing` | `tests/architecture/main.rs:212` | 0.01 / 0.01 | `crates/audio/src` using fs, io, env, net, process, or `println`/`eprintln` | improve | Apply the same `print`/`eprint` and grouped-import hardening while still allowing `std::time` and `std::thread` in `player`. |
| `core_lib_does_not_contain_pub_mod_games` | `tests/architecture/main.rs:271` | 0.00 / 0.00 | `crates/core/src/lib.rs` exposing `pub mod games` | improve | Also forbid `pub use games` and `pub use crate::games` with whitespace normalization so concrete game types cannot leak out of `oxysol-core`. |
| `rusqlite_is_declared_only_by_the_root_package` | `tests/architecture/main.rs:303` | 0.00 / 0.00 | Non-root workspace member mentioning `rusqlite`, or root dropping it | keep | Keeps SQLite confined to `oxysol` across all six non-root manifests including `xtask`. |
| `main_installs_the_panic_hook_before_the_terminal_starts` | `tests/architecture/main.rs:341` | 0.00 / 0.00 | `src/main.rs` calling `oxysol_tui::run` before `panic_hook::install` | keep | Guards terminal restoration on panic; note that `str::find` scans the whole file so a comment mentioning either name could mislead it. |
| `the_binary_uses_the_console_subsystem_and_no_console_api` | `tests/architecture/main.rs:354` | 0.01 / 0.01 | `src/` mentioning `windows_subsystem`, `AttachConsole`, or `AllocConsole` | keep | Enforces decision T-10 across all root source files so double-click and console launch stay intact. |

## Suite 2: `tests/e2e` (6 Tests, 0.11 s)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `version_prints_the_version_and_exits_zero` | `tests/e2e/main.rs:25` | 0.02 / 0.04 | `--version` failing or mismatching `OXYSOL_VERSION` or `metadata.toml` major.minor | improve | Fail instead of returning silently when `tempdir()` fails, and clear `LC_ALL`, `LC_MESSAGES`, and `LANG` in `run_oxysol`. |
| `version_prints_the_copyright_and_the_licence_on_a_second_line` | `tests/e2e/main.rs:47` | 0.02 / 0.03 | `--version` omitting the second legal line with author and license | improve | Fail on `tempdir()` error instead of returning silently; combining its assertions into the first `--version` test would also save one child-process spawn. |
| `help_prints_the_options_and_exits_zero` | `tests/e2e/main.rs:79` | 0.05 / 0.07 | `--help` or `-h` failing or dropping `--seed`, `-h`, or `-fs` | improve | Fail on `tempdir()` error and also assert `--ascii`, `--colors`, `--priority`, and `--new-window` in help output. |
| `an_unknown_argument_exits_with_two` | `tests/e2e/main.rs:104` | 0.02 / 0.04 | Unknown flag returning wrong exit code or omitting `--help` on stderr | improve | Fail on `tempdir()` error and also check invalid flag values (`--seed abc`, `--colors 8`) exit with code 2. |
| `default_build_rejects_dev_bridge_and_hides_it_from_help` | `tests/e2e/main.rs:120` | 0.07 / 0.10 | Default build accepting `--dev-bridge`/`--dev-log` or listing them in `--help` | improve | Fail on `tempdir()` error; otherwise catches a real release-binary boundary (T-42) that unit tests in `src/cli.rs` cannot prove on the executable. |
| `a_panic_leaves_a_log_record_and_a_failing_exit_code` | `tests/e2e/main.rs:140` | 0.03 / 0.05 | Panic hook failing to log `oxysol::critical`, name `oxysol.log` on stderr, or exit non-zero | improve | Fail on `tempdir()` error; otherwise high value as the sole child-process test of the real panic hook. |

## Suite 3: `tests/integration` (48 Tests, 1.80 s + 1.30 s `dev-bridge`)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `old_json_settings_keep_the_same_audible_result` | `tests/integration/audio.rs:26` | 0.00 / 0.00 | Legacy JSON (`volume`, `cues`, `music`, `sound_style`) parsing wrongly into `Settings::audio()` | move | Tests `Settings` JSON compatibility without touching `oxysol::audio`; move into `tests/integration/sqlite_storage.rs` via `SqliteStorage::load_settings` (since `oxysol-tui` lacks `serde_json`). |
| `a_remote_session_runs_without_sound` | `tests/integration/audio.rs:75` | 0.00 / 0.01 | Remote `TerminalCaps` failing to return `RemoteSession` or crashing `App` | improve | Also open Settings Sound tab to verify the UI shows the remote-unavailable reason rather than only pressing Down, Up, and `q` (status alone overlaps `src/audio/tests.rs:63`). |
| `a_remote_session_never_reopens_on_tick` | `tests/integration/audio.rs:84` | 0.00 / 0.01 | Remote session reopening a device or quitting on `Input::Tick` | merge | `src/audio/tests.rs:63` (line 67) and `tests/integration/audio.rs:75` (line 77) already assert `AudioStatus::RemoteSession` which only `NullAudio` can return (`device_status` in `src/audio/mod.rs:90-96` never returns `RemoteSession`), and `tests/integration/audio.rs:432` (lines 451, 459, 466) already ticks `App`; fold one `Input::Tick` call into `a_remote_session_runs_without_sound`. |
| `a_failing_device_runs_without_sound` | `tests/integration/audio.rs:269` | 0.00 / 0.00 | Failed device open breaking `App` startup or menu loop | keep | Verifies `RunnerAudio` in `NoDevice` state wired into `App` (note overlap on status checks with `src/audio/tests/status.rs:5`; opening Settings Sound tab would add stronger UI coverage). |
| `a_failing_device_accepts_settings_and_cues` | `tests/integration/audio.rs:280` | 0.00 / 0.00 | `configure`, `play`, or `stop` panicking or flipping `available()` after failed open | merge | `src/audio/tests/status.rs:5` (`a_failing_device_is_silent_and_reports_no_device`, lines 33-38) already calls `with_opener`, `configure`, and `play` and asserts `status() == NoDevice` and `available() == false`; add the single `audio.stop(AudioChannel::Win)` call there. |
| `the_default_style_plays_on_the_default_device` | `tests/integration/audio.rs:292` | ignored | Real `cpal` hardware failing to play cues (ignored manual test) | keep | Manual hardware smoke test that cannot run on headless CI runners; `#[ignore]` keeps it out of automated runs. |
| `fatal_loss_drops_stream_throttles_reopen_to_two_seconds_and_recovers` | `tests/integration/audio.rs:304` | 0.02 / 0.02 | `RunnerAudio` plus `Player` failing to drop a dead stream, throttle reopen to 2 s, or resume audible music | keep | Tests the `RunnerAudio` plus embedded-assets plus `Player` recovery seam including playlist continuity (`second_samples` differs from `first_samples`), beyond `crates/audio/src/player/tests.rs:32`. |
| `reopening_at_a_new_sample_rate_reloads_assets_and_preserves_settings_and_state` | `tests/integration/audio.rs:341` | 0.40 / 0.44 | Reopen at 88.2 kHz failing to reload assets at the new rate or dropping settings/scene | keep | Unique test verifying doubled block durations for embedded `drum_roll_1` and `card_pick` at 88.2 kHz vs 44.1 kHz through `RunnerAudio` and `to_runner_settings`. |
| `app_tick_reopens_device_and_settings_reflect_every_state` | `tests/integration/audio.rs:432` | 0.02 / 0.02 | `App::handle(Input::Tick)` failing to drive audio reopen or Settings failing to lock/unlock Timbre | keep | Unique `App`-to-`RunnerAudio`-to-`Player` tick-reopen test; note that lines 436-443 hardcode menu/tab step counts (3x Down, 3x Tab). |
| `resume_in_a_new_app_restores_piles_history_seed_and_time` | `tests/integration/autosave.rs:127` | 0.12 / 0.26 | `App` plus `SqliteStorage` losing piles, cursor, seed, variant, redo tail, or elapsed time across restart | keep | Core cross-crate save and resume journey over real SQLite that `crates/tui/src/app/persist_tests.rs:53` (`MemoryStorage`) cannot cover. |
| `quitting_keeps_the_save_and_leaves_the_history_row_open` | `tests/integration/autosave.rs:162` | 0.08 / 0.17 | Quit confirmation dialog clearing `saved_game` or closing the open SQLite `games` row | keep | Verifies the quit dialog and `SqliteStorage` state after drop and reopen. |
| `dealing_over_a_save_records_the_old_game_as_abandoned` | `tests/integration/autosave.rs:181` | 0.12 / 0.24 | Dealing over an active save failing to mark the old SQLite row `Abandoned` with elapsed time | keep | Catches ordering or transaction regressions across `finish_game`, `clear_game`, `start_game`, and `save_game` in SQLite. |
| `a_corrupt_save_alerts_is_removed_and_the_menu_stays` | `tests/integration/autosave.rs:205` | 0.09 / 0.17 | Corrupt `saved_game.record` JSON in SQLite crashing startup instead of alerting and clearing | keep | Tests real `SqliteStorage::load_game` `Corrupt` propagation into `App::new` recovery. |
| `an_unreplayable_save_alerts_and_is_removed` | `tests/integration/autosave.rs:227` | 0.10 / 0.20 | Valid JSON save with `cursor > moves.len()` crashing resume instead of alerting and abandoning | keep | Covers the SQLite-to-`Session::restore`-to-`App::discard_unusable_save` error seam. |
| `a_storage_that_fails_on_write_alerts_once_and_the_game_goes_on` | `tests/integration/autosave.rs:320` | 0.05 / 0.10 | Repeated `save_game` errors spamming alerts or blocking play | keep | Tests partial failure (`save_game` fails while `start_game` succeeds on real SQLite) plus `Esc` not re-alerting, distinct from `crates/tui/src/app/persist_tests.rs:164` (`MemoryStorage::failing`). |
| `a_restart_without_undo_is_stored_at_once_and_survives_quit_and_resume` | `tests/integration/autosave.rs:343` | 0.10 / 0.21 | No-undo restart failing to persist `restarts` immediately or reload `undo_allowed = false` on resume | keep | Covers `App` calling `SqliteStorage::record_restart` and reloading `restarts` and `undo_allowed` via `LEFT JOIN games`. |
| `user_theme_file_in_data_dir_loads_into_app_and_invalid_alerts` | `tests/integration/autosave.rs:366` | 0.03 / 0.04 | Valid on-disk `theme.toml` loading into `App` with saved `ThemeId::Custom` | improve | Despite `_and_invalid_alerts` in its name, it never writes an invalid or low-contrast `theme.toml` and never asserts `Modal::Alert`; add both failure paths and move out of `autosave.rs`. |
| `dev_bridge_drives_menus_seeded_klondike_keyboard_mouse_resize_and_quit` | `tests/integration/dev_bridge.rs:67` | 0.19 / 0.26 | `--dev-bridge` child process failing menu, Klondike, mouse, too-small resize, tick, snapshot, or quit | keep | End-to-end child-process check of the JSON-lines bridge over real pipes (lines 72-80 hardcode 3x Down to Settings). |
| `dev_bridge_handles_malformed_json_unknown_commands_and_illegal_move_events` | `tests/integration/dev_bridge.rs:149` | 0.05 / 0.07 | Bridge process crashing on bad JSON/commands or omitting `move_rejected` and `last_error` | keep | Distinct from `src/dev_bridge/tests.rs:54` because it verifies `move_rejected`/`last_error` and real process exit 0 with empty stderr. |
| `dev_bridge_is_byte_identical_across_runs_with_same_seed_and_script` | `tests/integration/dev_bridge.rs:173` | 0.86 / 1.22 | Non-determinism making two `--dev-bridge --seed` runs produce different stdout bytes | keep | Enforces the T-42 byte-identical determinism contract across two separate child processes. |
| `dev_log_records_all_events_and_fails_cleanly_on_unwritable_path` | `tests/integration/dev_bridge.rs:202` | 0.18 / 0.25 | `--dev-log` missing event kinds, failing to exit 1 on bad path, or accepting `--dev-log` alone | keep | Verifies real CLI wiring and exit codes 1 and 2 in `src/main.rs` (the five log-kind assertions overlap `src/dev_bridge/tests.rs:88`). |
| `the_guide_setting_survives_a_save_and_a_load` | `tests/integration/guide_setting.rs:23` | 0.02 / 0.05 | `guide_panel = false` failing to round-trip through `SqliteStorage` | remove | `tests/integration/sqlite_storage.rs:179` (line 202 asserts `load_settings()` equality after reopen) and `crates/tui/src/settings/tests.rs:67` (line 75 asserts `guide_panel = false` serde round-trip) catch both halves; SQLite stores `Settings` as one JSON blob (`src/storage/sqlite.rs:33`). |
| `settings_saved_before_the_guide_existed_load_with_the_panel_on` | `tests/integration/guide_setting.rs:41` | 0.02 / 0.04 | Legacy JSON row without `guide_panel` failing to default `guide_panel = true` and `master = 30` | merge | `crates/tui/src/settings/tests.rs:29` (line 32 asserts `guide_panel` default on legacy text) and `tests/integration/audio.rs:26` (line 32 asserts legacy JSON `volume` mapping); combine into one SQLite legacy-JSON test in `sqlite_storage.rs` and remove `guide_setting.rs`. |
| `a_version_one_database_keeps_its_rows_and_gains_the_new_columns` | `tests/integration/migration.rs:70` | 0.06 / 0.15 | v1-to-v7 migration losing rows or setting wrong defaults for `moves` and `undo_allowed` | keep | Covers the earliest released schema v1 through all six forward migrations. |
| `a_migrated_database_is_stamped_with_the_current_version_and_records_new_games` | `tests/integration/migration.rs:90` | 0.08 / 0.19 | v1-to-v7 migration failing to set `user_version = 7` or write/read new games afterward | keep | Checks the `user_version == 7` stamp and post-migration insert/finish behavior. |
| `a_version_two_database_gains_the_proof_column_and_keeps_its_rows` | `tests/integration/migration.rs:141` | 0.08 / 0.25 | v2-to-v7 migration failing to add nullable `proof` or dropping v2 rows | keep | Exercises `MIGRATIONS.iter().skip(2)` from a v2 database. |
| `a_recorded_proof_survives_a_reopen` | `tests/integration/migration.rs:155` | 0.10 / 0.24 | `record_proof` failing to persist `Proof::Winnable` or accept unknown `GameId(999)` | improve | Sole test of `SqliteStorage::record_proof`; also test `Proof::Unwinnable` and `Proof::Unknown` so all arms of `proof_to_column` and `proof_from_column` are exercised. |
| `a_version_three_database_reads_its_old_rows_with_no_restarts` | `tests/integration/migration.rs:201` | 0.13 / 0.29 | v3-to-v7 migration failing to default `restarts = 0` or losing v3 `proof` and `undo_allowed = 0` | keep | Exercises `MIGRATIONS.iter().skip(3)` while verifying existing v3 column values survive. |
| `a_restart_recorded_after_the_migration_survives_a_reopen` | `tests/integration/migration.rs:222` | 0.11 / 0.31 | `record_restart` failing to increment past 1 or failing to reject unknown `GameId(999)` | keep | Sole test verifying repeated `record_restart` increments and unknown-`GameId` error handling in SQLite. |
| `a_version_four_database_reads_its_old_rows_with_zero_assist_counters` | `tests/integration/migration.rs:258` | 0.12 / 0.31 | v4-to-v7 migration failing to zero all five assist columns or losing v4 `restarts = 2` | keep | Exercises `MIGRATIONS.iter().skip(4)` and verifies v4 `restarts` survives alongside default assist counters. |
| `assist_counters_written_after_the_migration_survive_a_reopen` | `tests/integration/migration.rs:276` | 0.13 / 0.34 | `record_assist` failing to persist all five counters, clobbering other rows, or accepting `GameId(999)` | keep | Sole test in the repository exercising `SqliteStorage::record_assist`. |
| `a_version_five_database_reads_its_old_rows_with_the_default_rules` | `tests/integration/migration.rs:333` | 0.16 / 0.40 | v5-to-v7 migration failing to default `games.options` to `{}` (`GameOptions::DEFAULT`) | keep | Exercises `MIGRATIONS.iter().skip(5)` and verifies `options_from_column("{}")` on old rows. |
| `the_options_of_a_game_survive_a_reopen_and_only_its_own_are_kept` | `tests/integration/migration.rs:347` | 0.17 / 0.43 | `start_game` failing to normalize `GameOptions::for_variant` or round-trip options across reopen | keep | Sole test checking SQLite `start_game` option normalization and reopen persistence. |
| `a_version_six_database_gains_is_deleted_with_all_rows_visible_and_clearable` | `tests/integration/migration.rs:385` | 0.19 / 0.51 | v6-to-v7 migration failing to add `is_deleted DEFAULT 0` with rows visible and soft-deletable | keep | Exercises `MIGRATIONS.iter().skip(6)` and confirms `clear_history` soft-deletes migrated rows. |
| `missing_rows_are_none` | `tests/integration/sqlite_storage.rs:50` | 0.02 / 0.03 | Fresh DB failing to return `Ok(None)` and empty `history()` | keep | Enforces the `Storage` contract for empty tables. |
| `settings_round_trip_and_replace` | `tests/integration/sqlite_storage.rs:59` | 0.03 / 0.05 | `save_settings` failing initial insert or `INSERT OR REPLACE` update | keep | Covers singleton `settings` insert and overwrite under `CHECK (id = 1)`. |
| `game_round_trip_replace_and_clear` | `tests/integration/sqlite_storage.rs:73` | 0.05 / 0.10 | `save_game`, `load_game`, or repeated `clear_game` failing | keep | Covers full singleton `saved_game` lifecycle including idempotent second clear. |
| `a_saved_game_keeps_the_undo_mode_of_its_game` | `tests/integration/sqlite_storage.rs:96` | 0.05 / 0.10 | `LEFT JOIN games` in `read_game` losing `undo_allowed` across reopen | keep | Directly tests the join that keeps `undo_allowed` normalized in `games`. |
| `history_keeps_exact_seeds_variants_and_outcomes` | `tests/integration/sqlite_storage.rs:121` | 0.09 / 0.16 | `u64` seed bit-casting (`1 << 63`, `u64::MAX`), variant, outcome, moves, or timestamps corrupting in SQLite | keep | Guards 64-bit unsigned-to-signed SQLite integer conversion and open vs finished history fields. |
| `reopening_keeps_everything` | `tests/integration/sqlite_storage.rs:179` | 0.04 / 0.09 | Uncommitted transactions losing `settings`, `saved_game`, or `games` on reopen | keep | Verifies durable commit of all three tables across connection drop and reopen. |
| `finishing_an_unknown_game_is_an_error` | `tests/integration/sqlite_storage.rs:212` | 0.02 / 0.03 | `finish_game` silently succeeding when `WHERE id = ?` matches 0 rows | keep | Catches silent no-op updates in `close_game`. |
| `a_newer_schema_version_is_incompatible_and_left_untouched` | `tests/integration/sqlite_storage.rs:220` | 0.03 / 0.05 | Newer `user_version` failing to return `Incompatible` or erroneously quarantining the file | keep | Protects user databases created by newer builds from being damaged by an older binary. |
| `a_fresh_database_is_stamped_with_the_supported_version` | `tests/integration/sqlite_storage.rs:244` | 0.03 / 0.03 | Fresh open or second open failing to stamp `PRAGMA user_version` | keep | Guards schema version initialization and idempotent reopen. |
| `a_corrupt_file_is_renamed_and_the_next_open_starts_empty` | `tests/integration/sqlite_storage.rs:258` | 0.02 / 0.03 | Garbage DB file not returning `Corrupt`, not renaming to `.corrupt`, or blocking next open | keep | Enforces the corrupt-database quarantine and recovery contract in `src/storage/open.rs`. |
| `an_unwritable_location_is_an_io_error_with_a_source` | `tests/integration/sqlite_storage.rs:278` | 0.00 / 0.00 | Blocked directory returning wrong error variant or dropping `io::Error` source | keep | Enforces `StorageError::Io` classification and `AGENTS.md` error-source preservation. |
| `a_damaged_saved_game_is_corrupt_without_losing_the_rest` | `tests/integration/sqlite_storage.rs:293` | 0.04 / 0.09 | Bad JSON in `saved_game.record` failing to return `Corrupt` or losing `settings` | keep | Verifies row-level corruption in `saved_game` stays isolated from `settings`. |
| `clear_history_soft_deletes_rows_keeps_saved_game_and_records_new_games` | `tests/integration/sqlite_storage.rs:324` | 0.10 / 0.20 | `clear_history` hard-deleting rows, removing `saved_game`, or blocking new games | improve | Replace the five silent `let Ok(...) = ... else { return; }` guards (lines 327, 338, 364, 374, 382) with assertions so errors fail the test instead of passing silently. |
| `a_saved_game_resumed_after_clearing_history_counts_when_finished` | `tests/integration/sqlite_storage.rs:394` | 0.07 / 0.14 | Finishing a soft-deleted active game failing to restore `is_deleted = 0` in `history()` | improve | Replace the three silent `let Ok(...) = ... else { return; }` guards (lines 397, 401, 414) with assertions so errors fail instead of passing silently. |

## Suite 4: `crates/core/tests` (32 Tests, 7.73 s `playout` + 0.02 s `flows`)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `every_curated_seed_is_winnable_and_replays` | `crates/core/tests/curated_seeds.rs:26` | ignored | Curated table seed failing solver proof within 40x budget or failing replay to win (ignored) | improve | Fix the stale "210 deals" comment and ignore message to 225 (15 variants x 5 levels x 3 seeds); drop `PROOF_BUDGET_FACTOR` once T-60 regenerates the table. |
| `play_two_hundred_seeds_by_hints_only` | `crates/core/tests/hint_perf.rs:61` | ignored | `Session::hint()` answering a move the session then refuses, or applying a hint that returns to a position the deal already had (the test's own `seen` set), across 4,200 deals, plus manual hint benchmark (ignored) | keep | Serves as the manual T-48 and P6-11 benchmark; `#[ignore]` keeps it out of CI while asserting legality on every move it plays. |
| `random_playouts_keep_the_game_contract` | `crates/core/tests/playout.rs:141` | 6.83 / 7.50 | Any of 15 variants breaking legality, immutability on error, hint legality, card conservation, restore, or undo/redo | improve | High-value contract fuzzer; extend with a pass over non-default `GameOptions` and verify `forced_finish()` when `Some`, with runtime measured in P7-54. |
| `deals_are_reproducible_and_seed_dependent` | `crates/core/tests/playout.rs:150` | 0.00 / 0.00 | `deal(variant, 42)` not deterministic or matching `deal(variant, 43)` | remove | Strict subset of `crates/core/src/game.rs:346` (`deal_is_deterministic_and_depends_on_the_seed`), whose lines 348-350 make the identical `assert_eq` and `assert_ne` checks over `Variant::ALL` on seeds 42 and 43. |
| `solve_fifty_seeds_per_variant` | `crates/core/tests/solver_perf.rs:57` | ignored | Solver returning a `Winnable` line that fails to replay to win, plus manual solver benchmark (ignored) | keep | Serves as the manual solver benchmark for T-29, T-41, T-45, T-52, and T-60 and verifies replay on every `Winnable` seed it finds. |
| `klondike_draw_one_deal_is_pinned` | `crates/core/tests/flows/golden.rs:194` | 0.00 / 0.00 | Shuffle, deck order, or Klondike Draw 1 dealing change breaking saves and seeds (T-03, R-18) | keep | Pins the full seed-42 initial layout for Klondike Draw 1. |
| `klondike_draw_three_deal_is_pinned` | `crates/core/tests/flows/golden.rs:199` | 0.00 / 0.00 | Klondike Draw 3 initial deal diverging from pinned seed-42 layout | keep | Pins Klondike Draw 3 deal independently of Draw 1 (constants can be shared without dropping the test). |
| `spider_one_suit_deal_is_pinned` | `crates/core/tests/flows/golden.rs:204` | 0.00 / 0.00 | Spider 1-suit 104-card deck or deal order changing | keep | Pins the seed-42 initial layout for Spider 1 suit. |
| `spider_two_suits_deal_is_pinned` | `crates/core/tests/flows/golden.rs:209` | 0.00 / 0.00 | Spider 2-suit 104-card deck or deal order changing | keep | Pins the seed-42 initial layout for Spider 2 suits. |
| `spider_four_suits_deal_is_pinned` | `crates/core/tests/flows/golden.rs:214` | 0.00 / 0.00 | Spider 4-suit 104-card deck or deal order changing | keep | Pins the seed-42 initial layout for Spider 4 suits. |
| `freecell_deal_is_pinned` | `crates/core/tests/flows/golden.rs:219` | 0.00 / 0.00 | FreeCell deal order changing | keep | Pins the seed-42 initial layout for FreeCell. |
| `pyramid_relaxed_deal_is_pinned` | `crates/core/tests/flows/golden.rs:224` | 0.00 / 0.00 | Pyramid Relaxed stock or pyramid layout changing | keep | Pins the seed-42 initial layout for Pyramid Relaxed. |
| `pyramid_classic_deal_is_pinned` | `crates/core/tests/flows/golden.rs:229` | 0.00 / 0.00 | Pyramid Classic deal diverging from pinned seed-42 layout | keep | Pins Pyramid Classic deal independently of Relaxed. |
| `yukon_classic_deal_is_pinned` | `crates/core/tests/flows/golden.rs:247` | 0.00 / 0.00 | Yukon Classic deal order or face-down counts changing | keep | Pins the seed-42 initial layout for Yukon Classic. |
| `golf_deal_is_pinned` | `crates/core/tests/flows/golden.rs:262` | 0.00 / 0.00 | Golf deal order or initial waste card changing | keep | Pins the seed-42 initial layout for Golf. |
| `tripeaks_deal_is_pinned` | `crates/core/tests/flows/golden.rs:298` | 0.00 / 0.00 | TriPeaks peak layout, face-up row, stock, or initial waste changing | keep | Pins the seed-42 initial layout for TriPeaks. |
| `a_scripted_run_plays_down_a_column_and_undoes_it` | `crates/core/tests/flows/golf.rs:17` | 0.00 / 0.00 | Golf column play, `TargetRejects` rejection, undo, or redo failing through `Session` | keep | Deterministic scripted `Session` scenario checking concrete rank transitions (`Three`, `Two`, `Ace`) and state preservation on error. |
| `the_stock_is_one_pass_and_survives_undo_and_restore` | `crates/core/tests/flows/golf.rs:38` | 0.00 / 0.00 | Golf 16-card stock drain, `StockEmpty`, undo, or `Session::restore` failing | keep | Covers Golf stock exhaustion and restore through `Session`. |
| `the_variant_is_saved_by_name` | `crates/core/tests/flows/golf.rs:48` | 0.00 / 0.00 | `Variant::Golf` serializing under a name other than `"golf"` in `SessionRecord` | remove | `crates/core/src/game.rs:279` (`variant_json_is_stable`, lines 315 and 320) pins `Variant::Golf` to `"golf"`, and `crates/core/tests/flows/record.rs:31` (line 33) pins `SessionRecord`'s `"variant"` key. |
| `a_small_record_serializes_to_the_pinned_json` | `crates/core/tests/flows/record.rs:31` | 0.00 / 0.00 | `SessionRecord`, `Move::Stock`, `Move::Transfer`, `Tableau`/`Foundation`, or default-options omission changing JSON | improve | Also pin `Move::Remove` (pair and lone king) and `PileRef::Cell`, `Waste`, and `Pyramid` so every save-format variant is locked down. |
| `the_pinned_json_restores_the_same_game` | `crates/core/tests/flows/record.rs:37` | 0.00 / 0.00 | Pre-P6-06 `SessionRecord` JSON (without `"options"`) failing to parse or replay on Klondike Draw 3 | keep | Guards backward compatibility of older saved-game JSON against a real deal. |
| `the_largest_seed_survives_json` | `crates/core/tests/flows/record.rs:46` | 0.00 / 0.00 | `u64::MAX` seed losing precision in JSON or `Session::restore` | keep | Guards exact 64-bit unsigned seed JSON round-trip in `SessionRecord`. |
| `non_default_options_round_trip_in_session_record` | `crates/core/tests/flows/record.rs:58` | 0.00 / 0.00 | Non-default `GameOptions` omitted from `SessionRecord` JSON or lost on `Session::restore` | keep | Sole test checking `"options"` serialization through `serde_json` (`crates/core/src/session/tests.rs:286` skips JSON). |
| `every_variant_survives_a_full_session_flow` | `crates/core/tests/flows/scenario.rs:105` | 0.01 / 0.01 | Any of 15 variants breaking 10-step play, JSON round-trip, undo, redo, redo-tail truncation, or `restart` | keep | Covers redo-tail truncation and `restart()` across all 15 variants (`playout.rs:141` tests neither). |
| `klondike_recycle_survives_undo_redo_restore_and_restart` | `crates/core/tests/flows/stock.rs:38` | 0.00 / 0.00 | Klondike `stock_status` recycle count drifting across undo, redo, prefix/full restore, or restart | keep | Covers `Session` replay rebuilding Klondike recycle counters (not tested in `games/klondike/tests/stock.rs`). |
| `pyramid_relaxed_counts_passes_and_survives_restore` | `crates/core/tests/flows/stock.rs:62` | 0.00 / 0.00 | Pyramid Relaxed 3-pass counter drifting across full/prefix `Session::restore` | keep | Covers `Session::restore` prefix rebuilding Pyramid Relaxed `recycles` and `recycles_left`. |
| `pyramid_classic_refuses_the_first_recycle` | `crates/core/tests/flows/stock.rs:85` | 0.00 / 0.00 | Pyramid Classic allowing a recycle or reporting wrong `stock_status` | remove | `crates/core/src/games/pyramid/tests/stock.rs:61` (`classic_has_no_recycle_and_refuses_it_at_once`, lines 64-65) and `:33` (lines 36-37) assert the same `MoveError::StockEmpty` and `stock_status(0, 0)`; this test never calls undo, redo, or restore. |
| `spider_deals_left_follow_undo_and_restore` | `crates/core/tests/flows/stock.rs:93` | 0.00 / 0.00 | Spider `deals_left` drifting across undo, `Session::restore`, and redo | keep | Covers `Session` undo, restore, and redo on Spider `deals_left` (not tested in `games/spider/tests/stock.rs`). |
| `freecell_has_no_stock_status_in_a_session` | `crates/core/tests/flows/stock.rs:110` | 0.00 / 0.00 | FreeCell returning `Some(...)` from `stock_status()` | remove | `crates/core/src/games/freecell/tests/stock.rs:4` (`freecell_has_no_stock_status`, lines 6 and 12) and `crates/core/src/game.rs:338` (line 341) assert `stock_status() == None` on seed 42 and all stockless variants. |
| `legal_plays_uncover_upper_cards_and_undo_re_covers_them` | `crates/core/tests/flows/tripeaks.rs:22` | 0.00 / 0.00 | TriPeaks play, undo, and redo through `Session` (intended: parent uncovering and re-covering) | improve | Currently checks `is_covered(peak(2, 0))` only before any move, plays one card, and never asserts uncovering or re-covering; script a two-child removal on a fixed seed and assert `is_covered` flips false then true on undo. |
| `the_stock_is_one_pass_and_survives_undo_and_restore` | `crates/core/tests/flows/tripeaks.rs:52` | 0.00 / 0.00 | TriPeaks 23-card stock drain, covered-card `Blocked` rejection, undo, and restore | keep | Covers full TriPeaks stock drain, covered-card rejection, and `Session::restore`. |
| `the_variant_is_saved_by_name` | `crates/core/tests/flows/tripeaks.rs:63` | 0.00 / 0.00 | `Variant::TriPeaks` serializing under a name other than `"tri_peaks"` in `SessionRecord` | remove | `crates/core/src/game.rs:279` (`variant_json_is_stable`, lines 316 and 320) pins `Variant::TriPeaks` to `"tri_peaks"`, and `crates/core/tests/flows/record.rs:31` (line 33) pins `SessionRecord`'s `"variant"` key. |

## Ignored and Slow Targets Across Workflows

Inspection of `.github/workflows/{pr,main,release,site}.yml` and `xtask/src/check.rs` shows that no automated workflow or `xtask` gate passes `--ignored` or `--release` to `cargo test`:

- `cargo xtask check --quick` (`xtask/src/check.rs:95-99`) runs `cargo test --workspace --features xtask/art --tests` plus `dev-bridge` tests.
- `cargo xtask check --pr <base>` (`pr.yml:45,76`, `xtask/src/check.rs:176-197`) runs `architecture` and `e2e`, plus per-affected-package tests (for `oxysol-core`: `cargo test -p oxysol-core --tests`).
- `cargo xtask check` (`main.yml:27,42`, `release.yml:51`) runs `cargo test --workspace --features xtask/art` plus `dev-bridge` tests and `sync-metadata --check`.

| Target | Who runs it and when | What is lost when nobody runs it |
|---|---|---|
| `crates/core/tests/curated_seeds.rs` (`#[ignore]`) | Manual only (`cargo test -p oxysol-core --release --test curated_seeds -- --ignored`). | A rule, deal, or solver change that makes one of the 225 curated deals unsolvable or breaks replay goes undetected in CI; `PROOF_BUDGET_FACTOR = 40` already hides that Klondike draw 3 seed 22 needs 33x the default budget (`curated_seeds.rs:9-11`), and the comment still says 210 deals instead of 225. |
| `crates/core/tests/solver_perf.rs` (`#[ignore]`) | Manual only during solver cards (T-29, T-41, T-45, T-52, T-60). | Regressions in Unknown share, node counts, or release-mode speed across seeds 0-49 of all 15 variants, plus replay checks on seeds outside unit tests; the target prints a table and has no automated threshold assertion. |
| `crates/core/tests/hint_perf.rs` (`#[ignore]`) | Manual only during hint cards (T-48, P6-11). | Drops in hint win rate, a hint whose result repeats a position of the same deal (the test keeps its own `seen` set, independent of the session's keys), or an illegal or refused hint across seeds 0-199 of all 21 variants; prints a table with no automated quality threshold beyond move legality. |
| `crates/core/tests/playout.rs` (not ignored) | Runs automatically in `check --quick`, `main.yml`, `release.yml`, and any PR touching `oxysol-core` or `All`. | Nothing is skipped today, though it plays 15 variants x 50 seeds x up to 200 steps in dev profile (`oxysol-core` lib is `opt-level = 2` via `Cargo.toml:89-90`, while the test crate itself is unoptimized). Its actual runtime is unmeasured and goes to P7-54. |
| `tests/integration/audio.rs:292` (`#[ignore]`) | Manual only on a machine with a sound output device. | Real `cpal` hardware playback stays verified only by hand (U-03) because headless CI runners lack an audio device. |

## Chance Failures and Runtime Risks

Code-level risks that can fail or hide failures by chance:

1. Real-time thread waits in `tests/integration/audio.rs:247-254` (`tick_until`, 2-second wall-clock deadline against a background worker thread reloading embedded assets) used by lines 304, 341, and 432. Heavy CPU or disk load on CI runners can trigger spurious timeouts.
2. Wall-clock ordering in `tests/integration/sqlite_storage.rs:170-175` (`finished_at_ms >= started_at_ms` backed by `SystemTime::now()` in `src/storage/convert.rs:37-43`). A backward NTP clock adjustment between `start_game` and `finish_game` fails the assertion.
3. Host locale inheritance in `tests/e2e/main.rs:11-22`: `run_oxysol` strips `OXYSOL_TEST_PANIC` and `OXYSOL_LOG` but leaves `LC_ALL`, `LC_MESSAGES`, and `LANG` intact on 5 of 6 tests (only line 52 sets `LC_ALL=en_US.UTF-8`). Today the asserted flag and filename tokens appear in English and Polish alike, but any future localized check would depend on the host environment.
4. Silent early returns masking failures: all 6 tests in `tests/e2e/main.rs` (lines 26, 48, 80, 105, 121, 141) return silently if `tempfile::tempdir()` fails, and 2 tests in `tests/integration/sqlite_storage.rs` (lines 327, 338, 364, 374, 382, 397, 401, 414) return silently if `start_game`, `history`, or `Connection::open` returns `Err`.
5. Positional menu coupling: `tests/integration/audio.rs:436-443` (3x Down, 3x Tab) and `tests/integration/dev_bridge.rs:72-80` (3x Down, 3x Up) depend on fixed menu item counts and will break if a main-menu entry such as Achievements (O-121) is inserted.

What only a run can decide (left to P7-54, no times invented here):

- Measured compile, link, and execution times per package, per test binary (`architecture`, `e2e`, `integration`, `flows`, `playout`), and per test row to populate the P7-53 tables.
- Whether `crates/core/tests/playout.rs:141` is fast enough for `check --quick` or dominates `oxysol-core` test time.
- Whether `tick_until` in `tests/integration/audio.rs` shows real timeout variance across repeated runs, and whether child-process spawns in `tests/e2e` and `tests/integration/dev_bridge.rs` dominate integration time on Windows.

## Coverage Gaps Ordered by Harm

| Rank | Gap and harm | Smallest closing test | Level | Waits for P7-01 |
|---|---|---|---|---|
| 1 | Corrupt `settings` or `games` rows and failed-migration rollback in SQLite are untested (`src/storage/{convert,history,schema}.rs`); a bad column or half-applied migration could crash startup or corrupt a player's database. | Two tests in `tests/integration/sqlite_storage.rs` (corrupt `settings.json` returns `Corrupt`; bad `outcome`, `proof`, negative `elapsed_ms`, and bad `options` JSON in `games` return `Corrupt`) and one test in `tests/integration/migration.rs` (a migration that fails after one of its statements succeeded leaves both the tables and `user_version` as they were at v3). | integration | No (P8-22) |
| 2 | `crates/core/tests/flows/golden.rs` pins only 11 of 15 variants, omitting Russian, Alaska, Moosehide, and Australian Patience (distinct 28-tableau, 24-stock deal); a deal change silently breaks saved games and shared seeds (T-03, R-18). | Add the 4 missing Yukon variants to `crates/core/tests/flows/golden.rs` and assert the golden list matches `Variant::ALL`. | core integration (`flows`) | No (P8-22) |
| 3 | No schema migration test in `tests/integration/migration.rs` seeds `saved_game` or `settings` before upgrading v1-to-v7; a migration breaking resume or `LEFT JOIN games` on old saves would pass CI. | Seed a valid `settings` row and an active `saved_game` row in `version_one_database()` (or a dedicated test) and assert `load_settings()`, `load_game()`, and `Session::restore` succeed after v1-to-v7 migration. | integration | No (P8-22) |
| 4 | No test drives the full player journey from startup through interactive rendering, winning a deal (`finish_game(Won)` plus `clear_game()` in SQLite), pause clock freeze, and Statistics reading real SQLite rows. | Implement scenarios 1-6 on `App` + `TestBackend` + `SqliteStorage` + recording `Audio` in `tests/e2e` (P7-01); before P7-01, add one integration test in `tests/integration/autosave.rs` covering `start_seed: Some(SEED)` deal-save-resume and Settings `ClearHistory` keeping an active SQLite save. | e2e (P7-01) / integration (P8-22) | Full journeys: Yes (P7-01). Storage-wired seed and clear-history check: No (P8-22). |
| 5 | Architecture boundaries left unenforced in `tests/architecture/main.rs`: `crates/tui/Cargo.toml` uses a blocklist, `xtask/Cargo.toml` is not checked for `oxysol-audio` without `device` or `art`-gated deps, `crates/tui/src` non-test code has no check against `std::fs`/`std::net`/`std::process`/stdout printing, raw `Color::*` outside `theme/` and `widgets/language_picker/draw.rs` (T-34), or direct `deal`/`deal_with`, and root `Cargo.toml` is not checked to keep `dev-bridge` off default features. | Convert `tui_dependencies_contain_no_disallowed_crates` to an allowlist, add three tests in `tests/architecture/main.rs` (`xtask` manifest, `crates/tui/src` non-test purity/color/session rules, root default features), and harden `assert_no_forbidden_patterns_from` against `print`/`eprint` and `std::{...}`. | architecture | No (P8-22) |
| 6 | Built-binary error paths for unwritable `OXYSOL_HOME` (`src/main.rs:134-137`, exit 1) and invalid flag values (`--seed abc`, exit 2) are untested at the executable boundary, and portable mode (`oxysol.portable`, R-21) is only unit-tested in `src/paths.rs:133`. | Add three binary tests in `tests/e2e/main.rs`: `OXYSOL_HOME` pointing at a regular file exits 1 with storage error on stderr, `--seed abc` exits 2, and a copy of the binary beside an `oxysol.portable` file keeps its data in that folder. | e2e | No (P8-22) |
| 7 | `App` + `ThreadSolver` + `SqliteStorage` integration is untested: `src/solver.rs` tests `ThreadSolver` alone and `crates/tui/src/app/deals_tests.rs` uses a fake solver. | One test in `tests/integration/autosave.rs` (or `solver.rs`) launching `App` with `start_seed: Some(0)` (FreeCell), `ThreadSolver::spawn()`, and `SqliteStorage`, ticking until `history()[0].proof == Some(Proof::Winnable)`. | integration | No (P8-22) |
| 8 | Non-default `GameOptions` and `forced_finish()` are never exercised by `crates/core/tests/playout.rs`, and `crates/core/tests/flows/record.rs` never pins `Move::Remove` or `PileRef::{Cell, Waste, Pyramid}`. | Add a non-default-options pass and `forced_finish()` replay check to `playout.rs`, and pin a Pyramid/FreeCell `SessionRecord` JSON covering `Move::Remove` and remaining `PileRef` variants in `flows/record.rs`. | core integration | No (P8-22) |
| 9 | Quarantine when `oxysol.db.corrupt` already exists (`src/storage/open.rs:23`, OS-sensitive rename) and an orphaned `saved_game` row (`game_id` absent from `games`, `src/storage/sqlite.rs:48`) are untested. | Add two tests in `tests/integration/sqlite_storage.rs`: corrupt DB with a pre-existing `.corrupt` file, and `saved_game` referencing a missing `game_id` loading with `undo_allowed == true`. | integration | No (P8-22) |
| 10 | Because `curated_seeds.rs` is ignored in every workflow, none of the 225 curated seeds is verified in CI. | After T-60 regenerates the curated table at default budget, add one fast non-ignored smoke test in `crates/core/tests/curated_seeds.rs` checking 1 `VeryEasy` seed per variant (15 deals) while keeping the full 225-deal run ignored or release-only. | core integration | No (after T-60) |

## Rules for Reviewing Unit Tests

Apply these rules from a test's text without guessing intent:

1. Keep if the test asserts a distinct player-visible rule, invariant, error variant, boundary value, or regression that no other test asserts.
2. Remove only when another named test that runs in `cargo xtask check --quick` makes the same or stricter assertion on the same code path; record both test names and line numbers, and verify by breaking the code once in the cleanup PR.
3. Merge when two or more tests in the same module share identical setup and test adjacent inputs of one pure function or one widget state; combine into one table-driven loop with the case name in the assertion message.
4. Shrink a combinatorial test when it multiplies orthogonal axes (such as `ThemeId::ALL` x `ColorVision::ALL` x `Locale::offered()` x sizes) where the production code does not branch on the pair; test each axis independently unless the code inspects both together.
5. Fix or remove any test that has a silent early return (`else { return; }` without a prior assertion), makes zero assertions and does not say in its name that it only guards against a panic (such as `println` dump helpers like `test_print_logos_for_reviewer` in `crates/tui/src/widgets/logo.rs:61`), or never asserts the condition named in its function title.
6. Move a test when an integration test only exercises one crate's pure logic with no cross-crate seam, or when a unit test duplicates a full cross-crate integration scenario.
7. Never remove or narrow a test for speed alone before P7-54 measures its runtime and confirms another test catches the same fault.

## Approved Scope for Phase 8 Cleanup (P8-22, P8-26 to P8-28)

1. PR 1 (`tests/integration`): fix silent early returns in `sqlite_storage.rs:324,394`, add corrupt-row (`settings` and `games`), failed-migration rollback, saved-game/settings migration survival, orphan `saved_game`, and `.corrupt`-exists tests, fix `autosave.rs:366` to test invalid/low-contrast `theme.toml` alerts, add `App` + `ThreadSolver` + `SqliteStorage` proof-recording test, move `audio.rs:26` into `sqlite_storage.rs`, merge `audio.rs:84`, `audio.rs:280`, and `guide_setting.rs:41`, remove `guide_setting.rs:23`, and delete `guide_setting.rs` (also update stale doc comments in `migration.rs:1` and `autosave.rs`).
2. PR 2 (`crates/core/tests`): pin the 4 missing Yukon golden deals (including Australian Patience) with a `Variant::ALL` check, fix `flows/tripeaks.rs:22` to assert parent uncovering and re-covering, extend `flows/record.rs` to pin `Move::Remove` and `PileRef::{Cell, Waste, Pyramid}`, extend `playout.rs:141` for non-default `GameOptions` and `forced_finish()`, fix the stale "210 deals" count in `curated_seeds.rs`, and remove the 5 proven duplicates (`playout.rs:150`, `flows/golf.rs:48`, `flows/stock.rs:85`, `flows/stock.rs:110`, `flows/tripeaks.rs:63`).
3. PR 3 (`tests/architecture`): switch `tui_dependencies_contain_no_disallowed_crates` to an allowlist, check `core` dev/build deps, add `xtask` (`oxysol-audio` without `device`), `crates/tui/src` non-test purity/color/session, and root default-feature checks, and harden pattern checks against `print`/`eprint`, grouped `std::{...}` imports, and `pub use games`.
4. PR 4 (`tests/e2e`): remove the 6 silent `tempdir()` early returns, clear host locale env vars in `run_oxysol`, expand `--help` and invalid-value checks, and add the binary tests for an unwritable `OXYSOL_HOME` (exit 1) and for portable mode (leaving the interactive `TestBackend` harness to P7-01 in phase 9).

## What P8-22 Changed in `tests/integration` (2026-12-10)

The structure landed in #476 (one `support/` harness, the menu steps by name, the schema steps of `migration.rs`, a
database written once and copied). The content landed in `test(integration): the missing storage and app tests
[P8-22]`. Every added test below was run once against deliberately broken production code; the break is named with the
test, and the removed or merged tests name the test that fails instead.

| Test | What it proves | Break that made it fail |
|---|---|---|
| `sqlite_storage::a_damaged_settings_row_is_corrupt_and_leaves_the_game_alone` | Invalid JSON in `settings` is `Corrupt`, and the saved game still loads | `SqliteStorage::read_settings` swallowed a JSON error as `None` |
| `sqlite_storage::a_damaged_history_row_is_corrupt_and_leaves_settings_alone` (6 cases: outcome, proof, elapsed, moves, options, variant) | A damaged `games` row is `Corrupt` and costs no settings | `outcome_from_column` accepted any text as `Abandoned` |
| `sqlite_storage::a_saved_game_without_its_game_row_loads_as_undo_allowed` | The `LEFT JOIN games` fallback keeps a save usable when its row is gone | The `undo_allowed` fallback changed from `is_none_or` to `is_some_and` |
| `sqlite_storage::a_settings_row_from_a_build_before_the_guide_panel_keeps_its_meaning` | A legacy JSON row maps `volume`/`cues`/`music`/`sound_style` and defaults `guide_panel` (absorbs `audio.rs:26` and `guide_setting.rs:41`) | The legacy `volume` was ignored; separately, `guide_panel` defaulted to `false` |
| `sqlite_storage::files::a_corrupt_file_replaces_an_older_quarantined_one` | A corrupt file is quarantined even when `oxysol.db.corrupt` exists, and the next open is empty | `open_database` skipped the rename when the quarantine path existed |
| `migration::a_migration_that_fails_half_way_leaves_the_tables_and_the_version_as_they_were` | A failing migration rolls back its applied statements and keeps `user_version` | `migrate` ran the steps outside its transaction |
| `migration::the_settings_and_the_saved_game_of_a_version_one_file_survive_the_migration` | A v1 file keeps its settings and its replayable saved game | A migration step dropped `saved_game` |
| `migration::every_proof_value_survives_a_reopen` | `Winnable`, `Unwinnable` and `Unknown` all round-trip through `record_proof` | `proof_from_column` read `unknown` as `Winnable` |
| `autosave::a_chosen_deal_is_proved_by_the_solver_thread_and_the_proof_reaches_the_storage` | `App` + `ThreadSolver` + `SqliteStorage`: the worker's answer is recorded as the history row's proof | `oxysol_tui::solver::prove` returned `Unknown` |
| `autosave::a_user_theme_file_loads_or_alerts_its_reason` | A valid, an invalid and a low-contrast `theme.toml` each reach the app: palette loaded, or an alert with its reason and a fallback to `Dark` | Parse errors became `Missing`; separately `validate_contrast` accepted everything |

Removed and merged:

| Gone | Named test that catches the same fault |
|---|---|
| `guide_setting.rs` entirely: `the_guide_setting_survives_a_save_and_a_load` | `sqlite_storage::reopening_keeps_everything` (now saves `guide_panel = false`; fails if the field is not serialized) |
| `guide_setting.rs`: `settings_saved_before_the_guide_existed_load_with_the_panel_on` | `sqlite_storage::a_settings_row_from_a_build_before_the_guide_panel_keeps_its_meaning` (merged) |
| `audio.rs: old_json_settings_keep_the_same_audible_result` | `sqlite_storage::a_settings_row_from_a_build_before_the_guide_panel_keeps_its_meaning` (same assertions through `load_settings`) |
| `audio.rs: a_remote_session_never_reopens_on_tick` | `audio::a_remote_session_runs_without_sound_and_never_reopens_on_tick` (merged) |
| `audio.rs: a_failing_device_accepts_settings_and_cues` | `audio::device_tests::a_failing_device_runs_without_sound_and_accepts_settings_and_cues` (merged; the review's preferred home, `src/audio/tests/status.rs`, is outside the card's files) |

Also in this PR: the two `let Ok(...) else { return; }` tests (`clear_history_soft_deletes_rows_...`,
`a_saved_game_resumed_after_clearing_history_counts_when_finished`) and the other silent returns in the touched files
became assertions, so a storage error fails the test.

Not fixed here: the `reopen timed out` failure comes from `crates/audio/src/player/tests.rs:17`, a two-second
wall-clock deadline in the audio crate's own unit-test helper. `tests/integration` waits end on their condition with a
60-second guard. The audio helper is outside the card's files and needs its own change.

## What P8-28 Changed in `crates/core/tests` (2026-12-12)

Three PRs landed together. The first pinned every variant, move and pile form; the second rebuilt the
playout around the fewest seeds and steps that still reach every kind of move; the third shares the
timing of the two manual benchmarks and adds the fast check of one solved deal per variant, which is
also the first proof of the `forced_finish()` branch. Its Golf options test lives in
`crates/core/src/games/golf/tests`.

| Test | What it proves |
|---|---|
| `golden::every_variant_deal_is_pinned` | One seed-42 text per deal for all 21 entries of `Variant::ALL`, with a face-down card in brackets (`T2: [3H] KC`). `golden()` matches every variant without a `_` arm, so a new variant does not compile without a text, and the test reports every differing variant together. Klondike Draw 1/3, FreeCell Classic/BakersGame, Pyramid Relaxed/Classic, Yukon Classic/Russian/Alaska/Moosehide and Scorpion Classic/Wasp share one text because their deals are identical. |
| `tripeaks::two_legal_plays_uncover_the_parent_and_undo_re_covers_it` | On seed 1, P4.8 then P4.7 leave P3.7 covered after the first card, uncovered after the second, covered again by undo and uncovered by redo (`Game::is_covered`). |
| `record::every_move_form_round_trips_through_its_pinned_json` | The exact JSON of `Move::Stock`, `Transfer`, `Remove` with one card and `Remove` with a pair, both serialized and parsed. |
| `record::every_pile_kind_round_trips_through_its_pinned_json` | The exact JSON of `PileRef::Stock`, `Waste`, `Foundation`, `Tableau`, `Cell` and `Pyramid`; `pinned_pile_json` has one arm per kind and no `_`, so a new kind does not compile until it is pinned. |
| `record::a_pyramid_pair_record_restores_the_pair_removal` | A pinned Pyramid Relaxed record (two stock turns, then a `Remove` pair of a peak and the waste) replays and empties the position. |
| `record::a_freecell_cell_record_restores_the_card_in_the_cell` | A pinned FreeCell Classic record with a `Transfer` to `Cell(0)` replays and leaves the card there. |
| `curated_seeds.rs` | The comment and the ignore message no longer claim 210 deals; the table holds 270 curated deals today (18 variants x 5 levels x 3 seeds), and both texts now say "every curated deal" so they cannot go stale again. |
| `playout::klondike_playouts_keep_the_contract` (and the seven sibling tests, one per `GameFamily`) | Every variant is played with the default options and with each single non-default option on the family's seeds. Each game keeps the illegal probes, hint legality, card set, restore (with its options), undo and redo; `forced_finish()` is replayed from a restored record when it is `Some`; the default playouts must play exactly the kinds `pinned_kinds` names. |
| `playout/options::option_sets` | Builds the default set and every single non-default option from a full `GameOptions` destructuring, so a new option breaks the compile until its values are added. |
| `playout/kinds.rs` | `MoveKind` for stock, transfer kind to kind and remove one or two with their kinds; `pinned_kinds` has no `_` arm, so a new variant or nested rule value breaks the compile until its kinds are pinned. |
| `curated_seeds::one_very_easy_deal_per_variant_is_winnable_and_replays` | For every variant where `has_model` is true, taken from `Variant::ALL`, the first `Difficulty::VeryEasy` curated seed is solved at 40 times the default budget, the line replays through a `Session` and wins, and the first `forced_finish()` on the way is played from a session restored from the record at that point: every move legal, the last one a win. A variant with a solver and no curated seed fails with its name; no variant is skipped, Golf included. |
| `curated_seeds::every_curated_seed_is_winnable_and_replays` | The same solve-and-replay for all 270 curated deals, forced finish included, and the assertion that the variants that never present a finish are exactly `NO_FORCED_FINISH`, empty today; it prints how many deals of each variant reach one. |
| `perf_support` (shared by `solver_perf` and `hint_perf`) | One `Timing` (total and slowest), one `percent` and one `Only` filter for the `*_ONLY` variables serve both benchmarks; what each measures, prints and names stays as it was. The family table stays only in `solver_perf`, its only user; `solver_memory` and `solver_stop` keep their own per-variant data because neither is a copy of it. |
| `games::golf::tests::rules::each_option_alone_decides_its_move_differently_from_the_default` | The game is built by `Golf::deal_with` from `GameOptions`, so the test proves `golf_wrap` and `golf_king_stops` reach the private fields and are not swapped: wrap alone accepts a king on an ace and an ace on a king that the default refuses; king stops alone refuses a queen on a king that the default accepts; with both, king stops refuses the wrapped ace on a king while a king still goes onto an ace. It replaces the two tests that set the fields directly. |

The seed and step cost, measured on this machine:

| | Games | Steps | Time |
|---|---|---|---|
| before | 1050 (21 variants x 50 seeds) | up to 200 each | 10.34-14.34 s (three runs) |
| after | 54 | 4,535 in total, at most 200 each | 0.33 s |

The 500-seed measurement with the same probe sequence found that every kind appears on seed 0 except
FreeCell Classic/BakersGame `Tableau-Tableau` (first seed 1, in 481/397 of 500 games), FreeCell
EightOff `Tableau-Foundation` (seed 2, 371/500) and `Cell-Foundation` (seed 1, 297/500), FreeCell
Seahaven `Cell-Foundation` (seed 5, 190/500), Pyramid Relaxed/Classic `Remove{Waste,None}` (seed 2,
272/222), Yukon Russian `Foundation-Tableau` (seed 2, 154/500), and Yukon Australian
`Foundation-Tableau` (seed 3, 336/500). Those are the extra seed lists; Klondike Draw 3 needs 36
steps because `Foundation-Tableau` first appears at step 35. The limit is 200 steps all the same: at 36
the Klondike games with three passes or any card on an empty column were the default game again, move
for move, because the stock had not been turned over yet. At 200 the pass limits change the game and
Spider One Suit completes runs. Two options still never change a random game here: `spider_deal_empty`
(no column is empty while the stock has cards) and `klondike_any_empty` in Draw 3. `forced_finish()` returned `None` at every
probe and last position of the 54 games, so each variant reports 0 finishes; the solved deals below
are where that branch first answers.

### The Fast Solved-Deal Check and the Forced Finish (2026-12-12)

`curated_seeds::one_very_easy_deal_per_variant_is_winnable_and_replays` solves the first very easy
curated deal of every variant in debug. Times are from one run with `--nocapture --test-threads=1`;
the whole test took 0.10-0.28 s in five runs (the slowest while another agent was building), and the
last column says how many moves of the winning line were still to play when `forced_finish()` first
answered.

| Variant | Seed | Moves | Time | First forced finish |
|---|---:|---:|---:|---:|
| Klondike Draw 1 | 11 | 128 | 0 ms | 3 moves before the end |
| Klondike Draw 3 | 62 | 144 | 0 ms | 14 moves before the end |
| Spider One Suit | 14 | 340 | 2 ms | 2 moves before the end |
| Spider Two Suits | 6 | 130 | 7 ms | 6 moves before the end |
| Spider Four Suits | 25 | 156 | 60 ms | 6 moves before the end |
| FreeCell Classic | 1 | 90 | 4 ms | 14 moves before the end |
| FreeCell BakersGame | 11 | 80 | 2 ms | 14 moves before the end |
| FreeCell EightOff | 13 | 82 | 3 ms | 10 moves before the end |
| FreeCell Seahaven | 48 | 79 | 2 ms | 16 moves before the end |
| Pyramid Relaxed | 18 | 47 | 1 ms | 1 move before the end |
| Pyramid Classic | 79 | 36 | 17 ms | 10 moves before the end |
| Yukon Classic | 0 | 91 | 1 ms | 23 moves before the end |
| Yukon Russian | 762 | 78 | 0 ms | 9 moves before the end |
| Yukon Alaska | 33 | 92 | 1 ms | 11 moves before the end |
| Yukon Moosehide | 0 | 89 | 1 ms | 17 moves before the end |
| Yukon Australian | 22 | 103 | 0 ms | 8 moves before the end |
| Golf | 96 | 49 | 2 ms | 2 moves before the end |
| TriPeaks | 0 | 45 | 1 ms | 2 moves before the end |

All three very easy seeds were measured before that choice: the first seed alone takes 0-59 ms for
every variant, and Golf's second and third seeds take 208 ms and 1 ms, so the first one keeps the whole
test well inside the 3 s goal and no variant had to leave for the ignored test. The slowest variant of
the whole test was Spider Four Suits at 60-84 ms across the runs.

The ignored `every_curated_seed_is_winnable_and_replays` ran in release in 12.1-16.4 s (two runs, the
second while another agent was building). Klondike Draw 1
reaches a forced finish on 14 of its 15 deals and Draw 3 on 13; the other 16 variants on all 15. The
three deals that miss it end with a waste card to a foundation as the last move (Draw 1 very easy seed
67, Draw 3 easy seeds 2 and 22), and Klondike's `finishing_moves` needs an empty stock and waste, so no
position before that move qualifies: the documented bound, and a deal, not a variant. No variant is
ever without a finish, so `NO_FORCED_FINISH` stays empty and both tests assert it.

The golden and TriPeaks tests were broken once: one card of a golden text failed with the variant and
both texts, and one move in place of the TriPeaks pair failed at the second `apply`. The playout was
broken twice too: removing `Stock` from the Klondike pinned set failed with
`Klondike(One): the default playouts no longer play exactly the pinned kinds` and the two sets, and
dropping FreeCell Seahaven's extra seed 5 failed with
`FreeCell(SeahavenTowers): the default playouts no longer play exactly the pinned kinds`, with
`Cell-Foundation` only in the expected set. The new checks were broken six times: the two option lines
of `Golf::deal_with` swapped failed
`each_option_alone_decides_its_move_differently_from_the_default` with
`Transfer { from: Tableau(0), to: Waste, count: 1 } not listed as legal`; `NO_FORCED_FINISH` set to
`&[Variant::Golf]` failed with `left: [] right: [Golf]`; cutting two moves off the winning line failed
with `Klondike(One) VeryEasy seed 11 does not win`; cutting the last forced move failed with
`Klondike(One) seed 11: the forced finish does not win`; appending `Move::Stock` to it failed with
`Klondike(One) seed 11: forced move 3 Stock was rejected` and `left: Err(Unsupported)`; the curated
seed replaced by an empty list failed with `Klondike(One) has a solver but no very easy curated seed`.
The duplicates below were removed only after the surviving test was opened and confirmed to assert the
same fault.

| Gone | Named test that catches the same fault |
|---|---|
| `playout::deals_are_reproducible_and_seed_dependent` | `crates/core/src/game.rs` `deal_is_deterministic_and_depends_on_the_seed` (seeds 42 and 43 over `Variant::ALL`, plus `deal_with`) |
| `golf::the_variant_is_saved_by_name` | `crates/core/src/game.rs` `variant_json_is_stable` (pins `"golf"`) and `record::a_small_record_serializes_to_the_pinned_json` (pins the `"variant"` key) |
| `tripeaks::the_variant_is_saved_by_name` | `crates/core/src/game.rs` `variant_json_is_stable` (pins `"tri_peaks"`) and `record::a_small_record_serializes_to_the_pinned_json` |
| `stock::pyramid_classic_refuses_the_first_recycle` | `crates/core/src/games/pyramid/tests/stock.rs` `classic_has_no_recycle_and_refuses_it_at_once` |
| `stock::freecell_has_no_stock_status_in_a_session` | `crates/core/src/games/freecell/tests/stock.rs` `freecell_has_no_stock_status` |

## What P8-26 Changed in `tests/e2e` (2026-12-10)

The structure landed in `test(e2e): one helper for the binary tests [P8-26]`. `tests/e2e/support/program.rs` makes the
temporary home, starts the built program with `OXYSOL_HOME` there, removes the variables of the host the game reads
(`LC_ALL`, `LC_MESSAGES`, `LANG`, `TERMINAL`, `COLORTERM`, `TERM`, `SSH_CONNECTION`, `SSH_TTY`, `WT_SESSION`,
`OXYSOL_LOG`, `OXYSOL_TEST_PANIC`), sets `LC_ALL` to `en_US.UTF-8`, and returns the exit code with both outputs as text.
The six tests keep their names and assertions; a home or a program that cannot be started fails the calling test instead
of passing silently. The two `--version` tests read one process run and the two `--help` checks share one, so a run
starts 7 child processes instead of 9.

Measured on this machine, one command at a time, 3 runs each: 6 tests, 0.09–0.12 s before, 0.07–0.08 s after
(`cargo test --test e2e`, warm build). The first run after a build is slower in both cases (0.24–1.22 s).

The content landed in `test(e2e): the missing error paths and the options [P8-26]`. Every added or stricter test was run
once against deliberately broken production code; the break is named with the test.

| Test | What it proves | Break that made it fail |
|---|---|---|
| `version_prints_the_version_the_copyright_and_the_licence` (the two `--version` tests merged) | One run: the version, the major.minor of `metadata.toml`, and a second line with the authors and the licence | `version_legal` in `locales/en-US/cli.toml` lost `{license}` |
| `help_prints_the_options_and_exits_zero` (now every option) | The help text names every option of the parser and the three files variables | The `--priority` line was removed from the help text |
| `a_wrong_value_exits_with_two` | `--seed abc` and `--colors 8` end with code 2 and name `--help` on stderr | `AppError::exit_code` gave a usage error `ExitCode::FAILURE` |
| `an_unwritable_home_exits_with_one_and_names_the_database` | A home that is a regular file ends with code 1, and stderr names the database and the log path that could not be written | `AppError::exit_code` gave a storage error 2 |
| `a_portable_copy_keeps_its_data_beside_the_marker` | A copy beside `oxysol.portable` resolves its data folder to `data` there and writes its log there | `AppPaths::resolve` put the portable data folder in `elsewhere` |
| `the_child_gets_a_fixed_language_and_no_variable_of_the_host` | The command hands the child `LC_ALL=en_US.UTF-8`, its `OXYSOL_HOME`, and removes the host's language, terminal and application variables | The `env_remove` loop was removed from the helper |

Merged runs: the second `--version` test went into the first, and the `-h` run went out of the help test. The same
`show_help` branch of `src/cli.rs:122` serves both flags, and `cli::tests::test_help_flag` catches a help flag the
parser stops accepting: with `-h` taken out of the match, that test and `test_combined_short_and_long_flags_in_any_order`
fail. The portable copy runs with the deliberate panic (`OXYSOL_TEST_PANIC=1`) because the terminal interface cannot
start in a test; the start happens after the paths are resolved and the log is opened, and the log records the resolved
data folder.

After the content, the suite is 9 tests and 0.89–1.15 s warm (1.5–1.9 s on a cold file cache), mostly the copy of the
10 MB program that the portable test runs; the other eight tests stay near 0.07 s.

---

## P7-54 Measurement Conditions and Commands

- **Hardware and OS:** 4-core / 4-thread x86-64 desktop CPU (3.50 GHz), 16 GB RAM, NVMe SSD, Windows 10 64-bit.
- **Toolchain and profiles:** `rustc 1.99.1`, `cargo 1.99.1`, default MSVC `link.exe`; `dev`/`test` profile with `[profile.dev.package.oxysol-core] opt-level = 2` and `[profile.dev.package.oxysol-music] opt-level = 2` (`Cargo.toml:89-93`); default test harness threads = 4.
- **Isolation:** dedicated `CARGO_TARGET_DIR` inside the worktree; one command run at a time, nothing beside it; `RUSTC_BOOTSTRAP=1` set only when invoking already-built test binaries with `-Z unstable-options --report-time` (never when invoking `cargo`). `check --quick` recorded `-dirty` solely because the untracked target directory sat in the worktree (no tracked file was changed).
- **Commands:** cold/incremental builds via `cargo test --workspace --features xtask/art --tests --no-run --timings` and `cargo test -p oxysol -p oxysol-tui --features oxysol/dev-bridge --tests --no-run --timings`; link times via `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` wrapping `link.exe` during a full `--tests --no-run` build; gate times via `cargo xtask check --quick`; per-test times via 3 default-thread runs and 1 `--test-threads=1` run of each built binary; CI times from the last 10 successful runs via `gh run view --json jobs`.

## Build, Link, and `check --quick` Timings

| Build | Wall s | Units | Frontend s | Codegen s | Notes |
|---|---:|---:|---:|---:|---|
| Cold workspace (`--workspace --features xtask/art --tests --no-run`) | 192.11 | 246 | 211.29 | 222.93 | Full first build (all crates) |
| Cold dev-bridge (`-p oxysol -p oxysol-tui --features oxysol/dev-bridge`) | 86.22 | 63 | 65.60 | 101.22 | On top of built workspace |
| No-op repeat (workspace / dev-bridge) | 0.45 / 0.38 | 0 / 0 | — | — | Same command twice in a row |
| No-op alternating (workspace after dev-bridge / dev-bridge after workspace) | 3.16 / 2.49 | 1 / 1 | — | — | Both overwrite `oxysol.exe` |
| Incremental `crates/core` (workspace + dev-bridge) | 24.29 + 17.05 | 17 + 10 | 4.78 + 4.44 | 10.79 + 5.21 | Single function-body edit |
| Incremental `crates/tui` (workspace + dev-bridge) | 15.21 + 14.19 | 10 + 9 | 2.86 + 2.65 | 1.99 + 1.98 | Single function-body edit |
| Incremental `crates/audio` (workspace + dev-bridge) | 12.18 + 7.76 | 11 + 8 | 1.67 + 1.19 | 2.19 + 0.80 | Single function-body edit |

Link calls measured by the linker-wrapped full `--tests --no-run` build (111.22 s wall, 246 units): 54 MSVC `link.exe` calls totaling 32.36 s CPU — 24 build scripts (5.65 s, largest 0.69 s), 12 proc-macro DLLs (3.77 s, largest 0.57 s), and 18 test/bin executables (22.94 s, largest `xtask` at 2.88 s; `oxysol.exe` at 2.38 s).

| `cargo xtask check --quick` step | No-op run s | Warm-up run s | Share of no-op |
|---|---:|---:|---:|
| `fmt` | 2.19 | 2.37 | 0.8 % |
| `clippy` | 0.67 | 67.38 | 0.2 % |
| `lint` | 17.12 | 23.81 | 6.3 % |
| `mst` | 0.15 | 0.15 | 0.1 % |
| `test` (`--workspace --features xtask/art --tests`) | 126.81 | 151.38 | 46.8 % |
| `dev-bridge` (`-p oxysol -p oxysol-tui --features oxysol/dev-bridge --tests`) | 124.16 | 107.94 | 45.8 % |
| **Sum** | **271.09** | **353.03** | **100.0 %** |

## Per-Binary Compile, Link, and Run Timings

| Binary | Tests (ign) | Cold build s | Link s | Run 4t med (min–max) s | Run 1t s |
|---|---:|---:|---:|---:|---:|
| `oxysol-tui` lib | 1804 (0) | 57.91 | 2.30 | 72.20 (65.13–79.54) | 217.01 |
| `xtask` bin | 209 (3) | 15.96 | 2.88 | 26.00 (24.85–26.52) | 46.92 |
| `oxysol` lib | 134 (0) | 9.64 | 2.74 | 16.01 (15.90–17.02) | 18.45 |
| `oxysol-core` lib | 528 (1) | 44.42 | 0.74 | 9.00 (8.20–9.92) | 22.50 |
| `oxysol-core` `playout` | 2 (0) | 3.13 | 0.48 | 7.73 (7.20–7.81) | 6.84 |
| `oxysol` `integration` | 44 (1) | 8.02 | 2.26 | 1.80 (1.76–2.93) | 3.13 |
| `oxysol` `integration` (`dev_bridge` filter) | 4 (0) | — | — | 1.30 (1.24–2.46) | 1.32 |
| `oxysol-mst` lib | 37 (0) | 7.24 | 0.68 | 0.59 (0.58–0.82) | 0.88 |
| `oxysol-audio` lib | 78 (0) | 9.90 | 1.45 | 0.43 (0.31–1.03) | 1.14 |
| `oxysol-music` lib | 44 (0) | 12.47 | 0.55 | 0.13 (0.13–0.29) | 0.24 |
| `oxysol` `e2e` | 6 (0) | 1.96 | 1.99 | 0.11 (0.10–0.93) | 0.23 |
| `oxysol` bin | 3 (0) | 2.99 | 1.45 | 0.09 (0.09–0.74) | 0.09 |
| `oxysol` lib (`dev_bridge` filter) | 7 (0) | — | — | 0.09 (0.08–1.95) | 0.11 |
| `oxysol-audio` `realtime` | 2 (0) | 3.07 | 1.11 | 0.05 (0.05–0.48) | 0.06 |
| `oxysol` `architecture` | 16 (0) | 2.01 | 0.36 | 0.04 (0.04–0.33) | 0.09 |
| `oxysol-core` `flows` | 27 (0) | 8.39 | 0.45 | 0.02 (0.02–0.29) | 0.03 |
| `oxysol-core` `hint_perf` / `solver_perf` / `curated_seeds` | 3 (3) | 2.21 / 1.28 / 0.75 | 0.39 / 0.43 / 0.30 | 0.01 each (0.01–0.24) | 0.02 each |

## CI Timings Across the Last Ten Successful Runs

| Workflow | Job | Job s med (min–max) | Steps > 5 s: median (min–max), runs |
|---|---|---:|---|
| `main.yml` | `check (ubuntu-latest)` | 315.0 (266–400) | `Full check` 257.0 (202–332), `Test without audio` 27.5 (23–33), `rust-cache` 13.5 (12–17), `ALSA` 10.0 (5–25) |
| `main.yml` | `check (windows-latest)` | 415.5 (303–523) | `Full check` 361.5 (267–455), `rust-cache` 27.5 (25–50), `checkout` 7.0 (5–16) |
| `main.yml` | `check-macos` | 347.0 (170–419) | `Full check` 320.5 (151–385), `rust-cache` 18.0 (10–24) |
| `pr.yml` | `check` (ubuntu, 9 code + 1 docs) | 358.5 (32–423) | `Check PR` 284.0 (0–339), `Test without audio` 30.0 (20–37, n=9), `Detect docs-only` 24.0 (18–25), `rust-cache` 6.0 (5–18, n=9) |
| `pr.yml` | `check-windows` (9 code + 1 docs) | 492.5 (51–625) | `Check PR` 435.0 (1–564), `Detect docs-only` 38.0 (30–44), `checkout` 7.0 (5–12), `rust-cache` 6.0 (4–7, n=9) |

## Slowest 50 Tests Across the Workspace

2,940 passing tests sum to 316.84 s (1t CPU). The top 10 take 122.24 s (38.6 %); the top 50 take 224.14 s (70.7 %).

| # | Binary | Test | 4t med (min–max) s | 1t s |
|---:|---|---|---:|---:|
| 1 | `oxysol-tui` lib | `screens::board::tests::yukon_hints::a_blocked_or_face_down_card_offers_neither_pick_up_nor_quick_move_in_every_yukon_variant` | 40.52 (35.38–42.71) | 31.10 |
| 2 | `xtask` bin | `mst::tests::pieces::every_music_and_win_piece_meets_balance_limits_in_every_style` | 24.86 (24.47–25.76) | 20.87 |
| 3 | `oxysol` lib | `audio::tests::pinned::kits::both_shipped_styles_render_the_unchanged_path_only` | 15.72 (15.64–15.77) | 15.38 |
| 4 | `oxysol-tui` lib | `accessibility_tests::board::every_pile_of_every_variant_is_reached_with_the_arrow_keys` | 14.04 (13.01–17.05) | 11.86 |
| 5 | `oxysol-tui` lib | `screens::board::tests::face_down::arrows_never_focus_a_face_down_card_in_any_position` | 12.64 (11.86–16.66) | 10.08 |
| 6 | `oxysol-tui` lib | `screens::board::tests::now_row::the_now_row_holds_no_footer_text_while_carrying_with_a_refusal` | 9.16 (7.87–9.37) | 7.06 |
| 7 | `oxysol-tui` lib | `screens::board::tests::now_row::the_source_column_stays_visible_while_carrying_with_a_refusal` | 9.05 (7.86–9.32) | 6.97 |
| 8 | `oxysol-core` `playout` | `random_playouts_keep_the_game_contract` | 7.50 (7.17–7.79) | 6.83 |
| 9 | `oxysol-tui` lib | `layout::scale_tests::all_steps_render_at_100x30_130x40_and_200x60_across_all_locales_without_overflow` | 8.84 (7.65–10.68) | 6.73 |
| 10 | `oxysol-tui` lib | `screens::board::tests::footer::both_footer_rows_keep_their_prefix_beside_each_side_panel_in_every_variant` | 7.03 (5.39–9.50) | 5.36 |
| 11 | `oxysol-tui` lib | `screens::settings::tests::preview::a_narrow_high_window_from_100_by_52_shows_the_preview_on_the_look_tabs_only` | 3.81 (3.64–3.93) | 5.33 |
| 12 | `oxysol-tui` lib | `widgets::overlay::dock::dock_tests::keys_tests::all_locales_render_every_key_and_description_without_clipping_at_docked_sizes` | 6.29 (5.45–6.57) | 4.92 |
| 13 | `xtask` bin | `worktrees::tests::remove_deletes_merged_worktrees_and_prunes_missing_folders` | 6.66 (6.57–6.75) | 4.89 |
| 14 | `oxysol-tui` lib | `screens::settings::tests::sound_options::sound_tab_fits_100_by_30_without_scrolling_in_all_nine_locales_and_sizes` | 8.35 (5.73–9.15) | 4.75 |
| 15 | `oxysol-tui` lib | `screens::board::tests::yukon_hints::a_movable_face_up_card_offers_pick_up_and_quick_move_in_every_yukon_variant` | 5.46 (5.19–6.06) | 4.67 |
| 16 | `oxysol-tui` lib | `screens::settings::tests::tabs::all_nine_locales_fit_at_100_by_30_across_all_five_tabs` | 6.91 (4.99–7.18) | 4.13 |
| 17 | `oxysol-tui` lib | `widgets::overlay::tab_focus_tests::active_tab_and_focused_button_differ_without_color_in_every_theme_vision_and_glyph_mode` | 5.87 (4.09–6.94) | 4.10 |
| 18 | `xtask` bin | `worktrees::tests::merged_worktree_with_changes_is_kept` | 5.58 (5.25–5.64) | 4.04 |
| 19 | `oxysol-tui` lib | `screens::settings::tests::preview::the_preview_stands_beside_the_list_in_a_wide_window_in_every_language` | 3.79 (3.78–4.18) | 3.97 |
| 20 | `oxysol-tui` lib | `screens::settings::tests::scrollbar::scrollbar_leaves_every_row_and_arrow_intact_across_locales_and_sizes` | 3.94 (3.45–4.05) | 3.77 |
| 21 | `oxysol-core` lib | `games::pyramid::tests::legal::legal_moves_agree_with_apply_along_random_games` | 4.46 (4.28–4.62) | 3.70 |
| 22 | `xtask` bin | `worktrees::tests::closed_or_merged_pull_request_marks_a_branch_merged` | 5.44 (5.35–5.50) | 3.54 |
| 23 | `xtask` bin | `worktrees::tests::states_follow_ancestry_deleted_upstream_and_open_branches` | 4.12 (4.07–5.34) | 3.50 |
| 24 | `oxysol-tui` lib | `screens::board::tests::layout::every_size_locale_and_glyph_mode_draws_inside_wgl4_or_ascii` | 4.37 (3.60–4.62) | 3.43 |
| 25 | `oxysol-tui` lib | `screens::game_select::fold_scroll_tests::scrollbar_never_cuts_row_text_in_any_offered_locale` | 3.30 (3.05–3.55) | 3.38 |
| 26 | `oxysol-core` lib | `solver::yukon::exhaustive::the_model_agrees_with_the_naive_search_on_random_small_positions` | 3.81 (3.60–4.55) | 3.33 |
| 27 | `oxysol-tui` lib | `screens::settings::tests::hints::the_focused_aid_row_is_explained_in_every_locale` | 3.17 (3.10–3.31) | 2.88 |
| 28 | `oxysol-tui` lib | `screens::settings::tests::interface::every_row_stays_reachable_at_100_by_30_in_every_offered_language` | 2.63 (2.55–2.89) | 2.65 |
| 29 | `oxysol-tui` lib | `screens::settings::tests::cues::every_row_plays_the_toggle_the_step_or_the_unavailable_cue` | 2.85 (2.78–2.96) | 2.48 |
| 30 | `oxysol-tui` lib | `screens::settings::tests::game_options::every_game_option_row_shows_its_label_and_value_at_100_by_30_in_every_locale` | 2.44 (2.41–2.55) | 2.25 |
| 31 | `oxysol-core` lib | `solver::yukon::exhaustive::the_naive_rules_are_the_engine_rules` | 2.36 (2.26–2.41) | 2.05 |
| 32 | `oxysol-tui` lib | `widgets::card::tests::styles::no_two_cards_render_the_same_in_any_front_mode_and_size` | 2.26 (1.98–2.42) | 1.85 |
| 33 | `oxysol-core` lib | `solver::klondike::exhaustive::the_model_agrees_with_the_naive_search_on_random_small_positions` | 2.14 (2.14–2.24) | 1.83 |
| 34 | `oxysol-tui` lib | `screens::settings::tests::window_size::all_nine_locales_fit_window_size_choices_at_100_by_30` | 2.69 (2.55–2.75) | 1.77 |
| 35 | `oxysol-tui` lib | `screens::settings::tests::preview::every_look_setting_changes_the_preview` | 0.79 (0.76–0.85) | 1.41 |
| 36 | `oxysol-tui` lib | `app::path_tests::every_game_goes_from_the_menu_through_the_settings_to_quit_by_keyboard` | 1.06 (1.05–1.37) | 1.35 |
| 37 | `oxysol-core` lib | `games::yukon::tests::moosehide::following_the_hints_never_repeats_a_position` | 1.73 (1.68–1.77) | 1.35 |
| 38 | `oxysol-tui` lib | `layout::render_tests::every_variant_draws_every_visible_card_label_at_both_sizes` | 1.65 (1.64–1.80) | 1.34 |
| 39 | `oxysol-tui` lib | `screens::settings::tests::dependent_rows_fit::changed_descriptions_and_settings_fit_80x24_and_100x30_in_every_locale` | 1.37 (1.31–1.49) | 1.22 |
| 40 | `oxysol-tui` lib | `widgets::overlay::render_tests::every_help_binding_is_reachable_by_scrolling_the_keys_tab_at_100_by_30_and_130_by_40` | 1.28 (1.23–1.39) | 1.18 |
| 41 | `oxysol-core` lib | `solver::yukon::tests::steps_play_legally_and_reach_the_engine_position` | 1.26 (1.18–1.31) | 1.13 |
| 42 | `oxysol-tui` lib | `widgets::overlay::how_to_play::options_tests::every_option_fits_100_by_30_in_all_offered_locales` | 1.45 (1.21–1.98) | 1.12 |
| 43 | `oxysol` lib | `audio::tests::samples::every_sample_is_heard_in_every_style_with_every_row_off_and_keeps_its_limit` | 1.18 (1.17–1.20) | 1.12 |
| 44 | `oxysol-tui` lib | `widgets::card::tests::styles::a_covered_card_of_the_two_largest_sizes_keeps_its_rank_and_suit_in_the_corner` | 1.53 (1.21–1.53) | 1.12 |
| 45 | `oxysol-tui` lib | `screens::settings::tests::preview::sound_and_gameplay_show_no_pane_and_no_hidden_note_at_every_size` | 0.42 (0.41–0.45) | 1.10 |
| 46 | `oxysol-tui` lib | `screens::settings::tests::every_row_changes_by_keyboard_and_reaches_storage` | 1.19 (1.17–1.20) | 1.07 |
| 47 | `oxysol-tui` lib | `screens::game_select::menu_tests::the_menu_fits_at_100_by_30_in_every_offered_locale` | 1.09 (1.04–1.41) | 1.07 |
| 48 | `oxysol-tui` lib | `accessibility_tests::footer::every_button_of_the_board_does_what_its_key_does` | 1.19 (1.17–1.45) | 1.04 |
| 49 | `oxysol-tui` lib | `screens::settings::tests::clear_history::clear_history_row_and_confirm_modal_fit_100_by_30_in_every_offered_locale` | 1.10 (1.10–1.30) | 1.03 |
| 50 | `oxysol-core` lib | `solver::spider::tests::steps_play_legally_and_reach_the_engine_position` | 1.30 (1.18–1.31) | 1.00 |

## One-Thread Time Sum by Package and Module

By package (2,940 tests, 316.84 s sum): `oxysol-tui` 215.61 s (68.1 %, 1,804), `xtask` 46.85 s (14.8 %, 206), `oxysol-core` 29.18 s (9.2 %, 556), `oxysol` 21.84 s (6.9 %, 202), `oxysol` (`dev-bridge`) 1.37 s (0.4 %, 11), `oxysol-audio` 0.95 s (0.3 %, 80), `oxysol-mst` 0.83 s (0.3 %, 37), `oxysol-music` 0.21 s (0.1 %, 44).

| Package | Top-level module | Tests | Sum 1t s | Share |
|---|---|---:|---:|---:|
| `oxysol-tui` | `screens` (`board` 81.48 s, `settings` 56.23 s, `game_select` 6.41 s, `main_menu` 4.12 s, `stats` 1.57 s) | 849 | 149.81 | 47.3 % |
| `oxysol-tui` | `widgets` | 318 | 28.79 | 9.1 % |
| `xtask` | `mst` | 16 | 21.55 | 6.8 % |
| `oxysol` | `audio` | 36 | 18.74 | 5.9 % |
| `oxysol-tui` | `accessibility_tests` | 38 | 18.40 | 5.8 % |
| `xtask` | `worktrees` | 10 | 17.20 | 5.4 % |
| `oxysol-core` | `solver` | 112 | 14.58 | 4.6 % |
| `oxysol-tui` | `layout` | 63 | 9.33 | 2.9 % |
| `oxysol-core` | `games` | 364 | 7.76 | 2.4 % |
| `oxysol-core` | `playout` (integration target) | 2 | 6.83 | 2.2 % |
| `oxysol-tui` | `app` | 230 | 5.62 | 1.8 % |
| `xtask` | `version_scheme` | 13 | 4.54 | 1.4 % |
| `xtask` | `preflight` | 18 | 3.08 | 1.0 % |
| `oxysol` (`dev-bridge`) | `dev_bridge` | 9 | 1.37 | 0.4 % |
| `oxysol` | `migration` | 11 | 1.33 | 0.4 % |
| `oxysol-tui` | `celebration` | 26 | 1.24 | 0.4 % |
| `oxysol-tui` | `headless` | 13 | 1.17 | 0.4 % |
| `oxysol-tui` | `glyphs` | 17 | 0.84 | 0.3 % |
| `oxysol-mst` | `tests` | 37 | 0.83 | 0.3 % |
| `oxysol-audio` | `engine` | 39 | 0.74 | 0.2 % |
| `oxysol` | `autosave` | 8 | 0.68 | 0.2 % |
| `oxysol` | `sqlite_storage` | 14 | 0.59 | 0.2 % |
| All other modules | Remaining small modules across all packages | 697 | 1.82 | 0.6 % |

## Why the Time Goes Where It Does

### 1. Duplicate Gate Runs and Feature-Unification Rebuilds (Largest Total Cost)

- **`dev-bridge` in `cargo xtask check --quick` and `check` (`xtask/src/check.rs:160-174`):** takes **124.16 s of 271.09 s (45.8 %)** on a local no-op run, **86.22 s** cold build (63 recompiled units), and **+7.76 to +17.05 s** on every incremental build.
  - **What `feature = "dev"` changes in `oxysol-tui`:** strictly additive read-only inspection and dev-only types (`headless/`, `app/snapshot.rs`, `SyncSolver`, `VirtualClock`, `test_doubles`, and `dev_snapshot`/`dev_state` getters on screens/widgets). Zero production behaviour branches on `dev`. Crucially, `xtask/Cargo.toml:12` enables `oxysol-tui/dev` via `xtask/art`, so `cargo test --workspace --features xtask/art` **already builds and runs all 1,804 `oxysol-tui` tests with `dev` enabled**. Re-running `-p oxysol-tui` in `dev-bridge` runs the identical 1,804 tests a second time (~72 s local, ~40 s Ubuntu CI, ~85–100 s Windows CI).
  - **What `feature = "dev-bridge"` changes in `oxysol`:** only `src/dev_bridge/`, two CLI flags and one error variant in `src/cli.rs`, the `--dev-bridge` dispatch in `src/main.rs:35,58`, and `tests/integration/dev_bridge.rs` (plus `#[cfg(not(feature = "dev-bridge"))]` on one test in `tests/e2e/main.rs:118`). Only **12 tests** exercise `dev-bridge` (`dev_bridge::tests::*` = 5, `cli::tests::test_{no_arguments,dev_bridge_*,dev_log_*}` = 3, `tests/integration/dev_bridge.rs` = 4; ~1.39 s total). Re-running the other 127 `oxysol` lib tests (including the 15.72 s `kits.rs` audio render), 43 non-bridge integration tests, 16 architecture tests, and 5 e2e tests checks zero new code paths.
  - **What would be lost if `oxysol-tui` ran once (with `dev`) and `dev-bridge` ran only those 12 `oxysol` tests:** in `check --quick` and `check`, **nothing** in test coverage. The only thing not checked by `--features xtask/art` is that `oxysol-tui` still compiles *without* `dev`, which a single `cargo check -p oxysol-tui --all-targets` (no test execution) verifies in seconds.
  - **Feature-unification rebuild tax:** dropping `--workspace` in `dev-bridge` drops `xtask` from the build graph, flipping `proc-macro2/span-locations` and `syn/full,visit` (`Cargo.toml:76-77`) and forcing Cargo to compile **63 crates a second time** (86.22 s cold; +8 to +17 s per incremental edit). In addition, alternating `test` and `dev-bridge` overwrites `target/debug/oxysol.exe` with different features, causing **3.16 s + 2.49 s = 5.65 s** of relinking even with no source changes.
- **Linux CI `Test without the audio feature` (`.github/workflows/{main,pr}.yml`):** takes **27.5–30.0 s** running `cargo test --no-default-features -p oxysol`. Only **2 tests** in the repository are gated on `#[cfg(not(feature = "audio"))]` (`src/audio/tests.rs:277,291`), yet the command runs all ~130 `oxysol` tests (including `kits.rs` for a **third** time on Linux CI), plus `e2e`, `architecture`, and `integration`.
- **`pr.yml` runs `cargo xtask affected` before `Swatinem/rust-cache`:** compiles `xtask` from scratch with zero cache on every PR, costing **24.0 s** on Ubuntu and **38.0 s** on Windows even on docs-only PRs, solely to run the 4-line path check in `xtask/src/affected.rs:63-68`.
- **`xtask` `lint` step (`17.12 s` no-op local, ~7 s Ubuntu CI):** `xtask/src/lint/{nesting,comments,err_arms,err_types}.rs` each call `syn::parse_str` / `syn::parse_file` independently on every `.rs` file in the repository — **4 sequential full-repo AST parses** at `opt-level = 0`.

### 2. Single-Giant-Test Bottlenecks (Stragglers That Defeat Parallelism)

Because Rust's test harness parallelises *between* test functions, one sequential loop inside a single `#[test]` pins a binary's wall time regardless of core count:

- **#1 `yukon_hints::a_blocked_or_face_down_card_...` (`crates/tui/src/screens/board/tests/yukon_hints.rs:106`, 31.10 s 1t, 40.52 s 4t med) + #15 `a_movable_face_up_card_...` (`:73`, 4.67 s 1t):** loops over **5 Yukon variants × 40 seeds × 7 columns × every card depth** (~10,400 card positions: ~8,500 blocked/face-down in #1, ~1,900 movable in #15), calling `do_row(&mut h)` → `h.lines()` (**full 120×40 Ratatui draw**) on every single card. At 40.52 s wall on 4 threads, this single test accounts for **56 % of `oxysol-tui`'s 72.20 s wall time** and limits thread scaling.
  - *Distinct faults vs repetition:* testing all 5 Yukon rules catches variant-specific move rules, and checking one face-down card, one blocked face-up card, and one movable card per variant catches every branch of `Do:` row generation (which reads `board(&h).guidance()`). Repeating across **40 seeds × all 52 cards** tests the same `Do:` formatting rule thousands of times on identical categories.
- **#2 `xtask` `mst::tests::pieces::every_music_and_win_piece_meets_balance_limits_in_every_style` (`xtask/src/mst/tests/pieces.rs:16`, 20.87 s 1t, 24.86 s 4t med):** **95 % of `xtask`'s 26.00 s 4-thread wall time**. Loops sequentially over **9 `.mst` music/win sheets × 2 styles = 18 full-length 44.1 kHz renders** inside one test. Two code causes multiply its cost: (a) `xtask/src/mst/render/measure.rs:174-185` (`record_samples`) runs `.tanh()` and RMS accumulation per sample in unoptimised `xtask` (`opt-level = 0`), even though `oxysol-music` is `opt-level = 2`; (b) `xtask/src/mst/render.rs:79` unconditionally calls `wav::encode_wav_i16_mono` over all rendered samples even when `write_wav == false`, discarding the resulting multi-megabyte buffer in `pieces.rs`.
  - *Distinct faults vs repetition:* every piece × style pair checks a real musical asset's voice count, pre-limiter peak, silence tail, and cross-style loudness spread — **none** is redundant, so this test should be sped up and parallelised, not narrowed.
- **#3 `oxysol` `audio::tests::pinned::kits::both_shipped_styles_render_the_unchanged_path_only` (`src/audio/tests/kits.rs:231`, 15.38 s 1t, 15.72 s 4t med):** **98 % of `oxysol` lib's 16.01 s wall time** (run twice locally = 31.4 s, three times on Linux CI = ~55 s). Renders **all 37 embedded `.mid` files × 2 styles × 2 full renders = 148 full-length 44.1 kHz synthesis runs** solely to assert `first == second` determinism.
  - *Distinct faults vs repetition:* synthesizer determinism is already proved by `crates/music/src/synth/tests.rs:52` (`output_is_deterministic`). Rendering every multi-minute music track twice in both styles repeats the same determinism check 74 times; parsing all 37 `.mid` files + rendering a short slice (or one cue per role/waveform) checks every asset and kit path without 148 full-length renders.
- **#8 `oxysol-core` `playout::random_playouts_keep_the_game_contract` (`crates/core/tests/playout.rs:141`, 6.83 s 1t, 7.50 s 4t med):** single sequential loop over **17 variants × 50 seeds × up to 200 steps** (up to 170,000 steps; every 5th step probes 8 illegal moves and clones/compares piles and records). Already assigned to **P8-28** for seed/step tuning; splitting per variant would also let 4 threads run it in ~2 s without changing seed count.

### 3. Redundant Renders Inside Test Helpers and Naive Loops (`oxysol-tui`, 215.61 s 1t)

Every call to `Harness::lines()`, `Harness::text()`, `Harness::find()`, or `Harness::lines_without_pane()` (`crates/tui/src/test_support/harness.rs:194-246`) runs a full `terminal.draw(|frame| app.draw(frame))` at `opt-level = 0` (including unoptimised `ratatui` buffer clearing, cell diffing, and string building):

- **Settings navigation helpers (`crates/tui/src/screens/settings/tests.rs:88-168`, driving ~56.23 s across `settings::tests` — #11, #14, #16, #19, #20, #27–#30, #34–#35, #39, #45–#46, #49):**
  - `settings_menu_index()` creates a throwaway 120×40 `Harness` and draws 4 full screens on *every* `open_settings()` call just to find the constant menu index `3`.
  - `switch_to_tab()` calls `h.text()` on every `Tab` press; `focus_in_tab()` calls `h.lines_without_pane()` (full draw + theme rebuild) on every `Down` press.
  - Examples: `preview.rs:242` (#11, 5.33 s) runs 9 locales × 5 tabs = 45 iterations × ~18 helper renders ≈ **~810 renders**; `game_options.rs:22` (#30, 2.25 s) builds a fresh `Harness` + `focus_in_tab` for each of 5 rows on the *same* tab × 9 locales (~700 renders instead of 9); `cues.rs:30` (#29, 2.48 s) checks only `h.audio.borrow().cues` (never reads the screen!) yet does ~400 full renders purely to navigate rows; `hints.rs:100` (#27, 2.88 s) builds 63 harnesses (9 locales × 7 aids) ≈ ~1,000 renders.
- **Unnecessary re-creation and rendering in board & accessibility tests:**
  - **#4 `accessibility_tests::board::every_pile_of_every_variant_is_reached_with_the_arrow_keys` (`board.rs:138-183`, 11.86 s 1t):** runs BFS over every focusable card position across all 17 variants, and for **every single popped BFS node** creates a fresh `Harness::new()`, replays the arrow-key path from start, and calls `h.lines()` (full 120×40 draw) solely to read the cursor pile name from the status line (~2,000+ full harnesses & renders instead of one `Board` per variant inspecting `cursor` directly).
  - **#5 `screens::board::tests::face_down::arrows_never_focus_a_face_down_card_in_any_position` (`face_down.rs:95`, 10.08 s 1t):** **17 variants × 3 seeds × 40 moves = 2,040 positions**, rebuilding a fresh `Harness` via `resumed(variant, seed, &moves)` (replaying all moves from 0) at every step and sending **120 random arrow keys per step** (244,800 key dispatches). Keeping one `Harness` per deal and applying each move directly avoids 2,040 full restores.
  - **#6 & #7 `screens::board::tests::now_row::{the_now_row_holds_no_footer_text_...,the_source_column_stays_visible_...}` (`now_row.rs:104-161`, 7.06 s + 6.97 s = 14.03 s 1t):** run the **exact same 864-case `each_case()` loop twice** (9 locales × 4 size/panel layouts × 8 seeds × 3 cards × 2 renders = **3,456 full renders** across both tests). Merging the two assertions into one pass halves the time with zero coverage loss; testing `guidance.now_line(width)` directly avoids full board renders.
  - **#12 `dock::keys_tests::all_locales_render_every_key_...` (`keys_tests.rs:166`, 4.92 s 1t):** 9 locales × 2 sizes × 2 dock sides × **every single scroll offset `0..=max` (~60 steps)** creates a brand-new `Terminal<TestBackend>` (up to 200×60) per scroll step (~2,000 full draws). Stepping by page height and testing one side for text wrapping (Left and Right share the same inner body width) catches every clipped word in ~20× fewer renders.
  - **#25 `fold_scroll_tests::scrollbar_never_cuts_row_text_...` (`fold_scroll_tests.rs:201`, 3.38 s 1t):** calls `h.lines()` inside `for (row, _) in bar_column(...)` (~20 identical draws of an unchanged screen per combo) plus `focus_game_variant()` drawing on every `Down` step for 17 variants × 9 locales × 2 flags.

### 4. Combinatorial Cross-Products Where Axes Are Orthogonal

| Test (rank, 1t s) | Exact combination count | Which axes catch distinct faults vs repeat the same fault |
|---|---|---|
| `layout::scale_tests::all_steps_render_...` (#9, 6.73 s) | 9 locales × 3 sizes × 4 scale steps = 108 harnesses × (5 games + 6 modals) ≈ **1,188 full renders** (up to 200×60) | **Distinct:** each scale step at narrowest width (`100×30`) and each locale's longest strings. **Repeats:** `InterfaceSize` × `locale` × `5 games` at `200×60` (modal chrome never depends on game variant; board chrome does not vary across locales once strings fit). |
| `board::tests::footer::both_footer_rows_keep_their_prefix_...` (#10, 5.36 s) | 9 locales × 17 variants × 2 sizes × 2 panels = **612 harnesses × 2 renders = 1,224 renders** | **Distinct:** 9 locales (prefix width) and 4 size/panel modes. **Repeats:** `Now:` / `Do:` prefix logic does not branch on all 17 game variants; 1–2 variants per locale + 17 variants in `en-US` checks both axes completely. |
| `settings::tests::sound_options::sound_tab_fits_...` (#14, 4.75 s) | 9 locales × 4 `InterfaceSize` × 2 caps × 13 rows ≈ **~1,000 renders** (at fixed `100×30`) | **Distinct:** 9 locales × 2 caps (Unicode/ASCII) at `100×30`. **Repeats:** Settings list layout ignores `InterfaceSize` at `100×30` and shows all 13 rows on one screen (1 render per combo suffices, not 13). |
| `settings::tests::tabs::all_nine_locales_fit_...` (#16, 4.13 s) | 9 locales × 2 caps × 5 tabs × ~8 rows ≈ **~720 renders** | **Distinct:** 9 locales × 2 caps × 5 tabs (90 screens). **Repeats:** re-rendering on every `Down` step when no tab scrolls at `100×30` (all rows are visible on the first draw of each tab). |
| `overlay::tab_focus_tests::active_tab_and_focused_button_differ_...` (#17, 4.10 s) | 5 themes × 5 color visions × 2 depths × 2 glyph modes = 100 combos × **10 full draws = 1,000 renders** | **Distinct:** 2 glyph modes (Unicode/ASCII) × 3 tabs (6 frames) and 1 pass verifying modifiers do not vary with theme/vision. **Repeats:** `strip_color_signature` literally strips color, so multiplying 5 themes × 5 visions × 2 depths repeats the exact same modifier check 50× (and 7 of 10 draws per combo redraw an unchanged frame). |
| `board::tests::layout::every_size_locale_and_glyph_mode_...` (#24, 3.43 s) | 5 sizes × 9 locales × 2 caps × 4 games = 360 boards × **2 draws** (`shown()` + `h.lines()`) = **720 renders** | **Distinct:** 9 locales × 2 caps (character set WGL4/ASCII) and 5 sizes × 4 games (layout). **Repeats:** half of all draws are redundant (`shown()` already draws), and WGL4/ASCII glyph sets do not depend on terminal size. |
| `card::tests::styles::no_two_cards_render_the_same_...` (#32, 1.85 s) | 9 locales × 7 fronts × 3 modes × 4 sizes × 52 cards = **39,312 card renders** | **Distinct:** `international` × 9 locales + 6 fronts × 1 locale (15 pairs). **Repeats:** 6 of 7 front styles (`french`, `german`, `hungarian`, `italian`, `spanish`, `swiss`) hardcode `[ranks]` in `style.toml` and never read locale (4.2× waste). |
| `card::tests::styles::a_covered_card_...` (#44, 1.12 s) | 7 fronts × 3 modes × 2 sizes × ~9 visible heights × 52 cards ≈ **19,656 renders** | **Distinct:** top corner label depends only on rank + suit + front + mode; `visible = 1` vs `visible = height - 1` tests clipping bounds. **Repeats:** looping over all 52 cards × all 18 intermediate visible heights repeats identical corner-row code. |

### 5. Subprocess Spawns, Files, and Core Exhaustive Searches

- **Git subprocesses in `xtask` (`worktrees::tests` 17.20 s [#13, #18, #22, #23]; `version_scheme::tests` 4.54 s; `preflight::tests` 3.08 s = 24.82 s 1t):** each of the 4 main `worktrees` tests calls `set_up()` (`xtask/src/worktrees/tests.rs:111-139`), spawning ~28 `git.exe` processes to build an identical bare-origin + 4-worktree repository before `inspect`/`remove_merged` spawns ~10 more (~160 `git.exe` processes on Windows at ~100 ms each). Building the template fixture once and copying the temp directory (or testing read-only `inspect` cases against one shared fixture) eliminates 3 of 4 setups.
- **Core exhaustive & legal-move tests (`oxysol-core` lib 22.50 s 1t — #21, #26, #31, #33, #37, #41, #50):**
  - `games::pyramid::tests::legal::legal_moves_agree_with_apply_along_random_games` (#21, 3.70 s): 2 rules × 6 games × 60 steps = 720 states × ~1,100 candidate `Move` clones/applies per state (~790,000 `Pyramid::clone` + `apply` calls).
  - `solver::{yukon,klondike}::exhaustive::*` (#26 3.33 s, #31 2.05 s, #33 1.83 s): runs unpruned naive BFS against the solver model on 5 Yukon rules × 500 random positions (2,500) and 2 Klondike draws × 1,000 random positions (2,000). Verified via `--message-format=json`: `[profile.dev.package.oxysol-core] opt-level = 2` already applies to `oxysol-core`'s unit tests and integration targets (with `debug = 2`), so these times are pure search volume — and `opt-level = 2` is also why `oxysol-core` lib (63.12 s) and lib-test (44.42 s) are the heaviest cold compile units.
  - `games::yukon::tests::moosehide::following_the_hints_never_repeats_a_position` (#37, 1.35 s): linear `Vec::contains` over `Vec<PileSnapshot>` histories per step; using a `HashSet` of position keys removes quadratic comparisons.
- **SQLite fsync & child processes in `tests/integration` (3.13 s + 1.32 s local; ~11 s Windows CI) and `tests/e2e` (0.23 s local):** already covered by **P8-22** (shared SQLite template copy + event-driven `tick_until`) and **P8-26** (fewer child processes in `e2e`). Note that across 3 local runs, `tick_until` in `tests/integration/audio.rs` showed tight timings (`0.02–0.04 s` for `app_tick` and `fatal_loss`; `0.43–0.57 s` for 88.2 kHz reload) with zero timeouts.
- **Linking and ignored test binaries:** total MSVC `link.exe` across all 18 test/bin targets is **22.94 s CPU** (only ~3.4 % of cold build CPU, ~6–8 s wall on incremental `core` edits). Three `#[ignore]` core benchmark targets (`curated_seeds`, `hint_perf`, `solver_perf`) compile and link on every `crates/core` edit (4.24 s cold, 1.12 s link) despite running 0 tests in `check`.

## Proposals Ordered by Seconds Saved

Proposals below exclude work already assigned to `P8-22`, `P8-26`, `P8-27`, and `P8-28`. Every unmeasured projection is marked **estimate**; measured trials were run in the isolated target directory and reverted afterwards.

| # | Proposal and files | Local `check --quick` gain | CI (`main` / `pr`) gain | What can no longer be found | Effort | Risk |
|---:|---|---|---|---|---|---|
| 1 | **Stop re-running `oxysol-tui` and non-bridge `oxysol` tests in `dev-bridge`** (`xtask/src/check.rs:160-174`): in `check --quick`/`check`, `test --workspace --features xtask/art` already runs all 1,804 `oxysol-tui` tests with `dev` enabled; filter `dev-bridge` to `cargo test -p oxysol --features dev-bridge --lib --test integration -- dev_bridge test_no_arguments` (12 tests). Add a 1 s `cargo check -p oxysol-tui --all-targets` in `check` so default-feature compilation of `oxysol-tui` (without `dev`) stays verified. In `pr_tests`, run `oxysol-tui` once with `--features dev` instead of twice. | **115–122 s measured** (trial: `dev-bridge` 124.16 s → 8.91 s incl. 5.34 s compile / 2.17 s warm) | **80–120 s estimate** (`ubuntu` ~80 s, `windows` ~115 s) | **Nothing.** Zero `oxysol-tui` behaviour changes under `dev`, and zero non-bridge `oxysol` modules depend on `dev-bridge`. | Small | Low (verify default-feature `oxysol-tui` compilation via `cargo check`) |
| 2 | **Trim redundant renders in `yukon_hints` and `now_row`** (`crates/tui/src/screens/board/tests/{yukon_hints,now_row}.rs`): in `yukon_hints`, inspect `board(&h).guidance()` directly (with 1–2 full-frame smoke draws per variant) and stop after verifying a face-down, a blocked face-up, and a movable card per variant (instead of 40 seeds × all 52 cards = ~10,400 full draws). In `now_row`, merge the two identical 864-case `each_case()` loops into one pass and test `guidance.now_line(width)` directly with a full-frame render on 1–2 seeds per locale. | **35–42 s estimate** (`yukon_hints` alone is 40.52 s wall / 35.77 s 1t; `now_row` 14.03 s 1t) | **20–35 s estimate** | Seed-specific `Do:`/`Now:` formatting quirks beyond the checked seeds; every Yukon rule, card state, locale, and panel layout stays covered. | Small | Low (keep at least one full `Harness::lines()` check per variant/locale) |
| 3 | **Eliminate redundant renders in `settings` helpers and `accessibility_tests::board` / `face_down` / `fold_scroll_tests` / `dock::keys_tests`** (`crates/tui/src/screens/settings/tests.rs`, `tests/{preview,sound_options,tabs,scrollbar,hints,interface,cues,game_options,window_size}.rs`, `accessibility_tests/board.rs`, `screens/board/tests/face_down.rs`, `screens/game_select/fold_scroll_tests.rs`, `widgets/overlay/dock/keys_tests.rs`): cache `settings_menu_index` via `OnceLock` (or jump via `Effect::Goto(Screen::Settings)`), navigate tabs/rows by state instead of drawing on every `Tab`/`Down`, reuse one `Board` for BFS in `accessibility_tests::board` (inspecting `cursor` directly instead of creating ~2,000 harnesses), advance one `Harness` in `face_down` instead of replaying `resumed()` 2,040 times, hoist `h.lines()` out of `bar_column` loops in `fold_scroll_tests`, and step by page height on one `Terminal` in `dock::keys_tests`. | **25–32 s estimate** (~70–90 s 1t CPU across 4 threads) | **15–28 s estimate** | **Nothing** for helper/BFS/`Harness`/scroll reuse (exact same assertions, zero matrix reduction). | Medium | Low (keep one test verifying menu-index navigation from `MainMenu`) |
| 4 | **Parallelise `xtask` `pieces`, skip unused WAV encoding, and parse AST once in `xtask lint`** (`xtask/src/mst/tests/pieces.rs`, `xtask/src/mst/render.rs:79`, `xtask/src/lint/mod.rs` and `lint/{nesting,comments,err_arms,err_types}.rs`): encode WAV only when `write_wav` or a WAV-specific test asks for it, parallelise the 9 pieces across `std::thread::scope` (or per-piece tests), and parse each `.rs` file once into `&syn::File` shared across the 4 AST lint rules (plus optional `[profile.dev.package.xtask] opt-level = 2` if `xtask` cold compile trade-off is acceptable — trial: `pieces` 24.86 s → 14.96 s single-threaded). | **25–30 s estimate** (`pieces` 24.86 s → ~4–6 s; `lint` 17.12 s → ~5–6 s) | **15–25 s estimate** | **Nothing.** Every piece × style balance check and every lint rule runs unchanged. | Medium | Low (`syn::File` is read-only across rules; pieces have no shared mutable state) |
| 5 | **Eliminate redundant full-track renders in `src/audio/tests/kits.rs:231`** (`src/audio/tests/kits.rs`): stop rendering all 37 embedded `.mid` files × 2 styles × 2 passes (148 full-length renders) to re-prove synth determinism already tested in `crates/music/src/synth/tests.rs:52`. Parse every `.mid` file and verify `Library::load`, then check determinism on one short cue per style (or a short block prefix of each track). | **14–15 s estimate** (15.72 s → <1 s; saves 2× = ~30 s if proposal #1 were not applied) | **15–18 s estimate** (plus 18 s on Linux `--no-default-features` if proposal #8 not applied) | A hypothetical non-determinism triggered only deep inside a long music track; synth determinism is structurally proved in `oxysol-music`. | Small | Low |
| 6 | **Trim orthogonal cross-products in TUI fit and card tests** (`crates/tui/src/layout/scale_tests.rs`, `screens/board/tests/{footer,layout}.rs`, `widgets/overlay/tab_focus_tests.rs`, `widgets/card/tests/styles.rs`): test `tab_focus_tests` over 2 glyph modes × 3 tabs (6 frames, reusing 1 draw per state) plus 1 theme/vision spot check instead of 100 combos × 10 draws; test `card::styles` over `international` × 9 locales + 6 hardcoded-rank fronts × 1 locale (15 pairs instead of 63) and boundary heights (`1`, `height - 1`); decouple `locales` from `17 variants` in `footer.rs` and from `5 sizes` in `layout.rs` (also drop duplicate `h.lines()` after `shown()`). | **6–9 s estimate** (~20–25 s 1t CPU across 4 threads) | **5–8 s estimate** | Multi-way interaction bugs between axes that production code does not combine (e.g., German front × Ukrainian locale when German hardcodes `[ranks]`). | Small | Low (follows T-58 rule 4) |
| 7 | **Share git template repo in `xtask::worktrees::tests`** (`xtask/src/worktrees/tests.rs:111-139`): build the bare-origin + 4-worktree fixture once per test binary (or share one read-only repo for the non-mutating `inspect` tests) and copy it for mutating tests instead of spawning ~28 `git.exe` processes 4 separate times. | **3–5 s estimate** (~12 s 1t CPU; becomes the new `xtask` wall bottleneck once `pieces` drops below 6 s) | **2–6 s estimate** (mostly Windows) | **Nothing.** Every git state (`Main`, `Ancestor`, `Squash`, `Open`, `Fresh`, `Orphan`) is still tested against real `git`. | Small | Low |
| 8 | **CI-only workflow fixes: docs-only check before `rust-cache` and Linux `--no-default-features` filter** (`.github/workflows/pr.yml`, `.github/workflows/main.yml`): replace `cargo xtask affected` in the pre-cache `Detect a documentation-only change` step with a shell `git diff --name-only` matching `xtask/src/affected.rs:63-68` (or run `rust-cache` before it), and run `cargo test --no-default-features -p oxysol --lib -- audio::tests` (covering both `#[cfg(not(feature = "audio"))]` tests while `clippy --no-default-features --all-targets` already compiles everything). | **0 s** (CI only) | **`pr.yml`: 24 s Ubuntu / 38 s Windows** (measured step medians) + **24–27 s Ubuntu** (`main` & `pr` no-audio test) | Only that non-audio tests of `oxysol` still pass with `--no-default-features` (zero non-audio tests branch on `feature = "audio"`). | Small | Low (keep `xtask affected` unit test matching the shell pattern, or restore cache unconditionally) |
| 9 | **Lower debug info in dev/test profile (`debug = "line-tables-only"`)** (`Cargo.toml`): cuts full `oxysol-tui` compile+link from **57.91 s → 34.29 s measured (-23.6 s, -41 %)** while preserving file names and line numbers in panic backtraces. | **0 s no-op; ~15–40 s estimate** on cold builds & **~2–6 s estimate** on incremental edits | **15–35 s estimate** on cache-miss / compile steps | Local-variable inspection in a native debugger (`cdb`/`gdb`/`lldb`) on `cargo test` binaries unless overridden locally via `CARGO_PROFILE_DEV_DEBUG=2`. | Small | Low |
| 10 | **Speed up `oxysol-core` unit tests (`pyramid::legal`, `yukon::exhaustive`, `moosehide` hints)** (`crates/core/src/games/pyramid/tests/legal.rs`, `solver/{yukon,klondike}/exhaustive.rs`, `games/yukon/tests/moosehide.rs`): use `HashSet` instead of `Vec::contains` in `moosehide` hints, avoid cloning `Pyramid` on clearly invalid `Move::Transfer` candidates in `pyramid::legal`, and optionally split `yukon::exhaustive` per `YukonRules` variant so 4 threads share the 5 rules. | **2–4 s estimate** (cores already parallelise `oxysol-core` to 9.00 s 4t) | **2–3 s estimate** | **Nothing** (same positions and assertions). | Small | Low |

## Evaluation of Every Candidate Lever

Each lever named in the P7-54 brief was evaluated against the measurements and trials:

1. **Optimised profile for test dependencies or workspace crates (`oxysol-core`, `oxysol-music`, `oxysol-tui`, `xtask`):**
   - `oxysol-core` and `oxysol-music` are **already** at `opt-level = 2` (`Cargo.toml:89-93`, verified via `--message-format=json` to apply to both libraries and their test targets).
   - **Trial (`ratatui = 2`, keeping `oxysol-tui = 0`):** cut `oxysol-tui` tests only from **72.20 s → 62.93 s (-9.3 s)**, because `ratatui 0.30` delegates buffer/widget loops to separate crates (`ratatui-core`, `ratatui-widgets`, `unicode-width`) and most time is inside `oxysol-tui`'s own test loops.
   - **Trial (`oxysol-tui = 1` + `ratatui = 2`):** **net negative on incremental edit-test cycles** — build time rose **57.91 s → 91.55 s (+33.6 s)** while test run dropped **72.20 s → 52.40 s (-19.8 s)**. Do **not** optimise `oxysol-tui` in `dev`; fix the redundant renders instead.
   - **Trial (`xtask = 2` + `syn = 2`):** cut `xtask` `pieces` from **24.86 s → 14.96 s (-9.9 s)**, at a one-time cold compile cost (+~30 s). Useful only if `pieces` is not already parallelised and WAV-trimmed (Proposal #4 alone gives a larger win without increasing `xtask` build time).
   - `[profile.dev.package."*"] opt-level = 2` (optimising all third-party deps including `ratatui-core`/`syn` once in cache while keeping workspace crates at `opt-level = 0`) was not benchmarked end-to-end; it would add cold-build time on cache miss while cutting `ratatui-core`/`syn` runtime without hurting incremental workspace compiles, and is only worth considering if TUI/lint times remain high after Proposals #1–#4.
2. **Debug information (`debug = "line-tables-only"`):** **Worth doing (Proposal #9).** Measured trial on `oxysol-tui`: full test compile+link dropped from **57.91 s → 34.29 s (-41 %)** while preserving file:line panic backtraces. Setting `debug = 0` would lose line numbers in panics for minimal extra gain over `line-tables-only`.
3. **Alternative linker (`lld-link.exe` vs MSVC `link.exe` on Windows):** **Brings nothing.** Bundled `lld-link.exe` was measured via the same linker wrapper at **1.17 s** vs **1.08 s** (`link.exe`) on `oxysol.exe` and **3.11 s** vs **2.26 s** on `integration`. Moreover, all 18 test/bin links total only **22.94 s CPU** (3.4 % of cold build). Do not switch linkers.
4. **Fewer test binaries:** **Brings very little for active suites.** All 18 test/bin links sum to 22.94 s CPU (0.30–2.88 s each). Merging `tests/architecture` (0.36 s link) or `tests/e2e` (1.99 s link) would muddle `check --pr` scoping for < 2 s gain. The one worthwhile exception is the three `#[ignore]` core benchmark targets (`curated_seeds`, `hint_perf`, `solver_perf`, 4.24 s cold compile / 1.12 s link on every `crates/core` edit despite running 0 tests): `P8-28` already plans merging `solver_perf`/`hint_perf` helpers and adding a fast `curated_seeds` smoke check.
5. **Shared fixtures:** **High value (Proposals #3 and #7, plus P8-22).** Reusing `settings_menu_index`, one `Board`/`Harness` in `accessibility_tests::board` and `face_down`, and one git template repo in `xtask::worktrees` eliminates tens of seconds of repeated setup without changing any assertion.
6. **Fewer combinations with the same proof:** **High value (Proposals #2, #5, #6).** Removing orthogonal multiplications (`yukon_hints` 40 seeds, `now_row` duplicate loop, `kits.rs` 148 renders, `tab_focus_tests` color-stripped × themes/visions, `card::styles` 6 hardcoded fronts × 9 locales) saves ~35–50 s estimate locally while keeping every distinct fault covered under T-58.
7. **Splitting one giant test so threads share it:** **High value where work cannot be shrunk (Proposal #4 for `xtask` `pieces`, and P8-28 for `playout`).** On a 4-core CPU, splitting `pieces` across pieces cuts ~20 s wall time with zero reduction in audio checks. Splitting `yukon_hints` alone helps less than removing its ~10,400 full renders first.
8. **Moving tests to CI-only:** **Not needed.** After Proposals #1–#7, local `cargo xtask check --quick` drops from 271 s to **~50–70 s estimate**, fast enough to keep every active test in `check --quick`. Keep only the existing heavy benchmarks (`curated_seeds` full 225 deals, `solver_perf`, `hint_perf`) manual/CI-scheduled (as in P8-28).
9. **Order of steps of `check` and removing duplicate work:** **Highest single lever (Proposals #1 and #8).** In `xtask/src/check.rs:103-127`, moving `mst` (0.15 s) before `clippy` and `lint` fails fast on stale `.mid` files in 0.15 s instead of waiting for `clippy` (67 s warm-up) and `lint` (17 s). Eliminating duplicate `dev-bridge` and `--no-default-features` test runs saves more time than every other lever combined.
10. **Alternative test runner (`cargo-nextest`, opinion only — not added):** **Not recommended now.** `cargo-nextest` runs test binaries in parallel and isolates each test in its own process, which helps when many medium-sized binaries sit behind one another. Here, however, wall time is dominated by **three single-test stragglers** (`yukon_hints` 40.5 s, `pieces` 24.9 s, `kits` 15.7 s) that `nextest` cannot split, plus **duplicate `dev-bridge` runs** (124 s) that `nextest` would still run twice. Worse, spawning ~2,940 separate Windows processes adds significant OS process-creation overhead (~15–30 s estimate on Windows for thousands of 0 ms unit tests) and adds a CI install step. Fix Proposals #1–#7 first; revisit `nextest` only if multi-binary wall time ever dominates after single-test bottlenecks are gone.

## Gain Without Removing or Weakening Any Test

Counting **only** changes that execute the exact same assertions on the exact same inputs (Proposals #1, #3, #4, #7, #8's `pr.yml` docs-only step, #9, and #10):

- **Local `cargo xtask check --quick` (no-op baseline 271.09 s):**
  - Proposal #1 (`dev-bridge` deduplication): **~115–122 s measured**
  - Proposal #4 (`xtask` `pieces` parallel + skip unused WAV + `lint` single AST parse): **~25–30 s estimate**
  - Proposal #3 (`oxysol-tui` helper/BFS/`Harness`/scroll reuse without matrix changes): **~15–22 s estimate** (bounded by #1 `yukon_hints` 40 s straggler until Proposal #2 lands; once `yukon_hints` uses `guidance()`, the full ~25–32 s unlocks)
  - Proposal #7 (`xtask::worktrees` shared git fixture): **~3–5 s estimate**
  - Proposal #10 (`oxysol-core` `HashSet`/clone avoidance): **~2–4 s estimate**
  - **Total local zero-weakening gain:** **~160–175 s estimate** (`check --quick` drops from **271.09 s → ~95–110 s estimate**, a **~60 % reduction** with zero tests removed or narrowed; plus **~23.6 s measured** saved on full `oxysol-tui` builds from Proposal #9 `line-tables-only`).
- **CI (`main.yml` baseline 315–416 s, `pr.yml` baseline 359–493 s):**
  - Proposals #1 + #3 + #4 + #7 + #8 (`pr.yml` docs-only before cache) + #9: **~130–185 s estimate** saved per run with zero tests removed or weakened.
- **Adding T-58-safe combination reductions (Proposals #2, #5, #6, plus #8 Linux `--no-default-features` filter):** saves another **~35–50 s estimate** locally, bringing `cargo xtask check --quick` down to **~50–70 s estimate** (~4–5× faster than today).

## Pull-Request Cards (P8-45 to P8-51)

Ordered by return per line changed; independent of `P8-22`, `P8-26`, `P8-27`, and `P8-28`:

| Card | Name | Files | Gain (local / CI) | Size |
|---:|---|---|---|---|
| P8-45 | `check`: run `oxysol-tui` once, filter `dev-bridge` to its 12 tests, fail fast on `mst` | `xtask/src/check.rs` | 115–122 s measured / 80–120 s estimate | Small |
| P8-46 | CI workflows: docs-only check behind `rust-cache`, filter Linux `--no-default-features` test | `.github/workflows/{pr,main}.yml` | 0 s / below 24–38 s (`pr`) + 24–27 s estimate (Linux) | Small |
| P8-47 | `xtask`: parallelise `mst` `pieces`, skip unused WAV encoding, parse AST once in `lint`, share `worktrees` fixture | `xtask/src/mst/{render.rs,tests/pieces.rs}`, `xtask/src/lint/**`, `xtask/src/worktrees/tests.rs` | 28–35 s estimate / 17–31 s estimate | Medium |
| P8-48 | `oxysol`: remove 148 redundant full-track determinism renders in `audio/tests/kits.rs` | `src/audio/tests/kits.rs` | 14–15 s estimate / 15–18 s estimate | Small |
| P8-49 | `oxysol-tui` board & accessibility: `guidance()` in `yukon_hints`/`now_row`, single-`Board` BFS and `Harness` reuse | `crates/tui/src/screens/board/tests/{yukon_hints,now_row,face_down,footer,layout}.rs`, `crates/tui/src/accessibility_tests/board.rs` | 45–55 s estimate / 28–45 s estimate | Medium |
| P8-50 | `oxysol-tui` settings & widgets: stop rendering in navigation helpers, trim orthogonal fit/card/dock matrices | `crates/tui/src/screens/settings/tests.rs`, `crates/tui/src/screens/settings/tests/**`, `crates/tui/src/screens/game_select/fold_scroll_tests.rs`, `crates/tui/src/layout/scale_tests.rs`, `crates/tui/src/widgets/{card/tests/styles,overlay/tab_focus_tests,overlay/dock/keys_tests}.rs` | 20–28 s estimate / 15–25 s estimate | Medium |
| P8-51 | Profile & core micro-wins: `debug = "line-tables-only"` in `[profile.dev]`, `HashSet` in `moosehide` hints and `pyramid::legal` clone trim | `Cargo.toml`, `crates/core/src/games/{pyramid/tests/legal,yukon/tests/moosehide}.rs`, `crates/core/src/solver/yukon/exhaustive.rs` | 2–4 s run + 23.6 s measured `tui` build / 17–38 s estimate | Small |

## What P8-27 Changed in `tests/architecture` (2026-12-10)

Structure (PR 1a): the rules are data in `tests/architecture/rules.rs` — one `ManifestRule` row per workspace crate, one `SourceRule` row per source tree — executed generically from `manifest.rs`/`source.rs`, with each manifest and source file read once per run. `every_workspace_crate_has_a_manifest_rule` fails for a crate without a row; `every_manifest_rule_holds`/`every_source_rule_holds` execute every row. Code view (PR 1b): `code_view.rs` blanks comments (nested), strings, raw strings (incl. `br`/`cr`), and char literals, keeps lifetimes as code, blanks `#[cfg(test)]` modules (top-level `test` argument only), and skips test files by path; source rules run on that view and name `file:line`.

Content (PR 2): every new or stricter rule below was run once against deliberately broken scratch code (a manifest line or an unreferenced scratch source file, reverted afterwards); the break is named with the rule.

| Rule (test/row) | What it proves | Break that made it fail |
|---|---|---|
| `oxysol-tui` allowlist (was an 8-crate blocklist) | `[dependencies]` is exactly {oxysol-core, ratatui, serde, thiserror, toml, tracing}; dev/build sections absent | `serde_json` added to tui `[dependencies]` |
| `oxysol-core` dev/build sections | dev is exactly {serde_json}; no build section | `arboard` added to core `[dev-dependencies]` |
| `oxysol-snapshot`/`oxysol-mcp` dev/build sections | both dev and build sections absent (was: only project packages forbidden) | `[dev-dependencies] tempfile` added to snapshot |
| Required direction arrows | root requires oxysol-tui/core/audio (+rusqlite); tui requires oxysol-core; audio and mst require oxysol-music; xtask requires oxysol-audio | `oxysol-audio` line removed from xtask |
| `xtask` uses audio without `device` | xtask's `oxysol-audio` entry sets `default-features = false` | entry rewritten as plain `oxysol-audio.workspace = true` |
| `xtask` allowlist + `art` gate | deps exactly the 17 declared (optionals included); dev/build absent; `art` contains `dep:oxysol-snapshot` | `directories` added to xtask deps |
| Root allowlists + feature gates | deps/dev/build sections exactly as declared; `dev-bridge`/`dev-mcp` contain `dep:oxysol-snapshot`/`dep:oxysol-mcp` | `midly` added to root `[dependencies]`; separately `dep:oxysol-snapshot` removed from `dev-bridge` |
| `rusqlite` text ban extended | snapshot and mcp manifests also must not mention rusqlite (now all 8 non-root manifests) | `# rusqlite` comment appended to snapshot manifest |
| `print!`/`eprint!` everywhere | all source rows forbid all four print macros (was: println!/eprintln! only) | `print!("x")` scratch file in core; `eprint!("x")` in audio |
| Spaced and grouped imports | `std :: io` and any member of `std::{...}` are found (compact view + group-member parse) | `use std :: io;` in core; `use std::{fs};` in music |
| `pub use games` in core lib | `pub mod games`, `pub use games`, `pub use crate::games` all forbidden in `crates/core/src/lib.rs` | `#[cfg(any())] pub use crate::games;` appended to lib.rs (a live re-export does not compile, E0365, so the disabled item stands in for it) |
| Tui source purity | non-test tui code uses no `std::fs`/`env`/`net`/`process` and no printing (`std::io` stays: terminal stdout and `io::Error` types; `std::time` stays: the game clock) | `std::fs::metadata` scratch file in tui |
| Snapshot source purity | non-test snapshot code uses no files/clock/network/process/thread and no printing (`std::io` grouped/plain stays for the `Write` trait in the rasterizer) | `std::time::Instant::now` scratch file in snapshot |
| Mcp knows no game crate | no `oxysol_core` name in mcp sources (its `std::fs` PNG read-back is its own business; AGENTS.md bans no files there) | scratch file mentioning `oxysol_core::Variant` in mcp-server |
| No raw colors outside theme | no `Color::` construction in non-test tui code outside `theme/**` and `widgets/language_picker/draw.rs`; the only exemptions are the tabled files in `RAW_COLOR_EXEMPT_FILES` (`widgets/moves.rs` match pattern; language picker draw resolves flag RGB via `palette::swatch`) | `Color::Rgb(1, 2, 3)` scratch file in tui |
| Tui deals only through its own Query | no `oxysol_core::deal` and no bare `deal(`/`deal_with(` call in non-test tui code | scratch files with `oxysol_core::deal` and with bare `deal(1)` |

Every boundary of `AGENTS.md` ("Architecture boundaries"), and where it lives now:

| Boundary | Enforced by |
|---|---|
| core: no Ratatui/Crossterm/terminal/colors/localization/clocks/files/audio/network | deps allowlist (serde/thiserror; dev serde_json only) + source row (`std::fs/io/env/time/net/process/thread`, prints, `ratatui`/`crossterm` names) |
| music: no core/tui/settings/cues/tags/files/device/terminal/localization | deps allowlist (midly/serde/thiserror, no dev/build) + same source row as core |
| mst: only oxysol-music/midly/thiserror; no file/terminal/clock/network; never linked into oxysol | deps allowlist + source row + `game_packages_do_not_depend_on_mst` (root/audio/core/music/tui, all sections) |
| audio: no core/tui/mst/files/terminal/localization | deps allowlist (cpal optional behind `device`) + source row (fs/io/env/net/process, prints, terminal names; `time`/`thread` stay for the player) |
| tui: renders/commands only, no game rules, state only through Session | deps allowlist + source purity row + raw-color test + no-direct-deal test; the rest is untestable as text (below) |
| `src/` wires the app (persistence, audio, logging, panic hook, arguments) | descriptive, no prohibition to test; panic-hook-before-terminal test kept |
| snapshot: only ratatui/resvg/thiserror, no project package/files/terminal/clock/localization, `publish = false` | deps allowlist + project-package ban + source purity row + publish check |
| mcp: no project package, no game types, injected handler | isolation row (allowlist, `publish = false`, no project package) + `oxysol_core` name ban; the rest is untestable as text (below) |
| Direction arrows incl. xtask→audio without `device`, dev-bridge→snapshot, dev-mcp→mcp, art→snapshot; product packages never depend on snapshot/mcp | `required` rows, `without_default_features`, `features_contain`, `optional` flags, per-row forbidden lists |

Not testable as text, and why:

- **"tui never implements game rules"** beyond dealing: a rule re-implemented inline is indistinguishable from legitimate input handling without a parser. The compile-level half already holds: concrete game types cannot leak (`pub mod games` ban), and dealing is covered above.
- **`src/` wiring description**: a positive description of the composition root, not a prohibition; its one prohibitive fragment (panic hook first) is tested.
- **mcp "injected handler" and "no game types" beyond the crate name**: injection is a wiring property of `oxysol`, invisible in the mcp sources; banning the bare words `Variant`/`Session` would false-positive on generic vocabulary, so only the `oxysol_core` path is banned.
- **"Colors only through theme tokens" beyond raw `Color::`**: values assembled indirectly (a crossterm color built from parts, `Style::default()` chains) are not reliably detectable textually; the dependency allowlist bounds the surface (no crossterm in tui at all).
- **Root `[target.'cfg(windows)'.build-dependencies]`** (`winresource`): the section walker reads top-level sections only, so the target-specific build table is not allowlisted yet (it is today exactly `{winresource}`).

Known `#[cfg(test)] mod name;` declarations whose file the test-file conventions do not exclude (10, listed in `KNOWN_CFG_TEST_MOD_VIOLATIONS`, reported instead of renamed; renaming them is a separate card): `test_support.rs` in core/music/audio, solver `exhaustive.rs` in golf/klondike/yukon, audio player `fake_device.rs`/`log_capture.rs`, `src/audio/genre_pieces.rs`, `src/priority/fake.rs`. The enforcement test fails on any new one.

## Navigation by Counted Keys (O-165)

Card O-165, decision T-80: a script, scene, scenario or test reaches a menu entry or a settings tab by a stable id taken from the program's own list, never by a count of key presses and never from a copy of the list. This section is the review of O-165 step (a) — every place that navigated by counted keys, what it reached, how it got there, whether it breaks silently when an entry is added — with the `Now` column saying what that place uses after PR 2.

`Silent break` means: a new entry or tab made the script reach something else and the run still passed, apart from the assertion the caller happened to make. `Now` names the id or the helper the place uses instead; `kept` means the keys stay, with the reason.

### Scenes of `cargo xtask screenshots`

| Where | Reaches | How | Silent break | Now |
|---|---|---|---|---|
| `xtask/src/screenshots/stills.rs:83-91` | Settings screen | `Down` ×4, `Enter` | yes — the bug P8-68 found | `open(&mut h, "settings")`: the entry's position comes from the state's `actions` |
| `xtask/src/screenshots/stills.rs:93-99` | Achievements screen | `Down` ×3, `Enter` | yes | `open(&mut h, "achievements")` |
| `xtask/src/screenshots/motion.rs:60-63` | Klondike board, through New game and the focused game | `Enter`, `Enter` | yes — an entry above New game opens instead | `open(&mut h, "new_game")`, then `Enter` for the picker |
| `xtask/src/screenshots/motion.rs:79-82` | Resume of the saved game | `Enter` on the first entry | yes — the first entry is Resume only while a save exists | `open(&mut h, "resume")` |
| `xtask/src/screenshots/stills.rs:110-119` | a board with a hint and the guide, for the theme shots | `Right` ×6, `Enter`, `Right`, `Up`, `Enter`, `h` | no — board navigation, not a menu | kept |
| `xtask/src/screenshots/stills.rs:101-105`, `108-112` | Help window, hinted board | `?`, `h` | no | kept |

`xtask/src/screenshots/tests.rs` `the_menu_scenes_reach_their_screen_whatever_the_length_of_the_menu` runs the settings and achievements scenes twice, without and with a saved game, so the menu carries Resume and every entry below it is one row lower — the same shift a new entry causes — and both runs must show their screen.

### Scenarios of `dev/scenarios`

| Where | Reaches | How | Silent break | Now |
|---|---|---|---|---|
| `settings.jsonl:2` | Settings screen | `Down` ×4, `Enter` | yes | `{"cmd":"action","id":"settings"}` |
| `settings.jsonl:4,6,8,10` | Cards, Screen, Sound and Gameplay tabs | `Tab` between two snapshots | yes — an inserted or reordered tab captured the wrong one | `{"cmd":"action","id":"cards"}` and the three others |
| `achievements.jsonl:2` | Achievements screen | `Down` ×3, `Enter` | yes | `{"cmd":"action","id":"achievements"}` |
| `achievements.jsonl:5` | the game picker, from a focus left on Achievements | `Up` ×3, `Enter` | yes | `{"cmd":"action","id":"new_game"}` |
| `achievements.jsonl:9` | Achievements again, after a save exists and Resume shifts every row by one | `Down` ×4, `Enter` | yes — and it depended on the save appearing | `{"cmd":"action","id":"achievements"}` |
| `stats.jsonl:2` | Statistics screen | `Down` ×2, `Enter` | yes | `{"cmd":"action","id":"stats"}` |
| `game_select.jsonl:2` | Game picker through New game | `Enter` on the first entry | yes | `{"cmd":"action","id":"new_game"}` |
| `menu.jsonl:3-5` | language selector, opened list | `Up`, `Enter` | no — the selector above the list, not an entry | kept |
| `dialogs.jsonl` | new game, restart, pause and quit dialogs | direct keys (`n`, `R`, `p`, `q`) | no | kept |
| `klondike`, `freecell`, `pyramid`, `spider`, `yukon`, `winnable`, `board_windows` | boards and their windows | direct keys (`o`, `g`, `v`, `s`, `w`) | no | kept |

The scenario runner reads the game's minimum grid from the one constant the game uses (`oxysol_tui::widgets::too_small`; `scenarios` moved under `cargo xtask-art` for it) and skips such a viewport only for a scenario that opens entries by id: there the app takes no key at all, so the four menu scenarios used to photograph the too-small notice and never the screen the pack documents. A scenario that only presses keys still runs at `80x24` and keeps the pack's picture of the too-small notice.

`tests/integration/dev_bridge_scenarios.rs` adds two checks: `the_menu_scenarios_never_count_key_presses` fails if one of the four files gains a `Down` or an `Up`, and `the_settings_scenario_reaches_its_tabs_with_a_longer_menu_too` replays the scenario's own `action` lines with a saved game, so the menu is one row longer, and every tab must still open.

**Not covered, deliberately:** `help.jsonl:4,6,8,12,14,16,19,21` switches the three tabs of the help window with `Tab`, in three dock states, and would break the same way. That is a window, not a menu or a settings tab: `action` names the entries of a screen, and the card's files do not include `crates/tui/src/widgets/overlay/**`. The gap is visible here so that a later card can close it.

### Bridge and integration tests

| Where | Reaches | How | Silent break | Now |
|---|---|---|---|---|
| `tests/integration/support/menu.rs:12-21`, `24-30` | — | **a copy of the main menu order and of the tab order** | yes — the card's second complaint | removed: the position comes from `MenuItem::ALL` filtered by `offered` and from `Tab::ALL` |
| `tests/integration/support/menu.rs:34-48`, `50-55` | every entry and tab by id | `Down`/`Tab` × `position` in that copy | no, once the copy is the program's list | `open_main_menu(app, id, saved)` and `open_settings_tab(app, id)`, which panic on an id the list lacks |
| `tests/integration/dev_bridge.rs:30-34` | Settings screen | `Down` ×4, `Enter` | yes | `{"cmd":"action","id":"settings"}` |
| `tests/integration/dev_bridge.rs:36-41` | Game picker through New game | `Up` ×4, `Enter` | yes | `{"cmd":"action","id":"new_game"}` |
| `tests/integration/autosave.rs:41-42` | Klondike through New game | `Enter` ×2 | yes | `open_main_menu(app, "new_game", false)`, then `Enter` in the picker |
| `tests/integration/autosave.rs:66` | Resume | `Enter` on the first entry | yes | `open_main_menu(app, "resume", true)` |
| `tests/integration/autosave.rs:110-113` | New game over a save | `Esc`, `Down`, `Enter`, `Enter` | yes | `open_main_menu(app, "new_game", true)`, then `Enter` in the picker |
| `tests/integration/audio/device_tests.rs:222-224` | Settings, Sound tab | the two helpers above | yes | `open_main_menu(app, "settings", false)` and `open_settings_tab(app, "sound")` |
| `tests/integration/audio.rs:31-35` | the quit question, only to make menu cues | `Down`, `Up`, `q`, `Left`, `Enter` | no — a sound test | kept |

### Interface tests of `crates/tui`

One helper, `crates/tui/src/test_support/menu.rs`, gives the harness `focus_menu_entry(id)`, `open_menu_entry(id)`, `open_settings_tab(id)` and `start_first_game()`: it finds the entry in `MenuItem::ALL` filtered by `offered(has_saved_game)` or in `Tab::ALL`, presses the keys that `move_keys`/`tab_keys` (shared with `Headless::open_action`) return, checks that the focus arrived, and **panics when it did not** — never falling back to the first row.

| Where | Reaches | How | Silent break | Now |
|---|---|---|---|---|
| `screens/settings/tests.rs:92-107` | index of Settings | scanned the drawn focus mark, `unwrap_or_default()` | yes — a miss silently became row 0 | removed: `open_menu_entry("settings")` |
| `screens/settings/tests.rs:415-423` | Settings, then `Esc` | `Down` × `settings_menu_index()` | yes | `open_menu_entry("settings")`, then `Esc` |
| `screens/stats/tests/support.rs:14`, `70-78` | Statistics screen | `Down` × `STATISTICS_ITEM` (2), `Enter` | yes — a literal index; used by `zone.rs:12`, `screen.rs:46,84`, `render.rs:67` | `open_menu_entry("stats")`, the constant and the inline loops gone |
| `screens/main_menu/tests.rs:32-35` | New game from seed | `Down`, `Enter` | yes | `open_menu_entry("new_game_from_seed")` |
| `screens/main_menu/tests.rs:37-42` | seed field of the first game | `Down`, `Enter`, `Enter`, `Enter` | yes | the same entry, then two `Enter` for the picker and the seed page |
| `screens/main_menu/seed_flow_tests.rs:66` | same helper, a copy | `Down`, `Enter` | yes | `open_menu_entry("new_game_from_seed")`, one definition |
| `screens/main_menu/seed_history_flow_tests.rs:62` | seed options of a game | `Down`, `Enter`, `Enter` | yes | `open_menu_entry("new_game_from_seed")`, then `Enter` |
| `app/tests.rs:39-47` | any entry by label | text scan, `Down` ×8, gave up silently | yes — used at `:52`, `:154` and others | removed: `focus_menu_entry(id)` / `open_menu_entry(id)` |
| `app/tests.rs:229-236`, `249-256` | seed field of the first game | `Down`, `Enter`, `Enter`, `Enter` | yes | kept as keys: these tests type into the seed field, reached by `open_menu_entry` |
| `app/quit_tests.rs:17-21`, `23-28` | board; entries by label | `Enter` ×2; text scan | yes | `start_first_game()` (also used by `deals_tests`, `dock_tests`, `effect_tests`); `open_menu_entry(id)` |
| `app/path_tests.rs:12-22` | any entry by label | text scan, `Down` ×12 | yes | removed: `open_menu_entry(id)`, which follows the saved game the test creates |
| `app/display_tests.rs:206-215`, `274` | Settings, then a row | text scan, `Down` ×16 | yes | `open_menu_entry("settings")`, then `open_settings_tab("screen")`; the row walk stays |
| `app/listen_tests.rs:64`, `app/win_tests.rs:266` | settings rows | `Down` in a loop | rows, not entries | kept: the settings screen is reached by `Effect::Goto`, not by keys, and the rows are not entries |
| `glyphs/wgl4/tests.rs:121-126`, `141-149` | Settings (`Down` ×4); Achievements (`Down` ×3) | literals | yes | `open_menu_entry("settings")`, `open_menu_entry("achievements")` |
| `widgets/overlay/tab_focus_tests.rs:304` | Settings | `Down` ×4 | yes | `open_menu_entry("settings")` |
| `layout/scale_tests.rs:300` | Settings, Interface size | text scan, then `Tab` ×2 | yes | `open_settings_tab("screen")` |
| `accessibility_tests.rs:105-124` | entries by position and by label | `Down` loops over the drawn rows | partly — the text, not a copy | removed the label table: the walk is compared with `MenuItem::ALL` filtered by `offered`, and `check_menu_outcome` matches the whole `MenuItem` enum |
| `accessibility_tests.rs:275-281` | the five tabs | `for tab in [Popular, Cards, Screen, Sound, Gameplay]` | yes — a copy of `Tab::ALL` | `for tab in Tab::ALL` |
| `screens/settings/tests/list_stays.rs:112` | the tabs of the list test | `switch_to_tab` gave up after five `Tab` presses | yes — it stayed on the Screen tab behind the graphics check and still passed | `open_settings_tab`, with the dialog answered; the test now fails when a tab is not reached |

### Tests about navigation itself, which keep their keys

- `screens/main_menu/tests.rs:44-95` `every_item_is_reached_by_keyboard` walks the whole list one `Down` per entry: it is the acceptance test of the arrow keys, and it now asserts that the walk visits exactly the entries `MenuItem::ALL` offers and that one more `Down` leaves the list.
- `screens/main_menu/tests.rs` `every_item_is_reached_by_mouse`, `banner_tests.rs`, `focus_tests.rs`, `language_tests.rs`: the edges of the list and the selector.
- `widgets/menu_list.rs` unit tests: wrapping of `Up`/`Down` and `Tab`/`Shift`+`Tab`.
- `screens/settings/tests/tabs.rs`: `next()` and `previous()` wrap; `screens/settings/tests/focus.rs`: `Up`/`Down` inside a tab; `screens/settings/tests/list_stays.rs`: `Tab` still walks every tab.
- the navigation of the board and of the game picker (`screens/board/**`, `screens/game_select/**`).

No test asserted only a key count, so none was removed. The one place that had stopped testing anything — `list_stays`, which gave up on a blocked tab switch without failing — is fixed rather than removed, and its dialog is answered with `Enter`.
