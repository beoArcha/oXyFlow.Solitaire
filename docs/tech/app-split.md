# Splitting the application out of `oxysol-tui` — analysis

Analysis for card O-203 (commit `945c88a64`, 2027-01-02). No `cargo` command was run during this analysis; all line counts, dependency edges and code boundaries come from direct inspection of the repository, and build times are left to be measured with the protocol in [section 3](#3-build-time-impact-and-measurement-protocol).

## Abstract

`oxysol-tui` grew from **108 491–111 720 physical lines** on 2026-12-18 (`e2c034281`–`02ea9abcf`) to **161 586** on 2027-01-02 (`945c88a64`) — like-for-like outside test files, from **50 552–51 917** to **74 120** (or **46 944–48 102** to **69 463** when inline `#[cfg(test)]` modules are excluded too). Most of that code is interface and rendering logic (`screens/`, `widgets/`, `celebration/` frame art, `theme/`, `layout/`, `headless/`, and UI test suites), not hidden application logic. Inside `app/` (7 632 production lines), **39 of 45 production files (holding 91.6 % of the lines)** refer to the UI at least once; at function granularity, **3 456 of 5 343 function lines (64.7 %)** belong to functions that name a UI type or field, and **874 lines** name one directly.

Because `screens/` and `widgets/` depend on `settings`, `storage`, `solver`, `events`, `audio`, `effect`, and `view`, while `app/` depends on `screens/` and `widgets/`, a single `oxysol-app` crate cannot hold both `App` and the service contracts without a cycle, a speculative trait layer over all screens and modals, or undoing O-199. Meanwhile, Phase 12 (T-129) plans to keep Ratatui in the browser (`app-web` and `app-tui`), so **O-210 (done), O-211, and O-212 already unblock sharing `oxysol-tui` across native and browser builds without moving `App`**.

## Contents

- [Recommendation](#recommendation)
- [1. Top-level modules of `oxysol-tui`](#1-top-level-modules-of-oxysol-tui)
  - [Counting method and workspace context](#counting-method-and-workspace-context)
  - [Module inventory](#module-inventory)
  - [The mixed modules and where the line runs through them](#the-mixed-modules-and-where-the-line-runs-through-them)
- [2. Architectural options for `oxysol-app`](#2-architectural-options-for-oxysol-app)
  - [Option 1: `oxysol-app` above `oxysol-tui`](#option-1-oxysol-app-above-oxysol-tui)
  - [Option 2: `oxysol-app` below `oxysol-tui` holding `App`](#option-2-oxysol-app-below-oxysol-tui-holding-app)
  - [Option 3: Small Ratatui-free contracts crate below `oxysol-tui`](#option-3-small-ratatui-free-contracts-crate-below-oxysol-tui)
  - [Option 4: Do nothing beyond O-211 and O-212](#option-4-do-nothing-beyond-o-211-and-o-212)
  - [Cheaper and horizontal alternatives](#cheaper-and-horizontal-alternatives)
  - [Comparison of options](#comparison-of-options)
  - [What makes a split fail: cycles, Ratatui and Crossterm leaks, and coupled tests](#what-makes-a-split-fail-cycles-ratatui-and-crossterm-leaks-and-coupled-tests)
  - [How each option serves Phase 12](#how-each-option-serves-phase-12)
- [3. Build-time impact and measurement protocol](#3-build-time-impact-and-measurement-protocol)
  - [Exact edits and commands to measure today's state](#exact-edits-and-commands-to-measure-todays-state)
  - [Measurement table (to be measured)](#measurement-table-to-be-measured)
  - [Reasoned expectation (qualitative direction only)](#reasoned-expectation-qualitative-direction-only)
  - [Decision threshold for build speed](#decision-threshold-for-build-speed)
- [4. Pull request sequence and ordering with O-211 and O-212](#4-pull-request-sequence-and-ordering-with-o-211-and-o-212)
  - [Where O-211 and O-212 belong](#where-o-211-and-o-212-belong)
  - [Pull requests if Option 3 is chosen later](#pull-requests-if-option-3-is-chosen-later)
  - [Note on other split sequences](#note-on-other-split-sequences)
- [5. What is uncertain and open questions for the owner](#5-what-is-uncertain-and-open-questions-for-the-owner)
  - [What is uncertain](#what-is-uncertain)
  - [Open questions for the owner](#open-questions-for-the-owner)

---

## Recommendation

**Do not split `App` out of `oxysol-tui` now.** Keep `oxysol-tui` whole for the 0.9 release, finish O-211 and O-212 first, and only split a crate when a concrete measured or Phase 12 trigger fires:

| Reason / trigger | What to do | When |
|---|---|---|
| Default path (Phase 10 / 0.9 release) | **Option 4:** keep `oxysol-tui` unsplit; land O-211 and O-212, then run the [section 3](#3-build-time-impact-and-measurement-protocol) timing protocol. | Now (Phase 10) |
| Phase 12 needs a standalone browser Web Worker solver without `ratatui` or embedded UI assets | Extract **only `solver.rs`** (285 prod lines; depends only on `oxysol-core` and `serde`) into a small solver-query crate (or into `oxysol-core`). | Phase 12, if `app-web` uses a separate solver worker |
| Phase 12 splits platform adapters (`storage`, `audio`, `clipboard`, `exporter`) into separate Ratatui-free crates | **Option 3:** extract the Ratatui-free contracts/settings crate below `oxysol-tui` (5 PRs after O-212), keeping `App`, `screens`, and `widgets` in `oxysol-tui`. | Phase 12, only if separate adapter crates are actually created |
| Post-O-212 measurements meet the [build-speed threshold](#decision-threshold-for-build-speed) on screen or `app/` edits | Prototype the **horizontal UI split** (`widgets` + transitive deps below vs `screens` + `app` + `terminal` + `headless` above) and measure before committing to it. | After O-212 timing run, only if the threshold is crossed |

---

## 1. Top-level modules of `oxysol-tui`

### Counting method and workspace context

All counts were collected on commit `945c88a64` (2027-01-02) with a static Python scan of every `.rs` file:

- **Physical lines** count newline-delimited lines (`str.splitlines()`), matching `wc -l`.
- **Excluding test files only** removes paths matched by `xtask/src/lint/mod.rs::is_test_path` (`tests.rs`, `*_tests.rs`, or files under `tests/`, `*_tests/`, or `test_support/`). On `945c88a64`, `crates/tui/` has **74 120** lines outside test files (up from **50 552** at `e2c034281` to **51 917** at `02ea9abcf` on 2026-12-18 — matching O-203's "51 000 outside the tests").
- **Excluding test files and inline `#[cfg(test)]` modules** also strips brace-matched inline `#[cfg(test)] mod <name> { ... }` blocks (68 blocks, 4 619 lines in `crates/tui/src/`, plus 38 lines in `build_support.rs`). On that stricter basis, `crates/tui/` grew from **46 944–48 102** (2026-12-18) to **69 463** (`945c88a64`). Small `#[cfg(test)]` helper items and fields inside production structs (122 short items in `crates/tui/src/`) stay in the production column.
- **Code LOC** (`xtask/src/lint/loc.rs`: non-blank, non-comment lines) is included in the workspace table below.
- **`#[cfg(feature = "dev")]` modules** (`click_targets`, `headless`, `trace`, and `test_doubles` under `any(test, feature = "dev")`) are counted as production lines in their module rows.

Workspace size on commit `945c88a64`:

| Package / area | Total physical lines | Excl. test files only | Excl. test files & inline tests | Test physical (incl. inline) | Production code LOC | Share of workspace |
|---|---:|---:|---:|---:|---:|---:|
| `oxysol-tui` (`crates/tui/`) | **161 586** | **74 120** | **69 463** | **92 123** | **58 584** | **51.3 %** |
| `oxysol-core` (`crates/core/`) | 60 527 | 28 621 | 26 910 | 33 617 | 21 725 | 19.2 % |
| Workspace `tests/` | 24 774 | 0 | 0 | 24 774 | 0 | 7.9 % |
| `xtask` (`xtask/`) | 22 085 | 12 801 | 12 164 | 9 921 | 10 649 | 7.0 % |
| `oxysol` (`src/`) | 20 069 | 11 677 | 10 693 | 9 376 | 8 877 | 6.4 % |
| `oxysol-audio` (`crates/audio/`) | 10 082 | 4 273 | 4 082 | 6 000 | 3 521 | 3.2 % |
| `oxysol-mst` (`crates/mst/`) | 5 939 | 3 810 | 3 810 | 2 129 | 3 437 | 1.9 % |
| `oxysol-mcp` (`dev/mcp-server/`) | 4 909 | 2 723 | 2 638 | 2 271 | 2 223 | 1.6 % |
| `oxysol-music` (`crates/music/`) | 3 534 | 1 806 | 1 718 | 1 816 | 1 434 | 1.1 % |
| `oxysol-snapshot` (`dev/snapshot/`) | 1 190 | 822 | 822 | 368 | 694 | 0.4 % |
| **Workspace total** | **314 695** | **140 653** | **132 300** | **182 395** | **111 144** | **100.0 %** |

### Module inventory

Every top-level module declared in `crates/tui/src/lib.rs` (39 `mod` declarations plus `lib.rs`), followed by the build script files outside `src/`. Production lines exclude both test files and inline `#[cfg(test)]` modules; dependencies reflect **production code only**. Abbreviations: `core` = `oxysol_core`, `ct` = `ratatui::crossterm`, `rat` = `ratatui` (non-crossterm), `embed` = `include_str!` / `include!(OUT_DIR)`.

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
| `widgets` | private | 31 847 | 16 357 | 15 490 | `core`, `ct`, `rat`, `std::time` | 22 modules (everything below `screens`) | Mixed |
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
| Pure Terminal | 7 | 3 515 | 2.2 % | 1 797 | 2.6 % | 1 718 |
| Mixed (line runs through module) | 14 | 142 357 | 88.2 % | 60 866 | 87.8 % | 81 491 |
| Dev / Test harnesses | 5 | 8 382 | 5.2 % | 1 597 | 2.3 % | 6 785 |
| **Total `crates/tui/src/`** | **40** | **161 431** | **100.0 %** | **69 348** | **100.0 %** | **92 083** |

Note on `i18n/flags.rs` (222 prod lines): it stores 4 × 4 `[u8; 3]` RGB pixel arrays with zero `ratatui` dependency (hence Application), though its only consumer is `widgets/language_picker/draw.rs`.

### The mixed modules and where the line runs through them

Fourteen top-level entries sit across the application/terminal line:

1. **`app/` (7 632 prod / 24 036 total) — core entanglement.**
   - **39 of 45 production files, holding 6 993 of 7 632 lines (91.6 %), refer to the UI at least once.** Counting more finely inside function bodies, functions that name a UI type or field (`Screens`, `Modal`, `overlay`, `Theme`, `Glyphs`, `ViewCtx`, `ratatui`, `crossterm`, `self.screens`/`overlays`/`view`) hold **3 456 of 5 343 function lines (64.7 %)**, and **874 non-comment lines** name one directly.
   - *Pure application code (6 decoupled files, 639 prod lines, plus pure logic interleaved in `deals`, `winnable`, `best_move`, `search`, `persist`, `records`, `seasons`, `effects/{lifecycle,settings}`, `display`, `font`, `deps`):* `app/services.rs` (111L), `app/saves.rs` (280L), `app/events_state.rs` (72L), `app/priority.rs` (89L), `app/ascii_run.rs` (21L), `app/menu_cues/changes.rs` (66L); service traits `ConsoleDisplay`, `DisplayFacts`, `DisplayDeps`, `WindowFit` (`app/display.rs`), `ConsoleFont`, `FontStep`, `NullConsoleFont`, `fitted_font_size` (`app/font.rs`), `PriorityControl`, `PriorityDeps` (`app/priority.rs`), `Deps` (`app/deps.rs`).
   - *Terminal / Ratatui / screen-and-modal orchestration:* `app.rs` (owns `Screens`, `Overlays`, `View`), `app/screen.rs` (`Screens`/`Active`/`ActiveMut`, `Frame`/`Rect`/`KeyEvent`/`MouseEvent`), `app/draw.rs` (`Frame`, `Block`, `glyphs::make_signs_plain`, `block_pointer::draw`), `app/overlays.rs`, `app/modal.rs`, `app/dock.rs` (`Modal`, `TextDialog`, `DockState`, `FooterMap`, `Rect`, `overlay::dock::split_for`, `overlay::guide_window::{line_count, text_rows_in}`), `app/event.rs` (`after_resize` calls `BoardScreen::chrome_at`), `app/quit.rs`, `app/menu_cues.rs`, `app/font.rs::font_step_for_key`, `app/view.rs::hover_cell`, and `app/snapshot/` (674 prod lines under `dev`).

2. **`screens/` (19 892 prod / 58 315 total) — UI screens plus board session controller.**
   - All six screens mix state/input handling with Ratatui `draw(frame, area, ctx)` (41 of 119 prod files import `ratatui`, 18 import `crossterm`).
   - The sharpest seam is inside **`screens/board/`** (6 769 prod / 22 609 total): 22 files (~4 100 prod lines) have zero `ratatui` and run game interaction over `Session`, `GameClock`, `AssistTally`, `DealCheck`, and `Finishing` (`commands.rs`, `moves.rs`, `hint.rs`, `finish.rs`, `assist.rs`, `choices.rs`, `counters.rs`, `guidance.rs`, `guidance_parts.rs`, `marks.rs`, `moves_reasons.rs`, `moves_panel/entries.rs`, `now.rs`, `play_code.rs`, `rows.rs`, `status.rs`, `targets.rs`, `win_told.rs`, `window_views.rs`, `winnable.rs`); 12 files (`state.rs::Drawn`, `WorkHits`, `view.rs`, `header.rs`, `controls.rs`, `cursor.rs`, `mouse.rs`, `moves_panel.rs`, `close_gaps_slot.rs`, `redeal_slot.rs`, `latest.rs`, `guide_view.rs`, `mod.rs`) render frames and map cells.

3. **`widgets/` (16 357 prod / 31 847 total) — rendering widgets plus modal dialog state and flow.**
   - Most widgets (`card/`, `controls/`, `aura.rs`, `block_pointer.rs`, `edge.rs`, `footer.rs`, `guide/`, `language_picker/`, `logo.rs`, `menu_list.rs`, `moves/`, `pile.rs`, `scrollbar.rs`, `slider.rs`, `sound_row.rs`, `too_small.rs`) are terminal rendering and hit-testing.
   - However, **`widgets/overlay/`** (10 728 prod / 8 777 test lines) owns modal dialog state and interaction flow (`Modal`, `TextDialog`, `WinDialog`, `QuickOptions`, `PlayerWindow`, `HelpWindow`, `GuideWindow`, `MovesWindow`, `DockState`), and **17 production files** under `widgets/overlay/` return or construct `Effect` (`command_line.rs`, `dock.rs`, `graphics_check.rs`, `guide_window.rs`, `help_keys.rs`, `how_to_play/mod.rs`, `mod.rs`, `modal.rs`, `moves_window.rs`, `nav.rs`, `no_moves.rs`, `player_window.rs`, `player_window/input.rs`, `quick_buttons.rs`, `quick_options.rs`, `text_dialog.rs`, `win.rs`). In addition, `widgets/too_small.rs::{MIN_WIDTH, MIN_HEIGHT}` is read by `app/font.rs::fitted_font_size`, and `widgets/solver_work.rs` (180L) has zero `ratatui`.

4. **`settings/` (2 860 prod / 5 712 total) — Application settings with 3 visual-type edges.**
   - Zero direct `ratatui` or `crossterm` imports, but `Settings` stores and re-exports types from `theme` (`ThemeId`, `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `TableFeel`, `Token`), `layout` (`InterfaceSize`, `CardSize`, `SIZES`), and `celebration` (`CelebrationFamily`, `CelebrationFamilies`).

5. **`celebration/` (5 281 prod / 7 073 total) — small Application ID/picker, large Terminal art.**
   - *Application (~360 prod lines):* `CelebrationId` (`celebration.rs:45-128`), `CelebrationFamily` / `CelebrationFamilies` (`celebration/family.rs`, 147L), `CelebrationPicker` (`celebration/picker.rs`, 89L), and `playback.rs` (31L).
   - *Terminal (~4 920 prod lines):* `CelebrationFrame`, `CelebrationSpec`, `REGISTRY` (`celebration.rs:130-293`), `SceneArea { cells: Rect, token: Token }` (`celebration/scene.rs`, 41L), and 20 ASCII/Unicode animation frame files.

6. **`theme/` (3 755 prod / 6 058 total) — Terminal palettes with setting-value enums at the top.**
   - *Pure setting enums (~200 prod lines):* `ThemeId` (`theme/mod.rs:51-145`, **except** `ThemeId::palette(self) -> Palette` at line 110, which returns `Palette` containing `ratatui::style::Color`, and `ThemeId::contrast_target(self)` at line 130, which reads `theme/contrast.rs`), `Token` (`theme/palette.rs:9-62`), `CardBack` (`card_back.rs`), `CardFaceTint` (`card_face.rs`), `ColorVision` (`color_vision.rs`), `TableColour` (`table.rs`), and `TableFeel` (`table_feel.rs`).
   - *Terminal palette resolution & styling (~3 555 prod lines):* `Theme`, `Palette`, `Swatch { rgb, ansi16: Color }`, `UserTheme` (`manifest.rs`), ANSI/vision/low-vision remaps, and `table_feel.rs` (`Buffer`, `Rect`, `Color`, `Style`).

7. **`layout/` (2 418 prod / 4 712 total) — Terminal geometry with pure scale/size tables.**
   - *Pure scale and card-size data (zero `ratatui`, 822 prod lines):* `layout/scale.rs` (`InterfaceSize`, `Scale`, 270L), `layout/scale_table.rs` (`SCALES`, 240L — required by `InterfaceSize::scale()` at `scale.rs:27`), `layout/size.rs` (`CardSize`, `SIZES`, 122L), `layout/fan.rs` (189L).
   - *Terminal cell layout (`ratatui::layout::*`, 1 596 prod lines):* `mod.rs`, `chrome.rs`, `columns.rs`, `fans.rs`, `grid.rs`, `pyramid.rs`, `tripeaks.rs`.

8. **`events/` (542 prod / 1 028 total) — Application, with one Terminal method.**
   - Everything is pure application logic except **`events/achievements.rs:48-56`**: `LatestAchievement::text(&self, glyphs: &Glyphs)` imports `crate::glyphs::Glyphs` only to check `glyphs.unicode`.

9. **`input/` (515 prod / 1 270 total) — Application key map over Crossterm types (until O-211).**
   - Zero non-Crossterm `ratatui` imports; once **O-211** replaces `ratatui::crossterm::event::*` with project-owned types, `input/` has no terminal library dependency.

10. **`terminal.rs` (231 prod / 480 total) — generic loop vs real terminal (split by O-212).**
    - `step` and `drive` (36L, lines 169–203) are backend-agnostic; `GameMode`, `TerminalGuard`, `enter_game_mode`, `restore_terminal`, `translate`, `read_input`, `run` (~195L) use `CrosstermBackend`, `ratatui::crossterm`, and `cfg!(windows)`.

11. **`game_ui/` (1 101 prod / 1 522 total) — pure localization/rules tables + one `BoardLayout` field.**
    - Only `FamilyUi::board: &'static dyn BoardLayout` (`game_ui.rs:42-46`) pulls in `layout`.

12. **`announce.rs` (103 prod / 125 total) — Application text builder + one constant.**
    - Only `use crate::layout::grid::GRID_COLS;` (`announce.rs:8`, value `5`) touches `layout`.

13. **`view.rs` (70 prod / 70 total) — Application-to-Terminal bridge struct.**
    - `SavedSummary`, `PlayingSample`, `PlayingPiece` are pure application data; `ViewCtx<'a>` bundles them with `theme: &'a Theme`, `glyphs: &'a Glyphs`, `pointer`, and `keys_covered`.

14. **`lib.rs` (109 prod / 109 total) — crate root.**
    - Re-exports both application contracts and terminal entry points.

---

## 2. Architectural options for `oxysol-app`

The intra-crate module graph (acyclic and enforced by `tests/architecture/cycles.rs` under T-97) forms three bands:

```text
  Top band:     terminal (0.2k) ──▶ app (7.6k prod) ◀── headless (1.3k, dev)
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
                 caps, action, board_entries, glyph_mode (~5–10.8k prod)
                                       │
                                       ▼
                                  oxysol-core
```

Application concerns sit at **opposite ends** of this stack: contracts, settings, events, solver queries, and `i18n` live at the **bottom** (imported by `screens` and `widgets`), while `App` sits at the **top** (importing `screens` and `widgets`).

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

- **Placement:** `App` (`app.rs` + `app/*`), `headless/` (under `dev`), and optionally `terminal.rs` move to `oxysol-app`. `Settings`, `Storage`, `Audio`, `Clipboard`, `Exporter`, `Solver`, `events/`, `Effect`, `ViewCtx`, `Action`, and `i18n` **must stay in `oxysol-tui`** because `screens/` and `widgets/` import them (moving them up creates a cycle).
- **Why it fails:**
  1. Moves only ~9.1k production lines (~28.1k total), leaving ~60.2k production / ~133k total lines — and **every application contract** — inside `oxysol-tui`.
  2. **Undoes O-199:** `oxysol-tui` must re-expose `pub` APIs for all 6 screens (`BoardScreen` alone exposes `begin`, `resize`, `chrome_at`, `guide_content`, `quick_view`, `window_entries`, `win_summary`, `scale_at`, `take_cues`, `resume_clock`, `pause_clock`, `forget_drag`, `carrying`, `announce_full_screen_hint`, `set_deal`, `set_here`, `play_code`, ...), `Modal`, `overlay::*`, `DockState`, `FooterMap`, `too_small`, `block_pointer`, `glyphs::make_signs_plain`, `ViewCtx`, and `Effect`.
  3. **`oxysol-app` still depends on `ratatui`:** `app/draw.rs` (`Frame`, `Block`), `app/{dock,overlays,event,screen,view,player,snapshot/types}.rs` (`Rect`, `Frame`), and `headless/` (`Terminal<TestBackend>`, `Buffer`).
  4. Widget and screen edits still rebuild `oxysol-tui`, then `oxysol-app`, then `oxysol`.

### Option 2: `oxysol-app` below `oxysol-tui` holding `App`

Placing both `App` and all contracts in a Ratatui-free `oxysol-app` below `oxysol-tui` (`oxysol` → `oxysol-tui` → `oxysol-app` → `oxysol-core`):

```mermaid
flowchart TD
    bin["oxysol"] --> tui["oxysol-tui<br/>screens, widgets, theme, layout, glyphs, terminal"]
    tui --> app["oxysol-app<br/>App&lt;V&gt;, settings, storage, solver, events, audio, i18n"]
    app --> core["oxysol-core"]
    bin --> app
    bin --> core
```

- **What would have to become generic:** `App` would become `App<V: UiHost>` (or inject trait objects for all 6 screens and all 7 modal types). Because `BoardScreen` (`screens/board/state.rs:106`) owns `Option<Session>` and `GameClock`, either `Session` moves out of `BoardScreen` (rewriting `screens/board/*` — 6 769 prod + 15 840 test lines) or `UiHost` mirrors dozens of board methods.
- **Why it fails:**
  1. **Speculative abstraction:** There is no non-Ratatui renderer planned (T-129 keeps Ratatui in the browser). Inventing a 30+-method `UiHost` trait solely to invert `App → Screens` violates `AGENTS.md` and `architecture/README.md`.
  2. **Breaks tests across the seam:** 34 of 53 `app/*_tests.rs` files assert on `Modal`, `screens`, or `widgets`; moving `App` below `oxysol-tui` forces either leaving those tests in `oxysol-tui` or rewriting them against `UiHost` mocks.

### Option 3: Small Ratatui-free contracts crate below `oxysol-tui`

Extracting only the Ratatui-free foundation below `oxysol-tui` (`oxysol` → `oxysol-tui` → `oxysol-app` → `oxysol-core`), keeping `App`, `screens`, and `widgets` concrete inside `oxysol-tui`:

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

- **Size moved out of `oxysol-tui`:** **~10 800 production lines (~17 000 total lines)** — 18 whole modules (9 330 prod / 15 512 total), plus `layout/{scale,scale_table,size}.rs`, `theme/{card_back,card_face,color_vision}.rs`, and `celebration/{family,picker}.rs` (969 prod), plus extracted enums and service traits (~475 prod). `oxysol-tui` shrinks from 69 463 prod / 161 586 total to **~58 700 prod / ~144 600 total** (~84.5 % of prod / ~89.5 % of total).

Exact boundary placement for Option 3:

| Concern | Target crate | Exact files, types, and boundary adjustments |
|---|---|---|
| **`App` shell** | `oxysol-tui` (stays) | `app.rs` and `app/*` stay concrete over `Screens` and `Overlays`; nothing is made artificially generic. |
| **Service contracts** | `oxysol-app` | `storage.rs`, `audio.rs`, `clipboard.rs`, `export.rs`, `console.rs`, and the pure traits moved out of `app/{display,font,priority}.rs` (`ConsoleDisplay`, `NullConsoleDisplay`, `DisplayFacts`, `WindowFit`, `ConsoleFont`, `FontStep`, `NullConsoleFont`, `PriorityControl`, `NullPriority`, `PriorityDeps`, `fitted_font_size`, using `MIN_WIDTH`/`MIN_HEIGHT` moved out of `widgets/too_small.rs`). |
| **`Settings` & its value enums** | `oxysol-app` | `settings.rs` and all 23 submodules; `layout/{scale,scale_table,size}.rs` (`InterfaceSize`, `Scale`, `SCALES`, `CardSize`, `SIZES` — `InterfaceSize::scale()` pulls in `scale_table.rs`); `celebration/{family,picker}.rs` and `CelebrationId`; `theme/{card_back,card_face,color_vision}.rs`, `ThemeId`, `Token`, `TableColour`, `TableFeel`. **Required decoupling:** `ThemeId::palette(self) -> Palette` (`theme/mod.rs:110`, which returns `ratatui::style::Color` via `Swatch::ansi16`) must become a free function `theme::palette_of(id)` in `oxysol-tui`, and `ThemeId::contrast_target(self)` (`theme/mod.rs:130`) either becomes a free function too or takes `MIN_TEXT_CONTRAST`/`MIN_HIGH_CONTRAST` with it. |
| **Events & observers** | `oxysol-app` | `events/{mod,achievements,counters,log,notice}.rs`. **Required decoupling:** `LatestAchievement::text(&self, glyphs: &Glyphs)` (`events/achievements.rs:48`) must take `unicode: bool` (or move to `screens/latest.rs`). |
| **Solver queries** | `oxysol-app` (types) + `oxysol-tui` (UI) | `solver.rs` (`Query`, `Answer`, `Lane`, `Proof`, `DealCheck`, `Win`, `Solver`, `NullSolver`, `SyncSolver`, `solve_query`, `prove`, `solver_covers`, `slow_to_prove`) moves with zero changes; `app/{solver_state,deals,search,winnable,best_move,work}.rs` stay in `oxysol-tui`. |
| **Actions, dialogs, effects, `i18n`, `clock`, `caps`, `input`** | `oxysol-app` | `action/`, `dialog.rs` (`DialogRequest<E>` stays generic over `E`), `effect.rs`, `i18n/` (with embedded `locales/*/*.toml`), `clock.rs`, `caps.rs`, `glyph_mode.rs`, `board_entries/`, `test_doubles.rs` (under `dev`), and — after O-211 — `input/`. |
| **What stays generic** | Both | Existing `Box<dyn ...>` service traits (`Storage`, `Audio`, `Solver`, `Clipboard`, `Exporter`, `ConsoleDisplay`, `ConsoleFont`, `PriorityControl`, `Observer`), `Clock`, and `DialogRequest<E>`. |
| **Loose end (`UserTheme`)** | `oxysol-tui` | `UserTheme` (`src/theme.rs` / `theme/manifest.rs`) carries `Palette` → `Swatch { ansi16: ratatui::style::Color }` and stays in `oxysol-tui` alongside `Deps` unless `ansi16` becomes a local 16-variant enum. |

- **Strengths:** Cargo and `tests/architecture/rules.rs` enforce zero `ratatui`/zero `crossterm` on all contracts and settings; zero speculative traits; `src/` service modules and `xtask/src/locale_diff.rs` depend only on `oxysol-app` + `oxysol-core`.
- **Real costs (often understated):**
  1. **Public-surface trade-off against O-199:** While `oxysol-tui`'s own external API stays narrow, **165 distinct currently crate-private `(module, item)` pairs** (from private modules `action`, `board_entries`, `clock`, `console`, `dialog`, `effect`, `events`, `glyph_mode`, `input`, `solver`, `storage`, plus `pub(crate)` items in `settings`, `i18n`, and `audio`) must become `pub` on `oxysol-app` so `oxysol-tui` can import them. That weakens dead-code detection across the boundary in the same way O-199 sought to eliminate, just on `oxysol-app` instead of `oxysol-tui`.
  2. **Tests that cannot simply move:** `events/tests.rs:9` and `events/achievements_tests.rs:11` call `crate::test_support::capture_logs` (which stays in `oxysol-tui`); `settings/seasons/tests.rs:3,8` imports `crate::card_style::CardStyles` and `crate::theme::Theme`; `i18n/tests.rs:7` imports `crate::announce::{card_name, pile_name}`; and `i18n.rs:135` defines `#[cfg(test)] pub(crate) struct TestCatalogGuard`, which is used by `wide_locale_tests.rs` in `oxysol-tui` and becomes invisible across a crate boundary unless gated behind a `dev` feature. Each of these tests must either stay in `oxysol-tui` (as cross-crate integration tests) or have its helper duplicated/feature-gated.
  3. **Leaves `App` and ~85 % of production lines in `oxysol-tui`.**

### Option 4: Do nothing beyond O-211 and O-212

Keep `oxysol-tui` as one crate, execute **O-211** (own key/mouse types) and **O-212** (`terminal` feature + `ratatui` with `default-features = false`), and continue enforcing intra-crate boundaries via `tests/architecture/cycles.rs` (T-97) and `TUI_PUBLIC_MODULES` (O-199). Zero churn beyond planned Phase 10 work, zero new `pub` surface, and full compatibility with Phase 12's Ratatui-in-the-browser plan.

### Cheaper and horizontal alternatives

Two targeted splits solve specific problems better than Options 1–3:

1. **Tiny solver-query crate (for a Phase 12 Web Worker only):** `crates/tui/src/solver.rs` (285 prod / 470 total lines) depends **only** on `oxysol-core` and `serde` — zero intra-crate dependencies. If Phase 12 runs the solver in a separate Web Worker wasm bundle, extracting only `solver.rs` (or moving `Query`/`Answer`/`Lane`/`Proof`/`solve_query` into `oxysol-core`) gives the worker everything it needs without moving `settings`, `storage`, `events`, `i18n`, or opening 165 `pub` items. A Web Worker solver is therefore **not** a reason to adopt all of Option 3.
2. **Horizontal UI split without traits (for build speed only):** Taking the exact transitive closure of `widgets/` gives a clean, cycle-free cut with **zero new traits**:
   - *Lower crate (`widgets` + all 28 modules it transitively depends on: `action`, `audio`, `board_entries`, `caps`, `card_style`, `celebration`, `click_targets`, `clock`, `console`, `dialog`, `effect`, `events`, `export`, `game_ui`, `glyph_mode`, `glyphs`, `i18n`, `input`, `layout`, `mouse`, `settings`, `solver`, `storage`, `text`, `theme`, `trace`, `view`, `wgl4`):* **39 652 production lines** (**69 774** total).
   - *Upper crate (`screens`, `app`, `terminal`, `headless` = 29 027 prod lines; plus `announce`, `clipboard`, `test_doubles` = **29 587 production lines** / **87 059** total, plus 4 489 lines of `accessibility_tests`/`test_support`/`wide_locale_tests`):* edits to `screens/` or `app/` skip rebuilding the ~40k-prod-line lower crate.
   - *Trade-off:* still exposes `widgets/` and all lower modules as `pub` across the crate boundary (wider `pub` surface than Option 3), and edits to `widgets/` rebuild both crates. Worth prototyping **only** if post-O-212 measurements cross the build-speed threshold in [section 3](#decision-threshold-for-build-speed).

### Comparison of options

| Criterion | Option 1 (`app` above `tui`) | Option 2 (`app` + contracts below `tui`) | Option 3 (contracts below `tui`) | Option 4 (O-211 + O-212 only) | Horizontal UI split (`widgets` below `screens`/`app`) |
|---|---|---|---|---|---|
| Dependency direction | `oxysol → app → tui → core` | `oxysol → tui → app → core` | `oxysol → tui → app → core` | `oxysol → tui → core` | `oxysol → upper → lower → core` |
| Lower / extracted crate free of `ratatui`? | No | Only via `UiHost` trait | **Yes** (enforced by Cargo) | N/A | No |
| Largest remaining crate (prod / total) | ~60.2k / ~133k | ~52k / ~120k | ~58.7k / ~144.6k | 69.5k / 161.6k | ~39.7k / ~87k |
| New internal `pub` surface vs O-199 | Wide (all screens & modals) | Wide (30+-method `UiHost`) | Moderate–wide (**165** imported pairs) | **None** | Wide (`widgets` + all lower layers) |
| Speculative abstractions needed? | None | **Large** (`UiHost` + `BoardScreen` split) | **None** | **None** | **None** |
| Moves `Settings`, `Storage`, `Solver`, `Events`? | **No** (cycles) | Yes | **Yes** | No | Stays in lower crate |
| Cross-crate test friction | Medium | High (34 `app` test files) | Low–medium (4 test files + `TestCatalogGuard`) | **None** | Low–medium (`test_support`) |
| Build-time direction on widget edit | Unchanged / slower (`oxysol`) | Faster (UI crate smaller) | Slightly faster | Baseline (post-O-212) | Unchanged / slower (both crates rebuild) |
| Build-time direction on screen / `app/` edit | Faster for `app/`, unchanged for `screens/` | Unchanged (both rebuild) | Slightly faster | Baseline (post-O-212) | **Faster** (skips 39.7k lower crate) |
| Effort (PRs after O-212) | 6–8 PRs | 15+ PRs | 5 PRs | 0 PRs | 4–6 PRs |

### What makes a split fail: cycles, Ratatui and Crossterm leaks, and coupled tests

1. **Structural cycle between `App` and the contracts:** `screens/` and `widgets/` import `settings`, `storage`, `solver`, `events`, `audio`, `effect`, `view`, `dialog`, `action`, `console`, `clock`, `caps`, `i18n`, `board_entries`; `app/` imports `screens/` and `widgets/`. Thus `App` and the contracts cannot share one crate without either keeping `screens/` + `widgets/` with them or inventing Option 2's `UiHost` trait.
2. **Smaller cycle traps under Option 3:**
   - `settings` → `layout::{InterfaceSize, CardSize, SIZES}` → `layout/scale_table.rs::SCALES` (must move before `settings`).
   - `settings` → `theme::ThemeId` → `ThemeId::palette()` → `Palette` / `ratatui::style::Color` (`theme/mod.rs:110`, must become a free function in `oxysol-tui`).
   - `events/achievements.rs:10` → `glyphs::Glyphs` → `card_style` + `ratatui::buffer::Buffer` + `BorderType`.
   - `app/font.rs:10` → `widgets/too_small.rs::{MIN_HEIGHT, MIN_WIDTH}` (constants `30`, `100`, T-11).
   - `card_style.rs:14` → `settings::defaults::cards::{BACK_STYLE, FRONT_STYLE}` and `theme::Token` (acyclic only when `card_style` stays above `oxysol-app`).
   - `announce.rs:8` → `layout::grid::GRID_COLS` (`5`).
3. **Ratatui types inside application state:** `Frame` and `Block` (`app/draw.rs`, `app/screen.rs`); `Rect` (`app/{view,event,overlays,dock,player,snapshot/types}.rs`, `screens/board/state.rs`, `celebration/scene.rs`); `Color` (`theme/palette.rs::Swatch::ansi16` → `UserTheme`); `Buffer` and `BorderType` (`glyphs.rs`); `Span` (`text.rs::width`, T-62).
4. **Crossterm types everywhere (until O-211):** **60 production files** and **205 test files** in `crates/tui/src/`, plus `src/dev_bridge/`, `xtask/src/{screenshots,site_pages}/`, and `tests/` via `pub use ratatui::crossterm;` (`lib.rs:84`).
5. **Coupled tests:** 34 of 53 `app/*_tests.rs` files touch `screens`, `widgets`, or `Modal` (39 use `crossterm`, 11 use `ratatui`, 3 render on `TestBackend`); `headless/`, `accessibility_tests/`, `wide_locale_tests/`, `test_support/`, `tests/e2e/`, and `tests/integration/` drive `App` + `TestBackend` together (T-12). Under Option 3, `events/{tests,achievements_tests}.rs`, `settings/seasons/tests.rs`, `i18n/tests.rs`, and `wide_locale_tests.rs` (`TestCatalogGuard`) also cross the split seam.
6. **Build scripts, embedded assets, and workspace checks:** `crates/tui/build.rs` embeds `assets/cards/**` for `card_style` (stays in `oxysol-tui`); `i18n` embeds `locales/*/*.toml` and `theme` embeds `assets/themes/*.toml`; any new crate must also update `Cargo.toml`, `tests/architecture/rules.rs`, `xtask/src/affected.rs` (`DEPENDENTS`, `owners`, `SITE_PAGE_SOURCES`), and `docs/tech/architecture/packages.md`.

### How each option serves Phase 12

Decision T-129 plans a Phase 12 WebAssembly build using a browser terminal library for Ratatui with two entry points, `app-web` and `app-tui`. Inspecting `crates/tui/src/` shows only three native-only obstacles today:

1. `ratatui::crossterm` — removed from default `oxysol-tui` by **O-211 + O-212**.
2. `std::time::Instant` — already isolated to `crates/tui/src/clock.rs:6` by **O-210** (one-line target swap for `wasm32`).
3. `terminal.rs` (`std::io::stdout()`, `cfg!(windows)`) — gated behind feature `terminal` by **O-212**.

Production code in `crates/tui/src/` already forbids `std::fs`, `std::env`, `std::net`, `std::process`, and `std::thread` (`tests/architecture/rules.rs::SOURCE_RULES`). Therefore:

- **Option 4 (O-211 + O-212 + a 1-line `clock.rs` wasm swap) already lets `app-tui` and `app-web` share the whole `oxysol-tui` crate.** Because `app-web` still renders through Ratatui, Option 2 is unnecessary.
- **If `app-web` runs the solver in a Web Worker** (avoiding main-thread stalls of up to 10 s, T-100), extracting **only `solver.rs`** (285 prod lines) avoids pulling `ratatui`, 16 locales, 13 themes, and 12 celebration animations into the worker bundle.
- **Option 3** only adds value in Phase 12 if `app-tui` and `app-web` split platform adapters (`storage`, `audio`, `clipboard`, `exporter`) into separate workspace crates that should not depend on `oxysol-tui`.

---

## 3. Build-time impact and measurement protocol

No `cargo` command was run during this analysis, so **zero build times were measured**.

### Exact edits and commands to measure today's state

Run on an idle machine with `sccache` / compiler wrappers **disabled** (`$env:RUSTC_WRAPPER = ""` in PowerShell, or `RUSTC_WRAPPER=` on POSIX; record the host CPU, OS, and `rustc -V`).

**Warm-up (once before timing, populating check, test, and binary artifacts):**

```powershell
$env:RUSTC_WRAPPER = ""
cargo check -p oxysol-tui --features dev --all-targets
cargo test -p oxysol-tui --features dev --tests --no-run
cargo build -p oxysol
cargo test --workspace --features xtask/art --no-run
```

**Four benchmark locations, each with three distinct rustfmt- and clippy-clean 1-line edits** (one fresh edit per timed iteration `i = 1, 2, 3`, so neither `rustc` incremental caching nor `sccache` turns iteration 2 or 3 into a no-op; `std::hint::black_box` consumes its value so `let_underscore_must_use` and `clippy::identity_op` stay clean while changing MIR/codegen):

1. **Widget (`W`)** — `crates/tui/src/widgets/slider.rs`, line 24 (`track_text`, currently `let track_width = track_width.max(1);`):
   - Iter 1: `let track_width = std::hint::black_box(track_width).max(1);`
   - Iter 2: `let track_width = std::hint::black_box(track_width.max(1));`
   - Iter 3: `let track_width = track_width.max(std::hint::black_box(1));`
2. **Screen (`S`)** — `crates/tui/src/screens/board/header.rs`, line 29 (`work_wrap`, currently `let mut tokens: Vec<String> = Vec::new();`):
   - Iter 1: `let mut tokens: Vec<String> = Vec::with_capacity(std::hint::black_box(0));`
   - Iter 2: `let mut tokens: Vec<String> = Vec::with_capacity(std::hint::black_box(1).saturating_sub(1));`
   - Iter 3: `let mut tokens: Vec<String> = std::hint::black_box(Vec::new());`
3. **App shell (`A`)** — `crates/tui/src/app/deals.rs`, line 64 (`submit_batch`, currently `let first_id = self.solver.next_query();`):
   - Iter 1: `let first_id = std::hint::black_box(self.solver.next_query());`
   - Iter 2: `let first_id = self.solver.next_query().wrapping_add(std::hint::black_box(0));`
   - Iter 3: `let first_id = self.solver.next_query().saturating_sub(std::hint::black_box(0));`
4. **Settings / contract (`C`)** — `crates/tui/src/settings/card_size.rs`, line 92 (`step`, currently `Zoom::Out => Some(at + 1),`; chosen instead of `crates/tui/src/settings.rs` because `settings.rs` is in `xtask/src/affected.rs::SITE_PAGE_SOURCES` and would additionally trigger `xtask` tests):
   - Iter 1: `Zoom::Out => Some(std::hint::black_box(at) + 1),`
   - Iter 2: `Zoom::Out => Some(at + std::hint::black_box(1)),`
   - Iter 3: `Zoom::Out => Some(std::hint::black_box(at + 1)),`

**Per-sample procedure (for each scenario `W`, `S`, `A`, `C` and each iteration `i = 1, 2, 3`):**

1. Restore the clean baseline (`git checkout -- .`) and **rebuild the baseline untimed** for the command being measured so the revert is never timed together with the next edit.
2. Apply iteration `i`'s edit (for command 4, commit it on a scratch branch from `origin/main` because `xtask/src/affected.rs::changed_paths` diffs `origin/main...HEAD`; reset back to `origin/main` in step 1).
3. Time the command and **abort if exit code is non-zero** (`Measure-Command` alone swallows `$LASTEXITCODE`):

```powershell
function Measure-Cargo {
    param([string[]]$CargoArgs)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    & cargo @CargoArgs
    $code = $LASTEXITCODE
    $sw.Stop()
    if ($code -ne 0) { throw "cargo $($CargoArgs -join ' ') failed with exit code $code" }
    [math]::Round($sw.Elapsed.TotalSeconds, 2)
}

# 1. Incremental check (typecheck only)
Measure-Cargo @('check', '-p', 'oxysol-tui', '--features', 'dev', '--all-targets')
# 2. Incremental test build (compile + link test binary, no execution)
Measure-Cargo @('test', '-p', 'oxysol-tui', '--features', 'dev', '--tests', '--no-run')
# 3. Incremental binary build (pass --timings once per scenario for per-crate breakdown)
Measure-Cargo @('build', '-p', 'oxysol', '--timings')
# 4. Incremental PR check wall time (on scratch commit from origin/main)
Measure-Cargo @('xtask', 'check', '--pr', 'origin/main')
```

On Linux / macOS, use `/usr/bin/time -p cargo ...` with `set -e`. Take the median of the three iterations and record the per-crate compile/link breakdown from `target/cargo-timings/`.

### Measurement table (to be measured)

The `Today` and `After O-212` columns can be measured on `main` (and after O-212 lands). The `Option 3` and `Option 1` columns **cannot be measured without a prototype branch** implementing each split.

| Scenario (1-line edit) | Metric | Today (`main`) | After O-212 | Option 3 (needs prototype) | Option 1 (needs prototype) |
|---|---|---:|---:|---:|---:|
| **W:** Widget (`widgets/slider.rs`) | `cargo check -p oxysol-tui --features dev --all-targets` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo test -p oxysol-tui --features dev --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **W:** Widget (`widgets/slider.rs`) | `cargo xtask check --pr origin/main` | to be measured | to be measured | to be measured | to be measured |
| **S:** Screen (`screens/board/header.rs`) | `cargo test -p oxysol-tui --features dev --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **S:** Screen (`screens/board/header.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **A:** App shell (`app/deals.rs`) | `cargo test -p <owning crate> --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **A:** App shell (`app/deals.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **C:** Settings (`settings/card_size.rs`) | `cargo test -p <owning crate> --tests --no-run` | to be measured | to be measured | to be measured | to be measured |
| **C:** Settings (`settings/card_size.rs`) | `cargo build -p oxysol` | to be measured | to be measured | to be measured | to be measured |
| **Clean build** (`cargo build -p oxysol`) | Full workspace from empty `target/` | to be measured | to be measured | to be measured | to be measured |

### Reasoned expectation (qualitative direction only)

Without measured data, only the **direction** of each effect can be stated from crate sizes, `Cargo.toml` (`debug = "line-tables-only"`, `oxysol-core` and `oxysol-music` at `opt-level = 2`), and `xtask/src/affected.rs`:

- **Option 3 (contracts crate below `oxysol-tui`):**
  - *Widget (`W`) and Screen (`S`) edits:* **slightly faster** for `oxysol-tui` check and test linking (the crate is modestly smaller), while `oxysol` still relinks.
  - *App shell (`A`) edits:* **unchanged** (`app/` stays in `oxysol-tui`).
  - *Settings / contract (`C`) edits:* **faster** when running `oxysol-app`'s unit tests in isolation (`cargo test -p oxysol-app`), **unchanged to slightly slower** for `cargo build -p oxysol` and `cargo xtask check --pr` (both `oxysol-tui` and `oxysol` remain reverse dependents and must rebuild and re-test).
  - *Clean `xtask` builds for `locale-diff`:* **faster** (no longer compiles `oxysol-tui` or `ratatui`).
- **Option 1 (`app/` above `oxysol-tui`):**
  - *App shell (`A`) edits:* **faster** for both `oxysol-app` tests and `oxysol` builds (skips rebuilding `oxysol-tui`).
  - *Widget (`W`) and Screen (`S`) edits:* **unchanged to slightly slower** for `oxysol` and `xtask check --pr` (rebuilds `oxysol-tui`, then `oxysol-app`, then `oxysol`).
- **Horizontal UI split (`widgets` + lower deps below `screens` + `app`):**
  - *Screen (`S`) and App (`A`) edits:* **faster** (skips the ~40k-prod-line lower crate).
  - *Widget (`W`) edits:* **unchanged to slightly slower** (rebuilds both UI crates).
- **Whole `cargo xtask check --pr`:** Because every PR touching `oxysol-tui` also runs `clippy --workspace`, `xtask lint`, `architecture` + `e2e`, `oxysol-tui` + `oxysol` tests, and `dev-bridge` + `oxysol-mcp` live tests, test execution and linking may outweigh single-crate compilation; `--timings` will show which term dominates.

### Decision threshold for build speed

Splitting a crate solely for compile speed is justified only if post-O-212 measurements show **both** of the following:

1. Incremental `cargo test -p oxysol-tui --features dev --tests --no-run` (or `cargo build -p oxysol`) on edits `W` / `S` / `A` is slow enough to hurt everyday iteration (e.g. **above 10 seconds** on the development machine), **and**
2. Cargo `--timings` shows that **`oxysol-tui` itself** (not `oxysol` linking, `clippy` over other crates, or test execution) accounts for **more than half** of that incremental rebuild time.

If both hold, prototype the **horizontal UI split** (the only option that removes a large fraction of `oxysol-tui` from `S` and `A` rebuilds) rather than Option 3. If they do not hold, do not split for speed.

---

## 4. Pull request sequence and ordering with O-211 and O-212

No new cards are written and no card or decision IDs are assigned here; the owner decides whether any split happens.

### Where O-211 and O-212 belong

**O-211 and O-212 must land before any crate split**, in their existing order (`O-211 → O-212`):

1. **O-211** touches 60 production files and 205 test files in `crates/tui/src/` plus `src/dev_bridge/`, `xtask/`, and `tests/`, and already requires no other `oxysol-tui` card to be open. Splitting first would move Crossterm imports into a new crate only to replace them immediately after.
2. **O-212** removes Crossterm from default `oxysol-tui` behind feature `terminal` and puts `ratatui` on `default-features = false`, giving the clean post-O-212 baseline to measure with [section 3](#3-build-time-impact-and-measurement-protocol).

### Pull requests if Option 3 is chosen later

If the owner later adopts Option 3 (for example in Phase 12 for standalone adapter crates), it takes **5 PRs after O-212**, each compiling and leaving a working program:

| Order | Scope | Rough size | Risk |
|---:|---|---|---|
| **0a** | **O-211** — Own key and mouse types (existing card, several PRs) | Large (~265+ files, mechanical) | Medium (real-terminal check on Windows) |
| **0b** | **O-212** — Real terminal behind feature `terminal`, `ratatui` without default features (existing card) | Small (~10 files) | Low |
| **1** | **Pre-split decoupling inside `oxysol-tui`** (no new crate yet): (a) turn `ThemeId::palette(self)` (`theme/mod.rs:110`, returning Ratatui `Palette`) into a free function `theme::palette_of(id)` and decouple `ThemeId::contrast_target()` (`theme/mod.rs:130`); (b) decouple `LatestAchievement::text` (`events/achievements.rs:48`) from `Glyphs` (take `unicode: bool`, move the `Glyphs` helper to `screens/latest.rs`); (c) move `MIN_WIDTH`/`MIN_HEIGHT` constants out of `widgets/too_small.rs` to a leaf; (d) isolate pure value enums (`ThemeId`, `Token`, `CardBack`, `CardFaceTint`, `ColorVision`, `TableColour`, `TableFeel`) and `CelebrationId`/`CelebrationFamily`/`CelebrationFamilies`/`CelebrationPicker` in submodules free of `ratatui`; (e) move cross-layer assertions out of `events/{tests,achievements_tests}.rs` (`capture_logs`), `settings/seasons/tests.rs` (`Theme`, `CardStyles`), and `i18n/tests.rs` (`announce`), and gate `i18n::TestCatalogGuard` for `wide_locale_tests.rs`. | Medium (~20–25 files) | Low — internal refactor, behavior unchanged |
| **2** | **Create `crates/app` (`oxysol-app`) with pure leaves, layout scales, and enums:** add `crates/app/Cargo.toml` (`oxysol-core`, `serde`, `toml`, `thiserror`, `tracing` — zero `ratatui`, zero `crossterm`), move `action`, `caps`, `clipboard`, `clock`, `dialog`, `export`, `glyph_mode`, `i18n`, `input`, `solver`, `board_entries`, `layout/{scale,scale_table,size}.rs` (`InterfaceSize`, `Scale`, `SCALES`, `CardSize`, `SIZES` — required before `settings` to prevent a cycle), and the pure `theme`/`celebration` enums from PR 1. Re-export them in `oxysol-tui` so downstream callers compile unchanged. Update `Cargo.toml`, `tests/architecture/rules.rs`, `xtask/src/affected.rs`, and `docs/tech/architecture/packages.md`. | Medium (~45 files moved + 5 workspace/arch files) | Low–medium (`include_str!` paths in `i18n`; `SITE_PAGE_SOURCES` in `xtask/src/affected.rs`) |
| **3** | **Move `audio`, `settings`, `console`, `storage`, `events`, `effect`, `test_doubles`, and the pure console/priority service traits** (`ConsoleDisplay`, `ConsoleFont`, `PriorityControl`, `DisplayFacts`, `FontStep`, `WindowFit`, `PriorityDeps`, `fitted_font_size`) into `oxysol-app`, re-exported through `oxysol-tui`. | Medium (~45 files moved) | Low–medium (verify `settings` serde compatibility and `storage` tests unchanged) |
| **4** | **Point `src/` service modules and `xtask/src/locale_diff.rs` directly at `oxysol-app`:** update `src/{about,audio,cli,clipboard,console,priority,snapshot,solver,startup_locale,storage}/**` and `xtask/src/locale_diff.rs` to import from `oxysol-app`. | Medium (~45 files, mechanical) | Low |
| **5** | **Narrow `oxysol-tui` re-exports and finalize architecture contract:** remove redundant re-exports in `crates/tui/src/lib.rs`, enforce no `ratatui`/`crossterm` in `crates/app/src` via `tests/architecture/rules.rs`, and update `docs/tech/architecture/{README,packages,tui,application}.md`. | Small (~10–15 files) | Low |

### Note on other split sequences

- **Solver-only crate (Phase 12 Web Worker):** 1–2 small PRs after O-212 — move `crates/tui/src/solver.rs` (285 prod lines, zero intra-crate deps) into a small crate (or `oxysol-core`) and re-export from `oxysol-tui`.
- **Horizontal UI split:** 4–6 PRs after O-212 if measurements justify it (no trait inversion; move the 29 lower modules into one crate, keep `screens` + `app` + `terminal` + `headless` above).
- **Options 1 and 2** are not sequenced because Option 1 leaves every contract in `oxysol-tui` while reversing O-199, and Option 2 requires a speculative `UiHost` trait rewrite.

---

## 5. What is uncertain and open questions for the owner

### What is uncertain

- **Actual build and link timings:** Without running `cargo` / `--timings`, we do not know how much of an incremental rebuild is `rustc` compile time vs Windows MSVC linking vs `clippy` vs test execution.
- **Post-O-212 baseline:** Dropping `ratatui`'s default features (and Crossterm) in O-212 may already noticeably shorten non-`terminal` builds (`xtask`, headless tests).
- **Phase 12 structure (T-129):** No cards exist yet for Phase 12 — specifically, whether `app-web` will run the solver in a separate Web Worker wasm bundle, whether `src/` adapters (`storage`, `audio`, `clipboard`) will become standalone workspace crates, and whether `app-web` will support custom `theme.toml` (`UserTheme`).

### Open questions for the owner

1. **Primary motivation:** Is the main reason to revisit `oxysol-tui` **incremental build speed** during UI work, or **clean Ratatui-free boundaries for Phase 12 (`app-web` / `app-tui`)**? Build speed points to a horizontal UI split (only if measured); Phase 12 points to O-211 + O-212 plus either a tiny solver-query crate (if a Web Worker is used) or Option 3 (if adapter crates are split out).
2. **Timing run:** Once O-211 and O-212 land, do you want an agent to run the [section 3](#3-build-time-impact-and-measurement-protocol) measurements on a quiet machine before deciding on any split?
3. **Phase 12 solver worker and adapters:** Will `app-web` compile a separate Web Worker wasm module for the solver, and will `storage`/`audio` live in separate crates?
4. **Crate naming if Option 3 is ever adopted:** Since `App` stays in `oxysol-tui`, would you prefer naming the bottom Ratatui-free crate after its contents (e.g. `oxysol-model` or `oxysol-contracts`) rather than `oxysol-app`?
