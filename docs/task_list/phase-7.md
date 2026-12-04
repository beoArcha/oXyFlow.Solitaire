# Phase 7 (0.7) — Hungarian cards and Scorpion

Goal: the third new card style after phase 4 (Hungarian suits) and the next new games (Scorpion and Wasp); alongside, the solver,
hint and interface cards moved from phase 6. Version 0.7.x.

Exit criteria:

- P7-04 and P7-05 are DONE, each with its rules confirmed by Opus and its names checked against a cited source;
- the screenshot renderer and batch runner P7-06 to P7-09 are DONE (decision T-43);
- the layout linter P8-06 is DONE (decision T-44).

The cards moved from phase 6 (see "Moved from phase 6") are not exit criteria.

Order of work: the card style, then the game.

### P7-04 — Card style: Hungarian suits (Unicode)

- **Owner:** Small
- **Depends on:** P6-04
- **Files:** `assets/cards/fronts/hungarian/style.toml` (new), `locales/*/cards.toml` (the style name key)
- **Shared files:** `locales/en-US/cards.toml`, `locales/pl-PL/cards.toml`
- **Scope:**
  - The fourth new card style: the Hungarian suits Makk, Tök, Zöld and Piros, drawn with Unicode symbols. The suit names
    and the court labels (Alsó, Felső, Király) are taken from a cited source named in the PR; the card does not rely on
    memory.
  - The same rules as P4-08 (symbol coverage, ASCII letters, colour tokens, no font glyphs needed).
- **Acceptance:** the same tests as P4-08 for this style; the cited source for every name is in the PR description; both
  locales carry the style name.

### P7-05 — Games: Scorpion and Wasp

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Depends on:** P6-05
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/scorpion/**` (new), `crates/core/src/game.rs`
  (`Variant::Scorpion(ScorpionRules)`) and every `match` on `Variant` the compiler points at,
  `crates/tui/src/screens/game_select/catalog.rs` (a new family), `crates/tui/src/layout/**` (seven columns, the stock
  and four foundations), `locales/*/{common,menu,rules}.toml`, `docs/wiki/rules/scorpion.md` (new),
  `docs/tech/architecture.md` (the games list), tests
- **Rules sources:** [Scorpion](https://en.wikipedia.org/wiki/Scorpion_(solitaire)) (with Wasp), PySolFC
  [Scorpion](https://pysolfc.sourceforge.io/doc/rules/scorpion.html) and [Wasp](https://pysolfc.sourceforge.io/doc/rules/wasp.html).
- **Rules:**
  - **Deal:** one deck, seven columns of seven cards. The first four columns have three face-down cards under four
    face-up ones, the other three columns are all face up. Three cards stay in the stock.
  - **Moves:** columns are built down in suit. Any face-up card may be moved together with all the cards on top of it,
    in any order; only the bottom card of the group has to fit. Nothing goes onto an ace. An exposed face-down card
    turns over.
  - **Empty column:** Scorpion takes only a king or a group with a king at the bottom; Wasp takes any card or group.
    This is the only difference between the two.
  - **Stock:** one deal of the three cards, face up, onto the first three columns. It is allowed at any time, also with
    an empty column (Wikipedia deals only when no move is left; PySolFC leaves the moment to the player, and so do we).
  - **Foundations:** a complete run of one suit from king to ace at the end of a column goes to a foundation by itself,
    as in Spider. No other move to or from a foundation.
  - **Win:** four runs on the foundations.
- **Scope:** one engine module with a rules parameter, not a copy per game, ready for the third member (P7-57); the menu
  family, the rules tab and the rules page. A solver is out of this card: everything that needs one (winnable search,
  curated seeds, the check of a deal) is off for the family, with the note the interface already uses for rule options.
- **Acceptance:** engine tests on scripted deals (legal and illegal moves, a group out of order, the face-down cards, the
  empty column in both games, the stock deal onto an empty column and one that completes a run, the foundations); the
  same seed gives the same deal; the variant is stored and read back; layout without overflow at 100 × 30, 130 × 40 and
  200 × 60; menu entry and rules tab in every offered locale.

### P7-57 — Game: Three Blind Mice

- **Owner:** Medium
- **Priority:** P2. Owner choice 2026-12-04 (decision T-63). Not an exit criterion of the phase.
- **Depends on:** P7-05
- **Files:** as P7-05
- **Rules sources:** [Scorpion, section Variants](https://en.wikipedia.org/wiki/Scorpion_(solitaire)), PySolFC
  [Three Blind Mice](https://pysolfc.sourceforge.io/doc/rules/threeblindmice.html).
- **Rules:** as Scorpion (a king only on an empty column), except:
  - **Deal:** ten columns of five cards. The last three columns have three face-down cards under two face-up ones, the
    other seven are all face up.
  - **Reserve:** the two cards that remain lie face up in two reserve places. Each may be played onto a column that takes
    it at any time. Nothing may be put into a reserve place.
  - There is no stock.
- **Scope:** a third value of `ScorpionRules`; the reserve is shown as `PileRef::Cell`, which accepts no card here; the
  layout with ten columns, two reserve places and four foundations.
- **Acceptance:** as P7-05, with tests that a reserve card can be played and that a reserve place refuses every card.

### P7-10 — FreeCell family: Baker's Game and a choice of 1 to 4 cells

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Priority:** P2. Owner request 2026-11-26 (the FreeCell family has a single game).
- **Depends on:** P6-05 (the pattern of a new variant), P6-12
- **Refactor:** runs after O-136 and O-137.
- **Files:** `crates/core/src/games/freecell/**` (the rules parameter), `crates/core/src/solver/freecell/**`, the
  variant list of `oxysol-core`, `crates/tui/src/screens/game_select/catalog.rs`,
  `crates/tui/src/screens/settings/{options,game_option_rows,descriptions}.rs`,
  `crates/tui/src/screens/board/header.rs`, `locales/*/{common,menu,rules,settings,board}.toml`,
  `docs/wiki/rules/freecell.md`, `docs/tech/architecture.md` (the games list), tests
- **Rules sources:** [Baker's Game](https://en.wikipedia.org/wiki/Baker%27s_Game), PySolFC [Baker's Game](https://pysolfc.sourceforge.io/doc/rules/bakersgame.html).
- **Rules:**
  - **Baker's Game:** the deal, cells, foundations and win of FreeCell; columns are built down **in the same suit**. An
    empty column takes any card or run, as in FreeCell.
  - **Cells:** FreeCell and Baker's Game are played with 1, 2, 3 or 4 cells, 4 by default.
  - **Run limit:** as today, (free cells + 1) × 2^(empty columns), an empty target column not counted.
- **Scope:**
  - One rules parameter of the FreeCell engine and solver, not a copy.
  - The cell count is a field of `GameOptions` (T-53) with its Settings row, the board header and the history column,
    like the P6-06 options; no separate per-variant mechanism.
  - Rules tab, menu entry under the FreeCell family, curated seeds (P5-06) for the default cell count, and the solver
    table for seeds 0-49 per variant and cell count in the PR.
- **Acceptance:** engine tests for same-suit building and for each cell count (including the run limit); the same seed
  gives the same deal; the solver verdicts for seeds 0-49 recorded in T-29 (for comparison: Wikipedia quotes 74.3 %
  winnable of 10 million Baker's Game deals with four cells); menu and rules in every offered locale.

### P7-11 — FreeCell family: Eight Off and Seahaven Towers

- **Owner:** Medium
- **Status:** rules confirmed 2026-12-04 (decision T-63)
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** P7-10
- **Refactor:** runs after O-136 and O-137.
- **Files:** as P7-10, plus `crates/tui/src/layout/columns.rs` (eight cells or ten columns), tests
- **Rules sources:** [Eight Off](https://en.wikipedia.org/wiki/Eight_Off), [Seahaven Towers](https://en.wikipedia.org/wiki/Seahaven_Towers), PySolFC
  [Eight Off](https://pysolfc.sourceforge.io/doc/rules/eightoff.html) and [Seahaven Towers](https://pysolfc.sourceforge.io/doc/rules/seahaventowers.html).
- **Rules:**
  - **Eight Off:** eight columns of six cards, all face up; eight cells, of which the first four start filled.
  - **Seahaven Towers:** ten columns of five cards, all face up; four cells, of which the two in the middle start filled.
  - **Both:** columns are built down in suit; an empty column takes only a king or a run that starts with a king; the
    foundations and the win are those of FreeCell.
  - **Run limit:** free cells + 1. Empty columns do not raise it, because only a king may be put there; the FreeCell
    formula would allow moves that cannot be made card by card.
- **Scope:** both on the FreeCell engine with its rules parameters (cells, columns, the starting cells, the empty-column
  rule, the run limit); the cell count option of P7-10 does not apply to them; layout of the extra cells or columns at
  100 × 30 and wider.
- **Acceptance:** engine tests for each rule above, the run limit with an empty column included; deals by seed; layout
  without overflow at 100 × 30, 130 × 40 and 200 × 60; solver table for seeds 0-49; menu and rules in every offered
  locale.

### P7-12 — TriPeaks: an option without the King–Ace wrap

- **Owner:** Small
- **Status:** scope confirmed 2026-12-04 (decision T-63: Four Peaks is dropped)
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** P6-05
- **Files:** `crates/core/src/game.rs` (`GameOptions`), `crates/core/src/games/tripeaks/**`,
  `crates/tui/src/screens/settings/{options,game_option_rows,descriptions}.rs`,
  `crates/tui/src/screens/board/header.rs`, `crates/tui/src/widgets/overlay/how_to_play/**`,
  `locales/*/{settings,board,rules}.toml`, `docs/wiki/rules/tripeaks.md`, `docs/tech/architecture.md`, tests
- **Scope:** an option of TriPeaks where a king and an ace are not adjacent, which is harder; the default stays as today
  (they are adjacent). It is a field of `GameOptions` (T-53) with its Settings row, the board header and the history
  column, like the Golf options of P6-06, and replaces the constant `KING_ACE_ADJACENT` of TriPeaks. The solver-based
  aids are off for the option, as T-53 says, until P7-13 covers it.
- **Acceptance:** engine tests for both values (king on ace and ace on king); a game stored before the option reads back
  with the default; the rules tab follows the option; texts in every offered locale.

### P7-13 — Solver for the game options of P6-06

- **Owner:** Medium
- **Priority:** P2. Follow-up of P6-06 (owner rule 2026-11-25: new solver features go to the next phase).
- **Depends on:** P6-06, P6-14, P6-16, P6-17, P7-12, P7-55, P7-56
- **Refactor:** runs before O-137.
- **Files:** `crates/core/src/solver/{klondike,spider,golf,tripeaks}/**`, `crates/core/src/solver/mod.rs` (the entry with
  options), `crates/tui/src/app/deals.rs`, `crates/tui/src/screens/game_select/**` (the "winnable search is off" note
  goes away for options the solver covers), `crates/core/tests/solver_perf.rs`, `docs/tech/decisions.md` (T-29), tests
- **Scope:** the solver models every option of `GameOptions` (Klondike passes through the stock and any card on an
  empty column, Spider deal with an empty column, Golf King-to-Ace wrap and a Queen on a King, TriPeaks without the
  King–Ace wrap), so the winnable-deals
  search, the winnable check and the solver hints work for non-default options too. Curated seeds stay for the default
  options only. Limited passes add 2 bits to the Klondike position, so it still fits 128 bits (119). Any card on an
  empty column does not fit: it uses the 192-bit word of P7-56, or whole positions if the PR shows that this is simpler
  and stays below 32 MiB. The option of P7-12 is `GameOptions::tripeaks_no_wrap`. `Model::is_dead` of TriPeaks saves about 11 %
  of the positions (measured in P6-16); with the option it must follow the rule without the wrap.
- **Acceptance:** model tests against the engine move by move for every option; the solver table for seeds 0-49 per
  option recorded in T-29; the game choice offers the winnable search for every option the solver covers.

## Moved from phase 6 (review 2026-11-26)

These cards were planned for phase 6 and were not its exit criteria; they keep their IDs. They are not exit criteria of
phase 7 either and run alongside the cards above, in this order. Each step of the solver and hint order makes the next
one cheaper to measure and needs no rework later.

1. Interface, no solver: O-116, O-117 and O-120 are done; O-121 waits for the owner, after O-115 and O-119.
2. Solver speed, memory and quality (decision T-60, reasons and numbers in `docs/tech/solver-review.md`): P6-14,
   P8-23, P7-55 and the keys of P6-16 are done, then the rest of P6-16 → P7-56 → P6-15 → P6-17 → P7-13 → O-137. P7-13 changes the rank-group dead test of
   P6-16 for the wrap option, and its Klondike part drops the talon key as a set when the passes are limited, as the
   P6-14 card states.
3. In-play solver and hints: O-115 (the engine part is done, #403; the interface part is the next task) → O-119; P6-11 and
   P6-10 last.

### O-116 — The bottom bar: `a`, `e` and `s` by preference, only the ones that are available

- **Owner:** Medium
- **Priority:** P2. Owner report 2026-11-25 (follow-up of O-110); scope clarified by the owner 2026-11-26.
- **Depends on:** O-110
- **Files:** `crates/tui/src/screens/board/{moves_panel,guidance,guidance_parts,priority}.rs`, `locales/*/board.toml`
  (only if a label is missing), tests
- **Problem:** the `Do:` row has little room, and the quick move (`a`), the waste quick move (`e`, O-110) and the stock
  (`s`) are three keys for the same kind of thing: "play the obvious move" in different situations. Today they compete
  for the room by a fixed drop order (`QUICK = 9`, `STOCK = 10`, `WASTE_QUICK = 11`), so `e` is the first to go, and the
  row can spend its room on a key that does nothing at the moment.
- **Fix:**
  - The `Do:` row does not reserve room for all three. It offers **only the ones that are available now**, in the order
    of preference **`a` → `e` → `s`**, as many as fit after the other parts. A key that cannot do anything (no movable
    card under the cursor for `a`, no waste card with a target for `e`, a stock that cannot be dealt or turned for `s`)
    is not shown at all and leaves its room to the next one.
  - Two keys that would make the same move are shown once, by the first in the preference: when the cursor is on the
    waste, `a` already plays the waste card, so `e` is not shown.
  - The drop order follows the preference: `QUICK`, then `WASTE_QUICK`, then `STOCK` (`s` goes first when the row is
    narrow, then `e`, then `a`). The other numbers in `priority.rs` keep their relative order.
  - Quick move off (O-114) hides `a` and `e`; `s` then stands alone.
  - The possible moves panel and window (`v`) list the waste quick move with its key `e` when the waste card can move,
    and show it unavailable with the existing reasons otherwise (no waste card, no target, quick move off).
- **Acceptance:** tests for Klondike draw 1 and draw 3, Pyramid and Australian Patience: only available keys are shown;
  with all three available the row at 130 × 40 shows `a`, `e`, `s` in that order; at 100 × 30 and narrower `s` drops
  before `e` and `e` before `a`; with `a` not available, `e` and `s` take its room; with the cursor on the waste `e` is
  not shown; a stock that cannot be dealt or turned hides `s`; quick move off hides `a` and `e`; the moves panel and
  window list `e`; every offered locale fits.

### O-117 — A setting for `e`: off, semi-automatic (to the focused pile) or automatic

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** O-116, O-150
- **Files:** `crates/tui/src/settings.rs`, `crates/tui/src/settings/**` (the aids), `crates/tui/src/screens/settings/**`
  (Gameplay tab), `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/screens/board/{moves,commands,choices}.rs`
  and the guidance/moves panel files touched by O-116, `locales/*/{settings,board}.toml`, `docs/tech/architecture.md`,
  tests
- **Problem:** `e` always sends the waste card to the best target, like `a`. The owner also wants a way to take the waste
  card and play it exactly where the player is pointing.
- **Fix:** a setting **Waste key (`e`)** with three values, in the Gameplay tab and in Quick options (saved for all games,
  T-56). The row stands under Quick move and is blocked while Quick move is off:
  - **Off**: `e` does nothing (refused with a status line, like quick move off), and its hints disappear.
  - **Semi-automatic**: `e` takes the top card of the waste and drops it on the pile under the cursor (the focused
    pile) when that move is legal; when it is not, nothing moves and the status line says why (no waste card, or the
    focused pile does not accept it). The cursor does not move.
  - **Automatic** (default, today's behaviour): `e` sends the waste card to its best target, like `a`.
  - The labels in the `Do:` row, the guide, the moves panel/window and the help say what `e` does in the chosen mode
    (for example `e: waste to here` in semi-automatic). The general **Quick move** setting off (O-114) still turns `e`
    off whatever this setting says.
- **Acceptance:** tests for each mode in Klondike draw 1 and draw 3, Pyramid and Australian Patience: Off refuses;
  Semi-automatic plays onto a legal focused pile (column and foundation) and refuses an illegal one with the right
  reason, without moving the cursor; Automatic equals today's result; the labels change with the mode; an old settings
  file loads as Automatic; every offered locale fits at 100 × 30.

### O-120 — Settings: clear game history and statistics (soft delete)

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** —
- **Files:** `src/storage/{schema,sqlite,history}.rs`, the storage trait in `crates/tui` it implements,
  `crates/tui/src/screens/settings/**` (a row and its confirmation), `crates/tui/src/screens/stats.rs` (it reads only
  rows that are not deleted), `locales/*/settings.toml`, `tests/integration/migration.rs`, tests
- **Problem:** the player cannot clear the memory of played games and the statistics.
- **Fix:**
  - A **soft delete**, owner rule: no data migration. The `games` table gets one column
    `is_deleted INTEGER NOT NULL DEFAULT 0`, added by a single `ALTER TABLE ... ADD COLUMN` appended to `MIGRATIONS`
    (that list is the only way this schema adds a column). No row is rewritten, copied or removed, and nothing else in
    the schema changes.
  - **Clear history and statistics** sets `is_deleted = 1` on every game row in one statement. Every read of history,
    statistics, the played-seed marks and the stored proofs ignores deleted rows; new games are written as before.
  - The saved game in progress is not touched (Resume still works).
  - In Settings (Gameplay tab) a row **Clear history and statistics** opens a confirmation modal that says what is
    cleared and that the game cannot undo it; keyboard and mouse.
- **Acceptance:** tests: an old database opens and gets the column with every row not deleted; clearing marks every
  row; statistics, history, played-seed marks and proofs are empty afterwards and fill again with new games; the saved
  game survives; the confirmation can be cancelled; every offered locale fits at 100 × 30.

### O-121 — Achievements: a menu entry and the latest one in the top right corner

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** O-120 (deleted games do not count)
- **Decision:** T-50 (the implementer completes the row with the trait, the storage and the list)
- **Files:** `crates/core/src/achievements/**` (new: the rules, pure, no clock or files), `src/storage/{schema,sqlite,history}.rs`
  (a new table and the counters), `crates/tui/src/storage.rs` and `crates/tui/src/storage/**`,
  `crates/tui/src/screens/board/**` (counting hints, undos and restarts), `crates/tui/src/screens/achievements.rs` (new), `crates/tui/src/screens/{mod,main_menu}.rs` (the menu
  entry), `crates/tui/src/screens/board/header.rs` and `crates/tui/src/screens/main_menu.rs` (the latest one in the top
  right corner), `locales/*/achievements.toml` (new), `docs/tech/architecture.md`, `docs/tech/decisions.md` (T-50), tests
- **Problem:** the game has no achievements.
- **Fix:**
  - **Design (SOLID):** one small trait per rule, for example
    `trait Achievement { fn id(&self) -> AchievementId; fn earned(&self, event: &GameEvent, history: &HistoryView) -> bool; }`,
    each achievement in its own type, and a registry that is a list of them. Adding an achievement means adding one type
    and one entry in the list, without touching the other rules or the checker (single responsibility, open/closed). The
    checker gets the events (game started, game won, game restarted, …) and a read-only view of the history; it knows
    nothing of the terminal or the database (the application passes the storage in behind a trait).
  - When a rule is met for the first time, the achievement is **stored** with its time in a new table
    `achievements (id TEXT PRIMARY KEY, earned_at INTEGER NOT NULL)` and is never earned twice. Clearing the history
    (O-120) does not remove earned achievements.
  - **List** (owner, 2026-12-04):
    - **First game:** the first game started.
    - **First win:** the first game won.
    - **Every game of a group won:** one achievement per game family (Klondike, Spider, FreeCell, Pyramid, the Yukon
      family, Golf, …) for winning each of its variants at least once.
    - **Every game started:** every variant started at least once.
    - **Restart:** the first restarted game.
    - **Win after a restart:** a game won after it was restarted.
    - **Win without help:** a game won without a hint and without an undo.
    - **Wins in a row:** 3, 5 and 10, over all variants. An abandoned game ends the row, unless no move was made in it.
    - **Wins in total:** 10, 50, 100 and 500, over all variants.
  - **What counts as a win:** every win. Hints, undo, automatic moves and deals checked by the solver do not matter,
    except for "Win without help".
  - **New counters of a game:** hints shown, undos made and restarts in every undo mode (today's `restarts` counts only
    games without undo and keeps its meaning). They are stored with the history row and survive a resume of the saved
    game. Rows and saved games from before have no value, and such a game never earns "Win without help".
  - **History from before this card:** on the first start the stored games go through the same checker, oldest first, and
    an achievement gets the time of the game that earned it. They are announced together in one line. Deleted games
    (O-120) do not count.
  - **More games later:** an achievement stays earned when its family gets another variant.
  - **Menu:** an **Achievements** entry in the main menu opens a screen with every achievement: earned ones with the
    date, the others with what is needed. Earned and not earned differ by a sign as well as colour.
  - **Top right corner:** the latest earned achievement (sign and name) stands in the top right corner of the main menu
    and the board header when there is room, and is the first thing dropped when there is not. A new one is also
    announced once on the status line.
- **Acceptance:** core tests per rule; a resumed game keeps its counters; a database from before the card is migrated and
  its history is evaluated once; adding a rule in a test needs no change to the checker; an achievement is stored
  once and survives a restart of the app; the screen lists earned and not earned with signs; the corner shows the latest
  and is dropped first at 100 × 30; every offered locale fits.

### P6-14 — Klondike solver: best-first, a canonical draw-1 talon, safe cards stay home

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 6, Klondike part).
- **Depends on:** P6-12
- **Refactor:** runs after O-134; O-137 follows this card.
- **Files:** `crates/core/src/solver/klondike/{mod,position,steps}.rs` (161, 231, 184; add `heuristic.rs` rather than
  grow `position.rs`), `crates/core/src/solver/mod.rs` (strategy choice), `solver/tests/api.rs`,
  `docs/tech/decisions.md` (T-29), tests
- **Fix:**
  - `score()` (work left: cards not home, face-down cards weighted by depth, buried next-foundation cards) and
    `Strategy::BestFirst` for Klondike. An exhausted best-first search is still complete, so `Unwinnable` stays a proof.
  - Draw 1 (unlimited passes): the talon key is the **set** of talon cards, not the stock/waste split, because every
    talon card stays reachable and a play does not reorder the others. Draw 3 keeps the full order.
  - No `Down` step for a card that `is_safe`. The rule on `main` was too weak for that (and for sending the card home at
    once): a card coming back from a foundation could need the safe card as a base. The corrected rule also asks for the
    other foundation of its own color to hold at least `r - 2` cards for a card of rank `r`, ace = 0 (T-29).
- **Check while implementing (review 2026-11-25):** confirm that Klondike draw 1 has no hidden limit on passes
  through the stock (today `stock_status().recycles_left` is `None`, so unlimited); the talon key as a set of cards is
  only correct under that condition.
- **Acceptance:** seeds 0-199 draw 1 and draw 3: no verdict flips between `Winnable` and `Unwinnable`; Unknown falls
  (target on seeds 0-49 at 100k: draw 1 below 15 %, draw 3 below 18 %); every `Winnable` replays; pinned node counts
  updated knowingly; best-first memory at 100k nodes reported.

### P8-23 — Solver review: every game, and the packed position where it fits

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-03, decisions T-59 and T-60 (moved from phase 8, the ID stays).
- **Depends on:** P6-14
- **Files:** `docs/tech/solver-review.md` (new), `crates/core/src/solver/**`, `crates/core/tests/**`,
  `docs/tech/architecture.md`, `docs/tech/decisions.md`
- **Scope:** the analysis of stored positions, memory and processor load of every solver. The changes it proposes belong
  to the cards P7-55, P6-16, P7-56, P6-15, P6-17, P7-13 and O-137.
- **Acceptance:** `docs/tech/solver-review.md` says for every game what is calculated and what is measured.

### P7-55 — Klondike solver: no repeated talon steps, a short depth-first pass

- **Owner:** Small
- **Priority:** P2. Solver review P8-23, decision T-60.
- **Depends on:** P6-14
- **Files:** `crates/core/src/solver/klondike/{mod,steps}.rs`, `crates/core/src/solver/tests/**`,
  `crates/core/tests/**`, `docs/tech/decisions.md` (T-29), tests
- **Scope:**
  - In draw 3 `talon_plays` makes the same step many times when `waste_len % 3 != 0`. A `u32` mask over `waste_len` ends
    that; the order of the remaining steps stays.
  - A short depth-first pass before the best-first search, inside the same budget. Its length is measured on seeds 0-199
    (2k, 5k and 10k positions) and only the best one is kept; if none lowers Unknown, the pass is not added.
- **Acceptance:** the mask alone changes no verdict, node count or move; with the pass no verdict flips between
  `Winnable` and `Unwinnable` and Unknown falls (target in draw 3 on seeds 0-49: below 18 %); every `Winnable` replays;
  time and Unknown before and after are in the PR.

### P6-16 — Golf and TriPeaks solvers: exact 64-bit keys, a proof by rank groups, lower budgets

- **Owner:** Medium
- **Priority:** P3. Solver review 2026-11-25 (item 7, Golf part) and P8-23, decision T-60.
- **Depends on:** P6-12
- **Refactor:** runs before O-137; share rank-group counting with tripeaks in `crates/core/src/solver/face.rs`.
- **Files:** `crates/core/src/solver/{golf,tripeaks}/**`, `crates/core/src/solver/{hash,face,mod}.rs`,
  `crates/core/src/solver/search/**`, `docs/tech/decisions.md` (T-45), tests
- **Scope:**
  - **Keys, as the first PR (done 2026-12-03, #379):** the visited set holds the whole position in one exact `u64` (Golf 30 bits, TriPeaks 37)
    instead of a 128-bit hash. Verdicts, node counts and moves stay the same.
  - **Dead test of Golf:** a position is dead when the remaining tableau ranks form more contiguous rank groups than
    chains can still start (`groups > stock_len + can_start_now`, where `can_start_now` is 1 when the current waste rank
    is adjacent to some rank still on the table, else 0): a chain plays ranks one apart, so it stays inside one group,
    and each chain starts from the waste or a stock card. Rank groups follow the engine's `games::golf::ranks_adjacent`:
    in oXySol a king and an ace are **not** adjacent (T-45), so groups do not wrap from king to ace.
  - **Budgets:** the lowest default budgets of Golf and TriPeaks that keep their results.
- **Acceptance:** the dead test checked against an exhaustive engine search on 50 small constructed positions; seeds
  0-999 give the same verdicts as today, Golf with fewer nodes; with the lower budgets seeds 0-49 stay at 0 % Unknown;
  time and peak memory before and after are in the PR (calculated target: at most 13.5 MiB each).

### P7-56 — Solver: one trait for packed words, 192 bits for FreeCell

- **Owner:** Medium
- **Priority:** P2. Solver review P8-23, decision T-60.
- **Depends on:** P6-14
- **Files:** `crates/core/src/solver/packed.rs`, `crates/core/src/solver/klondike/**`,
  `crates/core/src/solver/freecell/**` (new `layout.rs`), `crates/core/src/solver/search/**`,
  `docs/tech/architecture.md`, `docs/tech/decisions.md` (T-29), tests
- **Scope:**
  - The trait `Word` (`BITS`, `ZERO`, `get`, `set`) from `docs/tech/solver-review.md` with one implementation each for
    `u64`, `[u64; 2]` and `[u64; 3]`; `Packed`, `Writer` and `Reader` are generic over it. There is no 256-bit word:
    Spider needs at least 523 bits and gets its own store in P6-17.
  - Klondike moves from `u128` to `[u64; 2]`, the same bits at the same places.
  - FreeCell (132 bits) keeps its best-first positions in 192 bits, the rest are check bits.
  - A word size that no solver uses yet is added by the card that needs it.
- **Acceptance:** the same verdicts, node counts and moves on seeds 0-199 for Klondike and FreeCell; a round trip of
  every position met on these seeds; a wrong bit is found by the check bits; peak memory of FreeCell measured (30.8 MiB
  before, calculated target 7.5 MiB); the time is at most 5 % worse.

### P6-15 — Yukon family and Pyramid Relaxed: best-first and complete pruning

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 6, Yukon and Pyramid part).
- **Depends on:** P6-12, P6-14 (same approach), P7-56 (the packed words)
- **Refactor:** O-137 follows this card.
- **Files:** `crates/core/src/solver/yukon/**` (new `heuristic.rs`, `layout.rs`), `crates/core/src/solver/pyramid/**`,
  `crates/core/src/solver/{packed,hash,mod}.rs`, `crates/core/src/solver/search/**`, `solver/tests/api.rs`,
  `docs/tech/decisions.md` (T-29, T-41), tests
- **Fix:** `score()` and `BestFirst` where it lowers Unknown; drop the `Down` step in the same-suit-down variants
  (Russian Solitaire, Australian Patience: a card moved back could only take the lower card of its suit, which is
  already home); keep `Down` in Yukon, Alaska and Moosehide, where a group can build onto it, but not for a card that is
  safe at home.
- **Memory and load (P8-23, T-60):** best-first never keeps whole positions. Yukon Classic and Australian Patience use a
  128-bit store, Pyramid an exact `u64` key and a packed store; its position first has to know the root order of the
  talon. The PR decides by measurement whether Pyramid stores 64 bits (5 check bits) or 128. `fits()` of Yukon becomes
  one integer comparison. The budgets are set again.
- **Acceptance:** seeds 0-199: no verdict flips; Unknown on seeds 0-49 lower for Yukon (32 %), Australian Patience
  (34 %) and Pyramid Relaxed (22 %); no solver of this card needs more than 32 MiB; time and peak memory before and
  after are in the PR; T-29 and T-41 tables replaced.

### P6-17 — Spider 2 and 4 suits: a beam stratified by deals left

- **Owner:** Medium
- **Priority:** P3. Solver review 2026-11-25 (item 7, Spider part).
- **Depends on:** —
- **Refactor:** runs after O-134 and O-135 (uses the shared `beam` driver instead of a new `spider/beam.rs`).
- **Files:** `crates/core/src/solver/spider/multi.rs` (306 LOC, already over the warning: move the beam into
  `spider/beam.rs`), `crates/core/src/solver/spider/multi_moves.rs` (178), `crates/core/src/solver/spider/layout.rs`
  (new), `crates/core/src/solver/search/weighted_best_first.rs`, `solver/tests/api.rs`,
  `docs/tech/decisions.md` (T-29), tests
- **Fix:** the beam keeps its width per stratum of deals left (`stock_len / 10`), so positions that dealt early do not
  crowd out ones that still hold the stock. Spider 2/4 still never answers `Unwinnable`.
- **Memory (P8-23, T-60), as the first PR:** `weighted_best_first.rs` keeps its positions in `Chunks`, with `u32` indices
  and a flat store of 96 bytes per position, so Spider with 4 suits falls from 244-486 MiB to about 20 MiB (calculated).
  The search order, the verdicts and the node counts stay the same; the peak is measured before and after.
- **Acceptance:** seeds 0-49 at 150k: Spider 4 suits Winnable up from 80 % (target about 90 %), Spider 2 stays 100 %,
  average time not higher than today; pinned node counts updated knowingly.

### P6-11 — Hints off the redraw path, and no repeated positions

- **Owner:** Medium
- **Priority:** P2. Solver review 2026-11-25 (item 2).
- **Depends on:** P5-07
- **Files:** `crates/tui/src/screens/board/guidance.rs` (355 LOC, over the warning: split the hint part out),
  `crates/tui/src/screens/board/{mod,commands}.rs`, `crates/core/src/session.rs` (205 LOC),
  `crates/core/src/games/progress.rs` (270 LOC), tests
- **Problem:** `Board::guidance()` runs on every redraw (`view.rs:119`) and calls `legal_moves()` and `hint()`
  (`guidance.rs:246`, `:276`), so a hint must stay near a millisecond and can never use the solver. Following the hints
  repeats positions (seeds 0-199: Klondike 103, FreeCell 113, Pyramid Relaxed 111 runs end in a repeat), mostly turning
  the stock round with nothing to play.
- **Fix:**
  - The footer asks only whether a hint exists, cached per session revision (move count plus undo position); the hint
    itself is computed when `h` is pressed or the revision changes, never per frame.
  - `Session` keeps a short ring of recent position keys (the engine's `piles()` hashed), rolled back by undo;
    `Game::hint` stays pure, and the session-level hint skips a move whose result is in the ring, falling back to the
    next ranked move. A full stock cycle with no play in between counts as a repeat.
- **Interface between `Game` and `Session` (review 2026-11-25):** `Game` stays stateless, but a single
  `Option<Move>` is not enough: if `Session` rejects a looping move the player would get no hint although a second good
  move exists. `Game` therefore offers its ranked candidates (`hint_candidates()`, best first; `hint()` is the first of
  them), and `Session` takes the first candidate whose result is not in its ring of recent positions.
- **Acceptance:** redraws call neither `hint()` nor `legal_moves()` more than once per revision (test with a counting
  fake game); the hints-only benchmark (`crates/core/tests/hint_perf.rs`), driven through the `Session` hint with its filter (not `Game::hint` alone), shows repeats at most 5 of 200 per variant and
  no variant wins fewer deals than in T-48; undo restores the ring.

### O-115 — Is it winnable? A check for the deal and for the current position

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** P5-05 (merged); moved to phase 6 on 2026-11-25 (owner: new solver features go to the next phase)
- **Decision:** T-47
- **Files:** `crates/core/src/solver/mod.rs` and the per-game `Position::from_piles` paths it already uses (a new entry
  point that solves the current position), `crates/tui/src/solver.rs`, `crates/tui/src/app/deals.rs` or a new
  `crates/tui/src/app/winnable.rs`, `crates/tui/src/input/table.rs`, `crates/tui/src/widgets/guide/**`,
  `crates/tui/src/screens/board/{guide_view,moves_panel}.rs`, `crates/tui/src/widgets/overlay/{guide_window,moves_window}.rs`,
  `src/` (the worker that answers the new query), `docs/tech/architecture.md` (solver contract),
  `docs/tech/decisions.md` (T-47), `locales/*/{board,help}.toml`, tests
- **Shared files:** `crates/tui/src/input.rs` if the key table needs it, `locales/en-US/*.toml`, `docs/tech/decisions.md`
- **Problem:** the player cannot ask whether the deal is winnable, nor whether the game can still be won from where they
  are now.
- **Fix:**
  - One action **Check: winnable?** that answers two questions at once:
    - **This deal:** the stored proof of the deal (T-30) when there is one, otherwise a fresh check from the start.
    - **From here:** a check of the current position (core gets an entry point that solves from the current piles and
      counters, with the same models, budgets and replay rule as T-29).
  - Each answer is **winnable**, **not winnable** (only after an exhausted search) or **unknown** (budget reached), with a
    sign as well as colour (`✓`, `✗`, `?` and ASCII forms).
  - It runs in the background through the `Solver` trait and never blocks input; a move, undo or new game cancels the
    check of the old position and clears the answer. A variant without a solver says the check is not available.
  - Where: a button in the guide panel and window (`g`) and in the moves panel and window (`v`), and the key `w` on the
    board. The button and the key are listed in the guide, the help keys and the footer hints where they fit.
  - The text says that "winnable" means solvable with every card known (T-29), so it is not a promise for a player who
    cannot see the face-down cards.
- **Statistics (owner, 2026-12-04, T-67):** the check is general information. It does not mark the game and does not count as a
  hint.
- **State (2026-12-04):** part A, the engine (`solve_from`, `search_from_piles`), is merged in #403. Part B, the interface with
  the key `w`, is open. `solve_from` knows the default rules only, so the interface asks `solver_covers` first and says that
  the check is not available for a game with changed rules.
- **Plan (solver review 2026-11-25):** a core entry point `solve_from(variant, seed, played: &[Move], budget)`:
  deal, replay `played`, build the model from `piles()` (plus `stock_status()` for the Pyramid recycles; nothing else is
  missing: Klondike foundation slots and the talon order are in the piles), search, and verify by replaying `played`
  and the line on a fresh deal; `solve` becomes `solve_from(.., &[], ..)`. This avoids cloning a `Box<dyn Game>`.
  In-play queries use their own worker lane, so they never wait behind a winnable-deal batch.
- **Shared core for P6-10 (review 2026-11-25):** split an internal search over a model built from `Piles`
  (`search_from_piles(variant, &piles, stock_status, budget)`, which can also return the best first move found when a
  best-first search runs out of budget) from the public `solve_from(...)`, which adds the replay of `played` and the final
  verification on a fresh deal. P6-10 needs the internal one for synthetic (sampled) worlds that match no real seed.
- **Acceptance:** core tests: the new entry point returns the same verdict as `solve` on a fresh deal, finds a won line
  from a mid-game position and replays it on the engine, and returns unknown on a tiny budget; TUI tests: `w` and both
  buttons start the check, the answer appears with its sign, a move clears it, an answer for an old position is ignored;
  the input never waits for the solver; every complete locale.

### O-119 — Quick options always offer New game, Restart and the winnable check

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-26.
- **Depends on:** O-115 (the check), O-117 and O-150 (they edit the same dialog first)
- **Files:** `crates/tui/src/widgets/overlay/quick_options.rs` (237 LOC; split the buttons out if it passes 300),
  `crates/tui/src/widgets/overlay/{dialog,render_tests,focus_tests}.rs`, `crates/tui/src/screens/board/commands.rs`,
  `locales/*/board.toml`, tests
- **Problem:** the `Do:` row drops Restart and New game when it is narrow, and the quick options dialog (`o`) offers
  only its settings and Close, so there is no one place where these are always reachable.
- **Fix:** the quick options dialog always has three action buttons in one row with Close:
  - **New game (`n`)**: the same confirmation as `n` on the board.
  - **Restart (`R`)**: the same confirmation as `R` on the board (`r` is Redo).
  - **Winnable? (`w`)**: the check of O-115, both questions at once: **this deal** (can the seed be won) and **from
    here** (can the current position still be won). The answers appear in the dialog with their signs (`✓`, `✗`, `?` and
    the ASCII forms) and the wording of O-115; a variant without a solver says the check is not available. The check
    runs in the background and the dialog stays responsive; closing the dialog does not cancel it, a move does.
  - The buttons join the focus ring (Tab, arrows) and have mouse targets; the keys `n`, `R` and `w` work while the
    dialog is open.
- **Acceptance:** tests: the three buttons are always present, at 100 × 30 too, in every variant; each starts the same
  effect as its board key; the winnable answers appear for the deal and for the position with their signs; a variant
  without a solver shows "not available"; focus order and mouse targets; every offered locale fits.

### P6-10 — Hint and in-play check knowledge: full, or the player's with a stock memory

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-11-25.
- **Depends on:** P5-07 (hint profiles, `HintKnowledge`), O-115 (in-play winnable check), O-150 (the quick options window)
- **Decision:** the orchestrator assigns one at dispatch
- **Files:** `crates/core/src/games/progress.rs`, `crates/core/src/game.rs` (a hint call that takes the knowledge),
  `crates/core/src/solver/**` (only the in-play position check of O-115), `crates/tui/src/settings.rs`,
  `crates/tui/src/screens/settings/**` (Gameplay section), `crates/tui/src/widgets/overlay/quick_options.rs`,
  the board hint call, `locales/*/{settings,board}.toml`, `docs/tech/architecture.md`, `docs/tech/decisions.md`, tests
- **Shared files:** `crates/tui/src/settings.rs`, `crates/tui/src/screens/settings/**`, `locales/en-US/*.toml`
- **Problem:** a hint in play (P5-07) always uses the player's knowledge with a fixed stock memory of 3; the owner wants
  it to be a choice.
- **Fix:**
  - Judging a seed, before or after a game (winnable deals, statistics check, the "this deal" answer of O-115), always
    uses full knowledge. Unchanged.
  - In play (hints and the "from here" answer of O-115) a setting chooses: **full knowledge** (every card, stock order
    included) or **the player's knowledge** with a **stock memory** of 1 to N cards (default 3): the hint may use the
    identity of at most that many stock cards the player has already seen, and nothing else hidden.
  - A stock with fewer cards than the memory, or no stock at all, is handled: the memory is capped by what was seen.
  - The setting is in Settings (Gameplay) and Quick options; an old settings file reads as the player's knowledge, 3.
    The stock memory stands under the knowledge row and is blocked for full knowledge (`docs/tech/settings-review.md`).
- **Plan (solver review 2026-11-25):** depends also on P6-11. `Full` (and any position with nothing unknown, such
  as FreeCell) asks `solve_from` with a small budget in the background and offers its first move.
  `Player { stock_memory }`: the session keeps a FIFO of the last N stock cards the player saw (empty without a stock,
  capped by a short stock); the hint samples K completions of the unknown cards with a deterministic PRNG seeded only by
  a hash of the visible state (never the deal seed), solves each, and votes on the first move. Target: FreeCell hints
  win most deals, Spider 2/4 above 0 %.
- **Sampled worlds and stock memory (review 2026-11-25):**
  - Each sampled world is searched with `search_from_piles` of O-115 on the determinised `Piles`; the voted first move is
    checked against `game.legal_moves()` of the real game before it is offered.
  - The session's `StockMemory` records, for each of the last N stock cards seen, its identity **and its position in the
    talon**, so Klondike draw 3 keeps the phase of its triples when the unknown cards are sampled.
  - Undo also rolls back `StockMemory` (a snapshot per move beside the position history), so undoing a stock draw never
    leaves a card "from the future" in the memory; the no-leak test covers undo.
- **Acceptance:** core tests: with the player's knowledge no hint depends on a face-down card or an unseen stock card
  (two deals that differ only in hidden cards give the same hint); the memory of 1, 3 and N with a long, short and
  empty stock; full knowledge may differ. TUI tests: the setting changes the hint; every complete locale. The hints-only
  table of T-48 measured for both knowledge modes.

## Developer testing infrastructure: screenshots and the batch regression runner

Owner request 2026-11-21, built on the dev bridge of phase 6 (P6-07 to P6-09). The bridge writes real SVG and PNG
screenshots of the interface. It does this in-process and headless, with no terminal, GUI or system fonts, so a
multimodal agent can look at the screen in WSL2, CI, Linux, Windows or macOS (decision T-43). A JSON-lines scenario
file runs as a batch with numbered frames, a log and a manifest. A pack of baseline scenarios covers every screen.

Two parts of this already exist in `xtask/src/screenshots/`, behind `cargo xtask-art screenshots`, which renders the
player-site images:
- a converter from a Ratatui `Buffer` to a colour grid that resolves truecolour, 256-colour and 16-colour values
  (`grid.rs`);
- a monospace SVG writer that draws box-drawing and block glyphs as shapes, so the grid holds in any font (`svg.rs`,
  `shapes.rs`).

It also has its own scripted driver (`driver.rs`), which does the same job as `Headless` from P6-07. These cards move
the renderer into the dev feature and make `xtask` use it and `Headless`. Nothing is written twice.

### P7-06 — Screenshots: one SVG renderer for the dev bridge and the player site

- **Owner:** Medium
- **Depends on:** P6-07
- **Files:**
  - `crates/tui/src/headless/svg/**` (new, feature `dev`; moved from `xtask/src/screenshots/{grid,shapes,svg}.rs`)
  - `xtask/Cargo.toml` (feature `art` enables `oxysol-tui/dev`)
  - `xtask/src/screenshots/**` (uses the moved renderer, and `Headless` instead of `driver.rs`)
  - `docs/site/src/img/**` (only if the regenerated images change)
  - `docs/tech/architecture.md`
  - tests
- **Scope:**
  - `svg::render(buffer, options) -> String` is a pure function, with no files and no clock:
    - the exact `cols × rows` geometry and a fixed cell size;
    - theme background and colours resolved from truecolour, 256 and 16 colours;
    - `bold`, `dim`, `underline` and `reversed`;
    - box-drawing and block elements drawn as shapes, and card suit glyphs and ASCII mode as text.
  - `options` holds the font family, defaulting to `"oXySol Mono"` with a monospace fallback stack, the cell size, and
    an optional title.
  - The output is byte-identical for the same buffer and options: elements and attributes come in a fixed order, and
    numbers are formatted the same way every time.
  - The player-site animations stay in `xtask` and call the shared still renderer frame by frame.
- **Acceptance:**
  - `cargo xtask-art screenshots` regenerates the site images. They are byte-identical, or every difference is shown
    in the PR and explained.
  - Tests:
    - the SVG of a known buffer has `cols × rows` cells of the stated size;
    - bold, dim, underline and reversed produce the expected attributes;
    - an indexed and a 16-colour cell resolve to the expected RGB;
    - two renders of the same buffer are byte-identical.
  - `xtask/src/screenshots/driver.rs` is gone.

### P7-07 — Screenshots: deterministic PNG and image paths in the bridge `snapshot`

- **Owner:** Medium
- **Depends on:** P7-06, P6-08
- **Files:**
  - `Cargo.toml` (feature `dev-bridge` adds `resvg`, which is already a workspace dependency, with its `text` feature)
  - `src/dev_bridge/**`
  - `deny.toml` (only if a new transitive licence must be allowed; say which)
  - `docs/tech/architecture.md`
  - `tests/integration/dev_bridge.rs`
  - tests
- **Scope:**
  - The SVG of P7-06 is rasterized to PNG with `resvg`. The font database holds only the embedded `oXySol Mono`
    (`assets/fonts/oXySolMono-Regular.ttf`, `include_bytes!`) and never system fonts, so the same frame gives the same
    pixels on every OS.
  - The image size is the fixed cell size times the grid size, at an optional integer scale.
  - `snapshot` accepts `"svg_path"` and/or `"png_path"`, plus an optional `"scale"`. Each file is written atomically:
    to a temporary file in the same folder, then renamed.
  - The response adds an `images` list: the resolved path, the format, and the width and height in pixels.
  - A path that cannot be written is a command error (`ok: false`), not a crash.
  - Optional per-step capture: a `"capture": {"svg_path": ..., "png_path": ...}` field on any command writes the frame
    after that step.
- **Acceptance:**
  - Tests:
    - the PNG starts with the PNG signature and has the stated pixel size;
    - the SVG parses and has the stated `viewBox`;
    - the same frame written twice gives identical SVG bytes and identical PNG dimensions;
    - a failed write gives `ok: false`.
  - The PNG of a Klondike deal is attached to the PR. The owner checks by eye that the layout and colours match the
    terminal.
  - `cargo deny` passes.

### P7-08 — Batch runner: `--dev-script` and `--dev-out`

- **Owner:** Medium
- **Depends on:** P7-07, P6-09
- **Files:** `src/cli.rs`, `src/dev_bridge/**`, `docs/tech/architecture.md`, `tests/integration/dev_bridge.rs`, tests
- **Scope:**
  - `oxysol --dev-script <scenario.jsonl> --dev-out <dir>` (dev builds only) runs the file through the same bridge
    engine as `--dev-bridge`, with no `stdin` and no terminal.
  - Every `snapshot` saves numbered frames, `<dir>/frames/0001-<name>.svg` and `.png`. The name comes from an optional
    `"name"` field, else the `frame_id`.
  - The full structured log (P6-09) goes to `<dir>/logs.jsonl`.
  - `<dir>/manifest.json` holds:
    - the scenario path, seed, viewport sizes, frame list (file, `frame_id`, size) and errors;
    - the elapsed virtual time;
    - the build version.
  - A scenario with a failing command still writes the manifest, records the error, and exits with a non-zero code.
  - Output is byte-identical across runs, except the PNG bytes, which are only required to keep the same dimensions.
- **Acceptance:**
  - Integration tests run a short scenario and find:
    - the frames, with valid SVG and PNG headers and non-zero sizes;
    - `logs.jsonl` and `manifest.json`, with the expected fields.
  - A second run gives identical SVG files and an identical manifest.
  - A failing scenario gives a manifest with the error and a non-zero exit.

### P7-09 — Baseline scenario pack and the viewport runner

- **Owner:** Medium
- **Depends on:** P7-08
- **Files:** `dev/scenarios/*.jsonl` (new), `dev/scenarios/README.md` (new), `xtask/src/scenarios.rs` (new, `cargo xtask
  scenarios`), `xtask/src/main.rs`, `docs/tech/workflow.md` (the command), `.gitignore` (the output folder), tests
- **Scope:**
  - Scenarios, all with fixed seeds:
    - main menu, plain and with the language list open;
    - Help centred, docked right and docked left, on `Keys`, `Rules` and `Command line`;
    - Settings, Statistics, Choose a game;
    - a game of Klondike, Spider, FreeCell, Pyramid and Yukon, each with the side panels open and with `Quick options`
      open.
  - `cargo xtask scenarios [--viewport <cols>x<rows>]... [--out <dir>]` runs the pack through `--dev-script`, using
    the dev build. It is an `xtask` command, not a shell script (T-08). The default viewports are:
    - `80×24`, `120×40` and `160×50` from the request;
    - `100×30`, the real minimum (T-11).

    At `80×24` every scenario shows the too-small notice. That is the expected baseline there.
  - The output goes to `target/scenarios/<viewport>/<scenario>/`, which is not committed.
- **Acceptance:**
  - `cargo xtask scenarios` runs the whole pack at the four viewports without errors.
  - A test runs one scenario at one viewport and checks its manifest.
  - Running the pack twice gives identical SVG files.
  - The README lists every scenario and what it shows.

### P8-06 — Layout linter: frame trace and the six rules

- **Owner:** Medium
- **Priority:** P1. Moved from phase 8 on 2026-12-04 (decision T-67); decision T-44.
- **Depends on:** P6-09
- **Files:**
  - `crates/tui/src/headless/lint/**` (new, feature `dev`);
  - `crates/tui/src/headless/trace.rs` (new, feature `dev`);
  - the draw calls that record into the trace: footer, status line (`Now:` row), card columns, overlays, docked panes
    and the language tooltip, each with `#[cfg(feature = "dev")]` and nothing else changed;
  - `src/dev_bridge/**` (the `warnings` field);
  - `docs/tech/architecture.md`;
  - tests.
- **Scope:**
  - A dev-only `LayoutTrace` is filled during each draw. Each widget records its assigned `Rect`, the width of the text
    it wanted to draw, whether it shows a primary focus highlight, and its role (footer, status, column, modal,
    tooltip, pane). With the feature off the calls compile to nothing.
  - After each step the linter reads four inputs: the trace, the `UiSnapshot`, the buffer and the previous frame's
    snapshot. From these it returns warnings, each shaped as `{code, severity, message, rect, frame_id}`.
  - The rules:
    - `OVERLAY_TOOLTIP_LEAK`: a tooltip or hover element of the background is visible while an overlay is active.
    - `DUAL_ACTIVE_FOCUS`: two independent panes, such as the main view and docked Help, both draw a primary focus
      highlight.
    - `RECT_CLIP_OR_OVERFLOW`: a widget's text or cells do not fit its assigned `Rect` or the viewport. Typical
      offenders are the footer, the status line, a card column and a modal.
    - `MODAL_GEOMETRY_JUMP`: switching tabs inside the same modal changes its outer `Rect`.
    - `STICKY_HOVER_AFTER_KEY`: a mouse hover highlight is still drawn after a later keyboard navigation step.
    - `STATUS_FOOTER_COLLISION`: status or error text and footer shortcuts overlap, or bleed onto the wrong row.
  - Severity is `error` or `warning`, fixed per rule and documented. Warnings appear in every bridge response, in the
    `--dev-log` and, for batch runs, in `manifest.json`.
- **Acceptance:**
  - For each rule, a test feeds a crafted trace and snapshot and finds exactly that code. Where it is reproducible
    through the bridge, a scenario gives the same result. The pre-fix behaviour of O-69, O-70, O-73 and O-84 serves as
    the reference cases.
  - The baseline scenario pack (P7-09) runs with no `error`-level warnings, or each remaining one is listed in the PR
    as a new visual-fix card. When this card comes before P7-09, the PR of P7-09 shows it.
  - A default build contains no trace code.

## Settings and quick options (review 2026-12-02)

The owner's remarks on the Sound tab, a review by Opus, and the owner's answers: decision T-56. The design with the
mock-ups, the row states and the place of every setting is in `docs/tech/settings-review.md`; read it before any card here.

Order of work:

1. Done: O-143, O-145, O-146, O-147, O-149 and O-151. The cards that share `screens/settings/**` run one at a time.
2. O-117 (done), O-119 and P6-10, one after another: they share the quick options window.
3. Done: P7-44, O-150 and P7-21. Next: O-144.

Sound and the general settings are in this phase; O-148 (layout faults) and O-152 (two windows) are in phase 8 (owner,
2026-12-02).

### O-143 — Settings: five tabs, no card preview on Sound and Gameplay

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02 (screenshot of the Sound tab).
- **Depends on:** none
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/snapshot.rs`, `crates/tui/src/app/path_tests.rs`, `locales/*/settings.toml`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Why:** the first tab is still called "Audio & Visual" although sound has its own tab, it has 23 rows and scrolls, and the card preview means nothing beside sound settings.
- **Scope, tabs:** `Popular` (default), `Cards`, `Screen`, `Sound`, `Gameplay`, in this order. Polish: Popularne, Karty, Ekran, Dźwięk, Rozgrywka.
- **Scope, rows in order** (names change in O-149, not here):
  - Popular: Language, Theme, Low vision, Card size, Front style, Master volume, Music, Auto-finish.
  - Cards: Front style, Card face, Four-color deck, Back style, Card back, Card size, Table colour, Table feel, Aura style, Aura color, Aura size, Aura, Target marks.
  - Screen: Language, Low vision, Theme, Color vision, Interface size, Symbols, Colors, Full screen, Window size, Console font, Font face, Font size, Process priority.
  - Sound: Master volume, Sound style, Music, Music level, Music plays, the five genres, Game effects, its level, Win effects, its level, Menu effects, its level, the three celebrations.
  - Gameplay: Guide panel, Possible moves panel, Auto-finish, Quick move, the five game rules, Clear history.
- **Scope, indents:** Aura color, Aura size and Aura stand two columns in under Aura style; the levels, "Music plays" and the genres under their switch.
- **Scope, rows without effect:** "Win animation" and "Reduced motion" leave the screen. The saved fields stay. P7-21 brings Reduced motion back on Screen.
- **Scope, preview:** Sound and Gameplay draw no card preview and no note about a hidden one, and their list is centered. The other three keep today's behavior.
- **Out of scope:** dimming and skipping (O-147), the combined sound row (O-146), the site screenshots.
- **Acceptance:** every setting is on exactly one tab besides Popular; no tab scrolls at 100 × 30 in any locale; tabs work by keyboard and by mouse; the dev bridge reports the new tab ids; old saves load unchanged; the site and wiki pages name the new tabs.

### O-145 — Sound: a saved switch for all sound

- **Owner:** Small
- **Priority:** P2. Follow-up of O-142.
- **Depends on:** O-142
- **Files:** `crates/tui/src/audio/options.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/app.rs`, `crates/tui/src/app/effects.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `docs/tech/architecture.md`
- **Problem:** quick options switch sound off by setting the master volume to 0 and remember the level only in memory. After a restart the player's level is gone.
- **Scope:** new saved field `AudioOptions::enabled`. `Settings::audio()` hands over master 0 while it is off, so `src/audio` does not change. The quick options switch uses it; `sound_restore`, `restore`, `prepare_quick` and `reset_sound_restore` go. Setting a level above 0 switches the sound on. Until O-146 the Master volume row in Settings shows 0% while the sound is off, as it does with O-142.
- **Scope, old saves:** without the field, a master level above 0 loads as on. A master level of 0 loads as off with the default level.
- **Acceptance:** off, restart, on gives the player's level; both old-save cases; a test that the audio output receives master 0 while off; the Settings slider switches sound on when it is moved above 0.

### O-146 — Settings and quick options: one row per sound

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02: an effect that is off must not show an active volume.
- **Depends on:** O-143, O-145
- **Files:** `crates/tui/src/widgets/slider.rs`, `crates/tui/src/widgets/sound_row.rs`, `crates/tui/src/widgets/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`
- **Scope:** sound, music, game effects, win effects and menu effects are one row each: the word On or Off, the track and the percentage. The same widget draws them on Sound, on Popular and in quick options, where one Sound row and one Music row replace O-142's two.
- **Scope, input:** Enter, Space or a click on the label or word switches. Left and Right change the level by 5%; on a row that is off they switch it on at its remembered level. Home and End set 0 and 100. A digit or a click on the percentage opens the typed field in place of the percentage (Settings only). A click or drag on the track sets the level. Setting a level switches the row on.
- **Scope, look:** off shows the word and a light track (`░`, in ASCII `:`). The second number `[50]` goes.
- **Scope, footer:** a sound row names the arrows, the tab keys, Enter as on/off, and Back. "Clear history" does not name the arrows.
- **Scope, storage:** an input that does not change the value writes nothing.
- **Acceptance:** every input above by keyboard and by mouse, for on and off; on and off are told apart without color, in ASCII too; a drag inside one step saves once; rows and footer fit 100 × 30 in every locale at every interface size; old saves load unchanged.

### O-147 — Settings: rows that depend on a switch

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02.
- **Depends on:** O-146
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `locales/*/settings.toml`, `docs/tech/architecture.md`
- **Scope, dependencies** (one function names the switch that blocks a row): Sound off blocks every other row of the tab except the celebrations. Music off blocks "Music plays" and the genres. Aura style "Marks only" blocks Aura color, Aura size and Aura.
- **Scope, look:** a blocked row is dimmed and its value is in parentheses, in the two columns the arrows use on a focused row. Values stay aligned.
- **Scope, input:** Up, Down and the wheel skip blocked rows and wrap between the first and last reachable rows. A click on a blocked row moves the focus to the switch that blocks it and changes nothing.
- **Scope, focus:** the remembered focus of a tab moves to the nearest reachable row above when its row is blocked, also after a scroll-bar drag. When a list scrolls, the last reachable row also shows the blocked rows after it.
- **Scope, unavailable rows:** rows this computer cannot change stay reachable, because their description says why.
- **Scope, text:** the descriptions of Sound, Music and Aura style say that the rows below are disabled too.
- **Acceptance:** tests by keyboard, wheel and mouse in both directions, also when the last rows are blocked; a row blocked from quick options while it holds the tab's focus; blocked, active and unavailable are told apart in a text-only snapshot; Music in quick options follows the Sound row.

### O-149 — Settings: clear names and descriptions

- **Owner:** Small
- **Priority:** P2. Owner remark 2026-12-02: the sound style and the genres look like one choice.
- **Depends on:** O-147
- **Files:** `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/screens/settings/tests/**`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Scope, names (English / Polish; the other locales follow the meaning):** Master volume → Sound / Dźwięk; Sound style → Timbre / Brzmienie; Music plays → Where it plays / Gdzie gra; Front style → Face style / Styl awersów; Card face → Face color / Kolor awersów; Card back → Back color / Kolor rewersów; Table colour → Table color / Kolor stołu; Table feel → Table texture / Faktura stołu; Aura → Aura scope / Zakres aury; Colors → Color depth / Liczba kolorów; Console font → oXySol font / Czcionka oXySol; Font face → Font / Czcionka.
- **Scope, timbre values:** the known style ids get localized names: `default` is Soft / Łagodne, `retro` is Retro / Retro. An unknown id keeps the name of its `style.toml`.
- **Scope, descriptions:** Timbre says it changes how every effect and piece sounds, while the genres choose which pieces play. Back color no longer promises a pattern. Texts that mention "Console font" use the new name. en-US uses American spelling throughout ("color", "gray").
- **Acceptance:** no setting has two names across Settings, Popular and quick options; every locale has every key; every row fits 100 × 30.

### O-150 — Quick options: one rule, saved for all games

- **Owner:** Medium
- **Priority:** P1. Owner decision 2026-12-02 (T-56): it replaces "this game only" of P3-27.
- **Depends on:** O-146
- **Files:** `crates/tui/src/app.rs`, `crates/tui/src/app/**`, `crates/tui/src/headless/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/board/**`, `crates/tui/src/widgets/overlay/**`, `locales/*/board.toml`, `docs/tech/architecture.md`
- **Problem:** aids changed in Settings do not reach a resumed game, and the quick options window mixes choices for this game with choices for all games.
- **Scope:** every row of quick options, and `g` and `v` on the board, change the settings at once and save them. `App::quick`, `App::running`, `Effect::Quick`, `Effect::SaveAids`, `reset_quick`, "Save as default" and its status text go. The board draws with the settings.
- **Scope, window:** the order is Sound, Music, Aura, Target marks, Guide panel, Possible moves panel, Auto-finish, Quick move; the focus starts on Sound. The note says that changes work at once and are saved for all games. Close is the only button until O-119. Without a sound device the sound rows are dimmed and the description gives the reason.
- **Acceptance:** a game is paused, an aid is changed in Settings, the same game is resumed and follows it; `o`, Enter mutes and `o`, Enter restores the level; `g` and `v` survive a restart; every row by keyboard and by mouse; the window fits 100 × 30 in every locale at every interface size.

### O-151 — Menu sounds: emit the two existing cues

- **Owner:** Small
- **Priority:** P3. "Menu effects" does nothing today.
- **Depends on:** none
- **Files:** `crates/tui/src/app/**`, `crates/tui/src/screens/**`, `crates/tui/src/widgets/overlay/**`, `docs/tech/architecture.md`
- **Scope:** `MenuMove` when the focus moves in a menu, in Settings or in a dialog; `MenuSelect` when a row or button is activated. At most one cue per input. The board keeps its own cues. Both cues already exist in both sound styles.
- **Acceptance:** a test per screen that each input emits one cue on the menu channel; no cue when the focus does not move; "Menu effects" off silences both.

### O-144 — Settings: listen to a sample on the Sound tab

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** O-147, P7-44
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/app/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/test_doubles.rs`, `crates/audio/**`, `src/audio/**`, `locales/*/settings.toml`, `locales/*/help.toml`, `docs/tech/architecture.md`
- **Why:** music does not play on the Settings screen by default, so a change of timbre, genre or level cannot be heard there.
- **Scope:** the key of `Action::Pause` (`p`) and a footer button "p Listen" play a sample for the focused row, with the levels and the timbre on the screen. No new action and no right pane.
  - Sound and Timbre: a card placed, then a short win phrase.
  - Game, win or menu effects: one typical effect of that channel.
  - Win celebration: its win piece, at most 5 seconds; Random picks one.
  - Music and Where it plays: up to 10 seconds of a piece of an allowed genre. A genre: a piece of that genre, also when it is off.
- **Scope, switches:** a sample of an effects or music row plays also when that row is off, so the player can listen first. While Sound is off nothing plays and the reason line says so.
- **Scope, stopping:** `p` again, another row, another tab or leaving the screen stops the sample. A level change while it plays is heard at once. Background music pauses for the sample and then goes on.
- **Acceptance:** works by keyboard and by mouse; only one sample at a time; nothing is saved by listening; without a device the button is dimmed and the reason is shown.

## Sound: music genres, channels and win celebrations

Owner request 2026-12-01, analysed by Kimi K3.1 Pro and confirmed with the owner the same day. These cards are not exit
criteria of phase 7; they run alongside the cards above. Every card carries its tests, its `architecture.md` contract
update and its locale keys in every offered locale; every new control works by keyboard and by mouse, and sound,
colour and motion are never the only carrier of information.

Terms used by every card:

- **Sound style** stays what it is today (`assets/audio/<style>/style.toml`): the timbres and the cue files. A **music
  genre** is a separate axis: jazz, pop, electro, calm (retro goes with P7-44). "Music style" is not used anywhere.
- **Channels:** a **master** level and five channels, each with its own on/off switch and level: **music**, **game
  effects** (card and board cues), **win effects**, **menu effects** (menu and Settings navigation). Decision **T-54**
  (assigned to P7-14) records this model.
- **Celebration:** one of four win variants, drum roll 1-2 and trumpets 1-2 (P7-20 shipped seven; P7-44 reduces them);
  one id ties the animation and its own win piece. Fireworks, seen and heard, belong to every win.
- The sound is chiptune by design (T-17 stays: no SoundFont); P7-15 added a noise source for drums and crackle.

**Revised 2026-12-02 (owner, decision T-55).** Scores become `.mst` text with a manifest, instruments become roles that
every sound style defines, and the sound code moves to three crates. The design, the findings behind it and the role table
are in `docs/tech/sound.md`; read it with every card from P7-35 on. Dropped: P7-22, P7-26, P7-28, P7-30, P7-32, P7-33 and
P7-34.

Order of work, at most three cards at once:

1. Done: P7-14 to P7-18 and P7-20.
2. Done: P7-35 to P7-45, P7-52 and all nine pieces.
3. Done: P7-21, P7-23, P7-24, P7-51 and P7-19. Next: O-144.

### P7-14 — Audio channels: master plus music, game, win and menu effects

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** —
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/app/**` (where audio settings are
  applied), `crates/tui/src/screens/settings/**` (the existing four rows only), `src/audio/{mod,mixer}.rs`,
  `src/audio/mixer/tests.rs`, `locales/*/settings.toml`, `docs/tech/architecture.md` (`AudioSettings`, `SoundCue`),
  `docs/tech/decisions.md` (T-54), tests
- **Scope:**
  - `AudioSettings` and the persisted `Settings` get one nested audio part: `master: u8` and `music`, `game`, `win`,
    `menu`, each `{ enabled: bool, level: u8 }` (0-100). Every `SoundCue` belongs to exactly one effects channel:
    `MenuMove` and `MenuSelect` to menu, `Win` to win, the rest to game.
  - The mixer applies the channel level, then master, then the existing soft clip. Turning a channel off stops only
    that channel; the fixed music trim stays. A new `Audio` operation stops the sound of one channel now (used by
    P7-21 to silence a playing win sound).
  - Old settings read without loss (`#[serde(default)]`, no SQLite migration): `volume` becomes master, `cues` sets
    game, win and menu, `music` sets music; new levels default to 100 so the loudness does not change.
  - The Settings rows keep working: Volume edits master, Sound cues switches the three effects channels. The full
    controls come in P7-18.
  - T-54 in `decisions.md` records: the master plus five-channel model, the genre axis next to the sound style, the
    celebration ids, the separate entertainment RNG (P7-17, P7-20) and that T-17 (no SoundFont) stays.
- **Acceptance:** mixer tests for every channel level, master, clamping and "off stops only its channel"; settings tests
  that an old JSON reads into the same audible result; `NullAudio` accepts every new operation; no allocation in
  `Mixer::fill` (as today).

### P7-15 — Synth: a noise source with a simple filter

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01 (drums, fireworks crackle).
- **Depends on:** —
- **Files:** `src/audio/synth.rs`, `src/audio/synth/voice.rs`, `src/audio/synth/tests.rs`, `src/audio/style.rs`
  (the `waveform` values of `[programs.<n>]`), `src/audio/style/tests.rs`, `assets/audio/README.md`,
  `docs/tech/architecture.md`
- **Scope:** a `noise` waveform (deterministic pseudo-random generator, seeded per voice, no allocation) and an optional
  one-pole low-pass `cutoff` per program in `style.toml`, so a program can sound like a snare, a hi-hat or a crackle.
  Existing programs sound exactly as before (no `cutoff` = no filter).
- **Acceptance:** `render` stays deterministic (same input, same samples); tests for the noise range, the filter on a
  known signal and that both shipped styles render byte-identical output to before; the README documents both keys.

### P7-16 — Score compiler: several channels, velocity and a dynamics envelope

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01; the music pieces and the win sounds need it.
- **Depends on:** —
- **Files:** `xtask/src/midi/{mod,parse,write}.rs`, `xtask/src/midi/tests.rs`, `assets/audio/README.md`
- **Scope:** the text score format of `assets/audio/*/scores/*.txt` gains, compatibly:
  - **parts:** several named parts, each with its own program and MIDI channel, played together (a melody, a bass, a
    drum part on the noise program of P7-15), written as format 1 or merged format 0;
  - **velocity** per note or per bar, and **dynamics marks** (`pp` … `ff`, crescendo and diminuendo over a span), so a
    win sound can start quietly, swell and fade out;
  - every existing score compiles to the same bytes as before;
  - `cargo xtask midi` also compiles the shared folders `assets/audio/music/` and `assets/audio/win/`.
  If O-129 has landed, the error constructor lives in `xtask/src/midi/error.rs`; this card uses it and adds no
  `token:` field literal elsewhere.
- **Acceptance:** tests: every existing score gives identical `.mid` bytes; a two-part score with velocity and a
  crescendo gives the expected events; a syntax error names the line and the word; the README documents the syntax
  with one short example.

### P7-17 — Music catalog by genre and a random playlist

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14
- **Files:** `assets/audio/music.toml` (new), `assets/audio/music/**` (new; the two old loops move here),
  `assets/audio/{default,retro}/{style.toml,music.mid,scores/music.txt}` (the `[music]` table and the loops leave),
  `build.rs`, `src/audio/{bank,style,mixer,mod}.rs` and their tests, `crates/tui/src/audio.rs`,
  `crates/tui/src/settings.rs`, `crates/tui/src/app/deps.rs`, `src/main.rs` (the seed), `locales/*/audio.toml` (the
  genre names), `docs/tech/architecture.md`
- **Scope:**
  - `assets/audio/music.toml` lists every piece: `id`, `file`, exactly one `genre` from a fixed list (`jazz`, `pop`,
    `electro`, `calm`, `retro`) with locale keys for the names. A piece plays with the timbres of the selected sound
    style. The two existing `music.mid` loops move to `assets/audio/music/` (with their scores) and become catalog
    pieces: the Default loop in `calm`, the Retro loop in `retro`.
  - `build.rs` embeds `assets/audio/music/*.mid` and treats `music/` and `win/` (P7-20) as shared folders, never as
    sound styles in the style list.
  - Settings: the set of allowed genres (all by default; an empty set means no music) and where music plays: **in a
    game only** (default, as the current Settings text says) or **everywhere**.
  - The mixer holds the playlist of the allowed pieces, built outside the audio callback when settings change; when a
    piece ends it picks the next at random, never the same piece twice in a row while two or more are allowed.
  - The random choice uses its own injected seed, separate from the deal seeds, so music never changes which deals are
    dealt.
  - The build checks the catalog: unique ids, known genres, existing files that parse as MIDI.
- **Acceptance:** tests with a fixed seed: the exact order of pieces, no immediate repeat, one allowed piece repeats,
  none allowed gives silence; genre and place changes apply at once; a broken catalog fails the build with the entry
  named; no allocation in `Mixer::fill`.

### P7-18 — Settings: a Sound tab with sliders, a typed value and every switch

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14, P7-17
- **Files:** `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/**` (a slider widget, new),
  `crates/tui/src/settings.rs`, `crates/tui/src/app/**`, `locales/*/settings.toml`, `locales/*/help.toml`, tests
- **Scope:**
  - A new **Sound** tab; the audio rows leave the Audio & Visual tab. Rows: sound style; master; for music, game,
    win and menu effects each an on/off switch and a level; the allowed genres (one switch per genre); where music
    plays; the allowed celebration families (fireworks, drum roll, trumpets, at least one stays on); the win animation
    on/off; reduced motion.
  - **Slider widget** (reused by P7-21): a track with the percentage, steps of **5%**, Left/Right, Home/End for 0 and
    100, mouse click and drag on the track; focus visible without colour; ASCII fallback.
  - **Typed value:** next to each Settings slider a field takes a number from 0 to 100 (keyboard entry, Enter applies,
    Esc cancels, invalid input is refused with a visible message, not clamped silently). The win screen has the slider
    only (P7-21).
  - Unavailable audio keeps every row visible with the existing reason.
- **Acceptance:** tests for every row by keyboard and by mouse, the 5% steps and the bounds, typed values 0, 100, out of
  range and non-numeric, persistence after restart, and that every offered locale fits at 100 × 30.

### P7-19 — Menu sounds: emit the existing cues, add five per sound style

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-44, O-151
- **Files:** `assets/audio/default/*`, `assets/audio/retro/*`, `assets/audio/manifest.toml`, `crates/tui/src/audio.rs`, `crates/tui/src/app/**`, `crates/tui/src/screens/**`, `crates/tui/src/widgets/overlay/**`, `src/audio/**`
- **Scope:** five new cues as `.mst`, beside the two that O-151 emits, all with the
  tag `interface`: **open** (a menu, a modal or a tab), **back** (close, Esc), **toggle** (a switch changes), **step** (a
  slider or a value changes; it plays on the channel being adjusted, so the new level is heard), **unavailable** (an inert
  row or a disabled action). One short score per cue and per style, under 0.3 s, never louder than `menu_select`.
- **Acceptance:** both styles define every cue; tests that each cue is emitted by its action and plays on its channel only;
  every cue has a visible counterpart (sound is never the only feedback).

### P7-20 — Win celebrations: seven ids and a random choice

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-14
- **Files:** `crates/tui/src/celebration/**` (new), `crates/tui/src/app/**`, `crates/tui/src/app/modal.rs`,
  `crates/tui/src/widgets/overlay/win.rs`, `crates/tui/src/audio.rs`, `src/audio/{bank,style}.rs`,
  `assets/audio/win/` (new, shared by both styles), `build.rs`, `docs/tech/architecture.md`, tests
- **Scope:**
  - `CelebrationId`: `Fireworks1..3`, `DrumRoll1..2`, `Trumpets1..2`. A registry maps each id to its frames, its
    caption key and its win sound. The seven win sounds are **shared** by both sound styles (`assets/audio/win/*.mid`)
    and play with the timbres of the selected style.
  - On a win `App` picks an id at random from the allowed families (P7-18 setting), never the same id twice in a row,
    with its own injected seed (not the deal seed); audio availability never changes the choice.
  - This card wires one variant end to end with a static frame and a placeholder sound; P7-21 animates, P7-22 to P7-24
    add the content.
- **Acceptance:** tests with a fixed seed: the exact sequence of ids, no immediate repeat, only allowed families; the win
  sound plays on the win channel; game effects never trigger it.

### P7-21 — Win screen: the animation, Skip and the win-sound controls

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-01.
- **Depends on:** P7-44
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/app/**`, `crates/tui/src/widgets/overlay/**`, `crates/tui/src/input/table.rs`, `crates/tui/src/action.rs`, `locales/*/common.toml`, `locales/*/help.toml`, `crates/tui/src/screens/settings/**`, `locales/*/settings.toml`
- **Scope:**
  - The celebration plays as short text frames on the existing 200 ms tick with the injected clock, for at most 4 s, then
    stands still. The "You won" text and the buttons are there from the first frame; nothing waits for the win piece.
    **Skip** (a button and Esc) ends the animation and stops the win sound; closing the dialog stops it too.
  - **Reduced motion:** the final static frame at once; the sound follows only its own switches. Its row returns on
    the Screen tab, after Interface size (O-143 hid it while it did nothing).
  - **Win-sound controls on the win screen**, each a button with a key shown in the help and the footer:
    - mute the win sound **now** (this game only, the setting is unchanged);
    - mute it **always** (turns the win channel off in Settings), and **on** again (the same key toggles back);
    - a **win volume** slider (the P7-18 widget, slider only, no typed value), saved to Settings; **Shift with +/-**
      changes it by 5%.
  - Proposed keys (the implementer checks them against `input/table.rs` and keeps help and footer in sync): `x` mute
    now, `X` win sound always off / on, `+` and `-` the win volume. Any change is named in the PR.
- **Acceptance:** headless tests on the virtual clock: frames advance, Skip by key and by mouse, the static path for
  reduced motion; every win-sound control by key and by mouse and its effect on the mixer and on Settings; core
  untouched; every offered locale fits at 100 × 30.

### P7-23 — Win animation: fireworks on every win

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-21
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `locales/*/common.toml`
- **Scope:** firework frames shown with each of the four celebrations, in Unicode and in ASCII, colours only through theme
  tokens, with a final static frame for reduced motion.
- **Acceptance:** deterministic snapshot tests at 100 × 30 and in the low-vision mode; readable without colour.

### P7-24 — Win animations: drum roll and trumpets, two variants each

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-01, revised 2026-12-02.
- **Depends on:** P7-23 (same registry file)
- **Files:** `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `locales/*/common.toml`
- **Scope and acceptance:** opening frames for each of the four ids, before the fireworks; otherwise as P7-23.

### P7-35 — Sound output: survive device changes and small glitches

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** —
- **Files:** `src/audio/output.rs`, `src/audio/mod.rs`, `crates/tui/src/audio.rs`, `crates/tui/src/app/event.rs`, `tests/integration/audio.rs`, `docs/tech/architecture.md`
- **Scope:** `DeviceChanged`, `Xrun` and `RealtimeDenied` do not end the output. Any other error drops the stream. A new `Audio::tick` (default empty), called on `Input::Tick`, reopens the device at most every 2 s with the last settings.
- **Acceptance:** tests of the error classification, and of reopening and throttling with a fake opener. A manual device switch on Windows is described in the PR.

### P7-36 — Crate `oxysol-music`: sequence and synthesizer leave `src/`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** —
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/music/**`, `src/audio/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/architecture.md`, `docs/tech/workflow.md`
- **Scope:** a pure move, plus the `Role` and `Hit` enums with names and GM numbers. Also the dev `opt-level`, and narrower `assets/audio/` selection.
- **Acceptance:** the moved tests pass unchanged; architecture tests pin the dependencies.

### P7-37 — Synth for 4 to 8 parts

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-36
- **Files:** `crates/music/src/**`, `src/audio/mixer.rs`, `src/audio/style.rs`, `assets/audio/README.md`, `docs/tech/architecture.md`
- **Scope:** 32 voices; steal the quietest released voice, then the oldest; a 2 ms fade on every cut; band-limited saw; `sweep` and `sweep_time`; remove looping.
- **Acceptance:** every shipped cue renders bit-identically from an idle synth. The sample step of finding 6 is at most 0.03. Saw C6 has at most −28 dB of non-harmonic energy. `fill` does not allocate.

### P7-38 — Crate `oxysol-mst`: grammar, parser and MIDI compiler

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-36
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/mst/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/mst.md`, `docs/tech/architecture.md`, `docs/tech/workflow.md`
- **Scope:** the format of `docs/tech/sound.md` without formatter and rules; the specification moves to `docs/tech/mst.md`.
- **Acceptance:** the example compiles to the expected events. One run reports every problem with line and column. Random input never panics. Tempo limits are tested.

### P7-39 — `.mst` formatter and checker rules

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-38
- **Files:** `crates/mst/src/**`, `docs/tech/mst.md`
- **Acceptance:** formatting is idempotent, keeps comments and never changes compiled bytes. Each rule has a passing and a failing sheet.

### P7-40 — `cargo xtask mst`: fmt, build, check and the SHA-512 manifest

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-39
- **Files:** `Cargo.toml`, `Cargo.lock`, `xtask/Cargo.toml`, `xtask/src/main.rs`, `xtask/src/error.rs`, `xtask/src/check.rs`, `xtask/src/mst/**`, `.gitattributes`, `assets/audio/manifest.toml`, `docs/tech/workflow.md`, `docs/tech/architecture.md`
- **Scope:** `mst fmt [--check]`, `mst build`, `mst check`. `mst check` joins the static gates of every `cargo xtask check` mode. The new dependency is `sha2`, already in `Cargo.lock` at 0.10.9.
- **Acceptance:** fixtures prove that a changed sheet, `.mid`, hash or title, and an orphan, each fail with the file named.

### P7-41 — Roles in both styles; every score becomes `.mst`

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-37, P7-40
- **Files:** `assets/audio/**`, `crates/music/src/**`, `crates/mst/src/rules.rs`, `src/audio/**`, `crates/tui/src/audio.rs`, `xtask/src/midi/**`, `xtask/src/main.rs`, `xtask/src/error.rs`, `.codacy.yml`, `docs/tech/architecture.md`
- **Scope:** `Kit` replaces `Programs`. The 18 cues, two loops and placeholder become `.mst` next to their `.mid`. `scores/`, `xtask midi`, `SoundCue::Win` and both per-style `win` cues go, since no screen emits `Win`.
- **Acceptance:** the PR quotes a one-off sample-by-sample comparison of all 18 cues. A permanent test pins each cue's notes and timbre. A style missing a role fails.

### P7-42 — Crate `oxysol-audio`, part 1: library, tags, settings and engine

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-41
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/audio/**`, `xtask/src/affected.rs`, `tests/architecture/main.rs`, `AGENTS.md`, `docs/tech/architecture.md`, `docs/tech/workflow.md`
- **Scope:** the `oxysol-audio` part of "Architecture" in `docs/tech/sound.md`, except the device. The game does not use it yet.
- **Acceptance:** tests for tag rules and levels, playlist order by seed, and scenes. Also: a style change keeps piece and position, a win fades the music out and resumes it, or leaves it playing when that setting is off, 20 cues never cut a win, and `fill` does not allocate.

### P7-43 — Crate `oxysol-audio`, part 2: device and switch-over

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-35, P7-42
- **Files:** `Cargo.toml`, `Cargo.lock`, `crates/audio/**`, `build.rs`, `src/audio/**`, `src/main.rs`, `tests/integration/audio.rs`, `tests/architecture/main.rs`, `assets/audio/music.toml`, `assets/audio/default/style.toml`, `assets/audio/retro/style.toml`, `assets/audio/README.md`, `xtask/src/affected.rs`, `xtask/src/check.rs`, `AGENTS.md`, `docs/tech/architecture.md`, `docs/tech/workflow.md`
- **Scope:** `Player` with the command queue, reopening from P7-35, and `build.rs` embedding what the manifest lists. The old mixer, bank, catalog and `[cues]` go. Check the sleep suspicion; if confirmed, pause the stream after 60 idle seconds (5 in the first version of this card; a Bluetooth or HDMI output may wake slowly and cut the start of a cue). Reopening the device must not block the interface thread; check repeated reopening without a device on Linux.
- **Acceptance:** every `SoundCue` resolves in every style; builds without `audio` still say `NotBuilt`; no mutex in the callback.

### P7-44 — Sound settings: four genres, four celebrations, menu music

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-43, O-147
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/celebration.rs`, `crates/tui/src/celebration/**`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/celebration_tests.rs`, `src/audio/**`, `locales/*/audio.toml`, `locales/*/common.toml`, `locales/*/settings.toml`, `docs/tech/architecture.md`
- **Scope:** remove the retro genre and the fireworks family; `CelebrationId` has 4 values. At least one genre stays on: the last one refuses and the reason line says so. The two celebration switches become one row "Win celebration" with Random, Drum roll and Trumpets; the saved fields stay, and both families on means Random. `music_place` keeps its saved values but now means "game only" or "game and main menu". Menu music covers every screen outside the board. The saved field of "Win animation" goes; its row left the screen in O-143. New switch "Fades on a win" (Polish "Cichnie po wygranej") under Music, on by default: the music fades out for the win piece and returns after it.
- **Acceptance:** old saves load, with "Fades on a win" on. A save without any genre loads as all. The new switch works by keyboard and by mouse. A save that allowed only retro or only fireworks gets everything allowed. Every locale fits 100 × 30.

### P7-45 — Hear and measure a sheet: `mst render`, piece tests, author guide

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-42
- **Files:** `xtask/Cargo.toml`, `Cargo.lock`, `xtask/src/main.rs`, `xtask/src/affected.rs`, `xtask/src/mst/**`, `assets/audio/README.md`, `AGENTS.md`, `docs/tech/architecture.md`, `docs/tech/mst.md`, `docs/tech/workflow.md`
- **Scope:** `mst render <file> [--style <id>]` writes a WAV under `target/audio/` and prints length, voices, peak and loudness per section. Tests render every piece in every style. The guide covers write, fmt, check, build, render.
- **Acceptance:** tests require at most 32 voices, peak before the limiter at most 1.0, at most 4 dB between styles, and silence at the end.

### P7-52 — `.mst`: every piece says what it conveys

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-41
- **Files:** `crates/mst/src/**`, `xtask/src/mst/**`, `assets/audio/music/**`, `assets/audio/win/**`, `assets/audio/manifest.toml`, `docs/tech/mst.md`
- **Scope:** a header `description "<text>"` after `title`: one sentence about what the piece conveys. It is required for `music` and `win` and not allowed for `effect`, 20 to 160 characters. It changes no sound, so the version stays 1 and the `.mid` files do not change. `mst check` and `mst build` report two sheets with the same description. The two loops and the placeholder get one each.
- **Acceptance:** tests for a missing, doubled, too short, too long and not allowed description and for two equal ones; `fmt` puts it after `title`; the compiled bytes of a sheet are the same with any description.

### Every piece: P7-25, P7-27, P7-29, P7-31, P7-46 to P7-50

One PR per piece. The two pilots, P7-25 and P7-47, come first; the owner listens to both in both sound styles before the
other seven start.

- **Music structure:** intro, chorus, verse, chorus, verse, chorus, outro; 60-120 s; at least 4 instruments at once in
  every chorus and verse.
- **Win structure:** the solo instrument alone plays two short lines, then the rest joins for two main lines one after the
  other (at least 4 instruments and fireworks), and the solo instrument alone closes. 8-15 s, quiet start and end.
- **Sets:** a set is four in-game pieces, one per genre. This phase writes the first set, phase 8 the second (P8-09 to
  P8-12) and phase 9 the third and fourth (P9-08 to P9-15).
- **Description:** every card names one sentence about what the piece conveys. It is the goal of the composer: read it
  first, and choose tempo, harmony, rhythm, instruments and melody to serve it. The sheet carries the same sentence in its
  `description` header (P7-52). The owner may change a sentence until its card starts.
- **No copies:** read the sheets and descriptions of the earlier pieces of the same genre, or of all win pieces. The new
  piece has its own melody, chord order, bass and drum pattern, and a different tempo. The PR says in two or three
  sentences how the music serves its description and how it differs from those pieces.
- **Original music**, no quotation of an existing tune. Titles are working titles until the owner accepts them.
- **Acceptance (each):** `cargo xtask check --quick` and the piece tests pass; the PR attaches WAV files in both styles
  and states the size change.

### P7-25 — Jazz piece, the pilot

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-45, P7-52
- **Files:** `assets/audio/music/jazz_1.mst`, `assets/audio/music/jazz_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `jazz`; working title "Blue Tableau".
- **Description:** "A small bar after midnight: one lamp over the table and an unhurried player who smiles at a good card."
- **Acceptance:** as "Every piece" above.

### P7-27 — Pop piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/pop_1.mst`, `assets/audio/music/pop_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `pop`; working title "Open Columns".
- **Description:** "The first empty column: the table opens, and suddenly everything is possible."
- **Acceptance:** as "Every piece" above.

### P7-29 — Electro piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/electro_1.mst`, `assets/audio/music/electro_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `electro`; working title "Stock Pulse".
- **Description:** "A machine that deals cards: precise and steady, until its rhythm carries the player along."
- **Acceptance:** as "Every piece" above.

### P7-31 — Calm piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/music/calm_1.mst`, `assets/audio/music/calm_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `in-game`, `calm`; working title "Quiet Foundation".
- **Description:** "A tidy table in the morning light: every card finds its place and the breath slows down."
- **Acceptance:** as "Every piece" above.

### P7-46 — Main-menu piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-25 and P7-47 accepted by the owner; P7-44 to be heard in the game
- **Files:** `assets/audio/music/menu_1.mst`, `assets/audio/music/menu_1.mid`, `assets/audio/manifest.toml`
- **Scope:** music structure; tags `main-menu`; working title "First Deal".
- **Description:** "A fresh deck on a clean table: a friendly welcome, some curiosity, and nothing decided yet."
- **Acceptance:** as "Every piece" above.

### P7-47 — Win piece: drum roll 1, the pilot

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44, P7-45, P7-52
- **Files:** `assets/audio/win/drum_roll_1.mst`, `assets/audio/win/drum_roll_1.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo snare roll; tag `drums`; working title "Full Table".
- **Description:** "A circus tent holds its breath, then the whole audience jumps up and cheers."
- **Acceptance:** as "Every piece" above.

### P7-48 — Win piece: drum roll 2

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/win/drum_roll_2.mst`, `assets/audio/win/drum_roll_2.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo snare roll; tag `drums`; working title "Last Card Home".
- **Description:** "A parade turns into its home street: relief and pride after a long way."
- **Acceptance:** as "Every piece" above.

### P7-49 — Win piece: trumpets 1

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner
- **Files:** `assets/audio/win/trumpets_1.mst`, `assets/audio/win/trumpets_1.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo trumpet (`brass`); tag `trumpets`; working title "Kings in Order".
- **Description:** "A royal court takes its places one by one: solemn, dignified, and proud of the order."
- **Acceptance:** as "Every piece" above.

### P7-50 — Win piece: trumpets 2

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** P7-44; P7-25 and P7-47 accepted by the owner; P7-49
- **Files:** `assets/audio/win/trumpets_2.mst`, `assets/audio/win/trumpets_2.mid`, `assets/audio/manifest.toml`
- **Scope:** win structure; solo trumpet (`brass`); tag `trumpets`; working title "Royal Finish".
- **Description:** "Riders cross the finish line side by side: fast, out of breath, and laughing."
- **Acceptance:** as "Every piece" above.

### P7-51 — Remove the old loops and the placeholder

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** all nine pieces
- **Files:** `assets/audio/music/default.mst`, `assets/audio/music/default.mid`, `assets/audio/music/retro.mst`, `assets/audio/music/retro.mid`, `assets/audio/win/fireworks_1.mst`, `assets/audio/win/fireworks_1.mid`, `assets/audio/manifest.toml`, `assets/audio/README.md`, `build.rs`, `src/audio/**`, `crates/audio/src/library.rs` (the doc example), `xtask/src/mst/**`, `xtask/src/affected.rs`, `docs/tech/architecture.md`, `docs/tech/mst.md`, `docs/tech/sound.md`, `docs/tech/workflow.md`
- **Scope:** the old loops and the placeholder go, and the build fails when a music genre has no in-game piece.
- **Acceptance:** the `LEGACY` list and the placeholder fallback no longer exist; all checks pass.

### O-142 — Quick options: volume and sound off

- **Owner:** Small
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** none
- **Files:** `crates/tui/src/**`, `locales/**`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`, `docs/task_list/phase-7.md`
- **Scope:** two rows in the quick options window: Sound (on or off) and Master volume (slider). Off sets the master volume to 0 and on restores the last level. Both work at once and are saved at once for every game; the aids stay choices of the running game.
- **Acceptance:** both rows work by keyboard and by mouse, including a drag; the level returns after off and on, also when the window was closed in between; the aids of the running game are not saved by a sound change; the window fits 100 x 30 at every interface size.

## Static analysis (Codacy, 2026-12-01)

Codacy reported 30 "critical" security findings. Three independent triages (Kimi K3.1 Pro, DeepSeek V4.1 Flash,
GLM-5.3), checked by the orchestrator, agree:

- 28 × "Hardcoded tokens" (rule `codacy.yaml.security.hard-coded-tokens`) are false positives: `Token` (theme palette,
  stats status line, card-style manifest) is the semantic colour-slot enum, the MIDI `token:` the offending score word of
  a syntax error, `id-token: write` the OIDC permission that Pages deploys and build attestations require. Approach
  (owner, 2026-12-01): the 24 recurring findings are isolated in data-only files — the only two paths a new central
  `.codacy.yml` excludes; the 4 single ones are dismissed in the Codacy UI and recorded in the same file. Card O-129.
- 2 × "use defusedxml" in `xtask/fonts/build_font.py` are true but negligible: a developer-only tool that parses
  repository SVGs. CPython's expat refuses external entities and limits entity amplification (checked on CPython 3.14.7,
  expat 2.8.2), but the SVG contract needs no DTD, so the reader rejects one. Card O-128.

### O-128 — Font builder: reject a DOCTYPE or an entity in a glyph SVG

- **Owner:** Small
- **Priority:** P3. Codacy findings of 2026-12-01 (Bandit B405/B314, Semgrep `use-defused-xml`).
- **Depends on:** none
- **Files:** `xtask/fonts/build_font.py`, `xtask/src/fonts/tests.rs`
- **Scope:**
  - `read_root` reads the file as bytes and raises `BuildError(path, ...)` naming the rule when the document contains
    `<!DOCTYPE` or `<!ENTITY` (ASCII, case-insensitive), before `ET.parse`; the `ET.ParseError` → `BuildError` mapping
    stays.
  - No new dependency: `defusedxml` is not added to `xtask/fonts/requirements.txt` (all glyph SVGs are repository files
    and the style guide allows only `<svg viewBox>` and `<path d fill>`).
- **Acceptance:**
  - `cargo xtask fonts` on the current tree builds the same glyph set (the same `built … card glyph(s)` count) and a
    byte-identical font.
  - A glyph SVG with `<!DOCTYPE svg [<!ENTITY a "M0 0">]>` makes the command fail with one line that names the file and
    the rule, a non-zero exit code and no font written; covered by a test next to the existing font-builder tests
    (ignored like them when Python is missing).
  - The two Codacy XML findings may stay open (the import is unchanged); the PR says so, and the owner marks them as
    fixed by mitigation.

### O-129 — Hardcoded tokens: data-only files and one central `.codacy.yml`

- **Owner:** Small — every change is a mechanical move (one `impl` block, one enum plus a constructor, rewritten call
  sites) with no behaviour change, and the existing theme and MIDI tests cover both areas unchanged.
- **Priority:** P3. Codacy findings of 2026-12-01 (rule `codacy.yaml.security.hard-coded-tokens`, a regex over `*token*`
  names).
- **Depends on:** none (may land before or after O-128)
- **Files:** `.codacy.yml` (new, repo root), `crates/tui/src/theme/token_data.rs` (new),
  `crates/tui/src/theme/palette.rs`, `crates/tui/src/theme/mod.rs`, `xtask/src/midi/error.rs` (new),
  `xtask/src/midi/mod.rs`, `xtask/src/midi/parse.rs`
- **Scope:**
  - **One central exceptions file.** `.codacy.yml` (leading `---`, as the Codacy spec requires) is the single place
    every Codacy exception and its reason lives — no inline `nosemgrep` comments anywhere. Its
    `engines.<engine>.exclude_paths` lists exactly two paths, each a file, never a directory or a glob:
    `crates/tui/src/theme/token_data.rs` and `xtask/src/midi/error.rs`. The engine key (expected `opengrep`: Codacy
    replaced Semgrep with Opengrep in 2026-02, and the rule fires across Rust and YAML, so not Bandit or Pylint) is
    confirmed by the implementer against the Codacy docs and the tool name on the finding, and recorded in the PR.
    Every exclusion carries a YAML comment with the rule id and message, the excluded file, why it is a false positive
    (`Token` is the semantic colour-slot enum of the theme, not a credential; the MIDI `token` is the offending score
    word a syntax error quotes), the rule "this file holds only inert data; do not add logic here", the date 2026-12-01,
    and when to revisit (when the token set or the score syntax changes, or when Codacy offers pattern-level config).
    A comment block "dismissed in the UI" records the four single findings with file, line context, rule and reason, so
    the record stays central although the dismissal happens in the Codacy UI. The PR notes that adding a config file
    makes Codacy ignore the repository's UI "Ignored files" settings.
  - **Theme, 19 findings (`crates/tui/src/theme/palette.rs` lines 64-87, the `Token::ALL` array).** `Token::ALL`
    (palette.rs:63-88) and `Token::name` (the name table, palette.rs:90-118) move into a new data-only file
    `crates/tui/src/theme/token_data.rs`, an inherent `impl Token` block in another module of the crate, so every
    `Token::…` path keeps working. Only these two move: they are the same kind of pure per-variant data table, and the
    name table is one heuristic tweak away from the same findings. `from_name` (palette.rs:120-123) is logic and stays;
    the contrast pairs `TEXT_PAIRS`, `GRAPHIC_PAIRS`, `MARK_PAIRS` (palette.rs:155-195) stay too — they are the palette
    contract, not the token vocabulary, and Codacy did not flag them. `theme/mod.rs` declares the new module in its
    alphabetical list. The new file opens with a `//!` doc comment: data only, excluded from one Codacy engine in
    `.codacy.yml`, no logic here.
  - **MIDI, 5 findings (`xtask/src/midi/parse.rs` lines 163, 170, 203, 230, 238, the `token:` of `MidiError::Syntax`).**
    `MidiError` moves from `xtask/src/midi/mod.rs` (the enum at lines 15-41, the `Syntax` variant at 16-22) into a new
    `xtask/src/midi/error.rs` that holds only the error enum and one constructor, for example
    `MidiError::syntax(path, line, token, message)`, which builds the `Syntax` variant. `mod.rs` re-exports it
    (`pub use error::MidiError;`), so `crate::midi::MidiError` (`xtask/src/error.rs:13`) and `super::MidiError`
    (`write.rs`, `parse.rs`, `tests.rs`) keep their paths. `parse.rs` calls the constructor at all twelve
    `MidiError::Syntax { … }` sites (parse.rs:160-258), so no `token:` field literal remains there. The field name
    `token` stays — it is interpolated into the `#[error]` message of the variant (mod.rs:16) and is the natural parser
    term; renaming a field to dodge a regex is worse than isolation unless the new name is genuinely clearer, and here it
    is not. The implementer confirms this or justifies a rename in the PR. The struct literal in
    `xtask/src/midi/tests.rs:172` was never flagged and stays. `error.rs` opens with the same kind of `//!` doc comment
    as the theme file.
  - **Single findings, no isolation.** `crates/tui/src/screens/stats/status.rs:44` and
    `crates/tui/src/card_style/manifest.rs:139` (`Token` again) and `.github/workflows/site.yml:19`,
    `.github/workflows/release.yml:138` (`id-token: write`) are not isolated and not path-excluded: the owner dismisses
    them one by one in the Codacy UI with the reasons recorded in `.codacy.yml`. The workflow permission cannot move
    out — a reusable workflow still needs the caller job to grant `id-token: write` — and excluding workflow files would
    silence the workflow-injection rules, which have real value there.
  - The XML findings in `xtask/fonts/build_font.py` belong to O-128 and are out of scope here.
- **Acceptance:**
  - No behaviour change: `cargo xtask check --quick` passes, and the existing theme tests
    (`crates/tui/src/theme/tests.rs`, `manifest_tests.rs`) and MIDI tests (`xtask/src/midi/tests.rs`) pass unchanged.
  - The two excluded files hold no functions with logic beyond trivial constructors — `token_data.rs` two const data
    tables, `error.rs` the enum and the `syntax` constructor — and both open with the `//!` data-only doc comment.
  - Every excluded path in `.codacy.yml` exists and is a file; no directory, no glob; each exclusion has its comment with
    rule, reason, date and revisit condition.
  - The file sizes of AGENTS.md hold (`palette.rs` shrinks from 269 lines; each new file stays far below 300).
  - After merge the owner runs a Codacy analysis: the 24 isolated findings are gone, the 4 single ones are dismissed in
    the UI with the reasons from `.codacy.yml`, and the XML findings of O-128 are unaffected.

## Code quality: Codacy round 2, test helpers and the solver refactor (2026-12-01)

A jscpd measurement at Codacy's 40-token setting finds 5.6% duplicated lines across 646 clones, with at least one
clone in 314 of 638 files (49%: 178/271 test files and 136/367 production files). Codacy's repository duplication metric
is that share of files with a clone, and its file complexity is the sum of function complexities — so its F and E grades
reflect file size and cross-game clones rather than complex functions (maximum production CCN across `games/**` and
`solver/**` is 19, and zero files or functions break `AGENTS.md` limits). Owner rules stay unchanged: exceptions live
only in `.codacy.yml`, recurring false positives are isolated into a dedicated file before excluding that exact file,
single ones are dismissed in the Codacy UI and listed in `.codacy.yml`, and no new dependency is added without owner
consent.

Order of work:

1. Codacy round 2 and test deduplication (independent of the solver wave): O-130 (xtask temp dirs), O-131 (player site
   dictionaries) → O-132 (console/priority `unsafe` audit and UI dismissals); O-139 (TUI test support split and
   `headless` deduplication) → O-140 (TUI scroll-bar test helpers); O-133 → O-141 (core test card, deal and flow
   helpers).
2. Solver and engine refactor Wave 1 (before the phase-6/7 solver cards): O-133 (bounded finish DFS and core test card
   helpers), O-134 (`solver/mod.rs` dispatch, search path/solution helpers and Spider scoring) → O-135
   (`WeightedBestFirst` and stratified `Beam` in `solver/search/` before P6-17), and O-136 (engine transfer, hint and
   adjacency helpers before P7-10..P7-12).
3. Solver cards: the order in "Moved from phase 6", step 2 (decision T-60).
4. Solver refactor Wave 2 (after all solver cards, and before P7-10/P7-11): O-137, then P7-10 → P7-11.

### O-130 — xtask tests: one helper for unique temp directories

- **Owner:** Small
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (group C).
- **Depends on:** none
- **Files:** `xtask/src/test_support.rs` (new, `#[cfg(test)]`), `xtask/src/main.rs`,
  `xtask/src/{check_result,fonts,locale_diff,midi,preflight,version_scheme,worktrees}/tests.rs`, `.codacy.yml`
- **Scope:**
  - Add one `#[cfg(test)]` helper in `xtask/src/test_support.rs` that creates a unique temporary directory using the
    process ID, an atomic counter and collision-safe `create_dir` retries, with cleanup after use. No `tempfile`
    dependency.
  - Replace all seven direct `std::env::temp_dir()` test paths (`check_result/tests.rs:41`, `fonts/tests.rs:28`,
    `locale_diff/tests.rs:108`, `midi/tests.rs:191`, `preflight/tests.rs:32`, `version_scheme/tests.rs:70`,
    `worktrees/tests.rs:35`) with calls to the helper.
  - Exclude only `xtask/src/test_support.rs` in `.codacy.yml` under `engines.opengrep.exclude_paths`, with a YAML comment
    in the file's style (rule, exact file, why test-only temp roots are safe, date, revisit condition). Never exclude
    `xtask/src/**` or a glob.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; xtask test count unchanged.
  - Concurrent test runs cannot collide on shared fixed names; no direct `temp_dir()` calls remain in the seven listed
    test modules.
  - `.codacy.yml` excludes only the exact `xtask/src/test_support.rs` path with its comment; no `tempfile` dependency
    added.

### O-131 — Player site: dictionaries without a prototype

- **Owner:** Small
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (group E).
- **Depends on:** none
- **Files:** `docs/site/landing.js`, `docs/site/landing.test.js`
- **Scope:**
  - Define `LANGUAGES` and `BY_LANGUAGE_PART` as null-prototype tables (`Object.create(null)`) or guard every external
    lookup with own-property checks; keep the `Object.prototype.hasOwnProperty.call` guard in `pickLanguage`
    (`docs/site/landing.js:60`).
  - Have `render` (`docs/site/landing.js:74-83`) check that `code` is an own key of `LANGUAGES` and fall back to
    `DEFAULT_LANGUAGE` before reading language data.
  - Make fake DOM `attrs` null-prototype (`Object.create(null)`) in `docs/site/landing.test.js:33` and add regression
    tests for `__proto__` and `constructor` inputs to `pickLanguage` and `render`.
  - No behaviour change for valid locale selection and page links.
- **Acceptance:**
  - `node docs/site/landing.test.js` and `cargo xtask check --quick` pass; existing checks remain intact alongside the
    new regression cases.
  - Adversarial `__proto__`, `constructor` and unknown-code inputs cannot resolve inherited properties or throw in
    `pickLanguage` or `render`; normal locale selection and page links continue to work.

### O-132 — Audit the console and priority `unsafe` blocks; record the Codacy dismissals

- **Owner:** Medium
- **Priority:** P3. Codacy round 2 findings of 2026-12-01 (groups A, B, D and `landing.js`).
- **Depends on:** O-131 (only the `data.pages[index]` false positive stays in `landing.js`; O-128 already merged)
- **Files:** `src/console.rs`, `src/console/display.rs`, `src/console/font.rs`, `src/priority/system.rs`, `.codacy.yml`
- **Scope:**
  - Audit all 20 `unsafe` blocks across `src/console.rs`, `src/console/display.rs`, `src/console/font.rs` and
    `src/priority/system.rs`: verify every existing `// SAFETY:` rationale against pointer validity, buffer sizes (such
    as `GetConsoleProcessList` capacity 2 at `src/console.rs:69`), handle lifetimes, ABI/layout and return-value checks
    across Windows and Unix `cfg`s; fix any defect or strengthen incomplete rationales. Do not exclude these functional
    files in `.codacy.yml`.
  - Record the "dismissed in the UI" entries in `.codacy.yml` for: group A (`xtask/fonts/build_font.py:76-90` Python
    XML rules despite O-128's pre-parse `<!DOCTYPE`/`<!ENTITY` rejection), group B (each audited FFI block), group D
    (`std::env::current_exe` at `src/paths.rs:89` and `src/new_window.rs:88`, `std::env::args` at `src/main.rs:32` and
    `xtask/src/main.rs:43`), and `docs/site/landing.js:90` (`data.pages[index]` bounded `forEach` index over fixed local
    page paths). The owner dismisses them in the Codacy UI.
- **Acceptance:**
  - `cargo xtask check --quick` passes; no behaviour change beyond any safety defect fixed during the audit.
  - Every `unsafe` block in the four listed files has a verified `// SAFETY:` contract covering pointers, sizes, handles
    and return values; no functional file is path-excluded in `.codacy.yml`.
  - `.codacy.yml` records every UI dismissal entry with file, line context, rule/topic and rationale.

### O-133 — Core: deduplicate bounded finish DFS and consolidate core test card helpers

- **Owner:** Small
- **Priority:** P3. Code quality and solver refactor (Wave 1).
- **Depends on:** none
- **Files:** `crates/core/src/lib.rs`, `crates/core/src/test_support.rs` (new, `#[cfg(test)]`),
  `crates/core/src/games/finish.rs`, `crates/core/src/games/{golf,pyramid,tripeaks}/finish.rs`,
  `crates/core/src/games/{freecell,golf,klondike,pyramid,spider,tripeaks,yukon}/tests.rs`,
  `crates/core/src/solver/tests/cards.rs`, `crates/core/src/solver/{freecell,klondike,spider,yukon}/tests.rs`
- **Scope:**
  - Add `bounded_finish_dfs` in `crates/core/src/games/finish.rs` and replace the three copied 5,000-node non-stock DFS
    loops in `games/{golf,pyramid,tripeaks}/finish.rs`, keeping exact move order and `verified_finish`.
  - Add `crates/core/src/test_support.rs` (`#[cfg(test)]`) with shared `card()`, `cards()` and `normalized()` helpers,
    removing the 8 copies of `card()`/`cards()` in `games/*/tests.rs` and `solver/tests/cards.rs` and the 4 copies of
    `normalized()` in `solver/{freecell,klondike,spider,yukon}/tests.rs`.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; core unit-test count unchanged; `forced_finish()` outputs unchanged; 0 lint
    warnings.

### O-134 — Solver: clean `solver/mod.rs` dispatch, share search helpers and split Spider scoring

- **Owner:** Small
- **Priority:** P3. Code quality and solver refactor (Wave 1 — before `P6-14`, `P6-17`, `O-115`).
- **Depends on:** none
- **Files:** `crates/core/src/solver/mod.rs`, `crates/core/src/solver/search/{mod,best_first}.rs`,
  `crates/core/src/solver/spider/{steps,multi,multi_moves}.rs`
- **Scope:**
  - Extract `solve_model<M: Model>` in `crates/core/src/solver/mod.rs` (`search_deal` CCN 16 → ≤ 9) while keeping static
    `<M: Model>` dispatch (no `dyn Model` on inner loops).
  - Expose `search::path_to` and `search::solution` in `crates/core/src/solver/search/mod.rs` and remove the duplicate
    `path_to_node`, `path_to_history` and `build_solution` copies in `spider/multi.rs` and `spider/multi_moves.rs`.
  - Split `spider/multi_moves.rs:score_candidate` (CCN 19 → ≤ 8, e.g. `validate_target` and `classify_run_score`) and
    `spider/steps.rs:score_run` (CCN 14 → ≤ 7).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; identical verdicts and exact node counts on `solver/tests/api.rs` (`WINNABLE`,
    `UNWINNABLE`) and recorded seeds 0-49; `solver_perf.rs` average time not slower than +5%; split scoring functions
    at CCN ≤ 8.

### O-135 — Solver: promote `WeightedBestFirst` and stratified `Beam` to `solver/search/`; split `scan_column`

- **Owner:** Medium
- **Priority:** P3. Code quality and solver refactor (Wave 1 — before `P6-17`).
- **Depends on:** O-134
- **Files:** `crates/core/src/solver/search/{mod,weighted_best_first,beam}.rs` (`weighted_best_first.rs` and `beam.rs`
  new), `crates/core/src/solver/spider/{multi,multi_moves,heuristic,mod}.rs`
- **Scope:**
  - Move generic `weighted_best_first` (`WeightedConfig`) and `beam` (`BeamConfig` with a `stratum` key function) from
    `solver/spider/multi.rs` into `crates/core/src/solver/search/`, keeping static `<M: Model>` dispatch and exact
    `seen_with_budget` allocation semantics (reserving `limit.saturating_sub(used)` per phase in `multi.rs`).
  - Remove the duplicate `multi_moves::may_finish` and split `spider/heuristic.rs:scan_column` (CCN 11 → ≤ 6).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; identical Spider 1/2/4 verdicts and exact `WINNABLE` node counts (`SPIDER_2`
    3579, `SPIDER_4` 12756) and seeds 0-49 vs `T-29`; `solver_perf.rs` Spider average time not slower than +5%;
    `spider/multi.rs` ≤ 100 LOC.

### O-136 — Core engine: share pile transfer, hint rule scan and rank-adjacency helpers

- **Owner:** Medium
- **Priority:** P3. Code quality and engine refactor (Wave 1 — before `P7-10..P7-12`).
- **Depends on:** none
- **Files:** `crates/core/src/games/mod.rs`, `crates/core/src/games/{freecell,klondike,yukon,spider}/{rules,moves}.rs`,
  `crates/core/src/games/{golf,tripeaks}/{mod,rules}.rs`
- **Scope:**
  - Share `check_pile_transfer`, `split_transfer`, `transfers_from`, `first_matching_hint` and `ranks_adjacent_with` in
    `crates/core/src/games/mod.rs`.
  - Split `accepts` in `games/{freecell,klondike,yukon}/rules.rs` (CCN 12/11/10 → ≤ 6) into per-target helpers
    (`accepts_foundation`, `accepts_tableau`, `accepts_cell`).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes (including `flows/*` and `playout.rs`); identical `legal_moves()`, `apply()`
    errors and `hint()` on seeds 0-49; all `rules.rs` max function CCN ≤ 7.

### O-137 — Solver: shared parts, smaller positions, the curated table again

- **Owner:** Medium
- **Priority:** P3. Code quality and solver refactor (Wave 2, the last solver card; before `P7-10..P7-11`). It takes in
  the former O-138 (decision T-60).
- **Depends on:** O-134, P6-14, P6-15, P6-16, P6-17, P7-13, P7-55, P7-56
- **Files:** `crates/core/src/solver/{foundations,board}.rs` (new), `crates/core/src/solver/face.rs`,
  `crates/core/src/solver/{klondike,yukon,freecell}/{mod,position,steps}.rs`,
  `crates/core/src/solver/{pyramid,tripeaks}/position.rs`, `crates/core/src/curated/table.rs`,
  `crates/core/tests/curated_seeds.rs`, tests
- **Scope:** three PRs.
  - **Shared loading and foundations:** `Foundations` (`from_piles`, `accepts`, `top`, `slot`, `index_for`, `place`,
    `lift`, `is_safe_alternating`, `is_safe_by`) in `foundations.rs` and `load_columns` in `face.rs`. One `settle_once`
    for the column and cell loops of Klondike, FreeCell and Yukon, with the same loop order and `is_safe` semantics.
  - **Shared columns and steps:** const-generic `Columns<const COLS: usize, const CAP: usize>` and
    `Talon<const CAP: usize>` in `board.rs` with the capacities of each game (`20` Klondike, `24` FreeCell, `52` Yukon)
    and `u8` lengths; the step builders of Klondike and Yukon (`direct`, `placements`, `retreats`) and the `covers` table
    generator of Pyramid and TriPeaks. Steps are sorted in the output buffer, without extra allocations.
  - **Curated table:** generated again with the final solvers, because draw 3 seed 22 ("easy") needs 33 times the default
    budget, and because the depth-first pass of P7-55 changes both measures of the score in T-49: the positions (E) and
    the length of the solution (L). Check on some deals of each level that the order still makes sense to a player; if
    it does not, propose another measure in the report instead of changing T-49. Then `PROOF_BUDGET_FACTOR` in `curated_seeds.rs` goes away.
- **Acceptance:**
  - The first two PRs change no behaviour: identical verdicts and exact node counts across all variants and options on
    the recorded seeds; `size_of::<Position>()` not larger than before (asserted in tests); `solver_perf.rs` average time
    not slower than +5%.
  - Every `solver/*` file sum-CCN ≤ 30, max function CCN ≤ 8, `from_piles` and `settle_once` CCN ≤ 6, cross-module
    duplication < 15%.
  - Every curated deal is proven at the default budget.

### O-139 — TUI test support: split the file and remove the copy in `headless`

- **Owner:** Medium
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** none
- **Files:** `crates/tui/src/lib.rs`, `crates/tui/src/test_support/mod.rs` (replacing `crates/tui/src/test_support.rs`
  with focused submodules), `crates/tui/src/headless/mod.rs`, shared doubles module under
  `#[cfg(any(test, feature = "dev"))]`
- **Scope:**
  - Split `crates/tui/src/test_support.rs` (584 raw lines) into focused submodules under `crates/tui/src/test_support/`,
    each below 300 lines, with `test_support/mod.rs` re-exporting all existing public test helpers so caller paths stay
    unchanged.
  - Extract the duplicated doubles shared with `crates/tui/src/headless/mod.rs` (`SharedStorage`/`SharedMemoryStorage`,
    recording clipboard wrapper, `sound_styles`/`default_sound_styles`) into one module compiled under
    `#[cfg(any(test, feature = "dev"))]` (respecting that `headless` is under feature `dev` and `test_support` under
    `cfg(test)`).
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes (both default tests and `--features dev`); TUI test count unchanged.
  - Every new or modified file in `test_support/` and `headless/` is under 300 lines; the 47-line clone pair between
    `test_support` and `headless/mod.rs` is removed; 0 lint warnings.

### O-140 — TUI tests: shared scroll-bar test helpers

- **Owner:** Small
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** O-139
- **Files:** `crates/tui/src/test_support/**` (scroll-bar helper submodule),
  `crates/tui/src/screens/game_select/fold_scroll_tests.rs`, `crates/tui/src/screens/settings/tests/scrollbar.rs`
- **Scope:**
  - Extract one shared scroll-bar test helper set (`bar_x`, `bar_column`, wheel dispatch, focused-row lookup and harness
    setup) into `crates/tui/src/test_support/` and use it in both `fold_scroll_tests.rs` and `settings/tests/scrollbar.rs`,
    removing the 72-line clone pair.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; TUI test count unchanged; no duplicated `bar_x`/`bar_column` helpers remain
    between the two modules; 0 lint warnings.

### O-141 — Core tests: shared deal and flow helpers

- **Owner:** Small
- **Priority:** P3. Code quality and test deduplication (2026-12-01).
- **Depends on:** O-133
- **Files:** `crates/core/src/test_support.rs`, `crates/core/src/games/{klondike,spider,golf,tripeaks}/tests/deal.rs`,
  `crates/core/tests/flows/common.rs`, `crates/core/tests/flows/{golf,tripeaks}.rs`
- **Scope:**
  - Add shared deal-check helpers (pile-order/length assertions, unique deck checks, seed determinism checks) to
    `crates/core/src/test_support.rs` (from O-133) and call them from `games/{klondike,spider}/tests/deal.rs` and
    `games/{golf,tripeaks}/tests/deal.rs`.
  - Move the duplicated `pile_len`, `waste_top` and stock/restore checks from `crates/core/tests/flows/golf.rs` and
    `crates/core/tests/flows/tripeaks.rs` into the existing `crates/core/tests/flows/common.rs`.
  - No behaviour change.
- **Acceptance:**
  - `cargo xtask check --quick` passes; core unit-test and integration-test counts unchanged; the listed deal and flow
    clone pairs are removed; 0 lint warnings.

### O-157 — Settings: `p` on "Fades on a win" plays the fade itself

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-04.
- **Depends on:** O-144
- **Files:** `crates/tui/src/screens/settings/listen.rs`, `crates/tui/src/audio/**`, `crates/audio/src/**`, `src/` (the sound adapter),
  `locales/*/settings.toml` (only if the description changes), tests
- **Problem:** the row "Fades on a win" decides how the music and the win piece meet, and the player cannot hear that without
  winning a game.
- **Scope:**
  - `p` on the row plays a short sequence: music, its fade, the win piece, and the music that fades in again. With the setting
    off, it plays the same sequence without the fades, so both can be compared.
  - It uses the same fade code as a real win, not a copy. Leaving the row or the screen, or `p` again, stops it, and the music
    of the game is then as it was before.
- **Acceptance:** tests of the order of the sequence with the setting on and off, and of the stop. The PR names the steps with
  which the owner can listen to it.

## Interface inventory (2026-12-03)

O-153, O-154 and O-155 moved to phase 8 on 2026-12-04 and keep their IDs.

### O-156 — Shortcuts work with Caps Lock on

- **Owner:** Medium
- **Priority:** P1. Owner report 2026-12-03.
- **Depends on:** none
- **Files:** `crates/tui/src/input.rs`, `crates/tui/src/input/**`, `crates/tui/src/app.rs`,
  `crates/tui/src/app/{event,menu_cues,caps_lock_tests}.rs`, `crates/tui/src/screens/game_select.rs`,
  `crates/tui/src/test_support/**`, `src/dev_bridge/input_map.rs`, `tests/integration/**`, `docs/tech/architecture.md`,
  `docs/tech/dev-bridge.md`, `docs/task_list/{phase-7,README}.md`
- **Problem:** a key is compared with its case. With Caps Lock on, `h` arrives as `H` and does nothing, and `r` arrives as
  `R` and means Restart instead of Redo.
- **Scope:**
  - Before a key is looked up, its letter follows Shift and not Caps Lock: upper case with Shift for the letters that have
    an own meaning with Shift (`R`, `W`, `X`), lower case otherwise. Ctrl+Shift stays as it is.
  - Typed text (search, seed) keeps its case.
  - The test helpers and the dev bridge send Shift with an upper-case letter, as a terminal does.
  - Limit, to be named in the documentation: a Unix terminal reports only the letter, so there `r`, `w` and `x` with
    Caps Lock on still act as with Shift.
- **Acceptance:** tests on the board (`H` without Shift is a hint, `R` without Shift is redo, `R` with Shift is restart),
  in the statistics (`w` and `W`), in the win dialog (`x` and `X`) and in a text field (the case is kept).

## Test review (2026-12-03)

Owner request 2026-12-03, decision T-58. This phase only reviews and measures; no test and no code changes. Phase 8 changes
the architecture, e2e and integration tests (P8-22). What happens to the unit tests is decided after P7-54.

State on 2026-12-03, counted by `#[test]`: 16 architecture tests, 6 e2e tests and 48 integration tests in `tests/`, of about
2,760 in the repository. About 1,690 are in `crates/tui` (845 in `screens/`, 311 in `widgets/`, 174 in `app/`) and about 500
in `crates/core`.

### P7-53 — Test review: architecture, e2e and integration tests

- **Owner:** Medium (analysis only, no cargo)
- **Priority:** P2. Owner request 2026-12-03.
- **Depends on:** P7-43
- **Files:** `docs/tech/test-review.md` (new)
- **Scope:** every test in `tests/architecture`, `tests/e2e`, `tests/integration` and `crates/core/tests`.
  - For each test: what fault it catches, and one verdict: keep, improve, merge, move to another level, or remove. "Remove" names the test that catches the same fault.
  - What is missing: the boundaries in `AGENTS.md` and `architecture.md` that no architecture test holds; the paths from the start of the program to a saved and resumed game that no e2e or integration test covers; the migrations and errors of the storage.
  - Tests that can fail by chance: real time, threads, order, shared files, the machine.
  - The E2E harness P7-01 stays in phase 9. The review says which gaps wait for it and which do not.
  - Rules for the later review of the unit tests: when a test is kept, merged or removed.
- **Acceptance:** every test has a verdict with a reason; every gap names a fault a player or a developer would meet; the proposed changes are ordered by value and are ready to become the scope of P8-22.

### P7-54 — Test review: where the time of the unit tests goes

- **Owner:** Medium (the only card that runs cargo at that time, or the measurements are worthless)
- **Priority:** P2. Owner request 2026-12-03.
- **Depends on:** P7-53
- **Files:** `docs/tech/test-review.md`
- **Scope:**
  - Split the time of `cargo xtask check --quick` and of `check --pr` in CI: compiling, linking, running. Do the same for each package and each test binary. Compare a first build with a build after a small change in `core`, `tui` and `audio`.
  - The time of the single tests: the slowest 50, and the sum per module. Measure in the dev profile that `check` uses, three runs, with the machine, the number of threads and the spread.
  - Why the slow ones are slow: repeated renders, every locale times every theme times every size, solver searches, synthesis, waiting, files. Say which of them test different things and which repeat the same one.
  - The e2e, architecture and integration tests get their times in the table of P7-53.
  - Proposals with the expected gain in seconds and what is lost: fewer combinations, a shared fixture, another profile, fewer test binaries, tests that run only in CI.
- **Acceptance:** every number comes from a command that is named; the proposals are ordered by seconds saved; none removes the only test of a fault; the report says how much can be gained without removing any test.

## Done before the 2026-11 replan

### O-30 — Player site: screenshots, both languages, latest release, build from source

- **Owner:** Sonnet
- **Depends on:** —
- **Files:** `docs/site/**`, `xtask/**` (a screenshot command), `.github/workflows/release.yml` (site job only),
  `docs/tech/workflow.md`, `README.md` (install section only)
- **Scope:** owner request 2026-11-19: the GitHub Pages site (`docs/site`, mdBook) becomes a real landing page:
  several screenshots and a few short animations of the game (generated reproducibly from the TUI, e.g. by an
  `xtask` command that renders scripted scenes to SVG; vector per AGENTS.md), English and Polish with a language
  switch on every page, a link to the newest build (pre-releases included, injected at build time), and for
  Windows, Linux and macOS how to download the latest source with `curl` in a terminal and build it, stating that
  Rust (rustup, the toolchain in `rust-toolchain.toml`; on Windows the MSVC Build Tools) is required.
- **Acceptance:** `mdbook build docs/site` succeeds locally; the screenshots regenerate with one command; every
  page exists in both languages; the build commands verified on Windows (say how) and written for Linux and
  macOS; the release link resolves to the newest pre-release.
- **Done:** #110
- **Scope added (owner, 2026-11-19):** the build instructions use the `release` branch; a Features section (themes, High Contrast for low vision, color never the only signal, languages); the main README rewritten as a GitHub landing page.
- **Deviation (accepted):** `xtask` depends on the workspace crates `oxysol-tui`, `oxysol-core` and `ratatui` for the screenshot command; animations are CSS-animated SVG; the rules pages link to the English wiki; Linux and macOS commands are marked not verified.
