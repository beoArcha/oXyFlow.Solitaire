# Accessibility audit of the game

## Abstract

This audit compares oXySol with the accessibility rules of [AGENTS.md](../../AGENTS.md) and with the rows `A11Y-01` to `A11Y-11` of
the [UI test plan](ui-test-plan.md). Each rule has a status (met, partial or missing) and its evidence: an automatic test, a place in the
code, or a measurement of the running game. No rule is missing. All twelve are met, two of them
with a remark. The [findings](#findings-from-the-most-to-the-least-harmful) say what a player notices and what
is proposed.

One finding is open: a notice in the main menu is cut at 100×30.

Screen readers are outside this audit: the game was not tested with any, and the player site says so.

## Table of contents

- [How the game was measured](#how-the-game-was-measured)
- [Status of every rule](#status-of-every-rule)
- [Measured contrast by color depth](#measured-contrast-by-color-depth)
- [Findings, from the most to the least harmful](#findings-from-the-most-to-the-least-harmful)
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
| Every action works by keyboard | `A11Y-01` | met | `accessibility_tests.rs`: `every_action_has_a_key_and_a_help_line`, `every_main_menu_item_is_reached_and_runs_by_keyboard`, `every_variant_is_reached_and_dealt_by_keyboard`, `every_settings_row_is_reached_by_keyboard_while_its_switches_are_on`, `every_dialog_closes_and_confirm_takes_yes_by_keyboard`; `accessibility_tests/board.rs`: `every_pile_of_every_variant_is_reached_with_the_arrow_keys`; `app/quit_tests.rs`: `q_asks_over_every_window_and_no_brings_the_window_back` | none |
| Every action works by mouse | `A11Y-01` | met, with limitations | `accessibility_tests/footer.rs`: the eight tests `every_button_of_the_…_does_what_its_key_does`; `accessibility_tests/mouse_ways.rs`: `every_action_of_the_board_has_a_place_for_the_mouse`, `the_do_row_always_shows_its_fixed_buttons_in_every_game_and_language`, `a_click_reaches_every_window_of_the_moves_window_from_a_small_board`; [the table of single input paths](#decisions-about-actions-with-one-input-path) | [limitations](#known-limitations-for-the-player-faq) |
| Focus is visible without color | `A11Y-02` | met | `accessibility_tests/focus.rs`; `widgets/overlay/tab_focus_tests.rs`: `active_tab_and_focused_button_differ_without_color_in_every_theme_vision_and_glyph_mode`; measured: 2,400 focus changes and 362 in the second run, all of them changed characters | none |
| Selection and targets are visible without color | `A11Y-03` | met | `accessibility_tests/board.rs`: `focus_selection_targets_face_down_cards_and_suits_read_without_color`, `the_halo_of_the_focus_and_of_a_carried_run_read_without_color` | none |
| Color is never the only carrier of information | `A11Y-04` | met | the same two tests; a covered card has a dotted frame (`widgets/card/frame.rs:46`, ASCII line 56), also under the focus (`screens/board/tests/pyramid.rs`: `a_focused_card_under_one_or_two_others_still_looks_covered_without_color`); answers of the solver have the signs `√ × ?`; a refused auto-finish has the sign and the color of a refusal | none |
| Every text and graphic pair meets its target | `A11Y-05` | met | `theme/resolve_tests.rs`: `every_contrast_pair_reaches_its_target_on_resolved_true_color_and_256_colors`, `every_table_colour_keeps_its_pairs_and_the_edge_of_the_field_on_true_color_and_256_colors`; `theme/sixteen_tests.rs`: `every_ansi16_pair_reaches_target_or_is_a_documented_exception` and `a_chosen_table_colour_keeps_its_hue_at_16_colors`, both with every table color; `theme/tests.rs`: `low_vision_reaches_seven_to_one_on_every_text_pair_for_every_theme_and_vision`; [measured values](#measured-contrast-by-color-depth); `widgets/card/tests/slots.rs`: `placeholders_are_drawn_as_table_text_in_a_fainter_frame`; `widgets/pile/tests.rs`: `a_fresh_pyramid_deal_draws_the_covered_cards_in_the_blocked_style` | none |
| Meanings stay apart in every color-vision mode | `A11Y-06` | met | `theme/tests.rs`: `simulated_meaning_tokens_maintain_minimum_color_difference`, `four_color_suits_keep_contrast_and_distinctness_under_simulation`; `theme/sixteen_tests.rs`: `every_non_monochrome_four_color_tint_has_four_distinct_named_suits` | none |
| ASCII mode draws only ASCII | `A11Y-07` | met | `accessibility_tests/focus.rs` and `accessibility_tests/board.rs` (signs); `glyphs/tests.rs`: `every_sign_in_the_texts_of_a_latin_or_cyrillic_locale_has_a_plain_one`; measured on 1,803 screens at 100×30 in 14 languages; letters of a language stay, also in the names of languages | none |
| Reduced motion stops animations | `A11Y-08` | met, one limitation | `celebration/playback_tests.rs`: `reduced_motion_starts_on_final_static_frame_as_done`; `widgets/solver_work.rs`: `the_sign_moves_with_the_frame_and_stands_still_with_reduced_motion`; measured on the win screen for 6 s: no changed frame with it, 20 without | [auto-finish](#known-limitations-for-the-player-faq) |
| Nothing is told by sound alone | `A11Y-09` | met | `accessibility_tests.rs`: `every_rejection_and_board_event_is_announced_in_every_offered_locale`; every refusal tried on the board and in the menus also gave a text or a visible reason | none |
| Every control has a text label | `A11Y-10` | met, one notice is cut | `accessibility_tests/footer_labels.rs`; the `Now:` line names the card under the cursor in words | [the cut notice](#the-notice-after-not-now-is-cut) |
| Readable on real screens | `A11Y-11` | met | the owner went through the terminal matrix (U-03) by hand: everything OK, no remarks | none |

Paths without a folder are under `crates/tui/src/`.

## Measured contrast by color depth

The lowest ratio of everything drawn with the table color `Theme`:

| Mode | Target | True color | 256 colors | 16 colors |
|---|---|---|---|---|
| Text | 4.5:1 | 4.54 (Dracula, error text) | 4.53 (Dark, preview label) | 4.56 |
| Signs and frames | 3:1 | 3.03 (Dracula in tritanopia mode, target mark) | 3.01 (Monokai, target mark) | 3.66 |
| Text in low vision | 7:1 | at least 7.0 | at least 7.0 | at least 7.0, except red suits at 5.15 |

The 5.15:1 of red suits on a white face at 16 colors is a documented exception (`theme/exceptions_tests.rs`): only black reaches 7:1 on white
there, and black is the other suit. The exception also covers the colors of the four-color deck and the faces Ivory and Light gray; on Light gray
red has 4.09:1, blue 3.86:1 and magenta 3.64:1. Rank and suit sign carry the information without the color.

Card backs reach at least 4.87:1 against the table in every measured combination.

## Findings, from the most to the least harmful

Each finding names its rule, the place, what a player notices, and one of three proposals: fix in this card, own card, or known limitation.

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
- **Letters of empty piles were fainter than text should be.** The letter that says what an empty pile takes (`A`, `K`, `13`, a base rank), and
  the key and count of a spent redeal field in La Belle Lucie, were drawn in the color of the pile frame: as low as 3.11:1, also in low
  vision. They now have the color of table text, which meets 4.5:1 and 7:1; the frame is as before.
- **Covered cards of Pyramid were dimmed** to between 2.3:1 and 4.5:1. They now have the colors of every other card. The dotted frame and the
  missing pictogram say "covered" without color, and the focus keeps the dotted sides between its own corners, because the cards below can hide
  the place of the pictogram. No card uses the dim attribute any more, whose strength each terminal decides itself.

- **ASCII mode showed a few dashes and dots** of the texts, such as `0–100`. It now draws a plain sign in the same cell for every dash,
  middle dot, quotation mark and arrow in a text, in every language (`make_signs_plain` in `glyphs.rs`). Letters stay, and so do the Spanish
  `¿` and `¡` and the punctuation of Chinese and Japanese, because they belong to the language.

- **`q` did nothing over an open window,** although Help lists it. It now asks the quit question over every window, as `Ctrl+C` does, and `No`
  brings the window back as it was. In a text field `q` is still a letter.

- **Help was neither shown nor clickable on most boards at 100×30.** The `Do:` row of every game now shows `?: keys` at 100×30 and at 130×40, in every
  language and every state of the board (`screens/board/tests/do_row_states.rs`), and the window of Possible moves has rows for Help, How to play, the guide and the quick options. Restart gave up its place: it leaves a narrow row after the
  play hints, and stays a button of Possible moves, quick options and the pause window. On a board that cannot go on, Undo and
  New game come first. Where a language has no room for `o: options` there, its row in Possible moves is the mouse way;
  beside the side panels of a screen 130 to 133 columns wide, where only French has no room, it is Settings.
- **The `Do:` row left hints out although they fitted,** such as `u: undo` in Canfield: when a wide hint had to go, the shorter ones that went before it
  did not come back. The row now takes every hint that still fits, and Undo outlasts the wide hint for the run size, which is no button.
- **The footer of Statistics had no `? Help`.** Every other list has one, and it is the only place on that screen that says where the keys
  are listed. In Romanian the hint `Tab Buttons` gives up its place; it is listed in Help, and the mouse does not need it.

## Decisions about actions with one input path

These are the rows of the table "Actions with only one input path" in the [UI test plan](ui-test-plan.md), each tried in the running game.

| Action | Keyboard | Mouse | Decision |
|---|---|---|---|
| Automatic card size | `0` | Settings, Cards, Card size | met: another way with the same result |
| Export of the game | `x` | the row in Possible moves, whose button is always in the `Do:` row | met |
| Longer or shorter run | `+`, `-` | click the card where the run should start | met, by design |
| Sound level | `Left`, `Right`, or typed digits 0 to 100 | the slider, in steps of 5 % | known limitation: only exact values between the steps need digits |
| Quit over a window | `q`, `Ctrl+C` | close the window, then `Quit` in the main menu | met by mouse |
| Quit under the size notice | `q`, `Ctrl+C`; the answer Yes or No can also be clicked | the close button of the terminal | known limitation: the notice has no room to promise a button |
| Win screen | `x`, `X`, `+`, `-`, `Esc` | Mute now, Mute always, the slider and Skip | met: each button has the effect of its key |

## Earlier contrast findings, measured again

| Finding | Before | Today | Status |
|---|---|---|---|
| QA-R5-03, Dark at 256 colors: preview label | 3.91 | 4.53 | fixed |
| QA-R5-03, Dark at 256 colors: empty pile | 2.84 | 3.83 | fixed as a frame (3:1); its letters are [text of the table](#findings-that-are-fixed) |
| QA-R5-03, Dark at 256 colors: selected frame | 2.85 | 3.02 | fixed |
| QA-R2-03, Dark at true color: letters of empty piles | 3.52 | 4.88 | [fixed](#findings-that-are-fixed) |
| QA-R5-08, marks with little headroom | 3.11 to 3.44 | 3.11 to 3.33 for the lowest | still true and above the target; the theme tests stop any color that falls below it |
| QA-R5-08, Dracula error text | 4.54 | 4.54 | still true and above the target, guarded in the same way |

## Known limitations for the player FAQ

The page [Accessibility](../site/src/accessibility.md) of the player site names these points in every language of the site.

- **Exact sound level:** with the mouse the level moves in steps of 5 %; other values are typed.
- **Window too small:** under the notice about the size only the keyboard asks to quit. The terminal's own close button works.
- **Auto-finish:** with Reduced motion it still plays a move every 400 ms (`crates/tui/src/screens/board/finish.rs:19`). Any key stops it, and it
  can be turned off in Settings.
- **Own theme at 16 colors:** the contrast check of a `theme.toml` tests its RGB colors, not the 16 named ones
  (`crates/tui/src/theme/manifest.rs:280`), so the author has to look at them.
- **Colored suits on light cards at 16 colors:** only black reaches 7:1. On the faces White and Ivory, which are both the named White, the others
  have 4.6:1 to 5.7:1. On Light gray, the named Gray, they have 3.6:1 to 4.6:1, so most of them miss 4.5:1 as well.

## What the automatic checks do not cover

- How a terminal draws the colors and the dimming, and what a screen reader says (see [the limits of the method](#how-the-game-was-measured)).
- The mouse ways that are not a button with a name: a click on a pile, on the card where a run starts, and the wheel. Their own tests cover them,
  and `mouse_ways.rs` only lists them.
