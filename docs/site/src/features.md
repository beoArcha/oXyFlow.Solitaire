**English** · [Polski](pl/features.md) · [Deutsch](de/features.md) · [Español](es/features.md) · [Français](fr/features.md) · [Italiano](it/features.md) · [Nederlands](nl/features.md) · [Português (Brasil)](pt-br/features.md) · [Українська](uk/features.md)

# Features

## Games

Twenty-three games in ten families, one program, one set of keys:

- **Klondike**: draw 1 or draw 3.
- **Spider**: 1, 2 or 4 suits.
- **FreeCell family**: FreeCell, Baker's Game, Eight Off and Seahaven Towers.
- **Pyramid**: Relaxed or Classic.
- **Yukon family**: Yukon, Russian Solitaire, Alaska, Moosehide and Australian Patience.
- **Scorpion family**: Scorpion, Wasp and Three Blind Mice.
- **Golf**: clear seven columns onto the waste, one rank up or down at a time.
- **TriPeaks**: clear three peaks onto the waste, one rank up or down at a time.
- **Canfield**: build four foundations up from a base rank; a reserve of 13 cards fills empty columns.
- **La Belle Lucie**: build eighteen face-up fans down in suit, with two redeals.

The game menu lists the games under family headings that fold and unfold, stars the popular ones, keeps your
favorites in their own list and finds a game as you type its name. The rules of every game are in the help window
(`i`, "How to play"), and in more detail in the
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (English).

### Rule options

Ten rows in Settings, Gameplay change the rules of the next game: Klondike stock passes (Unlimited, 3 or 1) and
Klondike empty column (King only or Any card), the Spider deal rule (columns filled first, or even with an empty
column), FreeCell free cells (1 to 4, for FreeCell and Baker's Game), Golf King and Ace, Golf on a King, TriPeaks
King and Ace, Canfield stock draw, Canfield column moves and La Belle Lucie merci. A changed rule is shown on the
board. The winnable search and the winnable check work with every rule option; the curated deals are rated for the
default rules.

## Deals: seeds, winnable deals and difficulty

Every deal has a **seed**. Copy it with `c` to replay or share the deal.

- **Winnable deals only.** A new game can wait for a deal that the built-in solver has proven winnable. The solver
  knows every card, so "winnable" means the deal can be won, not that it is easy. Switch it with `w` in the game menu or
  in Settings, Gameplay. The game menu marks every game that has no such search.
- **Is it winnable?** During a game, `w` asks the solver two questions at once and shows both answers on the board:
  whether this deal can be won (`This deal:`) and whether it can still be won from where you are (`From here:`). Each
  answer is winnable, not winnable or unknown, with a sign as well as a color. A win also gets one of five levels, from very
  easy to very hard, and the length of the win that was found; there may be a shorter one. The level of the deal is
  that of the whole game, the level from here that of the rest of it. Rules with too few winnable deals are not rated.
- **New game from seed.** Choose the game first, then where the seed comes from: type one, pick one of the deals you
  have already played (newest first, with the result and the time), let the game choose a random one of them, or take
  one of the **curated deals**.
- **Five difficulty levels.** Every game except La Belle Lucie offers three curated deals for each level, from
  very easy to very hard. All of them are proven winnable. The levels come from measurements: how much work the solver
  needed, how long the winning line is, and whether following the hints alone wins the deal.

Winnable deals, the winnable check and the curated deals work in every game except La Belle Lucie.

## Help while you play

- **Guide panel** (`g`): the game facts, the goal, the keys (marking those that work now) and the mouse gestures. At 130 columns
  or more it sits beside the board, with a **New game** button at the top; on narrower terminals it opens in a window.
- **Possible moves panel** (`v`): the game's actions with their keys, marked when they work now, and the reason when they do
  not (when vertical space allows, or in its window). The stock action is "Turn stock" here, in the guide and in the `Do:` line under the board.
- **Hints** (`h`): the game marks a move on the board and names it. By default hints use only what the player can see;
  the **Hint knowledge** setting can allow full knowledge. **Best move (hidden cards)** (`b`) is the winning move the
  solver finds: it looks at hidden cards and counts as a hint.
- **Quick moves**: `a` sends the cards under the cursor to their best target, `e` does the same for the top card of the
  waste from anywhere on the board, and a double-click works like `a`. Quick moves can be switched off in Settings or in
  the quick options (`o`) if you prefer to place every card yourself.
- **Waste key (`e`)**: Automatic (the best target, as above), Semi-automatic (onto the pile under the cursor, if it
  takes the card) or Off. It is set in Settings, Gameplay and in the quick options.
- **Auto-finish**: once the win is certain, the remaining moves are played for you. It can be switched off; `f` then
  finishes the game once the win is certain.
- **No moves left**: when a game has no legal move, a window offers undo, restart and a new game. It can be switched
  off in Settings, Gameplay and in the quick options; the board then says that the game can no longer be won and names
  those keys, and a hint (`h`) opens the window.
- **Undo and redo** (`u`, `r`), with an option to play without undo.
- **Export the game** (`x`): saves the game you are playing as a file that a person or an AI can read, in the
  `snapshots` folder beside the saved game. The line under the board names the file. Settings, Gameplay has two choices
  for it. The view is Player, only what you can see at the table, or Full, with the face-down cards, the stock in order,
  the seed and every move. The format is JSON or TOML, with the same data.

## Keyboard and mouse

Every action works with the keyboard and with the mouse. Click a card to pick it up and click a target to drop it,
double-click for a quick move, drag a card onto its target, right-click to put it back. Screen footers and shortcut buttons such as
New game or Close show their key, and the active tab of a window never looks like the focused button. The help window (`?`) lists every
key; it can also stay docked at the side of the screen (`d`). `q` asks whether to quit, on every screen.

## Settings

Settings has five tabs:

- **Popular** opens first and gathers the settings changed most often: language, theme, low vision, card size, face
  style, sound, music and auto-finish.
- **Cards** holds everything about the cards: face and back styles, the face color, the four-color deck, the back color,
  card size, the table, the aura and target marks.
- **Screen** holds everything about the window: language, low vision, theme, color vision, interface size, reduced motion,
  symbols, color depth, full screen and window size, the oXySol font, the font and its size, and the process priority.
- **Sound** holds the timbre, the overall sound, a switch and a level each for music, game, win and menu effects,
  the music genres, where it plays, whether music fades on a win, and the win celebrations. The timbre changes how every effect and every piece
  sounds; the genres choose which pieces play. The button at the end of a row plays a sample of it and stops it again;
  `p` does the same for the chosen row.
- **Gameplay** holds the aids: the guide and moves panels, auto-finish, quick move, the waste key, the no moves window,
  hint knowledge, stock memory, winnable deals only, the view and the format of the exported game, the ten
  [rule options](#rule-options) and clearing the history and statistics.

A preview beside the list shows a change before you keep it on Popular, Cards and Screen. The list stays in place
while you change a value. Sound and Gameplay have no
preview and center their list.

## Cards and table

- **Nine face styles**: International, French, German, Italian, Spanish, Portuguese, Swiss, Hungarian and Russian, each
  with its own suit signs or court labels.
- **Two back styles** (Lattice and Ornament) and the **back color** from the theme, Monokai or Dracula.
- **Face color**: the theme's own, white, ivory, light gray or dark.
- **Table color**: the theme's color, green felt, blue, red, gray, brown or black. **Table texture**: plain, felt or lined.
- **Card size**: make the cards bigger with `]` and smaller with `[`; `0` goes back to the automatic size that fits
  the window. Long columns close up so their last card always stays fully visible, and the cards only get smaller when
  closing up is not enough.

## Themes and accessibility

Seven themes: **Dark** and **Light** for everyday play, **High contrast** for low vision, **Monokai**,
**Dracula**, **Nord** and **Gruvbox**.
Each one is shown here on the same position.

![The Dark theme](img/en/theme-dark.svg)

![The Light theme](img/en/theme-light.svg)

![The High contrast theme](img/en/theme-high-contrast.svg)

![The Monokai theme](img/en/theme-monokai.svg)

![The Dracula theme](img/en/theme-dracula.svg)

![The Nord theme](img/en/theme-nord.svg)

![The Gruvbox theme](img/en/theme-gruvbox.svg)

- **Low vision.** One switch, offered on the first start and in Settings: text contrast of at least 7:1 in any theme,
  the largest cards that fit, a thick aura, bold rank and suit, larger focus and target marks, and in the classic
  Windows console a larger font. Every part stays adjustable, and turning the mode off restores your earlier settings.
- **Color vision.** Modes for protanopia, deuteranopia, tritanopia and monochrome change the colors so that the things
  you must tell apart stay apart. The **four-color deck** gives every suit its own color: black spades, red hearts,
  blue diamonds and green clubs.
- **Color is never the only signal.** Suits are signs (♠ ♥ ♦ ♣) beside the rank, the focused item is marked with a
  symbol, picked cards and targets have their own marks, winnability results carry √, × or ?, and two lines under the
  board say in words where the cursor is (`Now:`) and what you can do there (`Do:`). The
  [accessibility page](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) of the wiki
  has the details.

## Statistics

The statistics screen shows results for each game (wins, streaks, best time and fewest moves) and a history of every
deal, newest first and in your local time. From the history you can play a seed again, copy it, or let the solver
check whether a deal was winnable.

## Achievements

There are 23 achievements to earn: the first game, win and restart, every variant of a family won, every variant started,
wins in a row and in total, and a win without hints or undo. When you earn one, a notice with its icon and name appears
for a few seconds at the bottom of the screen, and the latest one is shown in the top right corner of the main menu and the
board when there is room. The Achievements screen in the
main menu lists them all with their condition and the date each was earned; one not yet earned shows `·` and
"Not yet", so the difference does not depend on color.

## Windows console

On Windows, a game started by a double-click, or with `oxysol -n`, owns its console window. It opens full screen by
default, and in a window you can choose its size in Settings: 130 × 40, 195 × 60 or 260 × 80. A game started in a
console that is already open leaves that console as it is. In the classic Windows console, Ctrl+Plus, Ctrl+Minus and
Ctrl+0 change the console font size; other terminals zoom with their own keys.

## Languages

The game is available in nine languages: English, Polish, German, Spanish, French, Italian, Dutch, Brazilian Portuguese
and Ukrainian. Pick one with the flag selector in the top-left corner of the main menu, or in Settings; it applies at
once. This website is available in the same nine languages.

## What it is not yet

oXySol is a pre-release. Expect rough edges, and tell us about them in the
[issue tracker](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
