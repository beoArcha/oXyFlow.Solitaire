**English (US)** · [Polski](../pl/rules/klondike.md) · [Deutsch](../de/rules/klondike.md) · [Français](../fr/rules/klondike.md) · [Italiano](../it/rules/klondike.md) · [Português (Brasil)](../pt-br/rules/klondike.md) · [Українська](../uk/rules/klondike.md) · [Nederlands](../nl/rules/klondike.md) · [Español](../es/rules/klondike.md) · [čeština](../cs/rules/klondike.md) · [svenska](../sv/rules/klondike.md) · [Türkçe](../tr/rules/klondike.md) · [Bahasa Indonesia](../id/rules/klondike.md) · [Română](../ro/rules/klondike.md) · [简体中文](../zh/rules/klondike.md) · [日本語](../ja/rules/klondike.md)

# Klondike

## Goal

Move all 52 cards to the four foundations. Each foundation is built up by suit, from ace to king.

## Layout

- Seven columns hold 1 to 7 cards. Only the top card of each column is face up.
- The other 24 cards form the stock. Cards drawn from it go to the waste.
- Draw 1 turns one card at a time. Draw 3 turns three cards, and only the top card of the waste can be played.

## Moves

- Build columns downward in alternating colors, for example a red 6 on a black 7.
- A run of face-up cards in order moves together. Only a king, or a run that starts with a king, can go to an empty column.
- An ace starts a foundation. After it comes the next card of the same suit.
- A face-down card turns over as soon as it is uncovered.
- When the stock is empty, the waste turns back into the stock. This can be repeated without limit.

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

- Uncover the face-down cards first. They hide the cards you need.
- Move aces and twos to the foundations early, but keep cards that still help to build columns.
- Empty a column only when you have a king ready to move into it.
- Stuck? Press h for a hint, or u to take a move back.

## Rule options

- **Klondike stock passes**
  - 3 — When the stock is empty, the waste turns back into the stock, allowing 3 passes through the stock in total.
  - 1 — Only 1 pass through the stock is allowed: when the stock runs out, the waste does not turn back into the stock.
- **Klondike empty column**
  - Any card — A run of face-up cards in order moves together. Any card or run can go to an empty column.
