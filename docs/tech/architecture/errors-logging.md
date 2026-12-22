# Errors and logging

How each kind of failure is handled and where it is logged. Part of the [architecture contract](README.md).

| Kind | Example | Handling |
|---|---|---|
| Gameplay result | illegal move | `MoveError` → status-bar message and cue, no log |
| Recoverable | corrupt save, read-only directory, no audio device | alert or silent fallback, logged once at the boundary, game continues |
| Operational | terminal refuses raw mode | `TuiError` → `main` logs, message on stderr, exit code 1 |
| Critical / panic | broken invariant | every thread writes one record to the current log; the main thread restores the terminal and shows the message |

Logs go only to `oxysol.log` and `oxysol.prev.log`; nothing is written to stdout or stderr while the TUI runs. Each file is at most 512 KiB (1 MiB together). At start a non-empty `oxysol.log` moves to `oxysol.prev.log`, replacing the older one; a relaunch of the same run (`--new-window`) appends to the current log instead. During a run `oxysol.log` rotates the same way before a write would pass 512 KiB, and a single long line is cut at the limit. A failed move keeps the game running and continues in the present `oxysol.log`. The panic hook writes through the same writer and restores the terminal only on the main thread.
