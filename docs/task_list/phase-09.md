# Phase 9 (0.8) — Final tests, polish and the stable release

Goal: the round that ends with the stable 0.8 release (decision T-111). A UI/UX test plan with keyboard and mouse journeys per screen and per game; locale fit at the minimum size; an accessibility audit; the terminal matrix on real machines (U-03); the super hint (P8-32) and the last games (Canfield and La Belle Lucie); the release files, installers and the player site; fixes and polish; the final review; and the stable 0.8 release, with which the new player site goes out. Version 0.8.x. Right after it the minor becomes 0.9.0 and phase 10 starts (T-111).

Exit criteria:

- the U-03 table is filled in by the user, and every finding is fixed or listed as a known limitation in the player FAQ;
- the third and fourth sets of music, P9-08 to P9-15, are DONE (decision T-55);
- the seven new languages, P9-16 to P9-25 and P9-29, are DONE (decisions T-62 and T-84);
- the super hint P8-32 and the Canfield game P8-05, moved from phase 8, are DONE (decision T-84);
- the music player, P9-30, P9-31, P9-70 and P9-81, is DONE (decisions T-86 and T-109);
- the release files, installers and build scripts, P8-18 and P8-19, the download page P8-25, the generated player pages P9-32 and the player site P7-02 are DONE (decisions T-57, T-61, T-68, T-93 and T-105);
- the solvers of the Scorpion family and of Canfield, P9-27 and P9-28, are DONE (decision T-82);
- the winnable check says how hard the win is, P9-26 (decision T-67);
- the fixes of the architecture, error and logging reviews, P9-34 to P9-48, are DONE (decisions T-95 to T-97);
- the fixes of the acceptance test of 0.7, P9-50 to P9-61, P9-63, P9-71 to P9-74 and P9-76, are DONE (decision T-103); P9-62 is optional;
- the five translated languages are offered, P9-64, and the winter holidays set, P9-65 to P9-68, P9-82 and P9-83, is DONE (decisions T-104 and T-109);
- the technical documents are in order, P9-69 parts a to d (decision T-106);
- all pictures and documents show the game as it is released, P9-75, made after the last change of its look;
- the P8-02 report and the F-03 verdict are go;
- a `v0.8.<patch>` tag exists as a stable release with binaries for Windows, Linux and macOS, and the card fonts.

Order of work: the release files and installers run alongside from the start, P8-18 → P8-19 (parts a to f) → P8-25 (T-105), and are done before the terminal matrix. The player pages P9-32 → P7-02 wait for none of them and may run at any time (T-93). The fixes of the three reviews, P9-34 to P9-48, may also run at any time, in the order of their dependencies; the cycle check P9-39 goes early, so that no new cycle comes in (T-97). The music player first, P9-30 → P9-31, so that each new piece can be heard in full (T-86); then P8-32 and P8-05, so that the test plan knows them; the test plan, then what it found (P9-79) and the missing scenarios (P9-80); the journeys; the accessibility audit; the last game; the solvers P9-27 and P9-28 (T-82), then the difficulty of a win (P9-26); the last texts of the five languages (P9-29), whose words are done; the words of Chinese and Japanese (P9-49), then their translations (P9-23 and P9-24), which also wait for the last texts; the fit audit over all sixteen; the terminal matrix; then the fixes and polish, the final review, and the release.

Micro cards in this phase (micro.md), the last open ones: M-28 and M-29 (E2E scenarios, DRAFT until P7-01 of phase 8 is merged; they may then run at any time). M-30 to M-33 are replaced by P9-32, P7-02 and P8-25 (T-93).

### P8-32 — Super hint: the best move, found by the solver

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-04.
- **Depends on:** P8-30, P8-31
- **Files:** `crates/tui/src/app/**` (the question to the solver), `crates/tui/src/solver.rs`, `src/solver.rs`,
  `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/{action,input}.rs`, `crates/tui/src/input/**`, `crates/tui/src/screens/board/**`,
  `crates/tui/src/widgets/{guide,overlay}/**`, `locales/*/{board,help,settings}.toml`, `docs/tech/architecture/**`, tests
- **Scope:**
  - A new action **Best move** on the key `b` (free today), in the guide, in the help and as a button of the quick options. It
    solves the current position with the search of O-115, in the background, with the animation and the stop of P8-31.
  - **Answers:** the first move of a proven winning line, marked like a hint; **No win is possible from here**, only after a
    complete search; or **Not found**, when the budget ran out, and then the normal hint is offered.
  - The winning line is kept: while the player follows it, the next best move comes at once without a new search. Another move,
    an undo or a new game drops it.
  - It knows every card, also the face-down ones, so the text says that it looks at the hidden cards. It counts as a hint
    everywhere a hint counts (O-121, "Win without help").
  - A game or rule option without a solver says that the best move is not available, and the normal hint still works.
  - A switch **Best move** in Settings (Gameplay) and in the quick options, on by default. Off: the key is refused with a line
    that names the setting, the action leaves the guide, the help hints and the quick options, and no search starts.
  - The full knowledge of P6-10 and this action share one path to the solver. There is no second one.
  - The winning line is `Answer.moves` of P8-31, and a position already checked by O-115 reuses that cached answer
    instead of a new search (T-70).
- **Acceptance:** following only best moves wins every deal of seeds 0-49 that the solver proves winnable, in every variant with
  a solver; tests for each answer, for following and leaving the line, for a move while it thinks, for the stop, for the
  switch off, and for a variant without a solver; an old settings file reads as on; every offered locale fits at 100 × 30.

### P9-01 — UI/UX test plan

- **Owner:** Medium
- **Depends on:** P8-04, P8-05, P7-03, P9-31
- **Files:** `docs/tech/ui-test-plan.md` (new)
- **Scope:** a plan, not code. For every screen (main menu, game menu, the board of every game, Settings and each of its
  sections, How to play with its three tabs, Statistics, the overlays: pause, win, dialogs and confirmations, the size
  notice) and for every game, write journeys with an ID (J-…): the start state, the keys, the clicks, the expected
  result. Each action that exists by keyboard and by mouse gets both paths. Each journey is marked automated (P9-02)
  or manual (U-03). The plan also names the minimum size (100 × 30), the 130 × 40 and 200 × 60 sizes, the sixteen locales
  (P9-03) and the accessibility audit items (P9-04).
- **Acceptance:** the plan lists every screen and every game; every journey has an ID, a start state and an expected
  result; Opus reviews it before P9-02 starts.

### P9-02 — Keyboard and mouse journeys per screen and per game

- **Owner:** Medium
- **Depends on:** P9-01, P7-01
- **Files:** `tests/e2e/**` (the journeys), `crates/tui/src/**/tests*` only where a journey needs a test hook
- **Shared files:** `crates/tui/src/app.rs` (only if a hook must be added there)
- **Scope:** implement the automated journeys of the plan as in-process E2E tests on the harness of P7-01. Every journey
  keeps its ID in the test name, so a failure names the journey.
  - The journeys include what the acceptance test of 0.7 could not reach (`docs/tech/reviews/acceptance-0.7.md`, "Not tested"):
    save and resume across two runs of the program on a real database; a win of FreeCell, Klondike, Spider, Yukon and
    Scorpion; `f` from a certain win; the run limit of Eight Off with empty columns.
- **Acceptance:** every automated journey of the plan passes in `cargo xtask check` on the three systems; no journey
  depends on real time or on the home directory.

### P9-03 — Locale fit at the minimum size, all sixteen languages

- **Owner:** Small
- **Depends on:** P9-01, O-57, P9-18 to P9-24, P9-29, P9-81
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
- **Depends on:** P7-01, P9-03, P8-19
- **Scope:** run the game in each environment and record the result (OK, or the problem with a
  screenshot). Agents cannot verify this.

  | Environment | Start and exit | Symbols and colors | Keyboard | Mouse | Resize | Sound |
  |---|---|---|---|---|---|---|
  | Windows 10/11 CMD | OK | OK | OK | OK | OK | OK |
  | Windows PowerShell | OK | OK | OK | OK | OK | OK |
  | Windows Terminal | OK | OK | OK | OK | OK | OK |
  | EXE by double click (own window, no second window) | OK | OK | OK | OK | OK | OK |
  | Linux graphical terminal | OK | OK | OK | OK | OK | OK |
  | macOS Terminal | not tried | not tried | not tried | not tried | not tried | not tried |
  | SSH to Linux (musl build) | not tried | not tried | not tried | not tried | not tried | n/a |
  | PuTTY | not tried | not tried | not tried | not tried | not tried | n/a |

  The owner tried Windows and Linux by hand and had no remarks. A Mac, SSH and PuTTY were not at hand, so the owner dropped them
  (2026-12-26). On macOS only the automatic tests and the installer check of the release ran.

  In one environment also: every theme, both locales, every front and back style in each glyph
  mode, 16-color mode, a 100 × 30 window and a maximized one, both sound styles, keyboard-only and
  mouse-only play of one full game, terminal state after exit and after a forced panic.
- **Acceptance:** the table filled in here; problems described well enough to reproduce.

### P8-05 — Game: Canfield

- **Owner:** Medium (Hydrogen, owner 2026-12-16)
- **Priority:** P2.
- **Depends on:** P7-05, P8-28 (a new variant then needs its golden deal and its playout), P8-83, P8-84 (T-88: the family describes itself)
- **Decision:** T-98 (the rules text, its source and the two options)
- **Source:** R. F. Foster, *Foster's Complete Hoyle*, revised edition of 1914, section "Canfield" (public domain in the USA,
  Project Gutenberg eBook 53881). The facts of the game come from it; every text in the game and in the wiki is written in our
  own words, never copied.
- **Files:** as in `docs/tech/architecture/games.md`, section 7, "Add a new family without a solver":
  - `crates/core/src/game/names.rs` (`game_list!`), `crates/core/src/games/mod.rs`,
    `crates/core/src/games/canfield/{mod,rules,moves,family}.rs` and its `tests/` (new);
  - `crates/tui/src/screens/{game_ui,variant_ui}.rs`, `crates/tui/src/layout/**` (only if the board needs a new layout),
    `crates/tui/src/widgets/overlay/how_to_play/pages/data.rs`;
  - `src/snapshot/rules.rs`, `assets/snapshot/rules/canfield.md` (new), `docs/wiki/rules/canfield.md` (new);
  - `locales/*/{common,menu,rules,achievements}.toml`;
  - `crates/core/tests/flows/golden.rs` and `crates/core/tests/playout/**` (its golden deal and playout);
  - `docs/tech/architecture/**` (the games list), `docs/tech/architecture/ui-inventory.md` (the new board), tests;
  - `crates/core/src/games/parts/**` (new, shared parts) and `crates/core/src/rules.rs` (owner 2026-12-17, see Scope).
- **Shared files:** `locales/en-US/menu.toml`, `locales/pl-PL/menu.toml`
- **Rules (confirmed, T-98):**
  - **Deal:** 13 cards form the **reserve**, face up, and only its top card can be played. The next card goes to the first
    foundation; its rank is the **base** of all four foundations in this deal. Four cards start the four **columns**, face
    up. The other 34 cards are the **stock**.
  - **Foundations:** one per suit, each starting with the base rank and building up in suit, from King round to Ace,
    until it holds 13 cards.
  - **Columns:** build down in alternating colours, round the corner (a King may go on an Ace). By default only a
    **whole column** moves, as one unit, onto another column. The option **Move part of a column** also lets any correct
    run from the top part move.
  - **Empty column:** filled at once with the top card of the reserve. When the reserve is empty, the player may fill it
    with the top waste card or move a column into it.
  - **Stock:** turns three cards to the waste, and only the top waste card can be played. The option **Draw one card**
    turns one card at a time. A used-up stock is turned over without shuffling as often as the player likes.
  - **Reserve:** nothing is ever built on it. **Win:** all 52 cards on the foundations.
  - Foster's payout per card on a foundation is not part of the game.
- **Scope:** Canfield as a family of `oxysol-core` on the game contract, with the two options as `OptionDef`, the default
  at index 0. The board shows the base rank on the empty foundations, and shows the reserve with how many cards it still
  holds. The rules page, the guide and the help as for every other game.
  No solver in this card: the Canfield solver is P9-28 (decision T-82), so the winnable check is off for Canfield until then.
- **Shared parts (owner 2026-12-17):** Canfield is the first game built from parts that other games can use. A part that
  is not only Canfield's (the reserve, foundations that start from a base rank, building round the corner from King to Ace)
  goes into `crates/core/src/games/parts/` or, for a building rule, into `rules.rs`, with its own tests, and Canfield
  composes them; only what is Canfield's alone stays in `games/canfield/`. Parts are generic types and functions, never
  `dyn` traits. No existing game moves onto the parts in this card (that is O-194); the PR lists each part and who else
  could use it.
- **Acceptance:**
  - engine tests for the deal, the base rank and its wrap, each kind of move with both values of each option, the empty column,
    the reserve, and passes through the stock;
  - the same seed gives the same deal; the variant and both options are stored and read back;
  - the golden deal and the playout of P8-28 cover Canfield;
  - every offered locale fits at 100 × 30;
  - pictures of the board in the PR.

### P9-06 — Game: La Belle Lucie

- **Owner:** Small (DeepSeek, owner 2026-12-16), after Canfield has made the path
- **Priority:** P2.
- **Depends on:** P8-05
- **Decision:** T-98
- **Source:** Lady Adelaide Cadogan, *Illustrated Games of Patience*, edition of 1914, section "La Belle Lucie" (public domain
  in the USA, Project Gutenberg eBook 21642). The merci comes from W. B. Dick, *Dick's Games of Patience* (1883), as an
  option. Every text is written in our own words.
- **Files:** the same steps as P8-05 for a family `belle_lucie`: `game/names.rs`, `games/mod.rs`, `games/belle_lucie/**` (new),
  `screens/{game_ui,variant_ui}.rs`, `crates/tui/src/layout/**` (the fans), `how_to_play/pages/data.rs`,
  `src/snapshot/rules.rs`, `assets/snapshot/rules/la-belle-lucie.md` (new), `docs/wiki/rules/la-belle-lucie.md` (new),
  `locales/*/{common,menu,rules,achievements}.toml`, `crates/core/tests/{flows/golden.rs,playout/**}`, `docs/tech/architecture/**`,
  `docs/tech/architecture/ui-inventory.md`, `crates/core/src/games/parts/**` (the shared parts of P8-05), tests
- **Shared files:** `locales/en-US/menu.toml`, `locales/pl-PL/menu.toml`
- **Rules (confirmed, T-98):**
  - **Deal:** the whole pack face up in 17 **fans** of three cards and one fan of one card, 18 in all. Every card can be seen;
    only the top card of a fan can be played.
  - **Foundations:** the Aces as they come free, then up in suit to the King.
  - **Fans:** one card at a time, onto a fan whose top card is one rank higher in the same suit. An empty fan stays empty.
  - **Redeal:** twice per game. The player chooses when. The cards still in the fans are gathered, shuffled and dealt
    again in threes; the last fan may hold one or two cards. The shuffle is fixed by the seed and by the number of the redeal,
    so a deal and an undo give the same cards again.
  - **Option Merci**, off by default: after the last redeal, once per game, one card buried in a fan may be taken out
    and played.
  - **Win:** all 52 cards on the foundations.
- **Scope:** La Belle Lucie as a family of `oxysol-core` on the game contract, with the merci option as `OptionDef` and the
  default at index 0. The board shows how many redeals are left and whether the merci is still free. The redeal is an
  action of its own, by key and by mouse, in the guide and the help. No solver in this card, so the winnable check stays off.
- **Shared parts (owner 2026-12-17):** La Belle Lucie uses the parts of P8-05 where they fit and adds the ones other games
  can use (fans, a redeal that gathers and deals the piles again) to `games/parts/`, as P8-05 says; only what is its own
  stays in `games/belle_lucie/`.
- **Acceptance:**
  - engine tests for the deal, each move, the empty fan, both redeals, the merci (on, off and used), and undo over a redeal;
  - the same seed gives the same deal and the same redeals; the variant and the option are stored and read back;
  - the golden deal and the playout cover it;
  - the 18 fans fit at 100 × 30 in every offered locale;
  - pictures of the board in the PR.

## Music player (2026-12-12)

Decision T-86. A window that plays every piece in full, with the sound settings of the player. It comes before the music sets
below. An analysis compared three forms: buttons alone reach only 10 seconds of a piece, and a player inside the Sound tab
crowds the tab.

```text
┌──────────────────────────── Player ────────────────────────────┐
│    Title              Genre       Where it plays Allowed Length│
│    Blue Tableau       Jazz        In game        On       1:45 │
│  ■ Two Sugars         Jazz        In game        On       1:47 │
│ ►  Open Columns       Pop         In game        On       1:38 │
│    First Deal         –           Main menu      On       1:29 │
│    Full Table         Drum roll   After a win    On       0:12 │
│                                                                │
│  Playing: Two Sugars (Jazz)   0:42 / 1:47                      │
│    Timbre ............   Soft                                  │
│    Sound .............   On   [███──────────────────]  15%     │
│         [ Previous ]   [ Stop ]   [ Next ]   [ Close ]         │
└────────────────────────────────────────────────────────────────┘
```

### P9-30 — Player window: every piece in one list

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-12 (decision T-86).
- **Depends on:** P8-73
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/app/**`, `crates/tui/src/{action,audio}.rs`,
  `crates/tui/src/input/**`, `crates/tui/src/audio/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/settings/**`,
  `crates/tui/src/headless/**`, `crates/tui/src/test_doubles.rs`, `src/audio/**`, `src/dev_bridge/**`,
  `locales/*/{settings,help}.toml`, `docs/tech/architecture/**`, `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** a player cannot choose a piece, hear it to its end, or hear the main menu piece from the Sound tab.
- **Scope:**
  - A row "Player" at the end of the Sound tab opens the window, and only that row. Esc returns to the same row.
  - The list shows title, genre, where it plays, allowed or not, and length, for all music and win pieces of the library; new
    pieces appear by themselves. It scrolls when needed.
  - Up and Down choose, Enter plays the chosen piece, `p` stops or plays, Tab reaches the buttons. A click on a piece plays it, and
    the wheel scrolls. A piece plays to its end, also when its genre is off. The chosen and the playing piece have their own
    signs in separate columns, in ASCII too.
  - The line under the list shows the title and the time. The current timbre and levels apply.
  - The menu music is silent while the window is open, so Stop means silence, and it goes on when the window closes.
  - With Sound off, no device or a build without sound, nothing plays and the reason is shown.
- **Out of scope:** effects, switching off a single piece, seeking inside a piece.
- **Acceptance:** tests for each action by key and by mouse, the end of a piece, closing while one plays, a genre that is off, Sound
  off, a lost device, ASCII, and a list longer than the window. Every locale fits at 100 × 30. Pictures in both glyph sets
  are in the PR.

### P9-70 — The music goes on where the player window stopped it

- **Owner:** Small
- **Priority:** P3. Owner decision 2026-12-22, after the review of P9-30.
- **Depends on:** P9-30
- **Files:** `crates/audio/src/{engine,player}.rs`, `crates/audio/src/engine/**`, `crates/audio/src/player/**`,
  `src/audio/**`, `docs/tech/architecture/audio.md`, tests
- **Problem:** `hold_music` in `src/audio/mod.rs` takes the scene away while the player window is open. The engine then
  forgets the piece, and when the window closes it starts another one from its beginning.
- **Scope:** a hold silences the music and keeps the piece and its place; the release fades the same piece in from that
  place, as after a sample. The other rules stay: when the piece may no longer play (its genre, Music or Sound is off, or the
  scene changed), the release behaves as today. The engine still counts as silent while it is held and nothing else
  sounds, so the system may sleep.
- **Acceptance:** engine tests for the same piece and place after a hold, with and without a piece played in the window; for a
  genre switched off during the hold; for a scene change during the hold; and for the silence of the held engine. A
  test in `src/audio` opens and closes the hold through the `Audio` trait.

### P9-31 — Player window: timbre, volume and the next piece

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-12 (decision T-86).
- **Depends on:** P9-30
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/app/**`, `locales/*/settings.toml`, `docs/tech/architecture/**`,
  `docs/tech/architecture/ui-inventory.md`, tests
- **Problem:** to compare the two timbres or to change the volume the player must leave the window, and this stops the piece.
- **Scope:**
  - The rows Timbre and Sound stand under the list. They change the real settings, as Quick options does, and the piece goes on.
  - When a piece ends, the next one in the list starts. Playback stops after the last one and on Stop.
- **Acceptance:** a change of timbre or level does not start the piece again and is saved; the next piece starts once; nothing starts
  after Stop, after the last piece or after closing; all fields are reached by Tab and by mouse.

### P9-81 — Player window: every key is written where it works

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-23 (decision T-109).
- **Depends on:** P9-31, P9-56 (the same sound row)
- **Files:** `crates/tui/src/widgets/overlay/player_window.rs`, `crates/tui/src/widgets/overlay/player_window/**`,
  `crates/tui/src/action/commands.rs`, `crates/tui/src/input/**`, `crates/tui/src/screens/settings/**` (the new key),
  `locales/*/{settings,help}.toml`, `docs/tech/architecture/{tui,ui-inventory}.md`, `docs/tech/ui-test-plan.md`, tests
- **Problem:** the window shows two of its keys, Stop `[p]` and Close `[Esc]`. Nothing says that Tab leads to Timbre, Sound and the
  buttons, that Left and Right change them, or that Enter plays the chosen piece. Previous and Next show no key and have none:
  Up and Down only choose, and on the rows Timbre and Sound they move the focus instead.
- **Scope:**
  - **Previous and Next** show their keys, `Previous [↑]` and `Next [↓]`, and the key does what the button does. While a piece plays, both
    play its neighbour in the list; while nothing plays, both only move the choice. At an end of the list they play the unavailable
    cue. PageUp, PageDown, Home, End, the wheel and the scroll bar still move through the list without starting a piece.
  - **Up and Down mean the same everywhere in the window**, also on Timbre, Sound and the buttons, so that the labels are always true. Only
    Tab and Shift+Tab move the focus.
  - **Timbre gets a key of its own, `t`**, shown in its row: `Timbre [t]`. It takes the next timbre from any place in the window and
    leaves the focus where it is. On the Sound tab it does the same, so that the help, which lists keys per screen, stays true.
  - **A line of keys** above the buttons names what no label shows: Tab for the next field, Left and Right to change it, Enter to play. It
    follows the focus as the footer of the settings does and never names a key that does nothing there. Without a sound output
    it names no key that would be refused.
  - Every key name comes from the key table, in ASCII mode in letters. The help overlay lists the new key.
  - The texts are written in every language that is offered at that time.
- **Out of scope:** seeking, speed and the equalizer (O-205 to O-207).
- **Acceptance:** tests for Up and Down from every field, playing and silent, and at both ends of the list; `t` from every field, with and
  without a sound output, and the piece goes on; a test that every key named in the window acts at that focus; the mouse works as
  before. Nothing is cut at 100 × 30 in any offered language, in both glyph sets. Pictures of the list and of a focused
  row are in the PR.

## Music: the third and fourth sets

One PR per piece. The rules, the structure and the acceptance are in `phase-07.md`, section "Every piece"; the format is in
`docs/tech/architecture/mst.md` (P7-38).

### P9-08 — Jazz piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/jazz_3.mst`, `assets/audio/music/jazz_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "A night train: the beat of the wheels, passing lights, and strangers who share a deck of cards."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-09 — Pop piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/pop_3.mst`, `assets/audio/music/pop_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "A roof above the city in the evening: warm air, distant lights, and somebody close."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-10 — Electro piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/electro_3.mst`, `assets/audio/music/electro_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own.
- **Description:** "A ship in orbit: weightless and wide, with the whole planet turning below."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-11 — Calm piece 3

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12
- **Files:** `assets/audio/music/calm_3.mst`, `assets/audio/music/calm_3.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own: "Green Wave".
- **Description:** "A city seen from a car at night: neon on wet asphalt, always moving, never in a hurry."
- **Changed (T-83):** done early, on 2026-12-11. The piece was written for P8-11, and the owner heard it as calm.
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-12 — Jazz piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-08
- **Files:** `assets/audio/music/jazz_4.mst`, `assets/audio/music/jazz_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; a title of its own.
- **Description:** "Rain on the window of an old library: a slow dance with the memory of a game long ago."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-13 — Pop piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-09
- **Files:** `assets/audio/music/pop_4.mst`, `assets/audio/music/pop_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; a title of its own.
- **Description:** "One more deal after a losing streak: stubborn good mood that ends in a grin."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-14 — Electro piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-10
- **Files:** `assets/audio/music/electro_4.mst`, `assets/audio/music/electro_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; a title of its own.
- **Description:** "An arcade just before closing time: the last coin, quick fingers, and a new record in sight."
- **Acceptance:** as "Every piece" in `phase-07.md`.

### P9-15 — Calm piece 4

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-02.
- **Depends on:** P8-09 to P8-12, P9-11
- **Files:** `assets/audio/music/calm_4.mst`, `assets/audio/music/calm_4.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; a title of its own.
- **Description:** "A field under the stars: wonder, distance, and a lot of silence between the notes."
- **Acceptance:** as "Every piece" in `phase-07.md`.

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
  before the translations P9-23, P9-24 and P9-29 start, which wait for this card; the curated deals get the level
  they are listed under, or the PR explains each difference; the check does not get slower; the level is readable without color;
  every offered language fits at 100 × 30.

## Seven new languages

Owner decision 2026-12-03, T-62. Swedish also serves readers of Danish and Norwegian. Since 2026-12-12
(T-84) five of them, P9-18 to P9-22, are translated in phase 8 with the texts the game has then, and P9-17 comes before them.
P9-29 adds the last texts here. Chinese and Japanese, P9-23 and P9-24, wait for P9-16, for the last
texts of the game (P8-05, P8-32, P9-06, the player P9-30 and P9-31, and the difficulty texts of P9-26, T-70) and for their words
in P9-49: the words come first, and the translations follow from them (owner, 2026-12-23).

### P9-16 — Text width: characters that take two cells

- **Owner:** Medium
- **Depends on:** none
- **Files:** `crates/tui/src/**`, `docs/tech/architecture/**`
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

### P9-29 — The last texts of the five languages from phase 8

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-18 to P9-22, P8-05, P8-32, P9-06, P9-26, P9-31, P9-49 (its part for these five languages is done)
- **Files:** `locales/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO}/*.toml`, `docs/tech/glossaries/**`
- **Scope:** the texts that are new or changed since P9-18 to P9-22, found with `git diff` of `locales/en-US` from the
  commit that the glossary of each language names (T-84), in the words of that glossary; then `complete = true` (P9-64 already turned the five on, T-104, so here they only get the later texts). One commit per language on one branch.
- **Acceptance:** as P9-18, for each of the five, and the five languages are offered in the game.
- **Known when the five are turned on** (found in P9-18 to P9-22, 2026-12-15):
  - `at_100_by_30_the_cards_preview_stands_beside_where_it_fits_in_every_locale`
    (`crates/tui/src/screens/settings/tests/list_stays.rs`) lists the locales where the preview stands beside the list by
    hand, so every newly offered locale fails it. Derive the expectation from the widths instead of a list, and never shorten
    a text to pass it.
  - With `ro-RO` offered, the WGL4 glyph tests fail: ș and ț (comma below) are outside WGL4. Keep the correct letters; the
    tests accept the characters a complete locale needs, and the classic Windows console shows the font warning that the
    language may draw boxes there (also for `zh-CN` and `ja-JP` later).

### P9-49 — One word per concept in the seven new languages

- **Owner:** Small (implementer DeepSeek Flash, one step per language on one branch; reviewer Opus)
- **Priority:** P3. Owner request 2026-12-17, after P8-67.
- **Depends on:** P8-67
- **Progress:** the five languages `cs-CZ`, `sv-SE`, `tr-TR`, `id-ID` and `ro-RO` are done (2026-12-21); the card stays open for
  `ja-JP` and `zh-CN`. Owner decision 2026-12-23: their words come first, and the translations P9-23 and P9-24 follow from them.
- **Files:** `docs/tech/glossaries/one-word-per-concept.md`, `docs/tech/glossaries/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO}.md`,
  `locales/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO}/*.toml`, tests; for `ja-JP` and `zh-CN` only the table, since their texts and glossaries
  are written in P9-23 and P9-24
- **Problem:** P8-67 fixed one word per concept only in the eight older translations; the term table has no column for the
  languages added in phase 9, so a deal, a hint and help, a goal and a target may still have several words or share one.
- **Fix:** first add a column per new language to the table of `one-word-per-concept.md`, by the rules of its section 1
  (deal A and B, help and hint, goal and target, the stock and turning it), and list the values to change in section 3.
  Then one commit per language on one branch, as in P8-67; each glossary follows the table.
- **Acceptance:** `cargo xtask-art locale-diff` clean; the dev bridge on the board with a hint, the game menu, Settings,
  Statistics and the guide window in each language; the 100 × 30 fit tests pass.

### P9-23 — Translation: Simplified Chinese (`zh-CN`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-16, P9-17, P8-05, P8-32, P9-06, P9-26, P9-31, P9-49, P9-79
- **Files:** `locales/zh-CN/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Use the card and solitaire terms of the region; texts stay within the cells, not the characters, of the English layout.
- **Acceptance:** `cargo xtask locale-diff zh-CN` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-24 — Translation: Japanese (`ja-JP`)

- **Owner:** Small (translation), Medium (review by another model)
- **Depends on:** P9-16, P9-17, P8-05, P8-32, P9-06, P9-26, P9-31, P9-49, P9-79
- **Files:** `locales/ja-JP/*.toml`, `docs/tech/glossaries/**` (a new glossary for this language)
- **Scope:** first the glossary: the usual names of the games, piles and actions in this language, with sources. Then all
  texts in natural language, not word by word, and `complete = true`. Use the polite form (です/ます) in sentences and short noun forms on buttons; texts stay within the cells, not the characters, of the English layout.
- **Acceptance:** `cargo xtask locale-diff ja-JP` reports no difference; the fit tests pass; a second model reviews every text
  against the glossary and the English meaning, and the PR lists what it changed.

### P9-25 — Player site in the seven new languages

- **Owner:** Medium
- **Depends on:** P7-02, P8-25, P9-18 to P9-24, P9-29
- **Files:** `docs/site/**`, `docs/tech/glossaries/**`
- **Scope:** the pages the present languages have, in the seven new ones, with the glossaries of the game. The rules and the
  controls come from the generator of P9-32; the other pages are translated. The start page and
  the language menu show sixteen languages by their own names, without flags (owner, 2026-12-23), also at phone width. Every language page asks, in that language, for
  corrections of the translation and links to the issue form, because the project has no native reviewer for most of them.
- **Acceptance:** `node --test docs/site/site.test.js` and the site build pass; every page exists in every language; the PR shows the
  start page at desktop and phone width.

## Release files and installers

Owner request 2026-12-02, decisions T-57, T-61 and T-105. State of 0.7: four targets, each with a normal and a `-portable`
archive that differ only in the file `oxysol.portable`, and no installer. P8-18 chose the tools
(now in [workflow.md](../tech/workflow.md#release-files-and-packaging)). P8-19 then does the whole work in six parts, a to f, one pull request each and in this
order, because they all change the release workflow; P8-25 comes after it (T-61). The parts were the cards P8-20, P8-21 and
P8-24 until 2026-12-19 (T-105). These cards moved here from phase 8 on 2026-12-04 (T-68) and keep their IDs: they prepare
the stable release. They change almost no Rust source, so they run beside the other cards, and are done before U-03, so
that the terminal matrix tries the real installers.

The release is five main systems (owner 2026-12-02, made exact 2026-12-20): Windows, Linux and macOS on ARM64, and
Windows and Linux on x86-64. They make twelve builds, and only these are built and tested in GitHub CI:

| System | Processors | Builds per processor | File names |
|---|---|---|---|
| Windows | x86-64, ARM64 | installer, portable archive | `oxysol-<tag>-windows-x64-setup.exe`, `oxysol-<tag>-windows-arm64-setup.exe`, `oxysol-<tag>-<target>-portable.zip` |
| Linux | x86-64, ARM64 | `.deb` and `.rpm` with sound, static portable archive without sound (T-18) | `oxysol_<version>_amd64.deb`, `oxysol_<version>_arm64.deb`, `oxysol-<version>-1.x86_64.rpm`, `oxysol-<version>-1.aarch64.rpm`, `oxysol-<tag>-<target>-portable.tar.gz` |
| macOS | ARM64 | `.pkg`, portable archive | `oxysol-<tag>-macos-arm64.pkg`, `oxysol-<tag>-aarch64-apple-darwin-portable.tar.gz` |

That is four Windows builds, six Linux builds (sound in the packages is what Linux has beyond the others) and two macOS
builds. Beside them every release holds `SHA256SUMS` and one archive with all SBOM files, `oxysol-<tag>-sboms.tar.gz`,
and every file has an attestation. `<tag>` is `v<version>`. The normal archive repeated the portable one, so the part
that adds the installer of a system removes it for that system, together with its links on the site and in the README.

Other systems belong to small communities that can build a program themselves: macOS on x86-64, Windows on 32-bit x86
and FreeBSD on x86-64. They get only the build scripts in `build/`, which they run on their own computer. These targets
are never built or tested in GitHub CI, and `build/README.md` says that they are untested.

**Thin workflows (T-105).** Each file has one job:

| Layer | Holds | Example |
|---|---|---|
| `.github/workflows/*.yml` | triggers, permissions, the matrix, values of variables and constants, and the list of steps | `release.yml` |
| `.github/actions/*/action.yml` (composite) | steps that only CI needs and several jobs repeat: setting up Rust and the tools, attestation | `setup-release-tools` |
| `build/*.sh`, `build/*.ps1` | everything a person can also run on their own computer: the check of the dependencies, the build, the archive, the package | `build/portable.sh` |
| `cargo xtask release …` | logic that the scripts share, with tests: file names, the contents of an archive, checksums, the SBOM archive, the licenses | `cargo xtask release sums` |

A step in a workflow calls an action or a script and has no logic of its own longer than a few lines. Archives are made with
the system's `tar` and `zip` tools, not with a new crate. A new dependency in `Cargo.toml` is asked for first.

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

### P8-19 — Installers and portable builds for every system, with thin workflows

- **Owner:** Medium (one agent for all six parts; it stops after each part for review)
- **Priority:** P2. Owner request 2026-12-02, decisions T-57, T-61 and T-105.
- **Depends on:** P8-18
- **Files:** `.github/workflows/**`, `.github/actions/**` (new), `build/**`, `packaging/**` (new), `xtask/src/release/**`
  (new) and the line that registers it in `xtask`, `docs/tech/workflow.md`, `docs/tech/release-files.md`,
  `docs/tech/decisions.md`, `docs/site/src/**`, `README.md`. Each part names the subset it changes.
- **Answers of the owner to P8-18 (2026-12-19):** the Linux packages name the maintainer `oXyFlow` with the address
  `16877999+beoArcha@users.noreply.github.com`; the SBOM files go into one archive; the Windows installer has the PATH
  and the card font switched on by default; no Homebrew tap and no SignPath application now (a later card may
  take them up).
- **Every part:**
  - follows the layers of T-105: a workflow step calls an action or a script;
  - can be tried before a release: the release workflow has a `workflow_dispatch` input `dry_run` that builds every
    target and packs every file, but creates no tag, no release and no site, and uploads the files as workflow artifacts.
    The PR links a successful dry run of its last commit and says what was run on the agent's own computer;
  - keeps the names of the files that the part does not change, so the links on the site and in the README keep working.

#### Part a — The skeleton: the same files, made by scripts and `xtask`

- `cargo xtask release` with subcommands for what the jobs share: the name of an archive for a target and a version, the
  list of files in it, `SHA256SUMS`, the licenses of one target and the SBOM archive. Each has tests.
- `build/portable.sh` and `build/portable.ps1` build the portable archive of one named target with the help of these
  subcommands. The release builds its archives with them, so their contents are described in one place.
- Composite actions for the setup of Rust and the release tools (`cargo-about`, `cargo-cyclonedx`) and for the
  attestation.
- `release.yml` becomes thin and gets the `dry_run` input. The release has the same files as before, with three fixes
  from P8-18: the SBOM files are in one archive `oxysol-<tag>-sboms.tar.gz`, the attestation covers every file of the
  release, and `THIRD-PARTY-LICENSES.md` and the SBOM name only the crates of that target and the version of the release.
- **Acceptance:** a dry run makes the same file names as the last release, apart from the SBOM archive; a diff of the
  contents of each archive against the last release shows only the fixes above; the tests of `xtask release` pass.

#### Part b — Linux: `.deb` and `.rpm` packages with sound

- Packages for x86-64 and ARM64 made with nFPM (config in `packaging/linux/nfpm.yaml`) by a script in `build/`: the
  program, a menu entry with `Terminal=true` and an icon, the licenses and the card font.
- The packages have sound (updates T-18): a glibc build that depends on the system's ALSA library, built on
  `ubuntu-22.04` and `ubuntu-22.04-arm` (glibc 2.35). The PR names the oldest Debian, Ubuntu and Fedora that install them.
- The static portable archive stays for other distributions, still without sound, and the installation page says so. The
  normal Linux archives go.
- **Acceptance:** CI installs each package in a clean container of its distribution, runs `oxysol --version` and removes
  it; the package names its dependencies correctly; without a sound device the game starts and shows that sound is not
  available.

#### Part c — Windows: ARM64 and the installer

- A new target `aarch64-pc-windows-msvc` built with sound like x86-64 on `windows-11-arm` (updates T-25).
- An installer for each processor made with Inno Setup 7.1.1 by a script in `build/` from `packaging/windows/`. It
  installs for the current user without administrator rights, and adds a Start menu entry that opens the game in a
  terminal, an entry in "Installed apps", and the options PATH and card font, both on by default.
- An update installs over the old version. Saved games, statistics and settings stay after an update and after removal,
  and the text of the uninstaller says where they are.
- The portable archive stays and never touches the system folders. The normal Windows archive goes.
- **Acceptance:** CI installs silently on both processors, runs `oxysol --version` and removes the program, and the
  game's data is still there; the owner tries the x86-64 installer on a real Windows before the stable release.

#### Part d — macOS: the installer

- An unsigned `.pkg` for ARM64 made with `pkgbuild` and `productbuild` by a script in `build/` from `packaging/macos/`; it
  puts `oxysol` on the PATH. The installation page says what macOS shows for an unsigned file and how the player opens it.
- The portable archive stays, the normal macOS archive goes.
- **Acceptance:** CI installs it on a macOS runner, runs `oxysol --version` and removes it. Nobody here has a Mac, so the
  PR says plainly what was not tried by hand.

#### Part e — Build scripts for everyone, also for systems without a release

- `build/install.sh` and `build/install.ps1` already check the dependencies. The check grows: the Rust version is the one
  in `rust-toolchain.toml`, the chosen target is installed, and everything else that target needs is there (C compiler,
  linker, ALSA headers, musl tools). It names each missing part and the command that installs it, and exits with a
  non-zero code.
- The portable scripts of part a also build three targets that are never released: macOS on x86-64, Windows on 32-bit x86
  and FreeBSD on x86-64. Each builds what its system can build and says for the others which system is needed. They are
  scripts only: no job in any workflow builds them.
- `build/README.md` is written for someone who has never built a program: which script for which system, what the check
  prints, how long it takes, where the result is, a table of all eight targets (released or not, sound or not, tested or
  not), and the usual errors with their solutions.
- **Acceptance:** the scripts of the five released systems are the ones the release workflow runs; the three other
  targets have no CI job, and the README says for each target what was really tested, for these three "untested".

#### Part f — Thin `pr.yml`, `main.yml` and `site.yml`

- The other three workflows follow the layers of T-105 with the actions and scripts of the earlier parts; what they check
  does not change.
- **Acceptance:** the jobs of a PR, of `main` and of the site have the same names and the same required checks as before,
  and pass on the PR of this part.

### P8-25 — Player site: a download page for people who have never used a terminal

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decision T-61.
- **Depends on:** P8-19
- **Files:** `docs/site/**`, `.github/workflows/{pr,release,site}.yml`, `build/**`, `README.md`, `docs/tech/**`, `.codacy.yml`,
  `xtask/src/site_pages/**`
- **Scope:**
  - The look of the site (owner, 2026-12-23): one start page for each language with one button for the download, a side menu
    of one language, and a language menu on every page that leads to the same page in the other language. The build makes
    one mdBook for each language; the start and download pages are templates with a file of texts for each language.
  - The start page has a download link. The download page shows first the file for the visitor's system, with all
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
  - The part about building from source moves to its own page and links to `build/README.md`. All sixteen languages.
  - What the game needs (from M-30, T-93): the smallest window, what a terminal without colors or Unicode shows, where the
    files are, and the card font. The FAQ of P7-02 gets its questions about installing, updating, removing and the sound on
    Linux here, in all sixteen languages.
- **Acceptance:** every link is checked against a real release; the page works with the keyboard and at phone width. The owner
  follows the Windows steps on a real computer when the site goes online with the stable release (P8-03, T-111).

## Player pages

Owner decision 2026-12-14, T-93. The site is the one home of the player documentation. P9-32 comes first, then P7-02; both
wait for no installer.

### P9-32 — Player site: the rules and the keys come from the game

- **Owner:** Medium
- **Priority:** P2.
- **Depends on:** —
- **Files:** `xtask/src/site_pages/**` (new), `xtask/src/{art,main,affected}.rs`, `crates/tui/src/widgets/overlay/how_to_play/**` and
  `crates/tui/src/widgets/overlay/help.rs` (only what the generator has to read), `docs/site/src/**` (the generated pages and
  `SUMMARY.md`), `docs/tech/{architecture,workflow}.md`
- **Scope:** `cargo xtask-art site-pages` writes the pages in every offered language, in two pull requests:
  - **a) Controls:** one page from `KEY_TABLE` in the groups of the help window, with the key names the game shows, and the
    mouse. A key that means something else on another screen is listed with its screen.
  - **b) Rules:** one page for each family and a page that lists them, from the texts of How to play in the order of the game.
    The page shows the default rules and says what each rule option changes. No `{placeholder}` is left.
  - The generator asks the code that the help window and How to play ask. It has no list of games, keys or texts of its own.
  - The written pages are committed. A unit test of `xtask` compares them with what the generator writes, as for the icon, so
    every gate finds a stale page; the message names the command that repairs it. A change of
    the interface alone selects no test of `xtask` today, so `affected` selects `xtask` also for the files the pages are made from.
- **Acceptance:** the test fails after a changed text and passes after the command; a new game or language needs no change in the
  generator; the pages read well on a phone, and one English and one other page are in the PR as a picture; the site build
  and the link check pass; `cargo xtask check --quick` passes.

### P7-02 — Player site and stable release procedure

- **Owner:** Small (pages and translation), Medium (review)
- **Depends on:** P9-32 for step b and c; step a waits for nothing
- **Files:** a) `docs/tech/workflow.md`, `.github/workflows/{release,site}.yml`; b) and c) `docs/site/**`, `docs/wiki/**`, `README.md`,
  `.github/workflows/pr.yml` (the link check of the wiki), `docs/tech/glossaries/**`
- **Scope:** one pull request for each step.
  - **a) The stable release, step by step,** in `workflow.md`: check that `metadata.toml` has the minor to release
    (the pull request that closes the phase before raises it, R-23), wait until `release` is at the tested commit (with
    the command that shows it), start the workflow with `stable: true`, then a checklist for afterwards: the checksums, the
    attestation, the fonts in an archive, the first start, the links of the site. A stable version is released directly
    (T-93); turning a pre-release into a stable one is described only as a way out that nobody has tried with immutable
    releases. In the workflows: the lists of components (SBOM) get the attestation that `workflow.md` promises, the `site` job
    of a release runs the same tests and link check as `site.yml`.
  - **b) Three short English pages:** **Cards, themes and sound**; **Accessibility**, from `docs/wiki/accessibility.md`, with what is not
    supported said plainly, such as no promise about screen readers; and **Questions**: sharing and repeating a deal, what
    "winnable" means and where it ends, where the files are, the notice about the size, changing the language. Every answer is
    checked in the code. Questions about installing wait for P8-25.
  - **c) The other eight languages, and the way there:** the translations with the glossaries of the game; links from the start
    page and from every language page; the parts of `features.md` that a new page says better become a link; `docs/wiki` keeps
    only links to the site. New pictures are made in P9-75; until then a language without its own shows the English ones.
- **Acceptance:** no page repeats the key table or the rules; nobody is sent to an English page from another language; the
  tests of the site, its build and the link check pass; someone who has not released before can follow step a without a question.
- **Out of scope:** the download page (P8-25), the seven new languages (P9-25), a browser version of the game.

## More themes (2026-12-16)

### P9-33 — New themes: Tokyo Night and Miami Day

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-16.
- **Depends on:** O-189 (the 16-color pair tests and their exception list)
- **Decision:** T-94 (the credit of Tokyo Night, written by this card as T-92 credits Nord and Gruvbox)
- **Files:** `assets/themes/{tokyo_night,miami_day}.toml` (new), `crates/tui/src/theme/**` (the list of the themes, if it
  needs an entry; tests), `locales/*/settings.toml` (the theme names), `docs/tech/decisions.md` (T-94),
  `docs/tech/architecture/ui-inventory.md` (the list of the themes)
- **Scope:**
  - **Tokyo Night**, dark: based on the public Tokyo Night colour scheme. The implementer finds its original source and
    licence, cites both (repository, file, licence) in T-94 and in the PR, and stops if the licence does not allow the use.
  - **Miami Day**, light: an original theme of this project, a lighter relative of Tokyo Night in the mood of 1980s Miami:
    a bright sand or white table, hot pink, turquoise and sunset orange as accents, deep blue or violet for text. No name,
    logo or picture of any film or show. If colours are taken from a Tokyo Night light variant, T-94 credits them too.
  - Each theme maps every token, including the card faces, the aura, the 16-color fallback and the four-colour deck, like
    P9-07. Colour is never the only carrier of information.
- **Acceptance:** both themes selectable and remembered; the contrast tests of all three depths pass for them, with every
  colour-vision mode and low vision, and any 16-color pair that cannot pass is in the exception list of O-189 with its
  reason; pictures of the board in both themes in the PR; the names in every offered locale.

## Fixes from the three reviews (2026-12-16)

The architecture review P8-13 (`docs/tech/reviews/code-review.md`), the error review P8-43 (`docs/tech/reviews/error-review.md`) and the
logging review P8-44 (`docs/tech/reviews/logging-review.md`) proposed these fixes. The owner accepted all of them and every contract
change they need (T-95, T-96, T-97). None is urgent, so they wait for phase 9. Each card names the section of its review, which has the places, the
causes and the smallest fix; the card does not repeat them. A card that changes a crate does not run beside a clean-code
card of the same crate (P8-14 to P8-16). Two cards that share a file run one after the other, in the order of their
dependencies.

### P9-34 — The stock tells why it is blocked, and the interface asks `Session` instead of replaying

- **Owner:** Small
- **Priority:** P3. From P8-13, proposal 1 (`code-review.md`, section 2.1). Contract change accepted (T-95).
- **Depends on:** —
- **Decision:** T-95
- **Files:** `crates/core/src/session.rs`, `crates/core/src/games/pyramid/rules.rs`, `crates/core/src/games/pyramid/tests/**`,
  `crates/tui/src/screens/board/{moves_reasons,play_code}.rs`, `docs/tech/architecture/**` (the `Session` contract), tests
- **Scope:**
  - Pyramid says `PassesExhausted` when the waste is not empty and no pass is left, as Klondike does, and `StockEmpty` when
    both are empty.
  - `Session::probe(&self, mv: Move) -> Result<(), MoveError>` tries a move on a copy and changes nothing.
  - `moves_reasons.rs` and `play_code.rs` ask `probe`. `passes_used_up` and every `Session::restore` replay used as a probe
    go, and with them the silently dropped `RestoreError` of P8-43 finding F-09.
- **Acceptance:** Golf, TriPeaks, Yukon and a Pyramid with an empty waste say "stock empty" on a blocked stock; a Pyramid
  without passes says "passes exhausted"; no `Session::restore` is left in `moves_reasons.rs`; tests for each case.

### P9-35 — Storage answers one game and the best win without reading the whole history

- **Owner:** Small
- **Priority:** P3. From P8-13, proposal 2 (`code-review.md`, section 2.3). Contract change accepted (T-95).
- **Depends on:** —
- **Decision:** T-95
- **Files:** `crates/tui/src/storage.rs`, `crates/tui/src/storage/memory.rs`, `src/storage/**`,
  `crates/tui/src/app/{persist,records}.rs`, `docs/tech/architecture/**` (the `Storage` contract), tests
- **Scope:** `Storage::game_counters(id)` and `Storage::best_win(variant, undo_allowed, exclude_id)`, answered by one SQL
  query each in SQLite. `App::stored_counters` and `App::personal_best` use them and no longer call `history()`.
- **Acceptance:** SQLite and the memory storage give the same answers in one test over soft-deleted rows, unfinished and lost
  games and `exclude_id`; neither function of `App` calls `history()`.

### P9-36a — No cycles between `solver` and `screens`, and between `action` and `app`

- **Owner:** Small
- **Priority:** P3. From P8-13, proposal 4 (`code-review.md`, sections 2.4 and 2.5). Split from P9-36 on 2026-12-21: the
  first try found that the dialog part reaches far beyond the files P9-36 named, so it became P9-36b.
- **Depends on:** —
- **Files:** `crates/tui/src/{solver,action,app,lib}.rs`, `crates/tui/src/screens/variant_ui.rs`, the files that only change
  an import of `Screen`, `tests/architecture/cycle-exceptions.toml`, tests
- **Scope:** `slow_to_prove` moves into `solver.rs` (its own `match` on `Variant`, the same four variants) and leaves
  `VariantUi`; `Screen` moves out of `app` into `action.rs` or a leaf module.
- **Acceptance:** `solver.rs` imports nothing from `screens` and `action.rs` nothing from `app`; the `oxysol-tui` entry of
  `cycle-exceptions.toml` loses `solver` and `action` (the `screens` and `app` cycle stays until P9-36b and P9-38).

### P9-36b — `screens` asks for a dialog and no longer builds `Modal`

- **Owner:** Medium
- **Priority:** P3. From P8-13, proposal 4 (`code-review.md`, section 2.5). Split from P9-36 on 2026-12-21.
- **Depends on:** P9-36a
- **Files:** `crates/tui/src/screens/mod.rs` (`Effect`), `crates/tui/src/screens/board/{commands,guide_view,hint,mod,moves,moves_panel}.rs`,
  `crates/tui/src/screens/main_menu/{items,input}.rs`, `crates/tui/src/screens/settings/controls.rs`,
  `crates/tui/src/widgets/overlay/{text_dialog,graphics_check}.rs`, `crates/tui/src/app/{modal,effects}.rs`,
  `crates/tui/src/app/effects/**`, a new leaf module for the dialog request, `tests/architecture/cycle-exceptions.toml`, and the
  tests under `screens/**`, `widgets/**`, `app/**` and `headless/**` that build `Effect::Open(Modal)`
- **Scope:** `Effect::Open(Modal)` gives way to a small dialog request in a leaf module below `screens` and `app` (pause,
  confirm with its prompt and its effect, help, guide, quick options, possible moves, no moves, no win, win); `app` turns the
  request into a `Modal`. The ten production files of `screens` and the two of `widgets/overlay` that build a `Modal` today ask
  with the request instead. Behaviour does not change.
- **Acceptance:** nothing in `screens/**` or `widgets/**` imports `app::Modal`; the real screens over `--dev-bridge` open every
  dialog as before; the entries of these cycles leave `cycle-exceptions.toml`. P9-38 also changes `screens/board`, so the two
  cards run one after the other, not side by side.

### P9-37 — No cycles in the visual settings and between the sound library and engine

- **Owner:** Small
- **Priority:** P3. From P8-13, proposal 5 (`code-review.md`, section 2.6).
- **Depends on:** —
- **Files:** `crates/tui/src/{settings,card_style,glyphs}.rs`, `crates/tui/src/theme/mod.rs`,
  `crates/audio/src/{library,engine}.rs`, `crates/audio/src/clip.rs` (new), the exception list of P9-39 if it is merged, tests
- **Scope:** `ColorVision`, `TableColour`, `CardBack` and `CardFaceTint` move to `theme`, `GlyphMode` to `glyphs`, and
  `settings` re-exports them so that saved names stay. `Clip` moves to a leaf module that `library` and `engine` both use.
- **Acceptance:** an old settings file reads the same (a test with a file from before); the sound tests pass; the entries of
  these cycles leave the exception list of P9-39 if it exists.

### P9-38 — The board windows get plain views instead of `BoardScreen`

- **Owner:** Medium
- **Priority:** P3. From P8-13, proposal 3 (`code-review.md`, section 2.2).
- **Depends on:** P9-36a
- **Files:** `crates/tui/src/widgets/overlay/**`, `crates/tui/src/widgets/guide/**`, `crates/tui/src/screens/board/**`,
  `crates/tui/src/screens/game_ui.rs`, the exception list of P9-39 if it is merged, tests
- **Scope:** the guide, the quick options and the win window take small views (`GuideContent`, `QuickBoardView`,
  `WinSummary`), as `MovesWindow` already does. The board entries and the stock label move to a leaf module below
  `screens` and `widgets`. If a module path cited in `architecture.md` or `game-rules.md` changes, the PR updates it.
- **Acceptance:** nothing in `widgets/**` imports `screens::board`; the window tests build views, not `BoardScreen`; the real
  screens over `--dev-bridge` look as before.

### P9-39 — A check for cycles between crates and modules

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-16; replaces P8-13 proposal 6.
- **Depends on:** —
- **Decision:** T-97
- **Files:** `tests/architecture/**` or `xtask/src/lint/**` (the implementer picks the one whose source reader already skips
  comments, strings and test code), a data-only exception file next to it (new), `docs/tech/architecture/**` (one line
  about the check), tests
- **Scope:**
  - A **module is its path**, not its file: `screens.rs`, `screens/mod.rs` and an inline `mod screens { }` are all
    `crate::screens`. The graph is built from `use crate::…` and full `crate::…` paths; test code does not count.
  - **Three levels:** a cycle between crates (through `dev-dependencies` too) or an edge against the direction in
    `AGENTS.md` is an **error**; a cycle between top-level modules of one crate (`crate::screens` ↔ `crate::widgets`) is a
    **warning**; a cycle inside one top-level module (`screens::board` ↔ `screens::settings`) is **info** and is only
    printed.
  - A warning fails the check unless it is in the exception list. Each entry names its cycle, a reason and the card that
    removes it (P9-36a, P9-36b, P9-37, P9-38 or P9-48). An entry whose cycle is gone also fails the check, so the list only shrinks.
- **Acceptance:** tests with a small graph for each level, for a listed and a stale exception and for test code that is
  ignored; on today's code the check passes with the known cycles listed and nothing else.

### P9-40 — Alerts wait in a queue, and a failed save after a win is shown

- **Owner:** Small
- **Priority:** P3. From P8-43, PR-1 (`error-review.md`, findings F-01, F-03 and the flag of F-04).
- **Depends on:** —
- **Files:** `crates/tui/src/app/**` (`build.rs`, `persist.rs`, `effects/settings.rs`, the modal handling), tests
- **Scope:** `App` keeps a queue of alerts and shows the next one when a dialog closes. The startup alerts, `note_write` and
  `persist_settings` push into it instead of dropping an alert or closing an open win or quick-options window.
  `write_failed` resets after a successful write, as the settings flag already does.
- **Acceptance:** tests that fail before the fix: a failed write at a win shows its alert after the win window; two startup
  errors give two alerts; a failed settings save while the quick options are open keeps them open; a write that fails,
  recovers and fails again alerts twice.

### P9-41 — A solver or sound thread that dies does not leave the game waiting

- **Owner:** Small
- **Priority:** P3. From P8-43, PR-2 (`error-review.md`, findings F-05 and F-06).
- **Depends on:** —
- **Files:** `src/solver.rs`, `src/solver/**`, `crates/audio/src/player.rs`, `crates/audio/src/player/{worker,reopen}.rs`, tests
- **Scope:** the solver worker remembers the questions in flight and, when its thread is gone, answers each of them with
  Unknown and logs one warning. The sound reopen worker tells "nothing yet" from "gone", stops asking once it is gone and
  starts only after the library loaded.
- **Acceptance:** tests that fail before the fix: a search for a winnable deal ends when the solver thread panics; the reopen
  worker logs once and stops when its thread is gone.

### P9-42 — Clearing the history that fails says so

- **Owner:** Small
- **Priority:** P3. From P8-43, PR-5 (`error-review.md`, finding F-04). New text accepted (T-95).
- **Depends on:** P9-40
- **Decision:** T-95
- **Files:** `crates/tui/src/app/effects/navigation.rs`, `locales/*/common.toml` (a new key `common.error.clear_history`
  in every locale), `crates/tui/src/screens/settings/tests/**`
- **Scope:** a failed clear of the history says that the history could not be deleted and is still there, instead of the
  text about saving the game. The other locales get the text like any new key.
- **Acceptance:** the test of a failed clear expects the new key; every offered locale fits at 100 × 30.

### P9-43 — A damaged database: the game starts with an empty one and says where the old one went

- **Owner:** Small
- **Priority:** P3. From P8-43, PR-6 (`error-review.md`, finding F-02). Contract change accepted (T-95).
- **Depends on:** P9-40
- **Decision:** T-95
- **Files:** `src/storage/open.rs`, `src/main.rs`, `crates/tui/src/app/build.rs`, `locales/*/common.toml` (a new key),
  `docs/tech/architecture/**` (the storage contract), `tests/integration/sqlite_storage/**`
- **Scope:** a corrupt `oxysol.db` is still renamed to `oxysol.db.corrupt`, but the same start then opens a new empty
  database and shows an alert through the queue of P9-40: the old data was damaged, set aside under that name, and the
  game starts fresh. Other open errors (I/O, an incompatible version, the backend) stay fatal as today.
- **Acceptance:** an integration test: a damaged file gives a running game with the alert and a `.corrupt` file beside the new
  database; a second start shows no alert; the contract text says the same.

### P9-44 — The log keeps the last run: two files of 512 KiB

- **Owner:** Small
- **Priority:** P3. From P8-44, PR-1 (`logging-review.md`, findings L-14 and L-07). Contract change accepted (T-96).
- **Depends on:** —
- **Decision:** T-96
- **Files:** `src/paths.rs`, `src/logging.rs`, `src/panic_hook.rs`, `src/main.rs`, `tests/e2e/**`, `docs/tech/architecture/**`
  (the log contract), tests
- **Scope:** each start moves a non-empty `oxysol.log` to `oxysol.prev.log`; during a run `oxysol.log` rotates the same way at
  512 KiB, so both together stay under 1 MiB. A relaunch of the same run appends. The panic hook writes through the same
  writer, restores the terminal only on the main thread, and uses the format of the other lines.
- **Acceptance:** an end-to-end test: a run that panics, then a second start, and `oxysol.prev.log` still holds the start and
  the panic of the first; a unit test that writing more than 512 KiB keeps each file at most 512 KiB.

### P9-45 — The log names no user paths

- **Owner:** Small
- **Priority:** P3. From P8-44, PR-2 and section 5 (`logging-review.md`, finding L-15).
- **Depends on:** —
- **Decision:** T-96
- **Files:** `src/main.rs`, `src/new_window.rs`, `src/snapshot/file.rs`, `src/dev_bridge/images.rs`, `src/theme.rs`,
  `crates/tui/src/app/build.rs`, `crates/audio/src/**` (the backend messages), `tests/e2e/**`
- **Scope:** the start logs the storage mode (home override, portable or standard) instead of the data folder, and other
  lines name a file without its folder. The text of an audio backend error, which can name a device, goes to `debug`;
  `warn` keeps only its kind.
- **Acceptance:** an end-to-end test that the data folder does not appear in `oxysol.log`; the portable test checks the mode
  instead of the path.

### P9-46 — The log says what broke

- **Owner:** Small
- **Priority:** P3. From P8-44, PR-3 (`logging-review.md`, findings L-01 to L-06, L-08 and L-13). Change of T-24 accepted (T-96).
- **Depends on:** P9-41, P9-44
- **Decision:** T-96
- **Files:** `src/main.rs`, `src/priority.rs`, `src/solver.rs`, `src/console/{card_font,font}.rs`,
  `crates/tui/src/app/{build,effects/lifecycle,effects/navigation}.rs`, `crates/tui/src/i18n.rs`, `crates/tui/src/app/deals.rs`,
  `docs/tech/architecture/**` (the log levels), tests
- **Scope:**
  - Errors are logged with their whole chain of causes, not only the top line.
  - At `info`: a short start summary (a saved game or not, the sound state, the terminal and glyph mode, the card font), a
    resumed or finished game, a non-default process priority, and a summary of a winnable search.
  - At `warn`: a fallback of the sound or card style, and a solve slower than a named limit.
- **Acceptance:** for each of the five faults of the review, a test or a log captured in the PR shows the cause at `info`; a
  test that a restore error keeps its cause in the log.

### P9-47 — The log says each thing once, at the right level, with the same field names

- **Owner:** Small
- **Priority:** P3. From P8-44, PR-4 (`logging-review.md`, findings L-09 to L-12 and L-16) and P8-43, PR-3 and PR-4
  (`error-review.md`, findings F-07 and F-08).
- **Depends on:** P9-40, P9-46
- **Files:** `src/console/{display,sizing,card_font,font}.rs`, `src/console/sizing/win.rs`, `src/dev_bridge/{entry,script}.rs`,
  `src/main.rs`, `crates/tui/src/app/{display,effects/navigation}.rs`, `crates/tui/src/card_style.rs`,
  `crates/audio/src/player/{loss,active}.rs`, tests
- **Scope:**
  - A refused full screen or window size is logged once; a failed sound reopen only when the failure changes; a failed
    history read on the main menu once until it works again.
  - The fields of an error are named `error`. A cost paid when the level is off is avoided.
  - The intended discards in the console and the bridge get a `debug` line, and the bridge never answers with an empty error.
  - The missing `App` tests for failed reads of the statistics, the achievements and the menu history.
- **Acceptance:** tests that the reopen failure and the refused full screen are logged once, and the error tests named above.

### P9-48 — No module cycles are left, and the exception list goes

- **Owner:** Small (a, b, e), Large (c, d)
- **Priority:** P3. Owner request 2026-12-16; split into parts on 2026-12-23, because the cycles left are of very different sizes.
- **Depends on:** P9-36a, P9-36b, P9-37, P9-38, P9-39; e waits for a to d, c and d may run beside each other
- **Decision:** T-97
- **Files:** the modules of every cycle still in `tests/architecture/cycle-exceptions.toml`, the list and the code that reads it, `docs/tech/architecture/**`
  where a module moves, tests
- **Scope:** remove every cycle that is still listed after P9-36a to P9-38, with the smallest move of a type or a function
  to a leaf module. No change of behaviour, no new trait or indirection only to turn an edge round, and no `pub` wider than
  before without a reason. Each part is one pull request (d a few) and takes its entry out of the list.
  - **a — Two pairs:** `headers` and `problems` of `oxysol-mst`; `card_style` and `glyphs` of `oxysol-tui`.
  - **b — `xtask`:** the cycle of eight modules around `error`, `check` and `lint`.
  - **c — `oxysol-core`:** `game`, `games` and `solver`. First a short plan of which edges go and where the types land, since the public
    API of the crate and the speed of the solver must stay.
  - **d — `oxysol-tui`:** the cycle of eleven modules around `app`, `screens`, `settings` and `widgets`. First a plan that cuts it into steps, each a
    small pull request that leaves a smaller cycle in the list. It prepares O-199 and O-200, but does not do their work.
  - **e — The list goes:** delete the exception list and its reading code, so that any cycle between modules fails the check at once.
- **Acceptance:** each part: its entry is gone or smaller, all tests pass unchanged except for paths, and the frames of the scenarios are
  identical (a, d). c: the solver tests give the same verdicts, and the timing before and after is in the pull request. e: the
  exception list and its code are gone; the check passes on the code; a test with a new cycle between two top-level
  modules fails it.

## Fixes from the acceptance test of 0.7 (2026-12-19)

The acceptance test of 0.7 (`docs/tech/reviews/acceptance-0.7.md`) drove the game in three tracks: gameplay, screens and
documents, and display settings against window sizes. Nothing blocked the stable 0.7 release; these cards fix what it
found, plus the command-line review and the mouse simulation of the dev bridge that the owner accepted the same day
(T-103). Each card names the findings by their row in the report (A1, B4, C7, ...), which has the place and the way to
reproduce; the card does not repeat them. Small findings of one area share a card. None depends on another card of this
section except where named; they may run at any time, but P9-50 goes before P9-51, so that the new linter rules start
from a clean board.

### P9-50 — The board keeps a margin for the focus frame and the aura

- **Owner:** Medium
- **Priority:** P2. Acceptance test of 0.7: B1, C1, C2, C3, C5, C6.
- **Depends on:** —
- **Files:** `crates/tui/src/layout/{chrome,columns,pyramid,tripeaks}.rs`, `crates/tui/src/layout/**/tests*`,
  `docs/tech/architecture/**` (the layout contract), tests
- **Scope:**
  - The card layouts choose card size, gap and origin so that the focus, carry and target frames and the aura fit inside
    the board pane: one cell on each side for a thin aura, two for a thick one, on every theme, also those without a field
    edge.
  - When the margin does not fit at the chosen size, the layout takes the next smaller gap, then the next smaller card
    size, the way the fallback already works; a thick aura that still does not fit is drawn thin.
  - The same holds at the top (under the header) and at the bottom (above `Now:`).
- **Acceptance:** every combination of the C rows and B1 shows each card's frame and aura whole; a test per layout
  (columns, Pyramid, TriPeaks) asserts the margin at the smallest board that still fits; the baseline scenarios give
  no new warning.

### P9-51 — Layout linter: cut cards, cut text, text against a border, a hidden fallback

- **Owner:** Medium
- **Priority:** P2. Acceptance test of 0.7, section "Settings combinations", linter gaps.
- **Depends on:** P9-50
- **Files:** `crates/tui/src/headless/lint/**`, the trace calls in `crates/tui/src/screens/board/view.rs`,
  `crates/tui/src/widgets/{aura.rs,guide/mod.rs,moves.rs}`, `crates/tui/src/widgets/overlay/dock/dock_view.rs`,
  `docs/tech/architecture/dev-bridge.md` (the codes), tests
- **Scope:**
  - A card's frame or aura that falls outside its pane is an `error`: the aura records its rings in the trace, and
    columns are traced before they are clamped.
  - Docked Help and the side panels trace the width their text wants, not their own size, so cut text is
    `RECT_CLIP_OR_OVERFLOW`.
  - Text with no cell between it and a pane border is a `warning`.
  - A setting that fell back (card size, interface size) and whose note is not on screen is a `warning`.
- **Acceptance:** each rule fires on a test frame made from a report row and stays silent on the fixed frame; the
  baseline scenarios at the four sizes stay clean after P9-50.

### P9-52 — Docked Help and the side panels: width, padding, footer and paging

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: B4, B8, C4, C9, C10, C11.
- **Depends on:** —
- **Files:** `crates/tui/src/layout/scale_table.rs`, `crates/tui/src/widgets/overlay/{dock.rs,dock/**,help.rs}`,
  `crates/tui/src/widgets/guide/**`, `locales/en-US/help.toml`, tests
- **Scope:**
  - Docked Help is at least 30 columns at every interface size, and its footer never cuts a word.
  - One cell of padding between the footer hints, the `Now:` notice, the dock button and the pane borders.
  - Below the docking width the title shows `[d]` as unavailable, not as an active key.
  - A page never ends with a heading that has no row under it; the `Enter / Space` row does not wrap in docked Help; a
    scrollable docked Help shows its position; the Guide window has the same rule above its footer as Help.
- **Acceptance:** the C4 and C9 combinations show the whole footer and a free cell at each border; tests for the orphan
  heading and the minimum width.

### P9-53 — The player sees when a size falls back

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: C7, C8.
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/header.rs`, `crates/tui/src/screens/settings/values.rs`,
  `locales/en-US/settings.toml`, tests
- **Scope:** when the chosen card size falls back, its note is the last header field to go, after the stock and the
  winnable answers; Settings shows a fallen-back interface size with the step in use, for example `XL (using S)`, as the
  side-panel rows already say what they need.
  - **State (2026-12-22):** the header note is done (#774). There is no single step in use: at 100x30 with XL the column
    games and TriPeaks keep XL, Pyramid and La Belle Lucie use L, and the help window uses M, L or XL, depending on the
    language. So Settings shows the step of the running game's board, for example `XL (using L)`; without a game it shows
    the chosen step, and the description of the row says that a small window may use a smaller one (owner, 2026-12-22).
- **Acceptance:** at 100 to 115 columns with Huge cards the header shows the fallback note; Settings at 100x30 with XL
  and a running Pyramid game shows the step in use; tests for both.

### P9-54 — English texts: one claim, one word, one spelling

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: A1, A3, B5, B10, B11.
- **Depends on:** —
- **Files:** `locales/en-US/*.toml`, `locales/*/{settings,rules,menu}.toml` (only the keys whose meaning changes), the
  screens whose key changes (`crates/tui/src/screens/**`), `crates/tui/src/widgets/overlay/how_to_play/**`, the generated
  pages under `docs/site/src/`, tests
- **Scope:**
  - The rule-option and winnable-only texts say that the winnable search works with every rule option and that curated
    deals keep the default rules; every complete locale gets the corrected meaning.
  - `e` with an empty waste says the waste is empty; the open language list's footer says `Esc Close`.
  - `en-US` spells `center`; "The player's" becomes "Player's view"; the Settings footer names each key once; one name for
    Australian Patience and one wording for the run size, in the game and in the README.
  - The size notice at 80x24 leaves no single word on the last line.
  - The texts ask for a stock only where the game has one. The mouse note of How to play tells the player to click the stock
    in FreeCell, La Belle Lucie and Yukon, where only Australian Patience has one; the Yukon hint in the menu says that
    there is no stock, which is wrong for Australian Patience. Every complete locale gets the corrected texts in the same
    pull request, and `cargo xtask-art site-pages` brings them to the player site.
- **Acceptance:** `locale-diff` clean; the changed keys have tests or snapshots; no text in `en-US` says the winnable
  search needs the default rules; a test over every variant finds no text that asks for a stock the variant does not have,
  and none that denies one it has.

### P9-55 — Player site and wiki match the game

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: A1 (wiki), B2, B3.
- **Depends on:** —
- **Files:** `docs/site/src/**/features.md`, `docs/wiki/rules/{klondike,spider,freecell,golf,tripeaks}.md`
- **Scope:** the English Features page names nine face styles and the hint settings (Hint knowledge, Stock memory); the
  eight translated Features pages say what the English one says (21 achievements, the latest one in the corner, nine face
  styles, the hint settings); the five wiki rule pages say the winnable check works with every rule option.
- **Acceptance:** each translated page has the sections of the English one; `node docs/site/landing.test.js`, the link
  check and the mdBook build pass.

### P9-56 — The win screen and the achievement notice

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: A2, A7, B7, and the suggestion on `u`.
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/overlay/win.rs`, `crates/tui/src/screens/board/controls.rs`,
  `crates/tui/src/widgets/{slider.rs,sound_row.rs}`, `locales/en-US/board.toml`, tests
- **Scope:** after a win the corner shows the achievement just earned; a build or a session without sound shows no sound
  controls on the win screen; `u` on the win screen says why nothing is undone; a focused slider keeps its filled part
  visible.
- **Acceptance:** a test per point; the win scenario's frames show the new achievement.

### P9-57 — Dev bridge: seed, clock, sound and log

- **Owner:** Small
- **Priority:** P3. Acceptance test of 0.7: A4, A5, B6, B9, D1.
- **Depends on:** —
- **Files:** `src/dev_bridge/**`, `crates/tui/src/headless/**`, the achievement clock in `crates/tui/src/events/**`,
  `docs/tech/architecture/dev-bridge.md`, tests
- **Scope:** the first New game after a `start` with a seed deals the next seed; statistics and achievements take their
  time from the injected clock; a session without a sound device says so instead of "not included in this build"; player
  notices are not logged as `kind: error`; `export` logs no warning again.
- **Acceptance:** a bridge test per point; the note on `export` in `dev-bridge.md` goes.

### P9-58 — Command line: language, error text and short options

- **Owner:** Small
- **Priority:** P3. Command-line review of 2026-12-19.
- **Depends on:** —
- **Files:** `src/{cli.rs,main.rs}`, `locales/*/cli.toml`, `crates/tui/src/i18n/**` (only to read the saved language),
  `README.md` (the options table), tests
- **Scope:**
  - The help, the version and the startup messages use the saved language of the game, else the language of the system
    (on Windows the user interface language), else `LC_ALL`, `LC_MESSAGES` and `LANG`, else English.
  - The detail of a usage error is in the same language as the line around it.
  - `-V` prints the version; `-f` is full screen, and `-fs` stays as its alias.
- **Acceptance:** tests for the language order and each new short option; `--help` in every complete locale lists them.

### P9-59 — Command line: `--game`, `--lang` and the exit codes

- **Owner:** Medium
- **Priority:** P3. Command-line review of 2026-12-19; contract change accepted (T-103).
- **Depends on:** P9-58
- **Decision:** T-103
- **Files:** `src/{cli.rs,main.rs}`, `crates/tui/src/app/**` (the start game), `locales/*/cli.toml`, `README.md`,
  `docs/tech/architecture/**` (the command-line contract), `tests/e2e/**`, tests
- **Scope:**
  - `--game <id>` starts that game at once, with `--seed` that deal; the ids are the variant ids the game offers, and an
    unknown one is a usage error that lists them.
  - `--lang <tag>` sets the language of this run (game and help) without changing the saved setting.
  - The help lists the exit codes.
  - A saved unfinished game with at least one move is given up only after a question; "no" keeps it and stays on the main
    menu (owner, 2026-12-22).
- **Acceptance:** e2e tests for each option and for an unknown game and language; every complete locale's help has the new
  lines.

### P9-60 — Dev bridge: drag, wheel and every button

- **Owner:** Small
- **Priority:** P3. Mouse simulation, case study of 2026-12-19 (T-103).
- **Depends on:** —
- **Decision:** T-103
- **Files:** `src/dev_bridge/{input_map,protocol,handlers}.rs`, `dev/mcp-server/src/**`, `docs/tech/architecture/dev-bridge.md`, tests
- **Scope:** `move` while a button is held sends a drag, as a terminal does; a `drag` action from one cell to another
  through the cells between; `scroll_up` and `scroll_down`; a `button` field (`left`, `right`, `middle`) on `down` and
  `up`. The MCP `step` tool offers the same.
- **Acceptance:** a bridge test drags the volume slider and a scroll bar, zooms the board with the wheel and cancels a pick
  with a right press and release.

### P9-61 — Dev bridge: click a pile, a card or a button by its name

- **Owner:** Medium
- **Priority:** P3. Mouse simulation, case study of 2026-12-19; contract change accepted (T-103).
- **Depends on:** P9-60
- **Decision:** T-103
- **Files:** `crates/tui/src/headless/**`, `crates/tui/src/layout/**` (the hit regions), `crates/tui/src/app/snapshot/**`,
  `src/dev_bridge/**`, `dev/mcp-server/src/**`, `docs/tech/architecture/dev-bridge.md`, tests
- **Scope:** the state lists the targets of the frame with their cells: piles and cards by their notation codes, buttons,
  menu entries, settings tabs and sliders by their ids. `mouse` takes `target`, and `drag` takes `from` and `to`, instead
  of `x` and `y`; the bridge sends the same mouse events at the centre of the target. One PR for the board, one for the
  windows and menus.
- **Acceptance:** a test plays a Klondike move and opens a settings tab by name at 100x30 and 200x60; an unknown target is
  an error that lists the targets.

### P9-62 — Dev bridge: the pointer on the pictures

- **Owner:** Small
- **Priority:** P4. Mouse simulation, case study of 2026-12-19 (optional).
- **Depends on:** P9-60
- **Files:** `src/dev_bridge/capture.rs`, `dev/snapshot/src/**` (an overlay mark), `docs/tech/architecture/dev-bridge.md`, tests
- **Scope:** an option of `capture` draws a mark on the cell of the last mouse event in the SVG and PNG pictures.
- **Acceptance:** a test picture shows the mark; without the option the pictures are unchanged.

### P9-63 — Small polish from the acceptance test

- **Owner:** Small
- **Priority:** P4. Acceptance test of 0.7: A6, B12, D2, and the footers suggestion.
- **Depends on:** —
- **Files:** `crates/tui/src/screens/board/header.rs`, `.github/workflows/{release,site}.yml` (comments only),
  `locales/en-US/{stats,achievements}.toml`, `crates/tui/src/screens/{stats,achievements}.rs` and their folders, tests
- **Scope:** the header keeps one cell at its right edge; the workflow comments say "every language"; the footers of
  Statistics and Achievements take their keys from the key table. The pips of the Portuguese face style are P9-71.
- **Acceptance:** a header test at 120 columns; the footers change with the key table.

### P9-71 — Centre pips of the Latin decks: coin, cup, sword and baton

- **Owner:** Large
- **Priority:** P3. Acceptance test of 0.7, B12; owner decision 2026-12-22. It takes the point about the pips from P9-63.
- **Depends on:** —
- **Files:** `crates/tui/src/widgets/card/{art,face}.rs` and a folder `art/` if needed, `crates/tui/src/widgets/card/tests/**`,
  `crates/tui/src/card_style.rs`, `crates/tui/src/card_style/**`, `crates/tui/src/glyphs.rs`,
  `assets/cards/fronts/{portuguese,spanish,italian}/style.toml`, `docs/tech/architecture/tui.md`, pictures that show these styles
- **Problem:** the corner labels of the Portuguese, Spanish and Italian styles name coins, cups, swords and batons, but the big
  pip in the centre is drawn from one French set for every style.
- **Scope:** one shared set of four pictograms (coin, cup, sword, baton) in the three scales of `art.rs`, in Unicode and
  ASCII, for these three styles. A style says in its `style.toml` which pictogram set it has; without it, the French one
  stays. In Font mode a style with its own glyphs (Italian) keeps them, and the others draw the new pictograms.
- **Out of scope:** corner symbols, new font glyphs, court emblems, the other six styles.
- **Acceptance:** the four shapes differ without color in each scale and both sets, WGL4 and printable ASCII only; the other
  styles draw the same cells as before; tests for the three styles in all three modes; pictures of the three styles at
  every card size are in the PR.

### P9-72 — README: Canfield and La Belle Lucie

- **Owner:** Large
- **Priority:** P3. Owner request 2026-12-22.
- **Depends on:** P8-05, P9-26
- **Files:** `README.md`, `AGENTS.md` (the number of games and families only)
- **Problem:** both games are playable, but the README names neither, and its numbers of games and families are the old ones.
- **Scope:** both games in the introduction, in the list of games, among the rule options and in the pictures; the numbers of games,
  families, rule options and achievements as the game has them now; what does not work in La Belle Lucie stays said.
- **Acceptance:** every number and every game name is checked against the code; the links and pictures exist.

### P9-73 — Player site: Canfield and La Belle Lucie

- **Owner:** Large
- **Priority:** P3. Owner request 2026-12-22.
- **Depends on:** P9-72
- **Files:** `docs/site/src/{index,features,gallery}.md` and the same pages of the eight translated languages, `docs/site/landing.js`, `docs/site/src/img/**` (new
  pictures, made by the project's own command), the list of picture scenes of that command
- **Problem:** the start page, the feature list and the gallery leave out both games in every language; their rules pages exist.
- **Scope:** the two games in the lists, the numbers and the gallery of the nine languages, with the words of each glossary in
  `docs/tech/glossaries/` and of the game's own texts; one picture of each game per picture language.
- **Out of scope:** the generated rules pages, new pages for languages without a full site, other outdated texts (name them in the report).
- **Acceptance:** `cargo xtask docs` passes; the nine languages list the same games and numbers; the pictures of the other
  games do not change.

### P9-74 — Ukrainian texts of La Belle Lucie are question marks

- **Owner:** Large
- **Priority:** P2. Found during P9-73.
- **Depends on:** P9-73
- **Files:** `locales/uk-UA/{board,help,menu,rules,settings}.toml`, the locale tests, `docs/site/src/uk/{rules,controls}.md`,
  `docs/site/src/uk/rules/belle_lucie.md`, `docs/site/src/img/uk/la-belle-lucie.svg`
- **Problem:** since P9-06 the Ukrainian texts about La Belle Lucie are rows of question marks, in the game and on the player site.
- **Scope:** the texts written anew from `en-US` with the words of the Ukrainian glossary; the pages and the picture that showed them; a
  test that no text of any locale contains a run of question marks.
- **Acceptance:** the board, Help and rules of La Belle Lucie read well in Ukrainian at 100×30; the new test fails on the old texts.

### P9-76 — The Polish guide window cuts the last letter of its footer

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-22, seen while P9-26 was checked.
- **Depends on:** P9-26
- **Files:** `crates/tui/src/widgets/guide/**`, `crates/tui/src/widgets/footer.rs`, `locales/pl-PL/board.toml`, tests
- **Problem:** in `pl-PL` the footer of the guide window needs 48 cells and has 47, so the last letter of `zamknij` is cut. It seems to
  come with line numbers of two digits, and to be older than P9-26; neither has been confirmed.
- **Scope:** reproduce it through `--dev-bridge` first and find the cause. Then the footer fits with the longest line numbers in every
  offered language, by a shorter text or a narrower part, not by a cut.
- **Acceptance:** a test of the guide footer with two-digit line numbers in every offered language at 100×30, which fails before the fix;
  no layout warning from the bridge.

### P9-77 — Side panels and the `Do:` row keep their texts whole

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-23; faults found by the layout linter of P9-51.
- **Depends on:** P9-51 (its rules find these faults, and it leaves a free cell between Help docked on the left and the two rows
  under the board)
- **Files:** a `crates/tui/src/screens/board/controls.rs`; b `crates/tui/src/widgets/{moves.rs,guide/**}` and the short forms in
  `locales/*/board.toml`; c `crates/tui/src/widgets/guide/**`, `crates/tui/src/layout/{chrome,scale,scale_table}.rs`,
  `docs/tech/architecture/tui.md` (when a size changes); tests
- **Problem:** at some sizes the texts beside the board are cut or run into a border. No rule of the game is hidden, but a player
  can lose the key of an action.
- **Scope:** three parts, in this order: a in its own pull request, b and c together, since both change how the guide spends its
  rows. Each one is first reproduced through `--dev-bridge` at the sizes named.
  - **a — the `Do:` row:** a full row touches the border of the panel on its right (Eight Off, interface M, 200×60; Spider 1 suit, XL,
    138×40; Spider 2 suits, S, 126×40). It keeps one free cell at its right end; an entry that then has no room is dropped by its
    priority, as today.
  - **b — interface size S:** the panels cut `pick up / drop`, `quick / waste` and the title `Possible moves (v: hide)`, which loses
    its key; at size M one reason is a cell too long (Pyramid Relaxed, 200×60). No key is ever cut: a title without room for its
    whole text shows the name and the key alone, a label or reason without room goes on in a second row or has a shorter text.
    The panels do not get wider, since the board needs the room.
  - **c — the guide above the possible moves:** in Spider 1 suit the guide loses its last row (XL, 138×40; S, 126×40 with Huge cards).
    The guide never drops its keys, so either it gets the row from the list below it, which can show fewer reasons, or a part that
    may be dropped goes first. No row is lost without a sign. The same fault shows in the `winnable` scenario at 130×40, where the
    guide wants 27 rows and has 25. The guide gives up, in this order, the parts it may drop, then the key rows whose every action
    the open possible moves list shows, then the second rows of its labels.
- **Known limit:** where every row of the possible moves is taken, a long label stays shortened, mostly the quick move from the
  waste: in 11 languages at S and 5 at M. Its key stays visible, and the test names these languages.
- **Out of scope:** new rules or exceptions of the linter; the footer of the guide window (P9-76); the title of docked Help,
  which is shortened on purpose where its button needs the room, with the full name one row below.
- **Acceptance:** for each part a test at the sizes named that fails before the fix, in every offered language where a text changes; the
  linter reports nothing for these scenes nor for the baseline scenarios at the four sizes; both glyph modes, Unicode and ASCII,
  are looked at; pictures before and after in the pull request.

### P9-78 — The last log lines that lose the cause of an error

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-23; the places P9-46 and P9-47 left out, since their cards did not name them.
- **Depends on:** P9-46, P9-47
- **Decision:** T-96
- **Files:** `crates/audio/src/player/worker.rs`, `crates/tui/src/app/{records,effects/settings}.rs`,
  `crates/tui/src/events/{achievements,counters}.rs`, `crates/tui/src/i18n/locale.rs`, `crates/tui/src/terminal.rs`,
  `crates/tui/src/theme/manifest.rs`, `src/{clipboard,console,logging,new_window}.rs`, `src/dev_bridge/images.rs`,
  `src/snapshot/file.rs`, tests
- **Problem:** sixteen log lines still write an error with `%`, so the log shows its top line and not the causes below it. The
  contract in `errors-logging.md` already says that every logged error keeps its whole chain.
- **Scope:** each of these lines passes the error as `error = &error as &dyn std::error::Error`. The level, the message and the other
  fields stay. A field that holds a text and not an error keeps `%`: `loss.message` in `loss.rs` and `detail` in `app/build.rs`.
  A chain that now becomes visible names no folder of the user.
- **Out of scope:** new log lines, levels, "once" rules, and any text the player sees.
- **Acceptance:** a search for `%error` and `error = %` in `src/` and `crates/` finds only the two texts named above; a test shows
  that the error itself, not its text, reaches the log for a failed write of the settings and a failed read of the personal bests.

### P9-79 — The game and its documents say what the test plan found

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-23; the differences between code and texts listed in "Open questions" of the
  [test plan](../tech/ui-test-plan.md#open-questions) (P9-01). Before the last translations are checked, since it changes English texts.
- **Depends on:** P9-01
- **Files:** `crates/tui/src/widgets/overlay/how_to_play/pages/data.rs`, `crates/tui/src/screens/main_menu/seed.rs`,
  `crates/tui/src/accessibility_tests.rs`, `locales/*/{rules,board}.toml`, `locales/ro-RO/menu.toml`,
  `docs/tech/ui-test-plan.md`, `docs/site/src/**` (only what `cargo xtask-art site-pages` writes), tests
- **Scope:**
  - **How to play, controls:** Canfield and the Scorpion family list the winnable check, as every game with a solver does. A test
    ties the list to the solver of the family, so a new solver cannot be forgotten.
  - **How to play, mouse note:** the Yukon page says that in Australian Patience a click on the stock draws; the page of La Belle
    Lucie says that a click on the redeal place deals the fans again. Both in the pattern of the present Scorpion note, in all
    languages that are offered; `zh-CN` and `ja-JP` get the English text, and P9-23 and P9-24 translate it.
  - **Seed field:** a click on the field gives it the focus back, also when a button has it.
  - **Accessibility test:** the list of refused moves also holds `no_redeals_left` and `merci_unavailable`, and the name of the test
    says that it runs in every offered language. Both texts must then start with the words of the other refusals and have at most 40
    characters, as the test asks; in 11 languages, English among them, they do not, so they are made shorter.
  - **Letters lost as `?`:** five texts that came with La Belle Lucie show question marks for letters: `board.error.merci_unavailable`
    in `pt-BR`, `sv-SE` and `tr-TR`, `board.error.no_redeals_left` in `ro-RO`, and the line of the game in `menu.toml` of `ro-RO`, which is
    also on the player site. They get their letters back, and a test refuses a `?` between two letters in any text of any language.
    P9-74 repaired the same fault in Ukrainian.
- **Out of scope:** a mouse button for the automatic card size (`0`) and for the export in the `Do:` row (P9-04); the new
  scenarios (P9-80).
- **Acceptance:** a test per point of the code that fails before the fix; the pages and the seed screen are looked at through
  `--dev-bridge` at 100×30 in English, Polish and the language with the longest new note; the points solved here leave the open
  questions of the test plan.

### P9-80 — Scenarios for the five families that have none

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-23. The baseline scenarios show the boards of Klondike, Spider, FreeCell, Pyramid and Yukon
  only.
- **Depends on:** P9-01, P9-79
- **Files:** `dev/scenarios/**`, `dev/scenarios/README.md`, `xtask/src/scenarios/**` (the extra size of two scenarios); the code of a screen only if a frame shows a fault there
- **Scope:** five parts, one new file in `dev/scenarios/` and one small commit each, in one pull request; the extra size
    of `klondike` and `spider` is a commit of its own before them.
  - **Form:** as `klondike.jsonl`, `pyramid.jsonl` and `yukon.jsonl`: a `start` without a size, the steps, named snapshots, `quit`, and
    a row in the table of the README. Every file has the frame `board` (the deal, seed 12345) and the frame `quick-options` (key `o`).
    The other frames are named below; each picture of a new rule set or position starts from its own `start`.
  - **Keys only:** the steps are `key` commands. The runner also runs these files at 80×24, where a key does nothing, but `play`
    and a `mouse` target are refused and would fail the run.
  - **Seeds:** a frame that needs a certain position says "seed to be found": the seed and the keys are looked for over
    `--dev-bridge` and then written into the scenario. No seed is guessed.
  - **Sizes:** the four sizes of the baseline run (80×24 shows only the size notice). 200×60 joins the baseline for two games only,
    `klondike` (the game played most) and `spider` (ten columns, the widest board), so that the wide side panels, which are drawn from
    180 columns (interface size M), and the largest cards beside them are checked at each run without a longer run for all the
    others. The runner in `xtask` gets the extra size for these two names; an explicit `--viewport` still replaces the whole list.
    The five new files run at 200×60 once by hand with `--viewport 200x60`. The README names both.
  - **a — Scorpion** (`scorpion.jsonl`: Scorpion, Wasp, Three Blind Mice). The family has the longest columns, because any face-up card
    moves with everything on it, and its three games differ in the deal and in the empty column.

    | Frame | Why |
    |---|---|
    | `board` (Scorpion) | four columns start with three face-down cards, which small cards show as one counted row; a stock without a waste |
    | `after-deal` (Scorpion, key `s`) | the three stock cards lie on the first three columns, and the stock place is empty for good |
    | `picked` (Scorpion, seed to be found) | a buried card is picked: the marks and the aura go around the whole group, and its targets are marked |
    | `long-column` (Scorpion, seed to be found) | a column of more than 13 cards: the steps shrink or a smaller card is taken, and the last card stays whole above the two rows |
    | `wasp-empty-column` (Wasp, seed to be found) | a card that is no king is picked and the empty column is a target, the one rule that is different from Scorpion |
    | `mice-board` (Three Blind Mice, seed 12345) | ten columns and two reserve places beside the four foundations, the widest board of the family, without a stock |
    | `mice-reserve` (Three Blind Mice, seed to be found) | a reserve card is picked, with its targets in the columns |

    Look closest at 100×30 (ten columns, long columns) and at 200×60 (the largest cards beside both panels).
  - **b — Golf** (`golf.jsonl`). There are no foundations: seven short columns, the stock and the waste, and every card goes to the waste.

    | Frame | Why |
    |---|---|
    | `board` | seven columns of five face-up cards, and a top row with the stock and the waste only |
    | `picked` (seed to be found) | the waste is the only target of a picked card, marked in the top row, far from the card |
    | `empty-column` (seed to be found) | a cleared column stays an empty place that takes no card |
    | `stock-empty` (sixteen times `s`, seed to be found) | the spent stock shows that no pass is left; the seed leaves a move, else the no moves dialog covers the board |

    `quick-options` keeps its waste key row here, although no card ever leaves the waste. Look closest at 100×30 and 160×50.
  - **c — TriPeaks** (`tripeaks.jsonl`). The only board of its layout: three peaks of overlapping cards with the stock and the waste under them.

    | Frame | Why |
    |---|---|
    | `board` | rows of 3, 6, 9 and 10 cards, only the last one face up; the ten cards of the last row touch each other and set the width |
    | `picked` (seed to be found) | a free card between two neighbors is picked: its aura has no free cell at the sides, and the target is the waste under the peaks |
    | `opened` (seed to be found) | two neighbors of the last row are gone: the card they covered is face up, and the free table shows between the peaks |
    | `stock-empty` (23 times `s`, seed to be found) | the spent stock in the row under the peaks; the seed leaves a move, as in Golf |

    Look closest at 100×30 (the four rows, the row under them and the two rows of the controls strip share 30 rows) and at 200×60.
  - **d — Canfield** (`canfield.jsonl`). The fullest top row: the stock, a fanned waste, the reserve and four foundations over four columns.

    | Frame | Why |
    |---|---|
    | `board` | the reserve with its count, one foundation filled, and the base rank in the three empty ones |
    | `waste` (key `s`) | three waste cards side by side between the stock and the reserve: no card may touch or hide the next pile |
    | `picked` (seed to be found) | a whole column is picked, since by default no part of it moves, and the columns that take it are marked |
    | `turned-over` (twelve times `s`, seed to be found) | the empty stock shows that the waste can be turned back; the seed leaves this state without a dialog |
    | `reserve-empty` (seed to be found) | the reserve is an empty place without a count, and an empty column waits for a card |

    Look closest at 100×30, where the top row is the tightest, and at 160×50 with both panels.
  - **e — La Belle Lucie** (`belle_lucie.jsonl`). The only board of sideways fans, the only one with a redeal place, and the only game
    without a solver.

    | Frame | Why |
    |---|---|
    | `board` | eighteen fans in three rows of six, and the redeal place with its key and the count 2 |
    | `picked` (seed to be found) | the top card of a fan is picked, with a fan and a foundation as targets; the covered cards keep their rank and suit |
    | `long-fan` (seed to be found) | a fan of more than three cards: its row moves closer together and no fan covers the next one |
    | `no-redeals` (seed 42, twice `D`) | the redeal place shows that none is left, not by color alone |
    | `merci` (seed 42, rule option `belle_lucie_merci`, twice `D`) | the redeal place has the badge of the free extraction |

    In `quick-options` the row of the winnable check says that this game has none. Seed 42 is used by the tests of this board
    (`crates/tui/src/screens/board/tests/belle_lucie.rs`). Look closest at 100×30, where all eighteen fans have to fit, and at 200×60.
- **Out of scope:** new linter rules or exceptions, a new default size for all scenarios, and scenarios of other screens.
- **Acceptance:** for each part `cargo xtask-art scenarios --strict <name>` ends without an error or a finding of the layout linter, at the
  four sizes and with `--viewport 200x60`; a test shows that only `klondike` and `spider` run at 200×60 by default, and both are clean
  there; every picture is looked at, and the pull request shows one of each part. A fault of a screen is
  fixed in its own commit with a test, or reported when the fix is larger than this card.

## The five translated languages, offered now (2026-12-19)

### P9-64 — Czech, Swedish, Turkish, Indonesian and Romanian are offered now

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-19.
- **Depends on:** P9-18 to P9-22
- **Decision:** T-104
- **Files:** `locales/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO}/*.toml`, `docs/tech/glossaries/{cs-CZ,sv-SE,tr-TR,id-ID,ro-RO}.md`,
  `crates/tui/src/screens/settings/tests/list_stays.rs`, `crates/tui/src/glyphs/**` (the WGL4 tests), tests
- **Scope:** the five languages have every key since phase 8, but `complete = false` hides them. Bring each up to the
  English texts of today, found with `git diff` of `locales/en-US` from the commit that its glossary names, in the words of
  that glossary, move the glossary's commit to today, and set `complete = true`. Fix the two tests that the P9-29 card
  names: the preview test derives its expectation from the widths instead of a list of locales, and the WGL4 tests accept
  ș and ț for `ro-RO` (the classic Windows console then shows the font warning). One commit per language on one branch.
- **Acceptance:** as P9-18 for each of the five; the five are offered in the main menu and in Settings, Language; P9-29
  then adds only the texts that come later.

## Winter holidays (2026-12-19)

Owner request 2026-12-19, decision T-104: a holiday look and holiday music that a player chooses, none of them on by
default. Two themes, Snowy Holidays (light) and Fireworks Eve (dark), a card back with snowmen, and a music genre "Winter
holidays" of eight public-domain carols in arrangements of this project. There is no switch that turns them all on at
once: each is an ordinary choice in Settings.

### P9-65 — Music genre "Winter holidays", off by default

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-19.
- **Depends on:** —
- **Decision:** T-104
- **Files:** `crates/mst/src/{rules/tags.rs,problems.rs}`, `crates/tui/src/audio/genres.rs`,
  `crates/tui/src/screens/settings/{sound_rows,tab_fields}.rs`, `src/audio/{genre_pieces,sample}.rs`, `locales/*/audio.toml`,
  `docs/tech/{mst,sound}.md`, `assets/audio/README.md`, tests
- **Scope:** a fifth genre, tag `holiday`, id `holiday`, label key `audio.genre.holiday` ("Winter holidays" in English, in
  every locale). Unlike the other four it is off by default and in a save that does not name it; turning it on works like
  any genre, and "at least one genre stays on" still holds. The build check that every genre has an in-game piece keeps
  holding, so this card lands together with the first holiday piece of P9-66 or after it.
- **Acceptance:** a save without the field loads with the holiday genre off; the Sound tab shows and toggles the row; a
  sheet tagged `holiday` passes `mst check`; the playlist never plays a holiday piece while the genre is off.

### P9-66 — Eight carols for the holiday genre

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-19.
- **Depends on:** P9-65 (the tag; both may share one branch)
- **Decision:** T-104
- **Files:** `assets/audio/music/holiday_{1..8}.{mst,mid}`, `assets/audio/manifest.toml`
- **Scope:** an arrangement of this project for each public-domain carol, tags `in-game`, `holiday`:
  1. "Wśród nocnej ciszy" (Polish, traditional)
  2. "O Tannenbaum" (German folk tune)
  3. "Stille Nacht" (Franz Xaver Gruber, 1818)
  4. "Cantique de Noël" (Adolphe Adam, 1847)
  5. "Jingle Bells" (James Lord Pierpont, 1857)
  6. "Up on the Housetop" (Benjamin Hanby, 1864)
  7. "Tu scendi dalle stelle" (Alfonso Maria de' Liguori, 1754)
  8. "Los peces en el río" (Spanish, traditional)

  The title is the carol's own; the `description` names the carol, its origin and the mood of the arrangement. Only the
  melody is taken, from the old public-domain tune; the harmony, bass, drums and form are written here, never copied from
  a modern arrangement, and no lyrics appear. The form follows the carol instead of the fixed form of "Every piece":
  intro, the tune, a variation, the tune, outro; 60-120 s; at least 4 instruments at once outside the intro and outro.
  The other rules of "Every piece" (`phase-07.md`) hold.
- **Acceptance:** `mst check` and the piece tests pass; each sheet is reviewed before it is built; WAV files in both styles
  for the owner; the PR states the size change and lists the origin of every melody.

### P9-67 — Holiday themes: Snowy Holidays and Fireworks Eve

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-19.
- **Depends on:** O-189
- **Decision:** T-104
- **Files:** `assets/themes/{snowy_holidays,fireworks_eve}.toml` (new), `crates/tui/src/theme/**` (the list of the themes,
  if it needs an entry; tests), `locales/*/settings.toml` (the theme names), `docs/tech/architecture/ui-inventory.md` (the list of the
  themes)
- **Scope:** two original themes of this project. **Snowy Holidays**, light: a snowy, cool white-blue table, cards
  readable on it, holly red and pine green as accents, warm gold for focus. **Fireworks Eve**, dark: a midnight-blue
  table, gold, crimson and emerald sparks as accents. Each maps every token, including the card faces, the aura, the
  16-color fallback and the four-colour deck, like P9-07. Colour is never the only carrier of information.
- **Acceptance:** both themes selectable and remembered; the contrast tests of all three depths pass, with every
  colour-vision mode and low vision, and any 16-color pair that cannot pass is in the exception list of O-189 with its
  reason; pictures of the board in both themes in the PR; the names in every offered locale.

### P9-68 — Card back: snowmen

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-19.
- **Depends on:** —
- **Decision:** T-104
- **Files:** `assets/cards/backs/snowman/**` (new: `style.toml`, `glyphs/*.svg`), `assets/cards/codepoints.toml`, the
  generated card font and its build inputs, `locales/*/settings.toml` (the style name), tests
- **Scope:** a third card back, like `ornament` (M-24): in Font mode a tile of small snowmen with falling snow and a
  centre mosaic of one larger snowman; in Unicode and ASCII modes a snowfall pattern made of characters the glyph tests
  allow. It uses the back tokens of the theme, so it fits every theme, not only the holiday ones. Not the default back.
- **Acceptance:** the back is selectable and remembered in all three glyph modes; the glyph and font tests pass; pictures
  of a board with the new back in Font and Unicode mode in the PR; the name in every offered locale.

### P9-82 — Two winter wins: Fireworks Eve and Eve of Yule

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-23; moved from phase 10, where it was O-209.
- **Depends on:** P9-56
- **Decision:** T-104, T-109
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/settings/**`,
  `crates/tui/src/screens/settings/**`, `crates/mst/src/rules/tags.rs`, `src/audio/**`, `assets/audio/win/**`,
  `assets/audio/manifest.toml`, `locales/*/{common,settings}.toml`, `docs/tech/architecture/**`, tests
- **Scope:**
  - **a — The choice:** Win celebration gets the value "Winter holidays", which draws one of the two. Random includes them only while the music
    genre "Winter holidays" is on, so nobody meets them unasked (T-104).
  - **b — Fireworks Eve:** the last seconds before midnight on a clock over a town in snow, then the fireworks. Every win already ends with
    fireworks, so the clock and the town are what makes this one different. Its win piece plays "Auld Lang Syne" (Scottish, traditional).
  - **c — Eve of Yule:** a fireplace with a burning log, stockings and snow behind the window. The fire moves, and the fireworks are seen through
    the window. Its win piece is original.
  - Each win piece lasts 8 to 15 seconds under the rules of the other win pieces; for the melody of b the rules of P9-66 hold: only the old tune in
    the public domain, its origin checked and named in the PR, everything else written here.
  - Each has its caption and its frames in Unicode (WGL4) and ASCII of the same width, with colours from theme tokens only. The animation
    lasts at most 4 seconds; with reduced motion the last frame stands at once.
  - The owner sees a sketch of the frames before the pieces are written.
- **Acceptance:** snapshots of both in Unicode and ASCII; tests for the choice, for Random with the genre on and off and for reduced motion; an
  old save keeps its celebration; the player window lists both pieces; a click or a key skips the animation as before; the texts are in
  every offered locale.

### P9-83 — Holiday music in the main menu, drawn by genre

- **Owner:** Small (a), Medium (b)
- **Priority:** P2. Owner request 2026-12-23; moved from phase 10, where it was parts a and f of O-208.
- **Depends on:** P9-66
- **Decision:** T-104, T-109
- **Files:** a: `crates/audio/src/**`, `crates/mst/src/rules/tags.rs`, `src/audio/**`, `docs/tech/architecture/audio.md`,
  `assets/audio/README.md`, tests; b: `assets/audio/music/menu_{2,3}.{mst,mid}`, `assets/audio/manifest.toml`
- **Problem:** the main menu has one piece, "First Deal", which plays again and again, whatever genres the player likes.
- **Scope:**
  - **a — The draw:** a menu piece may have a genre next to its tag `main-menu`. The menu draws from the pieces whose genre is switched on
    in the settings; "First Deal" has no genre and is always in the draw. The piece is drawn when the menu opens and again at its end, never
    the same one twice in a row when there is another. A genre switched off while its piece plays in the menu acts as it does in the
    game. The player window shows the genre and "Main menu".
  - **b — Two pieces** with the genre "Winter holidays", chosen by the owner:
    1. "Przybieżeli do Betlejem pasterze" (Polish, traditional)
    2. "Deck the Halls", with the melody of the Welsh "Nos Galan" (traditional)

    The rules of P9-66 for melodies in the public domain hold: the origin of each is checked and named in the PR before the piece is
    written, only the old tune is taken, and no lyrics appear. A piece may be calmer than one for the game: it stands behind reading and
    choosing.
  - One pull request per part, a before b.
- **Acceptance:** a: tests with every genre off but one, with a genre switched off meanwhile, and that a holiday piece never plays while its genre is
  off; the check that every genre has an in-game piece does not count a menu piece. b: `mst check` passes; each sheet is reviewed
  before it is built; WAV files in both timbres for the owner; the PR states the size change.

## Technical documents in order (2026-12-22)

Owner request 2026-12-22, decision T-106: `docs/tech/` keeps only what is true today. Glossaries cover every offered
language with the same rows, the architecture becomes a folder that starts with a view from above, reviews that an open
card still needs get a folder of their own, and everything else that no longer holds is deleted; git keeps the history.

### P9-69 — Technical documents: glossaries, architecture folder, reviews, clean-up

- **Owner:** Medium (the orchestrator writes it; translations of glossary rows by a small model, one task per language)
- **Priority:** P2. Owner request 2026-12-22.
- **Depends on:** —
- **Decision:** T-106
- **Files:** `docs/tech/**`, `docs/task_list/**` (links and this card), `AGENTS.md` (the reading list), `README.md`,
  `docs/wiki/**`, `assets/audio/README.md` and `dev/mcp-server/README.md` (links only), `crates/mst/src/rules.rs` (the path in a doc comment)
- **Scope:** four parts, one pull request each, in this order:
  - **a — glossaries:** the files are named like the folders in `locales/` (`de-DE`, `fr-FR`, `it-IT`), the Polish
    glossary moves to `glossaries/pl-PL.md`, and every glossary of an offered language has the rows of the newest ones
    (`sv-SE`, `id-ID`), with the words read from that language's `locales/` files, not invented; a word that differs
    between files is listed under Notes, not silently chosen. `ja-JP` and `zh-CN` get theirs with P9-23 and P9-24.
  - **b — reviews:** a review, spike or acceptance report that an open card names moves to `docs/tech/reviews/`; one
    that no open card needs is deleted. Links to deleted files are removed, and links that already lead nowhere are fixed.
  - **c — architecture:** `architecture.md` becomes `docs/tech/architecture/`: a `README.md` with the view from above
    (packages, direction of dependencies, the flow of data, in Mermaid diagrams), then one file per contract area. Sound
    gets `audio.md`: the way from `.mst` text through MIDI and the synthesizer to the device, with diagrams, and the
    still valid design of `sound.md`; `mst.md`, `game-rules.md`, `ui-inventory.md`, `dev-bridge.md` and `snapshot.md`
    move in beside it. `engine.md` and `tui.md` turn their topics into headings with a linked table of contents. The
    phase files get two-digit numbers (`phase-00.md` to `phase-10.md`), so that they sort in order (owner, 2026-12-22).
    Every link and the reading list of `AGENTS.md` follow; no contract changes its meaning.
  - **d — the rest:** `docs/tech/README.md` lists what is where; the requirements of `master_prompt.md` that still hold
    go into the architecture overview and the file is deleted; the parts of `release-files.md` that still hold go into
    `workflow.md`. `decisions.md`, `workflow.md` and `curated-seeds.md` keep their paths, which code and CI read.
- **Acceptance:** `cargo xtask docs` passes after each part; no file in `docs/tech/` describes a state that is no longer
  true; each glossary row matches the locale files; every diagram renders on GitHub; `docs/tech/` has no loose review.

## Polish, review and release

### P8-01 — Fixes and visual polish

- **Owner:** Medium
- **Depends on:** U-03
- **Files:** as required by the U-03 findings
- **Scope:** fix the matrix findings, each with a reproducing test where possible. Then a visual
  pass against the product priorities: readability of board and cards, consistent borders and
  spacing, hierarchy of header and footer, visibility of focus, the look at 100 × 30 and on a large window.
- **Acceptance:** every U-03 finding closed or documented as a known limitation in the player FAQ;
  `cargo xtask check` passes.
- **Out of scope:** new features.

### P9-75 — The last refresh of the pictures and documents

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-22: a condition of the phase gate and of the last update of the documents.
- **Depends on:** P8-01, P9-02, P9-04 (their fixes can change what the game shows), P9-25, P9-74, P9-76, P9-77, P9-81, P9-82, and every other card of this phase that changes what the game shows
- **Files:** `docs/site/src/img/**`, `docs/site/src/**` (the pages with pictures, the generated pages, lists and numbers), `README.md`,
  `docs/wiki/**`, `xtask/src/screenshots/**` (only when a scene is missing)
- **Problem:** the pictures of the player site are made by hand with a command, and nothing fails when they grow old. On 2026-12-22 all 225
  of them differed from what the game draws.
- **Scope:** it runs as one of the last cards, when nothing that is still planned changes the look of the game.
  - All pictures and animations made again in one run of `cargo xtask-art screenshots`, for every language of the site, and the
    pages of `cargo xtask-art site-pages`. Folders for languages without a site are not committed.
  - Every picture looked at: no cut text, no question marks, the right language.
  - The animations of auto-finish and of a win ended with the message "Saving to the database failed", so they were taken
    off the site (owner, 2026-12-23). The scenes in `xtask/src/screenshots/motion.rs` give the program a working store, and
    both animations return to `gallery.md` in every language.
  - Each language that has its own pictures now names their folder in `docs/site/languages.json`.
  - README, site and wiki read against the game: games, families, themes (the site says seven, the game has eleven), card faces,
    rule options, achievements, keys, version.
- **Out of scope:** changes of the game. A fault found in a picture gets its own card, and the pictures are made again after it.
- **Acceptance:** a second run of both commands changes no file; `cargo xtask docs` passes; the report names the commit the pictures were
  made from. If a later fix changes what the game shows, this card opens again before F-03.

### P9-84 — The site can be found: structured data, sitemap, previews

- **Owner:** Small + User
- **Priority:** P1. Owner request 2026-12-26: it was meant for this phase.
- **Depends on:** P8-25; before P8-03
- **Files:** `docs/site/builder/**`, `docs/site/build.js`, `docs/site/site.test.js`, `docs/site/check-links.js`, `docs/site/text/*.json`,
  `docs/site/src/img/**` (the preview picture), `xtask/src/screenshots/**` (only to make that picture)
- **Problem:** the site at `https://beoarcha.github.io/oXyFlow.Solitaire/` has a title, a description and `hreflang` links in sixteen languages, and nothing more
  (checked on the live site, 2026-12-26). There is no structured data (JSON-LD), no `sitemap.xml`, no canonical address on the pages, no `x-default`, and no
  preview for shared links. Every page of a language has the same description, so a search cannot tell Klondike from the download page.
- **Scope:**
  - **a. Addresses.** Every page names its canonical address, the one that its `hreflang` links use; the start page is the folder, not `index.html`, also in
    the links of the site. `x-default` is the English page. `sitemap.xml` lists every page of every language with its twins. The page for a missing address is
    `noindex` and is not in the sitemap.
  - **b. JSON-LD.** Start page and download page: `SoftwareApplication` together with `VideoGame`, with name, description, `GameApplication`, the three systems, version
    and download address from the release, price 0, language, license, source code, picture. Pages below the start page: `BreadcrumbList`. All values come from the
    release, `metadata.toml` and the texts, never typed twice.
  - **c. Descriptions.** Each page gets its own, made from its first paragraph, so no new text has to be translated.
  - **d. Previews.** `og:` and `twitter:` tags on every page, and one picture of 1200 × 630 as PNG, because previews do not show SVG. It is drawn from the vector scenes
    in the picture run of P9-75, and the tags for the picture come with it.
  - **e. Google's proof of ownership.** The tag `google-site-verification` on the English start page and nowhere else, from one constant. The owner gave the value on
    2026-12-26; it stays for as long as Search Console is used.
- **Not possible or not done:** no invented rating. Google shows the box for an application only with a rating or a review, so without one the JSON-LD only describes the game.
  Google takes a site name from the root of a domain only, and this site is in a folder. `robots.txt` would count only at the root of `beoarcha.github.io`, which this
  repository does not own; without it everything may be read, so none is needed.
- **Owner, in Google Search Console:** see "What to give to Google" below.
- **Acceptance:** tests over the built site, for every language: one canonical address on each page and it exists; the `hreflang` links are mutual; the sitemap holds
  exactly the pages that may be found; the JSON-LD parses and its version is that of the release; no two pages of a language share a description. The
  Schema Markup Validator and Google's Rich Results Test show no syntax error on the start page, and a missing rating is the only thing the latter may name.

**What to give to Google**

1. In Search Console add a property of the kind "URL prefix": `https://beoarcha.github.io/oXyFlow.Solitaire/`. The kind "Domain" needs a DNS record of github.io and cannot be used.
2. Choose "HTML tag" (done, 2026-12-26). When the site is online with the tag, press "Verify".
3. Under "Sitemaps" send `sitemap.xml`.
4. Under "URL inspection" ask for indexing of the English start page, the Polish one and the download page. The sitemap brings the rest.
5. After one to two weeks look at "Pages" and at the languages in "Performance".

### P8-02 — Final review

- **Owner:** Medium
- **Depends on:** P8-01, P9-75
- **Files:** fixes across the repository
- **Scope:** review the whole project against the requirements in `docs/tech/architecture/README.md` and `decisions.md`: architecture
  boundaries, error handling and logging (one log at the boundary, `source` kept), justification of
  every exception (`#[allow]`, `unsafe`, `lint-exceptions.toml`), comments, naming, needless
  abstractions and dependencies, accessibility rules, test coverage of MVP requirements. Every
  finding names a rule and a location; style preferences are not findings.
- **Widened by the owner, 2026-12-26:** the look, the comfort and the clarity of the settings are reviewed by two models in English, and so is the comfort of the rest of the
  game. In this card: the settings rebuilt with seven tabs and Popular in the middle; all defaults in one place; the full-screen fault after a change
  of size; a panic message that can be read; the faults that the comfort reviews confirmed, such as a saved game given up without a question. The rest
  is in phase 10 (O-213 to O-264).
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
- **Verdict (2026-12-26): go**, for `main` at `4d938116`. The owner decides when to publish.
  - The report of P8-02 (`docs/tech/reviews/final-review-0.8.md`) names no blocker, and its solver part passes: the worst pair of searches takes 31.64 of 32 MiB, the slowest
    deal 2.9 s.
  - U-03: Windows and Linux tried by the owner without remarks; macOS, SSH and PuTTY not tried, a known limitation.
  - The first rehearsal of the release found a fault in the check of the Linux packages (O-284). The second one, run 51978374906 for 0.8.163, built every file and passed every check
    of a package on Windows, Linux and macOS.
  - The rehearsal leaves out the full check. The release runs it on the three systems before it publishes, and stops when one of them fails or gets no machine. GitHub was short
    of macOS machines on that day; then the job is run again.

### P8-03 — Stable 0.8 release that ends the phase

- **Owner:** Small + User
- **Depends on:** F-03, P7-02, P8-25, P9-25, P9-82, P9-83, P9-84
- **Decision:** T-111
- **Files:** `metadata.toml`, `Cargo.toml`, `Cargo.lock` (after the release)
- **Scope:** the steps of `docs/tech/workflow.md` for a stable release. `metadata.toml` reads `0.8.0` already, so the version released is the
  current `0.8.<patch>` (patch = merges since then). User: wait for `main.yml` to promote to `release` and run `release.yml` by hand with
  `stable: true`; it also puts the new player site online. Then follow the Windows steps of the download page on a real computer, from
  the click to the first game.
  After the release a pull request sets `metadata.toml` to `0.9.0`, and phase 10 starts.
- **Acceptance:** tag `v0.8.<patch>` (stable); a GitHub Release with binaries for Windows, Linux and macOS and the
  card fonts; the new site is online in sixteen languages and its buttons download the files of this release; `cargo xtask version` then
  prints 0.9.
- **Result (2026-12-26):** `v0.8.164`, 14 files; all sums and attestations are right and the portable Windows archive starts. GitHub had no macOS machine several times, so the
  job was run again; the deployment of the site failed once at GitHub Pages and was done with `site.yml`. All 16 download pages name 0.8.164 and their files are there.

### O-283 — Down on the last card takes the whole run again

- **Owner:** Small
- **Priority:** P1. Owner report 2026-12-26; before the release.
- **Depends on:** —
- **Decision:** T-115
- **Files:** `crates/tui/src/screens/board/commands.rs`, `crates/tui/src/screens/board/tests/**`, `docs/tech/architecture/tui.md`
- **Problem:** a comfort audit took this behaviour for a fault and removed it (#899). It is wanted: it is the quickest way to pick up a run.
- **Acceptance:** the older tests are back, and one more goes through every game dealt with open columns.

### O-284 — The check of the Linux packages finds the Sound tab by itself

- **Owner:** Small
- **Priority:** P1. Found by the dry run of the release, 2026-12-26; before the release.
- **Depends on:** —
- **Files:** `build/test-linux-package.sh`
- **Problem:** the script went a fixed number of tabs to the right to read that there is no sound device. The new settings have seven tabs, so it stopped at System and all
  twelve package checks failed, although the packages were good.
- **Scope:** it goes from tab to tab until the message is seen.
- **Acceptance:** the script passes on a built package; a new dry run of the release is green.

## QA findings (2026-12-09)

Decision T-75. Findings of the QA before 0.7 that belong to cards of this phase:

- P9-03 (locale fit): smaller cut labels at 130 × 40 in es, fr, pt-BR, pl, uk, it and in the German moves window
  (QA-R6-03 to -09). Cap or wrap the Guide's key column (`screens/board/guide_view.rs`) and add a fit test per language for
  `board.guide.*` and `board.moves.*`.
- P9-04 (accessibility): 256 colors in Dark, preview label 3.91:1, empty pile 2.84:1, selected border 2.85:1 (QA-R5-03);
  empty-pile letters 3.52:1 in Dark truecolor (QA-R2-03); marks with little headroom, 3.11 to 3.44:1, and the Dracula error
  text 4.54:1 (QA-R5-08).
- P8-01 (polish): the focus aura's bottom row is cut on the last body row (QA-R2-01); empty rows under the menu after the
  banner, the language picker's cue only on the flag, the seed prompt spells out 18446744073709551615 (QA-R1-10 to -12). Found in P9-31
  (2026-12-23): under the open player window the Settings footer still offers "Tab: tab" and "Enter Open", which do something else there.
- P8-25 (player site): `lang="en"` on every page and the mdBook buttons in English (QA-R7-02, -03); link contrast on the
  dark mdBook themes (QA-R7-04); previous and next cross languages (QA-R7-06); title, description, `hreflang`,
  `aria-current` and the English flag (QA-R7-17 to -21).
