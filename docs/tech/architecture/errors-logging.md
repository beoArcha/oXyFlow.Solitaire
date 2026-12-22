# Errors and logging

How each kind of failure is handled and where it is logged. Part of the [architecture contract](../README.md).

| Kind | Example | Handling |
|---|---|---|
| Gameplay result | illegal move | `MoveError` → status-bar message and cue, no log |
| Recoverable | corrupt save, read-only directory, no audio device | alert or silent fallback, logged once at the boundary, game continues |
| Operational | terminal refuses raw mode | `TuiError` → `main` logs, message on stderr, exit code 1 |
| Critical / panic | broken invariant | panic hook: restore terminal, write diagnostics, message |

Logs go only to `oxysol.log`; nothing is written to stdout or stderr while the TUI runs.
