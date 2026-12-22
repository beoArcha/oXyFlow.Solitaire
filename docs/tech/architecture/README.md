# oXySol architecture — contract

Status: contract v0.6. History: `git log --oneline -- docs/tech/architecture docs/tech/architecture.md` (each squash commit names its task `[ID]`); this line is not a changelog.
Any contract change lands in this folder in the same PR. Rationale: [decisions.md](../decisions.md).

## Abstract

oXySol is a terminal solitaire game in Rust. The engine (`oxysol-core`) knows the cards and the rules and nothing else.
The interface (`oxysol-tui`) draws the screens and turns input into commands for the engine. The application
(`oxysol`) connects them to the terminal, the disk, the sound device and the clipboard. Sound is split three ways:
`oxysol-music` turns MIDI into samples, `oxysol-audio` mixes and plays them, and `oxysol-mst` compiles the text
scores into MIDI at authoring time. This page is the view from above. The files of this folder hold the contract of
each area, and the diagrams here only summarise them.

## Contents

- [The packages and how they depend on each other](#the-packages-and-how-they-depend-on-each-other)
- [What happens at run time](#what-happens-at-run-time)
- [What happens at build time](#what-happens-at-build-time)
- [The files of the contract](#the-files-of-the-contract)

## The packages and how they depend on each other

An arrow points from a package to the one it may use. Nothing points back, and no other edge is allowed.
The product (the packages in the `oxysol` binary) runs down the middle; the tools and developer packages hang off
to the sides. The full table with every allowed third-party crate is in [packages.md](packages.md).

```mermaid
flowchart TD
    app["oxysol<br/>binary: wiring, storage, audio adapter"]
    tui["oxysol-tui<br/>screens, input, themes, texts"]
    core["oxysol-core<br/>cards, games, session, solver"]
    audio["oxysol-audio<br/>library, mix, engine, device"]
    music["oxysol-music<br/>MIDI to events, synthesizer"]
    mst["oxysol-mst<br/>.mst parser and MIDI compiler"]
    xtask["xtask<br/>checks, lints, tools"]
    snapshot["oxysol-snapshot<br/>cells to SVG and PNG"]
    mcp["oxysol-mcp<br/>MCP server over the dev bridge"]

    app --> tui
    app --> core
    tui --> core
    app --> audio
    audio --> music
    mst --> music
    xtask --> mst
    xtask --> music
    xtask -->|"without device"| audio
    app -.->|"feature dev-bridge"| snapshot
    xtask -.->|"feature art"| core
    xtask -.->|"feature art"| tui
    xtask -.->|"feature art"| snapshot
    mcp -.->|"runs the game as a child process"| app

    classDef product stroke-width:3px
    class app,tui,core,audio,music product
```

The thick boxes are linked into the released game. A dashed arrow is an optional edge behind a feature, or, for
`oxysol-mcp`, a process boundary with no Rust dependency at all. The rules behind the picture:

- `oxysol-core` uses no terminal, file, clock, thread, network or printing; a game is a pure function of its seed and moves.
- `oxysol-tui` never implements a game rule and changes engine state only through `Session`.
- Neither `oxysol-core` nor `oxysol-tui` knows the sound packages; the binary translates between them.
- `oxysol-mst` is never linked into `oxysol`: scores are compiled once, and only the `.mid` bytes ship.

## What happens at run time

The interface thread owns the game. Work that could make it wait runs on threads of its own and answers by
message: the solver on two worker threads (one per lane, below the interface's priority) and the sound in the
device callback.

```mermaid
flowchart TD
    term["terminal<br/>keys, mouse, resize"] --> input["input: key or click to Action"]
    input --> app["App<br/>hands the action to the screen or the open modal"]
    app --> screen["screen<br/>returns an Effect"]
    screen --> app
    app -->|"moves, undo, hint"| session["Session (oxysol-core)<br/>the only owner of game state"]
    session --> app
    app --> render["render a frame<br/>theme tokens, glyphs, texts"]
    render --> term

    app -->|"save after every change"| storage[("SQLite<br/>oxysol.db")]
    app -->|"submit, cancel, poll"| solver["ThreadSolver<br/>2 lanes, 32 MiB together"]
    app -->|"Copy commands, never waits"| player["Player"]
    player --> callback["device callback<br/>Engine::fill"]
```

- One input gives one effect, applied by `App`; screens only read a view of the state ([tui.md](tui.md)).
- The session keeps the deal, the moves and the cursor, so undo, redo, replay and a saved game all come from the same
  record ([engine.md](engine.md)).
- The solver answers `Winnable`, `Unwinnable` or `Unknown` and is never on the interface thread; a failed thread
  answers `Unknown` instead of leaving a question open.
- Sound never blocks the interface: the callback owns the mixing engine, and the interface only sends small commands
  through a bounded queue ([audio.md](audio.md)).

## What happens at build time

Everything the game shows or plays is a text or vector source in the repository and is checked by a tool before it is
embedded. Nothing is downloaded at run time.

```mermaid
flowchart LR
    subgraph sources["sources in the repository"]
        locales["locales/*/*.toml"]
        themes["assets/themes/*.toml"]
        cards["assets/cards/**/*.svg"]
        scores["assets/audio/**/*.mst"]
    end
    scores -->|"cargo xtask mst build"| mid["*.mid + manifest.toml"]
    cards -->|"cargo xtask fonts"| font["oXySol Mono font<br/>(separate download)"]
    cards --> tuibuild["crates/tui/build.rs"]
    locales --> tuibin["oxysol-tui"]
    themes --> tuibin
    tuibuild --> tuibin
    mid --> rootbuild["build.rs of oxysol"]
    rootbuild --> bin["oxysol binary"]
    tuibin --> bin
```

The gates that run these tools and every test are in [tooling.md](tooling.md) and [workflow.md](../workflow.md).

## The files of the contract

| File | What it holds |
|---|---|
| [packages.md](packages.md) | every package, its job and its allowed dependencies; the layout of the repository |
| [engine.md](engine.md) | `oxysol-core`: card model, games, options, session, hint, solver API, notation, achievements |
| [games.md](games.md) | how a game family describes itself (`GameRules`, options, solver recipe) and how to add one |
| [tui.md](tui.md) | `oxysol-tui`: what it receives (`Deps`), input and effects, every screen, settings, texts, layout, themes |
| [ui-inventory.md](ui-inventory.md) | the colours, sizes, fonts and glyphs of the interface as the code has them today |
| [application.md](application.md) | `oxysol`: persistence, command line, seeds, full screen, console font, priority, clipboard |
| [audio.md](audio.md) | sound and music: from the `.mst` text through MIDI and the synthesizer to the device |
| [mst.md](mst.md) | the `.mst` score format, its checker rules and the MIDI it compiles to |
| [errors-logging.md](errors-logging.md) | how each kind of failure is handled and logged |
| [dev-bridge.md](dev-bridge.md) | driving the game from a script or an agent over `--dev-bridge` |
| [snapshot.md](snapshot.md) | the text export of a game for people and AI |
| [tooling.md](tooling.md) | the card font build, the quality gates and the commands of `xtask` |
