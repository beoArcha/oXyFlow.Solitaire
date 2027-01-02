# Driving the Dev Bridge (`--dev-bridge`)

The developer testing bridge (decision T-42) runs the real `App` synchronously over `TestBackend` and `VirtualClock` using one JSON command per line on `stdin` and one JSON response per line on `stdout`.

Default and release builds exclude all bridge and dev-log code (`--dev-bridge` and `--dev-log` exit with code 2 and are omitted from `--help`).

## Contents

- [Building and starting](#building-and-starting)
- [Protocol commands (`stdin`)](#protocol-commands-stdin)
- [The mouse](#the-mouse)
  - [Targets by name](#targets-by-name)
- [Rule options of a deal](#rule-options-of-a-deal)
- [What a start offers](#what-a-start-offers)
- [Actions by id](#actions-by-id)
- [Playing a move by its code](#playing-a-move-by-its-code)
- [Opening a win screen by id](#opening-a-win-screen-by-id)
- [Rendering a win film strip](#rendering-a-win-film-strip)
- [Image files](#image-files)
- [Responses (`stdout`) and `--dev-log`](#responses-stdout-and---dev-log)
  - [What the linter finds](#what-the-linter-finds)
- [MCP (decision T-91)](#mcp-decision-t-91)
- [Running a script](#running-a-script)

## Building and starting

Build or run with the `dev-bridge` feature enabled:

```sh
cargo run --features dev-bridge -- --dev-bridge
```

Optional flags valid alongside `--dev-bridge`:

- `--seed <u64>`: default starting seed used by `start` when `seed` is omitted in JSON (and initial seed counter for games dealt from the menu).
- `--dev-log <path>`: append-only JSON-lines trace file recording every command, state transition, focus change, move result, and protocol error with `frame_id`. Fails immediately at start-up with a non-zero exit code if `<path>` cannot be opened. Passing `--dev-log` without `--dev-bridge` exits with code 2.

The dates the statistics and achievements screens show come from the virtual clock: the epoch, or the `date` of the `start`, plus the time `tick` stepped, so two runs of one scenario show the same dates. The seasons follow these dates only in a session with a `date`: there the main menu asks about them and an automatic season goes on and off. Without one the menu asks about no season.

To run a whole scenario file instead of typing commands, see [Running a script](#running-a-script). A baseline pack of scenarios for every screen and dialog lives in [the baseline scenario pack](../../../dev/scenarios/README.md) and runs across viewports via `cargo xtask-art scenarios`.

## Protocol commands (`stdin`)

Send one compact JSON object per line. Blank lines are ignored; EOF or `{"cmd":"quit"}` ends the session cleanly.

Unknown fields are refused: a command with a field that no command takes (a misspelled `capture` key, or `png_path` placed directly on `key`) returns `ok: false` with an `error` that names the field (`unknown field `png_path`, expected one of ...`), and the step does not run. `quit` takes no fields.

| `cmd` | Parameters (`defaults`) | Description |
|---|---|---|
| `start` | `cols` and `rows` (`120` and `40`; in a script, the `--dev-viewport` value of each one that is not named; `0` is refused), `game` (`"menu"` or variant slug; omitted or empty opens `"menu"`), `seed`, `date` (`"YYYY-MM-DD"`; none), `options`, `undo` (`true`), `ascii` (`false`), `sound` (`false`), `reduced_motion` (`false`), `colors` (`"truecolor"`; accepts `"16"`/`"ansi16"`, `"256"`/`"ansi256"`, `"truecolor"`/`"true_color"`, `"auto"`), `lang` (`"en-US"`; accepts offered locale ids or complete POSIX/BCP 47 tags), `theme` (`"dark"`; also accepts `"highcontrast"` for `"high_contrast"`), `include_text` (`false`), `include_state` (`true`), `capture` | Creates or replaces the headless session at `frame_id: 0`. `game` is `"menu"` or the slug of a variant; an unknown game, theme or language is answered with the valid names, for example ``unknown game `…`; valid games are: …``. `date` is the day on which the virtual clock starts, at midnight UTC; a day that the calendar does not have is refused. `options` holds the rule options of the game and `undo` whether undo and redo are allowed (see [Rule options of a deal](#rule-options-of-a-deal)). Without `sound` the session has no sound device; with it a simulated output is ready with the pieces of the embedded library, makes no sound, and plays each piece on the virtual clock, so a `tick` moves its time and ends it. With `reduced_motion` set to `true`, animations (such as win celebrations) open already finished on their static final frame. |
| `key` | `key`, `modifiers` (`[]`: `"shift"`, `"ctrl"`/`"control"`, `"alt"`), `include_text` (`false`), `include_state` (`true`), `capture` | Sends a single key event and steps one frame. Named keys: `Enter` (`Return`), `Esc` (`Escape`), `Tab` (with `shift` becomes `BackTab`), `BackTab`, `Space`, `Backspace`, `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp` (`page_up`/`pgup`), `PageDown` (`page_down`/`pgdn`), `Delete` (`del`), `Insert` (`ins`), `F1`–`F12`, or any single character. An upper-case letter without modifiers is sent with Shift, so `"R"` is Restart and `"r"` is Redo. |
| `play` | `code`, `include_text` (`false`), `include_state` (`true`), `capture` | Plays one move by its code (`S`, `T2-T5x3`, `W-P4.2`, …), the codes the export writes in `legal_moves` and `moves`, as the player's own move: the same counters, sounds, save, undo, hints and win handling, one frame per move. A refused code is `ok: false` with the reason and changes nothing, not even the frame. See [Playing a move by its code](#playing-a-move-by-its-code). |
| `win` | `id`, `include_text` (`false`), `include_state` (`true`), `capture` | Opens the real win screen for celebration `id` over the running game on its first animation frame (or its final static frame with `reduced_motion`), advancing one frame and collecting layout warnings. It is a picture and not a victory; `tick` advances the animation. See [Opening a win screen by id](#opening-a-win-screen-by-id). |
| `win_strip` | `id`, `frames` (`8`; valid: `4`, `8`, `16`), `svg_path`, `png_path`, `scale` (`1`), `name` (scripts only) | Renders only the win dialog for celebration `id` as one SVG and/or PNG film strip in reading order without changing the session, `frame_id`, clock, picker, or sound. Works on any screen after `start`. See [Rendering a win film strip](#rendering-a-win-film-strip). |
| `mouse` | `action` (`"move"`, `"down"`, `"up"`, `"click"`, `"double_click"`, `"right_click"`, `"drag"`, `"scroll_up"`, `"scroll_down"`), `target` or `x` and `y`; for a `drag` `from` or `x` and `y`, and `to` or `to_x` and `to_y`; `button` (`"left"`; `"right"`, `"middle"`; `down` and `up` only), `modifiers` (`[]`), `include_text` (`false`), `include_state` (`true`), `capture` | Dispatches mouse events in a single command without wall-clock waits. See [The mouse](#the-mouse). |
| `action` | `id`, `include_text` (`false`), `include_state` (`true`), `capture` | Selects and opens the menu entry or the settings tab `id` by the keys a player presses: `Down`/`Up` to the entry and `Enter`, or `Tab` to the tab. The ids are the ones the state reports in `actions`, described under [Actions by id](#actions-by-id). |
| `resize` | `cols`, `rows`, `include_text` (`false`), `include_state` (`true`), `capture` | Resizes `TestBackend` and emits a `resized` event. `cols` or `rows` of `0` is refused with `invalid terminal dimensions`. |
| `tick` | `ms` (`0`), `include_text` (`false`), `include_state` (`true`), `capture` | Advances `VirtualClock` deterministically and steps one tick. |
| `snapshot` | `include_text` (`true`), `include_state` (`true`), `svg_path`, `png_path`, `json_path`, `view` (`"full"`), `scale` (`1`), `pointer` (`false`), `name` | Returns the current `frame_id`, optional rendered screen text, and `UiSnapshot` without advancing state; with `svg_path` or `png_path` it also writes the frame, and with `json_path` the export of the game (see [Image files](#image-files)). `name` is only for a script run (see [Running a script](#running-a-script)). |
| `export` | `view` (`"player"`), `format` (`"json"`) | Answers with the export of the game ([Snapshot export](snapshot.md)) as text in the `export` field of the response, with the state, without advancing the frame. Unlike `snapshot`'s `json_path`, whose view defaults to `"full"`, `view` here defaults to `"player"` and `format` to `"json"`; `"full"` and `"toml"` are answers only when asked for. A frame without a game (see [Image files](#image-files) for what counts as a game) is `ok: false` (`no game is running to export`) with the state still included. In a script `export` is refused (see [Running a script](#running-a-script)). |
| `describe` | — | Answers what a `start` accepts, in the `offered` field: the games, the themes, the languages and the rule options of the games (see [What a start offers](#what-a-start-offers)). It takes no field, may be sent before any `start`, creates no session, draws no frame and changes nothing; `frame_id` is the running frame or `null`. Refused in a script. |
| `synthetic_trace` | `frames` (`1`) | Debug builds only (`#[cfg(debug_assertions)]`): records synthetic hovered-footer frames for warning-plumbing tests of the bridge and returns their `warnings` without `state` or `text_frame`. |
| `quit` | — | Emits a `quit` event and terminates the bridge loop cleanly (includes the final `state`, `frame_id` and `warnings` when a session was running). |

## The mouse

The bridge sends what a terminal reports, so a script can do all a mouse can:

- `down` presses `button` and `up` releases it. While a button is held, `move` is a drag of that button, not a plain move; if another button is pressed, the last one counts. It is released by its `up` (also the one inside a click of that button) or by a new `start`; keys and other commands keep it.
- `drag` presses the left button at its start, drags through the cells of the straight line to its end (one event and one frame per column or row of the longer side) and releases it there. Both ends must be inside the terminal.
- `scroll_up` and `scroll_down` turn the wheel one step over the given place. The board zooms only with `"modifiers": ["ctrl"]`.
- `click`, `double_click` and `right_click` press and release at once.

An unknown `action` or `button`, a `button` on another action, a field of `drag` outside `drag` or a missing place is `ok: false`; it draws nothing and keeps the held button.

### Targets by name

A place is a cell (`x` and `y`, or `to_x` and `to_y` for the end of a `drag`) or the name of a target. Every `state` lists the targets of its frame in `targets`, each with its `id`, its `kind` and the cell `x`,`y` a named event is sent to:

```json
{"id":"T3","kind":"pile","x":39,"y":11}
```

```json
{"cmd":"mouse","action":"click","target":"S"}
{"cmd":"mouse","action":"drag","from":"TC","to":"T7"}
```

- `target` is for every action except `drag`, which takes `from` and `to`. Each end of a `drag` is given on its own, so one can be a name and the other a cell.
- The events are the same as for a cell: a name only finds the cell. The list comes from the places the mouse handling itself reads, and the cell is the middle of the part of the target that shows, so an overlapped card is clicked on a cell of its own.
- A target that a click cannot reach, such as a card under an open window, is not in the list.
- Names are read exactly as listed, and they hold for that frame: ask for the state again after a step.

| `kind` | `id` |
|---|---|
| `pile` | The pile code of the snapshot notation (`S`, `W`, `T3`, `F1`, `C1`, `R1`, `P4.2`). The click lands on its top card, or on the empty slot. |
| `card` | The card code (`KH`, `TC`) of a face-up card that shows. When a game of two decks shows one code more than once, each of those cards is named with its place, `<card>@<pile>.<position from the bottom>` (`KH@T2.5`). A face-down card has no name, and neither has a card under the top one of the waste, a reserve or a foundation: a click on it counts for the top card. |
| `button` | A button of a screen, a window or a panel: `new_game`, `close`, `yes`. A control inside a row of the settings starts with the id of that row (`theme.next`, `theme.reset`, `master.listen`, `master.switch`), the favourite mark of a game is `favourite.<game>` (`favourite.klondike_one`), and a button of the key line starts with `footer.` (`footer.hint`). |
| `entry` | A row of a menu, a list or a settings tab: `settings` in the main menu, `klondike_one` in the game menu, `theme` in the settings, `option.aura` in the quick options, `moves.undo` among the possible moves. |
| `tab` | A tab of the settings (`display`, `cards`, `sound`, `popular`, `gameplay`, `rules`, `seasons`, `system`) or of the help window (`help_window.rules`, `help_window.rules.golf`). |
| `slider` | The track of a volume slider: `master` in the settings, `sound` in the quick options. A click sets the volume of its middle, a `drag` with the slider as `from` and a cell as its end sets any other. |

The ids are the same in every language. On top of that:

- An open window offers only its own places. A help window docked at the side leaves the screen beside it, so both are listed; the names of the help window start with `help_window.`.
- A slider that cannot be used now, for example without sound (`sound` of `start`), is an `entry` with the same id: a click on it only shows why. The win screen is the exception: without sound it offers no sound controls, so `win_volume`, `mute_now` and `mute_always` are not targets there at all.
- The solver answers of the quick options (`answers`) are listed only while a check runs: a click on them stops it.
- What is scrolled out of view is not in the list, and neither are the scroll bars: use `scroll_up` and `scroll_down`, or a `drag` between cells.
- A game in a history is named by its place in the list (`game.1`), a deal of a chosen level by its seed (`seed.40`).

Refusals of a place, each before anything is drawn:

- a name the frame does not offer: ``unknown target `T9`; the targets are: S, W, F1, …``, or ``unknown target `T9`; nothing on this frame can be clicked by name``;
- a name and a coordinate for one place: ``give either `target` or `x` and `y`, not both``;
- neither a name nor both coordinates: ``the mouse needs a place: `target`, or `x` and `y` ``;
- `target` on a `drag`: ``` `drag` takes `from` and `to`, not `target` ```.

## Rule options of a deal

`options` of `start` is an object of the rule options of the game, by their saved names and values, and `undo` says whether undo and redo are allowed (default `true`). The options are the ones the export lists under `options` (see [Snapshot export](snapshot.md)), and the names, the values and the messages of the errors come from the definitions the games carry, so they cannot drift apart. A game with no rule options takes none, and the main menu takes no game at all. The options become the rule options of the session, as a click in Settings would set them, so the settings screen shows them, New game deals with them again and the winnable search stays off for rules it does not model; they live in memory, never in a file.

```json
{"cmd":"start","game":"klondike","seed":12345,"options":{"klondike_passes":"three"}}
{"cmd":"start","game":"freecell","seed":12345,"options":{"freecell_cells":"two"},"undo":false}
```

The optional values are the serialized form of `GameOptions`: `klondike_passes` is `unlimited`, `three` or `one`, `freecell_cells` is `four`, `three`, `two` or `one`, the other options are `true` or `false`. A refused `start` leaves the running game as it was and answers with one of these, before anything is dealt:

- `options` is not an object: `` `options` must be an object of rule options, such as {"freecell_cells": "two"} ``;
- a name no game takes: ``unknown rule option `foo`; the options are: klondike_passes, klondike_any_empty, spider_deal_empty, freecell_cells, golf_wrap, golf_king_stops, tripeaks_no_wrap, canfield_draw_one, canfield_partial_move, belle_lucie_merci, monte_carlo_auto_close, nestor_reserve_row``;
- a name of another game: ``rule option `golf_wrap` does not belong to `klondike`; its options are: klondike_passes, klondike_any_empty``;
- a game without rule options: ``` `pyramid` has no rule options, so `golf_wrap` cannot be set ```;
- a value of the wrong type: ``rule option `klondike_any_empty` takes true or false, got `"yes"` ``;
- a value the option does not take: ``rule option `klondike_passes` has no value `two`; the values are: unlimited, three, one``.

The keys are read in alphabetical order, the order of the map the command is parsed into, and the first refusal is answered. `null` counts as not given, as for every optional field of `start`.

## What a start offers

`describe` answers, before any game and without a frame, the values a `start` accepts: the games (`"menu"` first, then the slug of every variant in menu order), the themes by their serde names, the languages by their id, the rule options of the games, and the win celebrations a `win` command accepts (each with `id`, `family`, English `title`, `frames` and `duration_ms`, built from `CelebrationId::ALL` and its registry). It takes no field, creates no session and changes nothing; only the answer's own `offered` field differs from an empty response.

```json
{"cmd":"describe"}
```

```json
{"frame_id":null,"ok":true,"events":[],"warnings":[],
 "offered":{
   "games":["menu","klondike_one","klondike_three","…"],
   "themes":["dark","light","high_contrast","monokai","dracula","nord","gruvbox","snowy_holidays","fireworks_eve","tokyo_night","miami_day","rio_by_day","venice_by_night","rose_garden","chocolate_box"],
   "langs":["en-US","pl-PL","…"],
   "options":[
     {"name":"klondike_passes","type":"choice","choices":["unlimited","three","one"],
      "games":["klondike_one","klondike_three"]},
     {"name":"golf_wrap","type":"bool","games":["golf"]}
   ],
   "wins":[
     {"id":"drum_roll_1","family":"drum_roll","title":"Steady drum roll","frames":…,"duration_ms":…}
   ]}}
```

An option is listed once, with the stable keys of every game that takes it; the default of a `choice` is its first entry and a `bool` defaults to `false`. The list is the one the errors of `start` and the MCP server's schema are built from, so the three cannot disagree. `offered` appears in this answer only.

## Actions by id

`action` reaches a screen entry by its name, never by a count of key presses: a script that wants the settings says `settings`, so an entry added above it moves the presses, not the name. The ids come from the screen's own list — `MenuItem` of the main menu and `Tab` of the settings — and every state reports that list in `actions`, in the order the screen draws it. `actions` is the list a script reads; this page does not repeat it.

`actions` is `null` on the board, on the game picker, on the statistics and on the achievements screens: those have no entries to name, and `action` is refused there. An entry the screen knows but does not offer now stays in the list with `"available": false` (today the Resume of the main menu before a game is saved).

The command presses the keys and steps one frame per key, so `frame_id` advances by the number of presses: an entry takes one `Down` or `Up` per row between the focused entry and the wanted one, then `Enter`; a tab takes one `Tab` per tab between the open one and the wanted one, wrapping at the last. The response is the last frame's, with the events of the whole command and the layout warnings of **every** frame it drew, each finding once (the same code, place and message describe one problem, however many frames it appears in), as for `mouse`. Before `Enter` the command checks that the entry has the focus, and after it that the screen, the page or the window changed; a key that no longer reaches the entry fails instead of taking the wrong picture.

Every refusal before the first press is `ok: false` and steps no frame:

- a terminal below the minimum grid, where the game takes no key: ``the terminal is smaller than the game's minimum of 100x30, where it takes no key``;
- an unknown id lists the ids that work now: ``unknown action `stat` on the main menu; the ids are: new_game, new_game_from_seed, stats, achievements, settings, how_to_play, help, quit``;
- an id the screen knows but does not offer now: ``action `resume` is not available on the main menu now``;
- a screen without ids: ``the board offers no action ids in this state``;
- the menu's keys are elsewhere — the language selector, a focused docked help window, or a window over the menu: ``the keyboard focus is not on the entries of the main menu``.

A key that no longer reaches the entry is ``the keys did not reach `settings` ``: the command has already stepped by then, so its response is the last frame it drew, `ok: false` with that message and the warnings of the frames before the failure, and no `capture` is written; the run is a bug in the keys or in the list, not a wrong path.

## Playing a move by its code

`play` takes a code of the snapshot notation (see [Snapshot export](snapshot.md)): `S` turns the stock, `<from>-<to>` moves cards with `x<n>` above one, and a removal names its places (`W-P4.2`, `W-`). The codes are read for the running game, so a code of another variant is not a move. The move goes through the same path as a move made by hand, so the counters, the sounds, the save, undo and the win dialog are the player's own: one move, one frame.

A `play` that cannot run is `ok: false` with one of these reasons, and changes nothing — the same state, the same move count, no save, no sound and no frame:

- a code that cannot be read: ``the move code `T2-` cannot be read: `T2-` at offset 3 is not a move code, expected e.g. `S`, `T3-F1` or `P4.2-W` ``;
- a move the rules refuse now, with the engine's reason: ``` `W-T1` cannot be played: pile Waste has no cards to move ```;
- nothing can be played: ``the terminal is smaller than the game's minimum of 100x30; nothing can be played on it``, ``play works only on the board; the main menu is shown now``, ``the quit question is open; answer it first``, ``the game is won``, ``the game is paused; close the pause dialog first``, or ``the quick options window is open; it has to be closed first`` — the name is that of the open dialog (help window, guide window, possible moves window, quick options window, player window, win screen, confirmation, graphics check, notice, search dialog, no-moves dialog, no-win dialog).

A move picked up by the hand is put back by the played move, as it is by a move of the mouse. Cards carried over a refused code stay where they were.

## Opening a win screen by id

`win` opens the real win dialog over the running game for any registered celebration `id`, including season celebrations whose family is turned off in settings:

```json
{"cmd":"win","id":"snowman_bow"}
```

It starts on the first frame of the animation (`frame: 0`, `done: false`), or already finished on the final static frame when `start` set `reduced_motion` to `true`. `tick` advances the animation; `Esc` skips while animating and closes once finished, returning to the game as it was. The command takes `include_text`, `include_state` and `capture`, counts one frame and collects layout warnings like every stepping command.

It is a picture and not a victory: statistics, history, achievements, saves and the export do not change, no `game_won` event is reported, personal bests are not read, and the celebration picker draws the same wins afterwards as without it.

Every refusal returns `ok: false`, records no layout warnings and changes nothing, not even the frame:

- an unknown id lists the valid ids: ``unknown win `foo`; valid wins are: drum_roll_1, drum_roll_2, …``;
- before `start`: ``no session started; send `start` first``;
- a terminal below the minimum grid: ``the terminal is smaller than the game's minimum of 100x30; no win can be shown on it``;
- outside the board: ``win works only on the board; the main menu is shown now`` (or the name of the screen shown);
- without a running game: ``no game is running``;
- while the quit question is open: ``the quit question is open; answer it first``;
- while another window is open (including docked help): ``the game is paused; close the pause dialog first`` or ``the quick options window is open; it has to be closed first`` (with the name of the open dialog).

## Rendering a win film strip

`win_strip` draws only the win dialog for any registered celebration `id` (including seasons that are turned off) as one composite film strip, using the session's theme, color depth, ASCII mode, language, `reduced_motion` and sound status:

```json
{"cmd":"win_strip","id":"snowman_bow","frames":8,"svg_path":"/tmp/strip.svg","png_path":"/tmp/strip.png"}
```

- `frames` accepts `4`, `8` (default) or `16`. Evenly spaced distinct frames are chosen, always including the first and last frame. When an animation has fewer frames than requested, every frame is drawn once; under `reduced_motion` (or for a single-frame celebration), only the final static frame is drawn.
- Layout is reading order (left to right, top to bottom): 1 column for 1 frame, 2 columns for 2–4 frames, and 4 columns for 5–16 frames. Each tile carries a developer label below it (`frame <index>  <ms> ms`).
- Because it renders onto a scratch buffer without touching the screen, board or modals, `win_strip` works everywhere after `start` (main menu, board, settings, stats, achievements, while another modal or win screen is open, and below the minimum terminal size). It never changes the session, `frame_id`, virtual clock, celebration picker, audio or layout warnings.
- Refusals: missing session (`no session started; send \`start\` first`), unknown `id` (same message and valid id list as `win`), invalid `frames` (``invalid frame count `N`; valid counts are: 4, 8, 16``), invalid `scale`, duplicate output paths, missing output path outside a script, or unwritable file.
- Inside `--dev-script`, `svg_path` and `png_path` are refused and the runner writes `frames/NNNN-<name>.svg` and `.png` (no JSON export).

## Image files

Every command that makes a frame (`start`, `key`, `play`, `win`, `mouse`, `action`, `resize`, `tick`) accepts an optional `capture` object, and `snapshot` takes the same fields directly. The frame is written after the step, so `capture` on a `key` shows the state that key produced:

- `svg_path`: writes the SVG of the frame (the same theme and colors as the session; `viewBox` = cell size × grid size, 9 × 19 px per cell by default).
- `png_path`: writes a PNG rasterized from that SVG with `oxysol-snapshot` (using `resvg`).
- `json_path` (`snapshot` only): writes the JSON export of the game of the same frame ([Snapshot export](snapshot.md)), so the picture and the export belong to one `frame_id`. `view` is `"player"` or `"full"` and defaults to `"full"` for the developer tools; without a `json_path` it has no effect. The elapsed seconds of the export come from the virtual clock, so two runs of one scenario give the same file. A frame has a game while the board holds a started session — from the first game started in the current bridge session, even when the screen shown is the main menu, the settings or a modal over the board, until a new `start` replaces the session; before any game is started it has none, and a `json_path` there is refused with `ok: false` (`no game is running to export`) before any file is written.
- `scale`: integer `1` to `4` (default `1`), applied to the PNG only. Any other value is refused with `ok: false` before the step runs.
- `pointer`: boolean (default `false`). When `true`, draws a deterministic two-tone outline (a 1 px `#ffd400` inner ring inside a 1 px `#000000` outer ring) just outside the cell of the last mouse event sent in the current session (for a `drag`, its end cell). The mark is an SVG/PNG overlay only: it does not modify the cell buffer, `text_frame` or `state`, and leaves the glyph inside the cell uncovered. When `false` or omitted, the pictures are byte-for-byte unchanged. When `true` before any mouse event has been sent (or after a new `start`, which clears it), or when the last mouse cell lies outside the frame after a `resize`, no error is raised and no mark is drawn. On a frame edge, the parts of the outline that fall outside the `viewBox` are clipped.

A PNG may not have more than 100 000 000 pixels (width times height). A larger one, such as a grid at scale 4 whose PNG would exceed that, is refused with `ok: false` before any pixel memory is allocated; no file is written.

Both paths are resolved to absolute paths. The path must name a file (not a folder, and not a path ending in `..`), and its folder must exist; both are checked before anything is written, and the folder is never created. Each file is written to a temporary file in the same folder and renamed over the target, so an existing file is replaced and a reader never sees a half-written image.

The PNG uses only the embedded `oXySol Mono` font (`assets/fonts/oXySolMono-Regular.ttf`, compiled into the binary). System fonts are never loaded, so the same frame gives the same pixels on every OS. Bold and italic text use the same regular face. If a PNG shows letters as empty boxes or shows no text at all, the embedded font did not load; that is a bug, not a missing system font.

Example: start Klondike on a fixed deal, then take a PNG at scale 2 after one key:

```json
{"cmd":"start","game":"klondike","seed":12345,"cols":120,"rows":40,"theme":"dark","include_state":false}
{"cmd":"key","key":"s","include_state":false,"capture":{"png_path":"/tmp/after-s.png","scale":2}}
```

The second response has `"frame_id":1` and an `images` list with `path`, `format` (`"svg"` or `"png"`), and `width` and `height` in pixels (for the example, `2160` × `1520`).

A file that cannot be written returns `ok: false`, and the session stays alive. The step has already happened, so the response is the step's own response: `frame_id` is the new frame, `events` are the events of that step, and `state` and `text_frame` are included when requested. Only `images` is missing, and `json` with it when a `json_path` was asked for. The `error` names the path and the cause:

- a missing folder: ``the folder of `C:\out\deal.svg` does not exist``;
- an operating-system failure: ``cannot write `C:\out\deal.svg`: <system message>`` (the system message is the source error, added once).

Any SVG written before a failing PNG stays on disk, and any picture written before a failing JSON stays on disk.

Two outputs of one command that name the same file are refused with ``two outputs name the same file `…` `` before any file is written.

## Responses (`stdout`) and `--dev-log`

Every command returns one flushed JSON line:

- `frame_id`: `u64` or `null`
- `ok`: `true` or `false`
- `error`: message explaining malformed JSON, unknown commands, invalid parameters or failed writes; left out when `ok` is `true`
- `state`: `UiSnapshot` and the `targets` of the frame (see [Targets by name](#targets-by-name)) when `include_state` is `true` (left out otherwise); while a win screen is open (after either `win` or a real win), `state.win` reports `{"id":"…","frame":0,"frames":…,"done":false,"sound":true,"piece":{"id":"…","title":"…","length_ms":…,"position_ms":…,"playing":true}}` when `sound` is on (with `position_ms` following `tick`, stopping at `length_ms` and stopping on skip or mute; cleared when the win closes), or `{"id":"…","frame":0,"frames":…,"done":false,"sound":false,"piece":null}` without sound; otherwise `null`
- `text_frame`: newline-joined screen buffer when `include_text` is `true` (left out otherwise)
- `events`: semantic diffs from the step (`screen_changed`, `mode_changed`, `overlay_changed`, `focus_changed`, `hover_changed`, `move_applied`, `move_rejected`, `status_changed`, `game_won`, `resized`, `quit`)
- `images`: the image files written by `capture` or `snapshot` (`path`, `format`, `width`, `height`); left out when no file was written
- `json`: the absolute path of the export file written by `snapshot` with a `json_path`; left out when none was written
- `export`: the text of the export answered by the `export` command; left out when none was answered
- `offered`: the values a `start` accepts, answered by the `describe` command (see [What a start offers](#what-a-start-offers)); left out on all other commands
- `warnings`: the layout linter's findings for every frame the command drew (P8-06), each `{code, severity, message, rect, frame_id}`, one entry per finding even when several frames show it; an empty list when the frames are clean or nothing was drawn. The codes and their fixed severities: `OVERLAY_TOOLTIP_LEAK`, `RECT_CLIP_OR_OVERFLOW`, `MODAL_GEOMETRY_JUMP` and `STATUS_FOOTER_COLLISION` are `error`; `DUAL_ACTIVE_FOCUS`, `STICKY_HOVER_AFTER_KEY`, `TEXT_TOUCHES_BORDER` and `HIDDEN_FALLBACK` are `warning` (see [What the linter finds](#what-the-linter-finds))

When `--dev-log <path>` is active, each processed step appends JSON lines tagged by `"kind"`:

- `command`: `{"kind":"command","frame_id":...,"cmd":...,"raw":...}`
- `transition`: screen/mode/overlay/hover/status/resize/win/quit transitions (`"event"`, optional `"from"`, `"to"`, `"cols"`, `"rows"`)
- `focus`: keyboard/UI focus changes (`"from"`, `"to"`)
- `move`: accepted or rejected move outcomes (`"accepted"`, optional `"moves"`, optional `"message"`)
- `error`: `"source": "protocol"` on invalid commands and failed writes; a refused move is a player notice, recorded as a `move` entry, never as an error
- `warning`: one line per layout linter finding of a step (`"frame_id"`, `"code"`, `"severity"`, `"message"`, `"rect"`); `snapshot`, `export` and `quit` draw no new frame and log none

A `start` that ran is recorded (`started` or `restarted`) even when its response is `ok: false` because a file could not be written, and the events of every step are recorded with that step's `frame_id`, also for `ok: false` responses. A step refused before it ran (bad scale, unknown field, no session) writes only its `command` and `error` entries.

### What the linter finds

| Code | Finding |
| --- | --- |
| `OVERLAY_TOOLTIP_LEAK` | A tooltip, or a hover under an open window, is still drawn. |
| `RECT_CLIP_OR_OVERFLOW` | Something is cut. It leaves the screen, or it wants more cells than it has: a card or its frame or aura at the edge of the board, a key line, or a text in the guide, the possible moves or docked Help. A text shortened with an ellipsis counts as cut, and so do rows a side panel has no room for. The title of docked Help is the exception: it is shortened on purpose, as the tab row under it names the page, and is cut only when it has less than two cells. A thick aura drawn thin is not cut; a board with no room even for a thin one is. |
| `MODAL_GEOMETRY_JUMP` | The help window changes its place or size between two tabs. |
| `STATUS_FOOTER_COLLISION` | The status row and the key line overlap, or an error text runs onto the key line. |
| `DUAL_ACTIVE_FOCUS` | Two panes show the main focus. |
| `STICKY_HOVER_AFTER_KEY` | A hover is drawn where the pointer no longer is. |
| `TEXT_TOUCHES_BORDER` | No free cell between a text and a side border of the guide, the possible moves or docked Help, or a text over that border. It holds inside the pane, on its title row, and for the header row, every status row and every key line beside it. |
| `HIDDEN_FALLBACK` | A setting uses a smaller step than the chosen one and the screen does not say so: the card size in the header or the `Game` box of the board, the interface size in its settings row. |

Text under an open window is hidden on purpose, so the last two rules do not check it. Docked Help covers nothing, but another window over it, such as the question before quitting, covers the whole screen.

## MCP (decision T-91)

The MCP server is a program of its own, `oxysol-mcp` (`dev/mcp-server`, not part of `oxysol` and added by no feature): it builds the game, starts it as a child over `--dev-bridge` and turns each MCP tool call into one or more bridge commands, so the session and every rule stay in `oxysol`. It answers `initialize`, `ping` and `tools/list` while the game builds; the tools, the launch command, the waiting and the registration in MCP clients are in [`dev/mcp-server/README.md`](../../../dev/mcp-server/README.md). The repository registers it for its agents in `.mcp.json` at its root.

The server learns the values a `start` accepts from the bridge's `describe` (see [What a start offers](#what-a-start-offers)): the games, the themes, the languages and the rule options become suggestions in the descriptions of the `new_game` arguments, never `enum`s, and a name the code no longer accepts is still refused by the game with its valid ones. `oxysol --dev-bridge` keeps taking any spelling it accepts; MCP is one more client of that protocol, not another bridge.

`new_game` also takes the `date`, `sound`, `colors` and `reduced_motion` of a `start`. The server passes them on unread, so their values and defaults are those of the bridge, and a wrong one is answered with the message of the bridge.

`list_names` returns the offered lists from `describe` (`wins`, `games`, `themes`, `langs` and `options`), optionally filtered to a single `kind`, and works before the first `new_game` (reporting that the game is being built when no cached list exists yet).

`list_pieces` lists every entry of `assets/audio/manifest.toml` in manifest order with its `id`, `kind`, `title`, `tags` and, for effects, `style`. `get_sheet` takes an `id` from that list, never a path, and returns the `.mst` source beside the `.mid` named by the manifest entry; for an effect with one entry per style, an optional `style` selects it (the first manifest entry when omitted). An unknown id, a path, an unknown style and an entry without a sheet each get a clear error, and both tools work before the first `new_game`.

The explanation of the format is the MCP resource `oxysol://docs/mst-format`, which serves `docs/tech/architecture/mst.md` itself (starting with "How to read a sheet") as `text/markdown`; `get_sheet_format` returns the same text for clients without resources. The server reads the manifest, the sheets and the format document as text and depends on no project package.

`get_win_timeline` joins one win celebration's frame timing from `describe` with the piece timeline from `cargo xtask mst timeline <id> --json` on one millisecond axis, returning `last_frame`, `frames`, `sections` and (when `at_ms` is given) the picture frame, section, bar, section bar, beat and playing parts at that moment. It runs `xtask` asynchronously so it does not block or change a running game, and forwards unknown ids and `xtask` errors clearly.

The `win` action of the tool `step` forwards `{"cmd":"win","id":"…"}` unchanged to the bridge (including refusals), opening the real win screen over the running game so it can be stepped with `tick`, skipped or closed with `key: "Esc"`, and captured with `capture_screenshot`.

`capture_win_strip` forwards `{"cmd":"win_strip","id":"…","frames":…}` unchanged to the bridge (no duplicate checks in the server), returning the PNG as MCP image content and both the SVG and PNG file paths and sizes in `images`.

The `mouse` action of the tool `step` takes `target`, `from` and `to` as the bridge does, and the `state` of every tool lists the `targets`.

### Tool answer format

The MCP specification recommends (`SHOULD`) repeating `structuredContent` as serialized JSON inside `content` for backwards compatibility. `oxysol-mcp` intentionally departs from that recommendation to avoid sending every response twice: `structuredContent` stays complete, while `content` carries a short labelled text summary for `list_names`, `list_pieces`, `new_game`, `step`, `capture_screenshot`, `get_logs`, `quit` and all error responses. The summary keeps what a client that reads only `content` needs to continue — full `error`, `failed_action_index`, `frame_id`, `build`, `screen`, `mode`, `overlay`, `win` (id, frame/frames, `done` once finished, and the win piece position/length or `no sound`), `focus`, `status`, `last_error`, `game_stats`, `images` paths and sizes, event kinds, warnings, available `actions` ids, `targets` ids, offered name lists for `list_names`, one line per piece for `list_pieces`, a joined summary line for `get_win_timeline`, and one line per entry for `get_logs` — and points to `get_screen` (for the text frame) and `get_state` (when a game is running, for piles and `legal_moves`). `quit` omits `targets`, `actions` and follow-up hints because the session ends. `get_state`, `get_screen`, `get_sheet` and `get_sheet_format` still return only their export, screen, sheet or format text in `content` (and omit that text field from `structuredContent`); `get_sheet` puts the piece metadata in `structuredContent.piece` and `get_sheet_format` names the resource, and `capture_screenshot` still delivers the PNG as MCP image content alongside the summary text.

A client that reads only `content` loses: target `(x, y)` coordinates and `kind`, `legal_actions` details (`key`, `label`, `active`, `reason`), unavailable `actions` and labels, `dock_mode`, `hover`, `tooltip_visible`, `overlay_rect`, full event payloads, warning `rect`/`severity`/`frame_id`, image `format`, and inline `text_frame` (recoverable via `get_screen`).

## Running a script

`--dev-script <file> --dev-out <dir>` runs a scenario file through the same session and log as `--dev-bridge` (`src/dev_bridge/script.rs`), with no `stdin`, no terminal and nothing on `stdout`. It is built only with the feature `dev-bridge`.

Contents:

- [Arguments](#arguments)
- [The scenario file](#the-scenario-file)
- [The output folder](#the-output-folder)
- [Frames and the manifest](#frames-and-the-manifest)
- [Exit codes](#exit-codes)
- [Example](#example)

### Arguments

| Flag | Meaning |
|---|---|
| `--dev-script <file>` | The scenario: one protocol command per line, as for `--dev-bridge`. |
| `--dev-out <dir>` | The output folder. Both flags are needed together. |
| `--dev-viewport <cols>x<rows>` | The size a `start` gets for each of `cols` and `rows` that it does not name, for example `100x30`; each value is filled on its own. Only with `--dev-script`. Without it the size is 120 × 40. |
| `--dev-strict` | Exit with code `3` when any `error`- or `warning`-level layout linter issue occurred. Only with `--dev-script`. |
| `--seed <u64>` | As for the bridge. |

`--dev-script` with `--dev-bridge` or `--dev-log` exits with code 2 (`cannot be used with`). `--dev-out` alone, `--dev-script` alone, `--dev-viewport` without `--dev-script`, `--dev-strict` without `--dev-script`, an empty value, or a viewport that is not two non-zero numbers joined by `x` exit with code 2 too.

### The scenario file

- Blank lines are skipped. The line numbers in the manifest count them.
- `quit` ends the run, and so does the end of the file.
- A command that fails is recorded and the run goes on with the next line.
- A script refuses `svg_path`, `png_path`, `json_path` and `capture`, because the runner chooses the frame files: `` `svg_path` is not allowed in a script: the runner chooses the frame files ``. `view` is accepted and chooses the view of the export the runner writes beside a game frame (see [Frames and the manifest](#frames-and-the-manifest)).
- A script refuses `export`, because its text would go nowhere in a run: `` `export` is not allowed in a script: `snapshot` writes the export beside the picture ``. The refusal is a recorded command error and the run goes on.
- A script refuses `describe` the same way, because its answer would go nowhere in a run: `` `describe` is not allowed in a script: its answer would go nowhere in a run ``.
- `name` in a snapshot names the frame. It has 1 to 64 characters of `a-z`, `0-9`, `-` and `_`; any other name is the error ``frame name `…` must be 1 to 64 characters of a-z, 0-9, `-` and `_` ``. Outside a script `name` is refused: ``` `name` is only for a script run (`--dev-script`) ```.

### The output folder

The runner marks the folder as its output with an empty file, `.oxysol-dev-out`, which it writes first, before `frames/` and the log.

- A missing folder is created, with its parents. An empty folder is used.
- A folder that holds the marker and nothing except the marker, `frames/`, `logs.jsonl` and `manifest.json` is the output of an earlier run, also one that was killed before its manifest was written. The runner clears `frames/`, `logs.jsonl` and `manifest.json` and keeps the marker. Before it clears `frames/`, every entry in it must be a frame file (`NNNN-<name>.svg`, `.png` or `.json`), so no other file is deleted.
- Any other folder that is not empty is refused, with ``output folder `…` is not empty and is not the output of an earlier run``, and nothing in it is touched. A `manifest.json` alone (for example from another tool) is not an output of a run.
- An output path that is a file, or a folder that cannot be created or read, is refused with ``cannot use output folder `…` `` and its cause.
- `logs.jsonl` is the structured log of `--dev-log`. It holds no times and no paths, so two runs of one scenario give the same file.

### Frames and the manifest

Every valid `snapshot` writes `frames/NNNN-<name>.svg` and `frames/NNNN-<name>.png`; a frame with a game (as defined under [Image files](#image-files)) also writes `frames/NNNN-<name>.json`, the export in the `view` the snapshot names (`"full"` by default), of the same `frame_id` as its pictures. A frame without a game writes no JSON and is no error. `NNNN` counts the snapshots of the script from `0001`. `<name>` is the `name` field, else `frame-<frame_id>`. `scale` works as usual for the PNG. A frame that cannot be written is an error entry, such as ``cannot write `frames/0001-menu.png`: <the operating system's message>``. Paths in messages of a script are relative to the output folder, so the log and the manifest hold no absolute path.

`manifest.json` is written last, atomically, pretty-printed with a final line break. Every path in it is relative to the output folder and uses `/`.

| Field | Meaning |
|---|---|
| `version` | The build version (`CARGO_PKG_VERSION`). |
| `scenario` | The scenario path as given, with `/` as separator. |
| `seed` | The first seed known: the seed of the game a `start` dealt, or the `seed` the `start` names, or `--seed`, taken from the first `start` that has one. `null` when no `start` had one and there was no `--seed`. |
| `viewports` | The different sizes of `start` and `resize`, in order of first appearance. |
| `elapsed_ms` | The sum of the `ms` of every `tick` that ran (the virtual time). |
| `frames` | One entry per written frame: `name`, `svg`, `png`, `frame_id`, `cols`, `rows`, and `width` and `height` of the PNG in pixels; a frame with a game also has `json`, left out for a frame without one. |
| `errors` | One entry per failed command: `line` (from 1), `cmd` (the command name; `null` when the line is not JSON or names no known command) and `message`. |
| `warnings` | Every layout linter finding of the run, in order, shaped as in the bridge responses. |
| `exit_reason` | Why the run exited: `"ok"`, `"command_errors"`, or `"lint_issues"` (when `--dev-strict` is set and `warnings` is non-empty). |

Two runs of one scenario with one seed and one viewport give identical SVG and JSON files, log and manifest; the PNG bytes are only required to keep their dimensions.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Every command ran. |
| `1` | At least one command failed (a short line on `stderr` gives the number and the manifest path), or the script cannot be read, the output folder cannot be used or refused, the dev log or the manifest cannot be written. |
| `2` | The arguments are wrong. |
| `3` | `--dev-strict` was passed and at least one `error`- or `warning`-level layout linter issue occurred (all frames, the log and the manifest are still written). |

### Example

`menu.jsonl`:

```json
{"cmd":"start","game":"menu"}
{"cmd":"snapshot","name":"menu"}
{"cmd":"start","game":"klondike","seed":12345}
{"cmd":"key","key":"o"}
{"cmd":"snapshot","name":"quick-options"}
{"cmd":"tick","ms":1200}
{"cmd":"quit"}
```

Run it with the dev build:

```sh
cargo run --features dev-bridge -- --dev-script menu.jsonl --dev-out out/menu --dev-viewport 100x30 --seed 12345
```

It writes `out/menu/frames/0001-menu.svg`, `0001-menu.png`, `0002-quick-options.svg`, `0002-quick-options.png`, `0002-quick-options.json` (the menu frame has no game, so no JSON), `out/menu/logs.jsonl` and `out/menu/manifest.json`. The manifest of that run:

```json
{
  "version": "0.7.0",
  "scenario": "menu.jsonl",
  "seed": 12345,
  "viewports": [
    {
      "cols": 100,
      "rows": 30
    }
  ],
  "elapsed_ms": 1200,
  "frames": [
    {
      "name": "menu",
      "svg": "frames/0001-menu.svg",
      "png": "frames/0001-menu.png",
      "frame_id": 0,
      "cols": 100,
      "rows": 30,
      "width": 900,
      "height": 570
    },
    {
      "name": "quick-options",
      "svg": "frames/0002-quick-options.svg",
      "png": "frames/0002-quick-options.png",
      "json": "frames/0002-quick-options.json",
      "frame_id": 1,
      "cols": 100,
      "rows": 30,
      "width": 900,
      "height": 570
    }
  ],
  "errors": [],
  "warnings": [],
  "exit_reason": "ok"
}
```

The exit code of that run is `0`. The `scenario` field shows the path as it was given on the command line.
