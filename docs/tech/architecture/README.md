# oXySol architecture — contract

Status: contract v0.6. History: `git log --oneline -- docs/tech/architecture docs/tech/architecture.md` (each squash commit names its task `[ID]`); this line is not a changelog.
Any contract change lands in this folder in the same PR. Rationale: [decisions.md](../decisions.md).

## Abstract

oXySol is a terminal solitaire game in Rust. The engine (`oxysol-core`) knows the cards and the rules and nothing else.
The interface (`oxysol-tui`) draws the screens and turns input into commands for the engine. The application
(`oxysol`) connects them to the terminal, the disk, the sound device and the clipboard. Sound is split three ways:
`oxysol-music` turns MIDI into samples, `oxysol-audio` mixes and plays them, and `oxysol-mst` compiles the text
scores into MIDI at authoring time. This page gives the requirements of the product and the view from above. The files of this folder hold the contract of
each area, and the diagrams here only summarise them.

## Contents

- [What the product must be](#what-the-product-must-be)
- [The packages and how they depend on each other](#the-packages-and-how-they-depend-on-each-other)
- [What happens at run time](#what-happens-at-run-time)
- [What happens at build time](#what-happens-at-build-time)
- [The files of the contract](#the-files-of-the-contract)

## What the product must be

These are the requirements the project started from (the original brief, kept in git history) that still hold.
[decisions.md](../decisions.md) refines them and wins where the two differ.

### Identity and priorities

The organization is `oXyFlow`, the repository `oXyFlow.Solitaire`, the product **oXySol** ("Ultimate Office Solitaire")
and the executable `oxysol`. These names never change and get no variants. `metadata.toml` is the one source of the
shared values (names, version, licence, address): the build, the documents and the release read them from there instead
of repeating them. The licence is MIT for the code and for artwork, fonts and sound made from our own sources; a patched
third-party base font keeps its own licence (R-10).

The game must look and feel like a finished application, not like a demonstration of a terminal library. In order:

1. readability of the table and the cards;
2. ergonomics;
3. smooth and predictable behaviour;
4. an attractive look;
5. low use of resources;
6. stability across terminals and systems.

**High quality without needless complication.** No layer, framework, crate, abstraction, process or document is added
unless it solves a concrete problem of the requirements. Open-closed design is no reason to build abstractions in
advance, and shared code is not forced on game rules that only look alike: oXySol is a game with an architecture that
lets it grow, not a framework for making solitaire games.

### Terminal and platforms

oXySol runs in the terminal the player already has, on Windows 10 and 11, Linux and macOS (R-06): Windows CMD and
PowerShell, Linux and macOS terminals, SSH, and PuTTY within what it can do. Started from a terminal it uses that
terminal; started by a double-click on Windows it gets its own console window (T-10).

- **Capabilities are detected, never assumed.** Colours work with 16, 256 or true colour; drawing works with Unicode and
  box-drawing characters or falls back to ASCII. Whatever the game changes in the terminal is restored when it ends,
  also after a panic.
- **Keyboard and mouse.** The keyboard alone is enough to play everything; the mouse selects and moves cards, with
  dragging as far as the terminal reports it (R-05).
- **The font is the player's.** The game never forces a font. It may recommend one, and the optional card font is
  installed by the player (D-06). Vector artwork reaches the terminal as glyphs of that font, never as a claimed SVG
  support (R-03).
- **One adaptive layout.** Sizes are counted in cells, not pixels: the smallest grid is 100 × 30 cells, below that a
  notice screen (T-11), and a larger window makes the table, cards, texts and spacing larger (T-13). There are no
  separate compact or minimal layouts.

### Cards and games

The card model keeps apart what games treat differently: identity, rank, suit and colour, value, order, the picture and
the back. A card's value is not its rank or its order: the rules of each game decide. A deck style is graphics only, on
the same 52 cards, and fronts and backs are chosen independently (R-02, R-13). The rules of every game follow the real
rules of that variant.

### Interface, themes, languages and accessibility

User-facing text comes only from the locale files, with `en-US` as the source and every other language a translation
(R-01): menus, names of games and variants, settings, hints, messages, errors, and dates and numbers where they are
shown. Colours come only from semantic theme tokens, never from palettes written into a component.

Accessibility ranks with localization (R-05): full keyboard play, a visible focus and a clear selection, colour never the
only carrier of information, readable ranks and suits, enough contrast, predictable navigation, and messages about
errors and status. oXySol does not claim screen-reader support of the level of a graphical application.

### How quality is controlled

Three levels, each doing only what it can do well:

1. **Lints and the syntax tree** check what can be decided mechanically: types, patterns and the explicit code rules of
   `AGENTS.md`. Standard tools (rustfmt, Clippy, compiler lints) come first; the project's own checker is small and
   checks only the rules special to it.
2. **Architecture tests** enforce the real boundaries: which package may use which, the direction of dependencies, no
   cycles, no forbidden imports.
3. **Review** judges what no tool can: whether errors are handled and logged right along the whole flow, whether an
   exception is justified, naming, comments and maintainability. A finding names a rule and a place; a style preference
   is not a finding.

Tests are written with the feature, in four kinds: unit (the rules of each game, moves, state, dealing, undo and redo,
winning, serialization), integration (the engine with the games, game flows, persistence, the application layer),
end-to-end (start, menus, a game, moves, undo, save and resume, errors, exit) and architecture.

### Documents

Documents are written in English; other languages are translations. The player site is for players, and `docs/wiki/` only links to it;
`docs/tech/` is for the people and agents who build the game. No other main area of documentation is added without a
reason. `assets/` stays a separate folder at the root.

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
    cards -->|"cargo xtask fonts"| font["oXySol Mono and<br/>oXySol Symbols fonts<br/>(separate download)"]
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
| [tooling.md](tooling.md) | the build of the two fonts, the second font in each terminal, the quality gates and the commands of `xtask` |
