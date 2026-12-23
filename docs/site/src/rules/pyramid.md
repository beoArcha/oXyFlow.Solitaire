**English (US)** · [Polski](../pl/rules/pyramid.md) · [Deutsch](../de/rules/pyramid.md) · [Français](../fr/rules/pyramid.md) · [Italiano](../it/rules/pyramid.md) · [Português (Brasil)](../pt-br/rules/pyramid.md) · [Українська](../uk/rules/pyramid.md) · [Nederlands](../nl/rules/pyramid.md) · [Español](../es/rules/pyramid.md) · [čeština](../cs/rules/pyramid.md) · [svenska](../sv/rules/pyramid.md) · [Türkçe](../tr/rules/pyramid.md) · [Bahasa Indonesia](../id/rules/pyramid.md) · [Română](../ro/rules/pyramid.md) · [简体中文](../zh/rules/pyramid.md) · [日本語](../ja/rules/pyramid.md)

# Pyramid

## Goal

Remove cards by pairing two cards whose values add up to 13. A king is worth 13 on its own.

## Layout

- 28 cards form a pyramid of seven rows. A card is free only when both cards covering it are gone.
- The other 24 cards form the stock. Cards drawn from it go to the waste.
- Values: ace 1, jack 11, queen 12, king 13, every other card its number.
- Relaxed allows 3 passes through the stock and is won when the pyramid is empty. Classic allows 1 pass and is won when all 52 cards are removed.

## Moves

- Free cards are the uncovered cards of the pyramid, the top card of the stock and the top card of the waste.
- Pick a free card, then a second free card so that their values add up to 13. Both cards are removed.
- A free king is removed on its own: just pick it.
- When no pair is left, draw from the stock.

## Controls

- **Left/Right/Up/Down** — Move the cursor. Up and Down also choose a card inside a column.
- **Enter / Space** — Pick a free card, then pick a second free card to remove the pair.
- **Esc** — Cancel the cards you picked up, or leave the game.
- **s** — Draw a card from the stock.
- **a** — Send the cards under the cursor to the best target.
- **e** — Send the top card of the waste to its best target from anywhere, without moving the cursor.
- **u / Ctrl+Z** — Take back the last move.
- **h** — Highlight a move you can make.
- **w** — Ask the solver whether the deal, and the game from here, can be won with every card known.

With the mouse: click a card, then click its target; double-click sends a card to its best target; click the stock to draw.

## Tips

- Clear the lower rows first, so that more cards of the pyramid become free.
- Before you remove a card, check that its partner is not needed for another pair.
- Press h to see a pair or a draw that is available.
