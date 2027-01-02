# Packages and repository layout

Which package owns what, which packages may depend on which, and where every file lives.
Part of the [architecture contract](README.md).

## Contents

- [Packages and dependency direction](#packages-and-dependency-direction)
- [Layout](#layout)

## Packages and dependency direction

| Package | Path | Responsibility | Allowed dependencies |
|---|---|---|---|
| `oxysol-core` | `crates/core` | cards, decks, shuffling, rules of the games, session (undo/redo, replay); no Ratatui, Crossterm, terminal, colors, localization, clocks, files, audio or network | `serde`, `thiserror` |
| `oxysol-music` | `crates/music` | MIDI sequencing, built-in synthesizer, `Waveform`/`Timbre`/`Kit`, `Role` and `Hit` (no settings, cues, tags, files, device, terminal or localization) | `midly`, `serde`, `thiserror` |
| `oxysol-mst` | `crates/mst` | `.mst` music sheet parser and MIDI compiler (text in, bytes out; never linked into `oxysol`; no file, terminal, clock or network access) | `oxysol-music`, `midly`, `thiserror` |
| `oxysol-audio` | `crates/audio` | manifest and style loading into `Library`, tag `Settings`/`Rule` to `Mix`, playlist, scenes, win pause, real-time `Engine`, `Player` (`cpal` under feature `device`); no `oxysol-core`, `oxysol-tui`, `oxysol-mst`, files, terminal or localization | `oxysol-music`, `serde`, `toml`, `thiserror`, `tracing`, optional `cpal` (feature `device`) |
| `oxysol-tui` | `crates/tui` | rendering, layout, input, themes, localization, screens, accessibility, the search for winnable deals (state only; the solving runs behind the `Solver` trait); never implements game rules and changes engine state only through `Session` | `oxysol-core`, `ratatui` (Crossterm via `ratatui::crossterm`), `serde`, `toml`, `thiserror`, `tracing` |
| `oxysol` | `src/` (lib + bin) | entry point, arguments, paths, SQLite persistence, audio asset embedding and TUI-to-audio adapter, clipboard, logging, panic hook | `oxysol-core`, `oxysol-audio`, `oxysol-tui`, `rusqlite` (`bundled`), `serde`, `serde_json`, `toml`, `time`, `directories`, `arboard` (default features off), `tracing`, `tracing-subscriber`, `thiserror`, `oxysol-snapshot` (feature `dev-bridge` only; `toml` and Windows `winresource` in build dependencies; `midly`, `oxysol-music`, `ratatui`, `tempfile` in dev dependencies) |
| `oxysol-snapshot` | `dev/snapshot/` | deterministic cell-buffer-to-SVG renderer and SVG-to-PNG rasterizer with the embedded `oXySol Mono` font (`publish = false`, never linked into default/release `oxysol`; no project package, files, terminal, clock or localization) | `ratatui` (default features off), `resvg` (with `text` and `fontdb`), `thiserror` |
| `oxysol-mcp` | `dev/mcp-server/` | standalone MCP stdio server (decision T-91) that builds `oxysol` and drives it as a child process over `--dev-bridge`, so the session and every rule stay in `oxysol`: tools `new_game`, `step`, `capture_screenshot` (PNG as MCP image content), `get_state` (the export text as MCP text content), `get_screen` (the text frame as MCP text content), `get_logs` (ring buffer of the last 200 bridge responses), `list_pieces` (the audio manifest as text), `get_sheet` (the `.mst` sheet text of one manifest id, never a path), `get_sheet_format` (the format explanation from `docs/tech/architecture/mst.md`, also the MCP resource `oxysol://docs/mst-format`), `get_win_timeline` (joins win frames from `describe` with `cargo xtask mst timeline <id> --json`) and `quit`; learns the games, themes, languages and rule options from the bridge's `describe` and writes them as suggestions in the `new_game` argument descriptions, never as `enum`s, and knows no game types (`publish = false`, never linked into `oxysol`) | `rmcp`, `tokio`, `base64`, `serde`, `serde_json`, `tempfile`, `thiserror`, `toml` |
| `xtask` | `xtask/` | `check`, `report`, `affected`, `lint`, `docs`, `fonts`, `mst`, `release`, `sync-metadata`, `worktrees`, `preflight`, `version`; under feature `art`: `icon`, `locale-diff`, `screenshots`, `curated-seeds`, `win-levels`, `scenarios`, `site-pages` | `oxysol-audio` (without `device`), `oxysol-mst`, `oxysol-music`, `serde`, `serde_json`, `sha2`, `syn`, `proc-macro2`, `toml`, `toml_edit`, `thiserror`, `ra-ap-rustc_lexer`; optional `oxysol-core`, `oxysol-tui`, `oxysol-snapshot`, `ratatui` (feature `art` only) |

`oxysol` → `oxysol-tui` → `oxysol-core`, `oxysol` → `oxysol-core`, `oxysol` → `oxysol-audio` → `oxysol-music`,
`oxysol` (dev-dependency) → `oxysol-music`, `oxysol-mst` → `oxysol-music`, `xtask` → `oxysol-mst`,
`xtask` → `oxysol-music`, `xtask` → `oxysol-audio` (without feature `device`), `oxysol` (feature
`dev-bridge`) → `oxysol-snapshot`, and `xtask` (feature `art`) → `oxysol-core`, `oxysol-tui`
(feature `dev`) and `oxysol-snapshot` (neither `oxysol-core` nor `oxysol-tui` depends on `oxysol-music` or
`oxysol-audio`, neither `oxysol-music` nor `oxysol-audio` depends on `oxysol-core` or `oxysol-tui`, `oxysol` never depends on
`oxysol-mst`, `oxysol-snapshot` depends on no project package, `oxysol-mcp` depends on no project
package, no product package (`oxysol-core`, `oxysol-tui`, `oxysol-music`, `oxysol-audio`,
`oxysol-mst`) depends on `oxysol-snapshot`, and no package depends on `oxysol-mcp`). The engine uses no `std::fs`, `std::io`, `std::env`, `std::time`,
`std::net`, `std::process`, `std::thread` and no printing macros.

## Layout

```text
metadata.toml            canonical metadata (name, version, license, URL)
about.toml about.hbs     cargo-about configuration and template for THIRD-PARTY-LICENSES.md (release time only, T-31)
src/                     the oxysol binary and library: entry point, arguments, paths, persistence, audio adapter, clipboard, logging, panic hook, solver, seeds, themes, priority, snapshot and dev-bridge modules
crates/audio/src/        the oxysol-audio crate: library, manifest and style loading, tags, settings, playlist, mixing engine, player and device output
crates/core/src/         the oxysol-core crate: card model, decks, shuffling, game rules, session, solver, notation, achievements
crates/core/src/games/   one directory per game family, each with its rules, moves, finish logic and tests
crates/core/src/solver/  the solver API and position search
crates/core/src/solver_models/  per-game solver models with their board parts, search strategies and tests
crates/core/tests/       core integration tests: curated seeds, hints, solver performance and memory, playouts, flows
crates/mst/src/          the oxysol-mst crate: .mst parser, formatter, checker rules and MIDI compiler
crates/music/src/        the oxysol-music crate: MIDI sequencing, synthesizer, timbres and roles
crates/tui/build.rs      embeds card assets (fronts, backs, codepoints) into the TUI crate
crates/tui/src/          the oxysol-tui crate: terminal, app, actions, input, mouse, effects, game UI, board entries, themes, layout, widgets, screens, events, i18n, settings, solver, storage, audio, clipboard, export, announcements
locales/<lang>/          one directory per language with its translation files
assets/cards/            card front and back styles as SVG glyphs with their style.toml and codepoint registry
assets/themes/           embedded built-in theme definitions as TOML
assets/icon/             SVG icon sources and generated icon files
assets/snapshot/         embedded rules text and guide for exports
assets/audio/            sound manifest, shared music pieces, win celebration sounds and per-style audio sources
dev/snapshot/src/        the oxysol-snapshot crate: cell-buffer-to-SVG renderer and SVG-to-PNG rasterizer
dev/mcp-server/src/      the oxysol-mcp crate: standalone MCP stdio server over the dev-bridge
dev/scenarios/           JSONL session scripts run by the scenario tool
xtask/src/               the xtask crate: quality gates, lint, metadata sync, fonts, music, screenshots, site pages and other developer tools
tests/                   workspace-level architecture, integration and end-to-end tests
docs/                    documentation: player site, wiki, technical documents and task lists
.github/workflows/       CI workflows for pull requests, main, release and site
build/                   install and developer build scripts for Windows, Linux and macOS
```
