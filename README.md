<h1 align="center">oXySol</h1>

<p align="center"><strong>Twenty-six solitaire games in your terminal, playable by keyboard or mouse.</strong><br>
Klondike, Spider, the FreeCell family, Pyramid, the Yukon family, the Scorpion family, Golf, TriPeaks,
Canfield, La Belle Lucie and the Monte Carlo family, in one small program.</p>

<p align="center">
  <a href="https://github.com/beoArcha/oXyFlow.Solitaire/actions/workflows/main.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/beoArcha/oXyFlow.Solitaire/main.yml?branch=main&label=CI"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/github/license/beoArcha/oXyFlow.Solitaire"></a>
  <a href="https://github.com/beoArcha/oXyFlow.Solitaire/releases"><img alt="Latest build" src="https://img.shields.io/github/v/release/beoArcha/oXyFlow.Solitaire?include_prereleases&label=latest%20build"></a>
  <a href="https://www.rust-lang.org/"><img alt="Rust 1.99" src="https://img.shields.io/badge/Rust-1.99-orange?logo=rust"></a>
  <a href="https://ratatui.rs/"><img alt="TUI: Ratatui" src="https://img.shields.io/badge/TUI-Ratatui%200.30-blueviolet"></a>
  <a href="https://beoarcha.github.io/oXyFlow.Solitaire/"><img alt="Website in 16 languages" src="https://img.shields.io/badge/website-16%20languages-blue"></a>
</p>

<p align="center">
  <img alt="Animation: the cursor picks up the ace of clubs and drops it on a foundation" src="docs/site/src/img/en/anim-move.svg" width="860">
</p>

oXySol is a solitaire collection for the terminal, shipped as a single program, `oxysol`, for Windows, Linux and
macOS. Every game plays from start to finish.

## Highlights

- **Twenty-six games in eleven families.** Klondike (draw 1 and draw 3), Spider (1, 2 and 4 suits), the FreeCell family
  (FreeCell, Baker's Game, Eight Off and Seahaven Towers), Pyramid (Relaxed and Classic), the Yukon family (Yukon,
  Russian Solitaire, Alaska, Moosehide and Australian Patience), the Scorpion family (Scorpion, Wasp and Three Blind
  Mice), Golf, TriPeaks, Canfield, La Belle Lucie and the Monte Carlo family (Monte Carlo, Monte Carlo Thirteens and
  Nestor). The game menu groups them by family, stars the popular ones, keeps your favorites and finds a game as you type
  its name.
- **Rules you can adjust.** Settings, Rules holds twelve rule options: Klondike stock passes and empty column, the
  Spider deal rule, 1 to 4 free cells for FreeCell and Baker's Game, Golf King and Ace, Golf on a King, TriPeaks
  King and Ace, Canfield stock draw and column moves, La Belle Lucie merci, gaps that close by themselves in
  Monte Carlo and Thirteens, and the reserve cards of Nestor.
- **Deals you can trust.** Every deal has a seed you can copy and replay. A new game can wait for a deal that a solver
  has proven winnable, and "New game from seed" offers three curated deals for each of five difficulty levels. During a
  game, `w` asks whether this deal and the position you are in can still be won. The solver works in every game
  except La Belle Lucie; the curated deals are offered only with the default rules.
- **Help when you want it.** Hints that do not peek at face-down cards by default (Settings also offers rules-only or
  full-deal knowledge), a best move (`b`) that knows the hidden cards, a guide, a list of possible moves,
  undo and redo, quick moves (`a` for the card under the cursor, `e` for the waste card, which can also play onto the
  pile under the cursor or be switched off), auto-finish once the win is certain, and a message when no move is left that you
  can switch off.
- **Achievements.** 24 to earn, from your first game to every variant of a family and 500 wins. A short notice tells you
  when you earn one, the latest one stays in the corner when there is room, and the Achievements screen in the main menu
  lists them all with the date each was earned.
- **Built for every pair of eyes.** A low-vision mode with 7:1 contrast and larger, bolder cards; thirteen themes,
  including High contrast, and your own colors in a `theme.toml`; color-vision modes for protanopia, deuteranopia,
  tritanopia and monochrome; a four-color deck; and focus that is always marked by a symbol, never by color alone.
- **Cards your way.** Nine face styles (International, French, German, Hungarian, Italian, Portuguese, Russian, Spanish
  and Swiss), four back styles, table colors and textures, card face colors, four card sizes that follow the window, and an interface size (S, M, L,
  XL) that scales cards, spacing, panels and windows together.
- **Seasons.** When a season begins, the game asks whether you want its theme, card back, music and wins. One switch turns
  them on or off on any day, and your own settings come back untouched. There are two: Winter Holidays,
  7 December to 6 January, and Carnival, 28 January to 10 February.
- **Statistics and history.** Wins, streaks, personal bests and every game you played, in your local time, with a mark
  for each deal that was checked as winnable.
- **In your language.** English, Polski, Deutsch, Español, Français, Italiano, Nederlands, Português (Brasil),
  Українська, Čeština, Svenska, Türkçe, Bahasa Indonesia, Română, 简体中文 and 日本語. Pick a language from the main menu or in Settings; it applies at once.

## Screenshots

<table>
  <tr>
    <td><img alt="Klondike" src="docs/site/src/img/en/klondike.svg"></td>
    <td><img alt="Spider" src="docs/site/src/img/en/spider.svg"></td>
  </tr>
  <tr>
    <td><img alt="FreeCell" src="docs/site/src/img/en/freecell.svg"></td>
    <td><img alt="Pyramid" src="docs/site/src/img/en/pyramid.svg"></td>
  </tr>
  <tr>
    <td><img alt="Yukon" src="docs/site/src/img/en/yukon.svg"></td>
    <td><img alt="Scorpion" src="docs/site/src/img/en/scorpion.svg"></td>
  </tr>
  <tr>
    <td><img alt="Wasp" src="docs/site/src/img/en/wasp.svg"></td>
    <td><img alt="Three Blind Mice" src="docs/site/src/img/en/three-blind-mice.svg"></td>
  </tr>
  <tr>
    <td><img alt="Golf" src="docs/site/src/img/en/golf.svg"></td>
    <td><img alt="TriPeaks" src="docs/site/src/img/en/tripeaks.svg"></td>
  </tr>
  <tr>
    <td><img alt="Canfield" src="docs/site/src/img/en/canfield.svg"></td>
    <td><img alt="La Belle Lucie" src="docs/site/src/img/en/la-belle-lucie.svg"></td>
  </tr>
  <tr>
    <td><img alt="Monte Carlo" src="docs/site/src/img/en/monte-carlo.svg"></td>
    <td><img alt="Nestor" src="docs/site/src/img/en/nestor.svg"></td>
  </tr>
  <tr>
    <td><img alt="The Achievements screen" src="docs/site/src/img/en/achievements.svg"></td>
    <td><img alt="The Dracula theme" src="docs/site/src/img/en/theme-dracula.svg"></td>
  </tr>
  <tr>
    <td><img alt="The High contrast theme" src="docs/site/src/img/en/theme-high-contrast.svg"></td>
    <td><img alt="The Light theme" src="docs/site/src/img/en/theme-light.svg"></td>
  </tr>
</table>

Every image is rendered from the real game by `cargo xtask-art screenshots`. More screens, animations and the themes
are in the [gallery](https://beoarcha.github.io/oXyFlow.Solitaire/gallery.html).

## Install

### Download a build

The [download page](https://beoarcha.github.io/oXyFlow.Solitaire/install.html) has a button for every system and leads step by step
to the first game.

If you prefer the files alone, take the newest release from the [releases page](https://github.com/beoArcha/oXyFlow.Solitaire/releases), pre-release
or not: it is at the top of the list, while GitHub's "latest" covers full releases only. Downloads exist for Windows
(x86-64 and ARM64 per-user installer `.exe` and `-portable.zip`, both with sound), Linux (x86-64 and ARM64 `.deb`/`.rpm`
packages with sound, plus static `-portable.tar.gz` archives without sound) and macOS (Apple silicon unsigned `.pkg`
and `-portable.tar.gz`). Install the package or unpack an archive and run `oxysol` (`oxysol.exe` on Windows).

- On Windows, the installer also offers an optional desktop shortcut (unchecked by default; from version 0.9).
- On macOS, the `.pkg` also installs `/Applications/oXySol.app`, which opens Terminal with `/usr/local/bin/oxysol` (from version 0.9).
- On Linux, the `.deb` and `.rpm` packages include ALSA sound (Ubuntu 22.04+, Debian 12+, Fedora 44+); the static `-portable.tar.gz` archives have no sound.
- The portable archives also hold a small script, `fonts.ps1` on Windows and `fonts.sh` on Linux and macOS. It installs the fonts
  oXySol Mono and oXySol Symbols for your user account, or removes them again, and asks before it changes anything. The game works without the fonts.
- `SHA256SUMS` on the release checks a download, and every archive carries a build provenance attestation
  (`gh attestation verify <archive> -R beoArcha/oXyFlow.Solitaire`).
- Windows may warn about an unknown publisher the first time you run a downloaded `oxysol.exe`; the builds are not
  code-signed.

### Build from source

The install scripts check every dependency first, tell you what is missing and, if you agree, install it and build
the `release` branch into `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` on Windows):

```sh
# Linux and macOS
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

```powershell
# Windows (PowerShell)
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

`--list` only reports; run the script from a file with `--install` to install and build, and add `--no-audio` to build
without sound. The modes are described in [`build/README.md`](build/README.md).

If you already have the tools (Rust through [rustup](https://rustup.rs) and a C toolchain; on Linux also `pkg-config`
and the ALSA headers for sound), one command is enough:

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

The [install page](https://beoarcha.github.io/oXyFlow.Solitaire/install.html) has the manual steps for every system.

## Play

Run `oxysol` in a terminal of at least 100 × 30 characters; at 130 columns or more (at the interface size M)
the guide sits beside the board, and `v` puts the possible moves under it. Press `?` in the game for every key. The ones you will use most:

| Key | Action |
|---|---|
| Arrows (or `j` / `k` for down / up) | Move the cursor |
| `Enter` or `Space` | Pick up cards, then drop them |
| `Esc` | Put the cards back |
| `s` | Turn stock; in Spider, deal a row; in Scorpion and Wasp, deal the last three cards; in Monte Carlo and Thirteens, close the gaps |
| `Shift+D` | Redeal the fans in La Belle Lucie |
| `a` / `e` | Quick move the card under the cursor / the waste card |
| `+` / `-` | Change run size |
| `u` (`Ctrl+Z`) / `r` (`Ctrl+Y`) | Undo / redo |
| `h` / `b` | Hint / best move, which knows the hidden cards |
| `w` | Is it winnable? |
| `t` | Stop the winnable check |
| `f` | Finish the game once the win is certain |
| `g` / `v` / `o` | Guide / possible moves / quick options |
| `]` / `[` / `0` | Bigger / smaller / automatic card size |
| `n` / `Shift+R` | New game / restart this deal |
| `p` / `m` | Pause / main menu |
| `c` | Copy the seed of this deal |
| `x` | Export the game to a JSON or TOML file |
| `i` / `?` (`F1`) | How to play / help with every key |
| `d` / `F6` | Dock / focus the help window |
| `q` | Quit, after a question, from every screen; in a text field use `Ctrl+C` |

The quick options (`o`) also switch the sound and the music and set their levels.

Everything also works by mouse: click to pick up and drop, double-click for a quick move, drag, and right-click to put
cards back.

### Command line

| Option | What it does |
|---|---|
| `--game <id>` | Start that game at once, for example `klondike_one`, `golf` or `spider_two`; asks before giving up a saved unfinished game. With `--seed <number>`, deal that seed |
| `--seed <number>` | Open the game choice with this seed (every game is dealt from it) |
| `--lang <tag>` | Use this language for this run only, for example `pl-PL` or `pl`; the saved setting stays unchanged |
| `-n`, `--new-window` | Open the game in its own console window and return to the prompt |
| `-f`, `-fs`, `--fullscreen` / `--no-fullscreen` | Start in full screen or in a window, whatever the setting says |
| `--ascii` | Draw cards with ASCII characters only |
| `--colors <16\|256\|truecolor>` | Set the color depth of the terminal |
| `--priority <level>` | Process priority for this run: `highest`, `high`, `normal`, `low` or `lowest` |
| `-h`, `--help` / `-V`, `--version` | Print the help or the version, and exit |

The game exits with code `0` on success, `1` when it stops because of an error, and `2` for wrong arguments
or when no console window could be opened.

Developer builds compiled with the `dev-bridge` feature accept additional `--dev-*` options; see
[`docs/tech/architecture/dev-bridge.md`](docs/tech/architecture/dev-bridge.md).

On Windows, a game started by a double-click (or with `-n`) owns its console window: it opens full screen by default,
and in a window you can choose its size in Settings (130 × 40, 195 × 60 or 260 × 80).

### Your files

Settings, your unfinished games (one for each game) and the history live in one file, `oxysol.db`, next to the log, `oxysol.log`, and an optional
user color theme, `theme.toml`, in `%APPDATA%\oXyFlow\oXySol\data` on Windows and in your system's application data
folder on Linux and macOS. Games exported with `x` go to the `snapshots` folder beside them.
`OXYSOL_HOME` points the game at another folder, and `OXYSOL_LOG` sets the log level (`error`, `warn`, `info`, `debug`
or `trace`). A `-portable` build includes an `oxysol.portable` marker file next to the program, keeps everything in a
`data` folder there and writes nothing anywhere else.

## Accessibility

Accessibility is a requirement in oXySol, not a finishing touch. The details are on the
[accessibility page](https://beoarcha.github.io/oXyFlow.Solitaire/accessibility.html) of the website.

- Every action works by keyboard and by mouse.
- Focus is marked by a symbol (`►`, or `>` in ASCII), and the two lines under the board say in words where the
  cursor is (`Now:`) and what you can do there (`Do:`).
- Color never carries meaning alone: suits are signs (♠ ♥ ♦ ♣) beside the rank, picked cards and targets have
  their own marks, events are announced with √ or × (+ or x in ASCII), and an achievement not yet earned shows `·` (`-`
  in ASCII) and "Not yet" instead of its icon and date.
- **Low vision**, offered on first start and in Settings, sets 7:1 contrast in any theme, the largest cards that fit,
  a thick glow, bold rank and suit and, in the classic Windows console, a larger font. Turning it off restores your
  previous settings.
- **Color vision** remaps colors for protanopia, deuteranopia, tritanopia or monochrome, and the four-color deck
  gives every suit its own color.
- `--ascii` and `--colors 16` serve limited terminals. The [Card font](https://beoarcha.github.io/oXyFlow.Solitaire/looks.html#card-font) page says which
  Symbols to choose when a terminal shows squares instead of suits.

## Development

oXySol is a Rust workspace:

| Part | What it is |
|---|---|
| `crates/core` | `oxysol-core`: the engine, the games and the solver. No terminal, no files, no clock |
| `crates/music` | `oxysol-music`: note sequences and the synthesizer. No files, no device |
| `crates/audio` | `oxysol-audio`: the music library, playlist, mixing and, with feature `device`, the sound device |
| `crates/mst` | `oxysol-mst`: the `.mst` score format and its MIDI compiler, used by `cargo xtask`, never by the game |
| `crates/tui` | `oxysol-tui`: rendering, input, themes and localization |
| `src/` | `oxysol`: the program that wires it together: storage, audio, logging, arguments |
| `dev/` | Tools for developers, never in a release: `snapshot` draws the screens as SVG and PNG, [`mcp-server`](dev/mcp-server/README.md) lets an agent build and play the game over MCP, `scenarios` holds scripted sessions |
| `xtask/` | `cargo xtask`: quality gates, release tooling and `.mst` tools; `cargo xtask-art` (feature `art`) adds the commands that need the game: pictures, site pages, scenarios, icon, locale-diff, curated deals and win levels |

```sh
cargo run                      # play from source
cargo xtask check --quick      # format, Clippy, lint and the fast tests: run before a pull request
cargo xtask check              # everything, as CI does on main
cargo xtask-art screenshots    # regenerate the screenshots and animations of the website
```

`build/build-dev.ps1` (Windows) and `build/build-dev.sh` (Linux and macOS) check the needed programs and build the developer
version: the MCP server and the game behind it. They install nothing.

Start with [`AGENTS.md`](AGENTS.md) for the rules of the code, then [`docs/tech/`](docs/tech): the
[architecture](docs/tech/architecture/README.md), the [workflow](docs/tech/workflow.md) and the
[decisions](docs/tech/decisions.md). The rules of every game are on the [website](https://beoarcha.github.io/oXyFlow.Solitaire/rules.html), and the
website is built from [`docs/site`](docs/site) with mdBook.

## Links

- Website, in sixteen languages: <https://beoarcha.github.io/oXyFlow.Solitaire/>
- Releases: <https://github.com/beoArcha/oXyFlow.Solitaire/releases>
- Issues and ideas: <https://github.com/beoArcha/oXyFlow.Solitaire/issues>
- Po polsku: [polska wersja strony](https://beoarcha.github.io/oXyFlow.Solitaire/pl/index.html)

## License

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 Marcin "beoArcha" Stefan, under the oXyFlow brand.
