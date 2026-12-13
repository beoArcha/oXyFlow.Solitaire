# One place that knows the games, their variants and their options

Card O-185, decision T-87. Analysis only: nothing in the code changes with this document. The code was read at commit
`b6f9fd97` (2026-12-12). The Rust sketches show the shape of the types; they were not compiled, except the one in section 13.

## Abstract

The owner asks why the program has several lists of games when one list of families and variants should be enough, with the
details and the options in the configuration of each game.

**The finding.** The program has one good list of facts, `Variant::spec()`, and most of the board already asks it. Around it
stand 27 places that repeat something another place knows, and 32 places that hold real knowledge about a game,
but each in its own file. T-72 made the copies safe (the compiler finds most of them). It did not remove them, and it did not
touch the options, the solver or the texts.

**Two gaps matter today.** A new variant that is left out of `Variant::ALL` compiles, passes the tests and is missing from
the menu. And the card for the next game, P8-05 (Canfield), names far fewer files than a new family needs: today that is 19
existing files. The newest list is from the same day as this analysis: the achievements per family (O-160) added the eight
families to two more files.

**The proposal.** Every family describes itself in its own folder: its variants, its rules, its options, its way to deal and
its solver. One exhaustive `match` leads from the name of a family to its description, so a forgotten game stays a compile
error. The interface keeps one table of its own per family, variant and option, because the core may not know texts. A new
family then changes 7 existing files instead of 19. A catalog that is built at run time and injected everywhere is possible,
but it trades compile errors for run-time errors and gives nothing back while the set of games is fixed. Injection is used
where it pays: in the code that walks through all games.

**Decided on 2026-12-12 (T-88):** design C with a trait, in seven cards; section 13 has the owner's answers and the shape.

**The price** is nine small cards. Three of them should come before P7-13.

## Contents

- [1. Why there are several lists: the short answer](#1-why-there-are-several-lists-the-short-answer)
- [2. Inventory: every place that lists games, variants or options](#2-inventory-every-place-that-lists-games-variants-or-options)
- [3. What T-72 solved and what it left](#3-what-t-72-solved-and-what-it-left)
- [4. Judgement: what goes, what is derived, what stays a match](#4-judgement-what-goes-what-is-derived-what-stays-a-match)
- [5. Limits that every design must keep](#5-limits-that-every-design-must-keep)
- [6. Design A: finish the tables of T-72](#6-design-a-finish-the-tables-of-t-72)
- [7. Design B: a catalog built at run time and injected](#7-design-b-a-catalog-built-at-run-time-and-injected)
- [8. Design C: each family describes itself, the compiler checks the list](#8-design-c-each-family-describes-itself-the-compiler-checks-the-list)
- [9. Which design patterns earn their place](#9-which-design-patterns-earn-their-place)
- [10. Measure: files to touch today and in each design](#10-measure-files-to-touch-today-and-in-each-design)
- [11. Proposal: design C in nine small cards](#11-proposal-design-c-in-nine-small-cards)
- [12. Questions for the owner](#12-questions-for-the-owner)
- [13. The owner's answers and the shape with a trait (T-88)](#13-the-owners-answers-and-the-shape-with-a-trait-t-88)

## 1. Why there are several lists: the short answer

There are three different reasons, and only the first is a mistake.

1. **Copies.** The eight families are written as an enum five times: `Variant`, `VariantWire`, `GameFamily`, `GameGroup` and
   `Rules`. Nothing needs five. They come from different cards, and each card made a type of its own.
2. **Real knowledge in separate files.** The node budget, the solver search, the options a variant takes, the board layout and
   the star in the menu are facts about a game. They are stated once, but each by its own `match` somewhere else. To learn what
   Golf is, you open twelve files.
3. **Layers.** The core may not know a text key, and the interface may not know a rule. So there will always be one table per
   layer: what the game is (core), how it is shown (interface), and the rules text of the export (program). One structure in
   one file would break the crate boundaries of `AGENTS.md`.

The goal is therefore: one list of names, one description per layer, no copies.

## 2. Inventory: every place that lists games, variants or options

Each row is one place, or one group of lines that do the same thing. The kinds are:

- **list**: the source itself, from which the others should follow;
- **copy**: repeats what another place already says;
- **derived**: asks the source, so a new game needs no change here;
- **real**: knowledge about a game that stands nowhere else.

Paths are shortened: `core/` is `crates/core/src/`, `tui/` is `crates/tui/src/`, `rules-window/` is
`crates/tui/src/widgets/overlay/how_to_play/`.

### 2.1 Core: the engine and the games

| # | Place | What it says | Who asks | Kind |
|---|---|---|---|---|
| 1 | `core/game.rs:248` `enum Variant` | 8 families, 6 of them with a rule set; 21 variants | everything | list |
| 2 | `core/game.rs:163` `struct GameOptions` and `DEFAULT` (`:182`) | 7 options with their defaults | sessions, storage, settings | list |
| 3 | `core/game.rs:307` `Variant::ALL` | the 21 variants again, typed by hand | menu, statistics, achievements, xtask, about 50 test files | copy |
| 4 | `core/game.rs:261` `VariantWire` and its `match` (`:285`) | the 8 families again, to read an old `"free_cell"` | serde | copy |
| 5 | `core/game/variant_spec.rs:15` `enum GameFamily` | the 8 families without their rule sets | layout, menu, rules window | copy |
| 6 | `core/game/variant_spec.rs:28` `GameFamily::ALL` | the 8 families once more, in menu order | menu | copy |
| 7 | `core/game/variant_spec.rs:173` `Variant::spec()` | name, slugs, deck, stock, reserve, runs, foundations | 13 production files | real |
| 8 | `core/game.rs:193` `GameOptions::for_variant` | which options belong to which variant | `session.rs:100`, `storage/sqlite.rs:249` | real |
| 9 | `core/game.rs:385` `deal_with` | which type deals a variant | `session.rs:100`, solver | real |
| 10 | `core/game.rs:90` `FreeCellCells::ALL`, `count`, `from_count` | the four values of one option | FreeCell setup, tests | copy |
| 11 | `core/solver/mod.rs:71` `default_budget` | node budget per variant, none for Scorpion | `SolveBudget`, `has_model` | real |
| 12 | `core/solver/position_search.rs:18` `search_from_piles` | model and strategy per family | `solver/mod.rs:200` | real |
| 13 | `core/solver/position_search.rs:87` `solve_spider` | plain search for 1 suit, pruned for 2 and 4 | row 12 | real |
| 14 | `core/notation/pile.rs:123,127`, `notation/moves.rs:88,101` | cell or reserve, pair or transfer | move notation, export | derived |
| 15 | `core/notation/pile.rs:135` `position_name` | TriPeaks says "peak", the rest "pyramid" | export guide | real |
| 16 | `core/achievements/counters.rs:22` `variant_name` | counter keys from the stable name | storage | derived |
| 16a | `core/achievements/registry.rs:18-25,70-81,133-164` | the 8 families three times: id, rule, entry with icon | `REGISTRY` | copy |
| 16b | `core/achievements/rules.rs:40` `EveryVariant` | the variants of one family, or all | rows 16a | derived |
| 17 | `core/curated/table.rs:10` `TABLE` | 15 proven seeds per variant, generated | "New game from seed" | real |
| 18 | `core/games/klondike/rules.rs:28` `draw_size` | draw 1 or 3 cards | Klondike | real |
| 19 | `core/solver/klondike/position.rs:128` | draw 1 or 3 cards, again | Klondike solver | copy |
| 20 | `core/games/spider/mod.rs:70` | suits of the two decks | Spider | real |
| 21 | `core/games/pyramid/mod.rs:82,138` | passes, and when the game is won | Pyramid | real |
| 22 | `core/games/yukon/setup.rs:35,46` | building rule and deal per rule set | Yukon, Yukon solver | real |
| 23 | `core/games/scorpion/setup.rs:47,55` | empty column and deal per rule set | Scorpion | real |
| 24 | `core/games/yukon/setup.rs:57`, `scorpion/setup.rs:63` `has_stock` | the fact `spec().stock` also states | Yukon, Scorpion | copy |
| 25 | `core/games/scorpion/setup.rs:9` `EmptyColumn` | the same enum as `core/rules.rs:83` | Scorpion | copy |
| 26 | `core/games/freecell/setup.rs:26-84` | columns, cells, fill, building rule per rule set | FreeCell, its solver | real |
| 27 | `core/solver/freecell/mod.rs:46`, `layout.rs:72` | "Classic, or the other three" | FreeCell solver | copy |
| 28 | `core/solver/freecell/mod.rs:193` | packed layout per rule set and cell count, ends in `_` | FreeCell solver | real |
| 29 | `core/solver/pyramid/position.rs:87` | Classic must clear the stock too | Pyramid solver | real |
| 29a | `core/games/mod.rs:3-12`, `core/solver/mod.rs:15-29`, `core/lib.rs:20-24` | the modules of the games, the exported types | the compiler | real |
| 29b | `core/games/{klondike,spider,freecell,golf,tripeaks}/`, such as `klondike/mod.rs:54,87` | each game reads its own options | the game | real |

Row 29a is a list that Rust itself needs; a new folder has to be named once. Row 27 is a copy because
`FreeCellRules::build()` already answers the question (alternating colours or same suit). Row 17 is called real because a
measured seed can come from nowhere else; its key could be simpler (card 8).

### 2.2 Interface

| # | Place | What it says | Who asks | Kind |
|---|---|---|---|---|
| 30 | `tui/screens/variant_ui.rs:19` `variant_ui` | 4 text keys and "slow to prove" per variant | menu, board, `tui/solver.rs:180` | real |
| 31 | `tui/screens/game_select/catalog.rs:10,23` `Family` | a wrapper around `GameFamily`, same order | `rows.rs:129` | derived |
| 32 | `tui/screens/game_select/catalog.rs:29` `title_key` | heading per family | `rows.rs:23` | real |
| 33 | `tui/screens/game_select/catalog.rs:48` `is_popular` | star per family | `list/draw.rs:79` | real |
| 34 | `tui/settings/modes.rs:37` `GameGroup` | favourites and the 8 families again, saved in the settings | `settings.rs:170` | copy |
| 35 | `tui/settings/modes.rs:51` `from_family` | `GameFamily` to the same name | `catalog.rs:43` | copy |
| 36 | `tui/screens/game_select/rows.rs:119`, `catalog.rs:58` | the menu, built from both `ALL` lists | `game_select.rs:203` | derived |
| 37 | `rules-window/state.rs:50` `enum Rules` | the 8 families again | the rules window | copy |
| 38 | `rules-window/state.rs:63` `Rules::ALL` | and again, in tab order | `view.rs:98` | copy |
| 39 | `rules-window/state.rs:75` `from_family` | `GameFamily` to the same name | `state.rs:90` | copy |
| 40 | `rules-window/state.rs:94` `name_key` | tab name per family | `view.rs:93` | real |
| 41 | `rules-window/pages.rs:34` `page` | page per family | `content.rs:194` | real |
| 42 | `rules-window/pages/data.rs:10-216` | the 8 pages: text keys and controls | row 41 | real |
| 43 | `rules-window/pages/resolve.rs:10` `resolve_key` | lines that change with an option, 5 families | `content.rs:120` | real |
| 44 | `rules-window/view.rs:98`, `state.rs:205` | tabs and cycling over `Rules::ALL` | the rules window | derived |
| 45 | `tui/layout/mod.rs:162` | pyramid, peaks or columns | every board frame | real |
| 46 | `tui/layout/columns.rs:283` | the waste is fanned for Klondike draw 3 only | row 45 | real |
| 47 | `tui/screens/stats/summary.rs:92`, `stats/format.rs:212` | statistics over `Variant::ALL` | statistics | derived |
| 48 | `tui/widgets/overlay/mod.rs:168`, `nav.rs:43` | Klondike when no game is open, stated twice | rules window, help | real |
| 49 | `tui/screens/settings/game_option_rows.rs:20` `GameOptionField` | the 7 options again, as an enum | settings | copy |
| 50 | same file `:33` `ALL` | and again; tests only | settings tests | copy |
| 51 | same file `:10,11` `PASSES`, `CELLS` | the values of two options again | row 54 | copy |
| 52 | same file `:44,57` | label and description key per option | `options.rs:262`, `descriptions.rs:90` | real |
| 53 | same file `:70` `indent` | 0 for all seven | `options.rs:115` | copy |
| 54 | same file `:117` `changed` | the next value of each option, field by field | `change.rs:85` | copy |
| 55 | same file `:83,140,148` | text key of every value | `values.rs:136` | real |
| 56 | `tui/screens/settings/tab_fields.rs:77-83` | the 7 options again, as rows of a tab | `tabs.rs:80` | copy |
| 57 | `tui/screens/board/header.rs:56` `option_facts` | the options again, and which value is the default | `header.rs:128` | copy |
| 58 | `tui/solver.rs:172` `solver_covers` | has a model and default options | menu, board, statistics | derived |
| 59 | `tui/screens/board/{guidance,marks,moves,moves_reasons,now}.rs`, `moves_panel/entries.rs`, `tui/announce.rs`, `widgets/guide/keys.rs` | read `spec()` for stock, reserve, runs, pairs | the board | derived |
| 59a | `tui/events/achievements.rs:41-79` | name and condition key of the 8 family achievements | notices, Achievements screen | copy |

Row 57 also holds real text keys. It counts as a copy because of its structure: the list of options and their defaults. Rows
16a and 59a are copies in the same way: the id and the keys follow from the stable name of the family, and only the icon is new
knowledge.

### 2.3 Program, development tools and xtask

| # | Place | What it says | Who asks | Kind |
|---|---|---|---|---|
| 60 | `src/snapshot/rules.rs:9-16,19` | short rules text per family | export | real |
| 61 | `src/snapshot/build.rs:47`, `snapshot/file.rs:48` | the stable name | export | derived |
| 62 | `src/dev_bridge/input_map.rs:73` | `Variant::from_slug` | `start` of the bridge | derived |
| 63 | `dev/mcp-server/src/tools.rs:21` | 15 of the 21 variants in a description | MCP clients | copy |
| 64 | `xtask/src/curated_seeds/mod.rs:64` | scans `Variant::ALL` | `cargo xtask-art` | derived |
| 65 | `xtask/src/curated_seeds/render.rs:40` `variant_expr` | Rust path of every variant | row 17 | copy |
| 66 | `xtask/src/curated_seeds/render.rs:54` `rules_type` | name of every rule set type | row 17 | copy |
| 67 | `xtask/src/screenshots/stills.rs:18-27,37` | the 10 variants shown on the site | `cargo xtask-art` | real |
| 68 | `xtask/src/screenshots/labels.rs:5` | alternative texts in English and Polish; 8 of the 10 games only repeat the name from `locales/` | the site | copy |

### 2.4 Tests

| # | Place | What it says | Kind |
|---|---|---|---|
| 69 | `core/game/tests.rs:28` | the number 21 | copy |
| 70 | `core/game/tests.rs:34` | the saved form of all 21 variants | real |
| 71 | `core/game/variant_spec_tests.rs:132,140,146` | waste moves, runs and foundations per family, a second opinion on row 7 | real |
| 72 | `core/solver/tests/contract.rs:45`, `models.rs:20`, `late_positions.rs:53` | what each model promises; how a test builds it | real |
| 73 | `core/solver/tests/engine.rs:28` `dealt` | `deal_with` again, to get a game that can be copied | copy |
| 74 | `crates/core/tests/solver_memory.rs:90` | sizes of the nodes per variant | real |
| 75 | `crates/core/tests/solver_perf.rs:20-49` | 18 variants in 7 groups | copy |
| 76 | `crates/core/tests/flows/golden.rs:286`, `playout/kinds.rs:243`, `playout/contract.rs:116` | pinned deal, moves and seeds per variant | real |
| 77 | `crates/core/tests/playout/contract.rs:77` `family_of` | `Variant::family()` again | copy |
| 78 | `crates/core/tests/playout/options.rs:6` | every option, checked by taking the struct apart | copy |
| 79 | `src/snapshot/tests.rs:20` `FAMILIES` | one variant per family | copy |
| 80 | `tui/screens/board/tests/{frame,guide_window,layout,moves_panel}.rs` `GAMES` | the same 4 variants, four times | copy |
| 80a | `core/solver/tests/contract.rs:199`, `late_positions.rs:208`, `crates/core/tests/playout/main.rs:14` | one test function per family; they run in parallel | copy |
| 80b | `core/game/tests.rs:150`, `rules-window/options_tests.rs:157,182,248` | all 7 options with a value that is not the default | copy |
| 80c | `core/solver/tests/api.rs:11-28`, `core/solver/yukon/tests.rs:12` | constants for 18 variants, and the 5 Yukon rule sets | copy |
| 80d | `core/solver/tests/api.rs:31,61`, `tui/screens/settings/tests/hints.rs:35` | pinned deals, and the order of the settings rows | real |
| 80e | `core/achievements/tests.rs:225` `family_id` | the id per family, exhaustive, so that row 16a is checked | real |

Tests that only pick a few games as samples are not listed (`tui/layout/scale_tests.rs:201`,
`tui/screens/board/tests/low_vision.rs:38`, `tui/widgets/card/tests/board.rs:68`, `tests/integration/autosave.rs:19` and
others). They are a choice, and a new game does not have to join them. In row 80a the Scorpion family has no solver test
because it has no solver.

### 2.5 Texts and documents

| # | Place | What it says | Kind |
|---|---|---|---|
| 81 | `locales/*/common.toml` `[variant]` | 21 names, 9 languages | real |
| 82 | `locales/*/menu.toml` `[family]`, `[game_hint]` | 8 headings, 13 one-line hints | real |
| 83 | `locales/*/rules.toml` `[game]` | the 8 family names a second time, for the tabs | copy |
| 84 | `locales/*/rules.toml`, one section per family | the rules pages | real |
| 85 | `locales/*/board.toml` `[guide.goal]` | 4 goal texts for 5 families; the other 3 use a text of `rules.toml` | real |
| 85a | `locales/*/achievements.toml` | name and condition of the 8 family achievements | real |
| 86 | `locales/*/settings.toml` `[row]`, `[desc]`, `[game_option]`, `board.toml` `[header.option]` | names, descriptions and values of the 7 options | real |
| 87 | `docs/wiki/rules/*.md` (8) | the full rules | real |
| 88 | `assets/snapshot/rules/*.md` (8) | the same rules, shortened by hand | copy |
| 89 | `README.md:25-32`, `docs/site/src/features.md:7`, `docs/site/src/{,en/}index.md`, `docs/site/landing.js:8` | "twenty-one games in eight families" with names | copy |

### 2.6 The numbers

| Part | list | copy | derived | real | together |
|---|---|---|---|---|---|
| Core | 2 | 10 | 3 | 18 | 33 |
| Interface | 0 | 13 | 6 | 12 | 31 |
| Program, tools, xtask | 0 | 4 | 3 | 2 | 9 |
| Tests | 0 | 10 | 0 | 7 | 17 |
| Texts and documents | 0 | 3 | 0 | 7 | 10 |
| **All** | **2** | **40** | **12** | **46** | **100** |

### 2.7 A second search, to show that nothing is missing

The first search looked for the type names (`Variant::`, `GameFamily`, `GameOptions`, `VariantSpec`). The second one used
other patterns, over the whole repository:

| Pattern | What it found that the first search did not |
|---|---|
| every family and variant name as plain text, any case | rows 63, 68 and 89; everything else is comments and file names |
| slugs in quotes (`"klondike`, `"free_cell` and the rest) | `dev/scenarios/*.jsonl`: each scene starts one chosen game, which is not a list |
| the seven option names and `GameOptionField` | rows 56 and 57 |
| arrays of length 7, 8, 9 and 21 | nothing new: the other arrays of these lengths are themes, sounds and help groups |
| `matches!` with a variant, family or rule set | only tests (`layout/tests.rs:117,161,441`, `solver/tests/api.rs:221`) |
| `== Variant::` and arms on a rule set (`YukonRules::X =>`) | rows 18 to 29 and row 46 |
| `.spec()`, `has_stock`, `has_reserve`, `pair_removal` | rows 14 and 59 |
| `match` on a variant, family or rules value | rows 72 to 77 |

Two places looked like lists and are not: the database schema (`src/storage/schema.rs` stores a variant and the options as
JSON text and names no game), and the column layout (`tui/layout/columns.rs` counts the piles on the table and asks only for
row 46).

As a third check, a separate reader (a small model, read only) listed the same places without seeing this inventory: first
the interface, then tests, tools and texts, then the core. A script compared its quoted lines with the files. It added rows
29a, 29b and 80a to 80d. The core reader in turn missed the two `has_stock` functions (row 24) and the second `EmptyColumn`
(row 25). In the whole core only two matches of this kind end in `_`: row 28, and `FreeCellCells::from_count`, which reads a
number.

## 3. What T-72 solved and what it left

**Solved.** T-72 introduced the two levels, family and variant, and one table of facts in the core and one in the interface.
It shows in the history. Baker's Game with the cell count (#423, before T-72) changed 20 files of the interface outside its
tests; Eight Off and Seahaven Towers (#433, right after it) changed 3. The comparison flatters T-72 a little, because #423
also added an option and turned `FreeCell` into a family. The rule against `_` arms, checked by `cargo xtask lint` in the
interface, makes the compiler point at nearly every place that a new game needs.

**Left open:**

- **The copies of the family.** `Rules` and `GameGroup` got a `from_family` instead of being removed. They are safe, and they
  still cost two edits each time.
- **The gap in the list.** `Variant::ALL` and `GameFamily::ALL` are typed by hand, and their length is typed too. A 22nd
  variant fills every `match`, and nothing asks for an entry in `ALL`. The test says "21" and the test of the saved form
  compares its own length with `ALL`, so both still pass. Every check that walks over `ALL` cannot see what is not in it. The
  interface met the same problem and solved it with the macro `listed_enum!` (`tui/screens/mod.rs`).
- **The gap in reading saves.** `VariantWire` is filled by hand. A new family that is missing there can be saved but not read
  again. The test of the saved form would find it, if the variant is in `ALL`.
- **Inherited facts.** `..YUKON_BASE` in `spec()` fills whatever a variant does not say. A new variant with a stock compiles
  with "no stock". A test against a fresh deal finds it, the compiler does not.
- **The budget.** The decision puts the solver budget beside `spec()`; the code has it as a second `match`, and the search
  itself as a third (rows 11 to 13).
- **New lists still appear.** O-160 was written after T-72 and again lists the families by hand, in the core and in the
  interface (rows 16a and 59a). A test finds a forgotten family there, the compiler does not. A rule alone does not stop
  copies; there has to be an obvious place to put a fact of a family.
- **The options.** T-72 left `for_variant` as a `match` on purpose, and said nothing about the rest. An option is now named in
  six places of the interface (rows 49 to 57).

T-72 decided "not a trait per game and not one shared registry: core may not know locale keys, and a registry alone solves only
the data, not the behaviour". The first half still holds. The second half is only half true: in Rust a function can stand in a
table beside the data, so a description can carry the behaviour too.

## 4. Judgement: what goes, what is derived, what stays a match

**Can go at once**, without any design:

| Rows | Change |
|---|---|
| 53 | `indent` answers 0 for every option |
| 25, 27 | use `rules::EmptyColumn`; ask `rules.build()` |
| 37, 39 | `Rules` becomes `GameFamily`; the two types have the same eight values |
| 73, 77 | `Game::fork` (T-85) already copies a game; `Variant::family()` already exists |
| 80 | one constant in the test support |
| 63 | card P8-75, which only needs `Variant::ALL` and `spec().name` |

**Can be derived**, once the description exists:

| Rows | From what |
|---|---|
| 3, 5, 6, 38, 69 | the one list of names, by a macro |
| 4, 34, 35 | `GameFamily`, with the saved form unchanged |
| 8, 49, 50, 51, 54, 56, 57, 78 | the description of the options |
| 15, 46 | a fact in the description: what a pyramid place is called, how many cards the stock turns |
| 24 | the deal of the rule set: a stock exists when the deal leaves cards for it |
| 58 | the solver recipe says which options it covers |
| 65, 66 | the curated table keyed by stable name |
| 75, 79, 80c | `Variant::ALL` filtered by family |
| 16a, 59a | the family description: its icon, and the id from its stable name |
| 80b | the last value of every option definition |

**Must stay an exhaustive `match`**, so that a forgotten game does not compile:

- from the name of a family to its description, once in the core (this replaces rows 9, 11, 12);
- from a rule set to its parameters inside its own family (rows 18, 20 to 23, 26);
- from a family, a variant and an option to its texts, once each in the interface (rows 30, 32, 33, 40, 41, 45, 52, 55);
- from a family to its rules text in the export (row 60);
- the expectations of the tests that are a second opinion (rows 70 to 72, 74, 76, 80d, 80e). Deriving these from the
  description would compare the description with itself.

**Stays a list by hand:** the ten pictures of the site (row 67), which are a choice and not a fact; the prose of the README and
the site (row 89); and the test functions per family (row 80a), because the test runner needs a function for each.

## 5. Limits that every design must keep

- **Saved data stays readable.** `Variant` is saved as `{"yukon":"russian"}`, the old `"free_cell"` is still read,
  `GameOptions` is saved as one flat object whose missing fields mean the default, and the settings save the folded groups
  as `"free_cell"` or `"favourites"`. An earned achievement is stored by its id, such as `"tri_peaks_family_won"`. These
  texts are in players' databases, saved games and exports. No design changes them, and the card that touches such a type
  starts with a test that pins the text.
- **Crate boundaries stay.** The core knows no text key, color, terminal, clock or file. The interface implements no rule.
  `oxysol-mcp` depends on no project package and names no game.
- **No compile-time check is lost without an equal one.** Two checks of today are weaker than they look (section 3); the
  proposal closes both.
- **The solver stays as fast and as deterministic as it is.** Same verdicts, same node counts, at most 32 MiB (T-70).
- **The rule of the project**: the simplest solution, no abstraction for a future that nobody asked for.

## 6. Design A: finish the tables of T-72

Keep the structure, add the missing columns and the missing tables.

```rust
// core: the two tables of today grow
pub struct VariantSpec {
    /* the fields of today */
    pub budget: Option<u64>,                 // was default_budget
    pub options: &'static [OptionId],        // was for_variant
}

// core: new, one entry per option
pub enum OptionId { KlondikePasses, KlondikeAnyEmpty, SpiderDealEmpty, FreeCellCells, GolfWrap, GolfKingStops, TriPeaksNoWrap }

pub struct OptionSpec {
    pub name: &'static str,                  // the field in a save: "golf_wrap"
    pub values: &'static [&'static str],     // the saved values, the default first
    pub get: fn(&GameOptions) -> usize,      // the place of the current value in `values`
    pub set: fn(&mut GameOptions, usize),
}
impl OptionId { pub const fn spec(self) -> &'static OptionSpec { /* exhaustive match */ } }

// interface: one table per thing that has texts
pub const fn family_ui(family: GameFamily) -> &'static FamilyUi;   // replaces Rules, title_key, is_popular, page, layout
pub const fn variant_ui(variant: Variant) -> VariantUi;            // as today
pub const fn option_ui(option: OptionId) -> &'static OptionUi;     // label, description, value and header keys
```

- **What the core knows:** names, facts, options. No text key.
- **How the interface adds its part:** three exhaustive matches on the names of the core.
- **Who owns the options:** one table in the core, beside `GameOptions`. A variant names the options it takes. `for_variant`,
  the settings rows, the header and the MCP schema are loops over that table. `GameOptions` stays the flat struct, as the form
  that is saved.
- **The solver:** the budget moves into `spec()`. The dispatch stays a `match`, because the models are different types.
- **A made-up game in tests:** not possible beyond what `Session` can do today (its private `Dealer`), because every table is
  reached through a closed enum.
- **Cost at run time:** none that matters. The loops run over seven options.
- **For:** the cheapest way; nearly all the copies go. **Against:** the knowledge about Golf is still spread over `spec()`,
  the option table, `deal_with`, the solver dispatch and the game's own folder. It answers "why several lists", but not "the
  details belong to the configuration of the game".

## 7. Design B: a catalog built at run time and injected

A family is an object composed of parts. The composition root, `src/main.rs`, builds all of them and hands the catalog to
everyone.

```rust
// core
pub struct Family {
    pub id: FamilyId,                        // a string, or an enum
    pub variants: Vec<VariantDescription>,
    pub dealer: Box<dyn Dealer>,
    pub options: Vec<OptionDescription>,
    pub solver: Option<Box<dyn SolverRecipe>>,
}
pub struct Catalog { families: Vec<Family> }
impl Catalog { pub fn find(&self, id: VariantId) -> Option<&VariantDescription>; }

// interface: its own part, registered under the same name
pub struct Presentation { by_family: HashMap<FamilyId, FamilyUi> }

// src/main.rs, the composition root
let catalog = Rc::new(Catalog::new(vec![klondike::family(), spider::family(), /* … */]));
let deps = Deps { catalog, presentation, /* … */ };
```

- **What the core knows:** the same as in A. The interface registers its part separately, so the core stays clean.
- **Who owns the options:** the family, fully. `GameOptions` would become a map from a name to a value, or stay flat as the
  saved form with a translation in between.
- **The solver:** the recipe is a part like any other. One dynamic call starts a search; the search itself stays generic.
- **A made-up game in tests:** the best of the three. Any test can build a catalog with one invented family.
- **Cost at run time:** small (a lookup instead of a constant). The cost in the code is large: `variant.spec()` is asked in 13
production files and many more tests, many of them deep in the drawing code, and each would need the catalog as an argument or
  a global.
- **What is lost:** the compiler. If names are strings, a save can name a game that does not exist, and a family without a
  presentation is found when a player opens the menu. Every `find` returns an `Option` that somebody has to handle. If names
  stay an enum, the enum is the list, and the catalog is a second one beside it.
- **For:** the only design in which a game can come from outside the program, for example from a file or a plugin. **Against:**
  nobody has asked for that, and the project rule forbids building for it in advance.

## 8. Design C: each family describes itself, the compiler checks the list

The description of B, with the safety of A: composed from parts, constant, one per family, in the folder of the family.

### 8.1 One list of names

```rust
// core/game/names.rs — the only place where the games are listed
game_list! {
    Klondike(DrawCount) [One, Three],
    Spider(SuitCount) [One, Two, Four],
    FreeCell(FreeCellRules) [Classic, BakersGame, EightOff, SeahavenTowers],
    /* … */
    Golf,
    TriPeaks,
}
```

The macro writes `Variant`, `GameFamily`, both `ALL` lists, `Variant::family()` and the enum that reads saves. It also writes
one exhaustive `match` per rule set over the names in the brackets, so a rule set value that is missing from the list does not
compile. That closes the first gap of section 3. `Variant` stays the small `Copy` value that is saved, compared and used as a
key everywhere; nothing outside this file has to change.

### 8.2 The description of a family

```rust
// core/game/family.rs
pub struct FamilyDef {
    pub family: GameFamily,
    pub options: &'static [OptionDef],       // everything this family understands
    pub achievement: &'static AchievementEntry, // "win every variant of this family"
    pub(crate) deal: fn(Variant, u64, GameOptions) -> Box<dyn Game>,
}
pub struct VariantDef {
    pub facts: VariantSpec,                  // as today, but no `..BASE`: every field is said
    pub options: &'static [OptionId],        // which of them this variant takes
    pub(crate) solver: Option<SolverRecipe>,
}

impl GameFamily {
    pub const fn def(self) -> &'static FamilyDef {
        match self {                         // the one dispatch: a forgotten family does not compile
            Self::Klondike => &klondike::FAMILY,
            Self::Golf => &golf::FAMILY,
            /* … */
        }
    }
}
impl Variant {
    pub const fn def(self) -> &'static VariantDef { /* family first, then its rule set */ }
    pub const fn spec(self) -> VariantSpec { self.def().facts }      // callers stay as they are
}

// core/games/yukon/family.rs — everything Yukon says about itself
pub(crate) const FAMILY: FamilyDef = FamilyDef { family: GameFamily::Yukon, options: &[], deal };

impl YukonRules {
    pub(crate) const fn def(self) -> &'static VariantDef { match self { /* five entries */ } }
}
```

The rule parameters of `yukon/setup.rs` stay what they are, a good example of composition: a building rule and a deal. The
stock in `facts` is computed from that deal, so row 24 disappears. A game with other rules is another set of parts, not
another type. The list of achievements then names only those that are not about a family, and adds one per family from the
descriptions.

### 8.3 The options: the game says what it accepts

```rust
// core/games/golf/family.rs
const WRAP: OptionDef = OptionDef {
    id: OptionId::GolfWrap,
    name: "golf_wrap",
    values: &["false", "true"],
    get: |options| usize::from(options.golf_wrap),
    set: |options, place| options.golf_wrap = place == 1,
};
```

- The family owns the option: its name, its values, its default and the variants that take it.
- `GameOptions` stays the flat struct in one file. It is the form that is saved, like a delivery note, and no longer the place
  that explains anything. `for_variant`, `is_default_for`, the settings rows, the facts in the header, the test sets and the
  MCP schema of P8-77 all walk over the definitions.
- Splitting the struct into one per family with `#[serde(flatten)]` could keep the saved form too. It is prettier and gives
  nothing more, and it has to be proven with both JSON and TOML. Not proposed.
- `for_variant` can no longer be a `const fn`, because a constant function cannot call a function from a table. No caller needs
  that.
- An option that has a field but no definition must be found. A test takes `GameOptions` apart field by field (row 78 does this
  today), so a new field stops that test from compiling until somebody names it.

### 8.4 The solver recipe

```rust
// core/solver/recipe.rs
pub(crate) struct Start<'a> {
    pub variant: Variant,
    pub options: GameOptions,
    pub piles: &'a [PileSnapshot],
    pub stock: Option<StockStatus>,
}
/// What a family gives the universal solver: how to read a position.
pub(super) trait FromStart: Model + Sized { fn from_start(start: &Start<'_>) -> Option<Self>; }

pub(crate) struct SolverRecipe {
    pub budget: u64,
    pub covers: fn(GameOptions) -> bool,                         // P7-13 widens this per family
    search: fn(&Start<'_>, u64, Hooks) -> Searched,              // strategy and model, already chosen
}
impl SolverRecipe {
    pub const fn depth_first<M: FromStart>(budget: u64) -> Self;
    pub const fn best_first<M: FromStart>(budget: u64) -> Self;
}

// core/games/yukon/family.rs
solver: Some(SolverRecipe::depth_first::<solver::yukon::Position>(100_000)),
```

This is the owner's "universal solver with a factory per game, where the rules carry their recipe". The engine stays one. A
family brings a model, a budget and the name of a strategy. Klondike and Spider have searches of their own today; a recipe
holds them as they are, until O-137 turns them into plans of the engine. A game without a solver says `None`, and
`has_model`, `default_budget` and `solver_covers` become one question to the recipe. A builder is not needed: there are three
values, and a constructor says them in one line.

The choice of the model costs one call through a pointer per search. Inside, the search is compiled for its model exactly as
now.

### 8.5 The interface adds its part

```rust
// tui/screens/game_ui.rs
pub struct FamilyUi {
    pub title_key: &'static str,             // the heading in the menu
    pub tab_key: &'static str,               // the tab in the rules window
    pub popular: bool,
    pub board: BoardShape,                   // Columns, Pyramid or Peaks
    pub achievement_keys: (&'static str, &'static str), // name and condition
    pub page: &'static Page,                 // with the function that adapts lines to the options
}
pub const fn family_ui(family: GameFamily) -> &'static FamilyUi { /* exhaustive match */ }
pub const fn option_ui(option: OptionId) -> &'static OptionUi { /* exhaustive match */ }
```

These are the same three tables as in A. The core does not know that they exist. They meet at the name: the interface asks the
core for the options of a variant, and its own table for their texts. A test checks that every option has as many value texts
as values.

The fanned waste of Klondike draw 3 (row 46) becomes a fact of the variant, "cards drawn at once". The layout then asks how
many cards the stock turns and names no game.

### 8.6 Where injection pays

```rust
#[derive(Clone, Copy)]
pub struct Catalog { families: &'static [GameFamily] }
impl Catalog {
    pub const STANDARD: Self;
    pub fn variants(self) -> impl Iterator<Item = Variant>;
    pub fn options(self) -> impl Iterator<Item = &'static OptionDef>;
}
```

Code that walks over all games takes the catalog as a value, and the composition root passes `Catalog::STANDARD`: the menu
rows, the gameplay tab, the statistics, the curated scan and what `oxysol` offers to the MCP server. Code that has one game in
its hand keeps asking `variant.spec()`. Handing a catalog through every drawing function to reach a constant would be
injection for its own sake.

Functions that need one fact should take that fact and not the variant. `stock_label_key(spec.stock, …)` in
`guidance.rs:60` does this already.

### 8.7 Tests with a made-up game

- **Rules and sessions:** `Session::with_dealer` already accepts an invented game; `session/tests.rs` uses it. Nothing changes.
- **Options:** every loop takes a slice of `OptionDef`, so a test can pass one that no game has.
- **Solver:** a recipe can be built for a small test model without a real game.
- **Menu:** a test catalog can hold fewer families, but not a new one, because a name is a value of the enum.

That last limit is the honest price against B. The tests of today do not need more.

## 9. Which design patterns earn their place

| Pattern | Where | Verdict |
|---|---|---|
| Composition of parts | rule sets from a building rule, a deal, an empty-column rule; a family from its definitions | yes, it exists and grows |
| Strategy | search strategy in the recipe, building rule | yes |
| Factory method | `deal`, `SolverRecipe::depth_first::<Model>` | yes, as plain functions |
| Table with functions in it | `FamilyDef`, `OptionDef` | yes, this replaces most of the copies |
| Composition root | `src/main.rs` with `Deps` | yes, it exists; it gets the catalog |
| Value object | `Variant` as a small saved name | yes, unchanged |
| Builder | solver recipe, family | no: few values, all required |
| Trait per game with default methods | instead of `FamilyDef` | no: defaults hide what a game forgot to say |
| Registry filled at run time | design B | no, unless games come from outside |
| Global locator (`catalog()` from anywhere) | instead of injection | no: a constant behind `match` is simpler and checked |
| Visitor, abstract factory | — | no use found; the visitor in `solver/tests/models.rs` stays, because its tests need the model type |

In the words of SOLID: a family has one reason to change and one place for it (S); a new family adds a folder and one line per
table (O); `Game` is the small contract every game keeps (L); functions take facts instead of whole variants, and a game reads
only its own options (I); the solver and the session depend on descriptions, and the core on nothing of the interface (D).

## 10. Measure: files to touch today and in each design

Counted are existing production files in `crates/`, `src/` and `xtask/`. New files, locales, tests and documents are the
same in every design and are listed below the tables.

**A variant** that fits its family and its solver, such as Moosehide:

| | Files | Which |
|---|---|---|
| Today | 6 | `game.rs`, `variant_spec.rs`, `yukon/setup.rs`, `solver/mod.rs`, `variant_ui.rs`, `curated/table.rs` (generated) |
| A | 5 | without `solver/mod.rs` |
| B | 4 | the list of names, `yukon/family.rs`, `variant_ui`, `curated/table.rs` |
| C | 4 | the same as B |

**A family** without a solver, such as Canfield:

| | Files | Which |
|---|---|---|
| Today | 19 | core: `game.rs`, `variant_spec.rs`, `lib.rs`, `games/mod.rs`, `notation/pile.rs`, `solver/mod.rs`, `solver/position_search.rs`, `achievements/registry.rs`; interface: `variant_ui.rs`, `game_select/catalog.rs`, `settings/modes.rs`, `how_to_play/state.rs`, `pages.rs`, `pages/data.rs`, `pages/resolve.rs`, `layout/mod.rs`, `events/achievements.rs`; `src/snapshot/rules.rs`; `xtask/src/curated_seeds/render.rs` |
| A | 10 | core: `game.rs`, `variant_spec.rs`, `lib.rs`, `games/mod.rs`, `solver/position_search.rs`, `achievements/registry.rs`; interface: the UI tables, `pages/data.rs`, `pages/resolve.rs`; `src/snapshot/rules.rs` |
| B | 8 | core: the list of names, the list of families, `lib.rs`, `games/mod.rs`; interface: the UI tables, `pages/data.rs`; `src/snapshot/rules.rs`, the composition root |
| C | 7 | as B, without the composition root |

**An option** without its solver part, such as the TriPeaks wrap:

| | Files | Places | Which |
|---|---|---|---|
| Today | 7 | 14 | `game.rs` (3), the game's `mod.rs` and `rules.rs`, `game_option_rows.rs` (6), `tab_fields.rs`, `header.rs`, `pages/resolve.rs` |
| A | 5 | 9 | `game.rs` (5), the game's `mod.rs` and `rules.rs`, the UI table, `pages/resolve.rs` |
| B | 5 | 8 | the game's `family.rs`, `mod.rs` and `rules.rs`, the UI table, `pages/data.rs`, with a few places more if the saved form stays flat |
| C | 6 | 8 | `options.rs` (3), the game's `family.rs`, `mod.rs` and `rules.rs`, the UI table, the rules page |

The counts for A, B and C assume that all their steps are done. For C this includes card 8 of section 11; until then
`render.rs` is an eighth file.

So C does not win every row: an option costs one file more than in A, because the game describes it and the saved form names
it. The header, the settings tab, the test sets and the MCP schema cost nothing in either.

**The same in every design:** the new folder of a game; `common.toml`, `menu.toml`, `rules.toml` (for an option
`settings.toml`, `board.toml`, `rules.toml`) in nine languages, so 27 files, and for a family also `achievements.toml`;
about six test files with pinned expectations; the rules in `docs/wiki/` and `assets/snapshot/`; the numbers in the README
and on the site. The texts are the larger part of the work, and no design changes that.

**From the history**, to compare: Eight Off and Seahaven Towers (#433) changed 17 files outside the tests, 14 of them in the
core, because their rules and solver layouts were new. The TriPeaks option (#395) changed 12, when the settings rows were
still spread over five files.

## 11. Proposal: design C in nine small cards

**Why C.** It answers the question of the owner: one list, each game describes itself with its options, the rest asks. It keeps
the compile errors that T-72 bought, and closes the two gaps. Most of its first steps are also the steps of A, so the work can
stop after any card and still leave the code better. B should be chosen only if games are to come from outside the program.

**What changes in T-72.** The two levels, the saved form, the exhaustive matches and one table per layer stay. Three things
change: the facts of a variant move from one long `match` in `variant_spec.rs` into the folder of its family; the description
also carries behaviour (deal and solver recipe); the options get definitions, and `for_variant` follows from them.

**The price.** Ten pull requests (card 7 needs two) with an estimated 2,500 to 3,000 changed lines, no new dependency, no
change for the player. Cards 3 and 7 change solver files and must wait for a gap in lane C. The macro of card 1 is the
hardest part to read; it is worth it only because it removes four lists and a silent error.

| Card | What | Files | Tier | When |
|---|---|---|---|---|
| 1 | **One list of names that cannot forget.** `game.rs` (401 lines) is split into names, options and the contract; `game_list!` writes `Variant`, `GameFamily`, both `ALL` and the reading of saves. First a test that pins every saved text. | `core/game.rs`, `core/game/{names,options,variant_spec}.rs`, `core/game/tests.rs` | medium | before P7-13 and P8-05 |
| 2 | **The options describe themselves.** `OptionId` and `OptionDef`; `for_variant` and the option sets of the playouts follow from them. | `core/game/options.rs`, `core/lib.rs`, `core/game/tests.rs`, `crates/core/tests/playout/options.rs`, `architecture.md` | medium | before P7-13 and P8-77 |
| 3 | **The solver recipe.** Budget, model, strategy and covered options in one value per variant; `solver_covers` asks it. Same verdicts and node counts. | `core/solver/{mod,recipe,position_search}.rs`, `core/solver/*/mod.rs` (one `from_start` each), `tui/solver.rs`, `architecture.md` | medium | before P7-13 |
| 4 | **The interface asks for options.** Settings rows, gameplay tab and header are built from card 2; `option_ui` holds the texts; `GameOptionField` goes. | `tui/screens/settings/{game_option_rows,tab_fields,options,values,change,descriptions}.rs`, `tui/screens/board/header.rs`, settings tests | small | after 2; can wait |
| 5 | **One name for a family.** `Rules` becomes `GameFamily` in the rules window. Mechanical. | `rules-window/**`, `tui/widgets/overlay/{mod,nav}.rs`, `tui/screens/variant_ui.rs`, their tests | small | before P8-05 |
| 6 | **One table per family in the interface.** `family_ui` with title, tab, star, page, board shape and achievement keys; `Family` goes; `GameGroup` holds a `GameFamily`, saved as before. | `tui/screens/{game_ui,variant_ui,mod}.rs`, `game_select/{catalog,rows}.rs`, `tui/settings/modes.rs`, `rules-window/{pages,state}.rs`, `tui/layout/mod.rs`, `tui/events/achievements.rs` | medium | before P8-05 |
| 7 | **The families describe themselves.** `FamilyDef`, `VariantDef` and `def()`; facts, deal, options and recipe move into `games/*/family.rs`. Two pull requests: the types with Yukon and Scorpion, then the other six. Rows 15, 16a, 24, 25 and 27 go on the way. | `core/game/{family,variant_spec}.rs`, `core/games/*/{family,setup}.rs`, `core/solver/freecell/{mod,layout}.rs`, `core/achievements/registry.rs`, `core/notation/pile.rs`, `architecture.md` | medium, reviewed by large | after 1 to 3; before P8-05 and P8-14 |
| 8 | **The curated table by stable name.** The generated table uses `"yukon_russian"` as its key, so the two matches in `render.rs` go. A test resolves every name. | `core/curated/{mod,table}.rs`, `xtask/src/curated_seeds/{render,tests}.rs` | small | together with O-137, which generates the table again |
| 9 | **The catalog as a value, and the rest.** `Catalog` for the code that walks over all games; the waste asks how many cards are drawn; copies in tests (rows 73, 75, 77, 79, 80, 80b, 80c) go. | `core/game/catalog.rs`, `tui/app/deps.rs`, `tui/screens/{game_select/rows,stats/summary}.rs`, `tui/layout/columns.rs`, `xtask/src/curated_seeds/mod.rs`, the tests | small | last; can wait |

Cards 1, 3, 5 and 7 are near the limit of 400 changed lines, because they move or rename code. If one grows past it, it splits
by family.

**Against the cards that are planned:**

- **P7-13** (solver for the options): cards 1, 2 and 3 first. `search_from_piles` receives no options today, so P7-13 would
  thread them through five arms and open the gate in the interface by hand. With the recipe it adds an answer to `covers` and
  reads `start.options` in each model. If P7-13 has to start now, card 3 alone is the one that matters.
- **P8-75** (MCP takes the list from the program): waits for none of these cards, only for P8-74. `Variant::ALL` and
  `spec().name` exist, and no later card changes what it calls. **P8-77** (options at the start) should wait for card 2,
  which gives it names, values and the check which option belongs to which game.
- **P8-14** (clean code of the core): after card 7. Otherwise it polishes matches that are about to move.
- **P8-05** (Canfield): after cards 1, 5, 6 and 7. Its list of files must be corrected in any case: it names the menu entry,
  but not the rules window, the menu catalog, the settings group, the layout, the achievements, the export text or
  `render.rs`, and its agent may change only the files that are listed. Canfield is also a good test of the design: if it
  needs more than these files, the design missed something.
- **P9-27 and P9-28** (solvers for Scorpion and Canfield) then add a model and one `Some(recipe)`.
- **Can wait without harm:** cards 4, 8 and 9.

Order of work: 1 → 2 → 3 → (P7-13) → 5 → 6 → 7 → (P8-14, P8-05), with 4 anywhere after 2, 8 inside O-137 and 9 at the end.
Cards 5 and 6 change only the interface and can run beside the core cards.

## 12. Questions for the owner

1. **Will a game ever come from outside the program**, from a file, a plugin or a player's own rules? This decides between B
   and C. *Recommendation: no, so design C. If the answer changes later, the descriptions of C are the parts B would need.*
2. **May P7-13 wait for three cards?** They make it smaller and safer, and cost a few days of lane C. *Recommendation: yes; at
   least card 3.*
3. **Is a macro accepted for the list of names?** It is the only way found to get one list that the compiler checks, and it is
   harder to read than an enum. The alternative is to keep the enums by hand and accept the gap in `ALL`. *Recommendation:
   yes, for this one list and nowhere else in the core.*
4. **Should the settings show the options of every game in one tab, as today, or also where the game is chosen?** With card 4
   the program knows which options belong to the chosen game. *Recommendation: keep the tab now and decide this later as a
   card of its own; nothing here depends on it.*
5. **Should the short rules in the export be made from the rules pages?** They are a second text that must be kept in step by
   hand (rows 87 and 88). *Recommendation: no. They are written for a different reader; a line in the card of every new game
   is cheaper than a generator.*

## 13. The owner's answers and the shape with a trait (T-88)

The owner answered on 2026-12-12: no games from outside, so design C; P7-13 waits; the macro is accepted for this one list;
the options stay in the settings tab; the short rules of the export stay written by hand.

One thing differs from section 8. A family is described by **a trait without default methods** and not by a table with functions in
it. The objection of section 9 was that defaults hide what a game forgot to say; without defaults a forgotten answer does not
compile, and a trait is easier to read. The price: a method of a trait is not `const`, so `spec()`, `default_budget()` and the
functions built on them lose that word. No caller needs it at compile time except the rules of the family achievements, which P8-81 builds
from the list.

This sketch compiles and was run with Yukon and Golf. Names and visibility are settled by P8-79; decision T-89 says what it changed, and
`docs/tech/game-rules.md` describes the result.

```rust
// The only list. The macro writes GameFamily, Variant, both ALL lists, the reading of saves and rules().
game_list! {
    Yukon(YukonRules) [Classic, Russian, Alaska, Moosehide, Australian];
    Golf = GolfRules;                                  // a family with one variant
}

impl Variant {
    pub fn rules(&self) -> &dyn GameRules {            // written by the macro, the one dispatch
        match self { Self::Yukon(rules) => rules, Self::Golf => &GolfRules }
    }
}

pub trait GameRules {
    fn family(&self) -> GameFamily;
    fn key(&self) -> &'static str;                     // "yukon_russian": saves, and the end of a text key
    fn facts(&self) -> Facts;                          // deck, stock, runs, foundations
    fn options(&self) -> &'static [OptionId];
    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game>;
    fn solver(&self) -> Option<SolverRecipe>;          // None: a game without a solver
}

// games/yukon/family.rs: the variants differ only in their parts.
struct Plan { key: &'static str, build: BuildRule, deal: Deal }

impl YukonRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Russian => Plan { key: "yukon_russian", build: BuildRule::DownSameSuit, deal: CLASSIC_DEAL },
            Self::Australian => Plan { key: "yukon_australian", build: BuildRule::DownSameSuit, deal: AUSTRALIAN_DEAL },
            /* the other three */
        }
    }
}
impl GameRules for YukonRules {
    fn key(&self) -> &'static str { self.plan().key }
    /* the other five */
}

// The interface adds the prefix and owns the board.
fn variant_name_key(variant: Variant) -> String { format!("common.variant.{}", variant.rules().key()) }
pub trait BoardLayout { /* places the piles on the screen */ }
fn board(family: GameFamily) -> &'static dyn BoardLayout { /* columns, pyramid or peaks */ }
```

Leaving `Australian` out of the list gives the compile error "pattern `YukonRules::Australian` not covered", which closes the first
gap of section 3.

The nine cards of section 11 became seven, P8-79 to P8-85 in `docs/task_list/phase-8.md`: the same work, cut by family and not by
layer. A large model writes the shape and two families as a pattern; a small model repeats it, one family per commit.
