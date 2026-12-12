# Phase 9 (0.9) — Final tests, polish and the stable release

Goal: the final round before the plan ends. A UI/UX test plan with keyboard and mouse journeys per screen and per game; locale fit at the minimum size; an accessibility audit; the E2E scenarios; the terminal matrix on real machines (U-03); the last card style (Portuguese) and the last game (La Belle Lucie); new themes; the release files, installers and the player site; fixes and polish; the final review; and the stable 0.9 release that ends the plan. Version 0.9.x. The plan ends when this phase is done: nothing raises the minor after it, and 1.0.0 is a later decision of the owner (R-25).

Exit criteria:

- the U-03 table is filled in by the user, and every finding is fixed or listed as a known limitation in the player FAQ;
- the third and fourth sets of music, P9-08 to P9-15, are DONE (decision T-55);
- the seven new languages, P9-16 to P9-25, are DONE (decision T-62);
- the release files and installers, P8-18 to P8-21, the build scripts P8-24, the download page P8-25, the player documentation M-30 to M-33 and the player site P7-02 are DONE (decisions T-57, T-61 and T-68);
- the solvers of the Scorpion family and of Canfield, P9-27 and P9-28, are DONE (decision T-82);
- the winnable check says how hard the win is, P9-26 (decision T-67);
- the P8-02 report and the F-03 verdict are go;
- a `v0.9.<patch>` tag exists as a stable release with binaries for Windows, Linux and macOS, and the card fonts.

Order of work: the release files and installers run alongside from the start, P8-18 → P8-19 → P8-20 → P8-21 → P8-24 → P8-25 → M-30 to M-33 → P7-02, and are done before the terminal matrix. The test plan first; then the E2E scenarios and the journeys; the accessibility audit; the last card style, game and themes; the solvers P9-27 and P9-28 (T-82), then the difficulty of a win (P9-26); the new languages, which wait for the last texts; the fit audit over all sixteen; the terminal matrix; then the fixes and polish, the final review, and the release.

Micro cards in this phase (micro.md), the last open ones: M-28 and M-29 (E2E scenarios, DRAFT until P7-01 is merged), and M-30 to M-33 (player documentation, DRAFT until the orchestrator has brought their sources up to date, after P8-25 and before P7-02).

### P9-01 — UI/UX test plan

- **Owner:** Medium
- **Depends on:** P8-04, P8-05, P7-03
- **Files:** `docs/tech/ui-test-plan.md` (new)
- **Scope:** a plan, not code. For every screen (main menu, game menu, the board of every game, Settings and each of its
  sections, How to play with its three tabs, Statistics, the overlays: pause, win, dialogs and confirmations, the size
  notice) and for every game, write journeys with an ID (J-…): the start state, the keys, the clicks, the expected
  result. Each action that exists by keyboard and by mouse gets both paths. Each journey is marked automated (P9-02)
  or manual (U-03). The plan also names the minimum size (100 × 30), the 130 × 40 and 200 × 60 sizes, the sixteen locales
  (P9-03) and the accessibility audit items (P9-04).
- **Acceptance:** the plan lists every screen and every game; every journey has an ID, a start state and an expected
  result; Opus reviews it before P7-01 and P9-02 start.

### P7-01 — E2E harness and core scenarios

- **Owner:** Small
- **Depends on:** P3-09, P4-02
- **Files:** `tests/e2e/**`
- **Scope:** in-process tests (decision T-12): a `Harness` combining `App`, a 120 × 40
  `TestBackend`, `SqliteStorage` in a temp dir, a recording `Audio` double and a fixed seed, with
  helpers to press keys, click cells and read the screen. Core scenarios:
  1. start → menu → quit;
  2. Klondike: new game → legal moves → undo → redo → hint;
  3. an illegal move shows a message and leaves the board unchanged;
  4. save → new instance → resume the same game; the same seed gives the same deal;
  5. a corrupt save → alert → menu;
  6. pause stops the clock;
  7. binary smoke test: `--version`, `--help`, `--seed`, an unknown argument (exit code 2).
  Finalize micro cards M-28 and M-29 with a worked example and mark them `READY`.
- **Acceptance:** all scenarios pass in `main.yml` on the three systems; tests depend neither on
  real time nor on the home directory.

### P9-02 — Keyboard and mouse journeys per screen and per game

- **Owner:** Medium
- **Depends on:** P9-01, P7-01
- **Files:** `tests/e2e/**` (the journeys), `crates/tui/src/**/tests*` only where a journey needs a test hook
- **Shared files:** `crates/tui/src/app.rs` (only if a hook must be added there)
- **Scope:** implement the automated journeys of the plan as in-process E2E tests on the harness of P7-01. Every journey
  keeps its ID in the test name, so a failure names the journey.
- **Acceptance:** every automated journey of the plan passes in `cargo xtask check` on the three systems; no journey
  depends on real time or on the home directory.

### P9-03 — Locale fit at the minimum size, all sixteen languages

- **Owner:** Small
- **Depends on:** P9-01, O-57, P9-18 to P9-24
- **Files:** `crates/tui/src/**/tests*` (layout tests over every complete locale), `locales/*/*.toml` (text fit only)
- **Shared files:** `locales/en-US/*.toml`, `locales/pl-PL/*.toml` (only if the source text itself must change)
- **Scope:** every screen and overlay of the plan is drawn at 100 × 30 in each of the sixteen complete locales and checked for
  truncation, overflow and overlapping labels. A fix shortens the text of that locale only, as O-42…O-48 did; a change to
  the English source is named in the PR and must not change the meaning.
- **Acceptance:** a test covers every complete locale on every screen of the plan; the PR lists each fix per locale;
  nothing is truncated at 100 × 30.

### P9-04 — Accessibility audit

- **Owner:** Medium
- **Depends on:** P9-01, P3-34, P3-35
- **Files:** `docs/tech/accessibility-audit.md` (new), tests, and the files named by the findings
- **Scope:** audit the game against the accessibility rules of AGENTS.md, item by item: every action by keyboard and by
  mouse (from the journeys of P9-01); focus and selection visible without colour in every theme and every colour-vision
  mode; colour is never the only carrier of information; every text pair and every graphic pair meets its target (4.5:1,
  3:1, and 7:1 for the low-vision mode); no information is given by sound alone; every control has a text label. Screen
  readers are not claimed. Each finding names the rule and the location. Small fixes are made in this card; larger ones
  become cards.
- **Acceptance:** the audit document lists every rule with its status (met, partial, missing) and evidence (a test or a
  file); every finding is fixed or listed as a known limitation in the player FAQ (M-33).

### U-03 — Terminal matrix

- **Owner:** User
- **Depends on:** P7-01, P9-03, P8-21, P8-24
- **Scope:** run the game in each environment and record the result (OK, or the problem with a
  screenshot). Agents cannot verify this.

  | Environment | Start and exit | Symbols and colors | Keyboard | Mouse | Resize | Sound |
  |---|---|---|---|---|---|---|
  | Windows 10/11 CMD | | | | | | |
  | Windows PowerShell | | | | | | |
  | Windows Terminal | | | | | | |
  | EXE by double click (own window, no second window) | | | | | | |
  | Linux graphical terminal | | | | | | |
  | macOS Terminal | | | | | | |
  | SSH to Linux (musl build) | | | | | | n/a |
  | PuTTY | | | | | | n/a |

  In one environment also: every theme, both locales, every front and back style in each glyph
  mode, 16-color mode, a 100 × 30 window and a maximized one, both sound styles, keyboard-only and
  mouse-only play of one full game, terminal state after exit and after a forced panic.
- **Acceptance:** the table filled in here; problems described well enough to reproduce.

### P9-05 — Card style: Portuguese suits (Unicode)

- **Owner:** Small
- **Depends on:** P8-04
- **Files:** `assets/cards/fronts/portuguese/style.toml` (new), `locales/*/cards.toml` (the style name key)
- **Shared files:** `locales/en-US/cards.toml`, `locales/pl-PL/cards.toml`
- **Scope:** the last new card style of the plan: the Portuguese suits Copas, Espadas, Ouros and Paus, with the court
  labels Valete, Dama and Rei. The names and labels are checked against a cited source named in the PR. The same rules as
  P4-08.
- **Acceptance:** the same tests as P4-08; the cited source is in the PR description; both locales carry the style name.

### P9-06 — Game: La Belle Lucie

- **Owner:** Medium
- **Status:** DRAFT (the rules text is confirmed by Opus before dispatch, from a public-domain rules source the owner names)
- **Depends on:** P8-05
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/belle_lucie/**`, the variant list of `oxysol-core`
  where the games are matched, `crates/tui/src/screens/main_menu/**` (the entry only), `locales/*/rules.toml`,
  `locales/*/menu.toml`, `docs/wiki/rules/la-belle-lucie.md` (new), `docs/tech/architecture.md` (the games list)
- **Shared files:** `locales/en-US/menu.toml`, `locales/pl-PL/menu.toml`
- **Scope:** La Belle Lucie as a module of `oxysol-core` on the game contract, with its fans and its foundation rule as in
  the confirmed rules text. No solver in this card; the winnable option stays off for it. Entry, rules tab and rules page
  as in P4-10.
- **Acceptance:** engine tests for the fans and the foundations; the same seed gives the same deal; the variant is stored
  and read back; both locales.

### P9-07 — New themes

- **Owner:** Small
- **Status:** DRAFT (the owner names the two themes and their public source before dispatch)
- **Depends on:** P3-36
- **Files:** `assets/themes/<name>.toml` (two new files), `docs/tech/decisions.md` (the credit, as T-32 gives it)
- **Scope:** owner request, phase 9: two more themes after the themes-as-data change of P3-36, each based on a public colour
  scheme whose licence allows the use, credited in `decisions.md` as T-32 credits Monokai and Dracula. Each theme maps every
  token, including the card faces, the aura, the 16-color fallback and the four-colour deck.
- **Acceptance:** both themes selectable and remembered; the contrast tests pass for them; renders of the board in both
  themes; both locales.

## Music: the third and fourth sets

One PR per piece. The rules, the structure and the acceptance are in `phase-7.md`, section "Every piece"; the format is in
`docs/tech/mst.md` (P7-38).

### P9-08 — Jazz piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/jazz_3.mst`, `assets/audio/music/jazz_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "A night train: the beat of the wheels, passing lights, and strangers who share a deck of cards."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-09 — Pop piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/pop_3.mst`, `assets/audio/music/pop_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "A roof above the city in the evening: warm air, distant lights, and somebody close."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-10 — Electro piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/electro_3.mst`, `assets/audio/music/electro_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own.
- **Description:** "A ship in orbit: weightless and wide, with the whole planet turning below."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-11 — Calm piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/calm_3.mst`, `assets/audio/music/calm_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own: "Green Wave".
- **Description:** "A city seen from a car at night: neon on wet asphalt, always moving, never in a hurry."
- **Changed (T-83):** done early, on 2026-12-11. The piece was written for P8-11, and the owner heard it as calm.
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-12 — Jazz piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-08
- **Files:** `assets/audio/music/jazz_4.mst`, `assets/audio/music/jazz_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "Rain on the window of an old library: a slow dance with the memory of a game long ago."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-13 — Pop piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-09
- **Files:** `assets/audio/music/pop_4.mst`, `assets/audio/music/pop_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "One more deal after a losing streak: stubborn good mood that ends in a grin."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-14 — Electro piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-10
- **Files:** `assets/audio/music/electro_4.mst`, `assets/audio/music/electro_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own.
- **Description:** "An arcade just before closing time: the last coin, quick fingers, and a new record in sight."
- **Acceptance:** as "Every piece" in `phase-7.md`.

### P9-15 — Calm piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-11
- **Files:** `assets/audio/music/calm_4.mst`, `assets/audio/music/calm_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own.
- **Description:** "A field under the stars: wonder, distance, and a lot of silence between the notes."
- **Acceptance:** as "Every piece" in `phase-7.md`.

## Winnable check

### P9-27 — Solver: the Scorpion family

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-11, decision T-82.
- **Depends on:** O-137 (the shared engine of T-70)
- **Files:** `crates/core/src/solver/scorpion/**` (new), `crates/core/src/solver/mod.rs` (the budget and the dispatch),
  `crates/core/src/curated/**` (the deals of the family), `crates/core/tests/solver_{memory,perf}.rs` (the family joins them),
  `docs/tech/{architecture,decisions}.md`, tests
- **Scope:**
  - Scorpion, Wasp and Three Blind Mice on the shared engine: the family supplies only its rules, its state codec and its
    heuristic, and no driver, visited set or search loop of its own (T-70).
  - The rules as T-63 confirmed them: the stock may be dealt at any time, and a complete run goes to a foundation by itself.
  - A node budget per variant, chosen by measurement and shown in the PR, within the 32 MiB of both lanes together (T-70).
  - `has_model` answers yes for the three variants, so the winnable option and the curated deals cover them.
- **Acceptance:** a verdict for seeds 0–199 of each variant, with the shares of winnable, not winnable and unknown in the PR;
  every winnable verdict replays to a win on the game engine; not winnable comes only from a complete driver or a sound dead
  test; the same seed gives the same verdict and node count; the memory test passes for the worst pair of lanes; curated deals
  for the three variants are generated by the command, never by hand.

### P9-28 — Solver: Canfield

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-11, decision T-82.
- **Depends on:** O-137, P8-05
- **Files:** `crates/core/src/solver/canfield/**` (new), `crates/core/src/solver/mod.rs` (the budget and the dispatch),
  `crates/core/src/curated/**` (the deals of Canfield), `crates/core/tests/solver_{memory,perf}.rs`,
  `docs/tech/{architecture,decisions}.md`, tests
- **Scope:**
  - Canfield on the shared engine, like P9-27: rules, state codec and heuristic only.
  - The rules as the confirmed rules text of P8-05 has them, the reserve, the stock with its passes and the foundation base
    card included.
  - A node budget chosen by measurement and shown in the PR, within the 32 MiB of T-70.
  - The winnable option, off for Canfield since P8-05, is turned on through `has_model`.
- **Acceptance:** as P9-27, for Canfield.

### P9-26 — Winnable check: how hard is the win?

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04, decision T-67; dependencies set again on 2026-12-06 (decision T-70).
- **Depends on:** O-115, O-137, P9-06, P9-27, P9-28 (a game without a solver has no level)
- **Files:** `crates/core/src/solver/**` (the result carries the measures), `crates/core/src/curated/**`, a TOML file with the limits
  per variant (its place is chosen in the PR: the engine reads no files, so it is embedded or turned into a table),
  `xtask/src/**` (the command that measures and writes the file), `crates/tui/src/app/**`, `crates/tui/src/widgets/guide/**`,
  `locales/*/board.toml`, `docs/tech/{architecture,decisions}.md`, tests
- **Problem:** "winnable" says the same about a deal that is won in 150 moves and one that takes 1,000.
- **Scope:**
  - The answers of O-115, for the deal and for the current position, also name one of the five levels of the curated deals (T-49).
  - The measures come from `Answer { nodes, moves }` of P8-31; no second search runs for the level.
  - A full-deal answer and a mid-game answer of `solve_from` are worded differently: the level of the deal is the level of
    the whole game, the level from here says how hard the rest is.
  - The measures are those of T-49 where they fit: positions searched, length of the win that was found, and whether the hints
    alone win. The PR shows on measured deals which of them separate easy from hard, also from the middle of a game, and drops the rest.
  - The limits of the levels are different for each variant, stand in one TOML file with a comment on how they were measured, and
    are written by a command, never by hand. A test checks that every variant with a solver has limits in rising order.
  - The text gives the length as "a win in about N moves was found". The solver does not look for the shortest win, so the game
    never says that N moves are needed.
  - Not winnable and unknown have no level. A variant without a solver says what it says today.
- **Acceptance:** tests for the limits of each level, for both answers and for the cases without a level; the texts are in
  before the translations P9-18 to P9-24 start, which wait for this card; the curated deals get the level
  they are listed under, or the PR explains each difference; the check does not get slower; the level is readable without color;
  every offered language fits at 100 × 30.

## Seven new languages

Owner decision 2026-12-03, T-62. Swedish also serves readers of Danish and Norwegian. The translations start when the last
texts of the game are in (P9-05 to P9-07, and the difficulty texts of P9-26, T-70), so nothing is translated twice; P9-16
and P9-17 can run earlier.

### P9-16 — Text width: characters that take two cells

- **Owner:** Medium
- **Depends on:** none
- **Files:** `crates/tui/src/**`, `docs/tech/architecture.md`
- **Scope:**
  - Chinese and Japanese characters take two cells in a terminal. About 75 places in `crates/tui/src` outside the tests count
    a character as one cell (`chars().count()`). One helper measures text in cells, with the width that Ratatui uses, so
    what is measured is what is drawn.
  - Each place that measures, centres, pads, cuts or wraps shown text uses it. Places that count characters for another
    reason stay.
  - Cutting never splits a wide character, text without spaces wraps between characters, and mouse targets and the text
    cursor follow the cells.
- **Acceptance:** a test locale with wide characters (tests only) is drawn on every screen at 100 × 30: nothing overlaps,
  frames stay straight and a click hits the button drawn there. No snapshot of the present languages changes.

### P9-17 — Seven new languages: the list, plural rules and flags

- **Owner:** Small
- **Depends on:** none
- **Files:** `crates/tui/src/i18n/**`, `crates/tui/src/widgets/language_picker/**`, `locales/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO,zh-CN,ja-JP}/**` (new),
  `crates/tui/src/glyphs/wgl4.rs` (tests), `docs/tech/architecture.md`
- **Scope:**
  - The seven locales as incomplete copies of `en-US`, as T-36 describes, with the CLDR plural rules for whole numbers: Czech
    one/few/other, Romanian one/few/other with its own ranges, Swedish and Turkish one/other, Indonesian, Chinese and
    Japanese only other.
  - Flags and two-letter codes. The language list holds sixteen entries at 100 × 30 and scrolls where it must.
  - The language of the system: `zh` with a traditional script or region (`zh-TW`, `zh-HK`, `zh-Hant`) does not choose
    Simplified Chinese.
  - The search in the game list works with the Turkish dotted and dotless i.
  - Say in the report which letters of the seven languages the fonts of the classic Windows console lack (Romanian ș and ț,
    Chinese, Japanese), what the player sees there, and how the game can warn before such a language is chosen.
- **Acceptance:** tests for each plural rule at its borders and for the choice by system language; none of the seven is
  offered yet.

### P9-18 — Translation: Czech (`cs-CZ`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/cs-CZ/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`.
- **Acceptance:** `cargo xtask locale-diff cs-CZ` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-19 — Translation: Swedish (`sv-SE`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/sv-SE/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Plain words that readers of Danish and Norwegian know too, where Swedish offers the choice.
- **Acceptance:** `cargo xtask locale-diff sv-SE` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-20 — Translation: Turkish (`tr-TR`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/tr-TR/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`.
- **Acceptance:** `cargo xtask locale-diff tr-TR` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-21 — Translation: Indonesian (`id-ID`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/id-ID/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`.
- **Acceptance:** `cargo xtask locale-diff id-ID` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-22 — Translation: Romanian (`ro-RO`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/ro-RO/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Use ș and ț with a comma below, not with a cedilla.
- **Acceptance:** `cargo xtask locale-diff ro-RO` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-23 — Translation: Simplified Chinese (`zh-CN`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-16, P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/zh-CN/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Use the card and solitaire terms of the region; texts stay within the cells, not the characters, of the English layout.
- **Acceptance:** `cargo xtask locale-diff zh-CN` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-24 — Translation: Japanese (`ja-JP`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-16, P9-17, P9-05 to P9-07, P9-26
- **Files:** `locales/ja-JP/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Use the polite form (です/ます) in sentences and short noun forms on buttons; texts stay within the cells, not the characters, of the English layout.
- **Acceptance:** `cargo xtask locale-diff ja-JP` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-25 — Player site in the seven new languages

- **Owner:** Medium
- **Depends on:** P8-25, P9-18 to P9-24
- **Files:** `docs/site/**`
- **Scope:** the pages the present languages have, in the seven new ones, with the glossaries of the game. The landing page
  shows sixteen languages without getting crowded, also at phone width. Every language page asks, in that language, for
  corrections of the translation and links to the issue form, because the project has no native reviewer for most of them.
- **Acceptance:** `node docs/site/landing.test.js` and the site build pass; every page exists in every language; the PR shows the
  landing page at desktop and phone width.

## Release files and installers

Owner request 2026-12-02, decision T-57. State of 0.6.23: four targets, each with a normal and a `-portable` archive that
differ only in the file `oxysol.portable`, and no installer. The order is P8-18, then P8-19, P8-20 and P8-21 one at a time,
because they all change `release.yml`, then P8-24 and P8-25 (T-61), and then P7-02, which describes the result. These cards
moved here from phase 8 on 2026-12-04 (T-68) and keep their IDs: they prepare the stable release. They change almost no Rust
source, so they run beside the other cards from the start of the phase, and are done before U-03, so that the terminal matrix
tries the real installers.

Files of a release after these cards (owner 2026-12-02):

| System | Processors | Installer | Portable archive |
|---|---|---|---|
| Windows | x86-64, ARM64 (new) | yes | yes |
| Linux | x86-64, ARM64 | `.deb` and `.rpm`, with sound | yes, static, without sound (T-18) |
| macOS | ARM64 only | yes | yes |

Beside them stay `SHA256SUMS`, the attestations and the SBOM files. The normal archive repeats the portable one, so each of
the cards P8-19 to P8-21 removes it for its system, together with its links on the site and in the README.

### P8-18 — Review of the release files and choice of the tools

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** none
- **Files:** `docs/tech/release-files.md` (new)
- **Scope:**
  - Download the files of the latest release and check each: name, contents, size, licenses, fonts, checksum and attestation. Say how the list can get shorter and clearer for a player, for example where the SBOM files go. The goal is an installer and a portable build for each of the five systems (T-61): Windows, Linux and macOS on ARM64, Windows and Linux on x86-64.
  - Choose the tools, with the present facts and licenses. Windows: Inno Setup or WiX (MSI). Linux: `.deb` and `.rpm`. macOS: `.pkg`, a Homebrew tap, or both. The game runs in a terminal, so each choice says how the player starts it: a menu entry that opens a terminal, the PATH, or both.
  - **Signing costs nothing and needs little work (owner).** Windows: check whether the project can get free signing for open source, such as the SignPath Foundation, what it asks for and what the work in CI is. macOS: check what is possible without the paid Apple program, what the player then sees, and whether a Homebrew tap avoids the warning. Where nothing is free, the file stays unsigned and the installation page says what the player sees.
  - Check that GitHub's free runners build and test Windows on ARM64.
- **Acceptance:** every statement about a released file comes from that file; every statement about a tool or a service has a link and a date; the choices are recorded in T-57 before P8-19 starts.

### P8-19 — Windows: ARM64 build and installers

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-18
- **Files:** `packaging/windows/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/tech/decisions.md`, `docs/site/src/**`, `README.md`
- **Scope:**
  - A new target `aarch64-pc-windows-msvc` in the release matrix, built with sound like x86-64 (updates T-25).
  - An installer for each processor, made with the tool chosen in P8-18. It installs for the current user without administrator rights, and adds a Start menu entry that opens the game in a terminal, an entry in "Installed apps" and, as options, the PATH and the card font.
  - An update installs over the old version. Saved games, statistics and settings stay after an update and after removal, and the text of the uninstaller says where they are.
  - The portable archive stays and never touches the system folders. The normal archive goes.
  - Checksums and attestations like the other files, and signing if P8-18 found a free way.
- **Acceptance:** CI installs silently on both processors, runs `oxysol --version` and removes the program, and the game's data is still there; the owner tries the x86-64 installer on a real Windows before the stable release.

### P8-20 — Linux: `.deb` and `.rpm` packages with sound

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-19
- **Files:** `packaging/linux/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/tech/decisions.md`, `docs/site/src/**`, `README.md`
- **Scope:**
  - Packages for x86-64 and ARM64 with the program, a menu entry with `Terminal=true` and an icon, the licenses and the card font.
  - The packages have sound (updates T-18): a glibc build that depends on the system's ALSA library, built on a system old enough for the supported versions of Debian, Ubuntu and Fedora. The PR names the oldest ones.
  - The static portable archive stays for other distributions, still without sound, and the installation page says so. The normal archive goes.
- **Acceptance:** CI installs each package in a clean container of its distribution, runs `oxysol --version` and removes it; the package names its dependencies correctly; without a sound device the game starts and shows that sound is not available.

### P8-21 — macOS: installer

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P8-20
- **Files:** `packaging/macos/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/site/src/**`, `README.md`
- **Scope:** the form chosen in P8-18, for ARM64 only. Without a paid certificate the installation page says what macOS shows and how the player opens the file. The portable archive stays, the normal archive goes.
- **Acceptance:** CI installs it on a macOS runner, runs `oxysol --version` and removes it. Nobody here has a Mac, so the PR says plainly what was not tried by hand.

### P8-24 — Build scripts: every portable build, also for systems without a release

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decision T-61.
- **Depends on:** P8-21
- **Files:** `build/**`, `.github/workflows/{release,main}.yml`, `docs/tech/workflow.md`, `docs/site/src/**`
- **Scope:**
  - `build/install.sh` and `build/install.ps1` already check the dependencies. The check grows: the Rust version is the one
    in `rust-toolchain.toml`, the chosen target is installed, and everything else that target needs is there (C compiler,
    linker, ALSA headers, musl tools). It names each missing part and the command that installs it.
  - New scripts `build/portable.sh` and `build/portable.ps1` make the portable archive for a named target. Targets: the five
    released ones, and three that are never released: macOS on x86-64, Windows on 32-bit x86 and FreeBSD on x86-64. Each
    script builds what its system can build and says for the others which system is needed.
  - `release.yml` makes its portable archives with the same scripts, so the contents are described in one place.
  - `build/README.md` is written for someone who has never built a program: which script for which system, what the check
    prints, how long it takes, where the result is, a table of all eight targets (released or not, sound or not, tested or
    not), and the usual errors with their solutions.
- **Acceptance:** CI builds the five released targets with the scripts and starts each program with `--version`; macOS on
  x86-64 and 32-bit Windows are built in CI at least once, and FreeBSD in a virtual machine if a free one is available. The
  README says for each target what was really tested. A missing dependency gives a clear message and a non-zero exit code.

### P8-25 — Player site: a download page for people who have never used a terminal

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decision T-61.
- **Depends on:** P8-24
- **Files:** `docs/site/**`, `.github/workflows/release.yml`, `README.md`, `docs/tech/workflow.md`
- **Scope:**
  - The landing page has a download link. The download page shows first the file for the visitor's system, with all
    others below it; without JavaScript the full list is there. Where the browser does not tell the processor, the page
    helps the visitor to choose.
  - Every button downloads the file itself, not the release page. The release workflow inserts the version into the links
    and fails when a linked file is not in the release.
  - Two choices in plain words: "Install" (the game appears among the programs and is removed like any other) and
    "Without installing" (unpack the folder and start the game; everything stays in that folder, also on a USB stick).
    Target names such as `x86_64-pc-windows-msvc` are not in the text.
  - For each system: numbered steps from the click to the first game, with the warning the system shows for this file and
    what to do then, how to update and how to remove. Linux says which package fits which distribution and that the
    portable build has no sound.
  - The part about building from source moves to its own page and links to `build/README.md`. All nine languages.
- **Acceptance:** every link is checked against a real release; the page works with the keyboard and at phone width; the
  owner follows the Windows steps on a real computer.

### P7-02 — Player site and stable release procedure

- **Owner:** Small
- **Depends on:** P0-04, P5-01, M-30…M-33, P8-25
- **Files:** `docs/site/**`, `.github/workflows/release.yml`, `docs/tech/workflow.md`
- **Scope:** the build, tag and release pipeline already exists (P0-04). Grow `docs/site/` into the
  player wiki (rules from `docs/wiki/rules/`, installation, controls, decks, accessibility, FAQ),
  add the card fonts to the release assets, and describe the stable release procedure in
  `workflow.md`: version in `metadata.toml` → `main` → promotion → `release.yml` with `stable: true`.
- **Acceptance:** the site builds locally with mdBook; the font files appear in a pre-release made
  from the PR's merge; state plainly what was observed on GitHub.
- **Out of scope:** a browser version of the game.

## Polish, review and release

### P8-01 — Fixes and visual polish

- **Owner:** Medium
- **Depends on:** U-03
- **Files:** as required by the U-03 findings
- **Scope:** fix the matrix findings, each with a reproducing test where possible. Then a visual
  pass against the product priorities: readability of board and cards, consistent borders and
  spacing, hierarchy of header and footer, visibility of focus, the look at 100 × 30 and on a large window.
- **Acceptance:** every U-03 finding closed or documented as a known limitation in the wiki FAQ;
  `cargo xtask check` passes.
- **Out of scope:** new features.

### P8-02 — Final review

- **Owner:** Medium
- **Depends on:** P8-01
- **Files:** fixes across the repository
- **Scope:** review the whole project against `master_prompt.md` and `decisions.md`: architecture
  boundaries, error handling and logging (one log at the boundary, `source` kept), justification of
  every exception (`#[allow]`, `unsafe`, `lint-exceptions.toml`), comments, naming, needless
  abstractions and dependencies, accessibility rules, test coverage of MVP requirements. Every
  finding names a rule and a location; style preferences are not findings.
- **Solver (T-70):** the report also states, with evidence: `crates/core/tests/solver_memory.rs` passes (at most 32 MiB
  of solver heap for both lanes together, by the static formula and the counting allocator); no `Winnable`↔`Unwinnable`
  flip against the T-29 tables; the node counts of the recorded seeds; and a release performance summary per variant
  from the `#[ignore]` benchmarks, with timings reported, not asserted in CI.
- **Acceptance:** a report: each MVP requirement with a status (met / partial / missing) and
  evidence (a test or a file); a list of known limitations; `cargo xtask check` passes.

### F-03 — Checkpoint: release sign-off

- **Owner:** Large (Huge only on escalation — R-14)
- **Depends on:** P8-02
- **Scope:** read the P8-02 report and the U-03 table, not the code. Decide: release, or the list
  of blocking items. Record post-MVP items (configurable per-game options, streaming music, raster
  graphics, mobile, more deck styles) as a short backlog in `decisions.md`.
- **Acceptance:** a go / no-go verdict with reasons; the solver part of the P8-02 report (memory test, no verdict flips,
  node counts, performance summary) is go, or its findings are blocking items (T-70). New solvers (Scorpion family,
  Canfield, La Belle Lucie) are backlog, never blocking items.

### P8-03 — Stable 0.9 release that ends the plan

- **Owner:** Small + User
- **Depends on:** F-03, P7-02
- **Files:** `metadata.toml`, `Cargo.toml`, `Cargo.lock`
- **Scope:** Haiku: `metadata.toml` reads `0.9.0` from the PR that closed phase 8 (R-23, R-25); the version
  released is the current `0.9.<patch>` (patch = merges since then). User: wait for `main.yml` to promote to `release`, run
  `release.yml` by hand with `stable: true`, download the artifacts and start the binary on at least one system.
- **Acceptance:** tag `v0.9.<patch>` (stable); a GitHub Release with binaries for Windows, Linux and macOS and the
  card fonts; the web page updated.

## QA findings (2026-12-09)

Decision T-75. Findings of the QA before 0.7 that belong to cards of this phase:

- P9-03 (locale fit): smaller cut labels at 130 × 40 in es, fr, pt-BR, pl, uk, it and in the German moves window
  (QA-R6-03 to -09). Cap or wrap the Guide's key column (`screens/board/guide_view.rs`) and add a fit test per language for
  `board.guide.*` and `board.moves.*`.
- P9-04 (accessibility): 256 colors in Dark, preview label 3.91:1, empty pile 2.84:1, selected border 2.85:1 (QA-R5-03);
  empty-pile letters 3.52:1 in Dark truecolor (QA-R2-03); marks with little headroom, 3.11 to 3.44:1, and the Dracula error
  text 4.54:1 (QA-R5-08).
- P8-01 (polish): the focus aura's bottom row is cut on the last body row (QA-R2-01); empty rows under the menu after the
  banner, the language picker's cue only on the flag, the seed prompt spells out 18446744073709551615 (QA-R1-10 to -12).
- P8-25 (player site): `lang="en"` on every page and the mdBook buttons in English (QA-R7-02, -03); link contrast on the
  dark mdBook themes (QA-R7-04); previous and next cross languages (QA-R7-06); title, description, `hreflang`,
  `aria-current` and the English flag (QA-R7-17 to -21).
