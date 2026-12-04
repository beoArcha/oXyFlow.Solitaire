# Test Review: Architecture, E2E and Integration Suites (P7-53)

Status: analysis only at commit `e301feb` on `main` (no `cargo` run, no test or code changed). Decision T-58. Measured timings and runtime flakiness are deferred to P7-54.

## Result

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

## Suite 1: `tests/architecture` (16 table rows, 16 `#[test]`)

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

## Suite 2: `tests/e2e` (6 table rows, 6 `#[test]`)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `version_prints_the_version_and_exits_zero` | `tests/e2e/main.rs:25` | 0.02 / 0.04 | `--version` failing or mismatching `OXYSOL_VERSION` or `metadata.toml` major.minor | improve | Fail instead of returning silently when `tempdir()` fails, and clear `LC_ALL`, `LC_MESSAGES`, and `LANG` in `run_oxysol`. |
| `version_prints_the_copyright_and_the_licence_on_a_second_line` | `tests/e2e/main.rs:47` | 0.02 / 0.03 | `--version` omitting the second legal line with author and license | improve | Fail on `tempdir()` error instead of returning silently; combining its assertions into the first `--version` test would also save one child-process spawn. |
| `help_prints_the_options_and_exits_zero` | `tests/e2e/main.rs:79` | 0.05 / 0.07 | `--help` or `-h` failing or dropping `--seed`, `-h`, or `-fs` | improve | Fail on `tempdir()` error and also assert `--ascii`, `--colors`, `--priority`, and `--new-window` in help output. |
| `an_unknown_argument_exits_with_two` | `tests/e2e/main.rs:104` | 0.02 / 0.04 | Unknown flag returning wrong exit code or omitting `--help` on stderr | improve | Fail on `tempdir()` error and also check invalid flag values (`--seed abc`, `--colors 8`) exit with code 2. |
| `default_build_rejects_dev_bridge_and_hides_it_from_help` | `tests/e2e/main.rs:120` | 0.07 / 0.10 | Default build accepting `--dev-bridge`/`--dev-log` or listing them in `--help` | improve | Fail on `tempdir()` error; otherwise catches a real release-binary boundary (T-42) that unit tests in `src/cli.rs` cannot prove on the executable. |
| `a_panic_leaves_a_log_record_and_a_failing_exit_code` | `tests/e2e/main.rs:140` | 0.03 / 0.05 | Panic hook failing to log `oxysol::critical`, name `oxysol.log` on stderr, or exit non-zero | improve | Fail on `tempdir()` error; otherwise high value as the sole child-process test of the real panic hook. |

## Suite 3: `tests/integration` (48 table rows, 48 `#[test]`)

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

## Suite 4: `crates/core/tests` (32 table rows, 32 `#[test]`)

| Test | File and line | Time s (1t / 4t) | Fault it catches | Verdict | Reason |
|---|---|---|---|---|---|
| `every_curated_seed_is_winnable_and_replays` | `crates/core/tests/curated_seeds.rs:26` | ignored | Curated table seed failing solver proof within 40x budget or failing replay to win (ignored) | improve | Fix the stale "210 deals" comment and ignore message to 225 (15 variants x 5 levels x 3 seeds); drop `PROOF_BUDGET_FACTOR` once T-60 regenerates the table. |
| `play_two_hundred_seeds_by_hints_only` | `crates/core/tests/hint_perf.rs:57` | ignored | `Game::hint()` returning an illegal move across 3,000 deals, plus manual hint benchmark (ignored) | keep | Serves as the manual T-48 and P6-11 benchmark; `#[ignore]` keeps it out of CI while asserting legality on every move it plays. |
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

## Ignored and Slow Tests

Inspection of `.github/workflows/{pr,main,release,site}.yml` and `xtask/src/check.rs` shows that no automated workflow or `xtask` gate passes `--ignored` or `--release` to `cargo test`:

- `cargo xtask check --quick` (`xtask/src/check.rs:95-99`) runs `cargo test --workspace --features xtask/art --tests` plus `dev-bridge` tests.
- `cargo xtask check --pr <base>` (`pr.yml:45,76`, `xtask/src/check.rs:176-197`) runs `architecture` and `e2e`, plus per-affected-package tests (for `oxysol-core`: `cargo test -p oxysol-core --tests`).
- `cargo xtask check` (`main.yml:27,42`, `release.yml:51`) runs `cargo test --workspace --features xtask/art` plus `dev-bridge` tests and `sync-metadata --check`.

| Target | Who runs it and when | What is lost when nobody runs it |
|---|---|---|
| `crates/core/tests/curated_seeds.rs` (`#[ignore]`) | Manual only (`cargo test -p oxysol-core --release --test curated_seeds -- --ignored`). | A rule, deal, or solver change that makes one of the 225 curated deals unsolvable or breaks replay goes undetected in CI; `PROOF_BUDGET_FACTOR = 40` already hides that Klondike draw 3 seed 22 needs 33x the default budget (`curated_seeds.rs:9-11`), and the comment still says 210 deals instead of 225. |
| `crates/core/tests/solver_perf.rs` (`#[ignore]`) | Manual only during solver cards (T-29, T-41, T-45, T-52, T-60). | Regressions in Unknown share, node counts, or release-mode speed across seeds 0-49 of all 15 variants, plus replay checks on seeds outside unit tests; the target prints a table and has no automated threshold assertion. |
| `crates/core/tests/hint_perf.rs` (`#[ignore]`) | Manual only during hint cards (T-48, P6-11). | Drops in hint win rate, rises in hint loops, or illegal hints across seeds 0-199 of all 15 variants; prints a table with no automated quality threshold beyond move legality. |
| `crates/core/tests/playout.rs` (not ignored) | Runs automatically in `check --quick`, `main.yml`, `release.yml`, and any PR touching `oxysol-core` or `All`. | Nothing is skipped today, though it plays 15 variants x 50 seeds x up to 200 steps in dev profile (`oxysol-core` lib is `opt-level = 2` via `Cargo.toml:89-90`, while the test crate itself is unoptimized). Its actual runtime is unmeasured and goes to P7-54. |
| `tests/integration/audio.rs:292` (`#[ignore]`) | Manual only on a machine with a sound output device. | Real `cpal` hardware playback stays verified only by hand (U-03) because headless CI runners lack an audio device. |

## Chance Failures and What Only a Run Can Decide (P7-54)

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

## Gaps Ordered by Harm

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

## Rules for the Later Review of Unit Tests

Apply these rules from a test's text without guessing intent:

1. Keep if the test asserts a distinct player-visible rule, invariant, error variant, boundary value, or regression that no other test asserts.
2. Remove only when another named test that runs in `cargo xtask check --quick` makes the same or stricter assertion on the same code path; record both test names and line numbers, and verify by breaking the code once in the cleanup PR.
3. Merge when two or more tests in the same module share identical setup and test adjacent inputs of one pure function or one widget state; combine into one table-driven loop with the case name in the assertion message.
4. Shrink a combinatorial test when it multiplies orthogonal axes (such as `ThemeId::ALL` x `ColorVision::ALL` x `Locale::offered()` x sizes) where the production code does not branch on the pair; test each axis independently unless the code inspects both together.
5. Fix or remove any test that has a silent early return (`else { return; }` without a prior assertion), makes zero assertions and does not say in its name that it only guards against a panic (such as `println` dump helpers like `test_print_logos_for_reviewer` in `crates/tui/src/widgets/logo.rs:61`), or never asserts the condition named in its function title.
6. Move a test when an integration test only exercises one crate's pure logic with no cross-crate seam, or when a unit test duplicates a full cross-crate integration scenario.
7. Never remove or narrow a test for speed alone before P7-54 measures its runtime and confirms another test catches the same fault.

## Proposed Scope for P8-22 (Ordered by Value, One PR per Suite)

1. PR 1 (`tests/integration`): fix silent early returns in `sqlite_storage.rs:324,394`, add corrupt-row (`settings` and `games`), failed-migration rollback, saved-game/settings migration survival, orphan `saved_game`, and `.corrupt`-exists tests, fix `autosave.rs:366` to test invalid/low-contrast `theme.toml` alerts, add `App` + `ThreadSolver` + `SqliteStorage` proof-recording test, move `audio.rs:26` into `sqlite_storage.rs`, merge `audio.rs:84`, `audio.rs:280`, and `guide_setting.rs:41`, remove `guide_setting.rs:23`, and delete `guide_setting.rs` (also update stale doc comments in `migration.rs:1` and `autosave.rs`).
2. PR 2 (`crates/core/tests`): pin the 4 missing Yukon golden deals (including Australian Patience) with a `Variant::ALL` check, fix `flows/tripeaks.rs:22` to assert parent uncovering and re-covering, extend `flows/record.rs` to pin `Move::Remove` and `PileRef::{Cell, Waste, Pyramid}`, extend `playout.rs:141` for non-default `GameOptions` and `forced_finish()`, fix the stale "210 deals" count in `curated_seeds.rs`, and remove the 5 proven duplicates (`playout.rs:150`, `flows/golf.rs:48`, `flows/stock.rs:85`, `flows/stock.rs:110`, `flows/tripeaks.rs:63`).
3. PR 3 (`tests/architecture`): switch `tui_dependencies_contain_no_disallowed_crates` to an allowlist, check `core` dev/build deps, add `xtask` (`oxysol-audio` without `device`), `crates/tui/src` non-test purity/color/session, and root default-feature checks, and harden pattern checks against `print`/`eprint`, grouped `std::{...}` imports, and `pub use games`.
4. PR 4 (`tests/e2e`): remove the 6 silent `tempdir()` early returns, clear host locale env vars in `run_oxysol`, expand `--help` and invalid-value checks, and add the binary tests for an unwritable `OXYSOL_HOME` (exit 1) and for portable mode (leaving the interactive `TestBackend` harness to P7-01 in phase 9).
---

# Test Time Measurement and Analysis (P7-54)

Status: measurements at commit `70fb31d` on `main` (decision T-58). Part 1 records plain measurements; reasons and proposals follow in parts 2 and 3.

## Measurement Conditions and Commands

- **Hardware and OS:** 4-core / 4-thread x86-64 desktop CPU (3.50 GHz), 16 GB RAM, NVMe SSD, Windows 10 64-bit.
- **Toolchain and profiles:** `rustc 1.99.1`, `cargo 1.99.1`, default MSVC `link.exe`; `dev`/`test` profile with `[profile.dev.package.oxysol-core] opt-level = 2` and `[profile.dev.package.oxysol-music] opt-level = 2` (`Cargo.toml:89-93`); default test harness threads = 4.
- **Isolation:** dedicated `CARGO_TARGET_DIR` inside the worktree; one command run at a time, nothing beside it; `RUSTC_BOOTSTRAP=1` set only when invoking already-built test binaries with `-Z unstable-options --report-time` (never when invoking `cargo`). `check --quick` recorded `-dirty` solely because the untracked target directory sat in the worktree (no tracked file was changed).
- **Commands:** cold/incremental builds via `cargo test --workspace --features xtask/art --tests --no-run --timings` and `cargo test -p oxysol -p oxysol-tui --features oxysol/dev-bridge --tests --no-run --timings`; link times via `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` wrapping `link.exe` during a full `--tests --no-run` build; gate times via `cargo xtask check --quick`; per-test times via 3 default-thread runs and 1 `--test-threads=1` run of each built binary; CI times from the last 10 successful runs via `gh run view --json jobs`.

## Build, Link, and `check --quick` Times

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

## Test Binaries (Compile, Link, and Run)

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

## CI Timings (Last 10 Successful Runs)

| Workflow | Job | Job s med (min–max) | Steps > 5 s: median (min–max), runs |
|---|---|---:|---|
| `main.yml` | `check (ubuntu-latest)` | 315.0 (266–400) | `Full check` 257.0 (202–332), `Test without audio` 27.5 (23–33), `rust-cache` 13.5 (12–17), `ALSA` 10.0 (5–25) |
| `main.yml` | `check (windows-latest)` | 415.5 (303–523) | `Full check` 361.5 (267–455), `rust-cache` 27.5 (25–50), `checkout` 7.0 (5–16) |
| `main.yml` | `check-macos` | 347.0 (170–419) | `Full check` 320.5 (151–385), `rust-cache` 18.0 (10–24) |
| `pr.yml` | `check` (ubuntu, 9 code + 1 docs) | 358.5 (32–423) | `Check PR` 284.0 (0–339), `Test without audio` 30.0 (20–37, n=9), `Detect docs-only` 24.0 (18–25), `rust-cache` 6.0 (5–18, n=9) |
| `pr.yml` | `check-windows` (9 code + 1 docs) | 492.5 (51–625) | `Check PR` 435.0 (1–564), `Detect docs-only` 38.0 (30–44), `checkout` 7.0 (5–12), `rust-cache` 6.0 (4–7, n=9) |

## Slowest 50 Tests (Ordered by One-Thread Time)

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

## Sum per Module (One Thread)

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

