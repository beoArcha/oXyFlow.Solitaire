# Build tools and quality gates

How the card font is built and which commands gate a change. Part of the [architecture contract](README.md).

## Contents

- [Card font build (`cargo xtask fonts`)](#card-font-build-cargo-xtask-fonts)
- [Quality gates](#quality-gates)

## Card font build (`cargo xtask fonts`)

`cargo xtask fonts` writes `assets/fonts/oXySolMono-Regular.ttf` (family `oXySol Mono`, D-06, T-16): the base
`assets/fonts/base/CascadiaMono.ttf` (Cascadia Mono 2407.24, OFL 1.1, see `assets/fonts/NOTICE.md`) plus every
card glyph SVG under `assets/cards/{fronts,backs}/<style>/glyphs/`. The registry `assets/cards/codepoints.toml`
maps each key `<fronts|backs>/<style>/<name>` to one code point in U+E6BC–U+E6FF; Rust checks it (unique, in
range, every SVG has an entry, an entry without an SVG is skipped with a note) and runs `xtask/fonts/build_font.py`
with Python 3.11 or newer and the versions pinned in `xtask/fonts/requirements.txt` (`fontTools`, `skia-pathops`).
Python is used by this command only, never by `cargo build`, `cargo test` or `cargo xtask check`. The same command
writes the contact sheet `target/fonts/preview.html`. Two runs give identical bytes.

The single font list `packaging/fonts/fonts.tsv` (tab-separated columns: `file`, `family`, `registry_name`,
`source`, `archive_path`) names every shipped font file. `cargo xtask release files` reads it to pack each font,
`fonts/fonts.tsv`, and the per-user helper script (`fonts.ps1` on Windows, `fonts.sh` on Linux and macOS) next to
the executable in portable archives. Both scripts read `fonts/fonts.tsv` (`archive_path`) in the portable archive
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
  newer ones. An in-place upgrade never runs the uninstaller. On uninstall, `usUninstall` runs before `{app}`
  files are deleted: it asks whether to remove the card fonts (default No). Silent uninstalls (`/SILENT`,
  `/VERYSILENT`, `/SUPPRESSMSGBOXES`) and No keep the fonts; Yes (or explicit `/REMOVEFONTS=yes`) runs
  `fonts.ps1 remove -Yes`, removing only the listed oXySol font files and registry entries. A font in use is
  reported without forcing removal, closing programs, or restarting, and the uninstall still succeeds.
- **Linux (`packaging/linux/nfpm.yaml`, `build/linux-package.sh`):** generates one `/usr/share/fonts/truetype/oxysol/<file>`
  package entry per row of `packaging/fonts/fonts.tsv`. `dpkg`/`apt` and `rpm`/`dnf` own, upgrade, and remove
  only those files and leave unrelated files in place; `postinstall.sh` and `postremove.sh` refresh `fc-cache`
  without deleting files, so upgrades keep the fonts.
- **macOS (`build/macos-package.sh`):** copies every listed font into `/Library/Fonts/<file>` (system-wide;
  macOS `.pkg` has no built-in uninstaller).

## Quality gates

Commands, CI jobs, release steps and test locations live in [workflow.md](../workflow.md). Sound and `.mst` details live in [audio.md](audio.md) and [mst.md](mst.md).

| Command | Steps | Where |
|---|---|---|
| `cargo xtask check --quick` | fmt check, `mst check`, Clippy `-D warnings` with `xtask/art`, `cargo check -p oxysol-tui --all-targets` without `dev`, `xtask lint` (including conflict markers in every tracked file and decision-ID uniqueness), `cargo test --workspace --features xtask/art --tests` (its `architecture` suite also checks crate edges against AGENTS.md and cycles between top-level modules, T-97), then the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game) | locally before a PR |
| `cargo xtask check --pr <base>` | fmt, Clippy, lint, `mst check`, the `architecture` and `e2e` suites, unit and integration tests of the packages that `affected --base <base>` selects; when only documentation changed (see `affected`), it runs `cargo xtask docs` instead | `pr.yml` (Linux, Windows) |
| `cargo xtask docs` | conflict-marker and decision-ID lints, then a relative-link check (`docs/**/*.md` without `docs/site/src/`, whose finished pages the job `site` checks, `README.md`, `AGENTS.md`; every relative link and image target exists; anchors are not checked) | docs-only PRs, local |
| `cargo xtask affected --base <ref>` | the affected packages, `*` for all, `docs` when only `*.md`, `docs/**` (not `docs/site/**`), `LICENSE` or `.github/pull_request_template.md` changed | `pr.yml`, `check --pr` |
| `cargo xtask check` | everything: the static gates of `--quick`, `cargo test --workspace --features xtask/art`, the dev-bridge step (the `oxysol-mcp` tests, the `oxysol` dev-bridge tests and the live tests against the built game), then `sync-metadata --check` | `main.yml` and `release.yml` on three systems |
| `cargo xtask report` | prints `target/check-result.txt` (written by every `check`) as Markdown for the PR body | local |
| `cargo xtask-art scenarios` | builds `oxysol` with `dev-bridge` and runs `dev/scenarios/*.jsonl` at `80x24`, `100x30`, `120x40` and `160x50`; a viewport below the minimum grid is skipped for a scenario that opens entries by id, because the game takes no key below its minimum grid (`oxysol_tui::widgets::too_small`) | local, after interface changes |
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
15 winnable deals in seeds 0 to 4999 is listed as unrated; a default set without limits is an error. The numbers do not depend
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
