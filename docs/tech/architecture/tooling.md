# Build tools and quality gates

How the two fonts are built and which commands gate a change. Part of the [architecture contract](README.md).

## Contents

- [Font build (`cargo xtask fonts`)](#font-build-cargo-xtask-fonts)
  - [How a season adds a picture](#how-a-season-adds-a-picture)
  - [oXySol Symbols behind a font of the player](#oxysol-symbols-behind-a-font-of-the-player)
  - [The font list and the scripts that install fonts](#the-font-list-and-the-scripts-that-install-fonts)
- [Quality gates](#quality-gates)

## Font build (`cargo xtask fonts`)

`cargo xtask fonts` writes two fonts from the same drawings (D-06, T-16, T-118):

| Font | File in `assets/fonts/` | Content | Licence |
|---|---|---|---|
| `oXySol Mono` | `oXySolMono-Regular.ttf` | the base `base/CascadiaMono.ttf` (Cascadia Mono 2407.24) with every glyph of the game | OFL 1.1, as the base |
| `oXySol Symbols` | `oXySolSymbols-Regular.ttf` | the same glyphs at the same code points and nothing else: no letter, digit, space or box drawing | MIT, as the artwork |

`oXySol Mono` is for a terminal that shows one font only, above all the classic Windows console. `oXySol Symbols` stands
behind a font that the player keeps ([how](#oxysol-symbols-behind-a-font-of-the-player)). Both use the cell of
Cascadia Mono: 2048 units per em, advance 1200, ascent 1900, descent 480. `assets/fonts/NOTICE.md` has the licences.

The SVGs are in `assets/cards/{fronts,backs}/<style>/glyphs/` and `assets/cards/seasons/<season>/glyphs/`. The registry
`assets/cards/codepoints.toml` maps each key to one code point; every key is for both fonts:

| Range | For | Keys |
|---|---|---|
| U+E6BC–U+E6FF (68) | cards | `<fronts\|backs>/<style>/<name>` |
| U+E400–U+E5EF (496) | seasons, a block of 16 for each; U+E590–U+E5EF is free for later ones | `seasons/<season>/<name>-l` and `-r`, `backs/<season>/<name>` |

Rust checks the registry and runs `xtask/fonts/build_font.py` with Python 3.11 or newer and the versions pinned in
`xtask/fonts/requirements.txt` (`fontTools`, `skia-pathops`). It refuses a code point that is outside the ranges, used twice or
in the block of another season, a season picture without two neighbouring halves, and an SVG without a key. A key without an SVG
is reserved and skipped with a note. `xtask/tests/fixtures/fonts/assigned.tsv` pins the meaning of every assigned code point,
and a test compares the character maps of the committed fonts with the drawings. Python is used by this command only, never by
`cargo build`, `cargo test` or `cargo xtask check`. The same command writes the contact sheet `target/fonts/preview.html`. Two
runs give identical bytes.

### How a season adds a picture

1. The names and code points of every season of the accepted list are in the registry already. A picture that is not in it takes the
   next free code points of the block of its season, one line there and the same line in `assigned.tsv`.
2. Draw `assets/cards/seasons/<season>/glyphs/<name>.svg` with the `<name>` of the key without `-l` or `-r`. The builder cuts it at
   x = 1200 into the two cells. A card back is `assets/cards/backs/<season>/glyphs/tile.svg` (one cell, `0 0 1200 2380`, seamless
   at all four edges) and `mosaic.svg` (`0 0 2400 4760`); its folder also needs a `style.toml`.
3. Rules of a picture: `viewBox="0 0 2400 2380"`; ink inside x 60…2340 and y 60…2320; only `<path>` with `d` and at most
   `fill="#000"`, no strokes, no transforms, whole shapes joined to outlines; a hole is wound against its shape. At a cell of
   6 × 12 pixels one pixel is about 200 units: no line or gap that matters is thinner than about 170, and the silhouette alone must
   say what it is.
4. Run `cargo xtask fonts` and look at `target/fonts/preview.html`, where each picture stands after a letter at 6 × 12 pixels, at
   10 × 24 and large. Commit the SVG with both fonts. When two branches drew pictures, the fonts conflict: take either side
   and run the command again.

The program writes a picture as its two characters next to each other. Ratatui and the terminal give each a width of one cell, so
the picture takes two cells and nothing in the layout is special. For players without the oXySol fonts,
`assets/cards/seasons/plain.toml` stores a 2 × 1 Unicode (printable width-1 WGL4, no emoji or Private Use Area) and ASCII
(`0x21`–`0x7E`, plus spaces where needed) drawing for each season picture, and a 1-cell tile and 2 × 2 mosaic for each season card back.

### oXySol Symbols behind a font of the player

A terminal asks a second font for a character that the first one does not have. How it finds that font differs. The ranges for a
setting that needs them are `U+E400-U+E5EF` and `U+E6BC-U+E6FF`. The table says what the documentation of each terminal states
(read on 2026-12-28), and what is known from its source or not known at all; none of it was tried on a real terminal here.

| Terminal | Second font | How |
|---|---|---|
| Windows Terminal 1.21 or newer | setting | `"font": { "face": "Cascadia Mono, oXySol Symbols" }`: later fonts are asked for what the first one lacks |
| classic Windows console | no | GDI draws it with one font and no fallback; use `oXySol Mono` |
| kitty (Linux, macOS) | setting | `symbol_map U+E400-U+E5EF,U+E6BC-U+E6FF oXySol Symbols` in `kitty.conf` |
| WezTerm (all systems) | setting | `config.font = wezterm.font_with_fallback { 'My Font', 'oXySol Symbols' }`; after its list it also asks the system for a font, so it may work without |
| Ghostty (Linux, macOS) | setting | a second line `font-family = oXySol Symbols`, or `font-codepoint-map = U+E400-U+E5EF,U+E6BC-U+E6FF=oXySol Symbols` |
| foot (Linux) | by itself | it asks the list of fontconfig last; to be sure of the font: `font=My Font:size=12, oXySol Symbols:size=12` |
| xterm (Linux) | by itself, with a TrueType font | it asks the list of fontconfig; `XTerm*faceName: My Font,oXySol Symbols` names the second font. Bitmap fonts have no second one |
| GNOME Terminal and other VTE terminals (Linux) | by itself, not stated by the terminal | its settings have one font. VTE draws with Pango, whose documentation says that other fonts of the system are used for missing characters |
| Konsole (Linux) | by itself, not stated for these characters | its settings have one font, and one for emoji. Qt, which draws it, documents that it looks for another font when a character is missing |
| Alacritty (Linux) | by itself, from its source | its manual has no setting for a second font; its font library asks the sorted list of fontconfig |
| Alacritty (macOS) | not verified | no setting; from its source it asks only the list that Core Text gives and Apple Symbols. `oXySol Mono` is the sure way |
| iTerm2 (macOS) | setting | Settings, Profiles, Text: turn on the non-ASCII font, then add `oXySol Symbols` for the two ranges in Special Exceptions. As the non-ASCII font itself it would also be asked for letters with accents and for frames, which it does not have |
| Terminal.app (macOS) | not verified | Apple documents one font for a profile and says nothing about a second one. `oXySol Mono` is the sure way |
| Linux text console, without a desktop | no | it shows a bitmap font of at most 512 glyphs, loaded with `setfont`; neither font can be used there |

Where the terminal chooses the second font by itself, another installed font with the same code points can come first, for example
Font Awesome in its own numbering; a setting that names `oXySol Symbols` avoids it. Sources:
[Windows Terminal](https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-21-release/),
[Windows console](https://devblogs.microsoft.com/commandline/windows-command-line-unicode-and-utf-8-output-text-buffer/),
[kitty](https://sw.kovidgoyal.net/kitty/conf/), [WezTerm](https://wezterm.org/config/fonts.html),
[Ghostty](https://ghostty.org/docs/config/reference), [foot](https://codeberg.org/dnkl/foot/src/branch/master/doc/foot.ini.5.scd),
[xterm](https://invisible-island.net/xterm/manpage/xterm.html), [Pango](https://docs.gtk.org/Pango/func.attr_fallback_new.html),
[Konsole](https://invent.kde.org/utilities/konsole/-/blob/master/doc/manual/index.docbook), [Qt](https://doc.qt.io/qt-6/qfont.html),
[Alacritty](https://alacritty.org/config-alacritty.html) and its [font library](https://github.com/alacritty/crossfont),
[iTerm2](https://iterm2.com/documentation-preferences-profiles-text.html),
[Terminal.app](https://support.apple.com/guide/terminal/trmltxt/mac),
[console_codes(4)](https://man7.org/linux/man-pages/man4/console_codes.4.html).

### The font list and the scripts that install fonts

The single font list `packaging/fonts/fonts.tsv` (tab-separated columns: `file`, `family`, `registry_name`,
`source`, `archive_path`) names every shipped font file: `oXySolMono-Regular.ttf` (`oXySol Mono`, SIL OFL 1.1)
and `oXySolSymbols-Regular.ttf` (`oXySol Symbols`, MIT). `cargo xtask release files` reads it to pack each font,
`fonts/fonts.tsv`, `fonts/OFL.txt` (for `oXySol Mono`), `fonts/NOTICE.md` (for both fonts), and the per-user helper
script (`fonts.ps1` on Windows, `fonts.sh` on Linux and macOS) next to the executable in portable archives alongside
`LICENSE` (MIT, for the program and `oXySol Symbols`). Both scripts read `fonts/fonts.tsv` (`archive_path`) in the portable archive
or `fonts.tsv` (`source`) from `packaging/fonts/` in the repository and unpacked source archives. They install,
update, or remove only the listed fonts for the current user without administrator rights, print what they will
change and ask before changing anything, skip equal files, replace different ones (on Windows, unloading the old
font before copying and reloading it if the copy or removal fails), and report locked or unwritable files without
forcing them. If Windows execution policy blocks `fonts.ps1`, start it with
`powershell -ExecutionPolicy Bypass -File fonts.ps1`.

After installing the game interactively, `build/install.ps1` and `build/install.sh` ask once whether to install
the fonts for the current user; only Yes calls the helper script from the unpacked source archive (`install -Yes`
/ `install --yes`), without administrator rights. No, an empty answer, or a non-interactive session changes
nothing and succeeds, `--check` and `--list` never ask or change fonts, and a font failure is reported clearly
without failing the game installation.

The installers and packages also read `packaging/fonts/fonts.tsv`:

- **Windows (`packaging/windows/oxysol.iss`):** ships `fonts.ps1` and `fonts/*` (including `fonts.tsv` and every
  listed font) into `{app}` and invokes `fonts.ps1` without administrator rights. The `installfont` task (on by
  default) runs `fonts.ps1 install -Yes` after installing or updating the game, replacing older font files with
  newer ones. An optional `desktopicon` task (off by default, remembered across upgrades via
  `UsePreviousTasks`, and cleaned up by `[InstallDelete]` only when the previous install had
  selected `desktopicon` and the upgrade unticks it) adds a per-user desktop shortcut. An in-place upgrade never runs the uninstaller. On uninstall, `usUninstall` runs before `{app}`
  files are deleted: it asks whether to remove the card fonts (default No). Silent uninstalls (`/SILENT`,
  `/VERYSILENT`, `/SUPPRESSMSGBOXES`) and No keep the fonts; Yes (or explicit `/REMOVEFONTS=yes`) runs
  `fonts.ps1 remove -Yes`, removing only the listed oXySol font files and registry entries. A font in use is
  reported without forcing removal, closing programs, or restarting, and the uninstall still succeeds.
- **Linux (`packaging/linux/nfpm.yaml`, `build/linux-package.sh`):** generates one `/usr/share/fonts/truetype/oxysol/<file>`
  package entry per row of `packaging/fonts/fonts.tsv`. `dpkg`/`apt` and `rpm`/`dnf` own, upgrade, and remove
  only those files and leave unrelated files in place; `postinstall.sh` and `postremove.sh` refresh `fc-cache`
  without deleting files, so upgrades keep the fonts.
- **macOS (`build/macos-package.sh`):** copies every listed font into `/Library/Fonts/<file>` (system-wide)
  and installs `/Applications/oXySol.app` (`BundleIsRelocatable=false`, arm64 Mach-O launcher compiled
  from `packaging/macos/launcher.rs` that opens `launch-oxysol.command` in Terminal with
  `/usr/local/bin/oxysol`, icon built at package time from `assets/icon/generated/oxysol-256.png` via
  `sips` and `iconutil`). macOS `.pkg` has no built-in uninstaller, so manual removal deletes
  `/Applications/oXySol.app`, `/usr/local/bin/oxysol`, `/usr/local/share/doc/oxysol`, and the fonts.

## Quality gates

Commands, CI jobs, release steps and test locations live in [workflow.md](../workflow.md). Sound and `.mst` details live in [audio.md](audio.md) and [mst.md](mst.md).

| Command | Steps | Where |
|---|---|---|
| `cargo xtask check --quick` | fmt check, `mst check` (including borrowed-melody theme checks in `assets/audio/themes/`; see [mst.md](mst.md#themes)), Clippy `-D warnings` with `xtask/art`, `cargo check -p oxysol-tui --all-targets` without `dev`, `xtask lint` (including conflict markers in every tracked file and decision-ID uniqueness), `cargo test --workspace --features xtask/art --tests` (its `architecture` suite also checks crate edges against AGENTS.md and cycles between top-level modules, T-97), then the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game) | locally before a PR |
| `cargo xtask check --pr <base>` | fmt, Clippy, lint, `mst check`, the `architecture` and `e2e` suites, unit and integration tests of the packages that `affected --base <base>` selects; when only documentation changed (see `affected`), it runs `cargo xtask docs` instead | `pr.yml` (Linux, Windows) |
| `cargo xtask docs` | runs `node build/check-docs.js`: conflict-marker and decision-ID checks, then a relative-link check (`docs/**/*.md` without `docs/site/src/`, whose finished pages the job `site` checks, `README.md`, `AGENTS.md`; every relative link and image target exists; anchors are not checked) | docs-only PRs (run directly without compiling Rust), local |
| `cargo xtask affected --base <ref>` | the affected packages, `*` for all, `docs` when only `*.md`, `docs/**` (not `docs/site/**`, `docs/tech/curated-seeds.md`, `dev/scenarios/README.md` or Markdown under `assets/` outside `assets/audio/`), `LICENSE` or `.github/pull_request_template.md` changed; shares rules with `.github/actions/detect-docs-only/detect.js` via `docs-only.json` | `check --pr`, local |
| `cargo xtask check` | everything: the static gates of `--quick`, `cargo test --workspace --features xtask/art`, the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game), then `sync-metadata --check` | `main.yml` and `release.yml` on three systems |
| `cargo xtask report` | prints `target/check-result.txt` (written by every `check`) as Markdown for the PR body | local |
| `cargo xtask-art scenarios` | builds `oxysol` with `dev-bridge` and runs `dev/scenarios/*.jsonl` at `80x24`, `100x30`, `120x40` and `160x50`; a viewport below the minimum grid is skipped for a scenario that opens entries by id, because the game takes no key below its minimum grid (`oxysol_tui::{MIN_WIDTH, MIN_HEIGHT}`, from `widgets::too_small`) | local, after interface changes |
| `cargo xtask-art locale-diff [<lang>] [--ref <git-ref>]` | missing, extra and placeholder-mismatched keys of a locale against `en-US` (plural-aware) | local, translations |
| `cargo xtask-art screenshots` | writes the pictures and animations of the player site for every offered language into `docs/site/src/img/<language>/`, and `preview.png` (1200 × 630), the picture of a shared link, which `docs/site/builder/search.js` names in the head of every page | authoring, after a change of the look |
| `cargo xtask-art site-pages` | writes the generated controls page, the rules list page and one rules page per family for every offered language, with their nested entries in `SUMMARY.md`; a unit test compares the committed pages with the generator and names the command when stale | authoring; its test runs in every check |

The commands that need the application crates or the snapshot renderer (`icon`, `locale-diff`, `screenshots`, `curated-seeds`, `win-levels`, `scenarios`, `site-pages`) sit behind
the `art` feature of `xtask` so every other command builds without `oxysol-tui`, `oxysol-core`, `ratatui` and `oxysol-snapshot`
(O-67 F4, T-76). Run them with `cargo xtask-art <command>` (alias of `cargo run -p xtask --features art --`); without the
feature they fail with that hint. `cargo xtask check` builds and tests `xtask` with the feature, so the icon check
(a unit test) still runs in every gate. `fonts` needs only Python and stays light.

Curated deals (P5-06, decision T-49): `oxysol_core::curated` reads `crates/core/src/curated/table.rs`, three seeds per
difficulty level (very easy to very hard) for each variant that has a solver, and `cargo xtask-art curated-seeds` writes that
table and [curated-seeds.md](../curated-seeds.md) (E, L, H and D of every chosen seed). The generator scans seeds from 0 with
`solve_report` at `SolveBudget::default_for`, plays `Game::hint()` alone, scores the pool by rank percentiles, cuts it
into five quintiles, and replays every chosen seed before writing. Run it in a release build:
`cargo run --release -p xtask --features art -- curated-seeds`. Its output is deterministic apart from the run-time line
of the report.

Levels of a win (decision T-107): `cargo xtask-art win-levels` (`xtask/src/win_levels/`) solves the deals of every
variant with a solver under every combination of its rule options and writes `crates/core/src/curated/limits.toml` and the
same numbers as the table `limits.rs` beside it. It scans the seeds as `curated-seeds` does, with four worker threads, and
took 292 s in a release build: `cargo run --release -p xtask --features art -- win-levels`. A set of rules with fewer than
15 winnable deals in seeds 0 to 4999, or with so many equal wins that the limits do not rise, is listed as unrated; for a default set
both are an error. The numbers do not depend
on the number of threads. See [engine.md](engine.md#how-hard-a-win-is-t-107).

Definitions used by `xtask lint`:

- **LOC:** lines that are neither blank nor comment-only.
- **Nesting depth:** the number of nested `if`, `match`, `for`, `while`, `loop`, block (`{}`,
  `unsafe`, `async`) and block-bodied closure constructs inside a function body. The function body
  is level 0. `else if` stays at the level of its `if`. A `match` arm adds no level.
- **Cyclomatic complexity (CCN):** per function 1 plus each `if`, `while`, `for`, `loop`, `match`
  arm, `&&`, `||` and `?`; a closure counts towards its enclosing function. A file's CCN is the sum
  of its functions. Test files and code under `#[cfg(test)]` are skipped. Function CCN above 8 or
  file CCN above 30 is an error in `crates/core/src/solver/**` and `crates/core/src/solver_models/**`
  and a warning elsewhere.
- **Duplication:** production tokens only: comments, string and character contents, test files and
  code under `#[cfg(test)]` are excluded; multi-character punctuation is one token. A token is
  duplicated when a 25-token window containing it occurs in another top-level submodule of the same
  module. A module is the first directory below a crate source root (for example
  `crates/core/src/solver_models/`), or the source root for a file directly in it; its top-level submodules
  are the directories and root files directly under it (for example `klondike/` and `yukon/`). A
  window repeated only inside one top-level submodule is not duplicated. Findings are reported per
  file and per module as the percentage of duplicated production tokens. Above 45 % per file or
  30 % per module is an error in `crates/core/src/solver/**` and
  `crates/core/src/solver_models/**` and a warning elsewhere; the aims of 30 % per file and 15 % per
  module are warnings everywhere. The per-file limits skip files under
  100 production lines and configuration files (only `const`, `static`, `type`, `use` and
  declaration-only `mod` items, ignoring `#[cfg(test)]` items); those files still count in the
  module total. A reasoned entry in `lint-exceptions.toml` silences one file or module, and for
  `ccn` an entry with `function = "<name>"` silences one function.
