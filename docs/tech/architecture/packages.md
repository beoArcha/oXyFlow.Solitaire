# Packages and repository layout

Which package owns what, which packages may depend on which, and where every file lives.
Part of the [architecture contract](README.md).

## Contents

- [Packages and dependency direction](#packages-and-dependency-direction)
- [Layout](#layout)

## Packages and dependency direction

| Package | Path | Responsibility | Allowed dependencies |
|---|---|---|---|
| `oxysol-core` | `crates/core` | cards, decks, shuffling, rules of the games, session (undo/redo, replay) | `serde`, `thiserror` |
| `oxysol-music` | `crates/music` | MIDI sequencing, built-in synthesizer, `Waveform`/`Timbre`/`Kit`, `Role` and `Hit` (no settings, cues, tags, files, device, terminal or localization) | `midly`, `serde`, `thiserror` |
| `oxysol-mst` | `crates/mst` | `.mst` music sheet parser and MIDI compiler (text in, bytes out; never linked into `oxysol`) | `oxysol-music`, `midly`, `thiserror` |
| `oxysol-audio` | `crates/audio` | manifest and style loading into `Library`, tag `Settings`/`Rule` to `Mix`, playlist, scenes, win pause, real-time `Engine`, `Player` (`cpal` under feature `device`) | `oxysol-music`, `serde`, `toml`, `thiserror`, `tracing`, optional `cpal` (feature `device`) |
| `oxysol-tui` | `crates/tui` | rendering, layout, input, themes, localization, screens, accessibility, the search for winnable deals (state only; the solving runs behind the `Solver` trait) | `oxysol-core`, `ratatui` (Crossterm via `ratatui::crossterm`), `serde`, `toml`, `thiserror`, `tracing` |
| `oxysol` | `src/` (lib + bin) | entry point, arguments, paths, SQLite persistence, audio asset embedding and TUI-to-audio adapter, clipboard, logging, panic hook | `oxysol-core`, `oxysol-audio`, `oxysol-tui`, `rusqlite` (`bundled`), `serde`, `serde_json`, `toml`, `time`, `directories`, `arboard` (default features off), `tracing`, `tracing-subscriber`, `thiserror`, `oxysol-snapshot` (feature `dev-bridge` only; `toml` and Windows `winresource` in build dependencies; `midly`, `oxysol-music`, `ratatui`, `tempfile` in dev dependencies) |
| `oxysol-snapshot` | `dev/snapshot/` | deterministic cell-buffer-to-SVG renderer and SVG-to-PNG rasterizer with the embedded `oXySol Mono` font (`publish = false`, never linked into default/release `oxysol`) | `ratatui` (default features off), `resvg` (with `text` and `fontdb`), `thiserror` |
| `oxysol-mcp` | `dev/mcp-server/` | standalone MCP stdio server (decision T-91) that builds `oxysol` and drives it as a child process over `--dev-bridge`, so the session and every rule stay in `oxysol`: tools `new_game`, `step`, `capture_screenshot` (PNG as MCP image content), `get_state` (the export text as MCP text content), `get_screen` (the text frame as MCP text content), `get_logs` (ring buffer of the last 200 bridge responses) and `quit`; learns the games, themes, languages and rule options from the bridge's `describe` and writes them as suggestions in the `new_game` argument descriptions, never as `enum`s (`publish = false`, never linked into `oxysol`) | `rmcp`, `tokio`, `base64`, `serde`, `serde_json`, `tempfile`, `thiserror` |
| `xtask` | `xtask/` | `check`, `report`, `affected`, `lint`, `docs`, `fonts`, `mst`, `sync-metadata`, `worktrees`, `preflight`, `version`; under feature `art`: `icon`, `locale-diff`, `screenshots`, `curated-seeds`, `win-levels`, `scenarios`, `site-pages` | `oxysol-audio` (without `device`), `oxysol-mst`, `oxysol-music`, `midly`, `serde`, `serde_json`, `sha2`, `syn`, `proc-macro2`, `toml`, `toml_edit`, `thiserror`, `ra-ap-rustc_lexer`; optional `oxysol-core`, `oxysol-tui`, `oxysol-snapshot`, `ratatui` (feature `art` only) |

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
src/                     main.rs lib.rs about.rs cli.rs new_window.rs console.rs console/display.rs console/card_font.rs console/font.rs console/sizing.rs paths.rs storage/ logging.rs panic_hook.rs error.rs clipboard.rs solver.rs seed.rs theme.rs priority.rs snapshot.rs snapshot/ (model.rs build.rs rules.rs file.rs tests/) audio/ (mod.rs assets.rs sample.rs step.rs genre_pieces.rs) dev_bridge/ (under feature `dev-bridge`)
crates/audio/src/        lib.rs clip.rs settings.rs style.rs library.rs (+ library/audible.rs library/error.rs library/manifest.rs library/styles.rs) engine.rs (+ engine/audition.rs engine/command.rs engine/control.rs engine/listen.rs engine/playlist.rs engine/render.rs) player.rs (+ player/active.rs player/device.rs player/loss.rs player/queue.rs player/reopen.rs player/shared.rs player/worker.rs)
crates/core/src/         card.rs deck.rs rng.rs pile.rs moves.rs rules.rs table_shape.rs variant/ (mod.rs names.rs options.rs parameters.rs) game.rs game/ (options.rs rules.rs variant_spec.rs catalog.rs hint_knowledge.rs) session.rs (+ session/hint.rs no_win.rs position.rs record.rs sample.rs stock_memory.rs vote.rs) curated/ (mod.rs limits.rs limits.toml rating.rs table.rs) notation/ (mod.rs card.rs pile.rs moves.rs error.rs tests/) achievements/ (mod.rs counters.rs rules.rs registry.rs)
crates/core/src/games/   mod.rs (helpers shared by the games) finish.rs progress.rs parts/ (fans, reserve, base-rank foundations, redeal pool, talon) klondike/ spider/ freecell/ pyramid/ yukon/ scorpion/ golf/ tripeaks/ canfield/ belle_lucie/
                         (each: mod.rs family.rs rules.rs moves.rs finish.rs tests.rs and tests/; yukon/, scorpion/ and freecell/ add setup.rs)
crates/core/src/solver/  mod.rs (API) position_search.rs tests/
crates/core/src/solver_models/
                         mod.rs recipe.rs face.rs hash.rs packed/ (mod.rs limbs.rs) board/ (columns/ foundations.rs layout.rs play.rs steps.rs talon/) waste/ (mod.rs steps.rs) search/ (complete/ weighted_best_first.rs beam.rs store/ poll.rs step_bits.rs step_buf/ visited/) klondike/ spider/
                         freecell/ pyramid/ yukon/ scorpion/ golf/ tripeaks/ canfield/ (klondike/, freecell/, spider/, yukon/, scorpion/, canfield/ include layout/) tests/
crates/core/tests/       curated_seeds.rs hint_no_op.rs hint_perf.rs no_win_claims.rs sampled_hint_perf.rs solver_memory.rs
                         playout/ (random playouts over Variant::ALL)
                         solver_perf.rs (ignored benchmark: 50 seeds per variant)
                         solver_stop.rs (the cooperative stop of every driver, P8-59)
                         flows/ (per-variant Session scenarios, golden deals, pinned save JSON)
                         perf_support/ support/
crates/mst/src/          lib.rs problems.rs tokens.rs timing.rs headers.rs (+ headers/fields.rs headers/time_order.rs) bars.rs (+ bars/item.rs bars/target.rs bars/timed.rs bars/resolve.rs) compile.rs format.rs meta.rs rules.rs (+ rules/sections.rs rules/tags.rs)
crates/music/src/        lib.rs role.rs sequence.rs synth.rs (+ synth/voice.rs synth/voice_setup.rs) timbre.rs
crates/tui/build.rs      embeds assets/cards/{fronts,backs}/*/style.toml and codepoints.toml (reruns only on assets/cards)
crates/tui/src/          lib.rs terminal.rs app.rs (+ app/ submodules; snapshot/ under feature `dev`) action.rs (+ action/commands.rs screen_input.rs) input.rs (+ input/caps_lock.rs table.rs table/bindings.rs) mouse.rs caps.rs clock.rs console.rs effect.rs text.rs game_ui.rs (+ game_ui/option_ui.rs variant_ui.rs pages.rs pages/) board_entries.rs (+ board_entries/priority.rs table.rs) glyph_mode.rs glyphs.rs wgl4.rs (+ wgl4/tests.rs) card_style.rs (+ card_style/manifest.rs) celebration.rs (+ celebration/family.rs picker.rs playback.rs fireworks.rs drums.rs trumpets.rs scene.rs fireworks_eve.rs fireworks_eve/ eve_of_yule.rs eve_of_yule/)
                         events/ (mod.rs, achievements.rs, counters.rs, log.rs, notice.rs) headless/ (mod.rs, actions.rs, play.rs, lint/, under feature `dev`) trace.rs view.rs click_targets.rs (+ click_targets/regions.rs; both under feature `dev`) i18n.rs (+ i18n/diff.rs i18n/locale.rs i18n/plural.rs i18n/flags.rs) settings.rs (+ settings/ submodules) solver.rs storage.rs (+ storage/counters.rs storage/memory.rs) audio.rs (+ audio/file.rs genres.rs options.rs sample.rs) clipboard.rs export.rs announce.rs
                         theme/ layout/ widgets/ screens/
locales/<lang>/          meta.toml common.toml menu.toml board.toml settings.toml help.toml cards.toml cli.toml
                         audio.toml rules.toml stats.toml achievements.toml
assets/cards/fronts/<style>/   style.toml glyphs/*.svg
assets/cards/backs/<style>/    style.toml glyphs/*.svg
assets/cards/codepoints.toml   glyph → code point registry
assets/themes/<id>.toml        embedded built-in themes (dark, light, high_contrast, monokai, dracula, nord, gruvbox, snowy_holidays, fireworks_eve, tokyo_night, miami_day)
assets/icon/                   SVG icon sources and generated icon files
assets/snapshot/               embedded rules text and guide for exports
assets/audio/manifest.toml    generated sound manifest (version, [[sound]] entries with id, style for effects, kind, title, tags, file, sha512)
assets/audio/music/            *.mst *.mid — shared music pieces
assets/audio/win/              *.mst *.mid — shared win celebration sounds
assets/audio/<style>/          style.toml *.mst *.mid
dev/snapshot/src/        lib.rs grid.rs shapes.rs raster.rs tests.rs
dev/mcp-server/src/      lib.rs main.rs server.rs transport.rs offered.rs tools.rs error.rs build/ managed/ process/ test_support/ tests.rs real_game_tests.rs
dev/scenarios/           *.jsonl sessions run by `cargo xtask-art scenarios`
xtask/src/               main.rs art.rs check.rs check_capture.rs check_result.rs affected.rs docs.rs report.rs version.rs version_scheme.rs sync_metadata.rs lint/ fonts.rs mst/ curated_seeds/ win_levels/ locale_diff.rs preflight/ preflight_error.rs worktrees/ scenarios.rs scenarios/ scenarios_error.rs icon/ screenshots/ site_pages/
tests/                   architecture/ integration/ e2e/   (each with main.rs)
docs/                    site/ wiki/ tech/ task_list/
.github/workflows/       pr.yml main.yml release.yml site.yml
build/                   install and developer build scripts for Windows, Linux and macOS
```
