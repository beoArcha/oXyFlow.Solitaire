**English (US)** · [Polski](../pl/rules/free_cell.md) · [Deutsch](../de/rules/free_cell.md) · [Français](../fr/rules/free_cell.md) · [Italiano](../it/rules/free_cell.md) · [Português (Brasil)](../pt-br/rules/free_cell.md) · [Українська](../uk/rules/free_cell.md) · [Nederlands](../nl/rules/free_cell.md) · [Español](../es/rules/free_cell.md) · [čeština](../cs/rules/free_cell.md) · [svenska](../sv/rules/free_cell.md) · [Türkçe](../tr/rules/free_cell.md) · [Bahasa Indonesia](../id/rules/free_cell.md) · [Română](../ro/rules/free_cell.md) · [简体中文](../zh/rules/free_cell.md) · [日本語](../ja/rules/free_cell.md)

# FreeCell

## Goal

Move all 52 cards to the four foundations. Each foundation is built up by suit, from ace to king.

## Layout

- All 52 cards are dealt face up into eight columns, so you can see every card.
- Four free cells hold one card each. There is no stock.
- Baker's Game deals the same way, but builds columns downward in the same suit instead of alternating colors: a 6 of hearts goes on a 7 of hearts only.
- Eight Off deals eight columns of six cards and eight free cells, with the first four cells filled at the start.
- Seahaven Towers deals ten columns of five cards and four free cells, with the two middle cells filled at the start.

## Moves

- Build columns downward in alternating colors (in Baker's Game, Eight Off and Seahaven Towers: in the same suit).
- Put a card in a free cell to get it out of the way, and take it out again when it fits.
- Foundations grow by suit from the ace. Cards cannot leave them.
- To move several cards at once you need free cells or, in FreeCell and Baker's Game, empty columns. In Eight Off and Seahaven Towers, empty columns do not raise the run limit.
- An empty column takes any card or run in FreeCell and Baker's Game, and only a king or a run starting with a king in Eight Off and Seahaven Towers.

## Controls

- **Left/Right/Up/Down** — Move the cursor. Up and Down also choose a card inside a column.
- **Enter / Space** — Pick up the cards under the cursor, then press again on a target pile to drop them.
- **Esc** — Cancel the cards you picked up, or leave the game.
- **+/-** — Change the run size: pick up more or fewer cards of a column.
- **a** — Send the cards under the cursor to the best target.
- **u / Ctrl+Z** — Take back the last move.
- **h** — Highlight a move you can make.
- **w** — Ask the solver whether the deal, and the game from here, can be won with every card known.

With the mouse: click a card, then click its target; double-click sends a card to its best target.

## Tips

- Plan ahead. Almost every FreeCell deal can be won; same-suit variants win fewer.
- Try not to fill all four free cells. They are your working space.
- An empty column is worth more than a free cell.
- Use u to take back a move that did not work out.

## Rule options

- **FreeCell free cells (FreeCell, Baker's Game)**
  - 3 — Three free cells hold one card each. There is no stock.
  - 2 — Two free cells hold one card each. There is no stock.
  - 1 — One free cell holds one card. There is no stock.
