# Baseline scenario pack

Deterministic `--dev-script` scenarios covering the main screens, menus, help placements,
dialogs and game boards across terminal sizes.

## Running the pack

Run every scenario at all four baseline viewports (`80x24`, `100x30`, `120x40`, `160x50`):

```sh
cargo xtask-art scenarios
```

Only `klondike` and `spider` also run at `200x60` by default, for their wide side panels and
the largest cards beside them. An explicit `--viewport` replaces the whole list for every
scenario. The six family files `scorpion`, `golf`, `tripeaks`, `canfield`, `belle_lucie` and `monte_carlo`
are also run once by hand at `200x60` with `--viewport 200x60`.

A scenario that opens a screen entry or a win screen by id (`action` or `win`) cannot run at a viewport smaller than the
game's minimum grid (`100x30`, `oxysol_tui::widgets::too_small`): there the app takes no key at all
and every frame is the too-small notice. The runner skips that pair with a line saying so, and a
smaller viewport passed on `--viewport` is skipped the same way. A scenario that only presses keys
still runs, and its frames at such a size show the too-small notice — the pack keeps that picture.

Select viewports, an output folder, or specific scenarios by name (the file name without `.jsonl`):

```sh
cargo xtask-art scenarios --viewport 100x30 --viewport 120x40 --out target/scenarios menu help
```

Add `--strict` to fail the run when the layout linter reports anything
([what it finds](../../docs/tech/architecture/dev-bridge.md#what-the-linter-finds)).

Output is written to `<out>/<cols>x<rows>/<scenario>/` (by default
`target/scenarios/<cols>x<rows>/<scenario>/`), containing `frames/NNNN-<name>.svg`,
`frames/NNNN-<name>.png`, for a frame with a game `frames/NNNN-<name>.json` (its export), `logs.jsonl` and
`manifest.json`. Running twice into the same folder
replaces the earlier run's output.

At `100x30` and `120x40`, docked help stays centred because docking requires at least 130 columns,
and `g` / `v` open modal windows instead of toggling side panels.

## Scenarios

| File | Frames | What to look at |
|---|---|---|
| `achievements.jsonl` | `unearned`, `notice-first-game`, `earned` | Achievements screen before any game, the `First game` unlock notice on the board, and the screen after earning it |
| `belle_lucie.jsonl` | `board`, `quick-options`, `picked`, `long-fan`, `no-redeals`, `merci` | La Belle Lucie deal (seed 12345) with its eighteen fans and redeal place, Quick options (`o`) saying the game has no winnable check, a picked top card with a fan and foundations as targets (seed 3), a fan of more than three cards after one move (seed 0), and the redeal place with no redeals left and with the Merci badge (seed 42, twice `D`) |
| `board_windows.jsonl` | `guide`, `moves` | Klondike guide (`g`) and possible moves (`v`) windows on compact screens (`100x30`, `120x40`), and side-panel toggles on wide screens (`160x50`) |
| `canfield.jsonl` | `board`, `quick-options`, `waste`, `picked`, `turned-over`, `reserve-empty` | Canfield deal (seed 12345) with the reserve count and base rank, Quick options (`o`), three waste cards beside the stock after `s`, a picked whole column with its target columns (seed 2), the empty stock showing the waste can be turned back (seed 0, twelve `s`), and the empty reserve beside an empty column (seed 2) |
| `dialogs.jsonl` | `new-game`, `restart`, `pause`, `quit` | Board confirmation and pause modals (`n`, `R`, `p`, `q`) over Klondike: button focus, prompt wrapping and board hiding under Pause |
| `freecell.jsonl` | `board`, `quick-options` | FreeCell deal (seed 12345) with the guide beside it where it fits, then the Quick options modal (`o`) |
| `game_select.jsonl` | `choose-a-game` | Choose a game screen: family headings, badges, search box, toggles and footer |
| `golf.jsonl` | `board`, `quick-options`, `picked`, `empty-column`, `stock-empty` | Golf deal (seed 12345) with the stock and waste only, Quick options (`o`) with its waste key row, a picked card whose only target is the waste (seed 0), a cleared column that keeps its empty place (seed 1), and the spent stock on a deal that still has a move (seed 0, sixteen `s`) |
| `help.jsonl` | `centre-keys`, `centre-rules`, `centre-command-line`, `right-keys`, `right-rules`, `right-command-line`, `left-keys`, `left-rules`, `left-command-line` | Help overlay centred, docked right and docked left (`d`), across all three tabs (`Keys`, `Rules`, `Command line`) |
| `klondike.jsonl` | `board`, `quick-options` | Klondike deal (seed 12345) with the guide beside it where it fits, then the Quick options modal (`o`) |
| `menu.jsonl` | `main-menu`, `language-list`, `season-begins`, `season-over` | Plain main menu (logo, low-vision banner, items, language selector), with the language dropdown open, and with the question to turn a season on and off |
| `monte_carlo.jsonl` | `board`, `quick-options`, `picked`, `gaps`, `after-close` | Monte Carlo deal (seed 12345) with its 5x5 grid, stock, removed pile and Close gaps button, Quick options (`o`), a picked card with its marked touching match (seed 1), gaps left after removing a pair, and the grid after closing the gaps (`s`) |
| `monte_carlo_thirteens.jsonl` | `board`, `king-gone`, `no-partner`, `picked`, `gaps`, `after-close` | Monte Carlo Thirteens deal (seed 42): a king removed with one `Enter`, a card with no touching partner that makes 13, a picked card with its marked touching partners, gaps left after removing the pair, and the grid after closing the gaps (`s`) |
| `nestor.jsonl` | `board`, `quick-options`, `no-partner`, `picked`, `pair-gone` | Nestor deal (seed 12345) with eight columns, four reserve cards and the removed pile, Quick options (`o`), a card with no open partner, a picked card with its marked partners, and the board after the pair left |
| `player.jsonl` | `silent`, `playing`, `last-piece` | Player window opened from the Sound tab with a simulated sound output: the list with its columns while nothing plays, the marked row and the "Playing" line, and the last piece selected (the list scrolls below `160x50`) |
| `pyramid.jsonl` | `board`, `quick-options` | Pyramid deal (seed 12345) with the guide beside it where it fits, then the Quick options modal (`o`) |
| `scorpion.jsonl` | `board`, `quick-options`, `after-deal`, `picked`, `long-column`, `wasp-empty-column`, `mice-board`, `mice-reserve` | Scorpion deal (seed 12345), Quick options (`o`), the stock dealt as a row (`s`), a picked buried group with its targets (seed 0), a column of more than thirteen cards (seed 0, `s` and two moves), Wasp with a picked non-king and an empty column as target (seed 0), Three Blind Mice's ten-column board (seed 12345) and a picked reserve card (seed 2) |
| `seed_screen.jsonl` | `choose-a-game`, `sources`, `no-played-seeds`, `typed-seed`, `not-a-number`, `difficulty-levels`, `played-seeds` | New game from seed: the game list with its own title and footer, the four sources of a seed, the refusal when no game was played yet, the field with a seed (42) and with the error for a letter, the curated deals by level, and the list of played seeds with one game |
| `settings.jsonl` | `popular`, `display`, `cards`, `sound`, `gameplay`, `rules`, `seasons`, `system` | Every Settings tab, preview visibility, row alignment and descriptions |
| `spider.jsonl` | `board`, `quick-options` | Spider deal (seed 12345) with the guide beside it where it fits, then the Quick options modal (`o`) |
| `stats.jsonl` | `statistics`, `history`, `checked` | Statistics screen on a fresh session (empty history notice), with two Klondike games in the history (one abandoned, one in progress), and after `w` on the selected game (the sign in the `Win?` column, `Winnable` on wide screens, and the finished-check message) |
| `tripeaks.jsonl` | `board`, `quick-options`, `picked`, `opened`, `stock-empty` | TriPeaks deal (seed 12345) with three peaks, stock and waste, Quick options (`o`), a picked free card between neighbours (seed 1), an opened card after two neighbours are gone (seed 1), and the spent stock on a deal that still has a move (seed 2, twenty-three `s`) |
| `winnable.jsonl` | `before`, `answers`, `after-a-move`, `no-solver` | The winnable check (`w`) on Klondike (seed 12345): the deal fact before it is asked, both answers (the dev solver answers at once, so "checking" is not shown), the position answer gone after the next move, and the refusal in La Belle Lucie, which has no solver |
| `win_strips.jsonl` | `drum_roll_1-strip`, `snowman_bow-strip`, `paper_lanterns-strip` | Eight-frame film strips of one win from each classic and seasonal family rendered with `win_strip` without running a game |
| `wins.jsonl` | `drum_roll_1-first`, `drum_roll_1-mid`, `drum_roll_1-last`, `drum_roll_2-first`, `drum_roll_2-mid`, `drum_roll_2-last`, `trumpets_1-first`, `trumpets_1-mid`, `trumpets_1-last`, `trumpets_2-first`, `trumpets_2-mid`, `trumpets_2-last`, `fireworks_eve-first`, `fireworks_eve-mid`, `fireworks_eve-last`, `eve_of_yule-first`, `eve_of_yule-mid`, `eve_of_yule-last`, `snowman_bow-first`, `snowman_bow-mid`, `snowman_bow-last`, `skaters_pond-first`, `skaters_pond-mid`, `skaters_pond-last`, `marigold_avenue-first`, `marigold_avenue-mid`, `marigold_avenue-last`, `make_room-first`, `make_room-mid`, `make_room-last`, `paper_lanterns-first`, `paper_lanterns-mid`, `paper_lanterns-last`, `masks_off-first`, `masks_off-mid`, `masks_off-last`, `street_light-first`, `street_light-mid`, `street_light-last`, `valley_post-first`, `valley_post-mid`, `valley_post-last` | First, middle and last frame of every registered win celebration opened via `win` over Klondike (seed 12345) |
| `yukon.jsonl` | `board`, `quick-options` | Yukon deal (seed 12345) with the guide beside it where it fits, then the Quick options modal (`o`) |
