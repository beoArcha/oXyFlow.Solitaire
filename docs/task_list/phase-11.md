# Phase 11 (0.10) — Repairs after the release, and the seasons of one language

Goal: repair what the reviews of phase 10 and the players find after the stable 0.9 release, and give each of the sixteen languages its own season
(decisions T-113 and T-119). The cards of the repairs are written by O-273 at the end of phase 10; the cards of the seasons
and one small repair are below.

## Small repairs known before the release

### O-291 — The description of every game fits the menu

- **Owner:** Small
- **Priority:** P3. Found by O-276, moved to this phase by the owner on 2026-12-29.
- **Depends on:** O-276
- **Files:** `locales/*/menu.toml`, tests
- **Problem:** some descriptions under Choose a game are too long for a window of 100 columns. By their length: Monte Carlo Thirteens in every language but Japanese and
  Chinese (89 to 125 characters), and in several languages Canfield, La Belle Lucie, Wasp, Three Blind Mice, Golf and others.
- **Scope:** look first which ones are cut off on the screen, then shorten those; the full rules stay on the page How to play.
- **Acceptance:** a test shows that the description of every game is drawn whole at 100 × 30, in all sixteen languages.

## Seasons of one language

Moved here from phase 10 on 2026-12-29 (T-119). The steps **a** to **h** and the acceptance that all of them share are in `phase-10.md`, "Every season", and their
days and pictures were confirmed in O-233. The seasons do not wait for each other; Croissant Day (O-237) and Independence Day (O-238) come first. Until a season
is made, its pictures stay in the fonts and the game does not name it.

### O-237 — Season: Croissant Day

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 9 – 11 November
- **Pictures:** croissant, half a cloak, horseshoe
- **Scope:** steps a to h of "Every season"; Polish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** Saint Martin in Poznań, for charity and sweets.
- **Acceptance:** as in "Every season".

### O-238 — Season: Independence Day

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 1 – 5 July
- **Pictures:** flying saucer, alien, beam with a cow
- **Scope:** steps a to h of "Every season"; English: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** a joke without pathos: saucers, not flags. Nothing is taken from the film of that name.
- **Acceptance:** as in "Every season".

### O-245 — Season: Toreador

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 6 – 14 July
- **Pictures:** bull, red cape, fan
- **Scope:** steps a to h of "Every season"; Spanish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** a comic one: the bull wins, and nobody is hurt.
- **Acceptance:** as in "Every season".

### O-246 — Season: Tulips

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 19 – 30 April
- **Pictures:** tulip, windmill, clog
- **Scope:** steps a to h of "Every season"; Dutch: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-247 — Season: Ratatouille

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 15 – 31 July
- **Pictures:** aubergine, tomato, pot
- **Scope:** steps a to h of "Every season"; French: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** the dish; no rat as a cook.
- **Acceptance:** as in "Every season".

### O-248 — Season: Sunflowers

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 17 – 31 August
- **Pictures:** sunflower, bee, seed
- **Scope:** steps a to h of "Every season"; Ukrainian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-249 — Season: Cinnamon Bun Day

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 1 – 4 October
- **Pictures:** cinnamon bun, coffee cup
- **Scope:** steps a to h of "Every season"; Swedish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-250 — Season: Oktoberfest

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 19 September – 3 October
- **Pictures:** pretzel, mug, gingerbread heart
- **Scope:** steps a to h of "Every season"; German: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-251 — Season: Mărțișor

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 1 – 8 March
- **Pictures:** red and white cord, snowdrop
- **Scope:** steps a to h of "Every season"; Romanian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-252 — Season: Night of the Witches

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 28 – 30 April
- **Pictures:** witch on a broom, cauldron
- **Scope:** steps a to h of "Every season"; Czech: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-253 — Season: Mid-Autumn

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 15 – 30 September
- **Pictures:** moon cake, full moon, jade rabbit
- **Scope:** steps a to h of "Every season"; Chinese: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-254 — Season: Festa Junina

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 10 – 18 June
- **Pictures:** bunting, straw hat, maize
- **Scope:** steps a to h of "Every season"; Portuguese (Brazil): 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-255 — Season: Ferragosto

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 10 – 16 August
- **Pictures:** ice cream, umbrella, watermelon
- **Scope:** steps a to h of "Every season"; Italian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-256 — Season: Kites

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 20 – 24 April
- **Pictures:** kite, bow of its tail
- **Scope:** steps a to h of "Every season"; Turkish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-257 — Season: Batik Day

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 1 – 3 October
- **Pictures:** two batik patterns
- **Scope:** steps a to h of "Every season"; Indonesian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-258 — Season: Tanabata

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232
- **Files:** `assets/{audio,themes,cards}/**`, `crates/{audio,mst,tui}/src/**`, `locales/**`, `site/**`, `docs/tech/architecture/**`, tests
- **Days:** 5 – 8 July
- **Pictures:** bamboo with wishes, star
- **Scope:** steps a to h of "Every season"; Japanese: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".
