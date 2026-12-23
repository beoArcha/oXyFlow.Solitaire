**English (US)** · [Polski](../pl/rules/spider.md) · [Deutsch](../de/rules/spider.md) · [Français](../fr/rules/spider.md) · [Italiano](../it/rules/spider.md) · [Português (Brasil)](../pt-br/rules/spider.md) · [Українська](../uk/rules/spider.md) · [Nederlands](../nl/rules/spider.md) · [Español](../es/rules/spider.md) · [čeština](../cs/rules/spider.md) · [svenska](../sv/rules/spider.md) · [Türkçe](../tr/rules/spider.md) · [Bahasa Indonesia](../id/rules/spider.md) · [Română](../ro/rules/spider.md) · [简体中文](../zh/rules/spider.md) · [日本語](../ja/rules/spider.md)

# Spider

## Goal

Build eight complete runs of one suit, from king down to ace. Each finished run leaves the columns for a foundation.

## Layout

- Ten columns hold 5 or 6 cards each. Only the top card of each column is face up.
- The other 50 cards form the stock.
- Spider uses 104 cards in 1, 2 or 4 suits. Fewer suits make the game easier.

## Moves

- Build columns downward by rank in any suit, for example a 6 of hearts on a 7 of spades.
- Only a run of one suit in descending order can move as a group.
- An empty column takes any card or run.
- A complete run from king to ace is removed from the column by itself.
- The stock deals one card onto each column. It cannot be used while a column is empty.

## Controls

- **Left/Right/Up/Down** — Move the cursor. Up and Down also choose a card inside a column.
- **Enter / Space** — Pick up the cards under the cursor, then press again on a target pile to drop them.
- **Esc** — Cancel the cards you picked up, or leave the game.
- **s** — Deal a new row from the stock.
- **+/-** — Change the run size: pick up more or fewer cards of a column.
- **a** — Send the cards under the cursor to the best target.
- **u / Ctrl+Z** — Take back the last move.
- **h** — Highlight a move you can make.
- **w** — Ask the solver whether the deal, and the game from here, can be won with every card known.

With the mouse: click a card, then click its target; double-click sends a card to its best target; click the stock to draw.

## Tips

- Keep runs in one suit when you can. A mixed run cannot move as a group.
- Empty a column early. It is the most useful tool in Spider.
- Fill every empty column before you deal from the stock with s.
- Look for other moves before you deal. A deal covers every column.

## Rule options

- **Spider deal rule**
  - Even with an empty column — The stock deals one card onto each column, even while a column is empty.
