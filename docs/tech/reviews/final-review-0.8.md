# Final review of 0.8 (P8-02)

The whole project was read against the requirements before the stable 0.8 release: code, contracts, exceptions, tests, the comfort of the interface and
the solver. The review started on 2026-12-26 at `48c83195`. Its verdict: **no blocker**. What it found for this release is repaired; the rest has cards in phase 10.

- [Requirements](#requirements)
- [The solver: verdicts, time and memory](#the-solver-verdicts-time-and-memory)
- [What the review changed](#what-the-review-changed)
- [Known limitations](#known-limitations)
- [What no automatic test covers](#what-no-automatic-test-covers)
- [Exceptions to the rules](#exceptions-to-the-rules)

## Requirements

"Met" means that the code and a test that can fail were both found. Paths under `crates/tui/src` are shortened.

| Requirement | State | Evidence |
|---|---|---|
| Names, version, licence from `metadata.toml` | met | `sync-metadata --check` (part of `check`); `tests/e2e/main.rs` `j_per_03_version_prints_…` |
| Windows 10/11, Linux, macOS (R-06) | met | `.github/workflows/release.yml` runs the full check on all three before publishing; terminal matrix U-03 by the owner on Windows and Linux. This review ran on Windows only |
| Colour depth and Unicode detected, with fallback | met | `crates/tui/src/caps.rs` `table_detection_cases`; `theme/tests.rs`; `tests/e2e/cli.rs` `j_per_03_ascii_and_16_colors_…` |
| Terminal restored at a normal exit and after an error | met | `terminal/tests.rs` `a_normal_exit_restores_the_terminal_once`, `an_error_exit_restores_the_terminal_once` |
| Terminal restored and message shown after a panic | met | `tests/e2e/failures.rs` `j_trm_01_a_panic_in_game_mode_leaves_the_message_after_one_restore` |
| Keyboard alone plays everything; mouse selects, moves, drags (R-05) | met | `crates/tui/src/accessibility_tests.rs`; `accessibility_tests/mouse_ways.rs`; `tests/e2e/board_moves.rs` `j_brd_02_a_card_is_dragged_to_its_target` |
| The font is the player's; Font, Unicode, ASCII (D-06, T-16) | met | `src/console/face_tests.rs`; `app/card_font_tests.rs`; `tests/e2e/settings.rs` |
| Smallest grid 100×30 with a notice (T-11), scaling (T-13) | met | `widgets/too_small.rs` `the_limit_is_100_by_30`; `tests/e2e/size_notice.rs` (4 journeys) |
| 52-card styles, fronts and backs chosen apart (R-02, R-13) | met | `card_style/tests.rs`; `screens/settings/tests/styles.rs`; `widgets/card/tests/{styles,back}.rs` |
| Rules of all 23 games in 10 families (R-11 for Pyramid) | met | pinned deals with accepted and refused moves for every variant, `tests/e2e/deals.rs`; journeys in `tests/e2e/<family>.rs`; random games `crates/core/tests/playout/` |
| Rule options | met | `tests/e2e/deals.rs` `a_rule_option_alone_decides_the_moves_of_its_pinned_deals`; `playout/options.rs` |
| Undo, redo, restart | met | `crates/core/src/session/tests.rs`; `tests/e2e/board_undo_hints.rs` |
| Same seed gives the same deal; seed shown, typed, `--seed`, replayed (R-18) | met | `crates/core/tests/flows/golden.rs` `every_variant_deal_is_pinned`; `tests/e2e/seed_flow.rs`; `tests/e2e/cli.rs` |
| SQLite: save, resume, damaged save, damaged file, migration 1 to 9 (R-19) | met | `tests/e2e/persistence.rs`; `tests/integration/{autosave,migration,sqlite_storage}.rs` |
| Portable copy keeps its data beside the program (R-21) | met | `tests/e2e/persistence.rs`, `tests/e2e/main.rs`. That nothing is written elsewhere is not asserted |
| Full screen Auto/On/Off and flags (R-22) | met | `settings/full_screen.rs`; `app/display_tests.rs`. The system calls themselves have no test |
| Text only from locale files, 16 languages, fallback to en-US (R-01, T-36) | met | `i18n/tests.rs`; `i18n/fallback_tests.rs` |
| Colours only from theme tokens; contrast | met | architecture test `no_raw_colors_outside_theme_in_tui`; `theme/resolve_tests.rs`; `theme/tests.rs` (7:1 in low vision) |
| Accessibility: focus and selection without colour, messages as text | met | `accessibility_tests/board.rs`; `accessibility_tests/focus.rs`; every rule in `docs/tech/accessibility-audit.md` |
| Sound from MIDI; silent without a device and over SSH (R-04, T-17) | met | `tests/integration/audio.rs`; `tests/integration/audio/device_tests.rs`; `tests/e2e/settings_sound.rs` |
| Log files with a limit, no user folder in them (T-24, T-96) | met | `src/logging.rs`; `tests/e2e/main.rs` |
| Errors: message, exit codes 0, 1, 2; illegal move never logged | met | `tests/e2e/{cli,main}.rs`; `src/error.rs` tests; no `error!` for a `MoveError` exists |
| Solver never blocks and can be stopped | met | `crates/core/tests/solver_stop.rs`; `tests/e2e/board_solver.rs`; times and memory below |
| Lints, architecture tests, four kinds of tests | met | `cargo xtask check` passed; `tests/architecture/` |
| Release targets and licences (T-25, T-31) | met by reading | `release.yml` builds seven targets; `xtask/src/release/licenses.rs`. No package was built or installed here |

Architecture boundaries: `tests/architecture/rules.rs` agrees with every `Cargo.toml` and with `AGENTS.md`, and there is no module cycle.

## The solver: verdicts, time and memory

Measured on 2026-12-26 at `6792b7ff`, release build, four-core Windows PC, 50 deals for each variant at its default budget. Shares are per cent of the deals, times are milliseconds.
Repeat with the command at the top of `crates/core/tests/solver_perf.rs`.

| Variant | Budget (nodes) | Winnable | Unwinnable | Unknown | Average | Slowest | Average nodes |
|---|---|---|---|---|---|---|---|
| Canfield | 400,000 | 70 | 12 | 18 | 212.4 | 1102.4 | 97,975 |
| FreeCell(Classic) | 100,000 | 98 | 0 | 2 | 12.2 | 229.7 | 6,497 |
| FreeCell(BakersGame) | 100,000 | 70 | 30 | 0 | 8.3 | 45.4 | 3,737 |
| FreeCell(EightOff) | 100,000 | 100 | 0 | 0 | 1.2 | 8.3 | 473 |
| FreeCell(SeahavenTowers) | 100,000 | 80 | 18 | 2 | 19.6 | 416.1 | 5,422 |
| Golf | 1,600,000 | 56 | 44 | 0 | 79.5 | 374.5 | 251,525 |
| Klondike(One) | 100,000 | 92 | 2 | 6 | 22.4 | 272.3 | 10,661 |
| Klondike(Three) | 100,000 | 82 | 6 | 12 | 38.3 | 305.7 | 16,325 |
| Pyramid(Relaxed) | 500,000 | 74 | 22 | 4 | 25.0 | 388.1 | 34,535 |
| Pyramid(Classic) | 500,000 | 8 | 92 | 0 | 44.9 | 267.3 | 51,330 |
| Scorpion(Classic) | 400,000 | 12 | 78 | 10 | 208.9 | 1532.2 | 58,461 |
| Scorpion(Wasp) | 100,000 | 82 | 18 | 0 | 8.6 | 187.5 | 2,980 |
| Scorpion(ThreeBlindMice) | 400,000 | 16 | 66 | 18 | 598.7 | 2922.5 | 116,398 |
| Spider(One) | 60,000 | 94 | 0 | 6 | 34.7 | 518.3 | 6,729 |
| Spider(Two) | 1,000,000 | 100 | 0 | 0 | 71.7 | 870.8 | 42,123 |
| Spider(Four) | 1,000,000 | 98 | 0 | 2 | 403.6 | 1190.3 | 238,449 |
| TriPeaks | 600,000 | 94 | 6 | 0 | 9.4 | 127.4 | 16,931 |
| Yukon(Classic) | 100,000 | 72 | 2 | 26 | 123.6 | 530.3 | 31,593 |
| Yukon(Russian) | 100,000 | 6 | 94 | 0 | 5.8 | 148.4 | 1,171 |
| Yukon(Alaska) | 100,000 | 84 | 10 | 6 | 66.4 | 523.6 | 16,451 |
| Yukon(Moosehide) | 100,000 | 100 | 0 | 0 | 2.6 | 50.5 | 903 |
| Yukon(Australian) | 300,000 | 28 | 40 | 32 | 537.2 | 1402.1 | 140,920 |

- **Time:** the slowest deal took 2.9 s (Three Blind Mice), every other variant stayed under 1.6 s. Times are reported, not asserted.
- **Memory:** `solver_memory` passes. The worst pair of lanes needs 31.64 MiB by the formula and 30.50 MiB measured; the limit is 32 MiB (T-70).
- **Verdicts:** every curated deal is solved and its moves win on the engine (`curated_seeds`, run in full with `--ignored`). Known winnable and unwinnable deals and their node counts are pinned
  in `crates/core/src/solver/tests/api.rs`, so a verdict that turned round fails a test.

## What the review changed

- The settings: seven tabs with Popular in the middle, defaults in one place, saved at once, a mark and a reset for each row, one reset for all.
- No saved game and no card is given up without a question; a panic leaves a message that can be read; the screen keeps its place after a change of size.
- An upgrade keeps what the player heard and saw before; `--ascii` works also with saved settings.
- For phase 10: a save of a newer version stays safe (O-228), the comfort cards O-213 to O-226 and O-259 to O-264, the clean-up in O-201 and O-204.

## Known limitations

- Tried by hand only on Windows and Linux. macOS, SSH and PuTTY were not at hand (U-03); on macOS the automatic tests and the installer check ran.
- No support for screen readers at the level of a graphical program.
- Sound level by mouse in steps of 5 %; under the size notice only the keyboard asks to quit; auto-finish still plays a move every
  400 ms with Reduced motion.
- At 16 colours an own `theme.toml` is not checked for contrast, and coloured suits on light cards stay below 7:1 in low vision.
- `NO_COLOR` is not handled (an assumed default of `decisions.md`).
- Card pictures need the font `oXySol Mono`, which the player installs; the game switches full screen, window size and font only in the
  classic Windows console.
- The static (`musl`) Linux archives have no sound; sound is off over SSH.
- The packages for Windows and macOS are not signed, so SmartScreen and Gatekeeper warn.
- A copied seed through the terminal (OSC 52) cannot be confirmed by the game.
- A process ended from outside (`SIGTERM`, `kill`) does not restore the terminal; there is no signal handling.
- La Belle Lucie has no solver, so no winnable check, best move or curated deals; curated deals exist only for the default rules.
- FreeCell deals do not follow the numbers of Microsoft FreeCell.
- Going back to an older version is safe only while no variant was added (O-228).
- In the classic Windows console on a small screen a large font can leave too few cells; the notice names Ctrl+Minus (O-282).

## What no automatic test covers

- Real terminals: the tests use a cell buffer. The matrix U-03, filled in by the owner, is the evidence for Windows and Linux.
- The Windows calls for full screen, window size and font, and `setpriority` on Unix, are tested up to the trait.
- Portable mode: the tests show that the files are beside the program, not that the user's folders stay empty.
- Real sound output: the test for a real device is ignored in automatic runs.

## Exceptions to the rules

Every `#[allow]` and `#[expect]` was turned into `#[expect]` in a copy and Clippy was run: all but one are needed, and that one is removed. Each `unsafe` block was read against its call and holds.
All entries of `lint-exceptions.toml` are still needed; O-193 removes those of the solver. The list in `.codacy.yml` now names files and calls instead of lines.
