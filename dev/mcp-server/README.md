# oXySol MCP server (`oxysol-mcp`)

`oxysol --dev-mcp` (feature `dev-mcp`, decision T-78) serves one headless oXySol session over the Model Context Protocol on stdio. The same bridge commands as `--dev-bridge` drive it (see [`docs/tech/dev-bridge.md`](../../docs/tech/dev-bridge.md#mcp---dev-mcp-decision-t-78)); `--dev-bridge` itself is unchanged. Default and release builds do not know the flag and do not build this package.

Build and run it with:

```sh
cargo run --features dev-mcp -- --dev-mcp
```

or point your MCP client at a built binary, for example `target/debug/oxysol` (Windows: `target\debug\oxysol.exe`). One process is one game: the client starts the process, and the `quit` tool (or end of input) ends it.

## Tools

| Tool | What it does |
|---|---|
| `new_game(cols, rows, game, seed, theme, lang, ascii)` | Starts or restarts the session (`start`); returns the state and text frame. |
| `step(actions[], include_text)` | Runs one action or a batch of at most 32 actions (`key`, `mouse`, `resize`, `tick`), in order; only the last action carries state (and the text frame when `include_text` is set). Stops at the first failed action and reports `failed_action_index`. |
| `capture_screenshot(format = "png")` | Captures the frame as a PNG (`snapshot`, without advancing a frame): returned as MCP image content, with the file path and the state with its `warnings`. Screenshots are written under a private temp folder with a random name (created on the first capture), which is removed when the server ends. |
| `get_state(view = "player", format = "json")` | Returns the export of the game being played (`export`, without advancing a frame) as text content, with the state and its `warnings` in the structured result. The player view hides face-down cards, the stock order, the seed and the move history; the full view shows everything and is sent only on request. The structured state still names the seed, as in every other tool. |
| `get_logs(tail = 50, warnings_only = false)` | Returns the last `tail` bridge **responses** recorded by the server (ring buffer of 200: `frame_id`, `events`, `warnings`, `error`); `warnings_only` keeps only responses that carried warnings. These are not `--dev-log` file lines. |
| `quit` | Ends the session cleanly and stops the server; the process exits after this call. |

## Registering the server in a client

In every client the launch command is the same: the `oxysol` binary built with `--features dev-mcp`, with the single argument `--dev-mcp`. Use an absolute path to the binary; below it is written as `oxysol`.

### Claude Code (verified)

Claude Code's documentation describes local stdio servers added with `claude mcp add <name> -- <command> [args...]` (everything after `--` goes to the server), or an `mcpServers` entry in `.mcp.json`:

```sh
claude mcp add oxysol -- oxysol --dev-mcp
```

```json
{
  "mcpServers": {
    "oxysol": {
      "command": "oxysol",
      "args": ["--dev-mcp"]
    }
  }
}
```

Source: <https://code.claude.com/docs/en/mcp> (checked 2026-12-10).

### VS Code (verified flow, file format not quoted)

VS Code's current documentation registers a local server through the guided flow — *MCP: Add Server* from the Command Palette, *Command (stdio)*, the launch command, and a server ID such as `oxysol` — with the configuration stored globally or, for sharing, in the workspace-root `.mcp.json`. The launch command to enter is:

```text
oxysol --dev-mcp
```

Source: <https://code.visualstudio.com/docs/copilot/customization/mcp-servers> (checked 2026-12-10). The JSON fields of the workspace file were not quoted on that page, so this README does not invent them; let the guided flow write the file.

### Gemini CLI (unverified)

**Unverified:** the settings format (expected: an `mcpServers` entry with `command` and `args` in the Gemini CLI settings file) was not checked against the current Gemini CLI documentation for this README. The command and argument above are the values to register; confirm the exact file and keys in your Gemini CLI version's documentation before relying on a copied snippet.

### Antigravity (unverified)

**Unverified:** Antigravity's MCP configuration location and format were not verified against its current documentation for this README. Register a stdio server with the command and argument above through Antigravity's MCP settings UI, and confirm the stored format there.
