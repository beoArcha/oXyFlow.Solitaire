# oXySol MCP server (`oxysol-mcp`)

`oxysol-mcp` (decision T-91) is a standalone MCP stdio server that builds oXySol in the background and drives it as a child process over `--dev-bridge` (see [`docs/tech/architecture/dev-bridge.md`](../../docs/tech/architecture/dev-bridge.md)). Because `oxysol-mcp` depends on no game crate, it answers MCP `initialize`, `ping` and `tools/list` immediately while the game compiles.

## Starting it from this repository

The repository registers the server for its agents in `.mcp.json` at its root, in the Claude Code project format:

```json
{
  "mcpServers": {
    "oxysol": {
      "command": "cargo",
      "args": [
        "run",
        "-q",
        "-p",
        "oxysol-mcp",
        "--target-dir",
        "target/mcp-server"
      ]
    }
  }
}
```

The command holds no machine path, so it works in every checkout, and every client that starts a project-level server from the repository root finds it there. `oxysol-mcp` locates the repository root from its working directory and requires no command-line arguments.

`--target-dir target/mcp-server` gives the server binary its own Cargo target folder so it never waits on the lock of the game build (`target/mcp`). `-q` keeps Cargo quiet; `stdout` carries the MCP JSON-RPC protocol only, and any server diagnostics go to `stderr`.

### Pre-building in a fresh checkout

In a fresh checkout, the first connection compiles `oxysol-mcp` itself into `target/mcp-server`, which can exceed a client's 30 s startup limit (about 72 s on Windows). Build the server once beforehand to avoid a cold-start timeout:

```sh
cargo build -p oxysol-mcp --target-dir target/mcp-server
```

To also warm the game build before connecting:

```sh
cargo build --no-default-features --features dev-bridge --target-dir target/mcp
```

`build/build-dev.ps1` (Windows) and `build/build-dev.sh` (Linux and macOS) check that the needed programs are there and run both builds.

### What happens after a code change

- When `oxysol-mcp` starts, it starts `cargo build -q --no-default-features --features dev-bridge --target-dir target/mcp` in the background (detached in its own process group, never killed even when the server exits).
- Each `new_game` runs `cargo build` again (~0.9 s when nothing changed) and reports the git revision observed when the build started in `build` (`{"commit", "has_changes"}`, or `null` outside git).
- The server copies the built game binary into a private temp folder before spawning `--dev-bridge`, so Windows never locks `target/mcp/debug/oxysol.exe` during rebuilds.
- If the built binary changed, `new_game` launches the new process and switches to it only once `start` succeeds. If the build fails or the new `start` is refused, the previously running game stays active and continues answering `get_state`, `get_screen`, `step` and `capture_screenshot`.
- If a build takes longer than 20 s, tool calls return `ok: false` with the elapsed build time and ask the client to call the tool again. `ping`, `tools/list` and `get_logs` remain responsive while a build or game call is in flight.
- Only one `new_game` runs at a time; a second one is told to call again.
- After every successful build, the server asks the game `{"cmd":"describe"}` and stores the offered game, theme, language and option names in memory (for later `tools/list` calls on the same connection) and in `target/mcp/offered.json` (for the next start). The schema advertises plain arguments with those names as suggestions in descriptions rather than `enum`s, so a cached file older than the code never refuses a valid name.

## Tools

| Tool | What it does |
|---|---|
| `list_names(kind)` | Returns the names the game accepts from `describe` (`wins`, `games`, `themes`, `langs` and `options`), or only one list when `kind` is passed. Works before the first `new_game`; says so if the game is still building and no cached list exists yet. |
| `list_pieces` | Lists every entry of `assets/audio/manifest.toml` in manifest order: `id`, `kind`, `title`, `tags` and, for effects, `style`. Works before `new_game`. |
| `get_sheet(id, style)` | Returns the `.mst` sheet source text beside the `.mid` named by the manifest entry for `id`; only manifest ids are accepted, never a path. An effect with one entry per style takes an optional `style` (the first manifest entry when omitted). Refuses unknown ids, paths, unknown styles and entries without a sheet with clear errors. |
| `get_sheet_format` | Returns the format explanation from `docs/tech/architecture/mst.md` as text (how to read a sheet first, then the whole reference); the same text is served as the MCP resource `oxysol://docs/mst-format`. |
| `new_game(cols, rows, game, seed, date, options, undo, theme, lang, ascii, colors, sound, reduced_motion)` | Builds the game if needed, replaces the game process when the binary changed (keeping the old game if the build or `start` fails), starts a session and returns the full state, text frame and `build` revision in `structuredContent`, with a short summary in `content` pointing to `get_screen` and `get_state`. With `reduced_motion: true`, animations open on their finished static picture. |
| `step(actions[], include_text)` | Runs one action or an atomic batch of at most 32 actions (`key`, `play`, `win`, `mouse`, `resize`, `tick`, `action`), in order; only the last action carries state (and the text frame when `include_text` is set) in `structuredContent`, with a short summary in `content`. Stops at the first failed action and reports `failed_action_index`. |
| `capture_screenshot(format = "png", pointer = false)` | Captures the current frame as a PNG (`snapshot`, without advancing a frame): returned as MCP image content alongside a short summary in `content`, with the file path and the full state with its `warnings` in `structuredContent`. With `pointer: true`, draws a two-tone outline around the cell of the last mouse event (no mark before any mouse event or if that cell lies outside the frame after a resize). Screenshots are written under a private temp folder removed when the server ends. |
| `capture_win_strip(id, frames = 8)` | Renders a win celebration as one film-strip image (4, 8 or 16 frames, default 8) without changing the session (`win_strip`, works on any screen after `new_game`). Returns the PNG as MCP image content and both SVG and PNG file paths and sizes in `images`. |
| `get_screen` | Returns the current screen as text content, with the state, `frame_id` and `warnings` in the structured result, without advancing a frame. |
| `get_state(view = "player", format = "json")` | Returns the export of the game being played (`export`, without advancing a frame) as text content, with the state and its `warnings` in the structured result. The player view hides face-down cards, stock order, seed and move history; `view: "full"` shows everything. |
| `get_logs(tail = 50, warnings_only = false)` | Returns the last `tail` bridge responses recorded by the server (ring buffer of 200: `frame_id`, `events`, `warnings`, `error`) in `structuredContent`, with one short line per entry in `content`; `warnings_only` keeps only responses that carried warnings. Never waits on a build. |
| `quit` | Forwards `quit` to any running game (returning its final state in `structuredContent` and a short summary in `content`), ends the game process, and stops the server without killing any running build. |

The server also serves one MCP resource, `oxysol://docs/mst-format` (`text/markdown`), with the same text as `get_sheet_format`. Clients with resources can list and read it; clients without resources call the tool.

## Which tool when

- `list_names` before `new_game` (or any time): returns `wins`, `games`, `themes`, `langs` and `options` from `describe`, optionally filtered with `kind`.
- `list_pieces` for the audio manifest ids, then `get_sheet` with one of those ids for its `.mst` source; `get_sheet_format` or the resource `oxysol://docs/mst-format` for how to read a sheet and the whole format.
- `new_game` first: starts a session on the current code (rebuilding automatically after edits). `options` and `undo` choose the rules and whether undo is allowed, for example `{"game": "klondike", "seed": 12345, "options": {"klondike_passes": "three"}}` or `{"game": "freecell", "options": {"freecell_cells": "two"}, "undo": false}`. `date` shows a season on one of its days (`{"date": "2027-01-28"}`; the main menu asks about it once its low-vision question is answered, for example with a click on `banner.not_now`), `colors` the game in 16 or 256 colors (`{"colors": "16"}`), `sound` the sound controls with a simulated output, and `reduced_motion` animations already on their final static frame.
- `step` to play: keys, the mouse (clicks, drags, the wheel and every button) on cells or on `targets` of the state (`{"kind": "mouse", "action": "click", "target": "T3"}`, `{"kind": "mouse", "action": "drag", "from": "T3", "to": "F1"}`), `play` codes from `get_state`, `win` celebration ids from `list_names(kind: "wins")` (advance with `tick`, skip/close with `key: "Esc"`), `action` ids from the state, `resize`, `tick`.
- `get_screen` when the words, focus or dialogs matter between steps.
- `capture_screenshot` when visual layout, colour or card rendering matters.
- `get_state` when piles, `legal_moves` codes or counters matter.
- `get_logs` to inspect recent bridge responses and warnings without waiting on a build.
- `quit` (or closing `stdin`) to end the game child and stop the server cleanly.

## Registering the server in a client

In every client the launch command is the `.mcp.json` one, run from the repository root:

```text
cargo run -q -p oxysol-mcp --target-dir target/mcp-server
```

A client that cannot start a process through Cargo can start the built binary directly from the repository root: `target/mcp-server/debug/oxysol-mcp` (Windows: `target\mcp-server\debug\oxysol-mcp.exe`), with no arguments.

### Claude Code (verified)

Claude Code's documentation describes local stdio servers added with `claude mcp add <name> -- <command> [args...]` (everything after `--` goes to the server), or an `mcpServers` entry in `.mcp.json`. The repository root already holds that entry, so a Claude Code session started in the repository sees the server; to add the same one to another checkout:

```sh
claude mcp add oxysol -- cargo run -q -p oxysol-mcp --target-dir target/mcp-server
```

Source: <https://code.claude.com/docs/en/mcp> (checked 2026-12-10).

### VS Code (verified flow, file format not quoted)

VS Code's current documentation registers a local server through the guided flow — *MCP: Add Server* from the Command Palette, *Command (stdio)*, the launch command, and a server ID such as `oxysol` — with the configuration stored globally or, for sharing, in the workspace-root `.mcp.json`. The launch command to enter is the one above.

Source: <https://code.visualstudio.com/docs/copilot/customization/mcp-servers> (checked 2026-12-10). The JSON fields of the workspace file were not quoted on that page, so this README does not invent them; let the guided flow write the file.

### Gemini CLI (unverified)

**Unverified:** the settings format (expected: an `mcpServers` entry with `command` and `args` in the Gemini CLI settings file) was not checked against the current Gemini CLI documentation for this README. The command and arguments above are the values to register; confirm the exact file and keys in your Gemini CLI version's documentation before relying on a copied snippet.

### Antigravity (unverified)

**Unverified:** Antigravity's MCP configuration location and format were not verified against its current documentation for this README. Register a stdio server with the command and arguments above through Antigravity's MCP settings UI, and confirm the stored format there.
