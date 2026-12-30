# Application (`oxysol`)

The binary that wires the packages together: persistence, the command line, seeds, the console,
priority and the clipboard. Part of the [architecture contract](README.md).

- **Persistence:** `SqliteStorage` implements `Storage` over `oxysol.db` in the data directory
  (`OXYSOL_HOME` overrides; an `oxysol.portable` file beside the executable selects `data/` beside it, R-21). Tables: `settings` (one row, JSON), `games` (id, variant, seed,
  started_at, finished_at, outcome, elapsed_ms, moves, undo_allowed, options, proof, restarts, manual_moves, quick_moves, finish_moves, failed_quick, quick_streak, is_deleted, hint_moves, undo_moves), `saved_games` (one row per variant: canonical `variant` JSON primary key, `game_id`, `SessionRecord` as JSON, `elapsed_ms`, `app_version`, monotonic `saved_seq` updated in the write transaction so the last played deal is known across windows), `counters` (`key TEXT PRIMARY KEY, value INTEGER NOT NULL`) and `achievements` (`id TEXT PRIMARY KEY, earned_at INTEGER NOT NULL`). Counter updates (`src/storage/counters.rs`) run in one transaction with one `INSERT ... ON CONFLICT DO UPDATE ... RETURNING value` statement per change (never read-modify-write) so two windows do not lose an update; achievements write with `INSERT OR IGNORE` using the caller's `earned_at_ms` timestamp, and `clear_history` leaves both tables untouched. `save_game` guards its upsert with `WHERE excluded.game_id >= saved_games.game_id`, and `clear_saved_game(variant, id)` deletes with `WHERE variant = ? AND game_id = ?`, each in one statement inside a transaction: if another window replaced an unfinished deal with a newer deal (higher `game_id`), the older window keeps playing its deal to the end and its history row stays accurate without alerting on every move, while the older save and clear leave the newer deal untouched (quietly logging skipped saves at `debug`). `MemoryStorage` applies the same `game_id` rules. `game_counters` and `best_win` (`src/storage/history.rs`) are each one query — `WHERE id = ? AND is_deleted = 0`, and `MIN(elapsed_ms), MIN(moves)` over the non-deleted won rows of one variant and undo mode without one excluded game — instead of reading the whole history; `MIN` ignores NULLs, so a row from before `moves` existed counts for time but not for moves, and a FreeCell row saved under its old bare name `"free_cell"` counts as the classic rules. Schema version in `PRAGMA user_version` (12: v12 replaced the single-row `saved_game` table with per-variant `saved_games`, migrating any existing row with its normalized variant key and dropping `saved_game`, so each game keeps its own unfinished deal while `load_game` resumes the newest `saved_seq`; 11: v11 bumped the version for the Nestor stored variant; 10: v10 bumped the version for the Monte Carlo family stored variants; 9: v9 added `games.hint_moves` and `games.undo_moves`, each `INTEGER NOT NULL DEFAULT 0`, so older rows read 0, O-160; 8: v8 added `counters` and `achievements` with `CREATE TABLE IF NOT EXISTS` and no backfill from old history, O-121; 7: v7 added `games.is_deleted INTEGER NOT NULL DEFAULT 0` for soft-deleting history while keeping `saved_game`, O-120; 6: v6 added `games.options TEXT NOT NULL DEFAULT '{}'`; 5: v5 added `games.manual_moves`, `quick_moves`, `finish_moves`, `failed_quick` and `quick_streak`, each `INTEGER NOT NULL DEFAULT 0`, so older rows read 0 and show no assist line; 4: v4 added `games.restarts INTEGER NOT NULL DEFAULT 0`, so older rows read 0; 3: v3 added `games.proof TEXT`, NULL until the solver has answered; 2: v2 added `games.moves` — NULL for older rows — and `games.undo_allowed INTEGER NOT NULL DEFAULT 1`, by forward migration); a version newer than
  the app knows is `StorageError::Incompatible`, decided from the header bytes before SQLite opens the file (the saved locale is read the same way), so a newer file and its `-journal`, `-wal` and `-shm` side files stay byte for byte unchanged — no migration, recovery, quarantine or journal-mode change touches them, and the player is told that the save comes from a newer version, was left unchanged, and opens after updating the game; a file that is not a readable database is renamed
  to `*.corrupt` (its journal files move beside it under the same suffix), a new empty database is
  opened at the same path in the same start, and `Storage::damaged_database_set_aside` answers yes,
  so the TUI shows one alert through the startup queue. Every other open error (I/O, an incompatible
  version, the backend) stays fatal. A missing row is `Ok(None)`. The TUI decides
  how to react (alert, defaults) and logs there. A settings save merges (O-152): `SqliteStorage` keeps
  the JSON it last read or wrote, reads the stored JSON in the same transaction, and writes the new
  value only for the keys whose value differs from that kept one, so another window's unrelated change
  survives; nested objects merge key by key and a list is replaced as a whole. An unchanged key keeps
  its stored value when there is one and is written when the stored row lacks it, and the kept copy of
  an older row is completed with the loaded values at every path the file did not name, so the first
  save of a missing key does not overwrite what another window wrote for it. A key that neither
  window knows (written by a newer version) stays. A settings read is per key (O-187): a value this
  build cannot read, such as a theme or a language of a newer version or a wrong type inside the
  sound settings, counts as missing for its own key only (a list as a whole), every other setting
  keeps its stored value, and `read_settings` logs one line per unreadable key, naming its path.
  The kept copy carries the loaded value at that path, so the row keeps the unreadable value until
  the player changes that setting and going forward to the newer version restores it. Stored text
  that is not a readable JSON object behaves as before: the load fails, and a save replaces it.
- **Command line (T-10, T-28, T-103):** `src/cli.rs` parses `--version` / `-V`, `--help` / `-h`, `--ascii`, `--colors`, `--game <id>`,
  `--seed`, `--lang <tag>`, `--fullscreen` / `-f` / `-fs`, `--no-fullscreen` (the last full-screen flag wins),
  `--priority <level>` and `--new-window` / `-n` by hand (`Cli::new_window`). A repeated value option takes its last
  occurrence. `--game` accepts the variant ids `Variant::from_slug` accepts (the canonical `spec().name` and its
  aliases) and starts the game through `Effect::Start` at the end of `App::new`: with `--seed` it deals that seed,
  otherwise it uses the saved options, undo mode and winnable-only search, like the game picker. A waiting deal of the
  same game is resumed when no `--seed` is given; with `--seed`, a waiting deal of the same game with at least one move
  is given up only after the player confirms in a question on the main menu (without a move it is given up at once, and a
  failed load leaves the saved game unknown and does not ask), while waiting deals of other games stay untouched. An unknown game is
  a usage error listing the canonical ids on their own line. `--lang` accepts an offered locale id or a language tag `Locale::from_language_tag`
  matches that is complete; an unknown or incomplete language is a usage error listing the offered ids. It selects
  the language of the help, the version, the errors and the game for this run only: `App` keeps the stored locale in
  `locale_baseline`, applies the run locale to `Settings::locale` for the screen and writes the stored locale again
  when another setting is saved, so the override never reaches storage; changing the language in Settings or the menu
  clears the baseline and saves the new language. `--ascii` works the same way for the Symbols setting (`Deps::start_ascii`,
  `app/ascii_run.rs`): the run draws ASCII, every save writes the stored symbols, and only symbols the player chooses in that run
  are saved. Until then the terminal counts as one without Unicode, so the row has no changed mark and a reset stays with ASCII. `main` selects the last valid `--lang` with `cli::requested_locale`
  before `parse` so the error text uses the language of the line; `parse` is pure. `--game` and `--lang` conflict with
  the dev modes. The help lists exit codes `0` (success), `1` (the game stopped because of an error) and `2` (wrong
  arguments or no console window). Under feature `dev-bridge` (`dev-bridge = ["oxysol-tui/dev", "dep:oxysol-snapshot"]`, off by default), `--dev-bridge` (with optional `--dev-log <path>`) starts the synchronous JSON-lines bridge (`src/dev_bridge/`, decision T-42; see [dev-bridge.md](dev-bridge.md)) over `stdin`/`stdout` without touching SQLite or the terminal, emitting layout-linter `warnings` in every bridge response and `"kind":"warning"` entries in `--dev-log` (P8-06). The bridge writes frame images (P7-07, `src/dev_bridge/images.rs` and `capture.rs`) through the injected `oxysol-snapshot` crate (passing `headless.theme().default_rgb()` for the SVG options, and rasterizing the PNG with a font database holding only the embedded `oXySol Mono`, never system fonts), each file written atomically (temporary file in the same folder, then rename); default builds reject the dev flags as unknown and `--help` never lists them. `--dev-script <file> --dev-out <dir>` (P7-08, `src/dev_bridge/script.rs`, `manifest.rs`, `entry.rs`; optional `--dev-viewport <cols>x<rows>` and `--dev-strict`) runs a scenario file through the same session and log as the bridge, with no `stdin` or terminal: details of flags, folder rules, strict mode and manifest are in [dev-bridge.md](dev-bridge.md). `--version` prints two lines from `src/about.rs`: the effective version (`OXYSOL_VERSION`, T-21, R-23: the metadata version with the patch derived from git, `<version>+src` without git history; computed only by the root `build.rs` with `xtask/src/version_scheme.rs`; the binary gives it to the TUI as `Deps::version` for the main menu label, so `oxysol-tui` has no build script and does not rebuild after a commit; it is also the Windows file version) and the
  copyright with the license, built from `CARGO_PKG_AUTHORS` and `CARGO_PKG_LICENSE` through `cli.version_legal`. With `--new-window`, `main` starts only the log and calls
  `new_window::open`, which tries the plans of `new_window::plans(&Context)` in order and returns; the parent exits
  with 0, or with 2 (`AppError::NewWindow`) when no console could be started. `Context` holds the OS
  (`HostOs`), executable, working directory, forwarded arguments (`forwarded` removes the flag; a new Windows console is started without `WT_SESSION`, so a classic console is not taken for Windows Terminal, O-109, while Windows Terminal itself is recognized by its console window class even without `WT_SESSION`), `OXYSOL_HOME` /
  `OXYSOL_LOG` and `$TERMINAL`; the plans are pure and unit-tested, only the spawn is not. `main` adds
  the relaunch marker (`OXYSOL_RELAUNCHED=1`) to the child's environment, so the child appends to the
  same log instead of rotating it again (see [errors-logging.md](errors-logging.md)).
- **Seeds (R-18):** the binary supplies fresh seeds through `Deps::seeds` (from
  `std::collections::hash_map::RandomState` mixed with the clock — no new dependency). `--seed <u64>`
  (`Deps::start_seed`) opens the main menu on the games dealt from that seed (`Stage::Variants`; Esc from them goes to
  the menu items). "New game from seed" no longer reaches that stage. Every other new game takes a fresh seed. The board header shows the seed; the menu offers "New game from seed".
- **Full screen (R-22, T-33):** `Settings::full_screen` is `Auto`, `On` or `Off`; `--fullscreen` and
  `--no-fullscreen` (`Cli::full_screen`) override it until the player changes the setting. On Windows,
  `display::terminal_kind` decides from the console window class when known (`PseudoConsoleWindow` is
  treated as `WindowsTerminal` even without `WT_SESSION`, such as when Windows Terminal takes over a
  `CREATE_NEW_CONSOLE` window; `ConsoleWindowClass` is `ClassicConsole` even if `WT_SESSION` was
  inherited), falling back to `WT_SESSION`. `App` asks the pure `settings::decide(setting, flag, owns_window, kind)`
  at start and on every change of the setting and calls the `ConsoleDisplay` trait of `Deps::display`;
  `src/console/display.rs` implements it (`ConsoleWindow`) with `SetConsoleDisplayMode`, refusing
  `PseudoConsoleWindow` directly, verifying `GetConsoleDisplayMode` so a reported success that did not
  change the mode is never trusted (and does not fall back to Alt+Enter), falling back to a posted
  Alt+Enter checked by `GetConsoleDisplayMode` when `SetConsoleDisplayMode` itself refuses, and leaves
  full screen when dropped. Terminals the game cannot switch get one hint in the `Now:` slot
  (`board.status.full_screen_*`). Every `Input::Resize` also requests a full redraw through
  `redraw_all` (at most one `terminal.clear()` per frame), including a resize whose final size matches
  the previous frame.
- **Window size (O-111):** `Settings::window_size` (`WindowSize { Small, Medium, Large }`, `Small` 130 × 40,
  `Medium` 195 × 60, `Large` 260 × 80) sits in `Display` next to
  `Full screen`. `ConsoleDisplay::set_window_size(columns, rows) -> bool` (`NullConsoleDisplay` returns `false`) requests
  the size only when `owns_window` is true, `kind == TerminalKind::ClassicConsole` and the window is not in full screen:
  on start (`App::new`), on leaving full screen and when `window_size` changes while windowed. `ConsoleWindow` calls
  `console::set_owned_window_size`, which clamps to `GetLargestConsoleWindowSize` (`fit_window`) and applies buffer and
  window size on `CONOUT$` via `SetConsoleScreenBufferSize` / `SetConsoleWindowInfo` (with a VT `CSI 8;rows;cols t` fallback
  while in the alternate screen buffer, where `SetConsoleWindowInfo` may report success and change nothing, so the size is read back); `console::widen_owned_window()` still ensures at least 130 × 30 early in `main` only when `owns_window` is true and `kind == TerminalKind::ClassicConsole`. `FontFacts` carries `owns_window` and `full_screen_active` so Settings shows the row
  unavailable with a true reason on unowned consoles or other terminals and explains when full screen defers the resize.
- **Grid of the console window:** the classic console works out how many cells fill its window only when the rectangle of the window
  changes. A full-screen or maximised window keeps its rectangle when the font changes, so the old grid would stay in the top left
  corner or run off the screen. `ConsoleDisplay::refit_window` (`src/console/refit.rs`, `GridFitter`) then makes the window one
  pixel shorter and puts it back, also in a console the game does not own, and does it once more at exit when the old font is back.
  An ordinary window follows the font by itself. Only one the game owns is ever resized: when its grid outgrows
  `GetLargestConsoleWindowSize` it is cut to that, and gets its size back when a smaller font leaves room. A hidden window (a console
  drawn by another program, such as an editor) is left alone, and a minimised one is fitted after it is restored. The full-screen
  state is read from the console, so full screen entered by the player's own Alt+Enter counts too.
- **Console font (P3-16, T-35):** `src/console/font.rs`. `trait Console { fn font(&self) -> io::Result<FontInfo>; fn set_font(&mut self,
  font: &FontInfo) -> io::Result<()>; fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> }` is the only code that talks to the system; `ClassicConsole` implements it with
  `GetCurrentConsoleFontEx` / `SetCurrentConsoleFontEx` (kernel32, `extern "system"`, one justified `unsafe` each, no `windows-sys`) and
  refuses with `Unsupported` off Windows. `FontZoom` (`ConsoleFont`) reads the start font once, then each step reads the font again and
  asks the pure `target_height(start, current, FontStep)` (±2 px, 8 to 72, Reset to the start height) and sets the same font with only
  the size changed (the face, family, weight and index are kept; a step passes width 0, Reset restores the start width). A refusal is
  logged at `info` and the step reports no change. `ClassicConsole::cells_for_height` scales the largest window
  (`GetLargestConsoleWindowSize`, through `sizing`) from the current font height, or answers `None` when unknown.
  `main` builds it only for `TerminalKind::ClassicConsole` and when the font can be read.
- **Process priority (P4-13):** `Settings::process_priority` (`ProcessPriority`: `Highest`, `High`, `Normal`, `Low`,
  `Lowest`; never real time) sits in the `System` tab (O-103, replacing the `Performance` group of O-96) and a change applies and
  is saved at once, like every setting. `--priority <level>` (`Cli::priority`, `DisplayDeps::priority.flag`) wins until the player changes the
  setting. `App` asks the `PriorityControl` trait (`DisplayDeps::priority`) at start and on every change of the level, once
  per level; the answer is a `PriorityOutcome` (`Applied`, `NeedsPrivileges`, `Failed`) that the row shows beside the value
  (`FontFacts::priority`), never an error log per frame. `src/priority.rs` holds the pure `native_value(Flavour, level)` and
  `ProcessControl`; `trait Native` (`set_process`, `lower_current_thread`) is the only code that talks to the system, in
  `src/priority/system.rs` (`SystemPriority`, hand-declared FFI, one justified `unsafe` each, no new dependency). Windows:
  `SetPriorityClass` with `HIGH`, `ABOVE_NORMAL`, `NORMAL`, `BELOW_NORMAL`, `IDLE`. Linux and macOS: `setpriority` with nice
  -10, -5, 0, 5, 10; a negative nice, and any raise back after a lower one, needs privileges (`EPERM` / `EACCES` is
  `NeedsPrivileges` and the priority stays). On Linux the nice value is per thread: the UI thread is set and the sound thread
  started before keeps 0. The solver worker (`ThreadSolver::spawn_with`) calls `Native::lower_current_thread` first:
  `SetThreadPriority(THREAD_PRIORITY_BELOW_NORMAL)` on Windows, nice 15 (`SOLVER_NICE`, above every level) on Linux, nothing
  on macOS (reported at `info`). Applied non-default process priorities are logged at `info` (`Normal` at `debug`), and every
  single solver query lasting at least 10 seconds is logged at `warn` (faster ones at `debug`; the solver aims for at most 3 seconds on 90% of deals and 10 seconds in the worst case). Tests use `priority::fake_tests::FakeNative`.
- **Clipboard (T-27):** `src/clipboard.rs` implements `Clipboard` with `SystemClipboard`: the native clipboard
  through `arboard` (kept alive between copies), else, or when the session is remote, the OSC 52 escape
  sequence written to standard output. A terminal does not answer OSC 52, so that path reports "sent".
  The TUI copies a deal as `<variant key> <seed>` (`clipboard::format_deal`, for example `klondike_one 42`), the same
  line in every language; a player can paste it into the seed field of "New game from seed" to deal the same game.
  The TUI enables bracketed pasting where crossterm reports a paste as `Event::Paste` (not on Windows) when game mode
  begins, and the terminal restore steps there switch it off on normal exit, on an error and from the panic hook; a
  refused enable is logged and the game goes on. `Event::Paste` becomes `Input::Paste(String)`, accepted only by the
  seed field; Windows uses the key-by-key way without the mode.
- **Exports (P8-40, O-262):** `src/snapshot/file.rs` implements `oxysol_tui::Exporter` with `FileExporter`, writing the
  export into `snapshots` beside the database and returning the short path of the folder and file instead of the file
  name alone. `main` passes `AppPaths::mode()` to `FileExporter::new_in`; `short_folder(folder, home, mode)` prints a
  path under the player's home as `~/...`, a portable copy's folder as `data/snapshots`, and a folder outside home as
  its last two folder names, skipping the user folders of any profile (`Users`/`home`/`Documents and Settings`) and the
  current account name, so no user name of the player or another person appears. When the path is too long for its row
  the board drops the file name and says `Saved in <folder>` (`board.status.exported_folder`); only when the folder does
  not fit either does it fold the folder and keep the file's end (`clip_export` in the TUI).
- **Audio:** the sound runtime (`oxysol-music`, `oxysol-audio`, the root `build.rs` and `src/audio/`) is described in [audio.md](audio.md#runtime-contract).
