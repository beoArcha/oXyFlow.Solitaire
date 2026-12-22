# Snapshot export (P8-37, decision T-77)

The export of a game in progress as text, for a person and for an AI: JSON by default, TOML
on request, both written from one serde structure by
`oxysol::snapshot::export(session, view, format, elapsed_seconds)` (file writing lives in
`oxysol::snapshot::FileExporter`). English only. The codes come from `oxysol-core::notation`
(P8-35); this document describes how they are assembled into a file.

## Fields

In this order (the contract of P8-34):

| Field | Meaning |
|---|---|
| `format` | Version of the format, starting at 1. A renamed or removed field raises it; a new optional field does not. |
| `game` | The stable name of the variant (`klondike_one`, `free_cell`, `tri_peaks`, ...). |
| `options` | The rule options of the game, all of them, defaults included. Each game reads only its own. |
| `view` | `player` or `full`. |
| `counters` | `moves` played so far, `elapsed_seconds`, and the stock counters that apply: `recycles`, `recycles_left`, `deals_left`. A counter that does not apply is left out. |
| `piles` | Each pile code with its cards from bottom to top. An empty pile has no `cards`; player-view stock carries `count`; full-view piles with face-down cards at the bottom carry `face_down`. |
| `legal_moves` | The move codes the rules allow now. |
| `rules` | A short text of this game's rules, shortened from `docs/wiki/rules/`. |
| `guide` | How to read the codes and the views. |
| `seed`, `moves` | The full view only: the seed as a decimal string and the move codes from the start. |

## The two views

The **player view** (the default) is what a player at the board can see: a face-down card is
`XX`, the stock pile gives its `count` and names only the face-up cards on its top (Pyramid
shows its stock top; elsewhere the stock lists no cards), and there is no seed, no move
history and no redo tail. Nothing in the text names a hidden card.

The **full view** is for a fault report: every card by its face, the stock in order, a
`face_down` count on each pile with cards lying face down at its bottom, the seed, and every move played from the start. Replaying `moves` from `seed` under `options`
reproduces the position exactly (the test `full_moves_replay_from_the_seed_to_the_same_state`
checks this).

## Codes

Cards, piles and moves use the codes of `notation`: a card is rank then suit (`T` is ten),
a pile is a kind letter with a one-based index, a move is `<from>-<to>` with `x<n>` above
one card, the stock turn is `S`, and a removal names its places. The guide inside every
export explains them.

## Determinism

The same game gives the same bytes: field order is the contract order, piles follow the
engine's pile order, legal moves follow the engine's order, and there are no timestamps or
hash maps in the structure. Both formats end with one newline; TOML groups its scalar
fields before its tables, as TOML requires.

## In the game

The board command `x` (help group Game, P8-40) writes the export of the game being played into
`snapshots/` beside the database, as `<game>-<YYYYMMDD>-<HHMMSS>.json` in the time zone read at
startup (local time, or UTC when the system offset is unknown), or `.toml` when the format setting
says so. The name is never reused: an export that lands in the same second gets `-2`, `-3`, ...
before the extension (up to 100 attempts per second before failing with `NoFreeName`), and an
existing file is never touched; a file an export created and could not finish is removed. The status
line names the file it wrote, and a failure is announced in the same line while the log keeps the
cause. The board uses the two export settings (P8-40, rows of the Gameplay tab): the view (`player`,
the default, or `full`) and the format (`json`, the default, or `toml`). In the dev bridge
([dev-bridge.md](dev-bridge.md)), `snapshot`'s `json_path` and scripts default to `full`, while the
`export` command defaults to `player` and `json`.

## Caveats

- The seed is a decimal **string** (`"seed": "42"`), not a number: a `u64` seed can exceed
  TOML's signed 64-bit integers and JSON readers lose integer precision above 2^53, so an
  export must never fail or round on half of all seeds. Parse it back as an integer.
- `elapsed_seconds` is a parameter of the export function: a `Session` keeps no clock, so
  the caller (the board command of P8-40, or the dev bridge using its virtual clock) passes
  the measured time.
- `recycles_left` is absent for a stock with unlimited recycles (such as Klondike with
  unlimited passes) as well as in a game without a stock; `game` and the rules say which
  game it is.

## Golden files

`src/snapshot/tests/golden/<family>.json` and `.toml` pin the player export of a fresh
seed-42 deal for one variant of each family. Regenerate them with

```text
OXYSOL_UPDATE_GOLDEN=1 cargo test -p oxysol golden_files_match_the_player_export_of_each_family
```

(Windows PowerShell: `$env:OXYSOL_UPDATE_GOLDEN="1"; cargo test ...`). A normal test run
never writes files.
