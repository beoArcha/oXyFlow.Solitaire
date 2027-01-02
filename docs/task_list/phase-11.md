# Phase 11 (0.10) — Repairs after the release, and most of the seasons

Goal: finish the seasons, repair what the reviews of phase 10 and the players find after the stable 0.9 release, make the game faster and clean up the code
(decisions T-113, T-119, T-128 and T-129). The release is planned for about the beginning of February 2027. The cards of the repairs are written by O-273 at the end of
phase 10; the cards of the seasons, of the MCP server, of the credits window, of the music sheets and one small repair are below.

## Contents

- [The days of a season](#the-days-of-a-season)
- [The MCP server](#the-mcp-server)
- [Credits](#credits)
- [The music sheets](#the-music-sheets)
- [Small repairs known before the release](#small-repairs-known-before-the-release)
- [The seasons, by their first day](#the-seasons-by-their-first-day)

## The days of a season

### P11-01 — The player sets the days of a season

- **Owner:** Large
- **Priority:** P1. Owner request 2026-12-31. First card of the phase.
- **Depends on:** O-230
- **Decision:** T-128
- **Files:** `crates/tui/src/settings/{seasons.rs,seasons/**}`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/**`, a new TOML file of the default days under `assets/`,
  `locales/**`, `src/storage/**`, `docs/tech/architecture/{tui,ui-inventory}.md`, `docs/tech/ui-test-plan.md`, tests
- **Problem:** the first and the last day of a season are written in the code and are the same every year. A player cannot make a season longer or shorter, and a feast that moves,
  such as Easter, falls outside its season in some years.
- **Scope:**
  - **The days are data.** The default days of every season stand in one TOML file, checked when the game is built. A season has either fixed days, or a feast that moves and a length.
  - **Feasts that move:** Easter is computed, and Carnival from it (Shrove Tuesday is 47 days before Easter Sunday). Lunar New Year and Mid-Autumn come from a table with their
    dates for many years; the card names the source of the table and says what happens after its last year.
  - **The player's days:** on the Seasons tab a player chooses any first and last day for each season, also over the new year. 1, 2 and 4 weeks are quick choices for the length. One action brings
    the default days back. The days are saved with the settings.
  - **A calendar widget** shows a month, the days of the season and the day of the feast. It works by keyboard and by mouse, in every glyph set, and marks the days and the feast by a sign, not
    only by a color. Dates and names of days and months follow the language.
- **Pull requests (estimate):** **a** the TOML file, the computed feasts and the table; **b** the player's days in the settings and the save; **c** the calendar widget; **d** texts, documents and pictures.
- **Acceptance:** tests over the new year and over 29 February, for Easter on its earliest and latest day, and for every year of the table; a season set by hand keeps its days after a restart; an
  older save keeps its seasons as they were; the whole tab is usable with the keyboard alone and with the mouse alone at 100 × 30.

## The MCP server

`oxysol-mcp` lets an agent play and see the game. These cards follow O-294 of phase 10, in the order P11-02, P11-03, P11-05, beside the seasons. P11-04 moved to phase 10. The server depends on no package of the
project and knows no game types; that stays so.

### P11-02 — The MCP server: SVG and scale of a screenshot

- **Owner:** Small
- **Priority:** P3. Owner request 2026-12-31.
- **Depends on:** O-294
- **Files:** `dev/mcp-server/**`, `dev/snapshot/**`, `crates/tui/src/headless/**` and `src/**` where the bridge writes the files, `docs/tech/architecture/dev-bridge.md`, tests
- **Problem:** `capture_screenshot` gives a PNG at scale 1 only. The bridge already writes an SVG (`svg_path`) and takes a `scale` from 1 to 4 for the PNG.
- **Scope,** after a review of the SVG output:
  - **PNG** stays the default and gets `scale` from 1 to 4. A PNG at scale 4 took about 4.7 s in a debug build, so the description of the tool says that a large one is slow.
  - **SVG** is an option, `format: "svg"`. It comes back as an MCP resource or a text block, with the path of the file. It is not sent as an image block, because many clients do not show an SVG there.
  - **Letters in Japanese and Chinese:** a PNG shows empty boxes for them, because it knows only the font `oXySol Mono` (`dev/snapshot/src/raster.rs`). They are repaired here. If that needs a font whose
    size matters, the owner decides.
  - **An SVG outside the game:** the file only names the font `oXySol Mono` and does not contain it, so a viewer without it draws another one. Bold and underlined text also looks different from the PNG. The
    card makes both pictures agree or writes the difference down in `dev-bridge.md`.
  - **Two small faults:** a folder given as a path is answered with an unclear system error; and at scale 4 the entry of the SVG in `images` still says 1080 × 760, the size without the scale. The
    second one is corrected or explained.
- **Acceptance:** both formats work through the server; a wrong `scale`, and a `scale` with SVG, give a clear error, and so does a folder as a path; a PNG in Japanese and in Chinese shows its
  letters, unless the owner decides otherwise; tests cover it; `dev-bridge.md` and the README of the server are up to date.

### P11-03 — The dev bridge and the MCP server: what the game plays

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-31.
- **Depends on:** O-294 (`sound` in `new_game`)
- **Files:** `crates/audio/src/**`, `crates/tui/src/{audio.rs,audio/**,headless/**}`, `src/**` where the bridge answers, `dev/mcp-server/**`, `docs/tech/architecture/{audio,dev-bridge}.md`, tests
- **Problem:** the bridge says nothing about sound, so an agent cannot tell whether a move, the menu or a win sounds as it should.
- **Scope:** information only, no WAV and no audio data. The piece of a win and its timeline are O-299 (`phase-10.md`).
  - **What is reported:** effects and pieces that start, stop or change, with id, kind, title and tags; for a piece also its position and length; the volume; and the reason when nothing plays: sound
    off, muted, volume zero, or no piece for the tags.
  - **Where:** in the bridge answer of a step and in the `step` of the server, and as a state that can be asked for at any time.
- **Known gaps:** the sound of a headless session is `SimulatedAudio`. It knows the pieces with id, title, tags and length, and the piece asked for by its id, with position, speed and end, on the
  virtual clock. It ignores effects and other cues, the settings with the volumes, and the stop of a channel, and a piece has no kind there. So the music of a game, of the menu and of a win, which the
  real output chooses by tags, does not play in it. That choice lives in `oxysol-audio`,
  and `oxysol-tui` may not depend on it. The card first decides where the choice can be made for both, so that the simulation reports what the real output would play.
- **Acceptance:** a script that plays a move, opens the menu and wins a game shows the expected sounds in their order, twice with the same result.

### P11-05 — The MCP server: what was missing in use

- **Owner:** Medium
- **Priority:** P3. Owner request 2026-12-31. From a trial of the server by an agent.
- **Depends on:** O-294
- **Files:** `dev/mcp-server/**`, `crates/tui/src/headless/**`, `crates/tui/src/screens/settings/**`, `src/**` where the bridge answers, `docs/tech/architecture/dev-bridge.md`, tests
- **Scope:** each point is confirmed in the code first. A point that already works is struck out here, with one line that says so.
  - ~~The names a game accepts~~: done in O-297 (`phase-10.md`).
  - **No Cargo build when nothing changed**, only if the start is slow because of it. The README of the server names about 0.9 s for such a build; measure again first.
  - **Errors of a batch** that name the wrong field, the id and the position in the batch, with the valid ids. Today a failed action gives its position in `failed_action_index`, and an unknown
    target is answered with the targets of the frame; check the other cases.
  - **Targets `.next` and `.previous`** for the rows of the settings, or a clear error for a row that has none. Today only the row with the focus has them; `dev-bridge.md` names `theme.next` without saying so.
  - **The mouse actions that the trial did not use:** drag, scroll, double click, right click, down and up, modifiers. The tool describes all of them; a check shows whether they work.
- **Pull requests:** one for each point that is left, when they do not belong together.
- **Acceptance:** every point is either done with a test or struck out with its reason.

## Credits

### P11-06 — The credits window

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-31.
- **Depends on:** O-295
- **Files:** `crates/tui/{Cargo.toml,build.rs}`, `crates/tui/src/{action.rs,dialog.rs,app/**,screens/main_menu/**,widgets/overlay/**}`, a new TOML file under `assets/` for fonts, themes and libraries,
  `locales/*/{menu,common}.toml` (`crates/tui/src/i18n/locale.rs` only if the texts really need an area file of their own), tests, `docs/tech/architecture/{tui,ui-inventory,packages,dev-bridge}.md`, `docs/tech/ui-test-plan.md`; for the optional part `docs/site/**` and `xtask/src/site_pages/**`
- **Problem:** the game uses old melodies, a font, color schemes and libraries of other people, and nowhere in it are they named or thanked.
- **Scope:**
  - **The way in:** a new entry **Credits** in the main menu, between Help and Quit, by keyboard and mouse like every entry, with an id for the dev bridge. It opens a modal and not a screen;
    `Esc` and a Close button lead back to the same entry.
  - **It fits:** measured on 2026-12-31 through the dev bridge at 100 × 30, in all sixteen languages, with and without a saved game, with the low-vision offer and with both questions of both
    seasons, in English also in ASCII. The tightest case is a saved game with the question that Winter Holidays begin: four rows are still free in German, Spanish, French, Indonesian, Italian, Dutch,
    Portuguese and Romanian, five in the others. One more entry takes one row, so nothing else has to move. The label is not longer than the longest entry of its language, so the list does not get wider.
    A test keeps this true for later seasons.
  - **Sections:** music, fonts, color themes, libraries.
    - *Music:* each old melody with the title of our piece, the work, the composer, with years of life when they are known, or the country or region, and the earliest date when one is known. Our own pieces are one line with their number.
    - *Fonts:* Cascadia Mono, the base of `oXySol Mono`, with its license, as in `assets/fonts/NOTICE.md`.
    - *Color themes:* only those after a public scheme, Monokai, Dracula, Nord, Gruvbox and Tokyo Night, with their authors (T-32, T-92, T-94).
    - *Libraries:* only the main ones, such as Ratatui, and one line that points to `THIRD-PARTY-LICENSES.md`, which stands beside the game and lists every crate.
  - **Scrolling:** at 100 × 30 the text is much longer than the window. The heading and the key line stay, the four sections scroll as one text, by the keys, the wheel and the scroll bar of the
    other long windows.
  - **Where the data comes from:** the music from `assets/audio/credits.toml`, the titles from `assets/audio/manifest.toml`; fonts, themes and libraries from one small new file, with no second list
    of all crates. A test compares its themes with the themes of the game, and its libraries with `Cargo.toml`.
  - **Who embeds it:** `oxysol-tui`, in its build script, as it embeds the cards. The script reads the TOML files with `toml::from_str`, as the root `build.rs` does with the
    manifest of the sounds, and writes them as Rust constants, so the program parses nothing. For that `toml`, which the package has today only as a normal dependency, also becomes a
    build dependency; `packages.md` names it. The package still does not depend on `oxysol-audio`. Titles must not come from `Audio::pieces`, because a build without sound has none. Links, sources and notes stay out of the program.
  - **An uncertain origin** gets one fixed sentence for its kind, for example "Traditional, author unknown" or "Attributed to {name}". A date is written as exact, "about" or "by", and is left out when the file has none. The window never claims more
    than the file; the note with the details stays in the file.
  - **Languages:** all fixed text, the kinds of origin and the names of the countries and regions (also `GB-SCT` and `GB-WLS`) come from `locales/` in sixteen languages. A test fails when a code in
    `credits.toml` has no localization key. Names of works, people, fonts, themes and libraries stay as they are.
  - **ASCII mode:** the frame and the marks are ASCII. The names have letters such as `Ś`, `é` and `ñ`; the card follows what the player window does with such titles today and says so.
  - **Optional, if it is cheap:** the same list on the site, generated from the same files as the other generated pages.
- **Pull requests (estimate):** **a** the data and the build script, with their tests; **b** the window, the entry of the menu, the texts in sixteen languages, documents and pictures; **c** the
  page of the site, optional.
- **Acceptance:** the window is opened, scrolled to its end and closed with the keyboard alone and with the mouse alone at 100 × 30, in Unicode and ASCII; no line is cut off in any language; every old
  melody of `credits.toml` is in the window; the main menu fits in every language, season and state named above; the size change of the release program is in the pull request.

## The music sheets

The `.mst` sheet is the text from which our MIDI files are built. It is for our own arrangements; an old original stays in the file in which it was found, and is not kept as a sheet. Both cards add only
what can be heard, and only as an option: **a sheet that does not use it builds the same `.mid`, byte for byte, and sounds the same.** So the sheets stay `mst 1`.

### P11-07 — The instruments of a piece

- **Owner:** Medium
- **Priority:** P2. Owner request 2027-01-02.
- **Depends on:** O-241; not beside P11-08
- **Files:** `crates/{mst,music,audio}/src/**`, `assets/audio/*/style.toml` or a new file beside them, `xtask/src/mst/**`, `docs/tech/architecture/{mst,audio}.md`, tests
- **Problem:** a part of a sheet has a role, such as `lead` or `pluck`, and the style gives each role one sound for all pieces. Two guitars sound the same, bongos are a tom with one pitch, and a lead is never a
  trumpet or a saxophone.
- **Scope:**
  - **A description in the sheet:** an optional header line names the instrument of a part, for example `sound lead trumpet`. The role stays: it says what the part does, and the rules of `mst check` are about
    roles. A part without a description sounds as it does now.
  - **The first instruments:** guitar, in two kinds that are told apart when they play together; bass; güira; bongos, high and low; piano; trumpet; saxophone. Each has a sound in every style, also in retro.
  - **First a sample, then the code.** Step one is a sample of each instrument alone and of one piece with all of them, for the owner to listen to. An instrument that does not sound like itself is left out.
    Güira, bongos, bass and guitar are expected to work well; piano, trumpet and saxophone are harder for a small synthesizer without recordings and may need more than one wave for a voice.
  - **On the way through MIDI:** the card decides how the file carries the instrument. Today the program number of MIDI says the role, and `brass` has the number of the trumpet already, so the number alone is not enough.
    An ordinary MIDI player should still choose a similar instrument.
  - **No recorded sounds** and no new dependency. The synthesizer stays real-time safe.
- **Out of scope:** new sounds for the pieces that exist. A piece gets a description only when the owner asks for it and has heard it.
- **Pull requests (estimate):** the samples, which are not a pull request; **a** the sounds in the synthesizer and the styles; **b** the description in the sheet, the check and the way through MIDI; **c** the first piece that uses it.
- **Acceptance:** every `.mid` that exists is byte for byte the same and its render too; an unknown instrument, and one given to a part that cannot play it, are refused with the valid names; both styles have every
  instrument; the cost of a voice is measured and is in the pull request; the owner has heard and accepted each instrument.

### P11-08 — What the sheets cannot write yet

- **Owner:** Medium
- **Priority:** P3. Agreed with the owner 2027-01-02.
- **Depends on:** O-241
- **Files:** `crates/mst/src/**`, `crates/{music,audio}/src/**` only where a feature needs it, `xtask/src/mst/**`, `docs/tech/architecture/mst.md`, tests
- **Problem:** some things that old melodies and dance styles live by have to be worked around in a sheet.
- **Scope,** one pull request for each feature, in this order; a feature that the pieces of O-241 did not miss is struck out with one line:
  - **Grace notes and trills:** short notes before the main note. Today they are written as ordinary short notes.
  - **A change of tempo:** a slower end, or a slower section. The length of a piece, the rules about it, moving inside a piece and the playback speed count with one tempo today; the card checks each of them.
  - **A pickup:** notes before the first full bar. Today the bar is filled with rests.
  - **Swing** and **slides** between two notes, as on a guitar: examined first, with a sample.
- **Out of scope:** a change of the time signature inside a piece, until a piece needs it; source and license, which are in `credits.toml`; words; anything that only matters for printed notes.
- **Acceptance:** every `.mid` that exists is byte for byte the same; `mst fmt` and `mst check` know each feature, with tests for its errors; `mst.md` explains it with an example.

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

## The seasons, by their first day

The seasons are made in the order of their first day after the release of phase 10 in January 2027, the most urgent first, because a season is worth making only before its days (T-128). All of them
wait for P11-01. The steps **1** to **5** and the acceptance that they share are in `phase-10.md`, "Every season"; their pictures were confirmed in O-233. Until a season is made, its pictures stay in
the fonts and the game does not name it.

The days below are defaults, and a player can change them. The rules behind them:

- A season of one language lasts 1 week and an international one 2 weeks. Both end the day after the feast. A card that differs says so.
- 2 to 3 days without an international season beside it are a guideline for a season of one language, not a law. A year in which a moving feast leaves fewer is accepted, and no test enforces it.

### O-251 — Season: Mărțișor

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 24 February – 2 March; the feast is 1 March. In a leap year these are 8 days: P11-01 keeps the first day and allows it.
- **Pictures:** red and white cord, snowdrop
- **Scope:** steps 1 to 5 of "Every season"; Romanian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-244 — Season: Easter

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 2 weeks that end on Easter Monday; Easter Sunday moves. In 2027 it is 28 March, so 16 – 29 March.
- **Pictures:** bunny, painted egg, chick, basket
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-256 — Season: Kites

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 18 – 24 April; the feast is 23 April, Children's Day in Turkey. Kites are our picture for the season, not a custom of that day.
- **Pictures:** kite, bow of its tail
- **Scope:** steps 1 to 5 of "Every season"; Turkish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-246 — Season: Tulips

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 22 – 28 April; the feast is 27 April, King's Day (26 April in a year when the 27th is a Sunday).
- **Pictures:** tulip, windmill, clog
- **Scope:** steps 1 to 5 of "Every season"; Dutch: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-252 — Season: Night of the Witches

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 25 April – 1 May; the feast is the night of 30 April.
- **Pictures:** witch on a broom, cauldron
- **Scope:** steps 1 to 5 of "Every season"; Czech: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-243 — Season: Hanami

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 27 April – 5 May, 9 days as an exception; they hold Golden Week (29 April – 5 May), when the cherries bloom in northern Japan.
- **Pictures:** cherry blossom, petal, branch, tea cup
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-254 — Season: Festa Junina

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 8 – 14 June; the feast is Saint Anthony, 13 June. The week of Saint John, 24 June, would lie wholly inside Midsummer.
- **Pictures:** bunting, straw hat, maize
- **Scope:** steps 1 to 5 of "Every season"; Portuguese (Brazil): 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-239 — Season: Midsummer: Midsommar and Noc Kupały

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 13 – 26 June, fixed. The feasts lie close together: Noc Kupały on the night of 21 June, Saint John's Eve on 23 June, and Midsummer Eve on the Friday from 19 to 25 June (25 June in 2027). The last day is the day after the latest possible one, so the days are fixed.
- **Pictures:** maypole, wreath, bonfire, fern flower
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Special:** two of the wins are given: a dance round the maypole, and a couple that jumps over the bonfire. Pieces from both traditions.
- **Acceptance:** as in "Every season".

### O-238 — Season: Independence Day

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 29 June – 5 July; the feast is 4 July.
- **Pictures:** flying saucer, alien, beam with a cow
- **Scope:** steps 1 to 5 of "Every season"; English: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** a joke without pathos: saucers, not flags. Nothing is taken from the film of that name.
- **Acceptance:** as in "Every season".

### O-258 — Season: Tanabata

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 2 – 8 July; the feast is 7 July.
- **Pictures:** bamboo with wishes, star
- **Scope:** steps 1 to 5 of "Every season"; Japanese: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-245 — Season: Toreador

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 6 – 14 July, the whole of San Fermín, as an exception.
- **Pictures:** bull, red cape, fan
- **Scope:** steps 1 to 5 of "Every season"; Spanish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** a comic one: the bull wins, and nobody is hurt.
- **Acceptance:** as in "Every season".

### O-247 — Season: Ratatouille

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 9 – 15 July; the feast is 14 July.
- **Pictures:** aubergine, tomato, pot
- **Scope:** steps 1 to 5 of "Every season"; French: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** the dish; no rat as a cook.
- **Acceptance:** as in "Every season".

### O-255 — Season: Ferragosto

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 10 – 16 August; the feast is 15 August.
- **Pictures:** ice cream, umbrella, watermelon
- **Scope:** steps 1 to 5 of "Every season"; Italian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-248 — Season: Sunflowers

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 19 – 25 August; the feast is 24 August, Independence Day of Ukraine.
- **Pictures:** sunflower, bee, seed
- **Scope:** steps 1 to 5 of "Every season"; Ukrainian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-253 — Season: Mid-Autumn

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 1 week that ends the day after the feast, the 15th day of the eighth lunar month, which moves. In 2027 it is 15 September, so 10 – 16 September.
- **Pictures:** moon cake, full moon, jade rabbit
- **Scope:** steps 1 to 5 of "Every season"; Chinese: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-257 — Season: Batik Day

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 27 September – 3 October; the feast is 2 October.
- **Pictures:** two batik patterns
- **Scope:** steps 1 to 5 of "Every season"; Indonesian: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-250 — Season: Oktoberfest

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 28 September – 4 October; the feast is 3 October, German Unity Day, which is also the last day of the Oktoberfest of 2027.
- **Pictures:** pretzel, mug, gingerbread heart
- **Scope:** steps 1 to 5 of "Every season"; German: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-249 — Season: Cinnamon Bun Day

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 29 September – 5 October; the feast is 4 October.
- **Pictures:** cinnamon bun, coffee cup
- **Scope:** steps 1 to 5 of "Every season"; Swedish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-225 — Season: Spooky Season

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-26.
- **Depends on:** O-230, O-232, P11-01, P9-83 (the menu draws its piece by genre)
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Decision:** T-104
- **Days:** 19 October – 1 November; the feast is 31 October.
- **Pictures:** pumpkin, ghost, bat, spider web, witch's hat
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".

### O-236 — Season: Día de Muertos

- **Owner:** Medium
- **Priority:** P2
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 21 October – 3 November; the feast is 1 and 2 November.
- **Pictures:** sugar skull, marigold, candle, paper banner
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Special:** a season of its own that can be on together with Spooky Season (rules in O-233 of `phase-10.md`). It is made next to O-225, so that this case is tested.
- **Acceptance:** as in "Every season".

### O-237 — Season: Croissant Day

- **Owner:** Medium
- **Priority:** P3
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 6 – 12 November; the feast is 11 November.
- **Pictures:** croissant, half a cloak, horseshoe
- **Scope:** steps 1 to 5 of "Every season"; Polish: 4 pieces for the game, 1 for the menu, 2 wins, 2 themes, 1 card back in both variants.
- **Special:** Saint Martin in Poznań, for charity and sweets.
- **Acceptance:** as in "Every season".

### O-240 — Season: Lunar New Year

- **Owner:** Medium
- **Priority:** P4
- **Depends on:** O-230, O-232, P11-01
- **Files:** `assets/{audio,themes,cards,fonts}/**`, `crates/{audio,mst,tui}/src/**`, `src/audio/**`, `xtask/src/**`, `locales/**`, `docs/site/**`, `docs/tech/{architecture,seasons}/**`, `docs/tech/ui-test-plan.md`, `README.md`, `tests/e2e/**`, tests
- **Days:** 2 weeks that end the day after the first day of the lunar year, which moves. The season is made for 2028: the feast is 26 January 2028, so 14 – 27 January 2028.
- **Pictures:** lantern, red envelope, dragon, coin
- **Scope:** steps 1 to 5 of "Every season"; international: 8 pieces for the game, 2 for the menu, 4 wins, 2 themes, 1 card back in both variants.
- **Acceptance:** as in "Every season".
