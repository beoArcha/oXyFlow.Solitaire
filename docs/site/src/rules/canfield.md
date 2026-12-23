**English (US)** · [Polski](../pl/rules/canfield.md) · [Deutsch](../de/rules/canfield.md) · [Français](../fr/rules/canfield.md) · [Italiano](../it/rules/canfield.md) · [Português (Brasil)](../pt-br/rules/canfield.md) · [Українська](../uk/rules/canfield.md) · [Nederlands](../nl/rules/canfield.md) · [Español](../es/rules/canfield.md) · [čeština](../cs/rules/canfield.md) · [svenska](../sv/rules/canfield.md) · [Türkçe](../tr/rules/canfield.md) · [Bahasa Indonesia](../id/rules/canfield.md) · [Română](../ro/rules/canfield.md) · [简体中文](../zh/rules/canfield.md) · [日本語](../ja/rules/canfield.md)

# Canfield

## Goal

Move all 52 cards to the four foundations. Each foundation builds up by suit from the deal's base rank, wrapping from king to ace.

## Layout

- Thirteen cards form the reserve, face up; only its top card can be played. The next card starts the first foundation and sets the base rank for all four.
- Four face-up cards start the four columns. The other 34 cards form the stock, which turns onto the waste.
- Empty foundations show the base rank of the deal, and the reserve shows how many cards it still holds.

## Moves

- Build columns downward in alternating colors, wrapping round the corner: a king may go on an ace.
- Only a whole column moves as one unit onto another column.
- Foundations build up by suit from the base rank, wrapping from king to ace, until each holds 13 cards. Cards do not leave foundations.
- An empty column is filled at once with the top card of the reserve. Once the reserve is empty, the top waste card or a column may fill it.
- The stock turns three cards to the waste, and only the top waste card can be played. When the stock runs out, the waste turns back without limit.

## Controls

- **Left/Right/Up/Down** — Move the cursor. Up and Down also choose a card inside a column.
- **Enter / Space** — Pick up the cards under the cursor, then press again on a target pile to drop them.
- **Esc** — Cancel the cards you picked up, or leave the game.
- **s** — Draw a card from the stock.
- **+/-** — Change the run size: pick up more or fewer cards of a column.
- **a** — Send the cards under the cursor to the best target.
- **e** — Send the top card of the waste to its best target from anywhere, without moving the cursor.
- **u / Ctrl+Z** — Take back the last move.
- **h** — Highlight a move you can make.
- **w** — Ask the solver whether the deal, and the game from here, can be won with every card known.

With the mouse: click a card, then click its target; double-click sends a card to its best target; click the stock to draw.

## Tips

- Empty the reserve first: every column you clear pulls a reserve card into play.
- Watch the base rank closely; cards just below it are the last to go onto foundations.
- Stuck? Press h for a hint, or u to take a move back.

## Rule options

- **Canfield stock draw**
  - Draw 1 — The stock turns one card at a time to the waste. When the stock runs out, the waste turns back without limit.
- **Canfield column moves**
  - Part of a column — Any ordered run from the top of a column may move onto another column.
