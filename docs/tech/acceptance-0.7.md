# Acceptance test of 0.7 (main at 1256f802, 2026-12-19)

Three testers drove the game through the dev bridge in English (`en-US`): track A played every one of the
twenty-one games, track B went through every screen at four sizes, the README, the player site, and read the
translations, and track C swept display settings against window sizes and games. Nothing blocks the stable 0.7
release. The main finding is one layout fault in many forms: the board leaves no margin for the focus frame and
aura, which the layout linter does not see. One site-translation gap is also major; the rest is minor or cosmetic.

## Contents

- [Verdict](#verdict)
- [What works well](#what-works-well)
- [Problems](#problems)
- [Settings combinations (track C)](#settings-combinations-track-c)
- [Suggestions](#suggestions)
- [Not tested](#not-tested)

## Verdict

| Track | Blocker | Major | Minor | Cosmetic |
|---|---|---|---|---|
| A: gameplay | 0 | 0 | 5 | 2 |
| B: interface, README, site, translations | 0 | 2 | 6 | 8 |
| C: settings × window × game | 0 | 4 (one cause) | 4 | 3 |

Both builds (`oxysol` and `--features dev-bridge`) compile with no warnings. The 52 baseline scenario runs
(80x24, 100x30, 120x40, 200x60, `--dev-strict`) and every tested frame of both tracks report no layout
warning.

## What works well

- **Rules.** All 21 deals match their layout and deck; each family's rules and every rule option behave as
  documented (Yukon variants, Scorpion group moves, Pyramid passes, Golf and TriPeaks wrap, Spider dealing on
  an empty column, FreeCell cell counts, Klondike passes). The player export never leaks a hidden card.
- **Controls.** Keyboard and mouse (click, double-click, drag, right-click) work everywhere; undo and redo
  restore exact positions; hints are legal and never peek.
- **Wins.** Golf, TriPeaks and Pyramid Relaxed were won: the win dialog, the celebration, statistics and
  achievements all update.
- **Accessibility.** Focus is never color only (`►`, borders, aura); winnability uses `√ × ? ·`; achievements
  use icon and date or `·` and "Not yet"; all seven themes, 16 colors and ASCII read well; confirm dialogs
  default to No.
- **Command line.** Every option and every invalid value behaves as `--help` says.
- **Site.** `landing.test.js` passes; the mdBook build has no broken local link or image; `locale-diff`
  reports all 15 locales clean.

## Problems

| # | Area | Place | Severity | What happens | Expected |
|---|---|---|---|---|---|
| B1 | UI | Board with guide, possible moves and Help docked, 200x60 | major | The board starts at column 0 and row 0: the stock and the focused card's frame and aura are cut at the left edge. | The board keeps its margin inside its pane. |
| B2 | Site | `docs/site/src/<lang>/features.md`, all 8 translations | major | They still say 5 achievements and miss the corner indicator; English says 21. | Translations match English. |
| A1 | Texts | `locales/*/settings.toml` (rule option help, winnable-only), wiki rules (Klondike, Spider, FreeCell, Golf, TriPeaks) | minor | They say the winnable search works only with the default rules; every solver now covers every rule option (curated deals stay default-only). | Texts match the solver. |
| B3 | Site | `docs/site/src/features.md` (and translations) | minor | Eight face styles, Portuguese missing; hints described as never peeking, without Hint knowledge and Stock memory. | Nine styles; the hint settings named. (README fixed in #727.) |
| A2 | Board | Win of a game | minor | The corner shows the older "First game" achievement, not the ones just earned. | The newest achievement. |
| A3 | Board | `e` with an empty waste | minor | "These cards have nowhere to go." | "The waste is empty." |
| B4 | Help | Help below 130 columns | minor | Title offers `Dock: center [d]` though docking needs 130 columns; the `Mouse` heading is left alone at the bottom of a column. | `[d]` marked unavailable; no orphan heading. |
| B5 | Main menu | Language list open | minor | Footer still says `Esc Quit`. | `Esc Close`. |
| A4 | Dev bridge | `start` with a seed, then `n` | minor | The first New game deals the same seed again; the second moves on. | The first `n` deals a new seed. |
| A5 | Dev bridge | Statistics vs Achievements | minor | Statistics use the virtual clock (1970), achievements the wall clock. | Both use the injected clock. |
| B6 | Dev bridge | Settings → Sound | minor | "Sound is not included in this build." in a build that has sound (the bridge just has no device). | Say there is no sound device. |
| A6 | Header | 120 columns | cosmetic | The achievement badge and the winnability answers reach the last column with no margin. | One cell of margin, or drop a field earlier. |
| A7 | Win dialog | Build or bridge without sound | cosmetic | Win-effects slider and mute buttons shown above "Sound is not included in this build.". | Hide or dim them. |
| B7 | Settings | Focused slider | cosmetic | The filled part turns near-black under the focus bar and looks empty. | Filled part stays visible. |
| B8 | Help docked | 200x60 | cosmetic | `Enter / Space` wraps its label; no scroll position shown. | Aligned rows, position shown. |
| B9 | Dev log | `--dev-log` | cosmetic | Player notices ("These cards have nowhere to go.") are logged as `kind: error`. | Notices are not errors. |
| B10 | Wording | `locales/en-US` | cosmetic | `centre` in en-US; "The player's" without a noun; Settings footer says "Change" twice; Australian vs Australian Patience; "run size" vs "Select more/fewer cards". | One spelling and one term each. |
| B11 | Too-small screen | 80x24 | cosmetic | `quit.` wraps alone onto the last line. | No orphan word. |
| B12 | Cards | Portuguese style | cosmetic | Corner labels show Portuguese suits, the big centre pips the standard ones. | Decide and document. |
| B13 | Translations | `ja-JP`, `zh-CN` (incomplete) | cosmetic | `announce.targets_other` still English. | Translate before `complete = true`. |
| D1 | Dev log | `export` | minor | `--dev-log` writes the frame's warnings again on `export` (found in P7-03). | Logged once. |
| D2 | Workflows | `release.yml`, `site.yml` comments | cosmetic | "both languages"; every language is processed (found in P7-03). | Correct comment. |

## Settings combinations (track C)

Swept pairwise: interface size S, M, L, XL; card size Auto and every fixed step; Guide, Possible moves and Help
(centred, docked left or right); windows from 100x30 to 300x80 and 120x90, with every docking threshold
(125/126, 129/130, 133/134, 137/138); ten variants covering all eight families; high contrast with ASCII and
16 colors at XL; resizes in the middle of a game; 52 mouse clicks. `--dev-strict` reported nothing.

Holds: docking and panel thresholds per size, the "needs N columns, now W" notes, resize back to the chosen
size, zoom keys, every mouse click on the card drawn under it, deep column compression, compact overlays at
100x30.

| # | Combination | Severity | What happens | Expected |
|---|---|---|---|---|
| C1 | Klondike, M, Guide and/or Moves and Help docked left or right, 200x60 (B1) | major | Board width equals its content: stock at (0,0), focused card's frame and aura cut at column 0. | At least one cell (two for a thick aura) of margin. |
| C2 | Klondike, XL, Help docked right, 138x40 and 160x50 | major | Same cut at column 0. | As C1. |
| C3 | Eight Off, M, panels and Help docked right, 200x60 | major | Same cut at column 0. | As C1. |
| C4 | Klondike, S, Help docked right (26 columns), 126x40 | major | Docked Help footer cut mid-word: `d Dock  F6 F` against `Close [Esc]`. | Footer fits; S dock at least 30 columns. |
| C5 | Spider 4, XL, high contrast, ASCII, 16 colors, Help docked, 160x50 | minor | Thick aura's outer ring cut by the field border. | Room for the thick aura, or thin aura when tight. |
| C6 | Seahaven Towers 100x30 XL, Pyramid Relaxed 100x30 S and 200x60 XL, deep Yukon 100x30 XL | minor | Top or bottom aura cut under the header or above `Now:`. | Vertical margin as C1. |
| C7 | Fixed Huge cards, window 100–115 columns | minor | Cards fall back to Small but the `Cards: Small (auto)` note is the first header field dropped. | The fallback note stays. |
| C8 | Interface size XL at 100x30 | minor | Settings shows XL with no sign that a smaller step is used. | `XL (using S)`. |
| C9 | Docked panes, all sizes | cosmetic | Footer hints, the achievement notice and the dock button touch the pane borders. | One cell of padding. |
| C10 | Help at 100x30 | cosmetic | Orphan `Mouse` heading at the bottom of the first page (B4). | No orphan heading. |
| C11 | Guide window at 100x30 XL | cosmetic | No rule between the scrolling body and the footer, unlike Help. | Same rule as Help. |

Layout linter gaps: no rule for a card frame or aura cut by its pane (the aura records no trace and columns are
traced after clamping); docked Help and side panels trace their own size, not their text, so cut text is never
`RECT_CLIP_OR_OVERFLOW`; no rule for text flush against a pane border; no check that a fallen-back setting
stays visible.

## Suggestions

- `u` on the win dialog gives no feedback; a short status line would help.
- Footers in `stats.toml` and `achievements.toml` name keys literally; use the key placeholders as Help does.
- Long translations to check on screen: `de-DE` and `pt-BR` `moves.reason.undo_off`, `it-IT`
  `moves.reason.no_deals` and `row.spider_deal`, `fr-FR` `winnable.off_hint`, `nl-NL` `mode.no_undo`.

## Not tested

- Save and resume across two processes (the bridge keeps its storage in memory); in-session resume was checked.
- Wins of FreeCell, Klondike, Spider, Yukon and Scorpion; `f` from a certain win.
- Sound output (no device in the bridge).
- The real terminal: window size, `-n`, `-fs`, `--priority`, clipboard; the site's CSS and SVG animations in a
  browser.
- Other languages on screen (read in the source only, as asked).
