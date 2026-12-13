# oXySol MCP server (`oxysol-mcp`)

`oxysol --dev-mcp` (feature `dev-mcp`, decision T-78) serves one headless oXySol session over the Model Context Protocol on stdio. The same bridge commands as `--dev-bridge` drive it (see [`docs/tech/dev-bridge.md`](../../docs/tech/dev-bridge.md#mcp---dev-mcp-decision-t-78)); `--dev-bridge` itself is unchanged. Default and release builds do not know the flag and do not build this package.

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
        "--features",
        "dev-mcp",
        "--target-dir",
        "target/mcp",
        "--",
        "--dev-mcp"
      ]
    }
  }
}
```

The command holds no machine path, so it works in every checkout, and every client that starts a project-level server from the repository root finds it there.

`--target-dir target/mcp` gives the server a target folder of its own. On Windows a running server keeps its program file open, and a build into the shared `target/` would fail to replace `oxysol.exe` while the server runs; `target/mcp` lies under `target/`, which git ignores. `-q` keeps cargo quiet: cargo's own messages would go to `stderr`, and `stdout` carries the protocol only.

The first start compiles every dependency into an empty `target/mcp`: 461 s on Windows in the P8-74 trial (2026-12-12), about 8 minutes. Later starts reuse the folder and answer the client's `initialize` after 0.6 s. A client that gives up waiting during the first start is served by a build made before it:

```sh
cargo build --features dev-mcp --target-dir target/mcp
```

One process is one game, and the process runs the code of the build it was started from: after a change to the game, restart the server (reconnect the client) to see the new screens.

## Tools

| Tool | What it does |
|---|---|
| `new_game(cols, rows, game, seed, options, undo, theme, lang, ascii)` | Starts or restarts the session (`start`); returns the state and text frame. `options` holds the rule options of the game and `undo` whether undo is allowed, as in the bridge's `start`. |
| `step(actions[], include_text)` | Runs one action or a batch of at most 32 actions (`key`, `play`, `mouse`, `resize`, `tick`, `action`), in order; only the last action carries state (and the text frame when `include_text` is set). Stops at the first failed action and reports `failed_action_index`. `play` takes one move code from the `legal_moves` of `get_state` and plays it as the player would: counters, sounds, save, undo and the win screen included. A code holds only for the position it was listed for. |
| `capture_screenshot(format = "png")` | Captures the frame as a PNG (`snapshot`, without advancing a frame): returned as MCP image content, with the file path and the state with its `warnings`. Screenshots are written under a private temp folder with a random name (created on the first capture), which is removed when the server ends. |
| `get_screen` | Returns the current screen as text content, with the state, `frame_id` and `warnings` in the structured result, without advancing a frame. Between two steps it gives the screen as the last step left it, even when that step asked for no text frame. |
| `get_state(view = "player", format = "json")` | Returns the export of the game being played (`export`, without advancing a frame) as text content, with the state and its `warnings` in the structured result. The player view hides face-down cards, the stock order, the seed and the move history; the full view shows everything and is sent only on request. The structured state still names the seed, as in every other tool. |
| `get_logs(tail = 50, warnings_only = false)` | Returns the last `tail` bridge **responses** recorded by the server (ring buffer of 200: `frame_id`, `events`, `warnings`, `error`); `warnings_only` keeps only responses that carried warnings. These are not `--dev-log` file lines. |
| `quit` | Ends the session cleanly and stops the server; the process exits after this call. |

## Which tool when

- `new_game` first: it starts the session, and one process holds one game. `options` and `undo` choose the rules and whether undo is allowed, for example `{"game": "klondike", "seed": 12345, "options": {"klondike_passes": "three"}}` or `{"game": "freecell", "options": {"freecell_cells": "two"}, "undo": false}`; the schema lists the names and values each game takes, and an option of another game is an error naming the ones this game does take.
- `step` to play: keys, mouse clicks, `play` codes from `get_state`, `action` ids from the state, `resize`, `tick`. Read the text frame with `include_text` when the words matter; a batch of up to 32 actions keeps the calls down.
- `get_screen` when the words matter between steps: what the screen says now, where the focus is, what a dialog asks — without advancing the frame and without asking for a picture. Two calls in a row give the same text; after a `step` without `include_text` it gives the screen that step left.
- `capture_screenshot` when the look matters: layout, colour, a focus marker or a picture around a dialog. Text alone cannot show them.
- `get_state` when the rules of the position matter: every pile, the legal moves as codes, the counters. `step` with `play` and one of those codes plays it. The default view shows what a player may see; ask for `view: "full"` only when the check needs the hidden cards, the stock order, the seed or the move history.
- `get_logs` when a step failed and its answer was not kept: the last responses are still there.
- `quit` to end the process; closing the client's input ends it too.

## Registering the server in a client

In every client the launch command is the `.mcp.json` one, run from the repository root:

```text
cargo run -q --features dev-mcp --target-dir target/mcp -- --dev-mcp
```

A client that cannot start a process through cargo starts the built binary instead: `target/mcp/debug/oxysol` (Windows: `target\mcp\debug\oxysol.exe`), with the single argument `--dev-mcp`.

### Claude Code (verified)

Claude Code's documentation describes local stdio servers added with `claude mcp add <name> -- <command> [args...]` (everything after `--` goes to the server), or an `mcpServers` entry in `.mcp.json`. The repository root already holds that entry, so a Claude Code session started in the repository sees the server; to add the same one to another project:

```sh
claude mcp add oxysol -- cargo run -q --features dev-mcp --target-dir target/mcp -- --dev-mcp
```

Source: <https://code.claude.com/docs/en/mcp> (checked 2026-12-10).

### VS Code (verified flow, file format not quoted)

VS Code's current documentation registers a local server through the guided flow — *MCP: Add Server* from the Command Palette, *Command (stdio)*, the launch command, and a server ID such as `oxysol` — with the configuration stored globally or, for sharing, in the workspace-root `.mcp.json`. The launch command to enter is the one above.

Source: <https://code.visualstudio.com/docs/copilot/customization/mcp-servers> (checked 2026-12-10). The JSON fields of the workspace file were not quoted on that page, so this README does not invent them; let the guided flow write the file.

### Gemini CLI (unverified)

**Unverified:** the settings format (expected: an `mcpServers` entry with `command` and `args` in the Gemini CLI settings file) was not checked against the current Gemini CLI documentation for this README. The command and argument above are the values to register; confirm the exact file and keys in your Gemini CLI version's documentation before relying on a copied snippet.

### Antigravity (unverified)

**Unverified:** Antigravity's MCP configuration location and format were not verified against its current documentation for this README. Register a stdio server with the command and argument above through Antigravity's MCP settings UI, and confirm the stored format there.
