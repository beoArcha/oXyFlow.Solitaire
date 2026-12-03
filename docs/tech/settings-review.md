# Settings and quick options: UX and code review

Status: accepted by the owner on 2026-12-02, decision T-56. The cards are implemented, except O-144 (phase 7), O-148 and
O-152 (phase 8). The owner answered yes to all six questions in section 12. The cards in
`docs/task_list/phase-7.md`, section "Settings and quick options", and O-148 and O-152 in `phase-8.md` are the specification; the
card texts in section 10 are kept as the review proposed them, with their final ids.

Date 2026-12-02. Author: Opus, very high effort. Base: `main` at c5514b1 (#333 landed later and changes test support only). O-142 was read on its
branch `feat/O-142-quick-sound` at 860937e.

**How this was checked.** Everything below comes from reading the code, the locale files, the cards and the contract.
Row widths were calculated from the nine locale files. Nothing was built, run or heard, and the mock-ups were not
rendered by the game. "Confirmed" means confirmed in the code, "suspected" means it still needs a run.

## 1. Ranked summary

1. **An aid changed in Settings does nothing when the same game is resumed, and no text says so.** The "this game only" copy causes it. Give quick options one rule: every change works at once and is saved for all games.
2. **A sound's switch and level should be one row**, in Settings, Popular and quick options. The Sound tab drops from 21 rows to 13, and no level is left to grey out and skip.
3. **Use five tabs: Popular, Cards, Screen, Sound, Gameplay.** Each fits 100 × 30 without scrolling. One "Appearance" tab would have about 25 rows and scroll.
4. **Style and genres look like one choice** because both contain "Retro" and the style values are untranslated. Call the style "Timbre / Brzmienie" (Soft, Retro) and indent the genres under Music.
5. **O-143's "told apart by the missing arrows" does not work.** Only the focused row has arrows, and a skipped row never has the focus. Show blocked values in parentheses: `(Tak)`.
6. **O-142 can merge as it is, with two known gaps.** The level is lost if the player quits while muted, and the note "apply to this game now" is wrong for the sound rows. O-145 and O-150 fix them.
7. **Four rows do nothing today:** Menu effects, its level, Win animation and Reduced motion. Emit the two existing menu cues now and hide the other two rows until P7-21.
8. **Music can be on and silent without a word:** no genre is allowed, or the allowed ones have no piece. Keep at least one genre on and make the build require a piece per genre.
9. **The card preview belongs on Popular, Cards and Screen only.** Sound and Gameplay need no right pane; Sound gets a "listen" key and button (O-144).
10. **Small layout faults:** the list shifts when a value gets longer, the table note does not fit 100 columns, and the "no sound" line shows on every tab.
11. **Two game windows overwrite each other's settings** (confirmed, low to medium). A small storage change fixes it. The saved game is not worth a fix.

## 2. Findings

Paths are relative to `crates/tui/src` unless they start with `src/`, `assets/`, `docs/` or `locales/`.

### Behaviour

| # | Severity | Finding | Where | State |
|---|---|---|---|---|
| F1 | Medium to High | Aids (aura, target marks, both panels, auto-finish, quick move) changed in Settings do not reach a game in progress. `reset_quick` runs only for a new game or when a *different* game is resumed. The player opens Settings from the menu, changes Auto-finish, resumes and sees no change. The game-rule rows say "Applies to the next … game"; the aid rows do not. The rule itself is P3-27 (owner, 2026-11-19). | `app/quick.rs:17`, `app/effects.rs:255`, `app/effects.rs:293-295` | confirmed |
| F2 | Medium | Four saving rules on one screen. Aids, `g` and `v` last for this game. Card size (`]`, `[`, `0`) is saved at once. The O-142 sound rows are saved at once, inside a window whose note says otherwise. Look rows in Settings ask for confirmation on leaving. | `screens/board/mod.rs:114`, `screens/board/moves_panel.rs:24`, `app/effects.rs:316-323` | confirmed |
| F3 | Medium | Music on with no allowed genre, or only genres without a piece, is silent and nothing explains it. Today only calm and retro have a piece. | `src/audio/mixer.rs:247-260`, `assets/audio/music.toml` | confirmed |
| F4 | Medium | Four rows do nothing. `MenuMove` and `MenuSelect` are never emitted, so "Menu effects" and its level are dead. `win_animation` and `reduced_motion` are read nowhere outside Settings. | `audio.rs:24-25`, `settings.rs:115-118` | confirmed |
| F5 | Low to Medium | Two windows: settings are loaded once and the whole struct is written on every change, so the last writer wins for every field. An older version also drops the newer version's fields. See section 8. | `app.rs:227`, `app/effects.rs:367-372`, `src/storage/sqlite.rs:32-41` | confirmed |
| F6 | Low | The last celebration family refuses to switch off, with no feedback at the moment of the press. Only the description mentions it. | `settings/celebration.rs:61-72` | confirmed |
| F7 | Low | With the default "In game only", music never plays on the Settings screen, so a change to the style, a genre or the music level cannot be heard there. This is the real case for samples. | `src/audio/mixer.rs:247-251` | confirmed |
| F8 | Low | A slider drag writes to SQLite on every mouse event, also when the value is unchanged. | `widgets/slider.rs:132`, `screens/settings/mouse_controls.rs:74-93`, `app/effects.rs:325-328` | confirmed |
| F9 | Low | Aura style "Marks only" draws no halo, so Aura color, Aura size and Aura do nothing. The four rows are split over two tabs. | `widgets/aura.rs:195` | confirmed |

### Wording and layout

| # | Severity | Finding | Where | State |
|---|---|---|---|---|
| F10 | Medium | "Sound style" and the genres read as one choice. The style names come straight from `style.toml` ("Default", "Retro"), never translated, and "Retro" is also a genre. | `assets/audio/default/style.toml:1`, `screens/settings/sound_rows.rs:78-83` | confirmed |
| F11 | Medium | Arrows exist only on the focused row. An unavailable row that is not focused differs from a normal one by color alone, apart from rows whose value says "unavailable". | `screens/settings/values.rs:274-283`, `screens/settings/view.rs:169-175` | confirmed |
| F12 | Low | The table contrast note has 102 to 132 characters in all nine locales but one line of space, so it is cut at 100 columns. | `settings.table.reason`, `screens/settings/view.rs:213-235` | confirmed by calculation |
| F13 | Low | The list width follows the current values, so the list and the pane shift while a value changes. The doc comment says the opposite. | `screens/settings/view.rs:82-94`, `screens/settings/plan.rs:1-3` | confirmed |
| F14 | Low | The label column is as wide as the longest label of all 57 rows, so one long label widens every tab. | `screens/settings/values.rs:114-121` | confirmed |
| F15 | Low | Sliders show the same number twice: `50% [50]`. | `screens/settings/values.rs:250-255` | confirmed |
| F16 | Low | The footer contradicts itself. Slider rows show "Enter: type" and "Enter Change", and lose the tab-key hint. "Clear history" shows ◄ ►, which do nothing there. | `screens/settings/view.rs:255-291` | confirmed |
| F17 | Low | The "sound is not available" line shows under every row of every tab. | `screens/settings/view.rs:227` | confirmed |
| F18 | Low | The Card back description says "colors and pattern". The row picks only the colors; the pattern is Back style. | `theme/mod.rs:275-291`, `locales/en-US/settings.toml:87` | confirmed |
| F19 | Low | en-US mixes spellings: "Table colour", "grey" and "Aura color". | `locales/en-US/settings.toml:16,91,194,291` | confirmed |
| F20 | Low | Code comments still speak of three tabs. O-103 asked for Popular in the middle, but with four tabs it is second, so the screen opens on the second tab. | `screens/settings/tabs.rs:1,20`, `screens/settings.rs:1` | confirmed |

### O-142 as written

Good: a sound change never carries the aids into the saved settings, unchanged values are not written, the drag works,
and the window fits.

| # | Severity | Finding |
|---|---|---|
| F21 | Medium | "Off" sets `audio.master` to 0 and keeps the old level in memory only (`App::sound_restore`). Quit while muted, start again, switch on: the level is the default 70%, not the player's. Its own test fixes this in place (`a_saved_zero_volume_switches_on_to_the_default_level`). |
| F22 | Low | The note "These choices apply to this game now." is wrong for the two sound rows. Their descriptions are right. |
| F23 | Low | Sound is what a player opens this window for in a hurry, and it stands below six aids. |
| F24 | Low | Without a device the rows look active. The description gives the reason, but Settings also dims them. |
| F25 | Low | One thing has two names: "Sound" for the switch and "Master volume" for the level. |

### Errors in the cards

| # | Card | Error |
|---|---|---|
| F26 | O-143 | "Told apart without color by the missing arrows" is wrong (F11). |
| F27 | O-143 | The Files line misses `app/snapshot.rs:429` (the dev bridge tab id), `app/path_tests.rs:107` and the `features.md` pages in es, fr, it, nl, pt-br and uk. `docs/site/src/img/*/settings.svg` also goes out of date. |
| F28 | O-119 | Restart is `R`. `r` is Redo (`input/table.rs:144-154`). |
| F29 | O-144 | No new `Action` is needed. `p` is already `Action::Pause`, and Settings already reuses board actions (`ZoomIn` and `ZoomOut` switch tabs). |
| F30 | P7-44 | "No pieces yet" needs a path from the music catalogue to the TUI, for a state that ends when the pieces land. Section 4 has a simpler rule. |

### Not a problem

- **80 × 24** is never drawn: the minimum window is 100 × 30 (`widgets/too_small.rs:13-15`).
- **Popular** mixes rows saved at once with look rows that ask on leaving. P3-29 decided this, and it is fine.
- **Low vision** changes theme, card size, aura size and font size but locks none of them, so it has no dependent rows.

## 3. Recommended tabs

`Popular │ Cards │ Screen │ Sound │ Gameplay` in Polish: `Popularne │ Karty │ Ekran │ Dźwięk │ Rozgrywka`

- **Popular comes first and opens by default.** The screen then opens on the leftmost tab.
- **Why not one "Appearance" tab?** It would have about 25 rows against 20 visible at 100 × 30, and the preview would not fit beside the list in any locale. "How do the cards look" and "how does the window behave" are separate questions.
- **Result:** no tab scrolls at 100 × 30. The longest has 14 rows once all cards are done.
- **Preview:** by calculation the Cards list leaves room for the preview beside it at 100 × 30 in seven of nine locales (not es and it), once "(low contrast)" moves out of the value. Elsewhere today's "needs a larger window" note stays.

| Tab | Rows in order | Right pane |
|---|---|---|
| Popular (8) | Language, Theme, Low vision, Card size, Face style, Sound, Music, Auto-finish | Card preview |
| Cards (13) | Face style, Face color, Four-color deck, Back style, Back color, Card size, Table color, Table texture, Aura style (indented: Aura color, Aura size, Aura scope), Target marks | Card preview |
| Screen (13, later 14) | Language, Low vision, Theme, Color vision, Interface size, Reduced motion (from P7-21), Symbols, Color depth, Full screen, Window size, oXySol font, Font, Font size, Process priority | Card preview |
| Sound (13) | See section 4 | None; list centered, "listen" in the footer |
| Gameplay (10) | Guide panel, Moves panel, Auto-finish, Quick move, the five game rules, Clear history | None; list centered |

Changes in Popular:

- **In:** Face style, the most visible choice in the game, and Music, which is off by default and otherwise hard to discover.
- **Out:** Back color, a palette that few players look for, and Aura, which stays on Cards and in quick options.

**If the owner prefers four tabs:** join Cards and Screen into "Appearance / Wygląd". Everything else in this report stays the same, but that tab scrolls.

## 4. The Sound tab

### What each choice is

- **Timbre** is *how* everything sounds. Every effect and every piece plays in every timbre.
- **Genres** are *which* pieces may play.
- **Win celebration** is what happens on a win: the picture and its music together.

So the timbre belongs directly under the main volume, because it affects everything below it. Genres belong under Music.

### Three structures compared

| | A. O-143 draft | **B. One row per sound (recommended)** | C. Genres as chips in one row |
|---|---|---|---|
| Shape | Switch row, then an indented level row | Switch and level in one row | `Genres: [x] Jazz [ ] Pop …` |
| Rows | 19 now, 20 after P7-44 | **15 now, 13 after P7-44** | About 10 |
| "Off means the level is grey and skipped" | Needs skip logic for 4 level rows | **No separate level row exists** | Same as B |
| Fit at 100 × 30 | 20 of 20 rows, nothing to spare | Fits; widest value about 39 columns in nine locales | Long genre names are tight in uk and fr |
| Keyboard | Two rows per sound | **Enter switches, ◄ ► set the level** | A second focus inside a row, unlike any other row |
| Mouse | Click the switch, drag the level | Click the word, drag the track | Small targets |
| Reuse | A different layout in quick options | **The same row in Settings, Popular and quick options** | None |

**B wins.** It removes the dependent level rows instead of managing them.

### Polish mock-up, 100 × 30, after P7-44

Sound is on and Music is off, so the Music rows are blocked.

```
                                             Ustawienia

                    ◄  Popularne  │  Karty  │  Ekran  │ [Dźwięk] │  Rozgrywka  ►

                 ► Dźwięk ....................   Tak  [███████████──────────]  50%
                   Brzmienie .................   Łagodne
                   Muzyka ....................   Nie  [░░░░░░░░░░░░░░░░░░░░░] 100%
                     Gdzie gra ...............  (Tylko w grze)
                     Jazz ....................  (Tak)
                     Pop .....................  (Tak)
                     Electro .................  (Tak)
                     Spokojna ................  (Tak)
                     Cichnie po wygranej .....  (Tak)
                   Efekty gry ................   Tak  [█████████████████████] 100%
                   Efekty wygranej ...........   Tak  [████████████████─────]  75%
                   Efekty menu ...............   Tak  [██████───────────────]  30%
                   Celebracja wygranej .......   Losowa

         Cały dźwięk gry. Nie wyłącza też wiersze poniżej; ich poziomy zostają zapamiętane.
                             ◄ ► co 5%, cyfry wpisują dokładny poziom.

     ◄ ► Zmień   Shift+Tab / Tab: zakładka   Enter Tak/Nie   p Posłuchaj   Esc Wstecz   ? Pomoc
```

The footer is 90 columns in Polish. The card has to measure it in the other eight locales.

### How a sound row works

| Input | Sound on | Sound off |
|---|---|---|
| Enter, Space, click on the label or word | Off; the level stays | On at the remembered level |
| ◄ ► | Level −5% or +5% | On at the remembered level |
| Home / End | 0% / 100% | Sets the level and switches on |
| Digit, or click on the percentage | Opens the typed field in place of the percentage: `[37_]` | Same, and applying switches on |
| Click or drag on the track | Sets the level | Sets the level and switches on |

- Off is visible without color: the word "Nie" and a light track (`░`, in ASCII `:`).
- Quick options use the same row without the typed field.
- Main sound gets its own saved switch, `AudioOptions::enabled`. `Settings::audio()` hands over master 0 while it is off, so the audio code in `src/` does not change and the level survives a restart.

### Silence only when the player asked for it

- At least one genre stays on, as with celebrations today. The reason line says so when the last one refuses, which also fixes F6. A save with none loads as all.
- There is no "no pieces yet" state. P7-51 makes the build fail when a genre has no piece. Until then the reason line for Music stays silent about it, as today; the gap ends when the four pieces land.
- Win celebration becomes one row: Random, Drum roll, Trumpets. The saved fields stay: both families on means Random.

## 5. Dependent rows in all tabs

### Every dependency

| Switch | Rows below it | Blocked when |
|---|---|---|
| Sound | Everything on the tab except Win celebration | Sound is off |
| Music | Where it plays, the genres, Fades on a win | Music is off, or Sound is off |
| Aura style | Aura color, Aura size, Aura scope | "Marks only" |
| Quick move | Waste key (O-117) | Quick move is off |
| Hint knowledge (P6-10) | Stock memory | "Full knowledge" |

Win celebration is never blocked, because it also chooses the picture.

### Three row states

| State | Look | Focus |
|---|---|---|
| Active | Normal | Yes |
| **Blocked** by the player's own switch above it | Dimmed **and** the value in parentheses: `(Tak)` | Skipped |
| **Unavailable** on this computer | Dimmed, "(niedostępne)" or the reason as the value, no arrows | Yes, because its description explains why |

The parentheses use the blank columns that hold the arrows on a focused row, so values stay aligned. Rows that stay
reachable: Window size, oXySol font, Font, Font size, Process priority, the two panels in a narrow window, and all sound
rows without a device.

### Rules

1. Up, Down and the wheel skip blocked rows and wrap between the first and last reachable rows.
2. A click on a blocked row moves the focus to the switch that blocks it and changes nothing. A dead click would explain nothing, so this differs from O-143.
3. ◄ ►, Enter and typing can never reach a blocked row.
4. Home and End stay level keys on sound rows. They are not navigation keys, so nothing else is needed.
5. Switching off never moves the focus, because the switch itself stays reachable.
6. Each tab remembers its focus. If that row became blocked elsewhere (quick options, P7-21), the focus moves to the nearest reachable row above it. The same applies after a scroll-bar drag (`nearest_visible`).
7. If a list scrolls, reaching the last reachable row also shows the blocked rows after it.
8. The switch's description says that off also disables the rows below.

## 6. Quick options

### One rule instead of two

**Every change works at once and is saved for all games, exactly like Settings.** `g` and `v` on the board do the same.

- "This game only" needs a second copy of the settings, a "Save as default" button, an extra status line and an explanation. It also causes F1.
- Its benefit is small: the aids can be switched back with one key.
- With one rule, `App::quick`, `App::running`, `Effect::SaveAids`, `reset_quick`, "Save as default" and its status text all go.
- **Cost:** it reverses the owner's rule of 2026-11-19 (P3-27), so it is question 1.

**If the owner keeps "this game only":** use two headed groups, "For all games" (Sound, Music) and "This game" (the aids), with "Save as default" directly under the aids. F1 then needs a line in the six aid descriptions: "Applies to the next game; in a game use `o`."

### Polish mock-up

The first three buttons arrive with O-119.

```
┌───────────────────────────── Szybkie opcje ──────────────────────────────┐
│ Zmiany działają od razu i zapisują się dla wszystkich gier.              │
│                                                                          │
│ ► Dźwięk ....................   Tak  [███████████──────────]  50%        │
│   Muzyka ....................   Nie  [░░░░░░░░░░░░░░░░░░░░░] 100%        │
│   Zakres aury ...............   Pełny                                    │
│   Znaczniki celów ...........   Tak                                      │
│   Panel przewodnika .........   Tak                                      │
│   Panel możliwych ruchów ....   Tak                                      │
│   Automatyczne kończenie ....   Tak                                      │
│   Szybki ruch ...............   Tak                                      │
│                                                                          │
│ Cały dźwięk gry: Enter wyłącza i włącza, ◄ ► zmienia poziom co 5%.       │
│                                                                          │
│ ▲/▼: wybierz   ◄/►: zmień   Enter: Tak/Nie                               │
│                                                                          │
│    [ Nowa gra n ]  [ Od nowa R ]  [ Do wygrania? w ]  [ Zamknij Esc ]    │
└──────────────────────────────────────────────────────────────────────────┘
```

- **Fast mute:** Sound is first and focused, so `o`, Enter mutes, and `o`, Enter brings the level back.
- **Why Music but no other channel:** music is the sound a player most often wants off alone. The rest stays in Settings.
- **The same rows as Settings:** names, values, blocked state and descriptions are shared.

| Stage | Rows | Height | At 100 × 30 |
|---|---|---|---|
| Today | 6 | 16 | Fits |
| O-142, and this design | 8 | 18 | Fits |
| + O-117 waste key | 9 | 19 | Fits |
| + P6-10 (2 rows) | 11 | 21 | Fits |
| + O-119 with its answers | 11 | About 25 (estimate) | Fits |

At 80 × 24 the game shows its "window too small" screen and no dialog.

## 7. Consistency

| Topic | Today | Proposed |
|---|---|---|
| Name of the main sound | "Master volume" in Settings, "Sound" and "Master volume" in O-142 | "Sound" everywhere |
| Switch and level | Two rows | One shared row in all three places |
| What is saved, and when | Four rules (F2) | Look rows in Settings ask on leaving, because a bad font or size can make the screen unreadable. Everything else is saved at once. |
| Blocked and unavailable rows | Color only | The states of section 5 in all three places |
| Aura | "Aura" on Gameplay, its look on the first tab | All four rows together on Cards |

P7-21's "mute the win sound now (this game only)" does not conflict. It stops a sound that is playing and is not a setting.

## 8. Two game windows

**Confirmed, low to medium.**

- **Settings:** each window loads them once. Any change writes the whole struct, so window B silently restores old values over A's change. A window of an older version also removes fields it does not know. `--new-window` makes two windows a supported case.
- **Saved game:** there is one row (`saved_game … CHECK (id = 1)`), so the window that saves last owns "Resume". A new game in B marks A's stored game as abandoned.

**Settings: worth a small fix** (O-152, about 30 lines in `src/storage/sqlite.rs`). The storage keeps the JSON it last
read or wrote, and on a save it writes only the keys that changed into the stored JSON, in one transaction. No change in
`crates/tui`. The other window keeps its own view until it restarts, which is acceptable.

**Saved game: leave it.** A fix needs a lock or several saved games, and no player has asked for that.

## 9. Every setting

"Same" means the name does not change. Popular shows the rows marked **P** a second time.

| Setting | Tab now | EN / PL now | Tab proposed | EN / PL proposed |
|---|---|---|---|---|
| Language | Gameplay, Popular | Language / Język | Screen, **P** | Same |
| Low vision | Audio & Visual, Popular | Low vision / Tryb słabowidzący | Screen, **P** | Same |
| Theme | Audio & Visual, Popular | Theme / Motyw | Screen, **P** | Same |
| Color vision | Audio & Visual | Color vision / Widzenie barw | Screen | Same |
| Interface size | Audio & Visual | Interface size / Rozmiar interfejsu | Screen | Same |
| Symbols | Audio & Visual | Symbols / Symbole | Screen | Same |
| Colors | Audio & Visual | Colors / Kolory | Screen | Color depth / Liczba kolorów |
| Full screen | Audio & Visual | Full screen / Pełny ekran | Screen | Same |
| Window size | Audio & Visual | Window size / Rozmiar okna | Screen | Same |
| Console font | Audio & Visual | Console font / Czcionka konsoli | Screen | oXySol font / Czcionka oXySol |
| Font face | Audio & Visual | Font face / Czcionka | Screen | Font / Czcionka |
| Font size | Audio & Visual | Font size / Rozmiar czcionki | Screen | Same |
| Process priority | Audio & Visual | Process priority / Priorytet procesu | Screen, last | Same |
| Front style | Audio & Visual | Front style / Styl awersów | Cards, **P** | Face style / Styl awersów |
| Card face | Audio & Visual | Card face / Tło kart | Cards | Face color / Kolor awersów |
| Four-color deck | Audio & Visual | Four-color deck / Talia czterokolorowa | Cards | Same |
| Back style | Audio & Visual | Back style / Styl rewersów | Cards | Same |
| Card back | Audio & Visual, Popular | Card back / Rewers kart | Cards | Back color / Kolor rewersów |
| Card size | Audio & Visual, Popular | Card size / Rozmiar kart | Cards, **P** | Same |
| Table colour | Audio & Visual | Table colour / Kolor stołu | Cards | Table color / Kolor stołu |
| Table feel | Audio & Visual | Table feel / Wygląd stołu | Cards | Table texture / Faktura stołu |
| Aura style | Audio & Visual | Aura style / Styl aury | Cards | Same |
| Aura color | Audio & Visual | Aura color / Kolor aury | Cards, under Aura style | Same |
| Aura size | Audio & Visual | Aura size / Rozmiar aury | Cards, under Aura style | Same |
| Aura (Full, Focus only) | Gameplay, Popular | Aura / Aura | Cards, under Aura style; quick options | Aura scope / Zakres aury |
| Target marks | Gameplay | Target marks / Znaczniki celów | Cards; quick options | Same |
| Master volume | Sound, Popular | Master volume / Głośność główna | Sound, **P**; quick options | Sound / Dźwięk, with a switch |
| Sound style | Sound | Sound style / Styl dźwięku (Default, Retro) | Sound | Timbre / Brzmienie (Soft, Retro / Łagodne, Retro) |
| Music | Sound | Music / Muzyka | Sound, **P**; quick options | Same, one row with its level |
| Music level | Sound | Music level / Poziom muzyki | In the Music row | — |
| Music plays | Sound | Music plays / Odtwarzanie muzyki | Sound, under Music | Where it plays / Gdzie gra |
| Genre Jazz | Sound | Jazz / Jazz | Sound, under Music | Same |
| Genre Pop | Sound | Pop / Pop | Sound, under Music | Same |
| Genre Electro | Sound | Electro / Electro | Sound, under Music | Same |
| Genre Calm | Sound | Calm / Spokojna | Sound, under Music | Same |
| Genre Retro | Sound | Retro / Retro | Removed by P7-44 | — |
| Quiet music on a win | New in P7-44 | — | Sound, under Music | Fades on a win / Cichnie po wygranej |
| Game effects | Sound | Game effects / Efekty gry | Sound | Same, one row with its level |
| Game effects level | Sound | … level / Poziom efektów gry | In the row above | — |
| Win effects | Sound | Win effects / Efekty wygranej | Sound | Same, one row with its level |
| Win effects level | Sound | … level / Poziom efektów wygranej | In the row above | — |
| Menu effects | Sound | Menu effects / Efekty menu | Sound | Same, one row with its level |
| Menu effects level | Sound | … level / Poziom efektów menu | In the row above | — |
| Fireworks | Sound | Fireworks / Fajerwerki | Removed by P7-44 | — |
| Drum roll | Sound | Drum roll / Werbel | A value of one row | Win celebration / Celebracja wygranej: |
| Trumpets | Sound | Trumpets / Fanfary | A value of one row | Random, Drum roll, Trumpets / Losowa, Werbel, Fanfary |
| Win animation | Sound | Win animation / Animacja wygranej | Removed | — |
| Reduced motion | Sound | Reduced motion / Ograniczony ruch | Hidden now; Screen from P7-21 | Same |
| Guide panel | Gameplay | Guide panel / Panel przewodnika | Gameplay; quick options | Same |
| Possible moves panel | Gameplay | Possible moves panel / Panel możliwych ruchów | Gameplay; quick options | Same |
| Auto-finish | Gameplay, Popular | Auto-finish / Automatyczne kończenie | Gameplay, **P**; quick options | Same |
| Quick move | Gameplay | Quick move / Szybki ruch | Gameplay; quick options | Same |
| Klondike passes | Gameplay | Klondike stock passes / Klondike: przejścia talii | Gameplay | Same |
| Klondike empty column | Gameplay | Klondike empty column / Klondike: pusta kolumna | Gameplay | Same |
| Spider deal | Gameplay | Spider deal rule / Spider: zasada rozdania | Gameplay | Same |
| Golf King and Ace | Gameplay | Golf King and Ace / Golf: Król i As | Gameplay | Same |
| Golf on a King | Gameplay | Golf on a King / Golf: na Króla | Gameplay | Same |
| Clear history | Gameplay | Clear history and statistics / Wyczyść historię i statystyki | Gameplay, last | Same |

## 10. Cards

The review used placeholder ids; they are replaced by O-145 to O-152 here.

### O-142: merge as it is

Done. One more fault was fixed before the merge: moving the slider down to 0 no longer changes the remembered level.

No change before the merge. Its two gaps (F21, F22) go to O-145 and O-150, because changing nine locales twice in a
week gains nothing. Add one line to its PR text: "Known: after a restart while muted, on gives the default level (O-145)."

### O-143 — Settings: five tabs, no card preview on Sound and Gameplay

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02 (screenshot of the Sound tab).
- **Depends on:** none
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/app/snapshot.rs`, `crates/tui/src/app/path_tests.rs`, `locales/*/settings.toml`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Why:** the first tab is still called "Audio & Visual" although sound has its own tab, it has 23 rows and scrolls, and the card preview means nothing beside sound settings.
- **Scope, tabs:** `Popular` (default), `Cards`, `Screen`, `Sound`, `Gameplay`, in this order. Polish: Popularne, Karty, Ekran, Dźwięk, Rozgrywka.
- **Scope, rows in order** (names change in O-149, not here):
  - Popular: Language, Theme, Low vision, Card size, Front style, Master volume, Music, Auto-finish.
  - Cards: Front style, Card face, Four-color deck, Back style, Card back, Card size, Table colour, Table feel, Aura style, Aura color, Aura size, Aura, Target marks.
  - Screen: Language, Low vision, Theme, Color vision, Interface size, Symbols, Colors, Full screen, Window size, Console font, Font face, Font size, Process priority.
  - Sound: Master volume, Sound style, Music, Music level, Music plays, the five genres, Game effects, its level, Win effects, its level, Menu effects, its level, the three celebrations.
  - Gameplay: Guide panel, Possible moves panel, Auto-finish, Quick move, the five game rules, Clear history.
- **Scope, indents:** Aura color, Aura size and Aura stand two columns in under Aura style; the levels, "Music plays" and the genres under their switch.
- **Scope, rows without effect:** "Win animation" and "Reduced motion" leave the screen. The saved fields stay. P7-21 brings Reduced motion back on Screen.
- **Scope, preview:** Sound and Gameplay draw no card preview and no note about a hidden one, and their list is centered. The other three keep today's behavior.
- **Out of scope:** dimming and skipping (O-147), the combined sound row (O-146), the site screenshots.
- **Acceptance:** every setting is on exactly one tab besides Popular; no tab scrolls at 100 × 30 in any locale; tabs work by keyboard and by mouse; the dev bridge reports the new tab ids; old saves load unchanged; the site and wiki pages name the new tabs.

### O-145 — Sound: a saved switch for all sound

- **Owner:** Small
- **Priority:** P2. Follow-up of O-142.
- **Depends on:** O-142
- **Files:** `crates/tui/src/audio/options.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/settings/**`, `crates/tui/src/app.rs`, `crates/tui/src/app/effects.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `docs/tech/architecture.md`
- **Problem:** quick options switch sound off by setting the master volume to 0 and remember the level only in memory. After a restart the player's level is gone.
- **Scope:** new saved field `AudioOptions::enabled`. `Settings::audio()` hands over master 0 while it is off, so `src/audio` does not change. The quick options switch uses it; `sound_restore`, `restore`, `prepare_quick` and `reset_sound_restore` go. Setting a level above 0 switches the sound on. Until O-146 the Master volume row in Settings shows 0% while the sound is off, as it does with O-142.
- **Scope, old saves:** without the field, a master level above 0 loads as on. A master level of 0 loads as off with the default level.
- **Acceptance:** off, restart, on gives the player's level; both old-save cases; a test that the audio output receives master 0 while off; the Settings slider switches sound on when it is moved above 0.

### O-146 — Settings and quick options: one row per sound

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02: an effect that is off must not show an active volume.
- **Depends on:** O-143, O-145
- **Files:** `crates/tui/src/widgets/slider.rs`, `crates/tui/src/widgets/sound_row.rs`, `crates/tui/src/widgets/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `crates/tui/src/app/quick.rs`, `crates/tui/src/app/quick_sound_tests.rs`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/tech/architecture.md`, `docs/tech/ui-inventory.md`
- **Scope:** sound, music, game effects, win effects and menu effects are one row each: the word On or Off, the track and the percentage. The same widget draws them on Sound, on Popular and in quick options, where one Sound row and one Music row replace O-142's two.
- **Scope, input:** Enter, Space or a click on the label or word switches. Left and Right change the level by 5%; on a row that is off they switch it on at its remembered level. Home and End set 0 and 100. A digit or a click on the percentage opens the typed field in place of the percentage (Settings only). A click or drag on the track sets the level. Setting a level switches the row on.
- **Scope, look:** off shows the word and a light track (`░`, in ASCII `:`). The second number `[50]` goes.
- **Scope, footer:** a sound row names the arrows, the tab keys, Enter as on/off, and Back. "Clear history" does not name the arrows.
- **Scope, storage:** an input that does not change the value writes nothing.
- **Acceptance:** every input above by keyboard and by mouse, for on and off; on and off are told apart without color, in ASCII too; a drag inside one step saves once; rows and footer fit 100 × 30 in every locale at every interface size; old saves load unchanged.

### O-147 — Settings: rows that depend on a switch

- **Owner:** Medium
- **Priority:** P1. Owner request 2026-12-02.
- **Depends on:** O-146
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/widgets/overlay/quick_options.rs`, `crates/tui/src/widgets/overlay/quick_sound.rs`, `locales/*/settings.toml`, `docs/tech/architecture.md`
- **Scope, dependencies** (one function names the switch that blocks a row): Sound off blocks every other row of the tab except the celebrations. Music off blocks "Music plays" and the genres. Aura style "Marks only" blocks Aura color, Aura size and Aura.
- **Scope, look:** a blocked row is dimmed and its value is in parentheses, in the two columns the arrows use on a focused row. Values stay aligned.
- **Scope, input:** Up, Down and the wheel skip blocked rows and wrap between the first and last reachable rows. A click on a blocked row moves the focus to the switch that blocks it and changes nothing.
- **Scope, focus:** the remembered focus of a tab moves to the nearest reachable row above when its row is blocked, also after a scroll-bar drag. When a list scrolls, the last reachable row also shows the blocked rows after it.
- **Scope, unavailable rows:** rows this computer cannot change stay reachable, because their description says why.
- **Scope, text:** the descriptions of Sound, Music and Aura style say that the rows below are disabled too.
- **Acceptance:** tests by keyboard, wheel and mouse in both directions, also when the last rows are blocked; a row blocked from quick options while it holds the tab's focus; blocked, active and unavailable are told apart in a text-only snapshot; Music in quick options follows the Sound row.

### O-148 — Settings: a list that stays in place and notes that fit

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** O-143
- **Files:** `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `locales/*/settings.toml`
- **Scope:**
  - The label column is as wide as the longest label of the active tab.
  - The list width uses the widest value each row can take, so the list and the pane stay still while a value changes.
  - "(low contrast)" moves from the value of the table color to the reason line. That note has at most 100 columns in every locale.
  - The "sound is not available" line shows only while a sound row has the focus.
- **Acceptance:** a test steps every row of every tab through its values and the list does not move; no note is cut at 100 × 30 in any locale; the preview stands beside the Cards list at 100 × 30 where it fits.

### O-149 — Settings: clear names and descriptions

- **Owner:** Small
- **Priority:** P2. Owner remark 2026-12-02: the sound style and the genres look like one choice.
- **Depends on:** O-143
- **Files:** `crates/tui/src/screens/settings/sound_rows.rs`, `crates/tui/src/screens/settings/tests/**`, `locales/*/settings.toml`, `locales/*/board.toml`, `docs/site/src/features.md`, `docs/site/src/*/features.md`, `docs/wiki/accessibility.md`
- **Scope, names (English / Polish; the other locales follow the meaning):** Master volume → Sound / Dźwięk; Sound style → Timbre / Brzmienie; Music plays → Where it plays / Gdzie gra; Front style → Face style / Styl awersów; Card face → Face color / Kolor awersów; Card back → Back color / Kolor rewersów; Table colour → Table color / Kolor stołu; Table feel → Table texture / Faktura stołu; Aura → Aura scope / Zakres aury; Colors → Color depth / Liczba kolorów; Console font → oXySol font / Czcionka oXySol; Font face → Font / Czcionka.
- **Scope, timbre values:** the known style ids get localized names: `default` is Soft / Łagodne, `retro` is Retro / Retro. An unknown id keeps the name of its `style.toml`.
- **Scope, descriptions:** Timbre says it changes how every effect and piece sounds, while the genres choose which pieces play. Back color no longer promises a pattern. Texts that mention "Console font" use the new name. en-US uses American spelling throughout ("color", "gray").
- **Acceptance:** no setting has two names across Settings, Popular and quick options; every locale has every key; every row fits 100 × 30.

### O-150 — Quick options: one rule, saved for all games

- **Owner:** Medium
- **Priority:** P1. Needs the owner's yes: it replaces "this game only" of P3-27.
- **Depends on:** O-146
- **Files:** `crates/tui/src/app.rs`, `crates/tui/src/app/**`, `crates/tui/src/headless/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/board/**`, `crates/tui/src/widgets/overlay/**`, `locales/*/board.toml`, `docs/tech/architecture.md`
- **Problem:** aids changed in Settings do not reach a resumed game, and the quick options window mixes choices for this game with choices for all games.
- **Scope:** every row of quick options, and `g` and `v` on the board, change the settings at once and save them. `App::quick`, `App::running`, `Effect::Quick`, `Effect::SaveAids`, `reset_quick`, "Save as default" and its status text go. The board draws with the settings.
- **Scope, window:** the order is Sound, Music, Aura, Target marks, Guide panel, Possible moves panel, Auto-finish, Quick move; the focus starts on Sound. The note says that changes work at once and are saved for all games. Close is the only button until O-119. Without a sound device the sound rows are dimmed and the description gives the reason.
- **Acceptance:** a game is paused, an aid is changed in Settings, the same game is resumed and follows it; `o`, Enter mutes and `o`, Enter restores the level; `g` and `v` survive a restart; every row by keyboard and by mouse; the window fits 100 × 30 in every locale at every interface size.

### O-151 — Menu sounds: emit the two existing cues

- **Owner:** Small
- **Priority:** P3. "Menu effects" does nothing today.
- **Depends on:** none
- **Files:** `crates/tui/src/app/**`, `crates/tui/src/screens/**`, `crates/tui/src/widgets/overlay/**`, `docs/tech/architecture.md`
- **Scope:** `MenuMove` when the focus moves in a menu, in Settings or in a dialog; `MenuSelect` when a row or button is activated. At most one cue per input. The board keeps its own cues. Both cues already exist in both sound styles.
- **Acceptance:** a test per screen that each input emits one cue on the menu channel; no cue when the focus does not move; "Menu effects" off silences both.

### O-152 — Storage: two windows keep each other's settings

- **Owner:** Small
- **Priority:** P3.
- **Depends on:** none
- **Files:** `src/storage/mod.rs`, `src/storage/sqlite.rs`, `src/storage/settings_merge.rs`, `docs/tech/architecture.md`
- **Problem:** every change writes all settings, so a second window restores its old values over the first window's change, and an older version drops newer fields.
- **Scope:** the storage keeps the settings JSON it last read or wrote. A save reads the stored JSON in the same transaction, replaces only the keys that differ from the kept JSON (nested objects key by key, lists as a whole) and writes the result. Stored JSON that cannot be read is replaced as today.
- **Out of scope:** refreshing the other running window; the saved game.
- **Acceptance:** two storages on one file change different settings and both survive; the same key is won by the last writer; an unknown key survives a save; the first save into an empty database works.

### O-144 — Settings: listen to a sample on the Sound tab

- **Owner:** Medium
- **Priority:** P2. Owner request 2026-12-02.
- **Depends on:** O-147, P7-44
- **Files:** `crates/tui/src/audio.rs`, `crates/tui/src/audio/**`, `crates/tui/src/app/**`, `crates/tui/src/screens/mod.rs`, `crates/tui/src/screens/settings.rs`, `crates/tui/src/screens/settings/**`, `crates/tui/src/test_doubles.rs`, `crates/audio/**`, `src/audio/**`, `locales/*/settings.toml`, `locales/*/help.toml`, `docs/tech/architecture.md`
- **Why:** music does not play on the Settings screen by default, so a change of timbre, genre or level cannot be heard there.
- **Scope:** the key of `Action::Pause` (`p`) and a footer button "p Listen" play a sample for the focused row, with the levels and the timbre on the screen. No new action and no right pane.
  - Sound and Timbre: a card placed, then a short win phrase.
  - Game, win or menu effects: one typical effect of that channel.
  - Win celebration: its win piece, at most 5 seconds; Random picks one.
  - Music and Where it plays: up to 10 seconds of a piece of an allowed genre. A genre: a piece of that genre, also when it is off.
- **Scope, switches:** a sample of an effects or music row plays also when that row is off, so the player can listen first. While Sound is off nothing plays and the reason line says so.
- **Scope, stopping:** `p` again, another row, another tab or leaving the screen stops the sample. A level change while it plays is heard at once. Background music pauses for the sample and then goes on.
- **Acceptance:** works by keyboard and by mouse; only one sample at a time; nothing is saved by listening; without a device the button is dimmed and the reason is shown.

### Changes to other cards

| Card | Change |
|---|---|
| P7-44 | Depends also on O-147. Replace "A genre without any piece … why the music is silent" with "At least one genre stays on; the reason line says so when the last one refuses; a save with none loads as all." The celebrations become one row: Random, Drum roll, Trumpets. The switch is called "Fades on a win" / "Cichnie po wygranej" and stands under Music. "Win animation" has already left the screen; remove its saved field here. |
| P7-19 | Remove the first sentence (emitting `MenuMove` and `MenuSelect`); O-151 does it. Depends also on O-151. |
| P7-21 | Add: "Reduced motion" returns as a row on Screen, after Interface size. Files also `crates/tui/src/screens/settings/**` and `locales/*/settings.toml`. "Win sound always off or on" uses the same switch as the Win effects row. |
| P7-51 | Add: the build fails when a music genre has no in-game piece. |
| O-117 | Remove "(current game, with 'Save as default')". The row stands under Quick move and is blocked while Quick move is off. Depends also on O-150. |
| P6-10 | Stock memory stands under the knowledge row and is blocked for "full knowledge". Depends also on O-150. |
| O-119 | Restart is `R`, not `r`. The action buttons stand in one row with Close; "Save as default" no longer exists. Depends also on O-150. |

## 11. Order of work and conflicts

1. **O-142** merges now.
2. **O-143**, then **O-145**. The second is short and touches one Settings file (`sound_rows.rs`).
3. **O-146**, then **O-147**.
4. **O-150**, then O-117, O-119 and P6-10, one after another.
5. **O-149**, then **O-148**, after O-147.
6. **P7-44**, then **O-144** and P7-21.
7. **O-151** and **O-152** at any time, with the limits below.

| Shared files | Cards | Rule |
|---|---|---|
| `screens/settings/**`, `locales/*/settings.toml` | O-143, O-145, O-146, O-147, O-148, O-149, P7-44, O-144, P7-21, O-117, P6-10 | One at a time |
| `quick_options.rs`, `quick_sound.rs`, `app/quick.rs` | O-142, O-145, O-146, O-147, O-150, O-117, O-119, P6-10 | One at a time |
| `app/**`, `widgets/overlay/**` | O-150, O-151, P7-19, P7-21 | O-151 not together with O-150 |
| `src/audio/**` | P7-37 to P7-44, O-144 | O-144 after P7-43, which replaces the output |
| `src/storage/**` | O-152 | No conflict found |

**Tests that will change:**

- Settings: the tests in `screens/settings/tabs.rs`, and `tabs.rs`, `sound.rs`, `groups.rs`, `unavailable.rs`, `interface.rs`, `low_vision.rs`, `window_size.rs` and `footer.rs` in `screens/settings/tests/`.
- Quick options: `quick.rs`, `quick_look.rs` and `quick_off.rs` in `screens/board/tests/`, and `app/quick_sound_tests.rs`.

**If the owner says no to the combined row (question 3):** drop O-146. O-147 then also blocks each level row under its
switch, and depends on O-143 and O-145. The Sound tab keeps 19 rows, and about 20 after P7-44, which fills 100 × 30.

## 12. Questions for the owner

1. **Should every change in quick options be saved for all games at once?** This replaces "this game only" and "Save as default", your rule of 2026-11-19. *Recommended: yes.* Today a change made in Settings does not reach a paused game.
2. **Five tabs (Popular, Cards, Screen, Sound, Gameplay), or four with one "Appearance"?** *Recommended: five.* No tab then scrolls in the smallest window.
3. **May the switch and the volume share one row?** Enter switches, the arrows set the level, digits type an exact value. You asked for a greyed and skipped volume row; here that row no longer exists. *Recommended: yes.*
4. **Is "Brzmienie: Łagodne / Retro" right instead of "Styl dźwięku: Default / Retro"?** *Recommended: yes.* It separates how things sound from which music plays.
5. **One row "Celebracja wygranej: Losowa / Werbel / Fanfary", and at least one genre always on?** *Recommended: yes to both.* Music is then silent only when you switch it or the sound off.
6. **Two open game windows: protect only the settings, and let the last window own the saved game?** *Recommended: yes*, as a small low-priority card.
