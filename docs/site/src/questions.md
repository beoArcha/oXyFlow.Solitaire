# Questions

## Install, update and remove

### How do I install, update or remove the game?

The [download page](install.md) has the steps for Windows, Mac and Linux.

### Windows or macOS warns me about the file. Is it safe?

The warning appears because the file is not signed: a certificate costs money, and the game is free. To be sure that your
file is the one we published, compare it with the list of checksums on the [download page](install.md#good-to-know). The whole
[source code](https://github.com/beoArcha/oXyFlow.Solitaire) is public.

### Why is there no sound on Linux?

The version without installing has none. Install the `.deb` or `.rpm` package instead. There is also no sound over a remote
(SSH) connection.

### Does the game need the internet?

No. It never connects to anything, and there are no ads and no account.

## The window

### It says “Terminal too small”

The game needs 100 columns and 30 rows. Make the window larger, or make the text smaller with <kbd>Ctrl</kbd>+<kbd>-</kbd> (on
a Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### I see squares or question marks instead of card signs

Your font lacks these signs. In Settings, Screen, set **Symbols** to **ASCII**, or start the game with `oxysol --ascii`. It then
uses only plain letters and signs.

### The colors look wrong

In Settings, Screen, set **Color depth** to 256 or 16 colors. The game works with 16 colors as well. We have not
tested it in a terminal without any color.

### How do I change the language?

Click the flag in the top left corner of the main menu, or use Settings. The language changes at once.

## Deals {#deals}

### How do I play the same deal again, or send it to a friend?

Every deal has a number, the **seed**. Press `c` during a game to copy it. Your friend chooses **New game from seed** in the
main menu, picks the same game and types the number. The cards are then the same on every computer. If you have changed the
rules in Settings, your friend must change them in the same way.

To play one of your old deals again, choose **New game from seed** and then **Played seeds**, or find it in Statistics.

### What does “winnable” mean?

The game has found a way to win the deal, move by move. It knows every card, also the face-down ones, so a winnable deal can
still be hard for a player who does not see them.

### How do I get only winnable deals?

Press `w` in the list of games, or turn on **Winnable deals only** in Settings, Gameplay. During a game, `w` tells whether this
deal can be won, and whether you can still win from where you are.

### Why does it sometimes say “not decided”?

Some deals are too hard to check in a reasonable time. “Not decided” means that nobody knows, not that the deal is lost. La
Belle Lucie has no such check at all.

### Do hints cheat?

Not unless you ask for it. A hint (`h`) knows only what you can see. **Hint knowledge** in Settings, Gameplay lets it know
every card, or only the rules. The key `b` shows a winning move and always looks at the hidden cards.

## Your data

### Where are my games and settings? {#files}

In one folder on your computer:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Without installing, on every system:** the folder `data` beside the game

### How do I move my games to another computer?

Close the game on both computers, then copy the whole folder.

### How do I delete my statistics?

Choose **Clear history and statistics** in Settings, Gameplay. A game you have not finished stays.
