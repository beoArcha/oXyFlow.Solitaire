# AGENTS.md — rules for all agents

Repository `oXyFlow.Solitaire`, product **oXySol**, binary `oxysol`: a terminal (TUI) solitaire in Rust
with twenty-three games in ten families, from Klondike to TriPeaks. Do not rename the product or binary.

**Language:** code, comments, documentation, commit messages, PR titles and reports are in English.
`en-US` is the source locale. Every other language is a translation of it.

## What to read

- **Micro task** (a small or very small model): this file and your card in
  `docs/task_list/micro.md`. Nothing else unless the card names it.
- **Phase task** (a medium or small model, dispatched and reviewed by the orchestrator): this file,
  `docs/tech/architecture/README.md` (the view from above), the files of that folder for the areas your card
  touches, and your card in `docs/task_list/phase-NN.md`.
- If sources disagree: `docs/tech/decisions.md` overrides every other document. `docs/tech/README.md` says what is where.

## Architecture boundaries

- `crates/core` (package `oxysol-core`, engine and games) must not depend on Ratatui, Crossterm, the terminal, colors,
  localization, clocks, files, audio or the network.
- `crates/music` (package `oxysol-music`, sequencing and synthesis) must not depend on `oxysol-core`, `oxysol-tui`,
  settings, cues, tags, files, device, terminal or localization.
- `crates/mst` (package `oxysol-mst`, `.mst` parser and MIDI compiler) depends only on `oxysol-music`, `midly` and `thiserror`,
  does no file, terminal, clock or network access, and is never linked into `oxysol`.
- `crates/audio` (`oxysol-audio`) owns manifest and style loading, tags, settings API, playlist,
  mixing and win pause (and device output behind feature `device`), and must not depend on
  `oxysol-core`, `oxysol-tui`, `oxysol-mst`, files, terminal or localization.
- `crates/tui` (package `oxysol-tui`) renders and turns input into commands. It never implements game rules and changes
  engine state only through `Session`.
- `src/` (package `oxysol`) wires the application: persistence, audio output, logging, panic hook, arguments.
- `dev/snapshot` (package `oxysol-snapshot`, `publish = false`) renders Ratatui cell buffers to deterministic SVG and rasterizes SVGs to PNG with the embedded `oXySol Mono` font; it depends only on `ratatui` (buffer and style types), `resvg` and `thiserror`, with no project package, files, terminal, clock or localization.
- `dev/mcp-server` (package `oxysol-mcp`, `publish = false`) is a standalone MCP stdio server (`rmcp`, `tokio`, `base64`, `serde`, `serde_json`, `tempfile`, `thiserror`) that builds the game and drives it over `--dev-bridge`; it depends on no project package and knows no game types, reading the names it offers from the bridge's `describe` answer.
- Dependency direction: `oxysol` → `oxysol-tui` → `oxysol-core`, `oxysol` → `oxysol-core`,
  `oxysol` → `oxysol-audio` → `oxysol-music`, `oxysol` (dev-dependency) → `oxysol-music`,
  `oxysol-mst` → `oxysol-music`, `xtask` → `oxysol-audio` (without feature `device`), `oxysol-mst`
  and `oxysol-music`, `oxysol` (feature `dev-bridge`) → `oxysol-snapshot`, and `xtask` (feature
  `art`) → `oxysol-core`, `oxysol-tui` (feature `dev`) and `oxysol-snapshot`. Never the other way, neither
  `oxysol-core` nor `oxysol-tui` depends on `oxysol-music` or `oxysol-audio`, `oxysol` never depends
  on `oxysol-mst`, `oxysol-mcp` depends on no project package, and no package depends on
  `oxysol-snapshot` or `oxysol-mcp` except `oxysol` (feature `dev-bridge`) on `oxysol-snapshot` and
  `xtask` (feature `art`) on `oxysol-snapshot`.

## Code rules

- File size: above 300 LOC is a warning, above 500 LOC an error; a test file (`tests.rs`, `*_tests.rs`, or under
  `tests/`, `*_tests/`, `test_support/`) gets twice that, 600 and 1000 (T-74). Nesting depth: 5 warning, 7 error.
- Cyclomatic complexity: 8 per function, 30 per file; duplication: 45 % per file, 30 % per module (aims 30 % and 15 %); errors in `crates/core/src/solver/**` and `crates/core/src/solver_models/**`, warnings elsewhere (T-101).
- No ordinary comments inside function bodies and no decorative separators. Allowed: `///`, `//!`,
  `// SAFETY:`. Prefer a well-named function or constant over a comment.
- A comment must help the reader, and comments stay as few as that allows, so they never become a burden of
  their own to read and keep true (Clean Code, applied with judgement). Write one for what the code cannot
  say: a public API, the meaning of a constant, a game rule or other business decision, why the code is the
  way it is, or a TODO. A complex algorithm or a non-obvious trick deserves a clear explanation, as long as
  it needs. Never a routine description that repeats the code (a list of its steps, a name in other words),
  and never a decision or card ID such as `T-70` or `P8-31`: say the reason in words; the history is in git
  and `docs/tech/decisions.md`.
- A number or string with a meaning is a constant named after that meaning. 0, 1, log messages and test data stay literals.
- Forbidden outside tests: `unwrap()`, `expect()`, `panic!`, `todo!`, `unimplemented!`, `dbg!`.
- `unsafe` and `#[allow]` only with a justification (`reason = "..."`, `// SAFETY:`).
- Never ignore a `Result`. No empty `Err` arms.
- Errors: concrete types per module (`thiserror`) that keep their `source`. No `anyhow`,
  `Box<dyn Error>` or `String` as an error type in a public API.
- An illegal move is a `MoveError` — a normal validation result, never an ERROR log.
- Log a technical error once, at the place that decides how to handle it (`tracing`).
- Choose the simplest solution that satisfies the card. No speculative abstractions.

## Document rules

- The limits for file size are for code. A document is as long as its content needs, without repetition.
- A long document starts with an abstract and a table of contents with links, and its section titles say what is in them.

## Product rules

- User-facing text only through localization keys in `locales/`. Colors only through theme tokens.
- Graphics sources are vector (SVG) only, under `assets/`. Sound sources are MIDI, under `assets/audio/`.
- Accessibility is a requirement, not polish: every action works by keyboard and by mouse, focus
  and selection are visible without color, color is never the only carrier of information.

## Workflow

- One task (a card, or a pair of cards that the task list names) = one branch from current `main`, named `<type>/<ID>-<slug>` with type `feat`, `fix`,
  `refactor`, `chore`, `docs`, `test` or `ci`. Example: `feat/M-02-lint-nesting`.
- Keep a PR small: one logical piece of functionality that compiles and leaves a working program.
- Open a pull request to `main`. Title: `<type>(<scope>): <summary> [<ID>]`. After its review the
  orchestrator merges the PR, alone or in a stack of PRs (`docs/tech/workflow.md`, "Stacks of pull requests"), and `main`
  gets one squashed commit per PR; do not turn on auto-merge yourself.
  Never push to `main` or `release`.
- Change only the files listed in your card. If you need anything else — including a new
  dependency in `Cargo.toml` — stop and say so in the report.
- If you change a contract in `docs/tech/architecture/`, update the contract text in the same PR and say so.
  Never edit the `Status:` line of its `README.md`: it is not a changelog.
- Decision IDs (`R-`, `T-`, `D-`) in `docs/tech/decisions.md` are assigned by the orchestrator in your
  card. Never pick the next free number yourself; if the card names none, ask in the report.
- Tests are written together with the feature.
- After a change to the interface, look at the real screens: drive the game with `--dev-bridge`, as described in
  `docs/tech/architecture/dev-bridge.md`, and say in the report what you checked.
- Before opening the PR run `cargo xtask preflight --card <ID>` (branch against `origin/main`, lints, card files), then `cargo xtask check --quick` in the foreground and wait for it. It must pass.
  Never end your turn while a check runs in the background.
- Do not edit the task list; status is updated by the phase gate.
- Never claim a test you did not run or behavior you did not verify.
- Quote the real last lines of the check output in your report; do not paraphrase them.

## Final report

State: what was done, files changed, the actual result of `cargo xtask check --quick`, deviations
from the card, known limitations, open questions.
