# Driving the Dev Bridge (`--dev-bridge`)

The developer testing bridge (decision T-42) runs the real `App` synchronously over `TestBackend` and `VirtualClock` using one JSON command per line on `stdin` and one JSON response per line on `stdout`.

Default and release builds exclude all bridge and dev-log code (`--dev-bridge` and `--dev-log` exit with code 2 and are omitted from `--help`).

## Building and starting

Build or run with the `dev-bridge` feature enabled:

```sh
cargo run --features dev-bridge -- --dev-bridge
```

Optional flags valid alongside `--dev-bridge`:

- `--seed <u64>`: default starting seed used by `start` when `seed` is omitted in JSON (and initial seed counter for games dealt from the menu).
- `--dev-log <path>`: append-only JSON-lines trace file recording every command, state transition, focus change, move result, and engine/protocol error with `frame_id`. Fails immediately at start-up with a non-zero exit code if `<path>` cannot be opened. Passing `--dev-log` without `--dev-bridge` exits with code 2.

## Protocol commands (`stdin`)

Send one compact JSON object per line. Blank lines are ignored; EOF or `{"cmd":"quit"}` ends the session cleanly.

Unknown fields are refused: a command with a field that no command takes (a misspelled `capture` key, or `png_path` placed directly on `key`) returns `ok: false` with an `error` that names the field (`unknown field `png_path`, expected one of ...`), and the step does not run. `quit` takes no fields.

| `cmd` | Parameters (`defaults`) | Description |
|---|---|---|
| `start` | `cols` (`120`), `rows` (`40`), `game` (`"menu"` or variant slug), `seed`, `ascii` (`false`), `colors` (`"truecolor"`), `lang` (`"en-US"`), `theme` (`"dark"`), `include_text` (`false`), `include_state` (`true`), `capture` | Creates or replaces the headless session at `frame_id: 0`. Game slugs include `klondike`, `klondike_three`, `spider`, `spider_two`, `spider_four`, `freecell`, `pyramid`, `pyramid_classic`, `yukon`, `yukon_russian`, `yukon_alaska`, `yukon_moosehide`, `yukon_australian`, `golf`, `tripeaks`. |
| `key` | `key`, `modifiers` (`[]`: `"shift"`, `"ctrl"`, `"alt"`), `include_text` (`false`), `include_state` (`true`), `capture` | Sends a single key event and steps one frame. Named keys: `Enter`, `Esc`, `Tab`, `BackTab`, `Space`, `Backspace`, `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp`, `PageDown`, `Delete`, `Insert`, `F1`–`F12`, or any single character. An upper-case letter without modifiers is sent with Shift, so `"R"` is Restart and `"r"` is Redo. |
| `mouse` | `action` (`"move"`, `"down"`, `"up"`, `"click"`, `"double_click"`, `"right_click"`), `x`, `y`, `modifiers` (`[]`), `include_text` (`false`), `include_state` (`true`), `capture` | Dispatches mouse events in a single command without wall-clock waits. |
| `resize` | `cols`, `rows`, `include_text` (`false`), `include_state` (`true`), `capture` | Resizes `TestBackend` and emits a `resized` event. |
| `tick` | `ms` (`0`), `include_text` (`false`), `include_state` (`true`), `capture` | Advances `VirtualClock` deterministically and steps one tick. |
| `snapshot` | `include_text` (`true`), `include_state` (`true`), `svg_path`, `png_path`, `scale` (`1`) | Returns the current `frame_id`, optional rendered screen text, and `UiSnapshot` without advancing state; with `svg_path` or `png_path` it also writes the frame (see [Image files](#image-files)). |
| `quit` | — | Emits a `quit` event and terminates the bridge loop cleanly. |

## Image files

Every command that makes a frame (`start`, `key`, `mouse`, `resize`, `tick`) accepts an optional `capture` object, and `snapshot` takes the same fields directly. The frame is written after the step, so `capture` on a `key` shows the state that key produced:

- `svg_path`: writes the SVG of the frame (the same theme and colors as the session; `viewBox` = cell size × grid size, 9 × 19 px per cell by default).
- `png_path`: writes a PNG rasterized from that SVG with `resvg`.
- `scale`: integer `1` to `4` (default `1`), applied to the PNG only. Any other value is refused with `ok: false` before the step runs.

A PNG may not have more than 100 000 000 pixels (width times height). A larger one, such as a grid at scale 4 whose PNG would exceed that, is refused with `ok: false` before any pixel memory is allocated; no file is written.

Both paths are resolved to absolute paths. The path must name a file (not a folder, and not a path ending in `..`), and its folder must exist; both are checked before anything is written, and the folder is never created. Each file is written to a temporary file in the same folder and renamed over the target, so an existing file is replaced and a reader never sees a half-written image.

The PNG uses only the embedded `oXySol Mono` font (`assets/fonts/oXySolMono-Regular.ttf`, compiled into the binary). System fonts are never loaded, so the same frame gives the same pixels on every OS. Bold and italic text use the same regular face. If a PNG shows letters as empty boxes or shows no text at all, the embedded font did not load; that is a bug, not a missing system font.

Example: start Klondike on a fixed deal, then take a PNG at scale 2 after one key:

```json
{"cmd":"start","game":"klondike","seed":12345,"cols":120,"rows":40,"theme":"dark","include_state":false}
{"cmd":"key","key":"s","include_state":false,"capture":{"png_path":"/tmp/after-s.png","scale":2}}
```

The second response has `"frame_id":1` and an `images` list with `path`, `format` (`"svg"` or `"png"`), and `width` and `height` in pixels (for the example, `2160` × `1520`).

A file that cannot be written returns `ok: false`, and the session stays alive. The step has already happened, so the response is the step's own response: `frame_id` is the new frame, `events` are the events of that step, and `state` and `text_frame` are included when requested. Only `images` is missing. The `error` names the path and the cause:

- a missing folder: ``the folder of `C:\out\deal.svg` does not exist``;
- an operating-system failure: ``cannot write `C:\out\deal.svg`: <system message>`` (the system message is the source error, added once).

Any SVG written before a failing PNG stays on disk.

## Responses (`stdout`) and `--dev-log`

Every command returns one flushed JSON line:

- `frame_id`: `u64` or `null`
- `ok`: `true` or `false` (`error` explains malformed JSON, unknown commands, or invalid parameters; the loop stays alive)
- `state`: `UiSnapshot` when `include_state` is `true`
- `text_frame`: newline-joined screen buffer when `include_text` is `true`
- `events`: semantic diffs from the step (`screen_changed`, `mode_changed`, `overlay_changed`, `focus_changed`, `hover_changed`, `move_applied`, `move_rejected`, `status_changed`, `game_won`, `resized`, `quit`)
- `images`: the image files written by `capture` or `snapshot` (`path`, `format`, `width`, `height`); left out when no file was written

When `--dev-log <path>` is active, each processed step appends JSON lines tagged by `"kind"`:

- `command`: `{"kind":"command","frame_id":...,"cmd":...,"raw":...}`
- `transition`: screen/mode/overlay/hover/status/resize/win/quit transitions (`"event"`, optional `"from"`, `"to"`, `"cols"`, `"rows"`)
- `focus`: keyboard/UI focus changes (`"from"`, `"to"`)
- `move`: accepted or rejected move outcomes (`"accepted"`, optional `"moves"`, optional `"message"`)
- `error`: `"source": "engine"` on move/UI errors and `"source": "protocol"` on invalid commands and failed writes

A `start` that ran is recorded (`started` or `restarted`) even when its response is `ok: false` because a file could not be written, and the events of every step are recorded with that step's `frame_id`, also for `ok: false` responses. A step refused before it ran (bad scale, unknown field, no session) writes only its `command` and `error` entries.
