# Errors and logging

How each kind of failure is handled and where it is logged. Part of the [architecture contract](README.md).

| Kind | Example | Handling |
|---|---|---|
| Gameplay result | illegal move | `MoveError` → status-bar message and cue, no log |
| Recoverable | corrupt save, read-only directory, no audio device | alert or silent fallback, logged once at the boundary, game continues |
| Operational | terminal refuses raw mode | `TuiError` → `main` logs, message on stderr, exit code 1 |
| Critical / panic | broken invariant | every thread writes one record to the current log; the main thread restores the terminal and shows the message, see [After a panic](#after-a-panic) |

## The log files

Logs go only to `oxysol.log` and `oxysol.prev.log`; nothing is written to stdout or stderr while the TUI runs. Each file is at most 512 KiB (1 MiB together). At start a non-empty `oxysol.log` moves to `oxysol.prev.log`, replacing the older one; a relaunch of the same run (`--new-window`) appends to the current log instead. During a run `oxysol.log` rotates the same way before a write would pass 512 KiB, and a single long line is cut at the limit. A failed move keeps the game running and continues in the present `oxysol.log`. The panic hook writes through the same writer.

A log that cannot be opened does not stop the game: one line on stderr names the file and the cause. A failed `--new-window` is one
`error` with its whole chain of causes, written by `main`, and it names the programs without their folders; the attempt with each program is a `debug` line.

## After a panic

- **The terminal is restored once.** The panic hook on the main thread and the guard of `oxysol_tui::run` both ask for it, and only the
  first one does it: a second time would move the cursor back and the shell prompt would cover the message. A terminal that is not
  in game mode is left alone. A panic on another thread is only logged, and the game keeps its terminal.
- **The order in the hook** is the terminal, the message on stderr, the log record. A panic inside the hook aborts the process, so the
  terminal comes first. The hook never waits for the log writer, which the panicking thread may hold: a step of the restore that failed
  stops no other step and is written with the panic record.
- **The window stays open.** When the game owns its console window and stdin is a terminal, it waits for Enter, as after an error. It
  waits after unwinding, so the terminal, the font and the full screen are already put back. The exit code stays that of a panic.
- **A panic on purpose.** `OXYSOL_TEST_PANIC=1` panics before the terminal starts, `OXYSOL_TEST_PANIC=game` when the terminal is in game
  mode. No other value counts.

## What a log line holds

- **No folder of the user.** The start line names the storage mode (`home_override`, `portable` or `standard`) instead of the
  data folder; a file is named by its file name only, for example `theme.toml`, the executable, an export or a temporary image. A
  panic record names the source location of the code; an opt-in backtrace can still name build paths. Messages on stderr that tell
  the player where the log is keep the full path.
- **The whole chain of causes.** An error is logged under the field name `error` as a value
  (`error = &error as &dyn std::error::Error`), so the causes below its top line (I/O, move replay, locale, export, priority)
  appear under `error.sources`. Two fields named `error` hold a text that is already put together: the lost sound output and an unusable
  `theme.toml`.
- **No device name above `debug`.** The text of an audio backend error can name a device, so higher levels keep only its kind.

## What is logged at each level

| Level | What |
|---|---|
| `error` | what ends the program (the database cannot be opened, the terminal interface stopped) and an embedded file that is broken (locale, theme, sound library) |
| `warn` | a recoverable failure; a lost sound output, with its kind only; a saved sound or card style that is missing, with its replacement; a single solver query of at least 10 seconds, the worst case the solver aims for (its goal for 90% of the deals is 3 seconds) |
| `info` (default) | the startup summary; every new deal; every resumed game; every finished game (`Won` or `Abandoned`); every applied process priority other than `Normal`; the summary of a winnable-deal search that found a deal, hit its cap, plays an unproven deal or was cancelled; an earned achievement and each notice shown; a refused full screen, window size or console font |
| `debug` | the backend detail of a sound failure; a failed attempt to reopen the sound; the solver queries below 10 seconds; the process priority `Normal`; every `AppEvent`; small refusals of the console that change nothing for the player |

The startup summary says whether there is a saved game, the audio status and settings, the terminal kind, who owns the window, the
glyph mode, the color depth, Unicode, the card font and face, and the card styles. Individual moves are not logged. A summary is
put together only when its level is enabled.

## What is logged once

| Failure | Logged again |
|---|---|
| refused full screen, refused window size, failed read of the history for the main menu | after it has worked once in between |
| failed write | after that same operation has worked once in between; the player gets one alert too |
| failed attempt to reopen the sound | when the failure changes, or after the sound was opened again |
