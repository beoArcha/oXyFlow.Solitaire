# Accessibility

Every action works with the keyboard and almost every action with the mouse, and color is never the only sign of
anything. This page says what helps, where to find it, and what the game cannot do.

## Low vision

**Low vision** is one switch. The game offers it on the first start, and it is always in Settings, on the tabs Popular and
Display. It sets:

- the **High contrast** theme, with a contrast of at least 7:1 for all text in any theme you choose later,
- the largest cards that fit the window, with bold ranks and suits,
- a thick glow and larger marks for the chosen card and its targets,
- larger text, in the classic Windows console. In other terminals use their own zoom, usually <kbd>Ctrl</kbd>+<kbd>+</kbd>
  (on a Mac <kbd>Command</kbd>+<kbd>+</kbd>).

You can still change each of these. When you turn the switch off, your earlier settings come back.

## Color vision

- **Color vision** in Settings, Display has modes for protanopia, deuteranopia, tritanopia and monochrome. They replace the
  colors that carry a meaning with colors that stay apart.
- The **four-color deck** gives every suit a color of its own.

## Signs and words beside the colors

- Suits are signs (♠ ♥ ♦ ♣) beside the rank.
- The chosen item has a mark (`►`), and so have picked cards and the places they can go.
- The answer to “Can it be won?” has a sign as well: `√` yes, `×` no, `?` unknown.
- Two lines under the board say in words what is going on. `Now:` names the card under the cursor, for example
  `Now: Tableau 1: four of diamonds`. `Do:` lists the keys that do something at this moment.

## Keyboard and mouse

- `?` or <kbd>F1</kbd> opens the list of all keys. They are also on the page [Controls](controls.md).
- `v` lists every action, says which ones work now and why the others do not.
- With the mouse, click a card and then its target, or drag it. A double-click sends it to the best place.
- Nothing needs speed. The clock only counts, and `u` takes a move back.

## Less motion

**Reduced motion** in Settings, Display stops the animations. **Auto-finish** still plays the last moves of a won game
one by one. Any key stops it, and you can turn it off in Settings, Gameplay.

## What it cannot do

- **Screen readers:** we have not tested the game with any, so we cannot promise that it works. The `Now:` and `Do:` lines
  are plain text, but the board is a picture made of characters.
- **Speech and braille:** the game has no support of its own.
- **Your own keys:** the keys cannot be changed.
- **A small window:** the game needs 100 columns and 30 rows. Very large text may not leave that much room. In a smaller
  window, press `q` to quit.
- **Any sound level with the mouse:** the slider moves in steps of 5%. For a level in between, type the number in
  Settings, Sound.
- **Full contrast in 16 colors:** on light cards, only the black suits have full contrast, also in Low vision. The
  others are weakest on the face color Light gray. The game checks the RGB colors of your own theme, not the 16 named colors.

If something keeps you from playing, please [tell us](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
