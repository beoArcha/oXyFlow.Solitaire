# Accessibility

oXySol works completely with the keyboard or the mouse, and never uses color alone to carry information: focus,
selection, results and achievements always have a sign or words as well. This page says what the game offers and
where to find it.

- [Keyboard, mouse and quitting](#keyboard-mouse-and-quitting)
- [Focus and the two lines under the board](#focus-and-the-two-lines-under-the-board)
- [Signs beside the colors](#signs-beside-the-colors)
- [Achievements without color](#achievements-without-color)
- [Color vision](#color-vision)
- [Low-vision mode](#low-vision-mode)

## Keyboard, mouse and quitting

- Every action has a key and a mouse action. Screen footers and shortcut buttons like New game or Close show their
  key, and `?` (or F1) opens the help with every key.
- On the board, click a card to pick it up and click a target to drop it; double-click for a quick move, drag a card
  onto its target, right-click to put it back, and click the stock to turn it. Lists scroll with the mouse wheel and
  their scroll bar can be dragged.
- `q` asks "Quit oXySol?" on every screen, with No chosen first. While a text field has the focus, such as the game
  search, `q` types the letter instead. Ctrl+C asks too; a second Ctrl+C quits.

## Focus and the two lines under the board

- The focused item is marked by a symbol (`►`, or `>` in ASCII). In windows, the active tab is shown in brackets (or
  `◄ ►` / `< >` when Help is docked), bold and underlined, and the focused button is framed by `► ◄` (`> <` in ASCII) in
  reverse video, so the two never look alike.
- Two lines under the board say in words what is going on:
  - `Now:` says where the cursor is and what it points at, for example `Now: Tableau 1: four of diamonds`. While you
    carry cards it names them, where they came from and how many targets they have.
  - `Do:` lists the keys that do something here and now, for example `s: turn stock | h: hint`. A key that cannot
    do anything at the moment is left out.
- The possible moves panel (`v`) lists the game's actions with their keys, marks the ones that work now with `•` (`o` in
  ASCII) and the others with `×` (`x` in ASCII), and gives the reason when an action is not possible (when vertical space
  allows, or in the possible moves window). The guide panel (`g`) marks the keys that work now with `•` (`o` in ASCII) in
  the same way.

## Signs beside the colors

- Suits are signs (♠ ♥ ♦ ♣) beside the rank; picked cards and targets have their own marks. If your terminal
  shows squares instead, see [Card font](card-font.md).
- Messages under the board start with `✓` for something done and `✗` for something refused, for example
  `✓ Game restarted.` or `✗ These cards have nowhere to go.`
- Winnability results carry a sign as well as a color: `✓` winnable, `✗` not winnable, `?` unknown (`+`, `x` and `?`
  in ASCII), both for the answer of `w` during a game and in the game history in Statistics.

## Achievements without color

- The Achievements screen (main menu) shows every achievement in a row: a sign, its name, its condition and the date
  it was earned. Above the list, a line says how many are earned, for example `0 of 5 earned`.
- An earned achievement shows its icon (for example `☺`, or `:)` in ASCII) and its date. One not yet earned shows `·`
  (`-` in ASCII) and the words `Not yet`. The colors differ too, but the sign and the words carry the same meaning
  without them.
- Keys: Up and Down move through the list, Page Up, Page Down, Home and End jump, Tab moves to the Back button, and
  Esc goes back to the main menu. With the mouse: the wheel scrolls, a click selects a row, the scroll bar can be
  dragged, and Back is a button.
- When you earn an achievement, a notice with its icon and the words `Achievement:` and its name appears for a few
  seconds at the right end of the `Now:` line on the board, or at the right end of the bottom line in the main menu.

## Color vision

- **Color vision** (Settings, Screen): Normal, Protanopia, Deuteranopia, Tritanopia or Monochrome. Each mode
  replaces the colors that carry meaning (focus, target, hint, success, error) with colors that stay distinct for that
  kind of vision; tests simulate each one.
- **Four-color deck**: black spades, red hearts, blue diamonds and green clubs, in every mode and card size.

## Low-vision mode

**Low vision** is a single switch that configures a readable visual preset while leaving every individual option adjustable afterwards:

- **First start:** on the first launch (or with a settings file from an earlier version), an inline banner on the main menu offers to turn Low vision on (`Yes` / `Not now`). Either choice saves so the banner does not appear again.
- **Settings:** **Low vision** sits in **Screen** and in **Popular**.

### What turning it on sets

- **7:1 contrast:** switches the theme to **High contrast**, raises every text pair of any chosen theme to at least a 7:1 contrast ratio, and replaces muted text (`TextMuted`) with full-contrast text (`Text`).
- **Largest fitting card size:** sets **Card size** to **Auto** (up to 13×11 when the window allows).
- **Thick aura:** sets **Aura size** to **Thick** (two cells around focused, carried, and target cards) and draws halos in bold.
- **Bold cards and larger marks:** draws rank and suit labels, suit art, and focus/target borders in bold, doubles the focus marker (`►►` / `>>`) where space allows, puts target `+` marks in all four corners of target cards, and widens empty target slot markers (`+++`), without dimming covered cards.
- **Wider fan steps:** widens tableau, fanned waste, and pyramid steps when room permits, while still compressing and falling back to a smaller card size if needed so the last card of every column stays fully visible.
- **Larger font size:** in a classic Windows console opened by the game, raises **Font size** to at least 24 px (if smaller or at Console default). In Windows Terminal and other terminals, use the terminal's own zoom shortcut (`Ctrl+=` / `Ctrl+-`, `Ctrl+Shift+=` / `Ctrl+-`, or `Cmd+=` / `Cmd+-`).

### Adjusting and turning off

While **Low vision** is on, you can freely change the theme, card size, aura size, or font size. Turning **Low vision** off restores the exact values of those settings from before it was turned on.
