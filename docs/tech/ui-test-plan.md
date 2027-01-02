# oXySol UI/UX test plan

## Abstract

This document is the UI/UX test plan for **oXySol** (`oxysol`, card P9-01). It lists every screen,
overlay, dialog, and playable game variant present in the repository source code today (six screens,
seven modal variants including seven `TextDialog` forms, inline main-menu stages, the global quit
layer, the below-minimum size notice, and twenty-six variants across eleven families). Each journey has
a stable identifier (`J-<AREA>-<NN>`), a start state, keyboard and mouse paths where both exist, a
yes/no expected result, and an automation mark (`auto` for P9-02 or `manual` for U-03). The plan
also defines terminal-size coverage (`100×30`, `130×40`, `200×60`), the sixteen-locale fit scope for
P9-03, the accessibility audit items for P9-04, coverage tables, an inventory of existing tests and
scenarios, a PR-sized execution order for P9-02, and open questions, each with the card that
settles it.

## Contents

- [Conventions and journey format](#conventions-and-journey-format)
- [Terminal sizes and layout classes](#terminal-sizes-and-layout-classes)
- [Global keys, quit layer and size notice](#global-keys-quit-layer-and-size-notice)
- [Main menu, banner, language selector and seed flow](#main-menu-banner-language-selector-and-seed-flow)
- [Game menu](#game-menu)
- [Common board journeys](#common-board-journeys)
  - [Common board journeys by game variant](#common-board-journeys-by-game-variant)
- [Game-specific rule journeys](#game-specific-rule-journeys)
- [Settings](#settings)
- [Player window](#player-window)
- [Help, How to play and docked help](#help-how-to-play-and-docked-help)
- [Statistics](#statistics)
- [Achievements](#achievements)
- [Overlays and dialogs](#overlays-and-dialogs)
- [Persistence, command-line startup and terminals](#persistence-command-line-startup-and-terminals)
- [Sixteen locales fit plan (P9-03)](#sixteen-locales-fit-plan-p9-03)
- [Accessibility audit items (P9-04)](#accessibility-audit-items-p9-04)
- [Manual terminal matrix (U-03)](#manual-terminal-matrix-u-03)
- [Coverage tables](#coverage-tables)
  - [Screen and overlay coverage](#screen-and-overlay-coverage)
  - [Game variant coverage](#game-variant-coverage)
- [Existing tests and scenarios](#existing-tests-and-scenarios)
- [Order of work for P9-02](#order-of-work-for-p9-02)
- [Open questions](#open-questions)

## Conventions and journey format

- **Source of truth:** keys come from `crates/tui/src/input/table/bindings.rs` (`KEY_TABLE`), screens
  from `crates/tui/src/action.rs` (`Screen`), overlays from `crates/tui/src/widgets/overlay/modal.rs`
  (`Modal`) and `text_dialog.rs` (`TextDialog`), variants from `crates/core/src/variant/names.rs`
  (`game_list!`), and English texts from `locales/en-US/*.toml`.
- **Journey ID:** `J-<AREA>-<NN>` where `<AREA>` is a three-letter code and `<NN>` is sequential per
  area. Every ID is unique across the document.
- **Marks:**
  - `auto` — implement as an in-process E2E test in P9-02 (under `tests/e2e/` on the harness in
    `tests/e2e/support/harness.rs`, or headless `--dev-bridge` where noted).
  - `component` — covered by tests of the board inside `crates/tui`, with keys and mouse, but not yet by a journey in
    `tests/e2e/`.
  - `manual` — verify by hand in U-03 (real terminal, OS windowing, clipboard, audio hardware, or
    live SSH/PuTTY behavior). Every `manual` row states why.
- **Seeds:** a row names a seed or a pinned deal. A pinned deal is a constant in `tests/e2e/support/deals/`
  (`positions.rs` and `wins.rs`): a variant, its rule options, a seed and the moves that lead to the position. The
  moves are pinned too, so no journey waits for the solver; `tests/e2e/deals.rs` checks every deal on the engine.
- **Mouse/keyboard parity:** actions supporting both keyboard and mouse list both paths. Actions
  found to have only one path are marked inline and collected in [Open questions](#open-questions).

Default start settings unless a journey states otherwise: the first start of `crates/tui/src/settings/defaults.rs` (the guide
open, the moves panel closed), with `ColorMode::TrueColor` and `low_vision_offered = true` (except banner journeys), audio unavailable
unless a journey states `sound = true` (simulated output in bridge / test double).

## Terminal sizes and layout classes

From `crates/tui/src/layout/scale_table.rs` and `crates/tui/src/widgets/too_small.rs`:

| Interface size | Card cap | Compact (< Standard) | Standard min width | Wide min width | Guide width (Std / Wide) | Dock min / max width |
|---|---|---|---|---|---|---|
| `S` | `9×7` | `< 126` | `126` | `174` | `26 / 34` | `30 / 52` |
| `M` (default) | `13×11` | `< 130` | `130` | `180` | `30 / 40` | `30 / 60` |
| `L` | `13×11` | `< 134` | `134` | `186` | `34 / 46` | `34 / 68` |
| `XL` | `13×11` | `< 138` | `138` | `192` | `38 / 52` | `38 / 76` |

Standard test viewports used in this plan:

| Viewport | Layout class at `M` | What it exercises | Journeys run at this size |
|---|---|---|---|
| `80×24` | Too small (`< 100×30`) | Minimum-size notice, quit prompt inside notice, resize recovery | `J-SIZ-01` to `J-SIZ-04` |
| `100×30` | Compact | Minimum supported grid, header row, modal Guide/Moves windows, centred Help with docking unavailable, Settings wrapping, Stats/Achievements scrolling, all 16 locales (P9-03) | All `J-MNU-*`, `J-SED-*`, `J-GSL-*`, `J-BRD-*`, game journeys, `J-SET-*`, `J-PLY-*`, `J-HLP-01` to `J-HLP-06`, `J-HLP-09`, `J-STA-*`, `J-ACH-*`, `J-OVL-*` |
| `130×40` | Standard | Exact docking and side-panel threshold at `M` (100-col board + 30-col panel or docked Help), `Game` compartment, Guide + Moves split, Help docking left/right | `J-BRD-12`, `J-BRD-13`, `J-BRD-20`, `J-BRD-23`, `J-HLP-07`, `J-HLP-08`, `J-HLP-10`, `J-SET-07`, `J-SET-12`, `J-OVL-01`, `J-OVL-02` |
| `200×60` | Wide | Wide panels (40-col Guide/Moves), max card size (`13×11`), docked Help max width (60 cols), board margin with both panels and docked Help (regression check for acceptance-0.7 B1/C1–C3) | `J-BRD-23`, `J-HLP-07`, `J-HLP-08`, `J-HLP-10`, `J-SET-04`, `J-STA-02`, `J-LBL-01`, `J-FRC-04`, `J-SPD-01` |

## Global keys, quit layer and size notice

Source: `crates/tui/src/input/table/bindings.rs`, `crates/tui/src/app/quit.rs`,
`crates/tui/src/widgets/too_small.rs`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-GLB-01` | Any non-text-entry screen, `100×30` | `?` or `F1` | `?: Help` in the key line of every screen but the Board, `?: keys` in the Board `Do:` row | Opens `Modal::Help` on the `Keys` tab scoped to the current screen. | auto |
| `J-GLB-02` | Any non-text-entry screen, `100×30` | `i` | Main menu `How to play`, or the row `How to play` of the Possible moves window (`v: moves`) on the Board | Opens `Modal::Help` on the `Rules` tab for the focused row's family in both game lists (`New game` and `New game from seed`, including family headings), or for the chosen game on the seed screen, else the running game's family, else Klondike. | auto |
| `J-GLB-03` | Any non-text-entry screen (no quit layer), alone and under an open window, `100×30` | `q`, then `Esc` or `n` | Click `No` | The key opens `App::quit_asked` (`"Quit oXySol?"`, focus on `"No"`); `Esc`/`n`/`No` closes it and restores the exact screen or modal below. | auto |
| `J-GLB-04` | Board with `Modal::Pause` open, `100×30` | `Ctrl+C`, then `Ctrl+C` (or `Right`, `Enter`) | Click `Yes` | First `Ctrl+C` opens `App::quit_asked` above Pause without disturbing Pause; second `Ctrl+C` or `Yes` sets `should_quit() == true`. | auto |
| `J-GLB-05` | Board, `100×30`, Caps Lock simulated (an upper-case letter without `Shift`, or a lower-case one with it) | `U`, `R`, `W`, `X` without `Shift`; `r` with `Shift` | N/A (keyboard-only modifier check) | Without `Shift` they undo, redo, check and export as the lower-case keys do; `r` with `Shift` asks to restart. A text field keeps the case that was typed. The Statistics and Win dialog shortcuts are covered in `crates/tui/src/app/caps_lock_tests.rs`. | auto |
| `J-SIZ-01` | Main menu or Board, resized to `80×24` | Any non-quit key (e.g. `Enter`, `h`, `?`) | Click anywhere | Only `"Terminal too small"`, current size (`80 x 24`), required size (`100 x 30`), and hint naming `Ctrl+Minus` and `q` are drawn; non-quit inputs change nothing. | auto |
| `J-SIZ-02` | `80×24` size notice shown | `q` or `Ctrl+C`, then `n` / `Esc` | Click `No` | Notice shows `"Quit oXySol?"` with `Yes` / `No` inside the notice; cancelling removes the question while staying on the notice. | auto |
| `J-SIZ-03` | `80×24` size notice shown, then resized to `80×8` and row by row down to `80×2` | `q`, `Left`, `Enter` | Click `Yes` | At `80×8` the notice and the question just fit. Below that the notice drops rows in `DROP_ORDER` (gap, blank, hint, required, current, title), one per lost row, so the quit question and buttons remain visible; `Yes` quits. | auto |
| `J-SIZ-04` | Board active (Klondike seed `5`), resized `100×30` → `99×30` → `100×30` | N/A (resize event) | N/A (resize event) | At `99×30` the notice appears; restoring `100×30` returns to the exact Board state with no lost moves. | auto |

## Main menu, banner, language selector and seed flow

Sources: `crates/tui/src/screens/main_menu/items.rs`, `input.rs`, `banner.rs`, `seed_screen.rs`,
`seed.rs`, `crates/tui/src/widgets/language_picker/`, `locales/en-US/menu.toml`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-MNU-01` | Fresh launch, no saved game, `low_vision_offered = true`, `100×30` | `Down` / `Up` / `Tab` / `Shift+Tab` | Wheel over the menu, click menu rows | Lists exactly 8 items in order: `New game`, `New game from seed`, `Statistics`, `Achievements`, `Settings`, `How to play`, `Help`, `Quit` (`Resume` absent). `Tab` and `Shift+Tab` switch between the items list and the language selector while keeping the row (with the low-vision offer shown, visiting `Yes` and `Not now` between them); `Up` from the first item reaches the selector and `Down` on `Quit` wraps to the first item. | auto |
| `J-MNU-02` | Saved Klondike game present, `100×30` | `Enter` on `Resume` | Click `Resume` row | `Resume` appears first, showing variant, time, and moves when width allows; activating it opens `Screen::Board` with the saved state. | auto |
| `J-MNU-03` | Main menu, no saved game, `100×30` | `Down` to `Quit`, `Enter`, then `Esc` | Click `Quit`, click `No` | Opens `"Quit oXySol?"` confirm modal (default focus `"No"`); cancelling keeps the menu open. The key line shows `Enter: Open` and `Esc: Quit`. | auto |
| `J-MNU-04` | Main menu, `low_vision_offered = false`, `100×30` | `Left`/`Right` or `Down` past last item to banner; `Tab` between `Yes` and `Not now`; `Enter` on `Yes` | Click `Yes` | Inline banner (`"Low-vision mode? (7:1 contrast, larger cards, bold text)"`) enables low vision (`HighContrast`, `CardSizeSetting::Auto`, `AuraSize::Thick`), sets `low_vision_offered = true`, saves, and shows accepted notice. | auto |
| `J-MNU-05` | Main menu, `low_vision_offered = false`, `100×30` | Focus `Not now`, `Enter` | Click `Not now` | Banner disappears, `low_vision` stays `false`, `low_vision_offered = true` is saved, and declined notice shows (at `100×30` its end is cut, see [Open questions](#open-questions)). | auto |
| `J-MNU-06` | Main menu, `en-US`, `100×30` | `Shift+Tab` (or `Up` from first item) to language selector; `Right`/`Left` | Click right/left arrow on selector | Cycles through `Locale::offered()` (complete locales only), applies and saves immediately, and shows the language's own name (`meta.toml`) in the tooltip box. | auto |
| `J-MNU-07` | Main menu, `en-US`, `100×30` | Focus selector, `Enter`/`Space` to open list (`Down` goes back to the menu items); `Down` to `Polski`, `Enter` | Click `▼` arrow, wheel scroll, click `Polski` | Dropdown opens (scrolling to fit 100×30), switches UI immediately to `pl-PL` and closes list; clicking outside closes without activating items below. | auto |
| `J-MNU-08` | Main menu, language dropdown open, `100×30` | `Esc` | Click outside dropdown | Closes dropdown only; stays on Main menu with language unchanged. | auto |
| `J-MNU-09` | Main menu, `100×30`, `ColorMode::Ansi16` or `GlyphMode::Ascii` | Focus selector | Hover selector | The code `EN` replaces the 4×2 block flag: focused `< EN > v` in ASCII and `◄ EN ► ▼` in 16 colors with Unicode, without the side arrows when only hovered; tooltip still shows `English (US)`. | auto |
| `J-MNU-10` | Main menu on 7 December, `low_vision_offered = true`, with and without a saved game, `100×30` | `y`; or `Tab` to `Turn on`, `Enter` | Click `Turn on` | The box under the list names the season, its last day and what it changes, and the focus stays on the first item. The answer turns the season on, saves and shows a notice. `Not now` hides the box until the season comes again, also after a restart. | auto |
| `J-MNU-11` | Main menu on 7 January with the season on, `100×30` | `y`; or `Tab` to `Turn off`, `Enter` | Click `Turn off` | The box asks at every start until it is answered. `Turn off` gives the settings of the player back; `Keep it on` leaves the season on until after its next last day. | auto |
| `J-MNU-12` | A season on `Automatic`, the day changes or the game starts inside the season | none | none | On the main menu the season goes on, and off after its last day, each with a notice; during a game nothing changes. A season turned off by hand stays off. | auto |
| `J-SED-01` | Main menu, `100×30` | Select `New game from seed`, `Enter` on `Klondike, Draw 1` | Click `New game from seed`, click `Klondike, Draw 1` | Game picker opens with title `"New game from seed: choose a game"` and Enter label `"Seed options"`; `w` (winnable toggle) is not offered and does nothing. Selecting a variant opens `SeedScreen` options (`Type a seed`, `Played seeds`, `Random replay`, `Difficulty levels`). | auto |
| `J-SED-02` | `SeedScreen` options for `Klondike, Draw 1`, `100×30` | Select `Type a seed`; submit empty, `"abc"`, `"99999999999999999999999"` | Click `Continue`, click `Back` | Shows `error_empty`, `error_not_numeric`, and `error_out_of_range` respectively; valid digits (e.g. `"5"`) + `Enter`/`Continue` starts Klondike seed `5`. While field has focus, `?` and `i` type into field instead of opening Help/Rules. | auto |
| `J-SED-03` | `SeedScreen` options with no played games for variant, `100×30` | `Enter` on `Played seeds`, then `Enter` on `Random replay` | Click `Played seeds`, click `Random replay` | Both refuse and display `"No game of this variant has been played yet."`; nothing starts. | auto |
| `J-SED-04` | `SeedScreen` options with played history for variant, `100×30` | `Enter` on `Played seeds`, `Enter` on row; also test `Random replay` | Click row in `Played seeds`, click `Random replay` | Rows list `"{when} · {result} · seed {seed}"` newest first in `Deps::zone`. Selecting one (or `Random replay`) replays that variant, seed, options, and undo mode. | auto |
| `J-SED-05` | `SeedScreen` options, default game options, `100×30` | `Enter` on `Difficulty levels`, select a seed row | Click `Difficulty levels`, click a seed row | Lists up to 15 curated seeds (5 levels × 3, easiest first) when present for the variant; for a variant without curated seeds shows `"No curated deals for this game yet."`. Selecting a seed starts that deal. | auto |
| `J-SED-06` | `SeedScreen` options, non-default rule option (e.g. `klondike_passes = three`), `100×30` | `Enter` on `Difficulty levels` | Click `Difficulty levels` | Refuses with `"The levels are rated for the standard rules."` and stays on options. | auto |
| `J-SED-07` | `SeedScreen` on `Typing` / `Played` / `Levels`, `100×30` | `Esc` repeatedly | Click the Back button (on the typing page) or `Esc: Back` in the key line | Steps back one level each time: sub-page → options → game list → main menu. | auto |

## Game menu

Sources: `crates/tui/src/screens/game_select/`, `crates/tui/src/game_ui.rs`,
`crates/tui/src/game_ui/variant_ui.rs`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-GSL-01` | Main menu, `100×30` | `Enter` on `New game`; `Down`/`Up`/`PageDown`/`PageUp`/`Home`/`End` | Wheel scroll, click/drag scrollbar track/thumb | Opens `Screen::GameSelect` with all 11 family headings and 26 variants (every game of the popular families Klondike, Spider, FreeCell and Pyramid marked with the star of the glyph set, `*`). `Down` and `Up` wrap over all rows; `Home` goes to the first game, not to the heading above it. Focus stays visible while scrolling; scrollbar appears when list exceeds viewport height. | auto |
| `J-GSL-02` | Game menu, `100×30` | Focus a family heading (`[-]`), press `Enter`/`Space` or `Left`/`Right` | Click heading (a variant has only the keys) | Group folds to `[+] <Title> (<count>)` and persists in `folded_families`; repeating unfolds it. Left/Right on a variant inside the group folds the parent group and leaves the focus on its heading. | auto |
| `J-GSL-03` | Game menu, `100×30` | Focus a variant, press `f`; repeat `f` | Click favourite star column on variant | First press moves the variant into the `Favorites` group at the top (appearing only there) and saves; second press removes it and returns it to its family group. | auto |
| `J-GSL-04` | Game menu, `100×30` | `/`, type `"klon"`, verify shortcuts ignored (`i`/`?`/`u`/`w` type text), `Esc`, `Esc` | Click search box, type text | Filters matching variants case-insensitively (temporarily expanding folded matching families without altering `folded_families`); `"No game matches: {text}"` shown for zero matches; first `Esc` clears/closes search, second returns to Main menu. | auto |
| `J-GSL-05` | Game menu, `tr-TR` locale, `100×30` | `/`, type dotted/dotless `i`/`I`/`İ`/`ı` | Click search box | `i18n::fold_search` keeps Turkish dotted/dotless I distinct (`I` → `ı`, `İ` → `i`). | auto |
| `J-GSL-06` | Game menu, `100×30` | `u` (or `Tab` to Undo toggle, `Left`/`Right`/`Enter`) | Click `u: Undo` label or `On`/`Off` word | Toggles `undo_allowed` bracket display (`[On]  Off` / `On  [Off]`) and persists it for the next dealt game. | auto |
| `J-GSL-07` | Game menu, `100×30` | `w` (or `Tab` to Winnable toggle, `Left`/`Right`/`Enter`) | Click `w: Winnable deals only` label or `On`/`Off` word | Toggles `winnable_only` and persists it; matches Settings → Rules → `Winnable deals only`. | auto |
| `J-GSL-08` | Game menu, `100×30` | `Tab` across list, Undo toggle, Winnable toggle; `Esc` | Click footer Back | Focus ring wraps cleanly; footer updates to show only active keys for the focused element (`Fold`/`Unfold` on heading, `Play` on variant, `On/Off` on toggle, `Clear` in search). `Esc` leaves from every stop. | auto |

## Common board journeys

Sources: `crates/tui/src/screens/board/commands.rs`, `mouse.rs`, `zoom.rs`, `counters.rs`,
`control_targets.rs`, `locales/en-US/board.toml`. Applicable games are mapped in
[Common board journeys by game variant](#common-board-journeys-by-game-variant).

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-BRD-01` | Klondike Draw 1, seed `5`, `100×30` | `Left`, `Right`, `Up`, `Down`, `Tab`, `Shift+Tab` | Click a face-up card or an empty slot | Moves focus `►` across all focusable piles (and into column depths with `Up`/`Down`); `Now:` updates to `"{pile}: {what}"`. A click also picks the card up when it can move; else the event slot says why not. | auto |
| `J-BRD-02` | Klondike Draw 1, seed `5`, `100×30` | Move to `T3`, `Enter`, move to `T0`, `Enter` | Click `T3`, click `T0`; also test drag `T3` → `T0` | Carries card (`Carrying: ...`), highlights legal targets with `+` and target halo, drops cleanly, increments `Moves: 1`, shows `"Cards moved."`, clears selection. | auto |
| `J-BRD-03` | Klondike Draw 1, seed `5`, `100×30` | Pick `T3` (`Enter`), move to illegal column, `Enter`; then `Esc` | Click `T3`, click illegal column; right-click to cancel | Refuses with `"Illegal move: the cards cannot go there."`, plays `SoundCue::Illegal`, keeps `Moves: 0` and picked card held; `Esc` or right-click puts the card back without leaving the board. | auto |
| `J-BRD-04` | Klondike Draw 1, seed `5`, `100×30` | `s` | Click `S` (stock pile) | Deals from stock to waste, shows `"Dealt from the stock."`, updates waste and stock badge (`xN`). | auto |
| `J-BRD-05` | La Belle Lucie, `BELLE_LUCIE_BEFORE_MERCI`, `BELLE_LUCIE_MERCI`, `100×30` | `D` | Click redeal slot button | Redeals fans, decrements redeal counter, shows `"Fans redealt."`. After 0 redeals left, refuses with `"Illegal move: no redeals left."`. | auto |
| `J-BRD-06` | Klondike Draw 1, seed `5`, `100×30` | Focus movable card, `a` | Double-click movable card | Quick-moves card to best legal target (foundation first); with `quick_move = false`, refuses with `"Quick move is off."` and hides `a`/`e` from `Do:` and from the guide panel (`130×40`). | auto |
| `J-BRD-07` | Klondike Draw 1, seed `5`, after `s`, `100×30` | `e` under `WasteKey::Off`, `SemiAutomatic`, `Automatic` | Click the waste row in moves panel/window: `Waste to here`, or `Waste to foundation` / `Waste quick move` by its target | `Off`: refuses `"Waste card (e) is off in Settings."`. `SemiAutomatic`: plays waste top onto focused pile or refuses `"This pile does not accept the card."` / `"The waste is empty."`. `Automatic`: quick-moves waste from anywhere. | auto |
| `J-BRD-08` | FreeCell or Klondike, `FREECELL_RUN_OF_THREE` (column with ≥2 movable cards), `100×30` | `+`, `-` | Click deeper/shallower face-up card in column (no dedicated `+/-` button — see Open questions) | `+` deepens the selection through the whole face-up column, also past the cards that can move together (wrapping to top at max); `-` shrinks it (wrapping to deepest from top). `Now:` reflects `"{count} cards from {what}"`. | auto |
| `J-BRD-09` | Klondike Draw 1, seed `5`, after 1 move, `100×30` | `u` / `Ctrl+Z`, then `r` / `Ctrl+Y` | Click `Undo` / `Redo` row in moves panel/window | Undoes to `Moves: 0` (`"Undone."`), redoes to `Moves: 1` (`"Redone."`); at ends shows `"Nothing to undo."` / `"Nothing to redo."`. | auto |
| `J-BRD-10` | Klondike Draw 1, `undo_allowed = false`, seed `5`, `100×30` | `u`, `r`, then `R` → confirm `Yes` | Click `Undo` / `Redo` in moves panel; click `Restart` | Header shows `"No undo"`; `u`/`r` refuse with `"Undo is off in this game."`; restart prompt warns `"The restart will be counted."`; after confirming, header shows `"Restarts: 1"`. | auto |
| `J-BRD-11` | Klondike Draw 1, seed `5`, `100×30` | `h` (with `HintMode::Player`, `Rules`, `Full`) | Click `Hint` row in moves panel/window | Marks hint source `?→` and target `→?` with hint border; `Now:` shows `"Hint: ..."`. `Full` asks the solver (`Effect::FullHint`) and, without an answer, marks the usual hint and says `"Not found; showing normal hint."`. | auto |
| `J-BRD-12` | The deal of `KLONDIKE_WIN` as a fresh game, `130×40`, with a solver double that keeps its answer back; `FREECELL_NO_WIN`; Klondike Draw 1, seed `5` | `b`; after the first move of the win `b` again; repeat with `best_move = false`; repeat on La Belle Lucie | Click `Best move` in quick options (the possible moves do not list it) | Shows `This deal: checking...`, then marks the first move of the win with `"Looks at hidden cards."`; follows the win without a new question until the player leaves it. No win: the no-win dialog. Undecided: `"Not found; showing normal hint."` and the usual hint. When `best_move = false`, refuses `"Best move is off in Settings."`; on La Belle Lucie refuses `"Best move not available for this game."`. | auto |
| `J-BRD-13` | The deal of `KLONDIKE_WIN` as a fresh game, `130×40`, with the same double; Scorpion, seed `0` (no win); La Belle Lucie | `w`; `w` again after the answer; `t` while searching; a move while an answer is on its way | Click `Winnable?` in quick options and in the possible moves; click the stop line | Updates `This deal:` / `From here:` with sign (`√`/`×`/`?`) and level; a win from here makes the deal winnable, a deal without a win has none from here. The status row tells what the facts do not, and `w` again repeats the answer. After 1 s `t to stop` is offered; `t` or a click on it cancels the check. An answer about a position the player left is not shown. La Belle Lucie reports `"No winnable check for this game."`. | auto |
| `J-BRD-14` | Variant in forced-win position (`PYRAMID_CERTAIN_WIN`), `100×30` | Wait with `auto_finish = true`; interrupt with key, then `f`; repeat with `auto_finish = false` | Click `Finish game` in moves panel/window | Auto-finish plays moves every 400 ms (`"Game solved — finishing"`); any input stops it; `f` restarts paced finish (or finishes at once when `auto_finish = false`). When not a certain win, `f` is refused with `"× Not a certain win: nothing to finish."`. | auto |
| `J-BRD-15` | Klondike Draw 1, seed `5`, `100×30` and `130×40` | `g` | Click Guide panel top border, or at `100×30` the row `Guide` of the Possible moves window (`v: moves`) | At `100×30` opens `Modal::Guide`; at `130×40` toggles the right-hand Guide side panel (bringing back/hiding header row so game facts appear in exactly one place). | auto |
| `J-BRD-16` | Klondike Draw 1, seed `5`, `100×30` and `130×40` | `v` | Click `v: moves` footer button or Moves panel top border | At `100×30` opens `Modal::Moves`; at `130×40` toggles the Moves side panel, which a new player starts without. At `130×40` `Tab` reaches panel entries after the last column (`Up`/`Down`, `Enter`/`Space`, `Esc` returns to piles). | auto |
| `J-BRD-17` | Klondike Draw 1, seed `5`, `100×30` | `o` | Click `o: options` footer button | Opens `Modal::Quick` (quick options). Changes persist immediately; `o`/`Esc`/`Close` closes. | auto |
| `J-BRD-18` | Klondike Draw 1, seed `5`, `200×60` (four sizes fit) and `100×30` (only the smallest fits) | `]`, `[`, `0` | `Ctrl+ScrollUp`, `Ctrl+ScrollDown` (no mouse button for `0` — see Open questions) | `]`/`[` step card size within window limits (or show `"Largest size that fits"` / `"Smallest size"`); `0` resets to `Auto` (`"Card size: auto"`). | auto |
| `J-BRD-19` | Klondike Draw 1, seed `5`, `100×30` | `c` | Click the underlined number of `seed 5` in header (or `Game` compartment at `130×40`) | Calls `Clipboard::copy("5")`, announces `"Seed 5 copied"` (or `"Could not copy the seed"` when unavailable). Real OS clipboard verification is in U-03. | auto |
| `J-BRD-20` | Klondike Draw 1, seed `5`, `130×40` | `x` | Click `Export the game` row in moves panel/window | Calls `Deps::exporter` with `Settings::export_view` and `Settings::export_format`; shows `"Saved {name}"` (or `"Export failed"` on error). Player view omits face-down cards and stock order. | auto |
| `J-BRD-21` | Klondike Draw 1, seed `5`, `100×30` | `p`, advance clock, `Esc`; `R`; `n`; `m` / `Esc` | Click `p: pause`, `new_game` button in Guide box (at `130×40`), `Esc: menu` | `p` opens Pause (hides cards/panels, stops clock). `R` and `n` open confirm modals. `m`/`Esc` (when not carrying) returns to Main menu and keeps save. | auto |
| `J-BRD-22` | `KLONDIKE_WIN` before its last move, `100×30`; then `200×60` | Play winning move | Click winning target | `Now:` right slot behind the Win dialog shows one unlock notice after the other (`"Achievement: {name}"`, 4 s each: `First win`, `Win without help`). The header, or the heading row of the `Game` compartment, shows the latest achievement whole, or not at all where the facts leave no room. | auto |
| `J-BRD-23` | Klondike Draw 1, seed `5`, `200×60` with Guide + Moves + docked Help left/right | `g`, `v`, `?`, `d` | Click panel borders and the `Dock: <side>` button | Board keeps card frame and aura margin on all edges (no clip at col 0 or row 0; regression check for acceptance-0.7 B1/C1–C3). Closing/resizing across `130` cols updates `Guide`/`Moves` windows cleanly. | auto |

### Common board journeys by game variant

`Y` = applies fully; `–` = not applicable (game lacks that pile/action); `R` = applies with refusal message only.

| Variant (`Variant` / slug) | `BRD-01..03` (move/pick/illegal) | `BRD-04` (stock `s`) | `BRD-05` (redeal `D`) | `BRD-06` (`a`) | `BRD-07` (`e` waste) | `BRD-08` (`+/-` run) | `BRD-09..11` (undo/hint) | `BRD-12..13` (`b`/`w` solver) | `BRD-14` (`f` finish) |
|---|---|---|---|---|---|---|---|---|---|
| Klondike, Draw 1 (`klondike_one`) | Y | Y | – | Y | Y | Y | Y | Y | Y |
| Klondike, Draw 3 (`klondike_three`) | Y | Y | – | Y | Y | Y | Y | Y | Y |
| Spider, 1 suit (`spider_one`) | Y | Y (deal row) | – | Y | – | Y | Y | Y | Y |
| Spider, 2 suits (`spider_two`) | Y | Y (deal row) | – | Y | – | Y | Y | Y | Y |
| Spider, 4 suits (`spider_four`) | Y | Y (deal row) | – | Y | – | Y | Y | Y | Y |
| FreeCell (`free_cell`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Baker's Game (`bakers_game`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Eight Off (`eight_off`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Seahaven Towers (`seahaven_towers`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Pyramid, Relaxed (`pyramid_relaxed`) | Y (pairs/king) | Y | – | Y | Y | – | Y | Y | Y |
| Pyramid, Classic (`pyramid_classic`) | Y (pairs/king) | Y | – | Y | Y | – | Y | Y | Y |
| Yukon (`yukon_classic`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Russian Solitaire (`yukon_russian`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Alaska (`yukon_alaska`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Moosehide (`yukon_moosehide`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Australian Patience (`yukon_australian`) | Y | Y | – | Y | Y | Y | Y | Y | Y |
| Scorpion (`scorpion_classic`) | Y | Y (deal 3) | – | Y | – | Y | Y | Y | Y |
| Wasp (`scorpion_wasp`) | Y | Y (deal 3) | – | Y | – | Y | Y | Y | Y |
| Three Blind Mice (`scorpion_three_blind_mice`) | Y | – | – | Y | – | Y | Y | Y | Y |
| Golf (`golf`) | Y (to waste) | Y | – | Y | – | – | Y | Y | Y |
| TriPeaks (`tri_peaks`) | Y (to waste) | Y | – | Y | – | – | Y | Y | Y |
| Canfield (`canfield`) | Y | Y | – | Y | Y | Y | Y | Y | Y |
| La Belle Lucie (`belle_lucie`) | Y | – | Y | Y | – | – | Y | R (no solver) | Y |
| Monte Carlo (`monte_carlo`) | Y (touching pairs) | Y (close gaps) | – | Y | – | – | Y | Y | Y |
| Monte Carlo Thirteens (`monte_carlo_thirteens`) | Y (touching pairs/king) | Y (close gaps) | – | Y | – | – | Y | Y | Y |
| Nestor (`nestor`) | Y (pairs) | – | – | Y | – | – | Y | Y | Y |

All 26 variants also apply `J-BRD-15` through `J-BRD-23`.

## Game-specific rule journeys

Sources: `crates/core/src/games/*/family.rs`, `setup.rs`, `mod.rs`, and `crates/tui/src/game_ui/option_ui.rs`.
Each journey runs at `100×30` unless another size is named. Acceptance-0.7 "Not tested" items (wins of
FreeCell, Klondike, Spider, Yukon, Scorpion; `f` from a certain win; Eight Off run limit with empty
columns) are explicitly covered below.

| ID | Variant(s) & start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-KLO-01` | `klondike_one`, `klondike_three`, `KLONDIKE_DRAW_THREE`, `KLONDIKE_EMPTY_COLUMN`, `KLONDIKE_ANY_ON_EMPTY` | `s` until stock empties, `s` again | Click `S` repeatedly | Draw 1 turns 1 card; Draw 3 turns 3 (waste fanned showing top playable). Options `klondike_passes` = `unlimited`/`three`/`one` enforce recycles and show `"No passes left"` when spent; `klondike_any_empty` allows non-King on empty column when on; without it the card has nowhere to go. | auto |
| `J-KLO-02` | `klondike_one`, `KLONDIKE_WIN` | Play to win (or `f` at certain win) | Click winning target | Ace-to-King suit foundations hold all 52 cards; `Modal::Win` opens, history records `Won` (acceptance-0.7 gap). | auto |
| `J-SPD-01` | `spider_one`, `spider_two`, `spider_four`, `SPIDER_ONE_DEAL_ON_EMPTY`, `SPIDER_TWO_DEAL_ON_EMPTY`, `SPIDER_FOUR_DEAL_ON_EMPTY` | `s` with an empty column, in a game without and in one with `spider_deal_empty` | Click `S` | Default refuses `"Illegal move: fill empty columns first."`. With `spider_deal_empty = true`, deals 10 cards even with an empty column. Double deck (104 cards), 10 columns, `"Deals left: N"` counter. | auto |
| `J-SPD-02` | `spider_one`, `SPIDER_WIN` | Complete King-to-Ace same-suit run, then win | Click winning drop | Completed 13-card same-suit run moves to foundation automatically; 8 foundations win the game and open `Modal::Win` (acceptance-0.7 gap). | auto |
| `J-FRC-01` | `free_cell`, `FREECELL_FOUR_CELLS_LIMIT`, `FREECELL_THREE_CELLS_LIMIT`, `FREECELL_TWO_CELLS_LIMIT`, `FREECELL_RUN_OF_THREE` (one cell), `FREECELL_WIN` | Play with `freecell_cells` = `four`/`three`/`two`/`one`; attempt oversized run | Click run/target | Cell count matches option (header badge shown for 3/2/1). Moving more cards than free cells + empty columns allow refuses `"Illegal move: not enough free space."`. Winnable run opens `Modal::Win` (acceptance-0.7 gap). The same run goes with one more cell. | auto |
| `J-FRC-02` | `bakers_game`, `BAKERS_SUITS`, `BAKERS_EMPTY_COLUMN` | Attempt alternating-color drop vs same-suit drop | Click source/target | Alternating-color drop refused; down same-suit accepted; any card fits an empty column; cell-count option applies. | auto |
| `J-FRC-03` | `eight_off`, `EIGHT_OFF_EMPTY_COLUMN`, `EIGHT_OFF_RUN_LIMIT` | Inspect start deal; attempt non-King on empty column; attempt run larger than capacity with empty columns | Click run/empty column | 8 free cells (first 4 filled), 8 columns of 6 cards; same-suit build; empty column accepts Kings only; an empty column does not raise the run limit (acceptance-0.7 gap). | auto |
| `J-FRC-04` | `seahaven_towers`, `200×60` and `100×30`, `SEAHAVEN_EMPTY_COLUMN` | Inspect start deal; attempt non-King on empty column | Click source/target | 10 columns of 5 cards, 4 free cells (middle 2 filled); same-suit build; Kings only on empty columns. | auto |
| `J-PYR-01` | `pyramid_relaxed`, `pyramid_classic`, `PYRAMID_RELAXED_START`, `PYRAMID_CLASSIC_START`, `PYRAMID_RELAXED_STOCK_OUT`, `PYRAMID_CLASSIC_STOCK_OUT` | Pick two free cards not summing to 13; pick valid pair; pick King alone; exhaust stock | Click pairs/King/stock | Invalid pair refuses `"Illegal move: they do not add up to 13."`. Covered card refuses `"Illegal move: the card is covered."`. King removes immediately with no second target. Relaxed allows 3 passes (header `"Pass N of 3"` / `"Last pass"` / `"No passes left"`), Classic allows 1 pass (`"Last pass (1 of 1)"`). | auto |
| `J-PYR-02` | `pyramid_relaxed`, `PYRAMID_RELAXED_WIN`, `PYRAMID_CLASSIC_CARDS_LEFT`, `PYRAMID_CLASSIC_WIN` | Remove last pyramid card, also with the card on the stock | Click last pair/King | Relaxed wins once pyramid is empty (even with stock cards left); Classic requires all 52 cards removed. Opens `Modal::Win`. | auto |
| `J-YUK-01` | `yukon_classic`, `YUKON_BURIED_CARD`, `YUKON_EMPTY_COLUMN`, `YUKON_WIN` | Pick buried face-up card in non-ordered stack, move onto alternating color +1; finish to win | Click buried card, click target | Entire sub-stack moves regardless of internal order; Kings only on empty columns; winning opens `Modal::Win` (acceptance-0.7 gap). | auto |
| `J-YUK-02` | `yukon_russian`, `RUSSIAN_SUITS` | Attempt alternating-color drop vs same-suit drop | Click source/target | Columns build down in the same suit; alternating-color refused. | auto |
| `J-YUK-03` | `yukon_alaska`, `ALASKA_SUITS` | Build both up (+1) and down (-1) in same suit | Click source/target | Up-or-down same-suit accepted; other suit refused. | auto |
| `J-YUK-04` | `yukon_moosehide`, `MOOSEHIDE_SUITS` | Drop down onto same suit vs any other suit | Click source/target | Same suit refused; any other suit (including same color) accepted. | auto |
| `J-YUK-05` | `yukon_australian`, `AUSTRALIAN_WASTE`, `AUSTRALIAN_ACE`, `AUSTRALIAN_STOCK_OUT` | `s` to draw stock to waste; attempt recycle after empty; play waste to column | Click `S`, click `W` | 7×4 face-up deal + 24-card stock; draws 1 at a time with no recycle; waste top moves to columns (same-suit down) or foundations. | auto |
| `J-SCR-01` | `scorpion_classic`, `SCORPION_BURIED_CARD`, `SCORPION_EMPTY_COLUMN`, `SCORPION_WIN` | Move face-up card with cards above; `s` to deal final 3 cards; attempt non-King on empty column; win | Click buried card, click `S` | 7×7 deal (first 4 columns have 3 face-down) + 3-card stock. Empty column requires King. Completing K–A same-suit run moves to foundation; 4 foundations win (acceptance-0.7 gap). | auto |
| `J-SCR-02` | `scorpion_wasp`, `WASP_EMPTY_COLUMN` | Move non-King (or group) onto empty column | Click source, click empty column | Same deal as Scorpion, but any face-up card or group is accepted on an empty column. | auto |
| `J-SCR-03` | `scorpion_three_blind_mice`, `BLIND_MICE_RESERVE`, `BLIND_MICE_SECOND_RESERVE`, `BLIND_MICE_EMPTY_COLUMN` | Inspect start deal; attempt `s`; play from 2 reserve cells | Click reserve card `R1`/`R2` | 10 columns of 5 (last 3 have 3 face-down), 2 reserve cards, no stock; `s` refuses `"Illegal move: not possible in this game."`; empty column requires King. | auto |
| `J-GLF-01` | `golf`, `GOLF_WRAP`, `GOLF_QUEEN_ON_KING`, `GOLF_NO_MOVES`, `GOLF_WIN` | Play column top ±1 onto waste; test `golf_wrap` (`false`/`true`) and `golf_king_stops` (`false`/`true`) | Click column card, click `S` | 7×5 face-up columns, stock feeds waste one at a time, no recycle (`"Illegal move: the stock is empty."`). `golf_wrap` enables King–Ace wrap; `golf_king_stops` blocks Queen on King. Clearing all 35 column cards wins. | auto |
| `J-TPK-01` | `tri_peaks`, `TRIPEAKS_WRAP`, `TRIPEAKS_STOCK_OUT`, `TRIPEAKS_WIN` | Play exposed peak card ±1 onto waste; test `tripeaks_no_wrap` (`false`/`true`); exhaust stock | Click peak card, click `S` | 28 cards in 3 peaks (rows 3/6/9/10); covered peak card refuses `"Illegal move: the card is face down."`; uncovering reveals parent card; empty stock refuses `"Illegal move: the stock is empty."`. `tripeaks_no_wrap = false` wraps King–Ace by default; `true` disables wrap. Clearing all 28 cards wins. | auto |
| `J-CNF-01` | `canfield`, `CANFIELD_WHOLE_COLUMN`, `CANFIELD_PARTIAL_MOVE`, `CANFIELD_RESERVE_OUT`, `CANFIELD_WIN` | Play from 13-card reserve, empty a column, draw stock with `canfield_draw_one` (`false`/`true`), move partial run with `canfield_partial_move` (`false`/`true`) | Click reserve, waste, stock, column | Foundations start at dealt base rank and wrap K→A. Empty column auto-fills from reserve (until empty, then waste/column allowed). Default draws 3 and moves whole column only; options toggle Draw 1 and partial runs (without it a part of a column refuses `"Illegal move: not a movable sequence."`). All 52 cards on foundations wins. | auto |
| `J-LBL-01` | `belle_lucie`, `200×60` and `100×30`, `BELLE_LUCIE_EMPTY_FAN`, `BELLE_LUCIE_BEFORE_MERCI`, `BELLE_LUCIE_MERCI`, `BELLE_LUCIE_AFTER_MERCI` | Play top card of fan; attempt non-matching empty-fan drop; `D` twice, then `D` a third time; test `belle_lucie_merci` (`false`/`true`) | Click fan card, click redeal slot | 17 fans of 3 + 1 fan of 1, all face up; empty fan stays empty; single card moves onto same-suit +1; 2 redeals fixed by seed and redeal number (undo restores exact fans). With Merci on, after last redeal one buried card may be extracted once (badge `"Merci"` shown); before/after refuses `"Illegal move: merci is unavailable."`, and without the option `"Illegal move: not possible in this game."`. A third `D` refuses `"Illegal move: no redeals left."`. | auto |
| `J-MCA-01` | `monte_carlo` | Pick a card, then a touching card of the same rank; `s` to close the gaps; test `monte_carlo_auto_close` (`false`/`true`) | Click both cards, drag one onto the other, click the `Close gaps` button | 25 face-up cards in 5×5 and 27 in the stock; touching means a side or a corner. Another rank refuses `"Illegal move: not the same rank."`; a card without a partner says `"No touching card has the same rank."`. `s` moves the cards up in reading order and fills the end from the stock; without a gap it says `"No gaps to close."`. With the option on the gaps close after every pair and the header says `"Gaps close by themselves"`. All 52 cards removed opens `Modal::Win`; no pair and no gap opens `TextDialog::NoMoves`. | component |
| `J-MCT-01` | `monte_carlo_thirteens` | Pick a king; pick a touching pair that makes 13 | Click a king, click both cards of a pair | A king leaves with one key press or one click, also while another card is picked. A card without a partner says `"No touching card makes 13 with this one."`. Gaps, stock and option as in `J-MCA-01`. | component |
| `J-NST-01` | `nestor` | Pick two free cards of the same rank that do not touch; test `nestor_reserve_row` (`false`/`true`) | Click a column and a reserve card, drag one onto the other | Eight columns of six cards, no rank twice in a column, four reserve cards, no stock and no `Close gaps`. A card without a partner says `"No open card has the same rank."`. With the option on only the last reserve card is free; another says `"Only the last reserve card is free."`. A win and a dead end open their dialogs. | component |

## Settings

Sources: `crates/tui/src/screens/settings/tabs.rs`, `tab_fields.rs`, `dependencies.rs`, `values.rs`,
`mouse_controls.rs`, `key_line.rs`, `locales/en-US/settings.toml`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-SET-01` | Main menu, `100×30` | Enter `Settings`; `Tab`, `Shift+Tab`, `]`, `[` | Click tab names or `◄`/`►` arrows | Opens on `Popular`, the left one of the two middle tabs, and cycles all 8 tabs wrapping: `Display`, `Cards`, `Sound`, `Popular`, `Gameplay`, `Rules`, `Seasons`, `System`. Active tab shows `[Name]`; `Display`, `Cards`, `Popular` show the preview pane, the others none. The tab bar, the left edge of the list and the description keep their places. | auto |
| `J-SET-02` | Settings → `Popular`, `100×30` | `Down` through all 8 rows; change `Theme` and `Auto-finish` | Click `◄`/`►` value arrows | Lists 8 aliases (`Theme`, `Low vision`, `Card size`, `Sound`, `Music`, `Auto-finish`, `Winnable deals only`, `Language`). Changing an alias updates its canonical tab row and vice versa. | auto |
| `J-SET-03` | Settings → `Cards`, `100×30` | Step all 13 rows (`FrontStyle`, `CardFace`, `FourColorDeck`, `BackStyle`, `CardBack`, `CardSize`, `TableColour`, `TableFeel`, `AuraStyle`, `AuraColour`, `AuraSize`, `Aura`, `TargetMarks`) | Click rows and arrows | Preview pane updates immediately. Setting `AuraStyle` to `Marks only` blocks `AuraColour`, `AuraSize`, and `Aura` (dimmed, value in parentheses, skipped by `Up`/`Down`; clicking jumps focus to `AuraStyle`). | auto |
| `J-SET-04` | Settings → `Display`, `100×30` and `200×60` | Step `Theme`, press `Backspace` or click its changed mark `•`; step again and press `Esc` | Click label (only focuses), click value arrows, click `•` mark | Every change applies and saves immediately; leaving asks nothing. Changed rows carry a `•` (`*` in ASCII) mark and show `Backspace Default` in the footer when it fits; `Backspace` or clicking the mark restores the first-start default. | auto |
| `J-SET-05` | Settings → `Display`, `Interface size` set to `XL`, Board active at `100×30` | Navigate to `Interface size` | Click row | A board too small for `XL` shows the step it really uses, as `"XL (using L)"` for Pyramid; a board that uses `XL` (Klondike) shows plain `"XL"`. Both match the running board's `scale_at`. | auto |
| `J-SET-06` | Settings → `Display`, `100×30` | Step `ColorVision` (5 modes), `Colors` (Auto/16/256/True color), `Glyphs` (`Unicode`/`ASCII`), `ReducedMotion`, `LowVision` | Click arrows | `LowVision` toggle saves/restores previous theme/card size/aura size/font size (keeping any value changed manually meanwhile), also after a restart. The font size exists only in the classic Windows console, which the E2E harness does not have: `turning_low_vision_on_in_owned_classic_console_raises_and_restores_font_size` in `crates/tui/src/screens/settings/tests/low_vision.rs` covers it. Choosing `Symbols = oXySol font` without `font_confirmed` opens `GraphicsCheck` (`J-OVL-08`). | auto |
| `J-SET-07` | Settings → `Display`, classic console vs non-classic terminal | Focus `Full screen`, `Window size`, `oXySol font`, `Font`, `Font size`; `Process priority` on `System` | Click unavailable rows | In non-classic terminals / headless bridge, `Window size`, `oXySol font`, `Font`, and `Font size` are dimmed as unavailable (with terminal zoom shortcut in `Font`/`Font size` description) and ignore steps. Real Windows console switching is manual (U-03). | manual (classic Windows console font/window APIs) |
| `J-SET-08` | Settings → `Sound`, `sound = true` (simulated ready output), `100×30` | Navigate all 16 rows (incl. the `Winter holidays`, `Carnival` and `Valentine's Day` genres); `Enter`/`Space` toggles, `Left`/`Right` steps 5% (`Left` on muted stays muted), `Home`/`End`/`PgUp`/`PgDn` navigate the list; `t` from any row | Click label (only focuses), click On/Off word to toggle, click/drag 21-cell slider track (`▬`/`─`, ASCII `#`/`-`); wheel stops at ends | Turning `Sound` off blocks sound style, music + its children, and game/win/menu effects (keeps `Win celebration` and `Player window`). Turning `Music` off blocks `Where it plays`, all 7 genres (`Jazz`, `Pop`, `Electro`, `Calm`, `Winter holidays`, `Carnival`, `Valentine's Day`), and `Fades on a win`. Trying to turn off the last enabled genre refuses (`"At least one genre must stay on."`). `t` (`SettingsCommand::Timbre`) takes the next sound style from every row of the Sound tab and leaves the focus where it is; on other tabs it behaves as `p` does (does nothing), and typing `t` into the typed number field keeps it as text. Help lists `t Next sound style` under Settings. | auto |
| `J-SET-09` | Settings → `Sound`, `sound = true`, focus on a slider row, `100×30` | Type digits `"42"`, `Enter`; also test `"999"` and `Esc` | Click percentage text to open typed field | Valid 0–100 sets exact level and turns row on (including `0`). Invalid value shows `"Enter a whole number from 0 to 100."` without clamping. `Esc` cancels without saving. | auto |
| `J-SET-10` | Settings → `Sound`, `sound = true`, `100×30` | Focus `Sound style` / `Music` / a genre / `Fades on a win` / `Win celebration`, press `p`; step tick; press `p` again | Click `[♪]` button (becomes `[■]`) | Starts audition sample; playing line `"Playing: {title} ({genre}, {index} of {count})"` appears under list for music/win pieces (absent for `Sound style`). Stops on `p`, click `[■]`, row/tab change, silent level, or piece end. | auto |
| `J-SET-11` | Settings → `Sound`, `sound = false` (no device), `100×30` | Move through rows, press `p` | Click `[♪]` area or slider | Rows needing output are dimmed and ignore edits; the single reason `"Sound is unavailable: no working audio device was found."` shows once under the description (never repeated as `(unavailable)` on every row); no listen button appears. | auto |
| `J-SET-12` | Settings → `Gameplay`, `Rules` and `System`, `100×30` and `130×40` | Step all rows (10, 13 and 5); toggle `Quick move` off and `Hints may use` to `Also hidden cards`/`Only the rules` | Click rows, arrows | `Gameplay` and `System` do not scroll, `Rules` scrolls below 33 rows; headings take no focus. `Quick move` off blocks `Waste card (e)`. `Hints may use` other than `What you can see` blocks `Stock cards remembered`. All 12 game options cycle values and persist. `Winnable deals only` syncs with Game menu. `Contents` (`What you can see`/`The whole game`) and `File format` (`JSON`/`TOML`) persist. | auto |
| `J-SET-13` | Settings → `System`, with non-empty history, `100×30` | Focus `Reset all settings` or `Clear history and statistics`, `Enter`, confirm `Yes` (and test `No`/`Esc`) | Click `Reset...` / `Clear...`, click `Yes` / `No` | Both open confirm dialogs defaulting to `"No"` and naming what is kept. `Reset all settings` restores first-start defaults while keeping language, low vision (with its managed values), favorites, folded groups, confirmed card font, history, statistics, achievements and saved game. `Clear history and statistics` soft-deletes history (keeping saved game, counters, achievements); `No`/`Esc` keeps everything. | auto |
| `J-SET-14` | Started with valid `theme.toml` vs unreadable/low-contrast `theme.toml`, `100×30` | Settings → `Display` → `Theme` | Click `Theme` arrows | Valid file offers `Custom` at end of theme list; unreadable or low-contrast file omits `Custom` and shows alert on start (`settings.theme.user_unreadable` / `user_low_contrast`). Missing saved `custom` falls back to `Dark` with alert `user_missing`. | auto |
| `J-SET-15` | Started with `--lang de-DE` when stored locale is `pl-PL`, `100×30` | Change another setting (e.g. `Auto-finish`), quit and reopen | Click setting | UI runs in `de-DE`, but saving another setting preserves stored `pl-PL` (`locale_baseline`); changing Language directly clears the baseline and saves the new locale. | auto |

## Player window

Sources: `crates/tui/src/widgets/overlay/player_window.rs`, `player_window/input.rs`,
`locales/en-US/settings.toml`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-PLY-01` | Settings → `Sound`, `sound = true`, `100×30` | Focus `Player`, `Enter`; then `Esc` | Click `Open...` on `Player`, click `Close` | Opens `Modal::Player` listing every embedded music and win piece with Title, Genre, Where it plays, Allowed, Length. Labels name their keys from the key table (`t: Sound style`, `Up: Previous`, `Down: Next`, `p: Play`, `Esc: Close`, localized; no arrow glyph in ASCII), and a line of keys above the buttons names what no label shows at the focused place. Holds background music silent while open. Closing stops playback, releases music hold, and returns focus to `Player`. | auto |
| `J-PLY-02` | `Modal::Player` open, `sound = true`, `100×30` | `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End`, `Enter` or `p` | Click a piece row; click `Play` / `Stop` | Selection marker `►` moves; while nothing plays `Up`/`Down` only move the choice, while a piece plays they play its neighbour, and at either end they play `SoundCue::MenuUnavailable`. `Enter` or a click plays the chosen piece from its start with `■` (ASCII `#`) beside it and `"Playing: {piece}   {time} / {length}"`. `p` stops or plays the chosen piece. `PageUp`/`PageDown`/`Home`/`End`, wheel and scrollbar move without starting a piece or moving focus, except that `Home`/`End` on the row Sound set 0% and 100%. The key line shows `Tab: Next field   Enter: Play` on the list (no `Enter` when the chosen piece cannot be played) and every named key acts there. | auto |
| `J-PLY-03` | `Modal::Player` open, `sound = true`, `100×30` | `Tab` to `Sound style` and `Sound` rows; `Left`/`Right`/`Enter`; `t` from every field | Click/drag `Sound style` or `Sound` row | Changes real saved `Settings` live without stopping the playing piece; the piece continues and keeps its position. Sound style shows `t: Sound style` and `t` takes the next sound style from any field in the window and leaves the focus where it is; `Left`/`Right` change the focused row and `Enter` changes Sound style or toggles Sound. `Up`/`Down` do not move focus (only `Tab`/`Shift+Tab` do); the key line at Sound style and Sound names `Tab` and `Left`/`Right` (and `Enter: Change` / `Enter: On/Off`) when an output works. | auto |
| `J-PLY-04` | `Modal::Player` open, `sound = true`, `100×30` | `Up`/`Down` from any field; `Tab` to `Previous` / `Next` and `Enter`; press `Previous` on first / `Next` on last | Click `Previous` / `Next` | The labels show the keys of `Previous` and `Next`, and key, `Enter` on the focused button and click share one action: while a piece plays they play its neighbour, while nothing plays they only move the choice, and at list ends they refuse with `SoundCue::MenuUnavailable`. Only `Tab`/`Shift+Tab` move focus; the key line at a button names `Enter` and its action only when it acts. | auto |
| `J-PLY-05` | `Modal::Player` open, `sound = true`, `100×30` | Advance virtual clock past piece length (`tick`) | N/A (virtual clock) | Piece auto-advances to next piece in manifest order (stopping after last piece, manual Stop, or silent output). | auto |
| `J-PLY-06` | `Modal::Player` open, `sound = false` (no device), `100×30` | Try `Enter` on piece, `Sound style`, `Sound`, `t` | Click rows/controls | Rows dimmed and refuse changes; line below list states silence reason (`settings.audio.*`); `t` refuses and leaves the settings and focus. The key line names no key that would be refused: on list, Sound style and Sound only `Tab` remains; on `Next` or `Close` `Enter` stays because it still acts. Nothing is cut at `100×30` in any offered language in both glyph sets. | auto |

## Help, How to play and docked help

Sources: `crates/tui/src/widgets/overlay/nav.rs`, `help.rs`, `tabs.rs`, `command_line.rs`,
`dock.rs`, `how_to_play/state.rs`, and `crates/tui/src/game_ui/pages/data.rs`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-HLP-01` | Board, `100×30` | `?` or `F1`; `Up`/`Down`/`PgUp`/`PgDn`/`Home`/`End`; `Esc` or `Enter` | Click footer Help, wheel scroll, click/drag scrollbar, click `Esc: Close` | Opens `Modal::Help` on `Keys` tab with two columns of topics from `KEY_TABLE` plus `Mouse` and `Win screen`. Scrollbar appears if overflowing; closes cleanly. | auto |
| `J-HLP-02` | `Modal::Help` open, `100×30` | `Tab` / `Shift+Tab` | Click `Keys`, `Rules`, `Command line` tabs (and arrows when shown) | Switches across all 3 top tabs without moving or resizing the box (`MODAL_GEOMETRY_JUMP` check stays clean). | auto |
| `J-HLP-03` | `Modal::Help` on `Rules` tab (or opened via `i` / Main menu `How to play`), `100×30` | `Left`/`Right` through all 11 families; scroll text | Click game sub-tab names/arrows, wheel, scrollbar | Cycles Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks, Canfield, La Belle Lucie, Monte Carlo with Goal, Layout, Moves, Controls, Tips. Keys come from `KEY_TABLE`. | auto |
| `J-HLP-04` | `Modal::Help` on `Command line` tab, `100×30` | Scroll to bottom and back to top | Wheel scroll, scrollbar drag | Displays exact `cli.help` text matching `oxysol --help`, headings bold, position `{from}-{to} / {total}` shown in footer. | auto |
| `J-HLP-05` | `Modal::Help` centred at `100×30` (`< 130` cols) | `d` | Click `( Dock: center )` on top border | Stays centred because docking requires `130` cols at `M`; button stands in parentheses without its key; `d` changes the remembered side, a click changes nothing, and after either the note says `"Docking needs 130 columns. Remembered side: ..."`. | auto |
| `J-HLP-06` | `Modal::Help` open on `Keys`, switch to `Rules` and `Command line`, `100×30` | `?`, `i` | Click `Esc: Close` | `?` jumps directly to `Keys`, `i` jumps directly to `Rules`; `Esc: Close` closes from every tab. | auto |
| `J-HLP-07` | Board, `130×40` and `200×60` | `?`, `d` (right), `d` (left), `d` (centre) | Click `[ d: Dock: <side> ]` top-border button | Cycles `centre → right → left → centre`; docked window occupies full height (30 cols at `130×40`, up to 60 cols at `200×60`), board draws beside it, `help_dock` persists. | auto |
| `J-HLP-08` | Board with Help docked right at `130×40` | `F6`, navigate board (`Left`/`Right`), advance clock, `F6`, `Tab`/`Down`, `Esc` | Click docked window to focus it; click board to return focus | While board has focus, board keys work and clock runs; `F6` (or click in docked pane) gives Help keys, stops clock, mutes board focus marker; `F6` again (or board click) returns keys and clock. | auto |
| `J-HLP-09` | `Modal::Help` on `Rules` or `Command line`, scrolled mid-page, `130×40` | `d` to dock/undock; resize `130×40` ↔ `200×60` | Scroll wheel/scrollbar | Scroll anchor preserves the reading position across dock toggles and resizes (`scroll_anchor.rs`). | auto |
| `J-HLP-10` | Board with Help docked right, `130×40` | `F6`, `Down`/`Left`/`Right` | Click tab/game arrows, the scroll bar and `Esc: Close` inside docked window | Docked single-column view wraps keys/descriptions cleanly; arrow clicks switch tabs/games; a click on the scroll bar turns a page and dragging its thumb scrolls; `Esc: Close` closes. | auto |

## Statistics

Sources: `crates/tui/src/screens/stats.rs`, `stats/input.rs`, `locales/en-US/stats.toml`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-STA-01` | Main menu, empty history, `100×30` | Enter `Statistics`; `Esc` | Click `Statistics`, click `Back` | Shows `"No games played yet. Start one from the main menu."`, buttons, footer; `Esc`/`Back` returns to Main menu. | auto |
| `J-STA-02` | Statistics with mixed wins/abandoned, undo and no-undo games (one restarted), `100×30` and `200×60` | `Up`/`Down`/`PgUp`/`PgDn`/`Home`/`End` | Click row, wheel, scrollbar | Summary shows Played, Won, Win rate, Best time, Fewest moves, Streak, Best streak, plus `No restart` (once a no-undo game finished) and `Assisted` (from 110 cols). History list shows newest first, `local time` or `times in UTC`, restarts (`-` for undo games), and assist line for selected row. | auto |
| `J-STA-03` | Statistics with history row selected, `100×30` | `Enter` on list (or `Tab` / `Left` / `Right` to `Play again`, `Enter`) | Click `Play again` | Replays selected row's variant, seed, options, and undo mode on `Screen::Board`. While a button is focused, the chosen row keeps a non-color mark (`●`, `*` in ASCII), `Left`/`Right` wrap along the button row, and the footer `Enter` label matches the focused button. | auto |
| `J-STA-04` | Statistics with history row selected, `100×30` | `c` (or `Tab` / `Left` / `Right` to `Copy seed`, `Enter`) | Click `Copy seed` | Announces `"Seed {seed} copied"` or `"Could not copy the seed — it is shown here: {seed}"`; footer updates to `Enter Copy seed` while `[ Copy seed ]` is focused. | auto |
| `J-STA-05` | Statistics with unchecked history rows, `100×30` | `w`, then `W`, then `t` while checking | Click `Check`, `Check all`, click progress line to stop | `w` checks selected game; `W` checks all unchecked games; `t`/click cancels active batch; repeating on already-checked row/set shows `"This game is already checked"` / `"Every game is already checked"`; when only games without a check are left, both keys show `"No winnable check for this game."`. | auto |
| `J-STA-06` | Statistics when `Storage::history()` fails, `100×30` | Open `Statistics` | Click `Statistics` | Displays `"The game history could not be read."` without crashing or panicking. | auto |

## Achievements

Sources: `crates/tui/src/screens/achievements.rs`, `achievements/input.rs`,
`locales/en-US/achievements.toml`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-ACH-01` | Main menu, no achievements earned, `100×30` | Open `Achievements`, walk all 24 entries (`Down`/`PgDn`/`Home`/`End`), `Tab` to `Back`, `Enter`/`Esc` | Click `Achievements`, wheel, click a row, click `Back` | The list scrolls at the smallest size and fits from 31 rows on. Lists all 24 entries from `REGISTRY` with unearned sign (`·` / `-`), name, condition, and `"Not yet"`; count shows `"0 of 24 earned"`. Column widths reserve space for earned dates so rows never shift. | auto |
| `J-ACH-02` | Achievements after starting and winning a game, `100×30` | Open `Achievements` | Click `Achievements` | Earned rows show icon (`Glyphs::achievement_sign`), `Token::Success`, and formatted earned date/time (in `Deps::zone`); count matches earned total. | auto |
| `J-ACH-03` | Achievements when `Storage::earned_achievements()` fails, `100×30` | Open `Achievements` | Click `Achievements` | Displays `"The achievements could not be read."` cleanly without panicking. | auto |

## Overlays and dialogs

Sources: `crates/tui/src/widgets/overlay/modal.rs`, `text_dialog.rs`, `guide_window.rs`,
`moves_window.rs`, `quick_options.rs`, `quick_buttons.rs`, `pause.rs`, `win.rs`, `no_moves.rs`,
`search.rs`, `graphics_check.rs`.

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-OVL-01` | Board, `100×30`, open `Modal::Guide` via `g` | `Up`/`Down`/`PgUp`/`PgDn`/`Home`/`End`, `g`/`Esc`/`Enter` | Wheel, drag the scrollbar, click `g/Esc: Close` or `Enter: Close` | Shows `Game`, `Goal`, `Keys`, `Mouse`, `Legend` in centred box with scrollbar and footer position; the board clock stands still until it closes. Auto-closes on resize to `130×40` (when `guide_panel = true`). | auto |
| `J-OVL-02` | Board, `100×30`, open `Modal::Moves` via `v` | `Up`/`Down`/`Tab`, `Enter` on active and inactive entry, `v`/`Esc` | Click active entry, inactive entry, `v/Esc: Close` | Available entries listed first; active entry executes and refreshes list (closing only if it opens another dialog or leaves board); inactive entry shows its reason and refuses (`MenuUnavailable`); a click on one without the focus only moves the focus there (`MenuMove`), a second one is refused. Auto-closes on resize to `130×40` (when `moves_panel = true`). | auto |
| `J-OVL-03` | Board, `100×30`, open `Modal::Quick` via `o` (`sound = true`) | `Tab`/`Shift+Tab`/`Up`/`Down` through `Sound`, `Music`, 11 aids, and 5 buttons (`New game`, `Restart`, `Winnable?`, `Best move`, `Close`); `Left`/`Right` change rows/step buttons; `n`, `R`, `w`, `b` shortcuts | Click/drag sliders, click rows, click buttons | Blocking matches Settings (`Sound` off blocks `Music`; `Quick move` off blocks `Waste card (e)`; `best_move` off hides `Best move` button). A blocked row has its value in parentheses and a click on it leads to its switch. `Winnable?` keeps dialog open and updates reserved answers row (its click and the one on `Best move` are in `J-BRD-12` and `J-BRD-13`); `New game`/`Restart` close and open confirm dialog. | auto |
| `J-OVL-04` | Board, `100×30`, `Modal::Text(Pause)` via `p` | `Tab`/`Left`/`Right` between `Continue` and `Restart`; `Enter` on `Restart`; `Esc` to resume | Click `Continue`, click `Restart` | Cards and side panels hidden while header clock stays frozen at top. `Restart` opens restart confirm dialog; `Continue`/`Esc` restores board and resumes clock. | auto |
| `J-OVL-05` | Won game (`Modal::Win`, the last move of `KLONDIKE_WIN`), `sound = true`, `reduced_motion = false`, `100×30` | `Tab`/`Arrows` through `New game`, `Same seed`, `Menu`, `Skip`, win-volume slider, `Mute now`, `Mute always`; shortcuts `x` (`Mute now`), `X` (`Mute always`), `+`/`-` (volume); `Esc` skips animation first, second closes | Click `Skip`, sliders, mute buttons, main buttons | Shows celebration animation (or final frame immediately when `reduced_motion = true`), time, move count, personal bests (`"Best time for {game}!"` / `"Fewest moves for {game}!"` when beaten, not on first win or tie). The volume and `Mute always` are saved, `Mute now` is not. `Same seed` redeals same seed; `New game` opens Game menu; `Menu` opens Main menu. | auto |
| `J-OVL-06` | Board in dead-end position with no legal moves (`GOLF_NO_MOVES`, `FREECELL_NO_MOVES`), `100×30` | With `no_moves_dialog = true`: cycle `Undo` (when allowed & possible), `Restart`, `New game`, `Menu`. With `no_moves_dialog = false`: check status then press `h` | Click buttons | Dialog opens automatically when switch is on (3 buttons if no undo, 4 with undo). When off, nothing opens by itself and `Now:` shows `"No legal moves: this game can no longer be won"`; pressing `h` opens `NoMoves` whatever the switch says, also after the dialog was closed. | auto |
| `J-OVL-07` | Board in provably lost position with legal moves left (`FREECELL_NO_WIN`), `100×30` | Press `h`, or `b` with a solver double that proves there is no win (even with `no_moves_dialog = false`) | Click `Undo`/`Restart`/`New game`/`Menu` | Opens `TextDialog::NoWin` (`"No win is possible from here"`), always bypassing `no_moves_dialog`. All 3/4 buttons match `NoMoves` behavior. | auto |
| `J-OVL-08` | Settings → `Display` → `Symbols = oXySol font` (unconfirmed), `100×30` | Focus defaults to `No`; test `No`/`Esc`, then repeat and pick `Yes` | Click `No`, click `Yes` | `GraphicsCheck` shows suits, court emblems, back tile/mosaic (and Windows Terminal font hint when applicable). `No`/`Esc` keeps `Unicode` and opens alert `settings.graphics.declined`. `Yes` sets `glyph_mode = Font` and `font_confirmed = true`, saved at once, and the check is not shown again. | auto |
| `J-OVL-09` | Game menu with `winnable_only = true`, start new game, `100×30`, with a solver double that keeps its answers back | Wait 500 ms (virtual clock) for the dialog and 1 s to see stop hint; press `Esc` to cancel; also test capped state (`SEED_CAP = 40` seeds without a proven win) | Click `Keep searching`, `Play as unknown`, `Cancel` | `TextDialog::Search` shows spinner (`SolverWorkWidget`), tried count `of 40`, stop hint after 1 s, and slow-search note for slow variants. A proven seed is dealt, after at least 1 s once the dialog is shown. At cap offers `Keep searching`, `Play as unknown` (when candidate exists), and `Cancel`. | auto |
| `J-OVL-10` | Failing storage write or corrupt save on start, `100×30` | `Enter` / `Esc` | Click `OK` | `TextDialog::Alert` displays message key (e.g. `common.error.storage`, `common.error.resume`, `common.error.database_damaged`) with single focused `OK` button; closes cleanly and continues session. A write that keeps failing is told once. The two start alerts and the click on their `OK` are in `J-PER-02`. | auto |

## Persistence, command-line startup and terminals

Sources: `tests/e2e/main.rs`, `tests/e2e/cli.rs`, `docs/tech/architecture/application.md`,
`docs/task_list/phase-09.md` (`U-03`).

| ID | Start state | Keys | Clicks | Expected result | Mark |
|---|---|---|---|---|---|
| `J-PER-01` | Fresh temp `OXYSOL_HOME` with real SQLite DB | Start Klondike seed `5`, make 1 move, quit, relaunch process, select `Resume` | Click `Resume` | Restores exact variant, seed `5`, `Moves: 1`, `undo_allowed`, `restarts`, `assist` counters, and elapsed time across two starts of the application on one database file (acceptance-0.7 "Not tested" gap); two starts in one test process, because the program itself needs a terminal. A game with undo by keys and a restarted game without undo by mouse, as only the latter counts restarts. | auto |
| `J-PER-02` | Corrupt `saved_game` JSON or damaged `oxysol.db` | Launch | Click `OK` on alert | Corrupt save alerts `common.error.resume`, discards bad save, opens Main menu. Damaged DB renames to `oxysol.db.corrupt`, alerts `common.error.database_damaged`, starts empty DB. | auto |
| `J-PER-03` | CLI args `--game`, `--seed`, `--lang`, `--ascii`, `--colors`, `--version`, `--help` | Process invocation | N/A | Valid args start directly on specified board/seed/locale; invalid flag, unknown game, or unknown language (`ko-KR`, `zh-TW`) exits with code `2` and prints valid ids. | auto |
| `J-PER-04` | Real binary with `oxysol.portable` marker beside executable; also unwritable `OXYSOL_HOME` | Process invocation | N/A | Portable copy keeps DB/logs beside marker; unwritable home exits `1` naming DB path; logs never leak the absolute data folder path. | auto |
| `J-TRM-01` | Each U-03 terminal environment (Windows CMD, PowerShell, Windows Terminal, double-click EXE, Linux terminal, macOS Terminal, SSH musl, PuTTY) | Start, play full game keyboard-only, exit cleanly and via forced panic in game mode (`OXYSOL_TEST_PANIC=game`) | Play full game mouse-only, drag, wheel, resize | Terminal raw mode, alternate screen, cursor, and mouse capture are cleanly restored after exit and panic; after the panic the message stays readable above the shell prompt, and a window the game owns waits for Enter; double-click EXE opens own window with no extra console; SSH/PuTTY disable audio cleanly. | manual (real terminal emulator, console host, OS windowing) |
| `J-TRM-02` | Real desktop environment with audio output | Play moves, trigger win celebration, open `Player`, switch both timbres (`Soft`, `Retro`) | Drag volume sliders | Real sound plays without blocking UI; win fade-out/in works; mute and channel levels audibly match settings; `oXySol Mono` card font renders PUA glyphs when installed. | manual (physical audio device and installed font) |
| `J-TRM-03` | Board and Statistics in real terminal | Press `c` to copy seed; paste into external editor/shell | Click underlined seed / `Copy seed` | OS clipboard receives exact decimal seed string (no trailing garbage). | manual (OS clipboard integration) |

## Sixteen locales fit plan (P9-03)

Sources: `crates/tui/src/i18n/locale.rs` and `locales/*/meta.toml`. All sixteen locales are listed
below, and all are `complete = true`.

| Locale ID | Own name | Plural rule | `complete` in `meta.toml` | Notes for P9-03 fit at `100×30` |
|---|---|---|---|---|
| `en-US` | English (US) | `OneOther` | `true` | Source locale; check `en-US` spelling consistency (`centre`/`center`). |
| `pl-PL` | Polski | `Polish` | `true` | Primary translation; check `One`/`Few`/`Many` forms and `Restarts` (`Od nowa`). |
| `de-DE` | Deutsch | `OneOther` | `true` | Long compound words; watch `moves.reason.undo_off` (acceptance-0.7). |
| `fr-FR` | Français | `ZeroOneOther` | `true` | Watch the button widths (acceptance-0.7). |
| `it-IT` | Italiano | `OneOther` | `true` | Watch `moves.reason.no_deals` and `row.spider_deal` (acceptance-0.7). |
| `pt-BR` | Português (Brasil) | `ZeroOneOther` | `true` | Watch `moves.reason.undo_off` (acceptance-0.7). |
| `uk-UA` | Українська | `EastSlavic` | `true` | Cyrillic glyphs; verify WGL4 rendering and 3 plural forms. |
| `nl-NL` | Nederlands | `OneOther` | `true` | Watch `mode.no_undo` (acceptance-0.7). |
| `es-ES` | Español | `OneOther` | `true` | Check accented characters and help two-column fit. |
| `cs-CZ` | Čeština | `Czech` | `true` | Check Czech diacritics and `One`/`Few`/`Other` plural forms. |
| `sv-SE` | Svenska | `OneOther` | `true` | Check compound words and Settings tab bar width. |
| `tr-TR` | Türkçe | `OneOther` | `true` | Check dotted/dotless `i`/`I`/`İ`/`ı` in Game menu search (`J-GSL-05`). |
| `id-ID` | Bahasa Indonesia | `OtherOnly` | `true` | Check `OtherOnly` plural forms and longer phrases in `Do:` strip. |
| `ro-RO` | Română | `Romanian` | `true` | Check `ș`/`ț` glyphs (note `is_wgl4_or_locale_script` in tests) and Romanian plural rule. |
| `zh-CN` | 简体中文 | `OtherOnly` | `true` | Two-cell wide CJK; check cell measurement, unspaced wrapping and straight frames. |
| `ja-JP` | 日本語 | `OtherOnly` | `true` | Two-cell wide CJK; check cell measurement, unspaced wrapping and straight frames. |

P9-03 checks every screen and overlay at `100×30` in all sixteen locales
for: zero clipped/truncated strings, zero overlapping labels,
straight box borders, `Now:` / `Do:` strip keeping `Esc: menu`, `Help` keeping constant outer width
(`COMMON_WIDTHS` in `crates/tui/src/widgets/overlay/help.rs`), and Settings/Quick options button
rows wrapping cleanly instead of overflowing.

Automated fit coverage for P9-03:

| Test | What it checks |
|---|---|
| `app::tests::locale_fit::every_offered_locale_shows_whole_text_at_100_by_30` | At `100×30` in every offered locale: main menu, seed typing and refusal, seed levels, game search, board `Now:`/`Do:` rows, Guide window (all scroll pages), Moves window entries and reasons, Quick options rows and descriptions, confirmation and alert dialogs, Statistics empty and filled (summary with the clean column, history header, legend, buttons and position), Achievements empty and filled |
| `screens::settings::tests::tabs::all_sixteen_locales_fit_at_100_by_30_across_all_tabs` | Settings tab bar, every row, focused description and footer on all eight tabs, both glyph sets, every offered locale |
| `screens::main_menu::season_offer_tests` | Both questions about a season with and without a saved game, and their notices, at `100×30` in every locale |
| `app::season_calendar_tests` | The seasons by a set date: first and last day, restart, time zone, a clock that goes back, a second window, the calm moment |
| `screens::settings::tests::seasons` | The Seasons tab: keys, clicks, the row for all seasons, days in every language, the note on a held setting, the whole tab bar at 100 columns, and 25 made-up seasons at 100×30 in every locale and both glyph sets |
| `screens::board::tests::locale_fit::the_guide_and_moves_panels_have_no_cut_section_text_at_130_by_40_in_every_offered_locale` | Both side panels at `130×40`, all variants and offered locales: no shortened section or entry text |
| `widgets::guide::tests::every_guide_label_fits_the_window_in_every_offered_locale` | Every `board.guide.*` label, win note and goal in the Guide window width, all variants and offered locales, including the semi-automatic waste key and hint modes |
| `widgets::overlay::moves_window::tests::every_label_and_its_reasons_fit_the_window_at_100_by_30_in_every_offered_locale` | Every `board.moves.*` title, label and applicable reason in the Moves window at `100×30`, every offered locale |
| `screens::stats::tests` and the other existing locale fit tests | Player, Help/How to play, Dock, Win, No moves, No win, searching, alarms and theme/achievement screens at `100×30` |

Known limit at `100×30` outside the tested history: a Statistics summary row combining the
longest variant name with the longest mode name in one row is wider than 100 columns in
`de-DE` (104), `es-ES` (102), `nl-NL` (107) and `ro-RO` (102).

## Accessibility audit items (P9-04)

Rules from `AGENTS.md` and `docs/tech/architecture/tui.md`:

| Item | Requirement | How to check | Mode | Key source / test files |
|---|---|---|---|---|
| `A11Y-01` | Every action works by keyboard and mouse | Walk `Action::ALL` and every journey in this plan; confirm gaps listed in Open questions are resolved or documented | auto + manual | `crates/tui/src/input/table/bindings.rs`, `crates/tui/src/accessibility_tests.rs`, `footer.rs` |
| `A11Y-02` | Focus visible without color | Verify `►` (ASCII `>`), bold reverse video on buttons (`Theme::focused_button`), active tab `[Name]` style (`Theme::active_tab`), and focus borders in `HighContrast`, `Monochrome`, and `Ascii` | auto | `crates/tui/src/accessibility_tests/focus.rs`, `crates/tui/src/widgets/focus.rs` |
| `A11Y-03` | Selection and targets visible without color | Verify picked cards (`●` / carry border/aura), targets (`+` / target halo), hints (`?→` / `→?` / hint border), and blocked settings values `(value)` render distinct shapes/symbols | auto | `crates/tui/src/accessibility_tests/board.rs`, `crates/tui/src/widgets/aura.rs`, `card/` |
| `A11Y-04` | Color never the only carrier of information | Verify suits have distinct symbols/letters (`♣♦♥♠` / `cdhs`), winnability uses `√ × ? ·`, achievements use icon vs `·` + `"Not yet"`, an unavailable button is `( label )` vs `[ label ]`, and inactive moves use `×` + reason | auto | `crates/tui/src/widgets/card/`, `crates/tui/src/widgets/overlay/dock.rs`, `crates/tui/src/widgets/moves.rs` |
| `A11Y-05` | Contrast ratios meet targets | Verify every built-in theme meets `TEXT_PAIRS` ≥ `4.5:1`, `GRAPHIC_PAIRS`/`MARK_PAIRS`/`field_edge` ≥ `3.0:1`, and `HighContrast` / low-vision mode ≥ `7.0:1` across true color, 256-color, and 16-color resolution | auto | `crates/tui/src/theme/`, `crates/tui/src/theme/exceptions_tests.rs`, `crates/tui/src/accessibility_tests.rs` |
| `A11Y-06` | Color-vision deficiency modes | Inspect `Protanopia`, `Deuteranopia`, `Tritanopia`, and `Monochrome` (with and without `four_color_deck`): all 4 suits remain distinct in non-Monochrome modes | auto + manual | `crates/tui/src/theme/resolve.rs`, `candidates.rs` |
| `A11Y-07` | ASCII fallback and WGL4 purity | Verify `GlyphMode::Ascii` emits printable ASCII only (`J-MNU-09`, board, dialogs, settings, stats, achievements) and `GlyphMode::Unicode` emits WGL4 only (plus Romanian `ș`/`ț`) | auto | `crates/tui/src/wgl4.rs`, `crates/tui/src/accessibility_tests/focus.rs` |
| `A11Y-08` | Reduced motion | Verify `reduced_motion = true` stops `SolverWorkWidget` spinner (`●` / `*`) and jumps win celebrations to their final frame | auto | `crates/tui/src/widgets/solver_work.rs`, `crates/tui/src/celebration/` |
| `A11Y-09` | No information given by sound alone | Verify every `SoundCue` duplicates visible feedback (`Now:` status note, illegal refusal text, win dialog, menu cues) and the entire game is playable with `sound = false` | auto + manual | `crates/tui/src/accessibility_tests.rs`, `crates/tui/src/screens/board/status.rs` |
| `A11Y-10` | Every control has a text label | Verify `Now:` plain-text readout (`announce.rs`), footer labels from `KEY_TABLE`, icon buttons accompanied by text (`Esc: Close`, `x: Mute now`, `Listen`/`Stop` footer), and no unlabeled interactive cells | auto | `crates/tui/src/announce.rs`, `crates/tui/src/accessibility_tests/footer_labels.rs` |
| `A11Y-11` | Real-world readability | Human check of font sizing, flicker, drag feel, and `100×30` vs maximized legibility on physical screens | manual | U-03 terminal matrix |

## Manual terminal matrix (U-03)

Agents cannot verify real terminal emulators, OS window management, hardware audio, or physical
clipboard behavior. U-03 (`docs/task_list/phase-09.md`) executes `J-TRM-01`, `J-TRM-02`, and
`J-TRM-03` (plus `J-SET-07` on classic Windows console) across the 8 required environments:

- Windows 10/11 CMD
- Windows PowerShell
- Windows Terminal
- EXE by double click (own console window, no second window)
- Linux graphical terminal
- macOS Terminal
- SSH to Linux (musl build; sound n/a)
- PuTTY (sound n/a)

In one environment, U-03 also exercises every theme (13 built-in), complete locales, every front and
back style in each glyph mode (`Unicode`, `ASCII`, `oXySol font`), 16-color mode, `100×30` and
maximized windows, both sound styles (`Soft`, `Retro`), keyboard-only and mouse-only full games, and
terminal state after normal exit and forced panic.

## Coverage tables

### Screen and overlay coverage

| Screen / overlay / layer | Source file(s) | Journey IDs |
|---|---|---|
| Global shortcuts & `quit_asked` layer | `crates/tui/src/app/quit.rs`, `input/table/bindings.rs` | `J-GLB-01`, `J-GLB-02`, `J-GLB-03`, `J-GLB-04`, `J-GLB-05` |
| Size notice (`too_small`) | `crates/tui/src/widgets/too_small.rs` | `J-SIZ-01`, `J-SIZ-02`, `J-SIZ-03`, `J-SIZ-04` |
| `Screen::MainMenu` (+ banner, language picker) | `crates/tui/src/screens/main_menu/` | `J-MNU-01`..`J-MNU-12` |
| Seed flow (`BeforeSeed` + `SeedScreen` 4 pages) | `crates/tui/src/screens/main_menu/seed_screen.rs`, `seed.rs` | `J-SED-01`..`J-SED-07` |
| `Screen::GameSelect` | `crates/tui/src/screens/game_select/` | `J-GSL-01`..`J-GSL-08` |
| `Screen::Board` (common chrome & actions) | `crates/tui/src/screens/board/` | `J-BRD-01`..`J-BRD-23` |
| `Screen::Settings` — `Popular` | `crates/tui/src/screens/settings/tab_fields.rs` | `J-SET-01`, `J-SET-02` |
| `Screen::Settings` — `Cards` | `crates/tui/src/screens/settings/tab_fields.rs` | `J-SET-01`, `J-SET-03` |
| `Screen::Settings` — `Display` | `crates/tui/src/screens/settings/tab_fields.rs` | `J-SET-01`, `J-SET-04`..`J-SET-07`, `J-SET-14`, `J-SET-15` |
| `Screen::Settings` — `Sound` | `crates/tui/src/screens/settings/tab_fields.rs` | `J-SET-01`, `J-SET-08`..`J-SET-11` |
| `Screen::Settings` — `Gameplay`, `Rules`, `System` | `crates/tui/src/screens/settings/tab_fields.rs` | `J-SET-01`, `J-SET-12`, `J-SET-13` |
| `Modal::Player` | `crates/tui/src/widgets/overlay/player_window.rs`, `player_window/key_line.rs` | `J-PLY-01`..`J-PLY-06` |
| `Modal::Help` — `Keys` tab | `crates/tui/src/widgets/overlay/help.rs` | `J-HLP-01`, `J-HLP-02`, `J-HLP-06` |
| `Modal::Help` — `Rules` tab (11 families) | `crates/tui/src/widgets/overlay/how_to_play/` | `J-HLP-02`, `J-HLP-03`, `J-HLP-06` |
| `Modal::Help` — `Command line` tab | `crates/tui/src/widgets/overlay/command_line.rs` | `J-HLP-02`, `J-HLP-04`, `J-HLP-06` |
| Docked Help (`centre` / `right` / `left`) | `crates/tui/src/widgets/overlay/dock.rs`, `app/dock.rs` | `J-HLP-05`, `J-HLP-07`..`J-HLP-10`, `J-BRD-23` |
| `Screen::Stats` | `crates/tui/src/screens/stats.rs` | `J-STA-01`..`J-STA-06` |
| `Screen::Achievements` | `crates/tui/src/screens/achievements.rs` | `J-ACH-01`..`J-ACH-03` |
| `Modal::Guide` | `crates/tui/src/widgets/overlay/guide_window.rs` | `J-OVL-01`, `J-BRD-15` |
| `Modal::Moves` | `crates/tui/src/widgets/overlay/moves_window.rs` | `J-OVL-02`, `J-BRD-16` |
| `Modal::Quick` | `crates/tui/src/widgets/overlay/quick_options.rs` | `J-OVL-03`, `J-BRD-17` |
| `TextDialog::Pause` | `crates/tui/src/widgets/overlay/pause.rs` | `J-OVL-04`, `J-BRD-21`, `J-GLB-04` |
| `Modal::Win` | `crates/tui/src/widgets/overlay/win.rs` | `J-OVL-05`, `J-KLO-02`, `J-SPD-02`, `J-FRC-01`, `J-PYR-02`, `J-YUK-01`, `J-SCR-01` |
| `TextDialog::NoMoves` | `crates/tui/src/widgets/overlay/no_moves.rs` | `J-OVL-06` |
| `TextDialog::NoWin` | `crates/tui/src/widgets/overlay/no_moves.rs` | `J-OVL-07` |
| `TextDialog::Confirm` | `crates/tui/src/widgets/overlay/text_dialog.rs` | `J-MNU-03`, `J-BRD-10`, `J-BRD-21`, `J-SET-04`, `J-SET-13` |
| `TextDialog::GraphicsCheck` | `crates/tui/src/widgets/overlay/graphics_check.rs` | `J-OVL-08`, `J-SET-06` |
| `TextDialog::Search` | `crates/tui/src/widgets/overlay/search.rs` | `J-OVL-09` |
| `TextDialog::Alert` | `crates/tui/src/widgets/overlay/text_dialog.rs` | `J-OVL-10`, `J-SET-14`, `J-PER-02` |
| Persistence, CLI & real terminals | `src/`, `tests/e2e/`, U-03 | `J-PER-01`..`J-PER-04`, `J-TRM-01`..`J-TRM-03` |

### Game variant coverage

| Family | Variant (slug) | Rule journeys |
|---|---|---|
| Klondike | `klondike_one` | `J-KLO-01`, `J-KLO-02` |
| Klondike | `klondike_three` | `J-KLO-01` |
| Spider | `spider_one` | `J-SPD-01`, `J-SPD-02` |
| Spider | `spider_two` | `J-SPD-01` |
| Spider | `spider_four` | `J-SPD-01` |
| FreeCell | `free_cell` | `J-FRC-01` |
| FreeCell | `bakers_game` | `J-FRC-02` |
| FreeCell | `eight_off` | `J-FRC-03` |
| FreeCell | `seahaven_towers` | `J-FRC-04` |
| Pyramid | `pyramid_relaxed` | `J-PYR-01`, `J-PYR-02` |
| Pyramid | `pyramid_classic` | `J-PYR-01` |
| Yukon | `yukon_classic` | `J-YUK-01` |
| Yukon | `yukon_russian` | `J-YUK-02` |
| Yukon | `yukon_alaska` | `J-YUK-03` |
| Yukon | `yukon_moosehide` | `J-YUK-04` |
| Yukon | `yukon_australian` | `J-YUK-05` |
| Scorpion | `scorpion_classic` | `J-SCR-01` |
| Scorpion | `scorpion_wasp` | `J-SCR-02` |
| Scorpion | `scorpion_three_blind_mice` | `J-SCR-03` |
| Golf | `golf` | `J-GLF-01` |
| TriPeaks | `tri_peaks` | `J-TPK-01` |
| Canfield | `canfield` | `J-CNF-01` |
| La Belle Lucie | `belle_lucie` | `J-LBL-01` |
| Monte Carlo | `monte_carlo` | `J-MCA-01` |
| Monte Carlo | `monte_carlo_thirteens` | `J-MCT-01` |
| Monte Carlo | `nestor` | `J-NST-01` |

Every variant is also covered by the applicable common journeys in
[Common board journeys by game variant](#common-board-journeys-by-game-variant) and its `Rules`
sub-tab in `J-HLP-03`.

## Existing tests and scenarios

| Location | What it already covers | Gap left for P9-02 |
|---|---|---|
| `tests/e2e/main.rs` | Binary `--version`, `--help`, unknown/bad args, unwritable `OXYSOL_HOME`, portable marker, log redaction, child env isolation, panic hook & log rotation, non-`dev-bridge` rejection | None: `J-PER-03` and `J-PER-04` |
| `tests/e2e/cli.rs` | `--lang` on help/version/errors, unknown game/incomplete lang errors, `--game`/`--seed`/`--lang` startup, abandoning saved game while preserving stored language | None: `J-PER-03` |
| `tests/e2e/scenarios.rs` | Menu open & Quit by clicks, the same seed dealing the same game | None: the journeys of the board and the menus hold the rest |
| `tests/e2e/board_moves.rs` | `J-BRD-01` to `J-BRD-08` | None |
| `tests/e2e/board_undo_hints.rs` | `J-BRD-09` to `J-BRD-11`; `Full` hints only without a solver answer | None |
| `tests/e2e/board_solver.rs` | `J-BRD-12` to `J-BRD-14` on a solver double that keeps the contract of the port: a win with its level, no win, undecided, stopped, too late | None |
| `tests/e2e/board_panels.rs` | `J-BRD-15` to `J-BRD-22`, with a real export file and the saved settings and game read back | None |
| `tests/e2e/board_margins.rs` | `J-BRD-23`: whole card and aura at the outer piles at `200×60` with both panels and Help docked left and right | None |
| `tests/e2e/board_windows.rs` | `J-OVL-01` to `J-OVL-04` | None |
| `tests/e2e/endings.rs` | `J-OVL-05` to `J-OVL-07`, with the personal bests of four wins in one real database | None |
| `tests/e2e/notices.rs` | `J-OVL-08`, `J-OVL-10` | None |
| `tests/e2e/winnable_search.rs` | `J-OVL-09` on the solver double | None |
| `tests/e2e/klondike.rs` | `J-KLO-01`, `J-KLO-02` | None |
| `tests/e2e/spider.rs` | `J-SPD-01`, `J-SPD-02` | None |
| `tests/e2e/freecell.rs` | `J-FRC-01` to `J-FRC-04` | None |
| `tests/e2e/pyramid.rs` | `J-PYR-01`, `J-PYR-02` | None |
| `tests/e2e/yukon.rs` | `J-YUK-01` to `J-YUK-05` | None |
| `tests/e2e/scorpion.rs` | `J-SCR-01` to `J-SCR-03` | None |
| `tests/e2e/golf.rs` | `J-GLF-01` | None |
| `tests/e2e/tripeaks.rs` | `J-TPK-01` | None |
| `tests/e2e/canfield.rs` | `J-CNF-01` | None |
| `tests/e2e/belle_lucie.rs` | `J-LBL-01` | None |
| `crates/tui/src/screens/board/tests/{monte_carlo,nestor}.rs`, `crates/tui/src/app/monte_carlo_solver_tests.rs` | `J-MCA-01`, `J-MCT-01`, `J-NST-01` as component tests, with the search for a winnable deal and the best moves | No journey tests in `tests/e2e/` |
| `tests/e2e/settings.rs` | `J-SET-01` to `J-SET-06` | None |
| `tests/e2e/settings_sound.rs` | `J-SET-08` to `J-SET-11`, over an audio double that plays samples on the test clock | None |
| `tests/e2e/help.rs`, `tests/e2e/help_dock.rs` | `J-HLP-01` to `J-HLP-10`, with the text of the Command line tab compared to the output of the built program | None |
| `tests/e2e/player.rs`, `tests/e2e/player_silence.rs` | `J-PLY-01` to `J-PLY-06`, with the pieces of the embedded library | The reasons of silence other than a missing device, and the labels read from the key table, are unit tests in `crates/tui/src/app/player_tests/` |
| `tests/e2e/stats.rs` | `J-STA-01` to `J-STA-06`, with a history written to the real database and the checks on the solver double | None |
| `tests/e2e/achievements.rs` | `J-ACH-01` to `J-ACH-03`, with a game that is started and one that is won | None |
| `tests/e2e/settings_gameplay.rs` | `J-SET-12` to `J-SET-15`, with a real history and theme files | None |
| `tests/e2e/persistence.rs` | `J-PER-01`, `J-PER-02` and the database of a portable copy (`J-PER-04`), on the in-process harness over real SQLite files | None |
| `tests/e2e/global_keys.rs` | `J-GLB-01` to `J-GLB-05` on every screen, by keys and by mouse | None |
| `tests/e2e/size_notice.rs` | `J-SIZ-01` to `J-SIZ-04` | None |
| `tests/e2e/main_menu.rs` | `J-MNU-01` to `J-MNU-09`, with the saved settings read back from the real SQLite file | None |
| `tests/e2e/game_menu.rs` | `J-GSL-01` to `J-GSL-08`, with a folded group read back in a second run | None |
| `tests/e2e/seed_flow.rs` | `J-SED-01` to `J-SED-07`, with a real history of three games | None |
| `tests/e2e/deals.rs` | Every pinned deal holds on the engine: the moves it takes, the moves it refuses with the reason, and its ending | None |
| `dev/scenarios/*.jsonl` | Baseline visual frames + layout linter checks (`80×24`, `100×30`, `120×40`, `160×50`): `menu`, `game_select`, `settings`, `stats`, `player`, `seed_screen`, `achievements`, `help`, `board_windows`, `dialogs`, `winnable`, and the boards of every family (`monte_carlo_thirteens` and `nestor` have files of their own) | Missing `win`, `no_moves`, `no_win`, `graphics_check`, `search` |
| `tests/integration/*.rs` (17 modules) | `audio`, `autosave`, `migration`, `sqlite_storage`, `storage_queries`, and all `dev_bridge*` protocol/script/warning/action/play/options/describe/capture tests | Unit/integration level, not full player UI journeys |
| `crates/tui/src/accessibility_tests.rs` + `board.rs`, `focus.rs`, `footer.rs`, `footer_hover.rs`, `footer_labels.rs` | `Action::ALL` keys & help lines, keyboard reachability of menu/variants/settings/dialogs, contrast of `TEXT_PAIRS`, WGL4/ASCII checks, board pile reachability, footer clicks/hover/labels | None |
| `crates/tui/src/wide_locale_tests.rs` + `wide_locale_tests/screens.rs` | Synthetic two-cell wide locale checks on screens and overlays at `100×30` (straight frames, no split wide chars, wrapping, hitboxes) | The real `zh-CN` and `ja-JP` are checked by the tests over every offered locale |
| `crates/core/tests/` | Golden deals, flow tests (`golf`, `tripeaks`, `stock`), playout contract across variants/options, curated seeds, solver memory/perf/stop, `no_win_claims`, `hint_no_op` | Core engine only; UI wiring and win/no-win dialogs need P9-02 |
| `crates/tui/src/app/*_tests.rs` & `screens/*/tests*` | Deep component tests for `best_move`, `deals`, `dock`, `events`, `listen`, `menu_cues`, `persist`, `player`, `priority`, `quick_sound`, `quit`, `records`, `user_theme`, `win`, `belle_lucie`, `canfield`, `three_blind_mice`, etc. | Fragmented unit tests; P9-02 ties full journeys together under `J-<AREA>-<NN>` names |

## Order of work for P9-02

Split P9-02 into small PR-sized pieces so each PR compiles cleanly, runs fast, and isolates failures:

1. **PR 1 — Harness helpers & seed discovery:** `Setup` (size, terminal, command line) and the board helpers in
   `tests/e2e/support/`, the pinned deals for every row that needs one, and `J-PER-01`..`J-PER-04`. Each later PR adds
   the helpers its own journeys need.
2. **PR 2 — Global, size notice, main menu & seed flow:** implement `J-GLB-01`..`J-GLB-05`,
   `J-SIZ-01`..`J-SIZ-04`, `J-MNU-01`..`J-MNU-12`, `J-SED-01`..`J-SED-07`. Fast, high-value shell
   checks that every later PR relies on.
3. **PR 3 — Game menu & common board chrome:** implement `J-GSL-01`..`J-GSL-08` and
   `J-BRD-01`..`J-BRD-11`, `J-BRD-15`..`J-BRD-23` (including `200×60` margin regression checks for
   acceptance-0.7 B1/C1–C3).
4. **PR 4 — Solver-backed board actions & dead-end overlays:** implement `J-BRD-12`..`J-BRD-14`,
   `J-OVL-01`..`J-OVL-10` (Guide, Moves, Quick options, Pause, Win, NoMoves, NoWin, GraphicsCheck,
   Search, Alerts).
5. **PR 5 — Variant wins (acceptance-0.7 gaps):** implement `J-KLO-01`..`J-KLO-02`,
   `J-SPD-01`..`J-SPD-02`, `J-FRC-01`..`J-FRC-04`, `J-PYR-01`..`J-PYR-02`,
   `J-YUK-01`..`J-YUK-05`, `J-SCR-01`..`J-SCR-03`.
6. **PR 6 — Remaining single-variant families:** implement `J-GLF-01`, `J-TPK-01`, `J-CNF-01`,
   `J-LBL-01` (covering redeal undo and Merci states).
7. **PR 7 — Settings, Player, Help/Dock, Statistics & Achievements:** implement
   `J-SET-01`..`J-SET-06`, `J-SET-08`..`J-SET-15`, `J-PLY-01`..`J-PLY-06`,
   `J-HLP-01`..`J-HLP-10`, `J-STA-01`..`J-STA-06`, `J-ACH-01`..`J-ACH-03`.
8. **PR 8 — Missing baseline scenarios:** add `dev/scenarios/` entries for `player` and `seed_screen`,
   and a filled history to `stats`.

The scenarios of Scorpion, Golf, TriPeaks, Canfield and La Belle Lucie, also at `200×60`, came later, with card
[P9-80](../task_list/phase-09.md).

## Open questions

Every point names the card that settles it.

### Actions with only one input path (keyboard-only or mouse-only)

The accessibility audit [P9-04](../task_list/phase-09.md) decides about these gaps.

| Action | Gap | Card |
|---|---|---|
| `BoardCommand::ZoomAuto` (`0`, `crates/tui/src/screens/board/zoom.rs`) | No mouse button on the board sets the card size to `Auto`; `Ctrl+ScrollUp` and `Ctrl+ScrollDown` only step it. With the mouse the way is Settings → `Cards` → `Card size` → `Auto`. | P9-04 |
| `BoardCommand::Export` (`x`, `crates/tui/src/screens/board/control_targets.rs`) | Clickable as a row of the possible moves panel or window, but without a button in the `Do:` row. | P9-04 |
| `BoardCommand::RunMore` (`+`) and `RunLess` (`-`, `crates/tui/src/screens/board/commands.rs`) | No buttons, by design: the mouse clicks the card at the wanted depth. | P9-04 |
| Typed sound level, 0–100 (`crates/tui/src/screens/settings/mouse_controls.rs`) | Digits need the keyboard; the slider snaps to multiples of 5%. | P9-04 |
| `Ctrl+C` (`Nav::ForceQuit`) and `q` (`Nav::Quit`) | Keyboard-only over an open window and under the size notice; else the main menu has `Quit`. | P9-04 |
| Win-screen keys `x`, `X`, `+`, `-`, `Esc` (`crates/tui/src/widgets/overlay/win_controls.rs`, `win_controls/input.rs`) | Buttons and a slider exist beside them; check that every one matches the key its label names. | P9-04 |
