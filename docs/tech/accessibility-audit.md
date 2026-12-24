# Accessibility audit of the game

## Abstract

This audit compares oXySol with the accessibility rules of [AGENTS.md](../../AGENTS.md) and with the rows `A11Y-01` to `A11Y-11` of
the [UI test plan](ui-test-plan.md). Each rule has a status (met, partial or missing) and its evidence: an automatic test, a place in the
code, or a measurement of the running game. No rule is missing. Of twelve, nine are met (two of them
with a remark) and three are partial. The [findings](#findings-from-the-most-to-the-least-harmful) say what a player notices and what
is proposed.

The two open findings that matter most:

- On a board of 100×30 most games show no way to Help, neither as a hint nor as a mouse button.
- The letters of empty piles and the covered cards of Pyramid are fainter than the text target.

Screen readers are outside this audit: the game was not tested with any, and the player site says so.

## Table of contents

- [How the game was measured](#how-the-game-was-measured)
- [Status of every rule](#status-of-every-rule)
- [Measured contrast by color depth](#measured-contrast-by-color-depth)
- [Findings, from the most to the least harmful](#findings-from-the-most-to-the-least-harmful)
  - [Help is neither shown nor clickable on most boards at 100×30](#help-is-neither-shown-nor-clickable-on-most-boards-at-10030)
  - [Letters of empty piles are fainter than text should be](#letters-of-empty-piles-are-fainter-than-text-should-be)
  - [Covered cards of Pyramid are dimmed below the text target](#covered-cards-of-pyramid-are-dimmed-below-the-text-target)
  - [`q` does nothing over an open window](#q-does-nothing-over-an-open-window)
  - [ASCII mode still shows a few dashes and dots](#ascii-mode-still-shows-a-few-dashes-and-dots)
  - [The notice after "Not now" is cut](#the-notice-after-not-now-is-cut)
- [Findings that are fixed](#findings-that-are-fixed)
- [Decisions about actions with one input path](#decisions-about-actions-with-one-input-path)
- [Earlier contrast findings, measured again](#earlier-contrast-findings-measured-again)
- [Known limitations for the player FAQ](#known-limitations-for-the-player-faq)
- [What the automatic checks do not cover](#what-the-automatic-checks-do-not-cover)

## How the game was measured

The game was built with the feature `dev-bridge` and driven by keys and clicks as described in
[dev-bridge.md](architecture/dev-bridge.md), at 100×30 in English unless a row says otherwise.

- **Contrast of the drawn cells.** All 11 built-in themes × 3 color depths × 5 color-vision modes × low vision off and on: 330
  combinations, up to 25 screens each (menus, every settings tab, windows, statistics, four boards, a hint and a carried card). The
  WCAG ratio was computed from the colors of the drawn cells, 493,033 runs of text or signs in all, with the table color `Theme`.
- **Table colors, card faces and card backs.** Every theme with all seven table colors at true color and 16 colors; every theme with three
  backs and five faces on three table colors at all three depths.
- **Focus.** 3,840 key presses on menus, settings, windows, Help and seven boards, with Unicode and ASCII signs, and a second run on ten boards.
  After every key that moved the focus, the characters of the screen were compared without their colors. This run used the default theme,
  because a theme does not change the characters.
- **Limits of the method.** A terminal decides itself how much it dims a cell (`Modifier::DIM`) and which shades its 16 named colors have. The
  ratios for dimmed cells use the 60 % of the snapshot renderer, and the ratios at 16 colors use the reference palette of the theme tests.

## Status of every rule

| Rule | Plan | Status | Evidence | Open findings |
|---|---|---|---|---|
| Every action works by keyboard | `A11Y-01` | met | `accessibility_tests.rs`: `every_action_has_a_key_and_a_help_line`, `every_main_menu_item_is_reached_and_runs_by_keyboard`, `every_variant_is_reached_and_dealt_by_keyboard`, `every_settings_row_is_reached_by_keyboard_while_its_switches_are_on`, `every_dialog_closes_and_confirm_takes_yes_by_keyboard`; `accessibility_tests/board.rs`: `every_pile_of_every_variant_is_reached_with_the_arrow_keys` | [`q` over a window](#q-does-nothing-over-an-open-window) contradicts Help, but `Ctrl+C` works there |
| Every action works by mouse | `A11Y-01` | partial | `accessibility_tests/footer.rs`: the eight tests `every_button_of_the_…_does_what_its_key_does`; [the table of single input paths](#decisions-about-actions-with-one-input-path) | [Help on the board](#help-is-neither-shown-nor-clickable-on-most-boards-at-10030), [limitations](#known-limitations-for-the-player-faq) |
| Focus is visible without color | `A11Y-02` | met | `accessibility_tests/focus.rs`; `widgets/overlay/tab_focus_tests.rs`: `active_tab_and_focused_button_differ_without_color_in_every_theme_vision_and_glyph_mode`; measured: 2,400 focus changes and 362 in the second run, all of them changed characters | none |
| Selection and targets are visible without color | `A11Y-03` | met | `accessibility_tests/board.rs`: `focus_selection_targets_face_down_cards_and_suits_read_without_color`, `the_halo_of_the_focus_and_of_a_carried_run_read_without_color` | none |
| Color is never the only carrier of information | `A11Y-04` | met | the same two tests; a covered card has a dotted frame (`widgets/card/frame.rs:43`, ASCII line 52); answers of the solver have the signs `√ × ?`; a refused auto-finish has the sign and the color of a refusal | none |
| Every text and graphic pair meets its target | `A11Y-05` | partial | `theme/resolve_tests.rs`: `every_contrast_pair_reaches_its_target_on_resolved_true_color_and_256_colors`, `every_table_colour_keeps_its_pairs_and_the_edge_of_the_field_on_true_color_and_256_colors`; `theme/sixteen_tests.rs`: `every_ansi16_pair_reaches_target_or_is_a_documented_exception` and `a_chosen_table_colour_keeps_its_hue_at_16_colors`, both with every table color; `theme/tests.rs`: `low_vision_reaches_seven_to_one_on_every_text_pair_for_every_theme_and_vision`; [measured values](#measured-contrast-by-color-depth) | [empty piles](#letters-of-empty-piles-are-fainter-than-text-should-be), [covered cards](#covered-cards-of-pyramid-are-dimmed-below-the-text-target) |
| Meanings stay apart in every color-vision mode | `A11Y-06` | met | `theme/tests.rs`: `simulated_meaning_tokens_maintain_minimum_color_difference`, `four_color_suits_keep_contrast_and_distinctness_under_simulation`; `theme/sixteen_tests.rs`: `every_non_monochrome_four_color_tint_has_four_distinct_named_suits` | none |
| ASCII mode draws only ASCII | `A11Y-07` | partial | `accessibility_tests/focus.rs` and `accessibility_tests/board.rs` (signs); measured on 25 screens | [dashes and dots in texts](#ascii-mode-still-shows-a-few-dashes-and-dots) |
| Reduced motion stops animations | `A11Y-08` | met, one limitation | `celebration/playback_tests.rs`: `reduced_motion_starts_on_final_static_frame_as_done`; `widgets/solver_work.rs`: `the_sign_moves_with_the_frame_and_stands_still_with_reduced_motion`; measured on the win screen for 6 s: no changed frame with it, 20 without | [auto-finish](#known-limitations-for-the-player-faq) |
| Nothing is told by sound alone | `A11Y-09` | met | `accessibility_tests.rs`: `every_rejection_and_board_event_is_announced_in_every_offered_locale`; every refusal tried on the board and in the menus also gave a text or a visible reason | none |
| Every control has a text label | `A11Y-10` | met, one notice is cut | `accessibility_tests/footer_labels.rs`; the `Now:` line names the card under the cursor in words | [the cut notice](#the-notice-after-not-now-is-cut) |
| Readable on real screens | `A11Y-11` | met | the owner went through the terminal matrix (U-03) by hand: everything OK, no remarks | none |

Paths without a folder are under `crates/tui/src/`.

## Measured contrast by color depth

The lowest ratio of everything drawn with the table color `Theme`, without the empty-pile letters and the covered cards, which have their own
findings:

| Mode | Target | True color | 256 colors | 16 colors |
|---|---|---|---|---|
| Text | 4.5:1 | 4.54 (Dracula, error text) | 4.53 (Dark, preview label) | 4.56 |
| Signs and frames | 3:1 | 3.03 (Dracula in tritanopia mode, target mark) | 3.01 (Monokai, target mark) | 3.66 |
| Text in low vision | 7:1 | at least 7.0 | at least 7.0 | at least 7.0, except red suits at 5.15 |

The 5.15:1 of red suits on a white face at 16 colors is a documented exception (`theme/exceptions_tests.rs`): only black reaches 7:1 on white
there, and black is the other suit. Rank and suit sign carry the information without the color.

Card backs reach at least 4.87:1 against the table in every measured combination.

## Findings, from the most to the least harmful

Each finding names its rule, the place, what a player notices, and one of three proposals: fix in this card, own card, or known limitation.

### Help is neither shown nor clickable on most boards at 100×30

- **Rule:** every action works by mouse (`A11Y-01`).
- **Place:** `crates/tui/src/board_entries/priority.rs` (Guide 16 and Help 17 leave the `Do:` row early) and
  `crates/tui/src/board_entries/table.rs:247` (Rules, Help and Guide are not rows of Possible moves).
- **What a player notices:** in a running game of Klondike, Spider, FreeCell, Pyramid, Scorpion, Golf, TriPeaks or Canfield nothing on the
  screen says that `?` opens the keys, and nothing can be clicked for Help or How to play. A player with a mouse has to go to the
  main menu; the Guide window has no mouse way at all there. Yukon and La Belle Lucie show both parts. At 130×40 the same games still
  lack `?: keys`, but the title of the guide panel can be clicked. The footer of Statistics, once games are recorded, lacks `? Help` at 100×30
  too; Achievements, Settings and the lists of games and seeds have it.
- **Also:** the comment of `priority.rs` says that every action must stay reachable by mouse, which is not true for these three.
- **Proposal:** fix in this card. Keep `?: keys` in the row longer than `Restart`, which also has a place in quick options, in Possible moves and in the
  pause window, and add Help, How to play and Guide to Possible moves, whose button is always shown.

### Letters of empty piles are fainter than text should be

- **Rule:** text at 4.5:1, or 7:1 in low vision (`A11Y-05`).
- **Place:** `crates/tui/src/widgets/card/mod.rs:236` draws the letters (`A`, `K`, `13`, the base rank of Canfield) with `Slot` on `Table`, a pair that
  the theme tests hold only to the 3:1 of a frame.
- **What a player notices:** the letter that says what an empty pile accepts is hard to read, also with **Low vision** on, where the site promises 7:1
  for all text.
- **Measured:**

  | Mode | Lowest at true color | Lowest at 256 | Lowest at 16 | Themes below target |
  |---|---|---|---|---|
  | Normal, target 4.5 | 3.13 (Monokai) | 3.11 (Nord) | 3.66 (Gruvbox) | 7, 8 and 2 |
  | Low vision, target 7 | 3.21 (Nord) | 3.11 | 3.66 | 9, 9 and 3 |

- **Proposal:** fix in this card. Draw the letters with `TableText`, which already meets 4.5:1 and 7:1 on the table; the frame of the pile stays as it is.

### Covered cards of Pyramid are dimmed below the text target

- **Rule:** text at 4.5:1 (`A11Y-05`).
- **Place:** `crates/tui/src/widgets/card/mod.rs:140` adds `Modifier::DIM` to the whole card. Only Pyramid shows it: covered cards of TriPeaks lie
  face down.
- **What a player notices:** rank and suit of a covered card, which a player needs for planning, are faint. The High contrast theme without
  the low-vision switch does it too. Low vision does not dim.
- **Measured, with the dimming of the snapshot renderer:** 2.44 to 4.31 at true color, 2.32 to 4.48 at 256 colors, down to 2.52 at 16 colors. Real
  terminals differ.
- **Proposal:** fix in this card. Do not dim the rank and the suit. The dotted frame already says "covered" without color.

### `q` does nothing over an open window

- **Rule:** every action works by keyboard (`A11Y-01`), and Help tells the truth about it.
- **Place:** `crates/tui/src/app/event.rs`, `run`: `q` is a global key only while no window takes the keys.
- **What a player notices:** Help lists `q Quit`, but pressing it in Help, or in Possible moves, the guide, quick options, the pause, How to play or a
  question, does nothing and gives no reason. `Ctrl+C` asks the quit question in all seven.
- **Proposal:** fix in this card, if the owner agrees: `q` asks the same question over every window that has no text field. The question
  protects the game, so a wrong key costs nothing. The other choice is a line in Help that `q` works only without a window.

### ASCII mode still shows a few dashes and dots

- **Rule:** ASCII mode draws only ASCII (`A11Y-07`).
- **Place:** `locales/en-US/`: `settings.toml:151` to `153` (`0–100`), `board.toml:125`, `368` and `370`, `menu.toml:60`, `stats.toml:15`.
- **What a player notices:** in a terminal that lacks these signs, a box or a question mark inside a sentence. Of the 25 measured screens only the
  description on the Sound tab showed it. Names of languages keep their own letters on purpose, and translations need theirs.
- **Proposal:** fix in this card: plain ASCII signs in the English source texts, with a test for the English files.

### The notice after "Not now" is cut

- **Rule:** every control and message has a readable text (`A11Y-10`).
- **Place:** the notice in the main menu at 100×30 after `Not now` in the low-vision offer.
- **What a player notices:** `Low vision stays off. Turn it on in Settings, Sc...`: the name of the tab is missing.
- **Proposal:** own card. It is already part of [P8-01](../task_list/phase-09.md).

## Findings that are fixed

- **Table colors at 16 colors hid marks and labels** in every theme, down to 1.0:1. The table now keeps the named color the player chose, and
  the marks, labels and card backs on it move to the nearest named color that meets its target (`theme/named_felt.rs`). High
  contrast and low vision need 7:1, which no text reaches on Blue or Red, so there the table is Cyan and light magenta.
- **The edge of the table could vanish.** A theme without a frame now draws one when the table and the background, in the colors of the
  terminal, are closer than 3:1: at true color this was so in Dark, Dracula and Monokai with some table colors (as low as 1.04:1), and at
  16 colors in the same three themes with their own table, where both are black. In a player's own theme with a faint border the frame takes the text
  color. The frame takes one cell on each side. The cards keep
  their size at 100×30; at 130×40 those of Klondike, Golf, Scorpion and Yukon are one size smaller, as in the themes that always have a frame.
- **A refused auto-finish looked like a success.** `f` without a certain win showed `√` in the color of success.

## Decisions about actions with one input path

These are the rows of the table "Actions with only one input path" in the [UI test plan](ui-test-plan.md), each tried in the running game.

| Action | Keyboard | Mouse | Decision |
|---|---|---|---|
| Automatic card size | `0` | Settings, Cards, Card size | met: another way with the same result |
| Export of the game | `x` | the row in Possible moves, whose button is always in the `Do:` row | met |
| Longer or shorter run | `+`, `-` | click the card where the run should start | met, by design |
| Sound level | `Left`, `Right`, or typed digits 0 to 100 | the slider, in steps of 5 % | known limitation: only exact values between the steps need digits |
| Quit over a window | `Ctrl+C` | close the window, then `Quit` in the main menu | met by mouse; `q` is [a finding](#q-does-nothing-over-an-open-window) |
| Quit under the size notice | `q`, `Ctrl+C`; the answer Yes or No can also be clicked | the close button of the terminal | known limitation: the notice has no room to promise a button |
| Win screen | `x`, `X`, `+`, `-`, `Esc` | Mute now, Mute always, the slider and Skip | met: each button has the effect of its key |

## Earlier contrast findings, measured again

| Finding | Before | Today | Status |
|---|---|---|---|
| QA-R5-03, Dark at 256 colors: preview label | 3.91 | 4.53 | fixed |
| QA-R5-03, Dark at 256 colors: empty pile | 2.84 | 3.83 | fixed as a frame (3:1); its [letters](#letters-of-empty-piles-are-fainter-than-text-should-be) are not |
| QA-R5-03, Dark at 256 colors: selected frame | 2.85 | 3.02 | fixed |
| QA-R2-03, Dark at true color: letters of empty piles | 3.52 | 3.52 | still true, [a finding](#letters-of-empty-piles-are-fainter-than-text-should-be) |
| QA-R5-08, marks with little headroom | 3.11 to 3.44 | 3.11 to 3.33 for the lowest | still true and above the target; the theme tests stop any color that falls below it |
| QA-R5-08, Dracula error text | 4.54 | 4.54 | still true and above the target, guarded in the same way |

## Known limitations for the player FAQ

These points are proposed for the page [Accessibility](../site/src/accessibility.md), which today says without exceptions that every action works with the
mouse and that Reduced motion stops the animations.

- **Exact sound level:** with the mouse the level moves in steps of 5 %; other values are typed.
- **Window too small:** under the notice about the size only the keyboard asks to quit. The terminal's own close button works.
- **Auto-finish:** with Reduced motion it still plays a move every 400 ms (`crates/tui/src/screens/board/finish.rs:19`). Any key stops it, and it
  can be turned off in Settings.
- **Own theme at 16 colors:** the contrast check of a `theme.toml` tests its RGB colors, not the 16 named ones
  (`crates/tui/src/theme/manifest.rs:280`), so the author has to look at them.
- **Red suits at 16 colors:** 5.15:1 on a white card instead of 7:1 in low vision.

## What the automatic checks do not cover

Each of these gaps belongs to a finding, and its check comes with the fix, because it would fail today:

- the letters of empty piles as text,
- the contrast of dimmed cells: the theme tests compare tokens and do not see `Modifier::DIM`,
- a mouse way for each action of the board at 100×30.
