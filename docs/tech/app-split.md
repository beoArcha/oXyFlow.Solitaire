# Splitting the application out of `oxysol-tui` — analysis

Analysis for card O-203 (commit `945c88a64`, 2027-01-02). No `cargo` command was run during this analysis; all line counts, dependency edges and code boundaries come from direct inspection of the repository, and build times are left to be measured with the protocol in [section 3](#3-build-time-impact-and-measurement-protocol).

## Abstract

`oxysol-tui` has grown from about 110 000 lines (51 000 outside tests) on 2026-12-18 to **161 586 physical lines** (**69 463** outside tests, **58 584** non-blank/non-comment production lines) — more than twice `oxysol-core` and half of the entire repository. That size is not primarily caused by hidden application logic: `screens/` (58 315 lines), `widgets/` (31 847), `celebration/` ASCII/Unicode animation frames (~6 600), `theme/` palettes (~5 600), `layout/` (~4 100), `headless/` (3 568), and UI test suites (4 489) account for roughly **72 % of the crate** and are genuinely interface and Ratatui code. Meanwhile, `app/` (24 036 total / 7 632 production) is deeply coupled to concrete Ratatui screens and modals: **6 993 of its 7 632 production lines (91.6 %)** touch `Screens`, `Modal`/`overlay`, `Theme`, `Glyphs`, `ratatui`, or `crossterm`.

Because `screens/` and `widgets/` depend on `settings`, `storage`, `solver`, `events`, `audio`, `effect`, and `view`, while `app/` depends on `screens/` and `widgets/`, a single `oxysol-app` crate cannot hold both `App` and the service contracts without either creating a cycle, inventing a speculative 30+-method trait layer over all screens and modals, or undoing O-199 by exposing the crate's internal screen surface. Furthermore, Phase 12 (T-129) plans to compile to WebAssembly using a browser terminal backend for Ratatui (`app-web` and `app-tui`), which means **O-210 (done), O-211, and O-212 already unblock sharing `oxysol-tui` between native and browser builds without moving `App`**.

**Recommendation:** Do **not** split `App` out of `oxysol-tui` now. Complete O-211 and O-212 first, run the incremental build measurements in [section 3](#3-build-time-impact-and-measurement-protocol), and keep `oxysol-tui` unsplit for the 0.9 release. Only if Phase 12 later needs Ratatui-free adapter crates (in particular a Web Worker solver module) should the small Ratatui-free contracts and settings layer (~10 000 production lines) be extracted **below** `oxysol-tui`; and only if measurements show that UI compilation itself is the real bottleneck should an internal UI split (`widgets`/`theme`/`layout` vs `screens`/`app`) be evaluated.

## Contents

- [1. Top-level modules of `oxysol-tui`](#1-top-level-modules-of-oxysol-tui)
  - [Counting method and workspace context](#counting-method-and-workspace-context)
  - [Module inventory](#module-inventory)
  - [The mixed modules and where the line runs through them](#the-mixed-modules-and-where-the-line-runs-through-them)
- [2. Architectural options for `oxysol-app`](#2-architectural-options-for-oxysol-app)
  - [Option 1: `oxysol-app` above `oxysol-tui`](#option-1-oxysol-app-above-oxysol-tui)
  - [Option 2: `oxysol-app` below `oxysol-tui` holding `App`](#option-2-oxysol-app-below-oxysol-tui-holding-app)
  - [Option 3: Small Ratatui-free contracts crate below `oxysol-tui`](#option-3-small-ratatui-free-contracts-crate-below-oxysol-tui)
  - [Option 4: Do nothing beyond O-211 and O-212](#option-4-do-nothing-beyond-o-211-and-o-212)
  - [Comparison of options](#comparison-of-options)
  - [What makes a split fail: cycles, Ratatui and Crossterm leaks, and coupled tests](#what-makes-a-split-fail-cycles-ratatui-and-crossterm-leaks-and-coupled-tests)
  - [How each option serves Phase 12](#how-each-option-serves-phase-12)
- [3. Build-time impact and measurement protocol](#3-build-time-impact-and-measurement-protocol)
  - [Exact edits and commands to measure today's state](#exact-edits-and-commands-to-measure-todays-state)
  - [Measurement table (to be measured)](#measurement-table-to-be-measured)
  - [Reasoned expectation (estimate only)](#reasoned-expectation-estimate-only)
- [4. Pull request sequence and ordering with O-211 and O-212](#4-pull-request-sequence-and-ordering-with-o-211-and-o-212)
  - [Where O-211 and O-212 belong](#where-o-211-and-o-212-belong)
  - [Pull requests if Option 3 is chosen later](#pull-requests-if-option-3-is-chosen-later)
  - [Note on alternative split sequences](#note-on-alternative-split-sequences)
- [5. Recommendation, uncertainties, and open questions](#5-recommendation-uncertainties-and-open-questions)
  - [Recommendation](#recommendation)
  - [What is uncertain](#what-is-uncertain)
  - [Open questions for the owner](#open-questions-for-the-owner)

---

## 1. Top-level modules of `oxysol-tui`

### Counting method and workspace context

All counts below were collected on commit `945c88a64` (2027-01-02) using a static Python scan of every `.rs` file in the workspace:

- **Physical lines** count newline-delimited lines (`str.splitlines()`) in every `.rs` file, matching `wc -l` (the same convention behind O-203's 2026-12-18 estimate of ~110 000 total / ~51 000 outside tests).
- **Test vs production split** follows the exact path rule of `xtask/src/lint/mod.rs::is_test_path` (`tests.rs`, `*_tests.rs`, or any file under `tests/`, `*_tests/`, or `test_support/`), **plus** brace-matched extraction of inline `#[cfg(test)] mod <name> { ... }` blocks inside production files (68 inline test modules totalling 4 619 lines inside `crates/tui/src/`). Small `#[cfg(test)]` helper methods, imports, and fields inside production structs (122 short items across `crates/tui/src/`, e.g. `App::apply_calls` and `#[cfg(test)] pub(crate) fn` accessors in `app.rs`) stay in the production column.
- **Code LOC** (`xtask/src/lint/loc.rs` definition: non-blank, non-comment lines) is reported in the workspace summary for cross-checking against `xtask lint`.
- **`#[cfg(feature = "dev")]` modules** (`click_targets`, `headless`, `trace`, and `test_doubles` which is `#[cfg(any(test, feature = "dev"))]`) are counted as production lines inside their module row and grouped under **Dev / Test** or **Terminal** according to their role.

Workspace size comparison on commit `945c88a64`:

| Package / area | Total physical lines | Production physical | Test physical | Production code LOC | Share of workspace total |
|---|---:|---:|---:|---:|---:|
| `oxysol-tui` (`crates/tui/`) | **161 586** | **69 463** | **92 123** | **58 584** | **51.3 %** |
| `oxysol-core` (`crates/core/`) | 60 527 | 26 910 | 33 617 | 21 725 | 19.2 % |
| Workspace `tests/` | 24 774 | 0 | 24 774 | 0 | 7.9 % |
| `xtask` (`xtask/`) | 22 085 | 12 164 | 9 921 | 10 649 | 7.0 % |
| `oxysol` (`src/`) | 20 069 | 10 693 | 9 376 | 8 877 | 6.4 % |
| `oxysol-audio` (`crates/audio/`) | 10 082 | 4 082 | 6 000 | 3 521 | 3.2 % |
| `oxysol-mst` (`crates/mst/`) | 5 939 | 3 810 | 2 129 | 3 437 | 1.9 % |
| `oxysol-mcp` (`dev/mcp-server/`) | 4 909 | 2 638 | 2 271 | 2 223 | 1.6 % |
| `oxysol-music` (`crates/music/`) | 3 534 | 1 718 | 1 816 | 1 434 | 1.1 % |
| `oxysol-snapshot` (`dev/snapshot/`) | 1 190 | 822 | 368 | 694 | 0.4 % |
| **Workspace total** | **314 695** | **132 300** | **182 395** | **111 144** | **100.0 %** |

`oxysol-tui` is larger than all other product crates combined (`oxysol-core` + `oxysol` + `oxysol-audio` + `oxysol-music` = 94 212 total / 43 403 production).

### Module inventory

Every top-level module declared in `crates/tui/src/lib.rs` (39 `mod` declarations plus `lib.rs` itself, followed by the build script files outside `src/`). Dependencies reflect **production code only** (`crate::` intra-crate imports and external/std crates). Abbreviations: `core` = `oxysol_core`, `ct` = `ratatui::crossterm`, `rat` = `ratatui` (non-crossterm), `embed` = `include_str!` / `include!(OUT_DIR)`.

| Module (`crates/tui/src/`) | Visibility / cfg | Total lines | Prod lines | Test lines | External / std deps (prod) | Intra-crate deps (prod) | Belongs to |
|---|---|---:|---:|---:|---|---|---|
| `action` | private | 578 | 578 | 0 | — | — | Application |
| `announce` | private | 125 | 103 | 22 | `core` | `i18n`, `layout` | Mixed |
| `app` | private | 24 036 | 7 632 | 16 404 | `core`, `ct`, `rat`, `serde`, `std::time`, `thiserror`, `tracing` | 27 modules (all layers below) | Mixed |
| `audio` | `pub mod` | 1 086 | 999 | 87 | `serde`, `std::time` | `celebration`, `clock` | Application |
| `board_entries` | private | 618 | 618 | 0 | `core` | `action` | Application |
| `caps` | `pub mod` | 240 | 82 | 158 | — | — | Application |
| `card_style` | private | 1 732 | 859 | 873 | `core`, `embed`, `serde`, `thiserror`, `toml`, `tracing` | `glyph_mode`, `settings`, `theme`, `wgl4` | Terminal |
| `celebration` | private | 7 073 | 5 281 | 1 792 | `rat`, `serde`, `std::time` | `clock`, `theme` | Mixed |
| `click_targets` | `dev` | 195 | 131 | 64 | `rat`, `serde` | `mouse` | Terminal |
| `clipboard` | private | 210 | 132 | 78 | `core`, `std::io`, `thiserror` | — | Application |
| `clock` | private | 346 | 238 | 108 | `std::time` | — | Application |
| `console` | private | 118 | 95 | 23 | — | `settings` | Application |
| `dialog` | private | 53 | 53 | 0 | — | — | Application |
| `effect` | private | 159 | 138 | 21 | `core` | `action`, `dialog`, `settings`, `storage` | Application |
| `events` | private | 1 028 | 542 | 486 | `core`, `std::time`, `tracing` | `clock`, `glyphs`, `i18n`, `storage` | Mixed |
| `export` | private | 96 | 71 | 25 | `core`, `serde`, `std::io`, `thiserror` | — | Application |
| `game_ui` | private | 1 522 | 1 101 | 421 | `core` | `action`, `i18n`, `layout`, `settings` | Mixed |
| `glyph_mode` | private | 12 | 12 | 0 | `serde` | — | Application |
| `glyphs` | private | 585 | 300 | 285 | `core`, `rat` | `card_style`, `glyph_mode`, `solver`, `theme`, `wgl4` | Terminal |
| `headless` | `dev` | 3 568 | 1 272 | 2 296 | `core`, `ct`, `rat`, `serde`, `std::io`, `thiserror` | `app`, `screens`, `widgets`, `terminal`, `test_doubles`, +13 | Dev / Test |
| `i18n` | `pub mod` | 1 782 | 948 | 834 | `embed`, `serde`, `thiserror`, `toml`, `tracing` | — | Application |
| `input` | private | 1 270 | 515 | 755 | `ct` | `action`, `i18n` | Mixed |
| `layout` | private | 4 712 | 2 418 | 2 294 | `core`, `rat`, `serde` | — | Mixed |
| `lib` (`lib.rs`) | crate root | 109 | 109 | 0 | `ct` (re-export) | re-exports from `app`, `terminal`, `screens`, `widgets`, etc. | Mixed |
| `mouse` | private | 123 | 48 | 75 | `ct`, `rat` | `action` | Terminal |
| `screens` | private | 58 315 | 19 892 | 38 423 | `core`, `ct`, `rat`, `std::time`, `thiserror`, `tracing` | 29 modules (everything below `app`) | Mixed |
| `settings` | `pub mod` | 5 712 | 2 860 | 2 852 | `core`, `serde` | `action`, `audio`, `caps`, `celebration`, `clock`, `export`, `glyph_mode`, `i18n`, `layout`, `theme` | Mixed |
| `solver` | private | 470 | 285 | 185 | `core`, `serde` | — | Application |
| `storage` | private | 1 409 | 839 | 570 | `core`, `serde`, `std::io`, `thiserror` | `settings`, `solver` | Application |
| `terminal` | private | 480 | 231 | 249 | `ct`, `rat`, `std::io`, `std::time`, `thiserror`, `tracing` | `app`, `clock`, `input` | Mixed |
| `test_doubles` | `test \| dev` | 325 | 325 | 0 | `core`, `std::time` | `audio`, `clipboard`, `export`, `settings`, `solver`, `storage` | Dev / Test |
| `text` | private | 282 | 177 | 105 | `rat` | — | Terminal |
| `theme` | `pub mod` | 6 058 | 3 755 | 2 303 | `core`, `embed`, `rat`, `serde`, `thiserror`, `toml`, `tracing` | `caps` | Mixed |
| `trace` | `dev` | 182 | 182 | 0 | `rat`, `serde` | `text` | Terminal |
| `view` | private | 70 | 70 | 0 | `core`, `std::time` | `audio`, `caps`, `clock`, `console`, `events`, `glyphs`, `settings`, `theme` | Mixed |
| `wgl4` | private | 416 | 100 | 316 | — | — | Terminal |
| `widgets` | private | 31 847 | 16 357 | 15 490 | `core`, `ct`, `rat`, `std::time` | 22 modules (everything below `screens`) | Terminal |
| `accessibility_tests` | `test` | 2 466 | 0 | 2 466 | (tests: `rat`, `ct`, `core`) | (tests: `app`, `headless`, `screens`, `widgets`, …) | Dev / Test |
| `test_support` | `test` | 1 311 | 0 | 1 311 | (tests: `rat`, `ct`, `core`) | (tests: `app`, `screens`, `widgets`, …) | Dev / Test |
| `wide_locale_tests` | `test` | 712 | 0 | 712 | (tests: `rat`, `ct`, `core`) | (tests: `app`, `headless`, `i18n`, …) | Dev / Test |
| **Subtotal `crates/tui/src/`** | **40 entries** | **161 431** | **69 348** | **92 083** | | | |
| `build.rs` + `build_support.rs` + `tests/build_support.rs` | build script | 155 | 115 | 40 | `std::fs`, `std::env` | embeds `assets/cards/**` for `card_style` | Terminal |
| **Total `crates/tui/`** | | **161 586** | **69 463** | **92 123** | | | |

Grouped summary of `crates/tui/src/`:

| Category | Modules | Total lines | % of total | Prod lines | % of prod | Test lines |
|---|---:|---:|---:|---:|---:|---:|
| Pure Application | 14 | 7 177 | 4.4 % | 5 088 | 7.3 % | 2 089 |
| Pure Terminal | 8 | 35 362 | 21.9 % | 18 154 | 26.2 % | 17 208 |
| Mixed (line runs through module) | 13 | 110 510 | 68.5 % | 44 509 | 64.2 % | 66 001 |
| Dev / Test harnesses | 5 | 8 382 | 5.2 % | 1 597 | 2.3 % | 6 785 |
| **Total `crates/tui/src/`** | **40** | **161 431** | **100.0 %** | **69 348** | **100.0 %** | **92 083** |

Notice how `widgets` is classified as Pure Terminal, though two small items inside it are read by application logic: `widgets/too_small.rs::{MIN_WIDTH, MIN_HEIGHT}` (used by `app/font.rs::fitted_font_size`) and `widgets/overlay` (`Modal`, `TextDialog`, `DockState`, `FooterMap`, owned by `App::overlays`). Similarly, `i18n/flags.rs` (222 prod lines) stores 4 × 4 `[u8; 3]` RGB pixel arrays for the language picker; it has zero `ratatui` dependency and stays pure data, though its only consumer is `widgets/language_picker/draw.rs`.

### The mixed modules and where the line runs through them

Thirteen top-level entries sit across the application/terminal line. Here is the exact cut inside each one:

1. **`app/` (7 632 prod / 24 036 total) — the core entanglement.**
   - *Pure application state and service orchestration (639 prod lines in decoupled files, plus parts of `deals`, `winnable`, `best_move`, `search`, `persist`, `records`, `seasons`, `effects/lifecycle`, `effects/settings`, `display`, `font`, `deps`):*
     - Decoupled files: `app/services.rs` (111L), `app/saves.rs` (280L), `app/events_state.rs` (72L), `app/priority.rs` (89L), `app/ascii_run.rs` (21L), `app/menu_cues/changes.rs` (66L).
     - Service traits defined here: `ConsoleDisplay`, `DisplayFacts`, `DisplayDeps`, `WindowFit` (`app/display.rs`), `ConsoleFont`, `FontStep`, `NullConsoleFont`, `fitted_font_size` (`app/font.rs`), `PriorityControl`, `PriorityDeps` (`app/priority.rs`), and `Deps` (`app/deps.rs`).
     - Solver orchestration (`app/solver_state.rs`, `app/deals.rs`, `app/search.rs`, `app/winnable.rs`, `app/best_move.rs`, `app/work.rs`), game lifecycle & persistence (`app/effects/lifecycle.rs`, `app/persist.rs`, `app/records.rs`), season calendar & layering (`app/seasons.rs`), and audio sample/player coordination (`app/listen.rs`, `app/player.rs`).
   - *Terminal / Ratatui / screen-and-modal orchestration (6 993 prod lines touch `Screens`, `Modal`/`overlay`, `Theme`, `Glyphs`, `ratatui`, or `crossterm`):*
     - `app.rs` (`App` struct directly owns `screens: Screens`, `overlays: Overlays`, `view: View`).
     - `app/screen.rs` (`Screens`, `Active`, `ActiveMut` wrapping all 6 concrete screen structs and calling `Frame`/`Rect`/`KeyEvent`/`MouseEvent`).
     - `app/draw.rs` (`App::draw(&mut self, frame: &mut Frame)`, `Block`, `glyphs::make_signs_plain(frame.buffer_mut())`, `block_pointer::draw`).
     - `app/overlays.rs`, `app/modal.rs`, `app/dock.rs` (`Modal`, `TextDialog`, `DockState`, `FooterMap`, `Rect`, `overlay::dock::split_for`, `overlay::guide_window::{line_count, text_rows_in}`).
     - `app/event.rs`, `app/quit.rs`, `app/menu_cues.rs`, `app/font.rs::font_step_for_key`, `app/view.rs::hover_cell` (Crossterm `KeyEvent`/`MouseEvent`, plus `Rect` and `BoardScreen::chrome_at` in `after_resize`).
     - `app/snapshot/` (674 prod lines under `dev`: reads every screen and modal to build `UiSnapshot` and `targets`).

2. **`screens/` (19 892 prod / 58 315 total) — UI screens, with board game controller mixed in.**
   - All six screens mix state/input handling with Ratatui `draw(frame, area, ctx)` (41 of 119 production files import `ratatui`, 18 import `crossterm`).
   - The sharpest application/terminal seam is inside **`screens/board/`** (6 769 prod / 22 609 total):
     - *Application/session state & rules interaction (no `ratatui`, ~4 100 prod lines across 22 files):* `BoardScreen` owns `session: Option<Session>`, `game_id`, `clock: GameClock`, `undo_allowed`, `restarts`, `assist: AssistTally`, `deal`/`here` (`DealCheck`), `finish: Finishing`; pure controller logic lives in `commands.rs`, `moves.rs`, `hint.rs`, `finish.rs`, `assist.rs`, `choices.rs`, `counters.rs`, `guidance.rs`, `guidance_parts.rs`, `marks.rs`, `moves_reasons.rs`, `moves_panel/entries.rs`, `now.rs`, `play_code.rs`, `rows.rs`, `status.rs`, `targets.rs`, `win_told.rs`, `window_views.rs`, `winnable.rs`.
     - *Terminal rendering & hit-testing (`ratatui`/`crossterm`, 12 files):* `state.rs` stores `drawn: Drawn { screen: Rect, chrome: Chrome, geometry: Option<BoardGeometry>, felt: Theme }` and `work_hits: WorkHits { deal: Option<Rect>, here: Option<Rect> }`; `view.rs`, `header.rs`, `controls.rs`, `cursor.rs`, `mouse.rs`, `moves_panel.rs`, `close_gaps_slot.rs`, `redeal_slot.rs`, `latest.rs`, `guide_view.rs`, `mod.rs` draw frames and map cells.
   - The other five screens (`main_menu` 3 449 prod, `game_select` 2 092, `settings` 5 705, `stats` 1 835, `achievements` 641) are overwhelmingly presentation, focus, scrolling, and widget composition, with small pure helpers (e.g. `stats::summary` aggregation, `main_menu::seed` parsing, `settings::listen::listen_decision`).

3. **`settings/` (2 860 prod / 5 712 total) — 98 % Application, with 3 small visual-type edges.**
   - Zero direct `ratatui` or `crossterm` imports.
   - The line runs through the types `Settings` stores and re-exports:
     - From `theme`: `ThemeId`, `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `TableFeel` (`settings.rs`), and `Token` (`settings/interface.rs::AuraColour::token`).
     - From `layout`: `InterfaceSize` (`settings/interface.rs`, `settings/aids.rs`, `settings/defaults.rs`) and `CardSize` / `SIZES` (`settings/card_size.rs`).
     - From `celebration`: `CelebrationFamily` and `CelebrationFamilies` (`settings.rs`, `settings/celebration.rs`, `settings/seasons/`).

4. **`celebration/` (5 281 prod / 7 073 total) — tiny Application ID/picker, huge Terminal art.**
   - *Application (~360 prod lines):* `CelebrationId` (`celebration.rs:45-128`), `CelebrationFamily` / `CelebrationFamilies` (`celebration/family.rs`, 147L), `CelebrationPicker` (`celebration/picker.rs`, 89L), and `playback.rs` (31L, pure `Duration` frame index).
   - *Terminal (~4 920 prod lines):* `CelebrationFrame`, `CelebrationSpec`, `REGISTRY` (`celebration.rs:130-293`), `SceneArea { cells: Rect, token: Token }` (`celebration/scene.rs`, 41L), and 20 ASCII/Unicode animation frame files (`drums.rs`, `trumpets.rs`, `fireworks.rs`, plus 8 seasonal scenes, of which 8 import `ratatui::layout::Rect` and `theme::Token`).

5. **`theme/` (3 755 prod / 6 058 total) — mostly Terminal, with pure value enums at the top.**
   - *Application-owned setting values (~200 prod lines, zero `ratatui`):* `ThemeId` (`theme/mod.rs:51-145`), `Token` (`theme/palette.rs:9-62`), `CardBack` (`theme/card_back.rs`, 26L), `CardFaceTint` (`theme/card_face.rs`, 38L), `ColorVision` (`theme/color_vision.rs`, 37L), `TableColour` enum (`theme/table.rs`), and `TableFeel` enum (`theme/table_feel.rs`).
   - *Terminal palette resolution & Ratatui styling (~3 555 prod lines):* `Theme`, `Swatch { rgb, ansi16: Color }`, `Palette`, `UserTheme` TOML loading (`theme/manifest.rs`), ANSI-16/256 quantization (`ansi.rs`, `resolve.rs`, `candidates.rs`), color-vision and low-vision remaps (`vision.rs`, `low_vision.rs`), felt texture rendering (`table_feel.rs`, imports `Buffer`, `Rect`, `Color`, `Style`).

6. **`layout/` (2 418 prod / 4 712 total) — mostly Terminal, with 2 pure setting/scale types.**
   - *Pure geometry/scale types (no `ratatui`, 822 prod lines across 4 files):* `layout/scale.rs` (`InterfaceSize`, 270L), `layout/scale_table.rs` (240L), `layout/size.rs` (`CardSize`, `SIZES`, 122L), `layout/fan.rs` (189L). Note that `layout/grid.rs::GRID_COLS` (5) is a pure constant inside a `Rect`-using file.
   - *Terminal cell layout (`ratatui::layout::{Constraint, Layout, Margin, Position, Rect}`, 1 596 prod lines across 7 files):* `mod.rs`, `chrome.rs`, `columns.rs`, `fans.rs`, `grid.rs`, `pyramid.rs`, `tripeaks.rs`.

7. **`events/` (542 prod / 1 028 total) — Application, with one Terminal method.**
   - `AppEvent`, `Outbox`, `Observer`, `Dispatcher`, `LogObserver`, `CounterObserver`, `AchievementObserver`, `Notice`, `NoticeQueue`, `Icon` are 100 % application logic with zero `ratatui` or `crossterm`.
   - The single leak into Terminal is **`events/achievements.rs:48-56`**: `LatestAchievement::text(&self, glyphs: &Glyphs) -> String`, which imports `crate::glyphs::Glyphs` solely to check `glyphs.unicode` (`glyphs.achievement_icon(...)`). Passing `unicode: bool` (or moving `text` to `screens/latest.rs`) removes the edge completely.

8. **`input/` (515 prod / 1 270 total) — Application semantics wrapped in Crossterm types (until O-211).**
   - `Input`, `KEY_TABLE`, `KeySpec`, `action_for_key_in`, `action_for_overlay_key`, `without_caps_lock` have zero non-Crossterm Ratatui dependencies.
   - Today all four production files import `ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent}`. Once **O-211** introduces project-owned key and mouse types, `input/` becomes 100 % independent of both Crossterm and Ratatui.

9. **`terminal.rs` (231 prod / 480 total) — generic loop vs real Crossterm terminal (addressed by O-212).**
   - *Generic driver (36 lines):* `step` and `drive` (`terminal.rs:169-203`) depend only on `App`, `Clock`, `Input`, and `io::Result`.
   - *Real terminal (~195 lines):* `GameMode`, `TerminalGuard`, `enter_game_mode`, `restore_terminal`, `translate`, `read_input`, `run`, `TuiError`, `RestoreFailure` (`ratatui::Terminal`, `CrosstermBackend`, `ratatui::crossterm::*`, `cfg!(windows)`). **O-212** already splits these behind Cargo feature `terminal`.

10. **`game_ui/` (1 101 prod / 1 522 total) — pure localization/rules tables + one `BoardLayout` field.**
    - `variant_ui.rs` (169L), `option_ui.rs` (213L), `pages/` (582L), and the key functions in `game_ui.rs` have zero `ratatui` dependency.
    - The single terminal edge is **`game_ui.rs:42-46`**: `FamilyUi { popular: bool, board: &'static dyn BoardLayout, page: &'static Page }`, which references `crate::layout::{BoardLayout, ColumnsLayout, FansLayout, GridLayout, PeaksLayout, PyramidLayout}`.

11. **`announce.rs` (103 prod / 125 total) — Application text builder + one layout constant.**
    - Pure localization of pile and card names; its only terminal edge is `use crate::layout::grid::GRID_COLS;` (`announce.rs:8`, value `5` for Monte Carlo 5 × 5 grid naming).

12. **`view.rs` (70 prod / 70 total) — the Application-to-Terminal bridge struct.**
    - `SavedSummary`, `PlayingSample`, `PlayingPiece` are pure application data; `ViewCtx<'a>` deliberately bundles application state (`settings`, `caps`, `audio_status`, `sound_styles`, `saved`, `waiting_games`, `now`, `font`, `notice`, `latest_achievement`, `playing_sample`) together with terminal state (`theme: &'a Theme`, `glyphs: &'a Glyphs`, `pointer: Option<(u16, u16)>`, `keys_covered: bool`).

13. **`lib.rs` (109 prod / 109 total) — crate root.**
    - Re-exports both application contracts (`Storage`, `Audio`, `Solver`, `Clipboard`, `Exporter`, `Settings`, `i18n`, `caps`, `Clock`, `Zone`, `Deps`) and terminal entry points (`run`, `restore_terminal`, `TuiError`, `theme`, `Modal`, `HelpWindow`, `crossterm`, `Headless`).

---

## 2. Architectural options for `oxysol-app`

In `crates/tui/src/`, the module dependency graph (already acyclic and enforced by `tests/architecture/cycles.rs` under T-97) forms a three-band stack:

```text
  Top band:     terminal (0.2k) ──▶ app (7.6k prod) ──▶ headless (1.3k, dev)
                                       │
  Middle band:                         ▼
                        screens (19.9k) ──▶ widgets (16.4k)
                           │                   │
                           ▼                   ▼
                   theme (3.8k), layout (2.4k), glyphs (0.3k),
                   card_style (0.9k), celebration art (4.9k)
                           │                   │
  Bottom band:             ▼                   ▼
                 effect, dialog, events, storage, solver, settings,
                 audio, clipboard, export, console, clock, i18n,
                 caps, action, board_entries, glyph_mode (~5–10k prod)
                                       │
                                       ▼
                                  oxysol-core
```

This shape immediately explains why "split `oxysol-app` between `oxysol` and `oxysol-tui`" is ambiguous: **the application concerns live at two opposite ends of the stack** — the contracts, settings, events, solver types, and `i18n` sit at the **bottom** (depended on by `screens` and `widgets`), while `App` sits at the **top** (depending on `screens` and `widgets`).

Below are the four concrete options, checked against the real code.

### Option 1: `oxysol-app` above `oxysol-tui`

Literally placing `oxysol-app` between `oxysol` and `oxysol-tui` (`oxysol` → `oxysol-app` → `oxysol-tui` → `oxysol-core`):

```mermaid
flowchart TD
    bin["oxysol"] --> app["oxysol-app<br/>app/, headless/, terminal? (~9.1k prod)"]
    app --> tui["oxysol-tui<br/>screens/, widgets/, theme/, layout/, settings/, storage/, solver/, events/, ... (~60.2k prod)"]
    tui --> core["oxysol-core"]
    bin --> core
    bin --> tui
```

- **Where things go:**
  - `App` (`app.rs` + `app/*`) moves to `oxysol-app`, along with `headless/` (under `dev`) and optionally `terminal.rs` (under `terminal`).
  - `Settings`, `Storage`, `Audio`, `Clipboard`, `Exporter`, `Solver` (`Query`/`Answer`/`Lane`/`Proof`), `events/` (`AppEvent`, `Notice`, `LatestAchievement`), `Effect`, `ViewCtx`, `Action`, and `i18n` **must stay in `oxysol-tui`**, because `screens/` and `widgets/` import all of them. Moving any of them up into `oxysol-app` creates a crate cycle.
- **Why this fails O-203's goals:**
  1. **It moves only ~13 % of production lines (~17 % of total lines)** out of `oxysol-tui`, leaving `oxysol-tui` at ~60k production / ~133k total lines.
  2. **It leaves every contract (`Settings`, `Storage`, `Audio`, `Solver`, `Events`) inside `oxysol-tui`**, directly missing the problem statement of O-203.
  3. **It undoes O-199:** `oxysol-app` needs access to `MainMenu`, `GameSelect`, `BoardScreen` (dozens of methods: `begin`, `resize`, `chrome_at`, `guide_content`, `quick_view`, `window_entries`, `win_summary`, `scale_at`, `take_cues`, `resume_clock`, `pause_clock`, `forget_drag`, `carrying`, `announce_full_screen_hint`, `set_deal`, `set_here`, `play_code`, ...), `SettingsScreen`, `StatsScreen`, `AchievementsScreen`, `Modal`, `overlay::*`, `DockState`, `FooterMap`, `too_small`, `block_pointer`, `glyphs::make_signs_plain`, `ViewCtx`, and `Effect`. Almost the entire private surface that O-199 (#1018) closed down would have to become `pub` again.
  4. **`oxysol-app` still depends on `ratatui`:** `app/draw.rs` (`Frame`, `Block`), `app/dock.rs` (`Rect`), `app/overlays.rs` (`Rect`), `app/event.rs` (`Rect`), `app/screen.rs` (`Frame`, `Rect`), `app/view.rs` (`Rect`), `app/player.rs` (`Rect`), `app/snapshot/types.rs` (`Rect`), and `headless/` (`Terminal<TestBackend>`, `Buffer`).
  5. **Widget and screen edits get no faster (likely slightly slower for `oxysol`):** editing a widget rebuilds 133k lines of `oxysol-tui`, then `oxysol-app`, then `oxysol`. Only edits inside `app/` itself skip rebuilding `oxysol-tui`.

### Option 2: `oxysol-app` below `oxysol-tui` holding `App`

Placing both `App` and all application contracts (`Settings`, `Storage`, `Events`, `Solver`, `Audio`, `i18n`) in a Ratatui-free `oxysol-app` below `oxysol-tui` (`oxysol` → `oxysol-tui` → `oxysol-app` → `oxysol-core`):

```mermaid
flowchart TD
    bin["oxysol"] --> tui["oxysol-tui<br/>screens, widgets, theme, layout, glyphs, terminal"]
    tui --> app["oxysol-app<br/>App&lt;V&gt;, settings, storage, solver, events, audio, i18n"]
    app --> core["oxysol-core"]
    bin --> app
    bin --> core
```

- **What would have to become generic:**
  - Because `App` currently owns `Screens` (`app/screen.rs:40`) and `Overlays` (`app/overlays.rs:16`), moving `App` below `oxysol-tui` requires parameterizing `App<V: UiHost>` (or injecting trait objects for all 6 screens and all 7 modal types).
  - Every `App` subsystem that currently calls `self.screens.board.*`, `self.screens.settings.*`, `self.screens.stats.*`, `self.screens.achievements.*`, `self.screens.menu.*`, `self.overlays.modal`, `overlay::guide_window::line_count`, or `overlay::dock::split_for` would have to cross that trait boundary.
  - Worse, **`BoardScreen` (`screens/board/state.rs:106`) owns `Session` and `GameClock`**. Either `Session` moves out of `BoardScreen` into `App` (rewriting `screens/board/*` — 6 769 prod + 15 840 test lines), or `App` keeps talking to `BoardScreen` through a giant trait mirroring every board query (`session()`, `win_summary()`, `assist()`, `take_cues()`, `interrupt_finish()`, `advance_finish()`, `set_deal()`, `set_here()`, `set_best_move()`, `play_code()`, `chrome_at()`, ...).
- **Why this fails:**
  1. **Speculative abstraction:** There is **no second non-Ratatui renderer**. T-129 states that Phase 12's browser build uses a browser terminal backend for Ratatui. Building a 30+-method `UiHost` trait and splitting `BoardScreen` solely to invert `App → Screens` violates `AGENTS.md` ("Choose the simplest solution that satisfies the card. No speculative abstractions") and `architecture/README.md` ("No layer, framework, crate, abstraction, process or document is added unless it solves a concrete problem").
  2. **Does not shrink `oxysol-tui` enough to justify the rewrite:** `screens` (rendering + screen controllers), `widgets`, `theme`, `layout`, `glyphs`, `card_style`, `celebration` art, `headless`, and UI tests remain ~120k+ lines inside `oxysol-tui`.
  3. **Tests break across the seam:** 34 of 53 `app/*_tests.rs` files construct `App` with real screens and assert on `Modal`, `BoardScreen`, `SettingsScreen`, or rendered text. Either those 16 404 lines of tests move back up into `oxysol-tui` (leaving `oxysol-app` untested against real flows) or they get rewritten against fake `UiHost` mocks that test the mock instead of the game.

### Option 3: Small Ratatui-free contracts crate below `oxysol-tui`

This is the **smaller, clean alternative** (`oxysol` → `oxysol-tui` → `oxysol-app` → `oxysol-core`, keeping `App` in `oxysol-tui`) that matches the actual DAG of the codebase without a single speculative trait:

```mermaid
flowchart TD
    bin["oxysol (later app-tui / app-web)"] --> tui["oxysol-tui<br/>App, screens, widgets, theme, layout, glyphs, card_style, celebration art, headless, terminal (feature)"]
    tui --> model["oxysol-app (or oxysol-model)<br/>settings, storage, audio, solver, events, clipboard, export, console, clock, action, dialog, effect, i18n, caps, input (after O-211)"]
    model --> core["oxysol-core"]
    bin --> model
    bin --> core
    bin --> audio_crate["oxysol-audio"]
    xtask["xtask (locale-diff)"] -.-> model
```

Exact placement and real code boundaries for Option 3:

| Concern | Target crate | Exact files, types, and boundary adjustments |
|---|---|---|
| **`App` shell** | `oxysol-tui` (stays) | `app.rs`, `app/{build,deals,dock,draw,effects,event,events_state,finish,listen,menu_cues,modal,overlays,persist,play,player,quick,quit,records,saves,screen,search,seasons,services,snapshot,solver_state,view,winnable,work}.rs` stay concrete over `Screens` and `Overlays`. `App` is **not** made generic. |
| **Service contracts** | `oxysol-app` | `storage.rs` (`Storage`, `StorageError`, `SavedGame`, `StoredGame`, `GameRecord`, `GameId`, `Outcome`, `GameCounters`, `AssistCounters`, `EarnedAchievement`, `MemoryStorage`), `audio.rs` (`Audio`, `AudioSettings`, `AudioOptions`, `AudioStatus`, `AudioChannel`, `MusicGenre`, `SoundCue`, `SoundSample`, `StyleInfo`, `PieceInfo`, `NullAudio`, `SimulatedAudio`), `clipboard.rs` (`Clipboard`, `ClipboardError`, `NullClipboard`, `format_deal`), `export.rs` (`Exporter`, `ExportRequest`, `ExportView`, `ExportFormat`, `ExportError`, `NullExporter`), `console.rs` (`CardFontState`, `PriorityOutcome`, `FontFacts`), and the pure service traits moved out of `app/{display,font,priority}.rs`: `ConsoleDisplay`, `NullConsoleDisplay`, `DisplayFacts`, `WindowFit`, `ConsoleFont`, `FontStep`, `NullConsoleFont`, `PriorityControl`, `NullPriority`, `PriorityDeps`, `fitted_font_size` (using `MIN_WIDTH`/`MIN_HEIGHT` constants moved out of `widgets/too_small.rs`). |
| **`Settings`** | `oxysol-app` | `settings.rs` and all 23 submodules under `settings/`. Requires moving 3 small Ratatui-free type groups into `oxysol-app`: (a) value enums from `theme/` (`ThemeId`, `Token`, `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `TableFeel` — leaving `Palette`, `Swatch`, `Theme`, `UserTheme`, and `assets/themes/*.toml` in `oxysol-tui`), (b) `InterfaceSize`, `CardSize`, and `SIZES` from `layout/{scale,size}.rs` (already zero `ratatui`), and (c) `CelebrationId`, `CelebrationFamily`, `CelebrationFamilies`, `CelebrationPicker` from `celebration/{mod,family,picker}.rs` (leaving `CelebrationFrame`, `CelebrationSpec`, `SceneArea`, and all 4 920 lines of animation frames in `oxysol-tui`). |
| **Events & observers** | `oxysol-app` | `events/{mod,achievements,counters,log,notice}.rs`: `AppEvent`, `Outbox`, `Observer`, `Dispatcher`, `LogObserver`, `CounterObserver`, `AchievementObserver`, `Notice`, `NoticeQueue`, `Icon`, `LatestAchievement`, `latest_earned`, `SharedStorage`. **One boundary fix:** change `LatestAchievement::text(&self, glyphs: &Glyphs)` (`events/achievements.rs:48`) to take `unicode: bool` (or move the `Glyphs` wrapper into `oxysol-tui`'s `screens/latest.rs`), removing `events → glyphs`. |
| **Solver queries** | `oxysol-app` (contracts) + `oxysol-tui` (UI orchestration) | `solver.rs` (`Query`, `Answer`, `Lane`, `Proof`, `DealCheck`, `Win`, `Solver`, `NullSolver`, `SyncSolver`, `solve_query`, `prove`, `solver_covers`, `slow_to_prove`) moves to `oxysol-app` with zero changes. `App`'s stateful queue/dialog orchestration (`app/solver_state.rs`, `app/deals.rs`, `app/search.rs`, `app/winnable.rs`, `app/best_move.rs`, `app/work.rs`) stays in `oxysol-tui` beside `BoardScreen` and `TextDialog::Search`. |
| **Actions, dialogs, effects, `i18n`, `clock`, `caps`, `input`** | `oxysol-app` | `action/`, `dialog.rs` (`DialogRequest<E>` stays generic over `E`), `effect.rs` (`Effect`, `CheckTarget`), `i18n/` (including embedded `locales/*/*.toml`), `clock.rs` (`Instant`, `Clock`, `SystemClock`, `VirtualClock`, `Zone`, `Date`, `GameClock`, `INTERFACE_TICK`, `format_elapsed`), `caps.rs`, `glyph_mode.rs`, `board_entries/`, `test_doubles.rs` (under `dev`), and — **after O-211** — `input/` (`KeyCode`, `KeyEvent`, `MouseEvent`, `Input`, `KEY_TABLE`, `without_caps_lock`). |
| **What stays generic** | Both | Service boundaries stay trait objects (`Box<dyn Storage>`, `Box<dyn Audio>`, `Box<dyn Solver>`, `Box<dyn Clipboard>`, `Box<dyn Exporter>`, `Box<dyn ConsoleDisplay>`, `Box<dyn ConsoleFont>`, `Box<dyn PriorityControl>`, `Box<dyn Observer>`), `Clock` stays a static-dispatch trait, and `DialogRequest<E>` stays generic over the effect type. **Nothing new is made generic.** |
| **One honest loose end (`UserTheme`)** | `oxysol-tui` (or minor refactor) | `src/theme.rs` loads user `theme.toml` into `UserTheme`, which holds `Palette` → `Swatch { rgb: [u8; 3], ansi16: ratatui::style::Color }` (`theme/palette.rs:67-71`). Under Option 3, `UserTheme` stays in `oxysol-tui` (and `Deps` stays in `oxysol-tui`), which is completely clean because `oxysol` still depends on `oxysol-tui` to build `Deps`. Only if `UserTheme` were ever needed without `ratatui` would `Ansi16` need a 16-variant local enum mapped to `ratatui::style::Color` in `oxysol-tui`. |

- **Size moved out of `oxysol-tui`:** roughly **~10 000 production lines / ~18 000 total lines** (~14 % of production, ~11 % of total). `oxysol-tui` drops from 69 463 prod / 161 586 total to **~59 500 prod / ~143 600 total**.
- **Strengths:** Zero `ratatui` and zero `crossterm` in `oxysol-app` enforced by Cargo and `tests/architecture/rules.rs`; zero speculative traits; zero risk of undoing O-199; every service implementation in `src/` (`storage/`, `audio/`, `solver.rs`, `clipboard.rs`, `snapshot/`, `priority.rs`, `console/`, `cli.rs`, `about.rs`, `startup_locale.rs`) and `xtask/src/locale_diff.rs` depends only on `oxysol-app` + `oxysol-core` (not `ratatui`).
- **Weaknesses:** Does **not** move `App` itself; shrinks `oxysol-tui` by only ~11–14 %; adds one more workspace crate to maintain (`Cargo.toml`, `tests/architecture/rules.rs`, `xtask/src/affected.rs`, `docs/tech/architecture/`).

### Option 4: Do nothing beyond O-211 and O-212

Keep `oxysol-tui` as a single crate, execute the already-scheduled **O-211** (own key/mouse types) and **O-212** (`terminal` Cargo feature + `ratatui` with `default-features = false`), and keep enforcing module boundaries through `tests/architecture/cycles.rs` (T-97) and `TUI_PUBLIC_MODULES` (O-199).

- **Strengths:** Zero churn beyond already-planned Phase 10 work; zero risk of breaking O-199's clean public surface; `oxysol-tui` compiles without Crossterm once O-212 lands; leaves Phase 12 free to design crate boundaries when `app-web`'s real requirements (browser Ratatui crate, Web Worker solver, Web Audio, browser storage) are concrete rather than guessed.
- **Weaknesses:** `oxysol-tui` remains 161.6k lines; `src/` adapters and `xtask locale-diff` keep pulling in `oxysol-tui` (and therefore `ratatui`, though without Crossterm after O-212); the boundary between application contracts and Ratatui stays enforced by review and module layering rather than Cargo.

### Comparison of options

| Criterion | Option 1 (`app` above `tui`) | Option 2 (`app` + contracts below `tui`) | Option 3 (contracts only below `tui`) | Option 4 (O-211 + O-212 only) |
|---|---|---|---|---|
| Dependency direction | `oxysol → oxysol-app → oxysol-tui → core` | `oxysol → oxysol-tui → oxysol-app → core` | `oxysol → oxysol-tui → oxysol-app → core` | `oxysol → oxysol-tui → core` |
| `oxysol-app` free of `ratatui`? | No (`Frame`, `Rect`, `Block`, `TestBackend`) | Yes, only via giant `UiHost` trait | **Yes** (enforced by Cargo) | N/A |
| `oxysol-tui` remaining size (total / prod) | ~133k / ~60k (83 %) | ~120k / ~52k (74 %) | ~144k / ~59.5k (89 %) | 161.6k / 69.5k (100 %) |
| Preserves O-199 narrow public API? | **No** (exposes all screens & modals) | No (huge trait surface) | **Yes** | **Yes** |
| Speculative abstractions needed? | None | **Large** (`UiHost` / `BoardScreen` split) | **None** | **None** |
| Moves `Settings`, `Storage`, `Solver`, `Events`? | **No** (cycles with `screens`/`widgets`) | Yes | **Yes** | No |
| Moves `App` orchestration? | Yes | Yes (at high rewrite cost) | No (`App` stays in `oxysol-tui`) | No |
| Expected build-time win on widget edit | None (slightly worse for `oxysol`) | Small–moderate | Small (~10–15 % est.) | None (except dropping Crossterm in O-212) |
| Expected build-time win on `app/` edit | **Large** (skips ~133k of `oxysol-tui`) | None (rebuilds `oxysol-tui` too) | None (`app/` stays in `oxysol-tui`) | None |
| Risk & effort (PRs) | Medium–high (6–8 PRs) | Very high (15+ PRs, rewrites tests) | Low–medium (5–6 PRs after O-212) | Zero beyond O-211 + O-212 |

*Note on a horizontal UI split:* If measurements later prove that incremental compilation of `oxysol-tui` is genuinely slow when editing screens or widgets, the numbers in [section 1](#1-top-level-modules-of-oxysol-tui) show why **none** of Options 1–3 cut `oxysol-tui` in half: `screens` (58.3k) + `widgets` (31.8k) + `theme`/`layout`/`celebration`/`glyphs` (20.1k) are 110k lines of UI. Only splitting **within the UI** (for instance a lower UI-primitives crate `widgets` + `theme` + `layout` + `glyphs` + `card_style` + `celebration` art ≈ 29k prod / 52k total, below `screens` + `app` ≈ 27.5k prod / 82k total) would meaningfully shrink rebuilds on screen edits — and that is a different architecture question from extracting the application, best left until build times are actually measured.

### What makes a split fail: cycles, Ratatui and Crossterm leaks, and coupled tests

Active audit of the codebase turned up five concrete failure modes any split must handle:

1. **Crate cycles if `App` and the contracts share one crate:**
   - `screens/` and `widgets/` import `settings`, `storage`, `solver`, `events`, `audio`, `effect`, `view`, `dialog`, `action`, `console`, `clock`, `caps`, `i18n`, `board_entries`.
   - `app/` imports `screens/` and `widgets/`.
   - Therefore `App` cannot sit in the same crate as `Settings`/`Storage`/`Events`/`Solver` unless either (a) `screens/` and `widgets/` also stay in that crate (no split), or (b) `app/` stops depending on `screens/` and `widgets/` (Option 2's speculative trait layer).
   - Smaller intra-module cycles to watch under Option 3:
     - `card_style.rs:14` imports `crate::settings::defaults::cards::{BACK_STYLE, FRONT_STYLE}` and `crate::theme::Token` — that direction (`oxysol-tui::card_style` → `oxysol-app::settings`) works cleanly **only** because `card_style` stays in `oxysol-tui` and `Token` + `settings::defaults::cards` move to `oxysol-app`.
     - `app/font.rs:10` imports `crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH}` (constants `30` and `100`, T-11). Moving `fitted_font_size` to `oxysol-app` requires moving those two `u16` constants to `oxysol-app` (re-exported by `widgets::too_small`).
     - `announce.rs:8` imports `crate::layout::grid::GRID_COLS` (`5`). Moving `announce` (if desired) requires moving `GRID_COLS` or reading the grid width from `oxysol-core`.
     - `events/achievements.rs:10` imports `crate::glyphs::Glyphs` for `LatestAchievement::text`, which pulls `glyphs` → `card_style` + `ratatui::buffer::Buffer` + `BorderType`. Must be decoupled before moving `events`.

2. **Ratatui types embedded inside application state and contracts:**
   - `ratatui::Frame` and `ratatui::widgets::Block`: `app/draw.rs`, `app/screen.rs`.
   - `ratatui::layout::Rect`: `app/view.rs` (`View::screen_rect`, `too_small`), `app/event.rs` (`after_resize`), `app/overlays.rs` (`dock_split`, `modal_takes_keys`), `app/dock.rs`, `app/player.rs`, `app/snapshot/types.rs` (`RectSnapshot::from(Rect)`), `screens/board/state.rs` (`Drawn::screen`, `WorkHits`), `celebration/scene.rs` (`SceneArea::cells`).
   - `ratatui::style::Color`: `theme/palette.rs` (`Swatch::ansi16`) — transitively carried by `UserTheme` (`Deps::user_theme`, loaded by `src/theme.rs`).
   - `ratatui::buffer::Buffer` and `ratatui::widgets::BorderType`: `glyphs.rs` (`Glyphs::border`, `make_signs_plain`), transitively referenced by `ViewCtx::glyphs` and `events/achievements.rs`.
   - `ratatui::text::Span`: `text.rs::width` (delegates cell-width calculation to Ratatui's Unicode width rules, T-62).

3. **Crossterm types permeating `oxysol-tui` today (until O-211):**
   - Verified count on `945c88a64`: **60 production files** and **205 test files** in `crates/tui/src/` mention `crossterm`, plus `src/dev_bridge/` (7 files), `xtask/src/{screenshots,site_pages}/` (5 files), and `tests/` (40+ files) via `pub use ratatui::crossterm;` in `crates/tui/src/lib.rs:84`.
   - Attempting any crate split **before O-211** forces either duplicating Crossterm across the new crate boundary or touching all 265+ files twice.

4. **Tests that require both sides together:**
   - Inside `crates/tui/src/app/`: **53 test files** (16 404 lines). Of these, **34** reference `screens`, `widgets`, or `Modal`; **39** construct Crossterm key/mouse events; **11** import non-Crossterm `ratatui` types; **3** render onto `TestBackend`.
   - `crates/tui/src/headless/` (3 568 lines, behind `dev`), `accessibility_tests/` (2 466 lines), `wide_locale_tests/` (712 lines), `test_support/` (1 311 lines), `tests/e2e/` (36 files), and `tests/integration/` (14 files) all drive `App` with real screens, real widgets, and `TestBackend` (T-12).
   - Under Option 3, all 53 `app/*_tests.rs` files stay with `App` in `oxysol-tui`, while unit tests of `settings`, `storage`, `solver`, `events`, `audio`, `clipboard`, `export`, `clock`, `i18n`, `caps`, `effect`, `action`, and `input` move cleanly with their modules into `oxysol-app` — **zero tests need to be rewritten or mocked**.

5. **Build scripts, embedded assets, and workspace tooling:**
   - `crates/tui/build.rs` embeds `assets/cards/{fronts,backs}/*/style.toml`, `codepoints.toml`, and `seasons/plain.toml` for `card_style.rs` (Terminal — stays in `oxysol-tui`).
   - `i18n/` uses `include_str!` on `locales/*/*.toml`, and `theme/` uses `include_str!` on `assets/themes/*.toml`. Under Option 3, `locales/` embeds into `oxysol-app` and `assets/themes/` + `assets/cards/` stay in `oxysol-tui`; relative `include_str!` paths must be updated if files move directories.
   - `xtask/src/affected.rs` (`DEPENDENTS`, `owners`, `SITE_PAGE_SOURCES`), `tests/architecture/rules.rs` (`PROJECT_PACKAGES`, `PROJECT_EDGES`, `MANIFEST_RULES`, `SOURCE_RULES`, `TUI_PUBLIC_MODULES`), `Cargo.toml` (`[workspace]`), and `docs/tech/architecture/packages.md` all hardcode the workspace package list and must be updated together in any crate-adding PR.

### How each option serves Phase 12

Decision T-129 (2026-12-31) defines Phase 12 (`app-web` and `app-tui`) as:

> "a WebAssembly version as a separate build, with a library that simulates a terminal in the browser for Ratatui, two entry points, `app-web` and `app-tui`, and new crates that separate the concerns."

Checking what currently blocks `crates/tui/src/` from compiling for `wasm32-unknown-unknown`:

1. **`ratatui::crossterm`** (OS terminal I/O) — **removed from default `oxysol-tui` by O-211 + O-212**.
2. **`std::time::Instant`** (panics on `wasm32-unknown-unknown`) — **already isolated to `crates/tui/src/clock.rs:6` by O-210** (swappable in one line to a wasm-safe instant type behind `#[cfg(target_arch = "wasm32")]`).
3. **`terminal.rs` (`std::io::stdout()`, `cfg!(windows)`)** — **gated behind Cargo feature `terminal` by O-212**.
4. **Everything else in `crates/tui/src/`** (`oxysol-core`, `ratatui` without default features, `serde`, `toml`, `thiserror`, `tracing`, `std::io::Error` in error enums, embedded `locales/`, `assets/themes/`, `assets/cards/`) has **no** `std::fs`, `std::env`, `std::net`, `std::process`, or `std::thread` in production code (already enforced by `tests/architecture/rules.rs::SOURCE_RULES`).

Consequences for the split question:

- **Because `app-web` still renders with Ratatui**, splitting `App` away from Ratatui (Option 2) is **unnecessary** for Phase 12. Once O-211, O-212, and the 1-line `clock.rs` wasm target swap are in place, **both `app-tui` and `app-web` can share `oxysol-tui` directly** (`app-tui` enables `oxysol-tui/terminal` and wires SQLite, `cpal`, `ThreadSolver`, `arboard`, classic Windows console; `app-web` uses default `oxysol-tui` and wires browser storage, Web Audio over `oxysol-audio` without `device`, a browser solver, Web Clipboard, and the browser Ratatui backend).
- **Where Option 3 genuinely helps Phase 12:**
  1. **Web Worker solver:** In a browser, running `solve_query` on the main UI thread would freeze the tab for seconds (T-100 allows up to 10 s worst-case). A separate Web Worker wasm bundle needs `oxysol-core` plus `Query`, `Answer`, `Lane`, `Proof`, and `solve_query` (`crates/tui/src/solver.rs`) — it should **not** have to pull in `ratatui`, 16 locales, 13 themes, and 12 celebration animations. With Option 3, the worker depends only on `oxysol-app` (or even just `oxysol-core` + `solver` types) and `oxysol-core`.
  2. **Separate platform adapter crates:** If Phase 12 splits `src/` into platform crates (e.g. `storage-sqlite` vs `storage-web`, `audio-native` vs `audio-web`), Option 3 lets every adapter crate implement `Storage`, `Audio`, `Solver`, `Clipboard`, and `Exporter` against a small, Ratatui-free `oxysol-app` crate instead of depending on `oxysol-tui`.

This observation is enough to judge O-203; designing the Phase 12 crates themselves belongs to Phase 12 cards once the owner sets the details.

---

## 3. Build-time impact and measurement protocol

No `cargo` command was run during this analysis, so **no build time has been measured**. No numbers are invented below.

### Exact edits and commands to measure today's state

Run on an idle machine (no other builds running), on a clean checkout of `main` (and repeated after O-212 lands), with three timed iterations per scenario (taking the median after one warm-up build).

**Warm-up (once before timing):**

```powershell
# PowerShell (Windows) — run once to populate target/
cargo test -p oxysol-tui --features dev --no-run
cargo build -p oxysol
cargo test --workspace --features xtask/art --no-run
```

**Four 1-line non-semantic benchmark edits** (apply one edit, measure, then `git checkout -- <file>` before the next; toggle a trivial expression so `rustc` cannot skip codegen via identical MIR, while keeping all tests green):

1. **Widget body edit (`W`)** — `crates/tui/src/widgets/slider.rs`, line 24 (`track_text`):
   Change `let track_width = track_width.max(1);` to `let track_width = track_width.max(1).saturating_add(0);` (or in `crates/tui/src/widgets/card/paint.rs`, line 29: `let mut at = x;` → `let mut at = x.saturating_add(0);`).
2. **Screen body edit (`S`)** — `crates/tui/src/screens/board/header.rs`, line 29 (`work_wrap`):
   Change `let mut tokens: Vec<String> = Vec::new();` to `let mut tokens: Vec<String> = Vec::with_capacity(0);`.
3. **Application-shell edit (`A`)** — `crates/tui/src/app/deals.rs`, line 89 (`begin_search`):
   Change `self.solver.clear_check();` to `{ self.solver.clear_check(); }` (or add a local `let _ = options;` before line 89).
4. **Settings / contract edit (`C`)** — `crates/tui/src/settings.rs`, line 234 (`Settings::audio`):
   Change `audio.master = SILENT;` to `audio.master = SILENT.saturating_add(0);`.

**Exact timing commands** (run for each edit `W`, `S`, `A`, `C`; pass `--timings` once per edit to capture Cargo's per-crate compile/link breakdown in `target/cargo-timings/`. For command 4, commit the edit on a scratch branch first, because `xtask/src/affected.rs::changed_paths` runs `git diff --name-only origin/main...HEAD` and ignores uncommitted edits):

```powershell
# 1. Incremental check (typecheck only, no codegen/link) of oxysol-tui
(Measure-Command { cargo check -p oxysol-tui --features dev --all-targets }).TotalSeconds

# 2. Incremental test build (compile + link test binary, no test execution) of oxysol-tui
(Measure-Command { cargo test -p oxysol-tui --features dev --tests --no-run }).TotalSeconds

# 3. Incremental binary build of oxysol (rebuilds oxysol-tui + oxysol)
(Measure-Command { cargo build -p oxysol --timings }).TotalSeconds

# 4. Incremental PR check wall time (fmt, mst, clippy, tui-check, lint, affected tests, dev-bridge)
(Measure-Command { cargo xtask check --pr origin/main }).TotalSeconds
```

On Linux / macOS, wrap the same `cargo` invocations with `/usr/bin/time -p ...`. Record the per-crate durations from Cargo's `--timings` HTML report (`oxysol-tui` lib, `oxysol-tui` test binary, `oxysol` lib, `oxysol` bin) alongside wall-clock seconds.

### Measurement table (to be measured)

All timing cells are intentionally empty until measured on a quiet machine.

| Scenario (1-line edit) | Metric | Today (`main`) | After O-212 (`terminal` feature) | Option 3 (contracts crate below `tui`) | Option 1 (`app` above `tui`) |
|---|---|---:|---:|---:|---:|
| **W:** Widget (`widgets/slider.rs`) | `cargo check -p oxysol-tui --features dev --all-targets` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo test -p oxysol-tui --features dev --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo xtask check --pr origin/main` | to be measured | to be measured | to be measured | to be measured |
| **S:** Screen (`screens/board/header.rs`) | `cargo test -p oxysol-tui --features dev --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **S:** Screen (`screens/board/header.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **A:** App shell (`app/deals.rs`) | `cargo test -p <owning crate> --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **A:** App shell (`app/deals.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **C:** Settings / contract (`settings.rs`) | `cargo test -p <owning crate> --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **C:** Settings / contract (`settings.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **Clean build** (`cargo build -p oxysol`) | Full workspace from empty `target/` | to be measured | to be measured | to be measured | to be measured |

### Reasoned expectation (estimate only)

The following is an **estimate** derived from crate line counts, `Cargo.toml` profiles (`[profile.dev] debug = "line-tables-only"`, `oxysol-core` and `oxysol-music` at `opt-level = 2`), and `xtask/src/affected.rs` / `xtask/src/check.rs` — **not** measured data:

1. **Incremental single-file rebuilds in Rust depend less on total crate LOC than clean builds do**, because `rustc` caches incremental query results (MIR, CGUs) per module. However, linking the single large `oxysol-tui` test binary (92 083 test lines + 69 463 prod lines = 161 586 lines in one crate) and re-running `clippy` / `check` across the crate do scale with crate size, especially on Windows MSVC (`link.exe`).
2. **Option 3 (contracts crate below `oxysol-tui`, ~18k lines moved out):**
   - *Widget (`W`) and Screen (`S`) edits:* **Estimate: ~5–15 % faster** for `oxysol-tui` check/test-compile, because ~89 % of `oxysol-tui` (144k lines) still sits in `oxysol-tui`, and `oxysol` still relinks. Unlikely to feel transformative on its own.
   - *App shell (`A`) edits:* **Estimate: ~0 % change** (`app/` stays in `oxysol-tui`).
   - *Settings / contract (`C`) edits:* **Estimate: noticeably faster (~70–85 % faster) for running `oxysol-app`'s own unit tests alone** (`cargo test -p oxysol-app`), **but ~0 % to slightly slower (+1–3 s)** for `cargo build -p oxysol` and `cargo xtask check --pr`, because `oxysol-tui` and `oxysol` still depend on `oxysol-app` and must rebuild and re-test (in `xtask/src/affected.rs`, `oxysol-app` would list `oxysol-tui` and `oxysol` as reverse dependents).
   - *`src/` adapter edits (`src/storage/`, `src/audio/`, `src/solver.rs`) and `xtask locale-diff`:* Clean builds of `xtask` for `locale-diff` avoid compiling `oxysol-tui` and `ratatui`; incremental edits to `src/` already do not rebuild `oxysol-tui`.
3. **Option 1 (`app/` above `oxysol-tui`, ~28k lines moved out):**
   - *App shell (`A`) edits:* **Estimate: large reduction (~50–75 %)** on `cargo test -p oxysol-app` and `cargo build -p oxysol`, because ~133k lines of `oxysol-tui` are untouched.
   - *Widget (`W`) and Screen (`S`) edits:* **Estimate: slightly slower (~+5–15 %)** for `cargo build -p oxysol` and `cargo xtask check --pr`, because `oxysol-tui` (133k lines) rebuilds AND triggers a downstream rebuild/relink of `oxysol-app` (28k lines) AND `oxysol`.
4. **Effect of `cargo xtask check --quick` and `--pr`:**
   - In `xtask/src/check.rs`, every PR touching `oxysol-tui` runs `fmt`, `mst check`, `clippy --workspace --all-targets --features xtask/art`, `cargo check -p oxysol-tui --all-targets`, `xtask lint`, `architecture` + `e2e`, `oxysol-tui` tests (with `dev`), `oxysol` tests, and `dev-bridge` + `oxysol-mcp` live tests.
   - When `dev-bridge` builds the `oxysol` binary and runs 116 bridge tests + 20 MCP tests + 3 live MCP tests, **test execution and multi-crate linking likely dominate wall-clock time more than `oxysol-tui` single-crate compilation** — another reason to measure with `--timings` before splitting crates for speed.

---

## 4. Pull request sequence and ordering with O-211 and O-212

No new cards are written and no card or decision IDs are assigned here; the owner decides whether any split happens.

### Where O-211 and O-212 belong

**O-211 and O-212 MUST come before any crate split**, in their existing order (`O-211 → O-212`):

1. **O-211 (own key and mouse types)** touches 60 production files and 205 test files across `crates/tui/src/`, plus `src/dev_bridge/`, `xtask/`, and `tests/`. Card O-211 already specifies that it runs while no other `oxysol-tui` card is open. Splitting crates before O-211 would force moving Crossterm imports into a new crate only to strip them out immediately afterward.
2. **O-212 (`terminal` Cargo feature and `ratatui` with `default-features = false`)** immediately decouples `oxysol-tui` from Crossterm for headless, snapshot, `xtask`, and future WebAssembly builds, in a single small PR.
3. **Measurement checkpoint (after O-212):** Run the [section 3](#3-build-time-impact-and-measurement-protocol) timing protocol on the post-O-212 tree. The real numbers decide whether any crate split is worth pursuing for build speed, or whether crate extraction waits for Phase 12.

### Pull requests if Option 3 is chosen later

If the owner decides (after measuring, or at the start of Phase 12) to extract the small Ratatui-free contracts crate (`oxysol-app`, below `oxysol-tui`), it can land in **6 small, reversible PRs**, each compiling and passing every test without breaking `oxysol`:

| Order | Scope | Rough size | Risk |
|---:|---|---|---|
| **0a** | **O-211** — Own key and mouse types (existing card, several PRs) | Large (~265+ files, mechanical) | Medium (real-terminal verification on Windows required by card) |
| **0b** | **O-212** — Real terminal behind Cargo feature `terminal`, `ratatui` without default features (existing card) | Small (~10 files) | Low |
| **1** | **Pre-split decoupling inside `oxysol-tui`** (no new crate yet): (a) decouple `LatestAchievement::text` in `events/achievements.rs` from `Glyphs` (take `unicode: bool`, move the `Glyphs` helper to `screens/latest.rs`); (b) move `MIN_WIDTH`/`MIN_HEIGHT` constants to a leaf (re-exported by `widgets/too_small.rs`); (c) split pure value enums (`ThemeId`, `Token`, `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `TableFeel`) and `CelebrationId`/`CelebrationFamily`/`CelebrationFamilies`/`CelebrationPicker` into clean submodules free of `ratatui`. | Small–medium (~15 files, ~300–500 lines moved) | Low — pure internal refactor, behavior unchanged |
| **2** | **Create `crates/app` (`oxysol-app`) with pure leaf/domain modules:** add `crates/app/Cargo.toml` (`oxysol-core`, `serde`, `toml`, `thiserror`, `tracing` — zero `ratatui`, zero `crossterm`), move `action`, `caps`, `clipboard`, `clock`, `dialog`, `export`, `glyph_mode`, `i18n`, `input`, `solver`, `board_entries`, and the pure value enums from PR 1. Re-export them inside `oxysol-tui` so `src/`, `xtask/`, and `tests/` need **zero** import changes yet. Update `Cargo.toml`, `tests/architecture/rules.rs`, `xtask/src/affected.rs`, and `docs/tech/architecture/packages.md`. | Medium (~40 files moved + 5 workspace/arch files) | Low–medium (careful with `include_str!` paths in `i18n` and `xtask/src/affected.rs::SITE_PAGE_SOURCES`) |
| **3** | **Move `audio`, `settings`, `console`, `storage`, `events`, `effect`, `test_doubles`, and the pure console/priority service traits** (`ConsoleDisplay`, `ConsoleFont`, `PriorityControl`, `DisplayFacts`, `FontStep`, `WindowFit`, `PriorityDeps`, `fitted_font_size`) into `oxysol-app`, re-exported through `oxysol-tui` to keep downstream callers compiling. | Medium (~45 files moved, ~6 000 prod lines) | Low–medium (verify `settings` serde compatibility tests and `storage` tests pass unchanged) |
| **4** | **Point `src/` service modules and `xtask/src/locale_diff.rs` directly at `oxysol-app`:** update `src/{about,audio,cli,clipboard,console,priority,snapshot,solver,startup_locale,storage}/**` and `xtask/src/locale_diff.rs` to import contracts from `oxysol-app` instead of `oxysol-tui`, and remove `oxysol-tui` from `xtask`'s `locale-diff` path if desired (check whether `xtask`'s `art` feature still needs `oxysol-tui` for `screenshots`/`site-pages` — it does). | Medium (~45 files, mechanical import updates) | Low |
| **5** | **Narrow `oxysol-tui`'s re-exports and update architecture contract:** drop redundant re-exports in `crates/tui/src/lib.rs` that callers now read from `oxysol-app` (preserving O-199's discipline), update `tests/architecture/rules.rs` (`TUI_PUBLIC_MODULES`, `SOURCE_RULES` forbidding `ratatui`/`crossterm` in `crates/app/src`), and update `docs/tech/architecture/{README,packages,tui,application}.md`. | Small (~10–15 files) | Low |

### Note on alternative split sequences

- **Option 1 (`app/` above `oxysol-tui`)** would still wait for O-211 and O-212, then require 2–3 PRs to widen `oxysol-tui`'s public API for all 6 screens and `Modal` (reversing O-199), 1–2 PRs to move `app/`, `terminal`, and `headless`, and 1–2 PRs to rewire `src/`, `xtask/`, and `tests/`. Because it leaves `Settings`, `Storage`, `Solver`, and `Events` in `oxysol-tui` and makes widget edits no faster, it is not sequenced in detail.
- **Option 2 (`App` below `oxysol-tui`)** is not sequenced because it requires a speculative `UiHost` trait and a deep rewrite of `BoardScreen` and 34 `app/*_tests.rs` files with no product requirement behind it.

---

## 5. Recommendation, uncertainties, and open questions

### Recommendation

**Do not split `App` out of `oxysol-tui` right now.**

1. **Finish O-211 and O-212 first.** Together with O-210 (already merged), they remove Crossterm from default `oxysol-tui`, put `ratatui` on `default-features = false`, and make the entire `oxysol-tui` crate ready for Phase 12's browser Ratatui backend (`app-web`) without a single speculative trait or public-API regression.
2. **Measure before splitting.** Run the exact edits and commands in [section 3](#3-build-time-impact-and-measurement-protocol) on a quiet machine after O-212 lands. Do not create a crate on an unmeasured speed assumption.
3. **Keep `oxysol-tui` unsplit for the 0.9 release, and let Phase 12 or measured timings decide the next step:**
   - **If Phase 12 needs Ratatui-free adapter crates** (most concretely, a Web Worker solver crate that runs `solve_query` without compiling `ratatui` and embedded UI assets, or standalone `storage-sqlite`/`storage-web` crates), adopt **Option 3** (the ~10k-prod-line Ratatui-free contracts crate below `oxysol-tui`, keeping `App`, `screens`, and `widgets` together in `oxysol-tui`).
   - **If measurements instead show that UI compilation time inside `oxysol-tui` is the dominant bottleneck** (and not linking or test execution), Option 3 will only shave off ~10–15 %. In that case, evaluate a **UI-internal split** (separating `widgets`/`theme`/`layout`/`glyphs`/`card_style`/`celebration` art from `screens`/`app`) rather than splitting `App` out of the TUI.

### What is uncertain

- **Actual build and link timings:** Because `cargo` could not be run, we do not know how much of an incremental rebuild of `oxysol-tui` is `rustc` front-end/codegen vs Windows MSVC `link.exe` vs `clippy` vs running the test suite. If linking the 161k-line test binary dominates, a small Option 3 split (~11 % fewer lines) will barely move the needle, whereas if `xtask`/adapter builds dominate, Option 3 helps more than estimated.
- **Exact post-O-212 baseline:** Dropping `ratatui`'s default features (especially `crossterm`) may itself reduce compile times for non-`terminal` builds (`xtask`, `oxysol-tui` without `terminal`); that effect cannot be known without measuring O-212.
- **Phase 12 browser architecture details (T-129):** T-129 names a browser Ratatui library and two entry points (`app-web`, `app-tui`), but has no cards yet. In particular, it is not yet decided whether `app-web` will run the solver in a separate Web Worker wasm bundle (strong case for Option 3) or share one wasm bundle with `oxysol-tui` (weak case for Option 3), or whether `src/` will be split into separate storage/audio adapter crates.
- **`UserTheme` in `app-web`:** Whether `app-web` will support loading a custom `theme.toml` (which today depends on `ratatui::style::Color` via `Swatch::ansi16`) is undecided.

### Open questions for the owner

1. **Primary motivation:** Is the main reason to revisit `oxysol-tui`'s size **incremental build/check speed during development**, or **clean crate boundaries for Phase 12 (`app-web` / `app-tui`)**? Those two goals lead to different splits (a UI-internal split for build speed vs Option 3's Ratatui-free contracts crate for Phase 12 adapters/Web Worker).
2. **Timing run:** Once O-211 and O-212 land, do you want an agent to execute the [section 3](#3-build-time-impact-and-measurement-protocol) measurements on a quiet machine and fill in the table before deciding on Option 3 or a UI split?
3. **Phase 12 solver worker:** Will `app-web` run the solver in a separate Web Worker wasm module that should avoid compiling `ratatui`, or inside the same wasm artifact as the UI? (A separate solver worker is the strongest concrete reason to extract at least `solver` + contracts into Option 3's crate.)
4. **Naming if Option 3 is ever adopted:** If a bottom Ratatui-free crate is extracted while `App` stays in `oxysol-tui`, calling that crate `oxysol-app` could mislead readers into looking for `App` there; would you prefer a name that reflects its actual contents (such as `oxysol-model` or `oxysol-contracts`), or keep `oxysol-app` and rename `App`?
