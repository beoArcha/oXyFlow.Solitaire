# TUI (`oxysol-tui`)

The interface package: what it receives from the application, how input becomes actions, and how
every screen, panel, setting and text behaves. Part of the [architecture contract](README.md).

## Contents

- [Module layers](#module-layers)
- [Public API](#public-api)
  - [Audio channels (P7-14, T-54)](#audio-channels-p7-14-t-54)
- [Input, events and modals](#input-events-and-modals)
  - [Flow](#flow)
  - [Events and notifications (`events/`)](#events-and-notifications-events)
  - [Achievements screen (`screens/achievements.rs`, O-159)](#achievements-screen-screensachievementsrs-o-159)
  - [Modals](#modals)
  - [Focus (P3-17)](#focus-p3-17)
  - [Key lines, buttons and headings (`widgets/controls/`)](#key-lines-buttons-and-headings-widgetscontrols)
- [Menus and help](#menus-and-help)
  - [Docked help window (P3-28)](#docked-help-window-p3-28)
  - [Language selector (P3-37)](#language-selector-p3-37)
  - [New game from seed (P5-06, T-49)](#new-game-from-seed-p5-06-t-49)
  - [How to play (P3-10, O-14, O-15)](#how-to-play-p3-10-o-14-o-15)
- [Board guidance and the moves panel](#board-guidance-and-the-moves-panel)
  - [Board guidance (P3-11)](#board-guidance-p3-11)
  - [Possible moves panel (P3-26)](#possible-moves-panel-p3-26)
- [Settings](#settings)
  - [Settings values and arrows (P3-24 part 2)](#settings-values-and-arrows-p3-24-part-2)
  - [Aids and quick options (P3-27, T-56, O-150, O-117)](#aids-and-quick-options-p3-27-t-56-o-150-o-117)
  - [Settings tabs and preview (P3-29, O-103, O-143, O-146, O-147)](#settings-tabs-and-preview-p3-29-o-103-o-143-o-146-o-147)
  - [Zoom (P3-16, R-24)](#zoom-p3-16-r-24)
- [Counters, solver questions and statistics](#counters-solver-questions-and-statistics)
  - [Board counters, no-undo mode and seed copying (P3-12)](#board-counters-no-undo-mode-and-seed-copying-p3-12)
  - [Winnable deals (P3-20)](#winnable-deals-p3-20)
  - [Winnable check in play (O-115, T-47, T-67)](#winnable-check-in-play-o-115-t-47-t-67)
  - [Best move / super hint (P8-32, T-70)](#best-move--super-hint-p8-32-t-70)
  - [Assist counters (P4-06)](#assist-counters-p4-06)
  - [Statistics (P4-04)](#statistics-p4-04)
- [Failures and small terminals](#failures-and-small-terminals)
  - [Storage failures](#storage-failures)
  - [Too small](#too-small)
- [Texts and languages](#texts-and-languages)
  - [Localization](#localization)
  - [Locales (O-41, T-36)](#locales-o-41-t-36)
  - [Plurals](#plurals)
  - [Text width (P9-16, T-62)](#text-width-p9-16-t-62)
  - [Adding or translating a locale](#adding-or-translating-a-locale)
- [Board interaction and layout](#board-interaction-and-layout)
  - [Board interaction is shared by all games](#board-interaction-is-shared-by-all-games)
  - [Board controller (`screens/board/`)](#board-controller-screensboard)
  - [Auto-finish (P3-19)](#auto-finish-p3-19)
  - [Geometry](#geometry)
- [Themes and cards](#themes-and-cards)
  - [Themes](#themes)
  - [Low-vision mode (P3-34)](#low-vision-mode-p3-34)
  - [Readable card faces (P3-14, replaces the P3-13 pixel font)](#readable-card-faces-p3-14-replaces-the-p3-13-pixel-font)
  - [Card rendering (P5-02)](#card-rendering-p5-02)
- [Terminal, accessibility, clock and autosave](#terminal-accessibility-clock-and-autosave)
  - [Terminal capabilities](#terminal-capabilities)
  - [Accessibility](#accessibility)
  - [Clock](#clock)
  - [Autosave (P4-03)](#autosave-p4-03)

## Module layers

The modules directly under `crates/tui/src` form no import cycle. A module may use the rows above its own, never a
row below; inside a row the imports go one way too. `tests/architecture` fails on any cycle; the order of the rows is
kept by review.

| Layer | Modules | What it holds |
|---|---|---|
| Leaves | `action`, `caps`, `clipboard`, `clock`, `dialog`, `export`, `glyph_mode`, `i18n`, `layout`, `solver`, `text`, `wgl4` | Types, texts and geometry that use no other module of the package |
| Helpers | `announce`, `board_entries`, `input`, `mouse`, `theme`, `celebration`, `trace`, `click_targets`, `audio`, `card_style` | The key table, themes, sound interface and card styles; `trace` and `click_targets` under feature `dev` |
| Settings and looks | `settings`, `glyphs` | What the player can change, with the rules of the sound rows and the aids, and the signs drawn |
| Facts | `console`, `game_ui`, `storage`, `events` | The console, how each game is presented, what is saved, and what happened in the game |
| Contract with `App` | `effect`, `view` | `Effect`, what a screen or dialog asks for, and `ViewCtx`, what it may read |
| Widgets | `widgets` | Everything drawn by more than one screen, the dialogs and the focus ring |
| Screens | `screens` | One module per screen |
| Application | `app`, then `terminal`, then `test_doubles`, then `headless` | The state and its loop; `headless` and its `test_doubles` under feature `dev` |

## Public API

`crates/tui/src/lib.rs` re-exports at the crate root the application shell, terminal runner,
display and service contracts, and (under feature `dev`) the headless testing harness. Multi-item
value areas (`audio`, `caps`, `i18n`, `settings`, `theme`, and `site` under `dev`) keep small
curated modules whose internal items stay `pub(crate)` or private; every other top-level module
is private, and `lib.rs` has no glob re-exports (`tests/architecture` enforces both).

```rust
pub struct Deps {
    pub storage: Box<dyn Storage>,
    pub audio: Box<dyn Audio>,
    pub clipboard: Box<dyn Clipboard>,
    pub exporter: Box<dyn Exporter>,      // writes the export of the game (P8-40); the TUI never sees a file
    pub caps: TerminalCaps,
    pub seeds: Box<dyn FnMut() -> u64>,   // fresh seed for "New game"; a typed seed bypasses it
    pub unix_ms: Box<dyn FnMut() -> i64>, // UTC now in Unix milliseconds for achievement dates; the binary reads the system clock, a headless run its virtual clock
    pub celebration_seed: u64,            // entertainment RNG seed for win celebrations (T-54)
    pub start_seed: Option<u64>,          // `--seed`: the main menu opens on the games dealt from it
    pub start_game: Option<Variant>,      // `--game`: dealt at once at the end of `App::new`
    pub start_locale: Option<Locale>,     // `--lang`: the language of this run only
    pub start_ascii: bool,                // `--ascii`: this run draws ASCII, the stored symbols stay
    pub version: &'static str,            // effective version (T-21), computed by the root `build.rs`
    pub sound_styles: Vec<StyleInfo>,     // every embedded sound style, in order (id + name from style.toml)
    pub user_theme: UserTheme,            // optional `theme.toml` in `AppPaths::data_dir()`, loaded once at start
    pub solver: Box<dyn Solver>,          // checks deals off the UI thread (P3-20)
    pub display: DisplayDeps,             // console (O-16, P3-16): `Box<dyn ConsoleDisplay>`, `DisplayFacts { owns_window, kind, flag }`, `Box<dyn ConsoleFont>`, `priority: PriorityDeps`
    pub zone: Zone,                       // statistics history (O-97): `Zone::Local { minutes }` = the system's offset from UTC, or `Zone::Utc` when it is unknown
    pub catalog: Catalog,                 // the families the menu and the statistics walk over (P8-85); the binary hands in `Catalog::STANDARD`
}
pub enum Input { Key(KeyEvent), Mouse(MouseEvent), Paste(String), Resize(u16, u16), Tick }
pub enum Screen { MainMenu, GameSelect, Board, Settings, Stats, Achievements }
pub enum Modal { Help(HelpWindow), Guide(GuideWindow), Moves(MovesWindow), Quick(QuickOptions), Player(PlayerWindow), Win(WinDialog), Text(TextDialog) }
pub enum TextDialog { Pause { restart_focused: bool }, Confirm { prompt, on_yes: Box<Effect>, on_no: Option<Box<Effect>>, yes_focused }, GraphicsCheck(GraphicsCheck), Alert { message }, Search(SearchProgress), NoMoves { can_undo: bool, focus: usize }, NoWin { can_undo: bool, focus: usize } }
pub struct WinDialog { pub focus: usize, pub summary: WinSummary, pub best: PersonalBest, pub celebration: CelebrationId, pub win: WinState }

impl App {
    pub fn new(deps: Deps, now: Instant) -> Self;           // loads settings and the saved game from `Storage`, starting at the caller's time
    pub fn handle(&mut self, input: Input, now: Instant);
    pub fn draw(&mut self, frame: &mut Frame);
    pub fn should_quit(&self) -> bool;
    pub fn now(&self) -> Instant;                           // the time given to `App::new`, or the last input once one arrived; a test clock starts here
    #[cfg(feature = "dev")]
    pub fn snapshot(&self) -> UiSnapshot;                    // read-only, serializable UI state snapshot (T-42)
}
pub trait Clock { fn now(&self) -> Instant; }                // `SystemClock` in every build; `VirtualClock` under `dev`
pub fn run(deps: Deps, on_game_mode: impl FnOnce()) -> Result<(), TuiError>;   // terminal.rs: raw mode, alternate screen, mouse, bracketed paste where crossterm reads it (not Windows), event loop with `SystemClock`; `on_game_mode` is called once in game mode, before the first frame
pub fn restore_terminal() -> Vec<RestoreFailure>;   // best effort, only in game mode and only once; turns bracketed paste (where it was on), mouse capture, the alternate screen and raw mode off; returns the failed steps and logs nothing; the panic hook calls it, a Drop guard does the same on every exit path of `run`
pub enum TuiError { Io(std::io::Error) }
pub struct RestoreFailure { pub step: &'static str, pub error: std::io::Error }

pub trait Storage {
    fn load_settings(&self) -> Result<Option<Settings>, StorageError>;
    fn stored_seasons(&self) -> Result<Option<Seasons>, StorageError>;
    fn save_settings(&mut self, settings: &Settings) -> Result<(), StorageError>;
    fn load_game(&self) -> Result<Option<SavedGame>, StorageError>;
    fn load_saved_game(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError>;
    fn saved_games(&self) -> Result<Vec<StoredGame>, StorageError>;
    fn save_game(&mut self, game: &SavedGame) -> Result<(), StorageError>;
    fn clear_game(&mut self) -> Result<(), StorageError>;
    fn clear_saved_game(&mut self, variant: Variant, id: GameId) -> Result<(), StorageError>;
    fn start_game(&mut self, variant: Variant, seed: u64, options: GameOptions, undo_allowed: bool) -> Result<GameId, StorageError>;  // history row; `GameRecord::options`, SQLite `games.options` JSON (default '{}')
    fn finish_game(&mut self, id: GameId, outcome: Outcome, elapsed_ms: u64, moves: u32) -> Result<(), StorageError>;
    fn record_restart(&mut self, id: GameId) -> Result<(), StorageError>;   // +1 restart of a game without undo (P4-05)
    fn record_assist(&mut self, id: GameId, assist: AssistCounters) -> Result<(), StorageError>;   // replaces the assist counters (P4-06)
    fn record_proof(&mut self, id: GameId, proof: Proof) -> Result<(), StorageError>;   // winnability of a history row (P3-20)
    fn history(&self) -> Result<Vec<GameRecord>, StorageError>;   // non-deleted rows, oldest first
    fn game_counters(&self, id: GameId) -> Result<Option<GameCounters>, StorageError>;   // one non-deleted row; None when missing or deleted
    fn best_win(&self, variant: Variant, undo_allowed: bool, exclude_id: GameId) -> Result<(Option<u64>, Option<u32>), StorageError>;   // shortest time and fewest moves over the non-deleted won rows of variant and undo mode, without exclude_id; each None when no such win has that value
    fn clear_history(&mut self) -> Result<(), StorageError>;      // soft-deletes history rows (O-120); saved_games, counters and achievements stay
    fn apply_counters(&mut self, changes: &[CounterChange]) -> Result<Counters, StorageError>;   // atomic batch in one transaction; returns new values of changed keys
    fn counters(&self) -> Result<Counters, StorageError>;         // all stored counters; unknown keys stay
    fn earned_achievements(&self) -> Result<Vec<EarnedAchievement>, StorageError>;   // oldest first; unknown ids stay
    fn record_achievement(&mut self, id: &str, earned_at_ms: i64) -> Result<bool, StorageError>;   // caller clock; INSERT OR IGNORE, true when newly recorded
}
pub struct EarnedAchievement { pub id: String, pub earned_at_ms: i64 }
pub struct GameId(pub i64);
pub enum Outcome { Won, Abandoned }
pub struct GameRecord {                   // one history row
    pub id: GameId, pub variant: Variant, pub seed: u64, pub options: GameOptions,
    pub started_at_ms: i64, pub finished_at_ms: Option<i64>,        // UTC, Unix milliseconds
    pub outcome: Option<Outcome>, pub elapsed_ms: Option<u64>,      // None while the game is open
    pub moves: Option<u32>,               // None for rows written before schema v2
    pub undo_allowed: bool,               // the undo mode of the game (P3-12)
    pub proof: Option<Proof>,             // what the solver said about the deal; None while unchecked (P3-20)
    pub counters: GameCounters,           // per-game counters (P4-05); later counters are new fields, the trait stays
}
pub struct GameCounters { pub restarts: u32, pub assist: AssistCounters }   // restarts of a game without undo; 0 for older rows and for games with undo
pub struct SavedGame { pub id: GameId, pub record: SessionRecord, pub elapsed_ms: u64, pub undo_allowed: bool }  // serde default true
pub struct StoredGame { pub variant: Option<Variant>, pub id: GameId, pub game: Result<SavedGame, StorageError> }  // one row of saved_games, newest save first
pub enum StorageError {
    Io(std::io::Error),                              // file-level failure
    Corrupt { reason: String },                      // unreadable data (the app renames the file)
    Incompatible { found: u32, supported: u32 },     // schema newer than this build
    Backend { message: String },                     // any other backend failure, e.g. a rusqlite error
}
pub struct MemoryStorage { pub settings, pub saved: SavedDeals, pub history, pub counters, pub achievements, pub failing }   // test double and fallback

pub enum SoundCue { CardPick, CardPlace, CardFlip, StockDeal, Illegal, Undo, Hint, Celebration(CelebrationId), MenuMove, MenuSelect,
                    MenuOpen, MenuBack, MenuToggle, MenuStep(AudioChannel), MenuUnavailable }   // MenuStep names the adjusted channel
pub enum AudioChannel { GameMusic, MenuMusic, WinMusic, Effects }
pub enum MusicGenre { Jazz, Pop, Electro, Calm, Holiday, Carnival, Valentine }  // audio.genre.<id>; Holiday is winter carols, Carnival is carnival music, Valentine is Valentine's Day music
pub struct MusicGenres { pub jazz: bool, pub pop: bool, pub electro: bool, pub calm: bool, pub holiday: bool, pub carnival: bool, pub valentine: bool } // at least one true
pub struct ChannelSettings { pub enabled: bool, pub level: u8 }                 // level clamped to 0..=100
pub struct AudioOptions { pub enabled: bool, pub master: u8, pub game_music: ChannelSettings, pub menu_music: ChannelSettings,
                          pub win_music: ChannelSettings, pub effects: ChannelSettings,
                          pub genres: MusicGenres, pub fades_on_win: bool, pub equalizer: EqualizerOptions }     // defaults: settings/defaults.rs
pub struct AudioSettings { pub style: String, pub audio: AudioOptions }
pub enum AudioStatus { Ready, RemoteSession, NotBuilt, NoDevice, StyleFailed }   // why sound is or is not available
pub struct StyleInfo { pub id: String, pub name: String }                        // a sound style the settings offer
pub struct PieceInfo { pub id: String, pub title: String, pub tags: Vec<String>, pub length: Duration }   // a music or win piece of the library
pub enum SoundSample { Overall, Win(CelebrationFamilies), Music(MusicGenres), Genre(MusicGenre), FadeOnWin { genres: MusicGenres, families: CelebrationFamilies } }   // what the Sound tab lets the player hear
pub trait Audio {
    fn status(&self) -> AudioStatus;                     // the only status that plays is `Ready`
    fn available(&self) -> bool;                         // provided: `status() == Ready`
    fn configure(&mut self, settings: &AudioSettings);   // style, master, channel switches/levels, genres, place
    fn play(&mut self, cue: SoundCue);
    fn stop(&mut self, channel: AudioChannel);           // stop now, without changing the channel settings
    fn start_sample(&mut self, _sample: SoundSample) {}  // default empty; replaces the running sample, ignores the switches
    fn play_piece(&mut self, _id: &str) {}               // default empty; a whole piece as a sample that is not cut, for the player window
    fn seek_piece(&mut self, _position: Duration) {}     // default empty; moves the playing whole piece to a position (past the end finishes it)
    fn set_piece_speed(&mut self, _percent: u8) {}       // default empty; 50..=150 % for the player window only; game music stays 100 %
    fn piece_position(&self) -> Option<Duration> { None } // default None; how much of that piece has played, as of the last tick
    fn hold_music(&mut self, _held: bool) {}             // default empty; the background music stays silent while held
    fn stop_sample(&mut self) {}                         // default empty; ends the sample or the whole piece
    fn sample_playing(&self) -> bool;                    // default false; a sample or a piece also ends by itself and with the device
    fn pieces(&self) -> &[PieceInfo] { &[] }             // default empty; the library's music and win pieces in manifest order
    fn playing_piece(&self) -> Option<&str> { None }     // default None; the id of the whole piece that plays or that the running sample names
    fn set_in_game(&mut self, _in_game: bool) {}         // default empty; App updates on screen changes
    fn tick(&mut self, _now: Instant) {}                 // default empty; called on Input::Tick to reopen a lost device
}
pub struct NullAudio { status: AudioStatus }             // silent; reports the status it was built with (`NullAudio::new`)

pub trait Clipboard {
    fn copy(&mut self, text: &str) -> Result<(), ClipboardError>;
}
pub enum ClipboardError { Unavailable, Io(std::io::Error) }
pub struct NullClipboard;                                // every copy fails with Unavailable
```

### Audio channels (P7-14, T-54)

`SoundCue::channel` assigns `Celebration(_)` to `WinMusic` and every other cue — board cues, menu cues and all
`MenuStep(_)` cues — to `Effects`; no cue belongs to more than one channel. `app/menu_cues.rs` emits the menu cues
(O-151): `App::handle` compares what the player sees before and after one key press, mouse press, drag or wheel turn that
reaches a menu (any screen but the board, or a dialog taking the keys), and plays at most one cue, never for a mouse
move, a key release, typed text, Backspace in a text field or a board input. The first that fits wins (P7-19):
1. The place changed: a dialog, a screen, a deeper main-menu view or a Settings tab opened is `MenuOpen`; going back to
   the main menu or its parent view, or closing a dialog, is `MenuBack`. Entering a game, and a button that closes its
   dialog and acts or changes a setting, are `MenuSelect`. A new language closes its list with the cue of rule 2.
2. A setting changed: a level is `MenuStep` of its channel (`Menu` for the master level), a switch, a favourite or a
   folded group is `MenuToggle`, "Not now" on the low vision offer is `MenuBack`, any other value is `MenuStep(Menu)`.
3. A button or row acted: `MenuSelect`.
4. A search or a typed level was closed without a change: `MenuBack`.
5. The focus moved: `MenuMove`.
6. The screen or dialog refused the input (an inert row, a disabled action): `MenuUnavailable`. Each of them notes its
   own refusals, and `App` takes the note after the input.

New settings reach `Audio::configure` before the cue, so a step sounds at the new level and a channel that is off stays
silent. On a win, `BoardScreen::settle` only
requests `DialogRequest::Win`; `App` builds `Modal::win()`, chooses one `CelebrationId` from `Settings::win_families()`
(treating an empty set as `CelebrationFamilies::CLASSIC`), avoiding immediate repeats using the injected `celebration_seed`
independently of deal seeds and audio availability, and plays `SoundCue::Celebration(id)` once on the `Win` channel.
Every celebration has its own file under `assets/audio/win/`; a test fails when one is missing.
A celebration may follow its piece (`CelebrationSpec::pace`, `Pace::Music`): each frame has its own time, the last one stands until the piece ends, and
the event loop waits for input only until the next change (`App::wait_for_input`) instead of a whole interface tick.
The mixer applies the owning channel's level (plus the existing 0.5 music trim), then master, then soft clipping. Switching a channel off and
`Audio::stop` stop only that channel. `Settings::audio` is the nested `AudioOptions` with maximum volume (`master`) and
the four content channels (`game_music`, `menu_music`, `win_music`, `effects`), and is the only runtime audio
state. `AudioOptions::enabled` switches all sound; the master level keeps the player's value
while it is off, and `Settings::audio` hands master 0 while it is off, so the audio output and every other consumer
of `AudioSettings` see silence without a second check; the mixer in `oxysol-audio` gets only
the levels made from them. A player who upgrades keeps the sound they had: what a save does not name loads as it was when the save
was made, not as the default of a new player. These older values stand in `audio/file.rs` (`before`), and the moves panel of such a save in
`settings/file.rs`. A save without `enabled` loads as sound on when its master level is above 0, else as sound off at the older master level.
Loading a pre-P7-18 save
reconstructs master from `volume`, the former effects switches from `cues`, the music
switch from `music`, and every channel level as 100; older four-channel saves map `music` to `game_music` (and to `menu_music`
with `enabled` only when `music_place` is `everywhere`), `win` to `win_music`, and merge `game` and `menu` into `effects` with
`enabled = game.enabled && menu.enabled` and `level = min(game.level, 2 * menu.level)` (matching the 50 % `interface` tag trim
so no channel is ever louder than before and what was off stays off). Any saved file that carries `music_place = "in_game_only"` (including one written by part a) forces `menu_music.enabled = false` while keeping its level. Saving writes only the new nested fields, never legacy, older channel or `music_place` fields.
A partial channel object takes the same older switch and level as a missing one. No SQLite
migration is needed.

*Defaults (T-112):* every default value of the settings stands once, in `settings/defaults.rs`, as a table by group (look, cards, screen,
sound, play, rules, export, computer); this document names no values. `Settings::for_caps(caps)` is the first start in a terminal (the
table, with ASCII symbols where there is no Unicode) and `Settings::reset(caps)` is the same settings for a player who starts over. A
reset keeps what is not a preference: the language, low vision, the starred games, the folded groups, the answered low-vision offer and
the confirmed card font. It turns every season off. While low vision is on, a reset applies its preset anew over the defaults, with the larger console font only
where a size is set. A start without stored settings saves the ones it begins with (`app/build/stored_state.rs`): the defaults, or, when
the storage already holds a game, `Settings::for_upgrade(caps)`, which is what the reader makes of an empty save. The rule options are named there but belong to the engine (`GameOptions::DEFAULT`). Whoever changes a default names the older
value in the reader of the saves.

## Input, events and modals

### Flow

Terminal event → `input` maps it to a semantic `Action` → `App` hands key and action to the
current screen (or to the open modal) → the screen returns an `Effect` (`effect.rs`: `None`, `Goto`, `Start`, `Replay`, `SearchStep`, `Resume`,
`Restart`, `SameSeed`, `GiveUp(Box<Effect>)` (the player agreed to lose the unfinished game), `Apply(Settings)`, `ResetSettings`, `Open(DialogRequest<Effect>)`, `CardSize(CardSizeSetting)`, `Board(BoardInput)`, `HowToPlay`, `Listen`, `CopySeed { variant, seed }`, `Export`, `Winnable`, `CheckWinnable(Vec<CheckTarget>)`, `ClearHistory`, `Quit`; `Start` is
`{ variant, seed: Option<u64>, undo_allowed: bool }`; `Replay` is `{ variant, seed, options, undo_allowed }`) → `App` applies it, turning each `DialogRequest` (`dialog.rs`: `Help`, `Guide`, `Moves`, `QuickOptions`, `Player`, `Win`, `Pause`, `Confirm`, `Alert`, `NoMoves`, `NoWin`) into a `Modal` (`widgets::overlay::Modal`) without screens or dialogs building modal state themselves. Screens read a `ViewCtx` (`view.rs`: `theme`, `glyphs`,
`settings`, `caps`, `audio_status`, `sound_styles`, `saved: Option<SavedSummary>` (variant, elapsed, moves of the most recently saved game, for the Resume row), `waiting_games: &'a [Variant]` (all variants with a waiting deal, for the game list mark), `pointer`, clock instant `now`, `font: FontFacts`, active `notice`, `latest_achievement`, `playing_sample: Option<PlayingSample>`) and never change shared state or call `Storage` themselves.

### Events and notifications (`events/`)

`AppEvent` (`GameStarted { variant }`, `GameWon { variant, restarted, without_help }`, `GameRestarted { variant }`, `GameAbandoned { variant, moved }`) is collected while `App::apply` and `App::sync_board` run, then dispatched synchronously once at the end of `App::handle` through `Dispatcher` in registration order to `Observer`s (`on_event(&mut self, event: &AppEvent, out: &mut Outbox)`): `LogObserver`, `CounterObserver`, and `AchievementObserver` (sharing `App`'s storage handle via `SharedStorage = Rc<RefCell<Box<dyn Storage>>>`, without overlapping borrows). Observers never call other observers and write notices into `Outbox`, which `App` drains after dispatching into `NoticeQueue`. `LogObserver` logs every `AppEvent` at `debug` and `notice_shown` logs each visible `Notice` at `info`, without personal data. `CounterObserver` maps each `AppEvent` to counter updates (`GameStarted` → `games_started` and `started.<name>` +1; `GameWon` → `wins`, `won.<name>`, `win_streak` +1, `best_win_streak` max, `wins_after_restart` +1 if `restarted`, and `wins_without_help` +1 if `without_help` (O-160); `GameRestarted` → `restarts` +1; `GameAbandoned { moved: true, .. }` → `win_streak` to 0) and applies them through `Storage::apply_counters`. `AchievementObserver` checks `oxysol_core::achievements::check` against the updated counters, records newly earned achievements once via `Storage::record_achievement`, logs each new unlock at `info`, and pushes one `Notice` (`achievements.notice.earned`) with the achievement's icon and localized name into `Outbox`; storage errors are logged once per observer without interrupting play. Each `Notice` (`Icon { unicode, ascii }`, localization key with arguments, `NOTICE_DURATION` = 4 s) waits in FIFO order and is rendered via `ViewCtx::notice` in `Token::Success` at the right end of the board `Now:` row (yielding to an active last event and reappearing once that event clears while its time lasts, and giving way before cutting `Now:`'s shortest wording; after a win the board records no last-move event, so every notice of that win is visible for its time behind the win dialog, QA-R3-01) and at the right end of the main menu footer row (muted there, replacing `menu.version` while active; a notice too long to stand whole beside the keys takes the free row above them, centred, and the footer row stays as it is). `AchievementObserver` also puts each newly recorded achievement into the `Outbox` as the latest; `App` keeps it (`latest_earned`: newest `earned_at_ms` among the ids this build knows, on a tie the later one in `REGISTRY`, unknown ids skipped; read once from `Storage::earned_achievements()` at start, a read error logged once and showing nothing) and hands it to screens as `ViewCtx::latest_achievement`, resolved to icon and name only when drawn. The menu (`screens/main_menu/render.rs`) and the board (`screens/board/latest.rs`: right end of the Compact header row in the columns the facts leave, one cell before the right edge of the row, and on the `Game` compartment heading row between its heading and the new game button at Standard and Wide) draw it in `Token::Success`, whole or not at all, as the first thing dropped when there is no room; it never moves, shortens or wraps another text and is information only (no focus, click or key). The board corner waits while a notice is active (`ViewCtx::notice`), so a new achievement is shown once in the message at the bottom and then in the corner once that message is gone.

### Achievements screen (`screens/achievements.rs`, O-159)

Opened from the main menu (`menu.achievements`), receives `Storage::earned_achievements()` when navigated to, and lists every entry of `oxysol_core::achievements::REGISTRY` with its sign (its WGL4 Unicode / printable ASCII icon when earned via `Glyphs::achievement_sign`, `·` / `-` via `Glyphs::achievement_unearned` when not yet earned), localized name, condition, and earned date/time (`stats::format_date_time` in `Zone`) or `achievements.status.not_yet`; earned rows render in `Token::Success` + `Token::Text` and unearned rows in `Token::TextMuted`; the status column reserves the width of a date from the start, so the table never moves when a date replaces the not-yet words (QA-R1-04). Supports keyboard (`Up`/`Down`, `PageUp`/`PageDown`, `Home`/`End`, `Tab`/`Shift+Tab` between the list and the Back button, `Esc`) and mouse (wheel, row click, scrollbar click/drag, the Back button, the key line). On a window taller than the list the table takes only its own rows, the Back button follows it and the spare rows stand above the table and below the button, so the table stands in the middle; the title stays in the first row and the key line in the last.
The key table `KEY_TABLE` in `input/table/bindings.rs` (re-exported from `input.rs`) is the single source for scoped key mapping (`Scope::Global` or `Scope::Screens`), the help overlay (`sections_for`) and the footer (`action_for_key_in`); `Action` wraps `Nav` (shared navigation/global commands), `DockCommand`, `BoardCommand`, `GameSelectCommand`, `SettingsCommand`, `StatsCommand` and `WorkCommand`, and `App` projects `Action` into each screen's own input enum (`MainMenuInput`, `GameSelectInput`, `BoardInput`, `SettingsInput`, `StatsInput`, `Nav`) so screen and window handlers match exhaustively with no dead arms from other screens; while a modal or confirm layer holds keys, `action_for_overlay_key` adds overlay navigation (`PageUp`, `PageDown`, `Home`, `End`, `Left`, `Right`) without listing them on screens where they do nothing;
each screen with a key line builds a `KeyLine` for the element with the focus: it lists only the keys that work there, each labelled in
that screen's words (main menu: `Enter: Open`, `Esc: Quit`; settings: `Left/Right/Enter: Change`, on a sound row `Left/Right: Change` and `Enter: On/Off`).
The key names always come from the key table, never from the locale texts, and a line that is too narrow gives way by rule 8 of
"Key lines, buttons and headings"; what it drops remains listed in the help window.
`Nav::ForceQuit` (Ctrl+C) is handled by `App` on every screen before anything else: it opens
the quit question above every window and quits at once when that question is already open;
`Nav::Quit` (`q`) is handled once beside `Help` and `Rules` outside text fields and opens the same `quit_asked` question on every screen, and over a window that takes the keys or a running search for a winnable deal, because neither has a text field; in the main menu's own quit question, while it is visible, it does nothing; beneath the size notice the notice draws that question itself, so both keys ask there too; a key release maps to nothing.
Before the lookup `input::without_caps_lock` takes the case of a letter from Shift, so shortcuts work with Caps Lock on;
typed text keeps its case. A Unix terminal reports only the letter, so there `r`, `w` and `x` with Caps Lock on still act
as `R`, `W` and `X` (O-156).
A screen that types text reports it through `captures_text` (the typing page of the seed screen, and the game search): then a typed
character is text and not a global shortcut (`?` Help, `i` Rules), while F1 and Ctrl+C still work. Settings does
the same while a sound row's typed field is open.
`terminal::translate` maps `Event::Paste(text)` to `Input::Paste(String)`. `App::handle` hands a paste only to the
main menu's seed typing page while the field has the focus, no modal holds the keys, the quit question is closed and the
terminal is large enough; every other screen ignores it. A bracketed paste is parsed as one deal or plain seed, and on
Windows (where crossterm never reports `Event::Paste`) a key-by-key paste is the only way: it builds the same text
through a 500 ms wait, letters that can begin a variant key stay in an unseen pending buffer until the line completes or
the wait ends, and `Input::Tick` calls `on_tick(now)` on the active screen so the timeout message is drawn without
another key. Enter, Tab, arrow keys, a click or a timeout end the wait; Backspace removes the last waiting letter.
Control characters, several lines, text longer than 64 characters and unknown game names are refused with
`menu.seed.error_not_numeric` (or `menu.seed.error_out_of_range`), change nothing and start nothing. A key-by-key deal
replaces the field text as a bracketed paste does; after a refused key-by-key letter the rest of that fast key burst
(keys within 100 ms of each other) is dropped and the message stays, while keys typed later work as before, and a fast
line end after a key-by-key deal is refused like a pasted control character. Bracketed paste is switched on where
crossterm reads it (not Windows) when game mode begins; a refused enable is logged and the game goes on, and the restore
steps switch the mode off there on every way out: normal exit, error and panic.
`App` tells the board the terminal size (`BoardScreen::resize`) so cursor movement uses the drawn geometry.

### Modals

While a modal is open it takes all input, and the board clock stops. Screens and dialogs ask to open a modal
through `Effect::Open(DialogRequest<Effect>)` from the leaf module `dialog.rs`, and `App` builds the `Modal`
(`widgets::overlay::Modal`, re-exported as `oxysol_tui::Modal`) in `app/modal.rs`. `overlay::handle`
returns `None` (stay open) or `Some(effect)` (close, then apply). The seven text dialogs (pause, confirm,
graphics check, alert, search, no moves, no win) are the `TextDialog` sub-enum and share one size, drawing, focus
ring, Enter and Esc; the win screen is `WinDialog`. No window sees the board:
`screens/board/window_views.rs` makes the plain views they draw. `WinSummary` (the time, the moves and the variant of
the won game) is stored in the `WinDialog` when it opens, as the entries are in `MovesWindow`. `GuideContent` (the
owned data of `widgets::guide::Guide`, which the window wraps to its own width) and `QuickBoardView` change while their
window is open, so `App::draw` hands them to `overlay::draw` in every frame as a `BoardView`.
Centred dialogs draw through `dialog::draw_box`, which
clears the frame plus one cell of margin at its sides, so nothing under a dialog touches its left or right border
(P8-66). Every match on `Modal` and `TextDialog` is exhaustive,
so a new dialog cannot inherit a default. Ctrl+C and `q` are the keys `App::run` takes
before the modal layer, Ctrl+C before anything else and `q` once the size notice and the stop key are handled: each opens the quit question as a layer of its own (`App::overlays.quit_asked`, the focused
button), built as a `Modal::Text(TextDialog::Confirm)` only for its drawing and its answers (under the
size notice the notice draws the same question and its buttons instead), so the screen, the open window
and the board stay exactly as they were; `Esc`, `n` or "No" clears the layer, "Yes" or a second Ctrl+C quits.

### Focus (P3-17)

`Nav::FocusNext` (Tab) and `Nav::FocusPrevious` (Shift+Tab, `KeyCode::BackTab`) are
rows of `KEY_TABLE` (group Navigation), so the help window lists them. Every screen and dialog owns a focus
ring in reading order that wraps at both ends (`BannerInput` in the first-start low-vision banner also lets `Tab` and `Shift+Tab` exit back to the menu); `widgets/focus.rs` holds the shared step and marker.
Rings: main menu items, the low-vision offer (when shown), and the language selector (initial focus stays on the first item; `Tab` and `Shift+Tab` step between those parts while keeping the menu row, and the key line shows `Tab: Language` only while the next `Tab` goes straight to the language selector); New game from seed: its game list, then the seed options (type a seed, played seeds, random replay, difficulty levels); on the typing page the field, Continue, Back; game selection list (headings and variants), then the undo toggle and the winnable-deals toggle; settings
rows (by Up/Down within the active tab; Tab and Shift+Tab switch settings tabs, O-103); statistics list, Play again, Copy seed, Check, Check all, Back (`Left`/`Right` step between buttons when a button has focus, wrapping at both ends); the board's piles (Stock, Waste, Foundations,
Cells, tableau columns, then pyramid rows; `cursor::cycle`); the buttons of confirm, win, no moves, alert and pause
(Tab toggles the two-button dialogs). The help window walks its parts with Tab and Shift+Tab (see How to play). Enter and Space
press the focused element; Up/Down (lists) and Left/Right (value or button row) keep their meaning. Typed
digits reach the seed field only while it has the focus. The focused element carries the marker `►` (`>` in
ASCII) directly before its label and, for buttons, bold reverse video (`Theme::focused_button`, O-75; the form of a button is in the next section); `MenuList` draws the marker next to the label.

### Key lines, buttons and headings (`widgets/controls/`)

One form for each part, drawn by one widget, on every screen, in every window and in every question. The `Do:` row of the board keeps
its own labels: it is a sentence about the moment on the board and no key line. `tests/architecture/control_forms.rs` fails when
another file builds a key line or writes the frame of a button; it lists the two text fields and the `Do:` row with the reason.

| Part | Form | Drawn by |
|---|---|---|
| Key with its label | `Enter: Open`, keys that share a label `Up/Down: Choose` | `keys::KeyLine`, `keys::labelled` |
| Button | `[ Copy seed ]`, with a key of its own `[ c: Copy seed ]` | `button::Button` |
| Button with the focus | `► c: Copy seed ◄`, in ASCII `> c: Copy seed <`, in bold reverse video | `button::Button` |
| Title of a screen | bold accent, centred in the first row | `heading::draw_screen_title` |
| Title of a window | bold accent, at the left end of the top border, one space on each side | `heading::window_title` |
| Title of a section | bold accent, in a row of its own, at the left edge of the text it heads | `heading::draw_section` |

**Keys**

1. A key has one spelling: the name the key table gives it (`KeySpec::display`). A letter that needs Shift is `Shift+R`, never
   `R`. A key line and a button never take the name of a key from a locale text.
2. Arrows are words, because `►` and `◄` mean the focus. Only the list of keys in the help writes `Shift+↑` and `Shift+↓` with
   signs, because words would make the window wider than the smallest screen. No key line and no button names these two.
3. The punctuation between key and label comes from `common.keys.hint`, so French keeps its space before the colon. A label starts
   with a capital letter in the languages that have them.
4. Key names have the accent color, labels the muted one; three spaces stand between two entries. The colon and the spaces keep
   them apart without color.

**Key line**

5. The key line is one row, centred: the last row of a screen, and in a window the last row above the buttons. A window that has only
   text and buttons, such as a question or the pause, has none.
6. It names only keys that do something at the focused element. `Enter` is named after what it does there. A key that a button on
   the same screen or window names is not in the key line.
7. An entry with one key is a mouse target that does what the key does. An entry with several keys is not, except its part
   `Enter: Change` where Enter changes the value like the arrows (`KeyLine::sideways_and_enter`). Beside an open text
   field, where `?` is text, the line names the key that still works there, `F1: Help` (`KeyLine::one_beside_text`).
8. The order is: moving the choice, changing the value, moving the focus (`Tab`), `Enter`, other actions, help. A line that is
   too narrow drops the hints for moving first, from the left (`KeyLine::may_drop`). Where that is not enough,
   `Left/Right/Enter: Change` becomes `Enter: Change`: the arrows around the value, `◄ Soft ►`, still show the other two keys.
   `Enter`, the way back and other actions never go, and they fit at 100 columns in all languages. `Tab` never goes in the
   settings and in the game list, where nothing else on the screen names it.
9. A version, a notice or a scroll position may share the row of the key line (`KeyLine::draw_beside`). It is muted text at the
   right end, never in the key style. The key line stays centred in the whole row while both fit, then moves left, then drops
   entries by rule 8. The hint for scrolling names `Up/Down` only, so that it fits; the help lists the other scrolling keys. A notice
   that needs the whole row replaces the key line while it shows.

**Buttons**

10. Square brackets with a space inside are a button. Without the space they mark a value (`[On]`, an active tab) or a control of
    one sign (`[♪]`, `[-]`). The Close button of the guide window, of the possible moves and of the
    quick options names two keys, `[ g/Esc: Close ]`, `[ v/Esc: Close ]` and `[ o/Esc: Close ]`, because the key that opened the window
    closes it too.
11. A button is as wide with the focus as without it, and its whole width, frame included, is its mouse target. In a window a
    free column stands between the buttons and the border.
12. Buttons that do not fit in one row take two, three of them in the first. A word is not shortened to save the second row.
13. A click on a button moves the focus to it and presses it. Its key presses it and leaves the focus where it is. A click on the
    key line does the same as the key, the focus included.
14. A button under the pointer does not change; only the entries of a key line show the pointer, in reverse video. Reverse video
    on a button always means the focus.
15. A row with a key of its own shows it as a button does, without the frame: `t: Sound style`. The row takes the focus as a row
    and is not a button.
16. A button that cannot be used now is `( label )` in muted text, without its key and as wide as when it can be used. The focus skips
    it, and a click on its text only tells why and changes nothing: Mute now refuses, and the dock button shows the width that
    docking needs. The free cells beside the text are no mouse target. Previous and Next of the player are not such buttons: at an
    end of the list they keep their form and their focus and answer with a refusal, because one step back they work again and the
    focus must not jump away from the hand.

**Headings**

17. The names of the columns of a table are muted text, not a heading.
18. A heading never covers a position in the same row: the position keeps its columns and the heading is cut.

**Screen titles.** The title of a screen stands centred in the first row: Settings, the game list, the
seed pages, Statistics and Achievements do it so, and the seed pages keep it on every page. What stands
below the title may be centred in the remaining rows; the seed pages of a game centre their prompt,
field or list and message as one block between the title and the key line, and the key line stays in the
last row.
Two screens do not follow the title rule: the main menu has no title in the first row, its logo, list
and offer stand as one block in the middle of the rows above the key line, and the board has no screen
title, its game facts stand in the header row or in the `Game` compartment.

**Windows above and beside**

19. While a window or the quit question takes the keys of what lies under it, the key line there is empty and shows no pointer. The
    buttons there keep their width and show their word, centred, without the key.
20. The focused element there keeps its marker (`► ◄` on a button) and loses the reverse video, so one element at most looks
    focused. The same holds beside a docked window that has the keys. The one exception is the board: its cards show no focus while
    the docked help has the keys, because the marker of a card and its focus halo are one mark.
21. The title of the docked help stands at the left end of the top border like the title of a window. It is in reverse video while
    the window has the focus. Its key line shares a row with the scroll position by rule 9, and the Close button stands at the
    right end of the row below, because one row of 28 columns does not hold both in every language.

`accessibility_tests/one_form.rs` checks rules 1, 6 and 7 and the frames of the buttons on the windows and the statistics in every
language at 100 x 30, `accessibility_tests/one_form_screens.rs` the whole key line and the buttons of the other screens, `accessibility_tests/footer.rs` rule 13, `app/covered_keys_tests.rs` rules 19 and 20, and
`widgets/controls/tests.rs` the forms themselves. `widgets/overlay/footer_tests.rs` checks rule 9 and
`dock/hint_tests.rs` rule 21.

## Menus and help

### Docked help window (P3-28)

Only the help window (`Modal::Help`, `HowToPlay`, `CommandLine`, with its
tabs) docks; the Guide window and the confirm, pause, win and alert dialogs stay centred. `d` cycles the
placement centre → right → left, and so does a click on the placement button on the top border (`[ d: Dock: <side> ]`);
the choice is `Settings::help_dock`, saved at once. A docked window is a column at full
height, `overlay::dock::split_for`: its width is the room beyond the board's minimum width (`BOARD_MIN_WIDTH`),
between the active `DockScale`'s `min_width` and `max_width` (30 and 60 columns at the default `M` step; the
minimum is at least 30 columns at every step, so the footer fits whole), and
the rest of the screen (the board) draws beside it. Below the width that step needs for docking (the board's
minimum width plus its dock `min_width`; 130 columns at
`M`) it stays centred and a note names the remembered side and that width, taken from the scale
table, never from the translated text. Its footer row keeps one free cell at each border, the row above it holds the
key line (`F6: Focus`, a mouse target also while the board has the keys) and the visible range while the text scrolls, and
below the docking width the placement button in the centred title has the form of a button that cannot be used, `( Dock: <side> )`: a
click on it shows the note and leaves the choice as it is, while `d` still changes the remembered side. Its title shortens with the ellipsis of the glyph set
(`text.rs::clip_end`) before it reaches the placement button, keeping one border cell
between the title and the button, which stays whole. Its text is word-wrapped and scrolls by wrapped lines (`dock/dock_view.rs`); the
scroll is kept as an anchor instead of a line number (`widgets/overlay/scroll_anchor.rs`): the number of non-blank
characters (lead and text) in the rows above the first visible row, taken when the player scrolls (key, wheel or scroll
bar) and applied on a resize and on a change between docked and centred, for Rules, Command line and the docked Keys tab,
whose texts have the same non-blank characters in the same order in both forms. It is not recomputed on a resize, so a
dragged border does not make the text creep, and offset 0 stays 0. The centred Keys tab scrolls its two columns together,
which have no single order to count, so it keeps its offset, clamped; its lines do not rewrap. The centred Rules and
Command line tabs take the same anchor, and a Guide window is left alone because its text width cannot change on a resize
at a fixed interface size (every guide box fits the 100-column minimum terminal), so `GuideWindow::refresh` only clamps;
Keys is one column of topics whose shortcut rows have two columns (O-77): a 12-column key column and the
description beside it, wrapping under itself; a key longer than 10 characters, or a description word wider than its
column, puts the key on its own line and the description indented below. Keys: while it is open the board keeps the keys (its clock runs) until F6 gives the
window the focus (F6 again returns it); the window then takes Tab, Left/Right, Up/Down, PgUp/PgDn, Home/End,
Esc and Enter (close); `?` closes it from the board. While it has the focus the board beside it
draws no card focus, and the focused entry of the possible moves panel keeps its marker without the reverse video; the cursor and a picked
run stay marked and show their focus again with F6 (P8-66). The wheel and clicks over the window go to it, and a left press over it gives it the focus, which the wheel
and a pointer passing over it do not. Drags and the release belong to the side of the left press they follow, so a card let go
over the window goes back to its pile and a held scroll thumb follows the pointer past its edge; the arrows
of its tab and game rows and its Close button are clickable. Focus shows without colour: the title is in
reverse video and the Close button is `► Esc: Close ◄`. While the board keeps the keys, the docked border uses `Token::Border`
and the button is `[ Esc: Close ]`; both switch to focus styling (`Token::BorderFocus` and `focused_button()`) only
when `F6` or a click focuses the window. Where the placement button would leave the title no room for the name of the window,
it shows its key and the side alone, `[ d: right ]`.

### Language selector (P3-37)

The top-left corner of the main menu (`widgets/language_picker/`, state `LanguagePicker`,
drawn by `MainMenu::draw_items` last, over the logo area). `Tab` and `Shift+Tab` go between the items list, the low-vision
offer when shown, and the selector (keeping the menu row); `Up` from the first item reaches the selector, and `Down` from
the last reaches the offer when shown, else wraps to the first item. While a button of the low-vision offer has the focus,
the key line names Left/Right (Choose), Enter by the word of that button and `Esc: Back` (plus `Tab: Language` when focused on `Not now`). The low-vision offer's buttons name their own keys `y: Yes` and `n: Not now`, which answer from anywhere on the item page; the offer is not made when the theme is High Contrast already. The selector carries the marker and the focus style like any other.
Layout in Unicode with colors: `◄ [flag] ► ▼` over four rows (the flag is 4 × 2 cells of `▀` with foreground and background
from the 4 × 4 pixel grid of `i18n::flags::flag(locale)`, surrounded by a one-cell frame in the selector's text style so the
white stripes stay visible on light grounds, and the language code under the right arrow). In ASCII glyph mode or at
16 colors the code replaces the flag: `< EN > v` in ASCII, `◄ EN ► ▼` at 16 colors with Unicode. The side arrows are drawn only
while it has the focus and its list is closed; while the list is open the selector shows only the framed flag or code and no
arrows. Keys while it has the focus: Left/Right choose the previous/next
`Locale::offered()` entry (complete locales only, T-36), Enter and Space open the list, Down goes to the first menu item; in the open list Up/Down move, Enter chooses, Esc closes, and every
other key is swallowed. The key line follows: with the focus on the selector it names `Left/Right: Change`, `Tab: Menu` (back to the list), `Enter: Open`, Esc and Help, with the list open `Up/Down: Choose`, `Enter: Select` and `Esc: Close`. Mouse: a click on an arrow chooses or opens, a click on the flag or code gives it the focus, in the
open list a row chooses (hover and wheel move the highlight) and a click outside closes it without reaching what lies below.
The corner selector keeps its framed flag on its original rows; while the list is open it moves to the top of the area
so the list begins under its bottom row. A list entry is two rows tall: the flag sits between a solid ground cell on each
side, in a mid-tone token (`Border`, and `CardBack` in High Contrast) that stands apart from both white and black flag
pixels in every theme, so the ends of a white or black stripe stay visible. The list shows a window of the whole entries
that fit and scrolls so the highlighted entry stays visible; at 100 × 30 twelve of the sixteen offered locales show at
once, and all sixteen fit a tall screen. When it scrolls it has the scroll bar of the other lists (`widgets/scrollbar`), by mouse too:
a scroll moves the highlight along to the nearest shown entry and chooses nothing.
The picker never changes the settings: a choice becomes `Effect::Apply(Settings { locale, .. })`, the same effect as the Language
row of the settings screen, so the language applies and is saved at once. The tooltip is a framed box under the corner with the
language's own name (`Locale::own_name()`, from `meta.toml`, independent of the current language); it shows
while the pointer (`ViewCtx::pointer`) is over the corner or the selector has the focus. A flag is data in `i18n/flags.rs`
(`Flag { code, pixels }`); a new locale adds its flag there and names it in the locale list. Flag colors are
content, not theme tokens (T-34).

### New game from seed (P5-06, T-49)

`main_menu.rs` asks for the game first: the item opens the game list in
`Purpose::BeforeSeed` (`GameSelect::before_seed`; its title is `menu.seed.choose_game`, and its Enter label is
`Seed options`). Enter on a game opens the seed screen of that variant (`main_menu/seed_screen.rs`, `SeedScreen`),
and no effect leaves the list. The game list of this flow does not offer the winnable-deals toggle (its `w` key does
nothing there): the seed chosen next is always dealt as typed. The seed screen's options, in order:
**Type a seed** (the typing page, `seed.rs`: a caret shown as `_` moves with Left, Right, Home and End; typing inserts
digits at the caret and rejects any other character with `menu.seed.error_not_numeric` without inserting it, while
Control and Alt combinations are ignored; the next accepted edit clears the message; Backspace and Delete remove around
the caret; a click in the field focuses it and places the caret at the clicked column; Continue and Back keep their Tab
order and Left/Right still switch between the buttons; Continue returns `Effect::Start` with `Some(seed)`, as a typed
seed always did. The field also accepts a copied deal `<variant key> <seed>` by bracketed paste or key by key; the
line is shown in the field in its canonical form, with `menu.seed.pasted_deal` under it naming the game, and Enter
starts that game and seed, even when it differs from the game chosen before. A plain pasted seed is accepted too.
Letters that can begin a variant key wait unseen for up to 500 ms; after the wait, or on Enter, Tab, an arrow or a
click, the field says `menu.seed.error_not_numeric` and starts nothing. Pasted control characters, several lines,
very long text and unknown game names are refused the same way; a key-by-key deal replaces the field text, and after
a refused key-by-key letter the rest of its fast key burst (within 100 ms) is dropped with the message kept. The prompt is `menu.seed.prompt`, which names pasting
a copied deal, and `clipboard.rs` holds `format_deal`, `parse_deal` and `is_deal_prefix`); **Played seeds**
(`seed_played.rs`: the games of that
variant in the history, newest first, one row per game named `1970-01-01 00:01 · Won · seed 10` in the statistics'
zone, under the prompt `menu.seed.played_prompt`, "Deals you have played, newest first." in English; with no game, or an unreadable history, the options show `menu.seed.played_none` or
`menu.seed.history_unreadable` and start nothing); **Random replay** (one of those played seeds, picked by
`SplitMix64` from a fresh seed, starts at once; with no game the same message, nothing starts); and **Difficulty
levels** (`seed_levels.rs`: the five levels of `oxysol_core::curated::seeds`, three seeds each, easiest first, one row
per seed named `Very easy: 1234` with a mark before it: `Glyphs::proof_winnable` for a seed ever won, `Glyphs::entry_on`
for a seed played, and a blank column otherwise; the marks are read once from the game history when the page opens
(`Played::seed_marks`, a win beats a played deal) and the heading shows the legend `menu.seed.levels_legend` with the same
two signs. While the table has no entry for the variant the page says `menu.seed.levels_none` and starts nothing).
Enter on a played seed or a level seed starts it. Esc or Back steps one page back: typing,
played seeds and levels to the options, the options to the game list, the game list to the menu items. The key line names
what Enter does on the focused row, and leaves Enter out where it can do nothing: on a page without a row and on levels that are not
offered. On the typing page `?` is text while the field has the focus, so the line names `F1: Help` there.
Every page of the seed flow keeps its title centred in the first row and the key line in the last row,
so the title does not move from one page to the next. The options, typing, played and levels pages
centre their prompt, field or list and message as one block in the rows between them: the free rows are
split above and below the block, and the list takes at most the rows that remain. The game-choice page
fills the rows between its title and key line with the game list. The seeds
are read through a `Lookup` function, so tests give the screen seeds of their own. The app hands the menu the history
(`MainMenu::set_history`, from `App::refresh_menu_history`) each time the main menu is shown, with the fresh seed
drawn from `Deps::seeds` only while the history has a game to replay.

### How to play (P3-10, O-14, O-15)

`Modal::Help(HelpWindow)` holds the three tabs (`HelpKeys` the keys table,
`HowToPlay { rules, scroll }` the rules pages and `CommandLine { scroll }` the options of `oxysol --help`) and forms the help
window (`widgets/overlay/`): its centred box is as wide as the widest text any offered locale needs at
the active scale step, the same outer width in every language (P8-66). Three top tabs ("Keys", "Rules" and "Command line") switch between them by
Tab / Shift+Tab (all tabs, wrapping), Left-Right (Keys and Command line), `?` and `i` and mouse clicks.
The Command line tab (`overlay/command_line.rs`) shows the `cli.help` text, the same key `--help` prints, so
the two cannot differ; it scrolls by Up/Down/PgUp/PgDn/Home/End and the wheel inside the box of the Keys tab,
and never ends a page with a heading alone.
On the Keys tab (`overlay/help.rs`, `overlay/help/columns.rs`), each section aligns its own key column, a blank row
stands before each heading after the first where it fits without adding scrolling (or when the tab already scrolls),
and Help opened from the main menu also shows the main keys of a game under `help.group.in_game` without scrolling
at 100 × 30. All scrollable windows (`help`, `how_to_play`, `command_line`, `guide_window`, and docked Help) leave
one free column on the left and one free column between the text and the scroll bar (`help::text_area`). The rules tab (`widgets/overlay/how_to_play/`)
provides tabs for Klondike, Spider, FreeCell, Pyramid, Yukon, Scorpion, Golf, TriPeaks, Canfield, La Belle Lucie and Monte Carlo, sections Goal, Layout, Moves, Controls and Tips from
`locales/*/rules.toml`, scrolling its text inside the dialog box. The Controls keys are read from `KEY_TABLE`;
texts name keys through placeholders such as `{hint}`. The Keys tab and the generated site controls page
read one shared topic list from `help.rs`; the site generator reads it through a `dev`-only `SiteKeyRow`
function re-exported by the overlay module, so the release build has no site API. The How to play window and
the generated rules pages share one unwrapped block list from `how_to_play/content.rs`; a `dev`-only
`site_rules` accessor returns the default page, the non-default option values with the rule lines they
change, and the menu hints for each family, re-exported by the overlay module. It opens through `Effect::HowToPlay` (main-menu item
"How to play", and `Nav::Rules`, key `i`, handled by `App` on every screen like `Nav::Help`); `App` picks the family of the focused row in a game list (both `New game` and `New game from seed`, including a family heading, even with a game paused behind it), or of the chosen game on the seed screen, else the game of the board's session, else Klondike. Keys: Tab cycles the tabs, Left/Right switches
games in Rules, Up/Down/PgUp/PgDn/Home/End and the wheel scroll, Esc/Enter/Close close; arrows, tabs and
Close are clickable.
*Selector keys (O-74) and styles (O-75):* the Rules tab has no focus rows: Tab and Shift+Tab switch the main Help
tab as on Keys and Command line, Left and Right switch the game, Up, Down, PageUp, PageDown, Home and End scroll
the text, exactly as the shared footer says. The active main tab and the selected game are shown as `[Name]` in
the active-tab style (`Theme::active_tab`: accent on surface, bold and underlined); a focused button is framed by
`▶ ◄` (`>` `<` in ASCII) in the focused-button style (`Theme::focused_button`: bold reverse video), so the two
never look alike, with or without colour.
*Close and scroll bar (O-23):* the Close button of every tab reads `Esc: Close` (`help::close_button`) and
that of the guide window `g/Esc: Close` (`help::close_button_of`). Every scrolling window (the tabs of Help, centred and docked, and the guide window) draws a vertical
scroll bar (`widgets/scrollbar.rs`) in the last column inside the frame, from `Glyphs::scroll_track` and
`scroll_thumb` (`░ █`, ASCII `: #`), only while the text is longer than the view; the thumb's length is the visible
share and its place the position. A click on the track above or below the thumb pages up or down, dragging the thumb
scrolls (the grab row lives in the window state until the release or the next left press; in the docked window any other input than the drag lets the thumb go too), the wheel and the position text stay.

## Board guidance and the moves panel

### Board guidance (P3-11)

The board tells the player what is going on and what is possible.
*Aura:* `widgets/aura.rs` draws a one-cell halo around the focused card or run (`Token::AuraFocus`,
`Glyphs::aura_focus`), the picked-up run (`Token::AuraCarry`, `aura_carry`) and, weaker, every drop
target (`Token::Target`, `aura_target`). It paints only free table cells, never a card, so hit tests are
unaffected; the layout keeps those cells free (see Geometry), and a thick halo is drawn thin where it could not; the three halos use three different symbols, so they
read without color. The two aura tokens are in `TEXT_PAIRS` against `Table`. `Settings::aura` (P3-21;
`AuraMode::Full`, or `Focus only` = `focus_only`)
decides the halos: `FocusOnly` draws the focus halo only and drops the carry and target halos, while the
`●` and `+` card marks stay. *Controls strip (P3-15; it replaces the P3-11 action line, the announcer row and the footer on the board):*
two rows under the board, as wide as the board only (`screens/board/controls.rs`). `Now:` says what is
focused, carried or hinted in the colon form `{pile}: {what}` (`Tableau 3: ace of clubs`, `Carrying: ace of
clubs (from: Tableau 3), 4 targets`, `Hint: ace of clubs (Tableau 3 -> Foundation 1)`, `Game won`, `No legal moves`; a pile
name is never the object of a verb, so Polish needs no declension; the texts are built in
`screens/board/now.rs`, and a hint falls back to compact pile names on a narrow row via `now::hint_shorter`) and carries the last event right-aligned on the same row in the Success or Error token
(`board.status.*` and `board.error.*`, at most 42 columns including the 2-cell status sign for plain messages; detailed move, quick-move, undo and redo notes use `StatusNote::Detail` backed by the base key `board.status.{moved,removed,undone,redone}`, name the card(s) and pile(s) using the colon form, use the free space beside `Now:` when available, and fall back to compact pile names via `short_pile_name` on narrow rows; stock draws, gap closes, redeals and active auto-finishes keep their concise messages, and wins/achievements/no-moves dialogs keep priority; cleared by the next action). `Do:` lists the
actions of this exact state with their keys from `KEY_TABLE`; parts are dropped, least useful first, when the row
is wider than the board (`board_entries/priority.rs` holds the order). The primary action, `Esc: menu`, `p: pause` and `v: moves` go last;
while cards are carried `Esc: put back` stands instead of `Esc: menu`, and it goes just before `v: moves`. `?: keys` is in the row in every state and language at 100 columns;
`g: guide` goes before most other parts, so a running game of Klondike does not show it there. `screens/board/guidance.rs` builds both rows from the
controller state and `Session` (`legal_moves`, `hint`, `can_undo`/`can_redo`); no rule is decided in the TUI,
and the session answers the first two once per position and keeps them (T-85), so drawing the board
again asks the game nothing, and the `h` entry appears exactly when `Session::rule_hint` has an answer; `h` itself asks `Session::hint_answer`,
which may use the solver (T-102), so with full knowledge `h` can answer where the entry is not shown. A move that opens the "No moves left" window is not announced on the `Now:` row (`BoardScreen::announce_change_note`), so its success stands neither under the window nor on the board after it closes. `HintAnswer::Move(mv)` marks the move as before, names source and destination (or both cards and piles for a pair, or the card for a single removal), and moves the focus to the card to pick up at the right depth (or the stock for a stock draw, and the non-stock card for a pair that involves the stock, matching `Enter` and `marks::hints`; a redeal keeps the focus). A further `h` steps through the other good moves from `Session::hints` (`Game::hint_candidates` filtered to moves that lead to a new position, keeping the first hint unchanged; in `HintMode::Full` the list is seeded from the solver answer so further presses cycle without re-running the solver) and wraps back to the first with `board.status.hint_wrapped`, clearing the cycle on any move, undo, redo, restart, new deal or change of hint knowledge. While a card is carried, `h` still shows and cycles the hint while leaving the carried card, the focus and the targets untouched. Each distinct hinted move counts in `assist.hints` and plays `SoundCue::Hint` once; wrapping back to the same single move does not double-count it. `NoMove` opens the no-moves dialog when no legal move is left, whatever its switch says, else it says `board.status.no_hint`; `NoWinPossible` marks no card, plays the illegal cue, and always shows the `board.no_win.title` / `board.no_win.body` dialog with undo (when allowed and possible), restart, new game and menu (the no-moves dialog switch gates only a dialog opened by itself after a move, never this hint answer); the guide keeps that no-win state and its undo, restart and new game actions until the position changes, and a redraw never asks for a hint answer.
`BoardCommand::Export` (key `x`, help group Game, P8-40) writes the export of the running game through
`Deps::exporter` (`oxysol_tui::Exporter`, which hands back the short path of the folder and file; `oxysol` implements
it as `snapshot::FileExporter`) with `Settings::export_view` and `Settings::export_format` (the two rows of the
System tab) and puts that path in the event slot as `board.status.exported` with `{path}`; a failed export
says `board.status.export_failed` and the log keeps the cause, and the game goes on. Its mouse button is
its row of the Possible moves list, in the side panel and in the window of a narrow screen. The short path
(`snapshot::file::short_folder`) is relative to home with `~` for a standard copy (`~/...`), `data/snapshots` for a
portable copy, and the last two folder names outside home, never showing a user name. The event slot holds one note
(`screens/board/status.rs`, `StatusNote`), so the last writer wins: a refusal, an answer of the solver or a hint
replaces the export's note and the other way round. An export event uses the room left beside the full `Now:` text
(`clip_export` in `controls.rs`): when the whole path does not fit it first drops the file name and shows
`board.status.exported_folder` with `{folder}` (`Saved in ~/AppData/Roaming/oXyFlow/oXySol/snapshots`); only when the
folder does not fit either does it fold the folder to its last name and keep the date, time and extension of the file
(`…` in Unicode and `...` in ASCII, `-YYYYMMDD-HHMMSS.ext` while the width allows).
`BoardCommand::WasteQuickMove` (key `e`, help group Board) obeys `Settings::waste_key` (`WasteKey { Off, SemiAutomatic, Automatic }`
in `settings/waste_key.rs`; `Settings::effective_waste_key()` is `Off` while `quick_move` is
false, and the board keeps that effective value). With `quick_move` off, `e` refuses with `board.status.quick_off`;
with `WasteKey::Off`, `e` refuses with `board.status.waste_quick_off` and every `e` hint disappears. In
`WasteKey::SemiAutomatic`, `e`
plays the top waste card onto the focused pile without moving the cursor (in Pyramid, pairing with the focused
tableau card or stock; `Do:` shows `board.action.waste_to_here` only while that move is legal, refusing while
carrying, with no waste card, or with `board.status.waste_target_rejects`). In `WasteKey::Automatic`, `e`
quick-moves the exposed waste card from anywhere with the same destination order as `a` (`choices::quick`), showing
in `Do:` only while the waste card can move. `WasteKey::display()` is the single source for `Do:`, the guide,
possible moves, Help (`?`), and How to play in games where cards leave the waste (Klondike, Pyramid, Australian
Patience); it names the plain quick move for `Off`, the row the board leaves in its place, and `WasteKey::plays()`
says whether `e` has a row at all.
While a window that is not docked, a docked help window with the focus, or the quit question takes the keys, the key line of every screen and the `Do:` row are
empty (`ViewCtx::keys_covered`, set by `App::draw_layers`), because their keys belong to the window then and a click on them would run nothing; beside a docked
help window without the focus they stay.
The `Do:` row carries `p: pause` and `v: moves` (`priority::PAUSE = 2`, `priority::MOVES = 3`, outlasting every other hint except the primary action and the way out to the menu); `?: keys` (`priority::HELP`) and `o: options` come next, before the play hints, and Restart after them and after `h: hint` (`priority::HINT`), because it is also a button of Possible moves, quick options and the pause window. On a board that cannot go on (stuck or no win left) Undo (`priority::UNDO_ENDED`) and New game come first, then the same order as everywhere: menu, pause, moves, keys, options and, where it fits, Restart, which comes before the hint there (`priority::RESTART_ENDED`) because it is a way out. A part that does not fit leaves its place to the next ones that do. `Now:` holds no buttons (`controls::Buttons` tracks only `do_row` and the active solver-work `event` rect).
The strip is drawn on `Surface`, so `Text`, `Success` and `Error` use pairs that `TEXT_PAIRS` tests. The `Now:`
text is what a screen reader reads; `announce.rs` keeps only the names (`pile_name`, `card_name`, `look_text`,
`targets_text`), the separate announcer line and its `focus`/`announce` functions are gone. The texts `Cards
picked up…` and the stock counter are not in `Now:`.
*Guide panel (P3-11, framed by P3-15):* `widgets/guide/` (`mod.rs` frame and layout, `keys.rs` goal, keys and
mouse sections, `legend.rs`, `title.rs` frame title, `rows.rs` wrapped rows). A framed panel (WGL4 light box
`┌─┐│└─┘`, ASCII `+-+|`) with its title in the
top border (`Guide (g: hide)` while it fits; a click on the top border toggles it), full height at the right of the board:
30 columns at Standard, 40 at Wide. When a panel title does not fit its width, it shows the bare name from
`board.guide.window_title` or `board.moves.window_title` with the key alone (`Guide (g)`), and only the name is
shortened further when even that does not fit; the key is never shortened. From the top: a `Game` compartment
(heading plus the game facts, closed by a
rule `├──┤`; a fact that does not fit the box width wraps; the heading row carries the `[ n: New game ]` button,
right aligned, drawn and hit-tested from one rectangle, `guide::new_game::button`, and hidden when it does not
fit beside the heading, O-113), then `Goal`, `Keys` (usable ones carry the available mark `•`, `o` in ASCII, and bold type; the
focus symbol `►` never marks a key), `Mouse` and `Legend` (`►` focus, `•` available, `●` picked, `+` target,
`?→` hint, in the symbols of the glyph set; the four card marks use `Theme::card_frame_style` as on the board,
doubling and bolding focus and bolding target in low vision, while the available mark is bold on `Surface`). Long key labels, mouse texts and goals wrap with their continuation rows indented under the text; blank rows between the sections
appear only when every section still fits. It never repeats a fact of the controls strip. `Settings::guide_panel`
switches it; `BoardCommand::Guide`, key `g`,
and the title click toggle it through `Effect::Apply`.
*Size classes:* `layout::Class::of_for(area, &scale.chrome)` is decided at every draw from the width alone
(P3-18 dropped the height limit) using the active `InterfaceSize`'s thresholds (at `M`: Compact below 130
columns, Standard from 130 columns, Wide from 180 columns; `S`: 126/174 with 26/34 panels, `L`: 134/186 with
34/46 panels, `XL`: 138/192 with 38/52 panels). The panel exists in
Standard and Wide only, and only when the setting is on, whatever the height (a short wide screen, 130 × 30,
has it; the terminal is never smaller than 100 × 30, so the board keeps its 100 columns and at least 28 rows
beside it). Chrome rows: Compact has the header row plus the two strip rows; Standard and Wide have the two
strip rows only, the facts moving into the `Game` compartment. When the panel is off (setting) the header row
comes back, so the game information has exactly one place at all times. When the panel is shorter than its
sections, `widgets/guide/fit.rs` gives its rows to the parts in one order, and a part that does not fit leaves its place to the
next ones, so no part is missing while the free rows could hold it:

1. the `Keys` rows whose actions stand nowhere else (never dropped);
2. the `Goal`;
3. the `Keys` rows whose every action the open possible moves panel lists too (`Guide::listed`, filled by the board from the
   panel's entries), one row at a time from the top; without that panel these rows belong to the first group;
4. the `Legend`;
5. the `Mouse` section;
6. the last `Keys` row (`n: new game`, O-113), which is also the button of the `Game` compartment.

The goal comes before the listed keys because the panel below still shows those. Blank rows between the sections come only after all
of this. When the first group alone is too tall, each key label takes one row, shortened. A key row is lost only if the panel is
shorter than that, and the layout linter reports it.
*Guide window (P3-18):* below the active `standard_min_width` the setting stays on and its effect stays visible. `g`
(`BoardScreen::panel_unavailable`, the class of the last drawn size) opens `Modal::Guide(GuideWindow)`
(`widgets/overlay/guide_window.rs`, a `dialog::boxed_for` sized from `GuideWindowScale` in `layout::SCALES`; 62
columns and 17 text rows at `M`, falling back when narrower) with the same content as
the panel, laid out by `guide::window_lines` (`Game`, `Goal`, `Keys` with the usable ones marked, `Mouse`,
`Legend`, a blank row between them). It scrolls with Up, Down, PgUp, PgDn, Home, End and the wheel, shows its
position in the footer, and closes with `g`, Esc, Enter or Close; the clock stops while it is open and no key
reaches the board. The `Do:` row of a Compact screen carries `g: guide` in its tail (before `?: keys`) where it has room, and the window of Possible moves always has a row for it,
and the settings row reads `Guide: On (needs <needed> columns, now <now>)` (`settings.value.needs_columns`;
`Aid::value_for_size` uses `standard_min_width` of the active `InterfaceSize`). From `standard_min_width` `g`
hides and shows the side panel as before. On a resize (`App::after_resize`, P8-66) a `Guide` or
`Moves` window closes through `close_modal` when its panel is drawn at the new size (the setting
is on and `BoardScreen::chrome_at` at the new size gives the panel); otherwise it stays, and
the Guide window refits its line count, visible rows and scroll to the new size. Shrinking opens no window.

### Possible moves panel (P3-26)

`widgets/moves.rs` (the framed list, `MoveEntry`, `PanelMap`; `moves/moves_panel.rs` draws the frame, rows,
reasons and clicks),
`screens/board/moves_panel.rs` (entries, focus, clicks) and `widgets/overlay/moves_window.rs`. The rows with
their label and reason rules are in the leaf module `board_entries.rs`, which the `Do:` row and the guide's keys read
too. Every board
action (stock draw, deal or recycle, pick up or drop, quick move or send to foundation, put back, hint, undo,
redo, finish, restart, new game) is one button; `BoardScreen::move_entries` takes "active" from
`Guidance::usable`, the same source as the `Do:` row, so the panel never decides a rule. An action for a stock
or a waste the game does not have is left out. Any other inactive entry stays
listed in muted text on the surface in plain weight (no `DIM` attribute; `unavailable_style` in `widgets/moves.rs`), marked `×` (ASCII `x`; active `•`, ASCII `o`: `Glyphs::entry_on/entry_off`), and carries a
short reason (`board.moves.reason.*`) that is drawn under it, wrapped with continuation rows indented under the
reason, when every wrapped reason fits in the panel (`reasons_fit` counts the wrapped rows); otherwise no reason is
drawn. A focused row replaces its state sign with the focus marker `►` (ASCII `>`), so each row shows one sign only,
and the moves window leaves a blank row between its list and its key line. An entry label that does not fit wraps like a reason, with its continuation rows indented under the label,
only when the panel has the rows for all the wrapped labels; otherwise it is shortened with an ellipsis as before
and its key always stays. A click on an active entry runs the action of the rows drawn there, after the wrapped
labels and reasons above it.
The reason names the refusal the engine gives for the move the entry would play (`moves_reasons.rs`,
`Reason::of_error`): the pick at the cursor and the turn of the stock are tried with
`Session::probe`, so a card that exists but has no target says `No target for this card`
instead of reporting an empty pile, a run or a group of several cards is not tried on the foundations and the cells
and says the same when no column takes it (a foundation and a cell take one card, so their refusal says nothing about the
group; in Golf, where the waste is the only target, a group says `Too many cards to move`), a FreeCell run with no room says
`Not enough free space`, and an empty
stock says `No passes left` when the waste could go back but no pass is left (Klondike, Pyramid) and
`Nothing to turn over` when it never can (Golf, TriPeaks, Yukon). The pick row uses
Pyramid's own words of its guide (`board.moves.label.pick` and `board.moves.label.remove`), and the stock is
one row: with the cursor on the stock the pick row is left out. Key `v`
(`BoardCommand::Moves`, help group Moves) and a click on the title toggle `Settings::moves_panel`
through `Effect::Apply`. *Layout:* `layout::chrome_panels_for(area,
guide, moves, frame, interface_size)` (`chrome_panels` / `chrome_with` use `M`) puts the panels in the one side
column of the size class: alone either takes the full height (without the guide the header row is back); together
the guide is above and the moves panel below it with `ChromeScale::moves_rows` rows (`15` at `M`, `moves_rows_tall`
from column height `moves_reasons_from`, where the reasons fit), at most half the column. `Chrome::moves` is the
new rectangle; the board width never changes. On Compact screens `v` opens `Modal::Moves(MovesWindow)` with the
same entries and four more, How to play, Help, Guide and Quick options (`BoardScreen::window_entries`, `Listed::Window` in the table), so
every action of the board has a mouse way there; the side column has no rows for them, and a wide screen shows `?: keys` and
the guide panel (`MovesWindowScale::box_width` from `layout::SCALES`); Up, Down and Tab choose one, Enter or a
click runs an active one through `Effect::Board(BoardInput)` (keeping the window open and refreshing its
entries unless the move opens another modal or leaves the board), an inactive one does nothing. The key line names Enter
after the focused entry and leaves it out on an inactive one, and the box is widened to its longest entry and key line. *Focus:* while the panel is drawn it is the last stop of
the board's Tab ring (piles, then the entries, then round); Up and Down choose an entry, Enter and Space run it
(an inactive one only says `board.status.not_possible`), Esc, Left and Right return to the piles.

## Settings

### Settings values and arrows (P3-24 part 2)

The focused row frames its value as `◄ value ►` (`<` `>` in ASCII, the
`focus_right` and `focus_left` glyphs); every other row keeps the same two columns blank, so the values line up.
`settings/arrows.rs` records the arrows' cells when the screen draws: a click on `◄` steps the value back, a click on
`►` or on the value steps it forward, and a click on the row's name only focuses the row (`settings/values.rs::line`).
The `Interface size` row shows the chosen step plain, or `XL (using L)` (`settings.value.using_step`) when the running
game's board resolved to a smaller step at this window size; `App` recomputes that step through `BoardScreen::place` on
every Settings draw (with the current settings and the current window size, for the board's own body), so a changed
size or a resize updates the note at once, and without a running game the row shows the chosen step plain.

### Aids and quick options (P3-27, T-56, O-150, O-117)

The board aids are `Settings::aura`, `target_marks`, `guide_panel`, `moves_panel`,
`auto_finish`, `quick_move` (O-114; when off, `a`, `e` and a double-click are refused with `board.status.quick_off`, the `Do:` row and the guide leave
out quick move and waste quick move, and the moves window shows quick move unavailable with `board.moves.reason.quick_off`), `waste_key` (`WasteKey`, `e` mode while `quick_move` is on) and `no_moves_dialog` (P8-33; when off, `settle` opens nothing by itself, the stuck guidance says the game can no longer be won and offers undo, restart, new game and a hint, and a hint with no legal moves opens the dialog; the switch gates only the by-itself opening, never a hint answer); `settings/aids.rs` holds them as
`Aids` (a `Copy` value; `Settings::aids()` and `with_aids()`) and `Aid` (one row: label, description and value keys,
`toggled`, `stepped`, `value_for`), shared by the Settings screen and the quick options dialog. Settings places the look aids (aura, target marks) on `Cards` and the others on `Gameplay`. `Gameplay` also holds the `Wrong drop` row (`Field::WrongDrop`, `Settings::wrong_drop`, `WrongDrop { Back, StayInHand }`) under Moving cards: after a drag ends where the card may not lie, `Back` returns it or `StayInHand` keeps it picked up for another click; the default stands in `settings/defaults.rs`. `Rules` starts with the `winnable_only` row (`Field::WinnableOnly`): the same `Settings::winnable_only` the game selection switches read below, changed through `Effect::Apply` so a flip in either screen shows in the other at once. `System` starts with the two export rows (`Field::ExportView`, `Field::ExportFormat`): `Settings::export_view` (`ExportView { Player, Full }`) and `Settings::export_format` (`ExportFormat { Json, Toml }`), stored like every other setting and passed to the exporter by the board command `x`. There is one rule everywhere: every change in Settings, in quick options, and via `g` or `v` on the board (`Effect::Apply`) applies at once and saves to `Settings` for all games. The board and the modal layer draw directly with `App::settings` (`ViewCtx::settings`), so changes in Settings reach a paused and resumed game too. `target_marks: false` leaves `Marks::targets`
empty (no `+` and no target halo); the focus and the carried run stay marked. *Quick options:* key `o`
(`BoardCommand::Options`, help group Moves, `board.action.options`) and the footer button `o: options` in the tail
of the `Do:` row open `Modal::Quick(QuickOptions)` (`widgets/overlay/quick_options.rs`). The dialog holds `sound` (`audio.enabled`, `audio.master`), `game_music` (`audio.game_music`), `effects` (`audio.effects`), the `aids` (every `Aid::ALL`, `widgets/overlay/quick_aids.rs`), `aura_style`, `audio_available`, and three shared `SoundRow` widgets (`widgets/sound_row.rs`). Its rows in order are Maximum volume, Game music, Effects, Glow around, Target marks, Guide, Possible moves, Auto-finish, Quick move, Waste card (`e`), Message when no move is left, Hints may use, Stock cards remembered, Best move, followed by one always-reserved row with the answers of the winnable check (the deal and the position side by side with their signs, the `SolverWorkWidget` sign and `checking...` while the solver works, `board.status.winnable_off` when no solver covers the game, empty before the first question) and by the buttons New game, Restart, Winnable?, Best move (only while the best move is switched on) and Close in that order (`widgets/overlay/quick_buttons.rs`; Tab, Shift+Tab, Up, Down wrap through the rows and the buttons; Left/Right change a row and move between the buttons, stopping at the ends; Enter and Space press; a click focuses and presses; Esc, `o` and Close close). The keys `n`, `R`, `w` and `b` also work while the dialog is open: a button press and its key both give `Effect::Board(BoardInput::Command(...))`, so each does exactly what its board key does, with the same confirmation; New game and Restart close the dialog and the board opens its confirmation, Best move closes it, so the marked card shows on the board, Winnable? keeps it open (`App::finish_modal`), and closing the dialog does not cancel the check, a move does. The box is as wide as the larger of `quick_options.box_width` and what the button row needs in the current language, and never wider than the screen, which `size.fit` uses too. Focus starts on Sound when audio is available (so `o`, Enter mutes and `o`, Enter again restores the level), or on the first usable row (Glow around) when there is no sound device. Without a sound device (`!audio_available`), Sound and Music are dimmed when unfocused, stay reachable so their description shows the `settings.audio.*` reason (reusing `AudioStatus::unavailable_reason_key`), and editing keys or drags on them change nothing while clicks only focus them. Dependency blocking follows Settings (`SoundField::blocker` in `settings/sound_field.rs` and `Aid::blocker` in `settings/aids.rs`): when audio is available and Sound is off, Music is blocked; when `aura_style` is `MarksOnly`, Glow around (`Aid::Aura`) is blocked; when Quick move is off, Waste card (`e`) is blocked (dimmed, its value in parentheses, skipped by Up/Down/Tab/Shift+Tab, and clicking it moves focus to its blocking switch without changing settings). After each key or click `App::sync_quick` compares the dialog's `aids`, `sound` and `music` against `App::settings` and applies and saves the updated `Settings` only when a value changed (avoiding redundant writes on a mouse drag within one step). The two sound rows (`Sound`, `Music`) use the shared `widgets/sound_row.rs` widget without the typed field:
`Enter`, `Space` or clicking the label or On/Off word switches while keeping the remembered level; `Right` steps the level by 5% when on and switches on at the remembered level when off; `Left` steps down by 5% when on and leaves the row muted when off; `Home` and `End` set 0% and 100% and
switch on; clicking or dragging the track sets the level and switches on (also for 0). While a row is off it shows
the word Off, a light track (`░`, in ASCII `:`), and its remembered percentage; the level is saved while off, so switching it on
again, also after a restart, plays at the level the player had. The note says changes apply at once and are saved for all games, and the Sound description notes that Off also silences Music. `g` and `v` on the board (and the panel title clicks) return `Effect::Apply` and save with the settings at once without resetting selection, focus, hint or timer.

### Settings tabs and preview (P3-29, O-103, O-143, O-146, O-147)

Settings has eight tabs (`settings/tabs.rs`, `Tab`, order in `Tab::ALL`): `Display`, `Cards`, `Sound`, `Popular`, `Gameplay`, `Rules`, `Seasons`, `System`. `Popular` is the left one of the two middle tabs and opens first every time Settings is opened from another screen (returning from a sub-window keeps tab and row). The tab bar uses `Theme::active_tab` (`[Name]`, bold underlined accent on surface, O-75) and must fit 100 columns in every language; where the names leave no room, the line between two tabs loses the spaces beside it. `index`, `next` and `previous` derive from `Tab::ALL` and wrap at both ends. `Tab` / `Shift+Tab` (and `SettingsCommand::PrevTab` / `SettingsCommand::NextTab`, `[` / `]`, plus clicks on tabs or arrows) switch tabs; `Up` / `Down` move between reachable rows of the active tab wrapping at both ends, while the mouse wheel clamps at both ends without wrapping; `Home` / `End` jump in the list (`Screen::Settings` is in `LIST_SCREENS`); `PageUp` / `PageDown` move from section to section: `PageDown` goes to the first reachable row of the next section (to the last row in the last section), and `PageUp` to the first reachable row of this section or, when the focus is already there, of the section before, where a group without a heading set off by an empty line also counts as a section; `Left` / `Right` and `Enter` / `Space` change values (never tabs); clicking a row's name only focuses it, while clicking its value or arrows changes it. On the Sound tab `t` (`SettingsCommand::Timbre`) takes the next sound style from any row and leaves the focus where it is; on the other tabs it behaves as `p` does there, and typing `t` into the typed number field keeps it as text. On sound rows, `widgets/sound_row.rs` handles `Enter`/`Space`/switch word (toggle; label clicks only focus in Settings), `Right` (5% step or on at remembered level), `Left` (5% step when on, stays muted when off), track click/drag (set level and on), and a digit or percentage click (opens the typed 0–100 field in place of the percentage; applying switches on, also for 0); `Home`/`End` navigate the Settings list instead of jumping to 0%/100%; unchanged inputs emit no write. `Backspace` (or clicking the row's changed mark, `•` in Unicode / `*` in ASCII, drawn in a two-column gutter before the focus marker) resets the focused row to its first-start default (`settings/reset.rs`); the key line (`settings/key_line.rs`) shows `Backspace: Default` only when the focused row can be reset. It names `Left/Right: Change` on a row with a level, `Tab: Next tab`, and Enter by what it does: `Change`, `On/Off` on a sound row, `Open` on Player, in one entry with the arrows where both change the value (`Left/Right/Enter: Change`); `Reset all settings` and `Clear history` omit the arrows, and an unavailable row omits both arrows and Enter. While a level is typed it names `Enter: Apply`, `Esc: Cancel` and `F1: Help`. `settings/dependencies.rs` defines the single switch-dependency rule (`dependent_switch` / `blocking_switch`), which asks `SoundField::blocker` and `Aid::blocker` for the sound rows and the aids: Sound off blocks every other row of the Sound tab except win celebration and Player (and Music on Popular and in Quick options); Music off blocks `MusicPlace`, `FadesOnWin` and the genres; Aura style `MarksOnly` blocks `AuraColour`, `AuraSize` and `Aura`; Quick move off blocks `WasteKey`; hint knowledge `Full` or `Rules` blocks `StockMemory` (P6-10). Unavailable rows (`is_unavailable`) stay reachable so their description says why and are never blocked; audio unavailability is shown once on the reason line rather than repeated as `(unavailable)` on every row. A blocked row is drawn dimmed with its value in parentheses (` ({value})`, using the arrow columns so values stay aligned), is skipped by `Up`/`Down`/wheel/page/edge navigation, cannot be reached by editing keys, and clicking it moves focus to its blocking switch without changing settings. Switching a row off keeps focus on that switch; when a tab's remembered focus becomes blocked elsewhere (such as from Quick options), focus moves to the nearest reachable row above it; after a scroll-bar drag `nearest_visible` lands on a reachable row (or nearest above if the visible window is all blocked), and scrolling to the last reachable row reveals any blocked rows below it. `settings/tab_fields.rs` gives every tab its sections (`Section`: rows with an optional heading), and `settings/tab_lines.rs::TabLines` turns them into drawn lines: rows, headings and one empty line between sections. The focus counts rows and skips headings and empty lines; scrolling and the scroll bar count lines, the first row of a section scrolls into view with its heading, and a heading whose rows lie below the visible window is not drawn alone at the bottom. `Popular` holds second places of `Theme`, `Low vision`, `Card size`, `Sound`, `Music`, `Auto-finish`, `Winnable deals only` and `Language` over the same `Settings` fields, so changes sync both ways. Every setting has exactly one first place: `Display` (appearance, easier to see, terminal), `Cards` (faces, backs, table, glow and marks), `Sound`, `Gameplay` (moving cards, hints, side panels), `Rules` (heading `All games` with `winnable_only`, then one heading per game family that has rule options, `settings/rules_rows.rs`, with no blank gap between family sections so all fit at 100 × 30; when entering the tab while a game is saved or running, that game's family stands first and its heading carries the non-color `(current)` mark, frozen until leaving the tab; descriptions derive their list of games from `Variant::ALL` and each variant's `options()` or `solver()` (naming variants for a rule option only when it covers part of a family or more than one family), and changed rule rows reuse the shared `•` / `*` mark) and `System` (game export, process priority, reset all settings, clear history). The two-column indent of a nested row is part of its label (`Field::indent`): the dot leaders and the value column stay aligned with the other rows, and the arrow hit boxes follow the drawn text. `Win animation` was removed in P7-44 and old saves with it still load. `Display`, `Cards` and `Popular` keep the card preview (`Tab::has_preview`); the other tabs draw no pane and no hidden-pane note. All tabs share one left edge, so the list does not move when the tab changes. The sliders on `Popular` have a short track (`Tab::track_width`) to leave room for the preview. The aura look is `Settings::aura_colour` `AuraColour { Theme, Text, Selection, Hint }`, `aura_style` `AuraStyle { Halo, Frame, MarksOnly }` and `aura_size` `AuraSize { Thin, Thick }` in `settings/interface.rs` (older values without the fields load as Theme, Halo, Thin). The aura
colour is one theme token for all three halos (still told apart by symbol); `Frame` draws a line frame (`┌─┐` for the focus, `╔═╗`
for the carried run, plain ASCII `+-|` and `#=H` in ASCII mode; a target keeps its dot), `Thick` is two rings of free cells instead of
one. *Preview pane (O-102):* `settings/preview.rs` draws a face-down card and three face-up cards (the focused, the carried and a drop
target) with the card widget and `aura::draw` on the table of the theme, so every look setting shows at once. `settings/plan.rs`
places it from the window and the list only: beside the list when the window is wide enough, under it when the list keeps 12 rows,
else not drawn (a note says so). A pane too narrow for four cards leaves out the carried one. Every tab takes the height of the tallest
tab, so the tab bar and the description keep their rows when the tab changes. The cards are the largest size the card-size setting allows that the pane holds.
*Mouse pointer:* `Settings::mouse_pointer` (`MousePointer { System, Block }`), the last row of Display. With `Block`, `App::draw` ends by
swapping the two colours of the cell of the last mouse event (`App::mouse_cell`, `widgets/block_pointer.rs`), over windows too. A key
hides the block until the next mouse event; a two-cell character is left whole. The pointer of the terminal stays on top.
*Console font face and size:* two more Display rows follow oXySol font: `Settings::console_face` (`ConsoleFace { Default,
Consolas, LucidaConsole, CascadiaMono }`, `settings/console_face.rs`; `Default` leaves the face the console had) and
`console_font_size` (pixels from `CONSOLE_FONT_SIZES`, `0` leaves the size). Only the classic Windows
console lets the game change them: `ConsoleFont` gets `use_face(Option<&str>) -> CardFontState` and `use_size(Option<u16>) -> bool`
(default: unavailable). In Windows Terminal, Linux and macOS terminals both rows show the terminal's own zoom shortcut instead of a
value (`TerminalKind::font_keys_key`: `Ctrl+= / Ctrl+-`, `Ctrl+Shift+= / Ctrl+-`, `Cmd+= / Cmd+-`) and their description says the terminal
has its own font; a step on them does nothing. The oXySol font option and the face row share one owner: `FontZoom` in
`src/console/font.rs` keeps the font the console had before the game first changed its face (`saved`) and `start`, the font at launch.
The card font owns the face while it is in use (`use_face` then changes nothing and the row says "oXySol font"); turning it off puts
the player's face back through `App::sync_console_look` (card font, then face, then size). Putting a face back keeps the size chosen
meanwhile; at exit `FontZoom` sets `start` back whenever the game changed the face, the size or the card font. A face is checked by
reading it back, as for the card font: `Off` / `Active` / `NotRegistered` (shown "not installed") / `Refused`. A chosen or saved
size that would leave fewer than the smallest grid of cells (100 × 30) on this screen is replaced by the largest offered size
that fits (`fitted_font_size`, from `ConsoleFont::cells_for_height`; the smallest offered size when none fits, and the size
unchanged when the screen size is unknown), at picking and at start, and the size row's description says so. The Settings
description of the focused row wraps over two lines.
*Immediate save and reset:* every change returns `Effect::Apply(settings)`: `App` applies it at once (`show_settings`, which drives audio, console font, window size, priority and theme) and saves it via `persist_settings`, showing the storage alert once on failure. Leaving Settings asks nothing. Turning low vision off restores only the backed-up values the player has not changed since switching it on (`settings/low_vision.rs`). `Reset all settings` (above `Clear history and statistics` in `System`) opens `Modal::confirm` with `No` focused; confirming dispatches `Effect::ResetSettings`, calling `Settings::reset(&caps)` which resets to first-start defaults while keeping language, low vision (with its preset applied anew), favorites, folded groups, confirmed card font and answered low-vision offer, leaving history, statistics, achievements and any saved game untouched. A `--lang` run keeps its stored locale in `locale_baseline`: `persist_settings` saves it while the player changes other settings, and a language change clears the baseline and is saved. The list scrolls when
the screen is too low for all rows of the active tab (`settings/list.rs::first_shown`); the title then shows the position of the focused row.
*Seasons (T-116):* `settings/seasons.rs` holds the list `SEASONS`. A `Season` is data: `id` (its name in the save), `name_key`, `first` and
`last` day (`Season::contains(Date)`, also over the new year), `scope` (`International` or `Language(Locale)`) and `changes`
(`SeasonChange`: `Theme { light, dark }`, `CardBack`, `Music`, `Win`). A new season is an entry and its texts. `Date::at(unix_ms, zone)` in
`clock.rs` makes the date from a time that the caller gives. The switch is `Settings::with_season(season, on)`, applied like any other
change through `Effect::Apply`; it moves only `Settings::seasons` (`seasons/state.rs`).
`App` keeps two things while a season is on: `settings`, the values that are shown and heard, and `own_look`, the values of the player
below them (`seasons/look.rs`, `seasons/layer.rs`). `lay_over` puts the seasons over the own values at the start, after the fallbacks for a missing theme or
style, and after every change. `follow` compares each change with what was shown: a value that differs is the choice of the player,
so it goes into the own values and the seasons leave that setting alone until they are turned on again. Each music genre counts
as a setting of its own. `persist_settings` writes the own values, never those of a season. Low vision keeps its theme over a season, and
its saved theme is the own one. A reset starts from the own values and turns every season off.
The save has `seasons.<id> = { on, turn, changed, start, answered, until }` and `seasons_asked`. A field that the player never touched is not written, and the merge joins an entry that two
windows added, so one may turn a season on while the other sets its beginning. The merge of two windows (O-152) never removes a key, so a season that goes off stays there
with `on = false`, and an entry of `changed` counts only while its number equals `turn`. A save without `seasons` has none on, and the id of an
unknown season is kept.
*Seasons and the date (T-116):* each coming of a season has a number, the year of its first day (`seasons/calendar.rs`). Two of them are stored for a season:
`answered`, the last coming whose beginning the player answered or switched by hand, and `until`, the coming whose last day ends the season while it is
on. They are compared by order, so a clock that goes back repeats no question. Between the first and the last day a season that is off and not answered
begins: `Ask` makes a question (`Settings::season_question`), `Automatic` turns it on (`Settings::automatic_seasons`), `Off` does nothing. `seasons_asked` limits this to the
seasons it covers. After its last day a season that is on and whose `until` is reached is over, whatever its language: `Automatic` turns it off, any other choice asks. "Not now"
sets `answered`; "Keep it on" moves `until` to the next coming. A season turned on by hand gets the coming whose last day is next
as its `until`, so outside its days nothing asks about it at once (`Settings::note_season_switches`, called by `App::apply_settings`). A save without `until` counts as over
after any last day.
`App::attend_seasons` (`app/seasons.rs`) runs at the start and after every input, and acts only while the main menu shows its items without a window over it, so a day that
begins during a game waits. `Calendar` reads the shared `Deps::unix_ms` and gives the day in `Deps::zone`; `Deps::seasons_follow_date` is `false` in tests and in headless runs
without a date. An automatic season goes on or off with a notice of ten seconds. Before a new question and before an automatic step the
application takes over the seasons that are stored now (`Storage::stored_seasons`), because another window may have answered; the storage then merges the next save against
them. Questions come one after the other: ends before beginnings, then in the order of `SEASONS`.
*The offer in the main menu:* `main_menu/offer.rs` says what the box under the list (`banner.rs`) asks: low vision on the first start, then the question about a season. The box
wraps its words and grows with them. The focus stays on the list; Tab, Left, Right or Down past the last item reach the buttons, and a click answers. The low-vision offer shows
`y: Yes` and `n: Not now` on its buttons, and those keys answer from anywhere on the item page; it is not offered when `Settings::theme` is High Contrast already. The season
offer takes `y` (`MenuCommand::AcceptSeason`) from anywhere on the item page; its answer is `Effect::AnswerSeason { due, agreed }`. The main menu list and the seed pages pad
every row to the widest, so the focus bar of the chosen entry spans the whole list.
*Seasons tab (T-116):* `settings/season_rows.rs` builds the sections of the tab from a list of seasons (`sections(SEASONS)`): two rows for all of
them, the international seasons, then those of each language under its own name. `SeasonField` is `Asked` (`Settings::seasons_asked`: `Local`, the
international seasons and those of the language of the game, or `All`), `AllStarts` (the beginning of every season at once; `Mixed` while they
differ, and the first step from there is the default) or `One(season)`. A season is one row: its name, its days, a button `[On]` or `[Off]` and the choice
for its beginning (`SeasonStart`: `Ask`, `Automatic`, `Off`; `seasons/choice.rs`). Enter, Space or a click on the button turns the season on or off; Left,
Right or a click on the choice steps the choice; a click on the name or the days only focuses; Backspace gives both their defaults. `Columns` (`settings/season_columns.rs`) keeps
the days, buttons and choices under one another, and the heading line of a section names the two controls. Neither `AllStarts` nor a step of
the choice turns a season on or off. The defaults stand in `defaults::seasons`; a default is written over another choice, because a merge removes no key.
`settings/season_text.rs` writes the days (`settings.month.*`: the months as they stand in a date, and the patterns of a day, of the first of a
month and of a range) and lists what a season changes. On the other tabs, the line under the description of a focused row that a season
holds (`seasons::holder`: theme, back style, back color, genres; `seasons::Seasons::win_holder`: win celebration) names the season.
*Sound tab (P7-18, O-143, O-146, P7-44):* Sound owns every audio row: maximum volume, sound style, game music, menu music (with indented genres, blocked only when both music switches are off, with at least one always on, and fades on a win, blocked when game music is off), win music, effects, win celebration (`General`, `Drum roll`, `Trumpets` outside a season with wins; `Season`, `Season and general`, `General`, `Drum roll`, `Trumpets` while at least one season with wins is on) and Player window, a row like Clear history that opens a window. Each of the five sound rows combines its switch, track and remembered percentage in `widgets/sound_row.rs`. `Settings::celebrations`
(`CelebrationFamilies`: `drum_roll` and `trumpets`, on when missing, `winter_holidays` and `carnival`, off when missing; one classic family alone is that choice, any other set — including an old save naming a season family — loads as `General`, `CLASSIC`) holds the player's own choice, and `Settings::season_win` (`SeasonWin`: `season` default, `season_and_general`, `general`, `drum_roll`, `trumpets`) holds the separate choice for a season and resets to `season` when the first season with wins turns on or the last goes off (always serialized so multi-window merges overwrite an earlier choice). `Settings::win_families()` is the one answer to what a win draws from, for the win itself, the samples and the player window: outside any season with wins only the own choice plays (never a season family, even while its genre is on); while at least one season with wins is on, `season_win` chooses among the active seasons' families, those plus classic, classic, drums, or trumpets. An old `seasons.<id>.changed` note for `celebrations` is dropped on load. The description line shows the description of the focused choice. `reduced_motion` is controlled from the `Display` tab, while `win_animation` is no longer saved.
Sound draws no preview. Unavailable audio keeps every row visible and shows the existing reason.
*Samples (O-144, P8-72):* `settings/listen.rs::listen_decision` is the one answer for every row of the Sound tab: a sample to play, silence with the localization key of its reason, or no button. These rows have a listen button: Sound style (the card and win phrase, `SoundSample::Overall`), Music (an allowed genre, `SoundSample::Music`), the genres (their own genre, `SoundSample::Genre`), Fades on a win (`SoundSample::FadeOnWin`: an allowed genre and the chosen celebration, the fade taken from the setting as in a real win, O-157; a win happens only on the board, so this sample takes only `in-game` pieces, while Music, the genres and their "n of count" include the pieces of the main menu) and Win celebration (the chosen celebration). Sound, Menu music, Win music, Effects and Player window have none; an effect is heard when its level moves. A row that is off plays its sample too, because an audition follows levels and not switches; nothing is saved. The decision is silent while no device works or the build has no sound, while Sound is off, while the master level is 0%, and while every channel the sample uses is at 0% (Overall: game and win; FadeOnWin: music and win; Music and the genres: music; Win celebration: win). On a silent row there is no button, the footer names no `p`, the line under the description gives the reason, and `p` plays `SoundCue::MenuUnavailable`. A row blocked by the switch above it has no button either. `app/listen.rs` keeps the row and the sample that plays; after every input `settle_sample` ends it when the same row would no longer start the same sample
(another row — including one without a button — tab or screen, a dialog, a window that is too small, a silent decision such as a level stepped to 0%, another celebration, or the player quits). Levels, switches and the sound style reach it through `Audio::configure` without a restart. Starting and stopping a sample play no menu cue, and a step of the Music level plays no `MenuStep(Music)` while a sample really plays (`app/menu_cues.rs` records that in the place before the input); a step of any other channel keeps its cue.
*Playing line (P8-73):* `Audio::pieces` lists every music and win piece of the library (id, English title, tags and length) in manifest order; `Audio::playing_piece` names the music or win piece the running sample plays, `None` for the Sound style sample that names none and for others while no sample plays (the FadeOnWin listen names its music piece for the whole sample). `App` resolves the piece against the list (`app/listen.rs::piece_line`): a music piece takes its genre from its tag and a win piece its family (`winter` -> Winter holidays, `confetti` -> Carnival, `sweetheart` -> Valentine's Day, else `drums` -> Drum roll, `trumpets` -> Trumpets), with the one-based `index` among the pieces sharing that group and their `count`. While a sample plays with a piece, the free row directly under the Sound list (`note_area`, which holds the hidden-preview note only on tabs with a preview) draws `settings.audio.playing` centered: `Playing: <title> (<genre>, <index> of <count>)` (localized wording and group name; the title is the manifest title unchanged, so it stays English in every language, T-86). The line is absent for the Sound style sample, after the sample ends by itself (next tick) and on stop; it fits 100 × 30 in every locale and moves no row.
*Listen button (P8-53, P8-72):* a row with a sample shows a three-column button at the right end of its row, drawn and hit-tested apart from the row text (`settings/view.rs::draw_list` records it, `SoundRow::record` sees the same text as without it): `[♪]` while silent and `[■]`, bold, while this row's sample plays, in the style of the row on the focused row and in `Accent` on another (ASCII `[p]` and `[#]`; both signs come from `Glyphs::listen_icon`). The four columns are always reserved on the Sound tab, so no row moves when a button appears or disappears. A click on a button focuses its row and returns `Effect::Listen` without changing the row's value; `p` does the same on the focused row. The footer of the Sound tab shows `p Listen`, or `p Stop` while the focused row's sample plays, and omits the segment on a row without a button. `App::toggle_sample` stops the playing sample when the wanted one is the same and switches to the wanted one when another row's button was clicked. `App` stays the only owner of what plays and the view reads it as `ViewCtx::playing_sample`; a sample that ends by itself is forgotten by `settle_sample` on the next tick (`crate::clock::INTERFACE_TICK`, 200 ms, redraws after every tick), so its button returns to the play sign without any input, and reduced motion needs no case because nothing moves.
*Player window (T-86, P9-81):* the row Player window opens `Modal::Player(PlayerWindow)` (`widgets/overlay/player_window.rs`, with `bar.rs`, `eq.rs`, `input.rs`, `key_line.rs`, `rows.rs`, `speed.rs`, `table.rs`, `targets.rs` and `view.rs`), and no other row or key does. Its list has every piece of `Audio::pieces` in manifest order, so a new piece appears by itself: title, genre or win family (`–`, in ASCII `-`, for a piece of neither), where the game plays it, whether the settings let the game choose it by itself (`Game picks`: Yes or No) and its length. `App::settle_player` (`app/player.rs`) runs after every input, tick and change of the dialog: it carries out what the window asked for (`PlayerRequest`), then gives it the pieces, the piece that plays with its time, the reason of a silent sound and the timbre and sound settings (`PlayerSound`). The window never touches `Audio` or the settings. While a centred modal covers Settings, the Settings title is hidden so it does not show above the window (beside a focused docked help window it stays visible).
Up and Down are the keys of Previous and Next from every field, and those buttons show their keys from the key table (`Up: Previous`, `Down: Next` in English; localized names in every locale): while a piece plays they play its neighbour, while nothing plays they move only the choice, and at an end of the list they play `SoundCue::MenuUnavailable` and leave both. PageUp, PageDown, Home and End, the wheel and the scroll bar still move through the list from every field, without starting a piece and without moving the focus; only on the row Sound do Home and End set 0% and 100% instead, as on every sound row. Enter or a click plays the chosen piece from its start, `p` stops what plays or else plays the chosen piece, and `t` takes the next sound style from any field and leaves the focus where it is. Only Tab and Shift+Tab move the focus over the list, the rows Sound style, Sound, Position, Speed and Equalizer (and the five band sliders when Custom is selected), Previous, Play or Stop, Next and Close.
The Speed row (`speed.rs`) stands directly between Position and Equalizer as a center-zero bipolar slider from 50 % to 150 % in steps of 5 %, starting at 100 %. Left and Right step by 5 %, Home and End jump to 50 % and 150 %, and mouse click/drag maps across the 21-column track (aligned under Maximum volume and Position). Changes apply immediately and keep the current place and held notes; shown elapsed time and length stay in 100 %-speed piece time, so the progress bar keeps its places. Speed is window-local and never saved: closing the window resets it to 100 %, and game music, win pieces, effects and Sound-tab samples always play at 100 %.
The Equalizer row (`eq.rs`, `AudioOptions::equalizer`) stands directly under Speed and saves for the whole game, like Sound style; changes apply immediately without restarting playback. Its presets are Flat (default, `[0, 0, 0, 0, 0]`), Bass (`[6, 3, 0, -1, -2]`), Treble (`[-2, -1, 0, 4, 6]`), Soft (`[2, 1, -2, -3, -4]`) and Custom (five remembered sliders at 100 Hz, 315 Hz, 1 kHz, 3.2 kHz and 10 kHz, `-12..=+12` dB in 1 dB steps, rendered as center-zero bipolar tracks readable in Unicode and ASCII without color). Left, Right, Enter or a click on the row cycles presets (matching Sound style, without focus-marker arrows around the value). When Custom is active, the five sliders expand inline directly below Equalizer and still fit at 100 × 30; Left/Right step by 1 dB, Home/End jump to −12/+12 dB, and mouse click/drag maps directly across the 25-column track. Older saves without `[audio.equalizer]` load as Flat.
The Position row (`bar.rs`, drawn through `widgets/sound_row.rs::draw` with `widgets/slider.rs`) stands directly under Maximum volume using one of the two rows between Sound and the status line, so the window keeps its pre-O-206 width and height in every language. Its track has the same width and starting column as the Maximum volume track, and the time stays only in the status line below it. While a piece plays, Left and Right move 5 seconds back (clamped to 0:00) and forward (ending the piece as if it had played to its end when past the length) from the list and from the bar, and a click or drag on the bar jumps to that place (a drag that leaves the bar stays with it until released, and cancels if the piece changes). On Sound style, Sound and the buttons, Left and Right keep their present meaning. When nothing plays, the bar is drawn empty and dimmed (`░` / `:`), Left and Right refuse with `SoundCue::MenuUnavailable`, and the key line omits `Left/Right: Seek`.
The rows stand under the list and change the real settings, saved at once as in quick options, and the piece goes on: Sound style shows its key (`t: Sound style`) and steps through the styles with Left, Right, Enter, `t` or a click (`SoundField::Style`), Maximum volume is the combined row of `widgets/sound_row.rs` for the overall switch and level. On the Sound tab of Settings, `t` (`SettingsCommand::Timbre`) also takes the next sound style from any row and leaves the focus where it is; on the other tabs it behaves as `p` does there, and typing `t` into the typed number field keeps it as text. Without a working output the rows are dimmed and refuse a change, as `t` does. The chosen piece has the focus sign in the first column and the playing one `Glyphs::now_playing` (`♫`, ASCII `~`) in the second. When the game does not choose the chosen piece by itself (sound is off, its channel is off, or its genre or celebration is off), a muted line above the status line says why. The line under it says what plays with its time, else the reason why the chosen piece cannot be heard (`settings/listen.rs::output_silence`, or a level of 0% on its channel), else that nothing plays. The key line above the buttons follows the focus and names only keys that act there and that no button names: Left and Right to seek on the list and the bar while a piece plays or to change a row (with Enter to change Sound style or switch Sound), Tab for the next field, and Enter to play, restart (when the chosen piece plays now) or press the focused control; a key that would do nothing there is left out, and without a working output no key that would be refused is named.
A piece plays to its end whatever its switches say, at the current timbre and levels. When it ends by itself the next piece of the list starts once; the chosen piece moves along only if it was the one that ended. Nothing follows the last piece, Stop, the closing of the window, a next piece that cannot be heard, or a piece cut off by a lost output or a failed style: a piece ended by itself when it fell silent without a request and the output is still ready. While the window is open `Audio::hold_music` keeps the background music silent, so Stop means silence; every way of closing stops the piece and gives the music back. After Esc the focus is on the row Player again.
The reusable `widgets/slider.rs`
widget has no settings dependency: its track (`21` cells) renders active or off glyphs (`▬`/`─` or `#`/`-` when on, `░` or `:` when off), arrows step by 5, Home/End choose 0/100 (outside the Settings list, where they navigate rows), and clicks
and drags snap to 5. The filled part of a sound row's track is drawn in `Accent` on `Surface` (the scrollbar thumb's pair) inside the row text (`widgets/sound_row.rs::styled_line`). On the focus bar the whole track, brackets included, stands on `Surface` as a slot set into the bar: the filled part in `Text` (`TextMuted` on a row that cannot be used), the brackets and the empty part in `Border`. `Accent` would not do there, because in most themes it is the color of the bar, and the brackets belong to the slot because in the monochrome color vision `Text` is close to the bar too: their cells keep the filled part apart from it. Off the focus bar, a row that cannot be used (blocked, unavailable, no device) keeps the filled part in its dimmed row style. Settings sound rows also have a typed 0–100 field in place of the percentage: Enter applies
an exact value (and switches the row on, also for 0), Esc cancels, and invalid or non-numeric input stays visible with an error instead of being clamped.

### Zoom (P3-16, R-24)

`Settings::card_size` is `CardSizeSetting { Auto, Small, Medium, Large, Huge }` (`settings/card_size.rs`;
Small 7 × 5 … Huge 13 × 11) and the Settings row `Card size` in
the `Cards` tab. `Auto` is the largest size that fits, a named size is the largest the player wants: a window too small for it falls
back to the largest that fits (`CardSize::largest_fit_within`) and the game information gets the fact `Cards: <size>` (dropped first
when the header row is narrow), `Cards: <size> (auto)` when it fell back, and a fallen-back note is the last header fact dropped, after
the stock counter and the winnable answers, so the player sees that a smaller size is shown; with `Auto` there is no such fact. `BoardCommand::ZoomIn` (`]`),
`ZoomOut` (`[`) and `ZoomAuto` (`0`) are rows of `KEY_TABLE` in the help group Display, and Ctrl+mouse wheel up or down is the same
as `]` or `[` where the terminal delivers it; `+` and `-` stay `RunMore` / `RunLess`. The step is the pure
`settings::zoom_step(shown, largest, Zoom) -> Zoomed::{To(setting), AtLimit}`: `shown` is the size drawn now and `largest` the size
of `layout::compute_for_scale` with the board of the variant for the same `chrome().body`, so the inset of a field with a frame (`FRAME_INSET`, only when
`Theme::field_edge`) counts. Zooming in stops at the largest that fits and zooming out at 7 × 5, and the event slot says so
(`board.status.zoom_largest` / `zoom_smallest`, both refusals). The board returns `Effect::CardSize(setting)`, which `App` saves
with the settings; `0` says `board.status.zoom_auto`. The help window's
Display topic adds the row `Ctrl +/-/0` for the terminal's own zoom (`help.display.*`); to fit a 100 × 30 terminal the topics of the
Keys tab have no blank rows between them. The too-small notice names `Ctrl+Minus`. *Console font (T-35):* Ctrl+Plus, Ctrl+Minus and
Ctrl+0 reach `Deps::display.font` (`ConsoleFont::step(FontStep)`) before any other handling; `oxysol` wires `console::font::FontZoom`
only in the classic Windows console, every other terminal gets `NullConsoleFont`. *Following the cell size:* at the start, once the saved font is set, and
after every input but a moving pointer, the tick included, `App::follow_cell_size` compares `ConsoleFont::cell_size` with the size the window was last fitted to. When it differs,
whoever changed it (the keys, Settings, or the console itself, which zooms on Ctrl and the wheel without telling the game), it calls
`ConsoleDisplay::refit_window() -> WindowFit` (default: `Kept`). `Kept` and `Changed` settle that size; `Later` (a minimised window)
is asked again at the next input. After `Changed` the console may have cut what was drawn, so `terminal::run`
clears the terminal before the next frame (`App::take_redraw_all`). At exit the font is put back before full screen is left.

## Counters, solver questions and statistics

### Board counters, no-undo mode and seed copying (P3-12)

The game information (`screens/board/header.rs`, `Facts`) reads
`variant | seed N | Time m:ss | Moves: N | stock counter | No undo` in one header row at Compact size or as the
lines of the `Game` compartment at Standard and Wide size (the counter is the first fact dropped when the header
row is too narrow; the best time of the variant is not shown yet, the board has no access to the history) (`Session::moves_made()`; the win dialog shows the time and the moves too). The stock counter
comes from `Game::stock_status` (`screens/board/counters.rs`): Klondike "Stock recycles: N", Pyramid and
Klondike with a limit of passes
"Pass N of M" (`recycles + 1` of `recycles + recycles_left + 1`), "Last pass (N of N)" when no recycle
is left, "No passes left" once the last pass has emptied the stock, Spider "Deals left: N", FreeCell
none. It is game information and is shown only there, never in `Now:` and never beside the stock. *No-undo mode:* every game is dealt with `undo_allowed` (`Effect::Start`, `Storage::start_game`,
`SavedGame`, `BoardScreen::begin`); the engine keeps the history for replay and restore, the board
refuses `BoardCommand::Undo` and `BoardCommand::Redo` (status `board.status.undo_off`, an illegal-move cue), leaves
them out of the `Do:` row and the guide panel and adds a "No undo" badge to the game information.
`Settings::undo_allowed` is the last
choice; the game selection (also the first step of "New game from seed", and of `--seed`) shows the undo switch
`u: Undo  ● On    Off` or `u: Undo    On  ● Off` (chosen answer marked by `Glyphs::selected`, not bracketed; the key and
`menu.undo_label` in the form of rule 15, without the key while the search field takes the letters),
switched by `GameSelectCommand::ToggleUndo` (`u`), the editing keys, a click on an answer (which sets it) or a click
on the label (which flips it), through `Effect::Apply`. A new game from the board keeps
the mode of the running game; "Play again" in the statistics replays the row's own mode.
*Game menu (P4-09, O-123, P7-60):* the game selection lists the variants under family headings in the order of
its catalog (`Deps::catalog`, handed in as `Catalog::STANDARD`, which holds `GameFamily::ALL`)
(`game_ui.rs::family_title_key(family)` names the heading, `family_ui(family).popular`
marks the star), the favourites group first; a favourite appears only
there. A folded or unfolded group is a `GameGroup` — `Favourites` or `Family(GameFamily)` — saved as `favourites` or
the `GameFamily::key()` of the family, so the saved settings of an older version read back unchanged. A star (`Glyphs::star`, `*` in ASCII) marks the popular games (`family_ui(family).popular`, exhaustive on `GameFamily`), a favourite carries `Glyphs::favourite`, `Glyphs::saved` (`■` in Unicode, `=` in ASCII) marks every game with an unfinished deal waiting to be resumed (named together in `menu.legend`), and no other game carries a mark. Choosing a game with a waiting deal from the list resumes that deal without a question (and its footer shows `menu.resume` for `Enter`); starting another game leaves every waiting deal untouched and asks nothing. The question (`menu.confirm.start_over_saved` or `board.confirm.new_game`) comes only when the same variant is dealt anew over a waiting deal with at least one move. Before entering the menu or game list and before dealing or resuming, `App` refreshes all waiting deals from `Storage::saved_games` so another window's deal is never overwritten without a question. `Settings::favourites` (a list of
variants, an older value without the field loads as empty) is toggled by `GameSelectCommand::ToggleFavourite` (`f`, or
`Ctrl+F` while typing in the search) or a click on the
marks, through `Effect::Apply`. The undo and winnable switches show the chosen answer with `Glyphs::selected` (`● On`, `* On` in ASCII); one muted line under them is always reserved and shows `menu.winnable.no_search_hint` only while `winnable_only` is on and the focused game has no search for the current options (a focused switch keeps the note of the last focused game; a heading shows none). A free row stands between the search field with its legend and the first family, every row is padded so the focus bar spans the list, and the list stays one column on large windows. Headings also take the focus and carry `[-]` (open) or `[+]` (folded, with the game
count) in both Unicode and ASCII modes; Enter, Space or a click on a heading, and Left/Right on a heading or any
variant of it, fold and unfold the group (`Settings::folded_families`; a family
that is not in it is open). `/` or a click on the field opens a search that filters by variant name while typing
(`GameSelect::captures_text`, so letters are text and not shortcuts) and temporarily opens matching folded groups
without changing `folded_families`; Esc closes it first and a second Esc goes back. Once a game really starts on the
board (`App::goto`), the search is closed and emptied while favourites, folded groups, the focused game and the toggles
stay as they are; cancelling the "start over saved game" question or a winnable-deal search leaves the search open. The list scrolls to keep the
focused row (and its heading when a variant is focused) in view; the mouse wheel scrolls by 3 rows without moving
focus off a visible row (moving focus to the nearest visible variant if it leaves the view), PageUp/PageDown move
focus by one page, Home/End jump to the first/last variant, and when the list is longer than its view it draws the
shared vertical scroll bar (`widgets/scrollbar`) at its right edge (a click on the track pages, dragging the thumb
scrolls). The key line names only the keys that act in the current focus and that no button or switch names (`Fold`/`Unfold` on
a heading, `Play`/`Seed options` on a variant, `On/Off` on a switch, `Ctrl+F: Favorite`, `Clear` and `F1: Help` while typing in search). The search
button `[ /: Search ]` becomes the field `[ Search: … ]` while it is open.
*Variant presentation table (P7-60, T-72):* `game_ui/variant_ui.rs` holds one exhaustive `const fn variant_ui(variant) -> VariantUi`
over every concrete `Variant` (no `_` or `Family(_)` arm) with literal localization keys (`difficulty_key`,
`hint_key`, `goal_key`), backing game-select hints and the guide goal.
The name of a variant and the two names of a family are put together from the key core gives them by
`game_ui.rs` (`variant_label_key`, `family_title_key`, `rules_name_key`), as are the name and the
condition of an achievement from its identifier (`events/achievements.rs`); a test checks every such key
against the catalog of each offered locale. The family table `game_ui.rs::family_ui` holds, for every
`GameFamily` in one exhaustive match, whether the menu marks it as popular, its `BoardLayout` and its rules page,
and `GameGroup` matches exhaustively on `GameFamily` too; board presentation and interaction (`marks::completion`, stock verbs, pair-removal fallback,
guide waste/run/stock rows) read `Variant::spec()`. Adding a variant to an existing family therefore touches `game_ui/variant_ui.rs`
and the `common.variant.<key>` text in every complete locale (and, when it has a solver, the curated table).
*Restarts (P4-05):* Restart stays allowed without undo but is counted. `BoardScreen::restart` returns whether it
counted (only when `undo_allowed` is false) and `App::restart_game` then calls `Storage::record_restart` at once, so
a quit or a crash cannot lose it; a game with undo never counts one. The header shows `Restarts: N` (`Od nowa: N`)
after the `No undo` badge once N is above 0 (`BoardScreen::restarts`); a resume reads N back from the history row
(`App::stored_restarts`). When the header row is too narrow the stock counter goes first and the winnable answers next (a fallen-back
card size note goes after them; see Zoom), so the badge and the count stay at 100 columns. The header row keeps one cell free at its right edge: a droppable fact goes earlier when the facts that cannot be dropped fit without it, and otherwise the row uses the full width rather than clipping them; the corner badge keeps the same cell free. The
saved game keeps the mode: `SavedGame::undo_allowed` has a serde default of `true`, and `SqliteStorage`
reads it from the `games` row of the saved game's id (a left join), so the database schema is unchanged.
*Copy the seed:* `BoardCommand::CopySeed`, key `c` (help group Game; `StatsCommand::CopySeed` on the statistics screen is the same
key and the same effect), and a click on the seed (underlined, in the header row or in the `Game` compartment), return
`Effect::CopySeed { variant, seed }`; `App::copy_deal` copies `<variant key> <seed>` (for example `klondike_one 42`,
through `clipboard::format_deal`) and announces the result on the statistics screen and as the last event of
the board (`board.status.seed_copied` / `stats.copied` with `{deal}`, or `seed_copy_failed` / `stats.copy_failed`
when the clipboard fails; the deal is always visible as text, and a copy failure names it). The statistics summary has one group per variant and mode with a finished game
and leaves the history list at least 4 rows at the minimum size (`MIN_LIST_ROWS`).

### Winnable deals (P3-20)

`solver.rs` holds the service the TUI asks: `Proof { Winnable, Unwinnable, Unknown }`,
`Query { id, variant, seed, options: GameOptions, played: Vec<Move> }` (`played` is empty for a deal, and the moves from the deal to a position
in play otherwise, O-115), `Answer { id, proof, moves, level, nodes, stopped }`, `enum Lane { Deals, Position }` and
`trait Solver { submit, cancel(lane), poll }`. A query belongs to the lane `Query::lane` names: a position in play has its
own, so it never waits behind a batch of deals. `submit` queues a query and never blocks, `poll` returns the answers that
arrived, oldest first within a lane, `cancel(lane)` stops any running query of that lane within one poll (`STOP_POLL_NODES`)
and drops the queries of that lane not yet started, leaving the other lane alone; a stopped `Answer` stores no proof and is
never shown as a verdict. The binary wires `oxysol::solver::ThreadSolver`: one
worker thread per lane, both written once (`Worker`), each with its own generation counter for cancelling and its own
answers, running `oxysol_tui::solve_query`, which calls `oxysol_core::solve_stoppable_with` with
`SolveBudget::default_for_with(variant, options)` and then `curated::rating::level_of_win` for the level of a win
(`Answer::win` gives `Win { level, length }`), both lowered below the UI thread; at most two searches run at the same time,
one per lane, and at most one heavy search (`Query::is_heavy` → `oxysol_core::is_heavy_search` / `SolverRecipe::is_heavy`, against `HEAVY_THRESHOLD_BYTES`, T-70) runs at a time, so when `Lane::Position`
needs a heavy search while `Lane::Deals` runs one, the deals search is stopped and re-asked after the position answer, keeping
both lanes together within 32 MiB of solver heap. A thread that has stopped answers `Unknown` for every query of its lane, so a search never waits for
ever; when the threads cannot start `main` uses `NullSolver` (answers `Unknown` at once). `App` polls on every input, and
the event loop's tick (`crate::clock::INTERFACE_TICK`, 200 ms) advances a search. *While the solver works (P8-31)* the four places that wait for it (the
winnable-deal search dialog, the `This deal` fact of the board header, the check in the statistics and the in-play
check of O-115) show one `SolverWorkWidget` (`widgets/solver_work.rs`): a sign beside the word the place already had,
turning with the tick (`▲ ► ▼ ◄`, ASCII `| / - \`) and still with reduced motion (`●`, ASCII `*`). After
`STOP_HINT_AFTER` (1 s) the line adds the seconds worked and how to stop: `Esc` in the search dialog, elsewhere the stop
key `t` of the key table or a click on the line; stopping works at any time and starts nothing in its place.
`Settings::winnable_only` is the option `w: Winnable deals only  ● On    Off` / `w: Winnable deals only    On  ● Off` of the game selection
and the `Winnable deals only` row of Settings `Rules` — one label key (`settings.row.winnable_only`) and one pair of
state words (`settings.value.on`/`off`) for both screens, the chosen answer marked by `Glyphs::selected` so the state reads by shape
(focus ring: list, undo switch, this switch; a click on an answer sets it, a click on the label flips it), remembered
through `Effect::Apply`. *Search:* a new game whose
seed is `None` (`Effect::Start`, from the selection or from the board's "new game") with the option on starts a
search instead of dealing: `app/search.rs` (state) and `app/deals.rs` (flow) queue
`SEED_CAP` = 40 fresh seeds from `Deps::seeds`. The progress dialog (`Modal::Text(TextDialog::Search(SearchProgress))`,
"Seeds tried: N of 40") appears only when the search lasts longer than `SEARCH_DIALOG_DELAY` (500 ms) and,
once it appeared, stays at least `SEARCH_DIALOG_MIN_SHOW` (1 s), also when a winnable answer arrives earlier,
so a quick search never flashes it; both times come from the `Instant` the event loop hands to `App::handle`,
and `App::advance_search` checks them after every input. While the search runs without its dialog it takes the
keys and the mouse: `Esc` cancels it and every other input waits instead of reaching the screen below. The first
`Winnable` answer deals that seed and marks it, and the Cancel button (`Effect::SearchStep(Cancel)`) drops the
search and leaves the previous screen and game as they were. When all 40 answers are in and none is winnable the dialog offers
"Play as unknown" (the first seed the solver could not decide; absent when every seed was proven unwinnable),
"Keep searching" (another 40) and Cancel. In the game selection the variants that the solver rarely proves
(`solver::slow_to_prove`: Pyramid Classic, Yukon Russian Solitaire, Scorpion and
Three Blind Mice) carry
"(the search can take long)" while the option is on, and the dialog repeats it. A variant the solver has no model of
(`oxysol_core::solver::has_model` false: La Belle Lucie) is dealt from a fresh seed at once, without the
dialog, and a typed seed of it would not be queued for a check (the header says nothing). *Seeds the player chose are never replaced:* a typed seed
(`Effect::Start` with `Some(seed)`: "New game from seed", `--seed`) and a replay from the statistics are dealt as
they are and queued as one background query; a resumed game is checked again. The answer sets
`BoardScreen::set_deal(DealCheck)`; `DealCheck { Unchecked, Checking, Known(Proof) }` adds one fact to the game
information (`Facts`, so the Compact header row and the `Game` compartment both show it): `This deal: ▲ checking...`
(the sign of `SolverWorkWidget`, below),
`This deal: √ winnable, hard`, `This deal: ? unknown`, `This deal: × not winnable` (a sign and a word, from `Glyphs::proof_mark`: `√` in the Unicode WGL4 set, `✓` in Font mode where `oXySol Mono` already has U+2713, and `+`, `x`, `?` in the ASCII glyph
set); a random game dealt without the option says nothing until `w` asks (below). Every
proof of the running deal is written to its history row with `Storage::record_proof` (a failure is logged, not
alerted: the mark is advisory). The statistics history has a `Winnable` column (`yes`, `no`, `unknown`, and the
legend's own `· not checked` when unchecked, O-97; `w` and `W` say `board.status.winnable_off` when only games
the solver does not cover are left to check, and their mark stays); its `Result` column is coloured through theme tokens (won
`Success`, abandoned `TextMuted`, in progress `Accent`) and keeps its words. Schema v3 adds `games.proof TEXT` (NULL, `winnable`, `unwinnable`, `unknown`) by forward migration.

### Winnable check in play (O-115, T-47, T-67)

`BoardCommand::Winnable`, key `w` (help group Moves), asks two questions at once
and a click on its entry or button does the same. *This deal:* the proof the deal already has (`DealCheck::Known`), or the
check of `start_check`, which `w` starts for a deal nobody asked about; its answer is written to the history row as for a
chosen deal and nothing else is stored. *From here:* a `Query` with `played` from `Session::played` (a read of the log, no
copy of the record) on the `Position` lane. `BoardScreen::winnable` refuses with the status `board.status.winnable_off` and
the refusal cue when `solver_covers` is false (a variant without a model) or the game is won;
no query is sent, and the possible moves entry is inactive with the reason `board.moves.reason.no_check`. While cards are
carried the check works, the position being the same. The state lives in `app/winnable.rs`: `Asked { spot, stage }`, with
`Spot` the variant, the seed, the options and the moves played, and `Stage` `Checking(id)`, `AtDeal` (nothing played, so the position
is the deal and shows the deal's answer) or `Known(proof)`. `App::attend_solver` runs after every
input, once the input and the auto-finish have made their moves: it drops the answer of a position the game has left (a
move, undo, redo, auto-finish, another game) and cancels the `Position` lane, and only then reads the solver's answers, so
an answer that is already waiting is never given to the new position. Starting, resuming and restarting a game drop the
answer too, because the new game may be at the same `Spot`. No command that moves cards knows about the check; an answer
with an old id belongs to no stage and is ignored. `w` again at the same position asks nothing: while it is checking
nothing happens, with a result the status line repeats the answer (of a win, its length and its level in turn). The two answers never contradict each other: a
winnable position makes the deal winnable (shown, and stored as for any proof) and ends a check of the deal that still runs, so
the deal is then winnable without a level (`This deal: √ winnable`); a deal that is not winnable is the answer
for the position too: it is not asked, and a check of it that runs or has ended as unknown becomes not winnable. The
answers are the facts `This deal: ...` and `From here: ...`, in this order (`Facts`, fed by `BoardScreen::answers`; the
header drops the stock counter first, then the `From here` fact, then the `This deal` fact, and a fallen-back card size note after
them); when the facts have no room
for an answer, the status line (`event`) tells it once
when it arrives (`board.status.winnable_*`), and says "Checking..." after the `SolverWorkWidget` sign only while a question is being checked. "Winnable"
means that every card is known, face-down cards and stock included; that sentence stands in the guide window (`g`) and in "How to play", not
in the facts. The check marks nothing in the statistics and counts as no hint (T-67). The `Do:` row part is the first to
go (`priority::WINNABLE`), the possible moves panel has one entry more (`moves_rows` grew by one row at every interface
size), the guide panel one key row more (`w`); what a guide panel gives up when it is too short stands in [Board guidance](#board-guidance-p3-11).

*How hard a win is (T-107):* the two facts name the level of a win in words of their own, `This deal: √ winnable, hard` for the
whole game and `From here: √ winnable, rest: easy` for what is left of it (`board.level.*`, `board.level_rest.*`), or `not rated`
when the rules in play have no limits. The other answers have no level. `BoardScreen::{win, set_win}` hold the two wins and
`screens/board/win_told.rs` writes their texts. The status line has no room for the level and the length together, so it tells
what the facts leave out: the length when they show the level, otherwise the level, and `w` then tells the other. After a question
about a position a late answer about the deal, of any kind, changes the facts and the guide window only, never the status line. The length reads "a win in about N moves was found", N in steps of five
(`LENGTH_STEP`), and never says that N moves are needed, because the solver does not look for the shortest win. The guide window
has both levels and both lengths and explains the level (`board.guide.level_note`). In the row of the quick options an answer that
does not fit in full leaves out the word for a win, which its sign says too (`BoardScreen::short_answers`).

### Best move / super hint (P8-32, T-70)

`BoardCommand::BestMove`, key `b` (help group Moves), in the guide, in the
`Do:` row, in the help and as a button of the quick options (`QuickButton::BestMove`, closing the dialog when pressed so the
highlighted card shows on the board). It shares one path to the solver (`app/best_move.rs`, `App::ask_best_move`) with
full-knowledge hints (`HintMode::Full` on `h` dispatches `Effect::FullHint` when the winnable check covers the variant).
`Session::hint` still asks the solver itself (`full_solver_move`, at the hint budget) for a position with no unknown card
under the player's knowledge, and for full knowledge where the board does not dispatch `Effect::FullHint`. It uses the same `Lane::Position` query (and `Lane::Deals` at deal start) as O-115, reuses cached
`Answer.moves` and verdicts without starting a new search, and shows the animation and stop (`t` or click) of P8-31.
Answers: a proven winning move (marked and counted like a hint for O-121 / "Win without help", noting that it looks at hidden
cards), **No win is possible from here** (only after a complete search, opening the no-win dialog), or **Not found** (when
the budget ran out, offering the normal `rule_hint` without another search). The winning line (`BestLine`) is kept while the
player follows it forward so each next move comes at once without a new search; another move, an undo, a restart or a new
game drops it. A variant or rule option without a solver refuses with `board.status.best_move_unavailable` while the normal
hint keeps working. `Settings::best_move` sits in Gameplay and in
Quick options (`Aid::BestMove`): when off, `b` is refused with `board.status.best_move_off` (naming the setting), the action
is removed from the guide, the help Keys tab, the `Do:` row and the quick options buttons, and no
search starts.

### Assist counters (P4-06)

`AssistCounters` (`storage/counters.rs`) counts per game the moves made by hand (`manual`), by
the quick move keys (`a`, `e`) or a double click (`quick`), by the auto-finish (`finish`, counted apart), the quick moves that found no
target (`failed`) and the longest run of quick moves (`longest_streak`; a manual move ends the run, the finish and a failed
attempt do not). `BoardScreen` tallies them in `play_from` (`board/assist.rs`); `App::save_board` writes them with the saved
game through `Storage::record_assist`, a resume reads them back and starts a new run, a restart or a new game starts from
zero. It also counts the hints shown (`hints`, only a hint that really showed a move; the board marks it dirty so the count
reaches storage before a quit or a crash, like `failed`) and the moves taken back (`undos`, only a successful `Session::undo`;
a redo counts nothing and a refused undo counts nothing). A restart of a game with at least one applied move counts one undo
and keeps both counts, so the fact survives a restart, a quit and a resume; a game is without help (`without_help`) when both
are zero, and a win then emits `AppEvent::GameWon { without_help: true }` (O-160). Neither count enters `decided()`,
`share_percent()` or `is_assisted()`, and the Statistics screen does not show them. The share is quick moves over manual plus quick moves, the finish excluded; a game is assisted when the share is above
`ASSISTED_ABOVE_PERCENT` (80) with at least `ASSISTED_MIN_MOVES` (10) such moves. The counters are information only and never
block a move. The game has no separate auto-move to the foundations, so only the quick move and the finish are counted.

### Statistics (P4-04)

`screens/stats.rs` (+ `stats/`: `summary.rs` pure statistics, `format.rs`, `time.rs`
the dates in `Deps::zone`, `list.rs` selection and scrolling, `view.rs`). The main-menu item "Statistics" opens it; `App` reads `Storage::history`
when the screen opens (a failure is logged and the screen says so) and hands the rows to `StatsScreen::show`.
A summary per variant and undo mode (games played, won, win rate, best winning time, fewest moves in a win,
current and longest streak; once a game without undo has finished, a "No restart" column beside the wins counts the wins
without a restart, `-` for the undo rows; only finished games count, an abandoned game ends a streak, wins without a move
count are skipped for "fewest moves") sits above the history list, newest first: date and time in `Deps::zone`
(O-97), game, seed, result, playing
time, moves, restarts (P4-05: the count for a game without undo, `-` with undo). The heading says "local time" when `Deps::zone` is `Zone::Local` and "times in UTC" when it is `Zone::Utc`, so the label is always true. The binary (`src/main.rs`) reads the system offset with the `time` crate (feature `local-offset`, the O-97 dependency) as the first step of `start`, before any thread exists, and falls back to `Zone::Utc` with one INFO log; the TUI never depends on `time`. The status line under the buttons shows the
assist line of the selected game (P4-06; `stats/assist.rs`): the share of automatic moves, the failed quick moves, the longest
run of quick moves, the auto-finish moves and the tag "assisted game"; the line is empty for a row without counted
moves. The summary has an "Assisted" column (finished games above the threshold) from 110 columns. Enter replays the selected row (`Effect::Replay` with its variant, seed, rule options and undo mode), `c` copies the deal
(`Effect::CopySeed { variant, seed }`); both are buttons too, as is Back; Up/Down/PgUp/PgDn/Home/End and the wheel move the
selection; the selected row is marked with the focus glyphs. The buttons name their keys, and the key line names the others: Up/Down when there is more than one game, Tab, Enter and Help. `Left` and `Right` move between the buttons while a button has the focus (wrapping at both ends and leaving the list alone). While a button has the focus, the selected history row keeps a non-color mark (`●`, `*` in ASCII). The footer's `Enter` label matches what `Enter` does at the focused element (`Play again`, `Copy seed`, `Check`, `Check all`, or `Back`). `App::copy_seed` calls `Clipboard::copy` and tells
the screen, which announces `stats.copied` with the deal (`Copied klondike_one 42`) or `stats.copy_failed` with the
deal it could not copy on its status line; the deal is always visible as text. Move count rule: a game's `moves` is `Session::moves_made()` when it
ends — each executed move counts once, an undo takes one back, a redo puts it again, a restart resets it. The list takes as
many rows as it shows games and scrolls beyond them; the legend, the buttons and the status line follow it directly. The
rows it does not need go first to the air around the table, in this order: one free row between the note (or the summary)
and the history heading, one between the last row and the legend, one between the legend and the buttons; only what is
left after that is split between above the summary and below the status line. So the title stays in the first row, the
key line in the last, a short history stands in the middle of a larger window with air around its table, and with no
rows to spare (a long history at 100 × 30) everything stands exactly as it did. The one gap row between the summary
and the heading that is there when no note is shown stays one row. When the history holds a game in progress, the row
between the summary and the history heading says that games in progress are not counted in `Played`
(`stats.position_note`).

## Failures and small terminals

### Storage failures

A failing load or save is logged once in `App` and shown as an `Alert`; settings
hold for the session, a game that could not be recorded is still played.

### Too small

Below 100 × 30 cells (T-11) only a notice with the current and required size is drawn;
it names `q` and carries the quit question when `q` or Ctrl+C asks, and only `q` and Ctrl+C work.
The board clock stands still while the notice is shown.

## Texts and languages

### Localization

`i18n::t(key)` and `tf(key, params)`; the locale is a per-thread setting
(`set_locale`). A key is `<area>.<table path>.<name>`, the area being the file name under
`locales/<lang>/` (`common.menu.new_game` is `[menu] new_game` in `common.toml`). Fallback is per
key (T-38): a key the locale lacks reads the `en-US` text, then the key itself; a counted text
(`tn`) the locale lacks in the needed form reads the `en-US` text of the same form, then the
`_other` text (the locale's, then `en-US`'s). Parity is checked by `i18n::diff::diff`, which
compares a locale with `en-US` (plural groups by the forms of the locale's rule) and reports
missing keys, extra keys and `{placeholder}` mismatches. A complete locale must have none of the
three; an incomplete locale may miss keys but has no extra key and no placeholder mismatch
(`Diff::passes`). So a new English key goes into `locales/en-US/` and every complete locale, or a
locale that cannot get it yet is set back to `complete = false` and shows English for it.
`cargo xtask-art locale-diff [<lang>] [--ref <git-ref>]` prints the same report for one
locale (or a one-line summary per locale) and exits non-zero when anything differs. The
game-list search folds its needle and the labels with `i18n::fold_search`, which in `tr-TR`
keeps the dotted and dotless i apart (`I` to `ı`, `İ` to `i`). Tests also
check that every `"<area>.…"` literal in the sources exists.

### Locales (O-41, T-36)

`i18n/locale.rs` holds the one list of locales: each line names the
`Locale` variant, its folder (also its serde name), its plural rule and its flag constant; the
macro builds `Locale::ALL`, `id()`, `plural_rule()`, `flag()` and the embedded sources. Each folder
has the eleven area files and `meta.toml` (`own_name`, the language's name in itself, shown in the
selector and the Settings Language row; `complete`). Only complete locales are offered:
`Locale::offered()` feeds the main-menu selector and the Settings Language row; a saved setting
(on load in `App`) or an environment language (`LC_ALL`, `LC_MESSAGES`, `LANG`, matched on the
language part by `Locale::from_language_tag`, so any `pt` is `pt-BR`; a `zh` tag with `TW`, `HK`,
`MO` or `Hant` matches nothing, never Simplified Chinese) naming an incomplete locale
falls back to `en-US` through `Locale::or_source()`. Before the game starts, the help, the version, the usage errors
and the startup messages pick their language in `src/startup_locale.rs`: the saved language (read only, through
`storage::saved_locale_id`, never creating the database), else the system language (on Windows the user interface
language), else `LC_ALL`, `LC_MESSAGES` and `LANG`, else `en-US`. UI tests that check fit or text iterate
`Locale::offered()`, so a translation is checked as soon as it is marked complete. A listed
locale with `complete = false` is invisible until its translation card turns it on; today every
locale is complete.

### Plurals

A counted text is a key group `<key>_one`, `_few`, `_many`, `_other`, read with
`i18n::tn(key, count, params)`, which picks the form by the locale's CLDR rule for whole numbers
(`PluralRule`: `OneOther` for en, de, nl, it, es, sv, tr; `ZeroOneOther` for fr, pt-BR; `Polish`;
`EastSlavic` for uk; `Czech` for cs, `few` only for 2–4; `Romanian` for ro, `few` for 0 and
2–19 in every hundred; `OtherOnly` for id, zh, ja). A locale has exactly the forms of its rule
(`PluralRule::forms`: one/other, one/few/many, one/few/other or other only); the parity test
enforces it for every locale (a form of the rule may be missing
only in an incomplete locale, which then reads the English text). A plural group is recognized by en-US having
both `<key>_one` and `<key>_other`.

### Text width (P9-16, T-62)

Every screen, panel, overlay, table, button, text field and mouse hit box measures shown text in
terminal cells through one shared helper module (`text.rs`: `width`, `columns_of`,
`char_width`, `pad_right`, `pad_left`, `take_cells`, `take_cells_end`, `fit`, `clip`, `clip_end`,
`clip_start`, `wrap`, `wrap_tokens`). Widths come directly from Ratatui's `Span::width`, so what is
measured is always what Ratatui draws, including two-cell wide characters (Chinese and Japanese).
Cutting never splits a wide character and fills any leftover cell in fixed-width slots and clipped
card text so borders and columns stay straight; tokens wider than the wrap width (such as prose
without spaces) wrap between characters, matching `Paragraph::wrap`; and mouse targets, value
arrows, sliders, underlined seeds and text cursors follow display cells rather than character
counts. A `#[cfg(test)]`-only synthetic wide-character catalog (`i18n::TestCatalogGuard` and
`wide_locale_tests/`) checks every screen and overlay at 100 × 30 without exposing a test locale to
players or linking it into non-test builds.

### Adding or translating a locale

A new language adds one line to the list in
`i18n/locale.rs` (variant, folder, plural rule, flag), its flag in `i18n/flags.rs`, and
`locales/<lang>/` as a copy of `en-US` with `meta.toml` saying `complete = false` (plural groups
given the forms of its rule). It ships hidden. A translation PR then only replaces the eleven area
files of that folder (same keys, same `{placeholders}`, the plural forms of the rule) and sets
`complete = true` in its `meta.toml` (the one line a translation card flips to offer the
language, P9-17); `cargo xtask check --quick` then runs the key-parity,
placeholder, fit and layout tests for it as well. No code changes.

## Board interaction and layout

### Board interaction is shared by all games

After a source is picked, the TUI filters
`legal_moves()` by `Move::source()`, highlights targets and applies the matching move. A move with
no target (a king in Pyramid or Thirteens) or whose only destination is the waste (Golf and
TriPeaks, where the game has no foundation) applies immediately on a single `Enter` or click. A
second press on the same pile within the double-click window after such a direct play is ignored,
so double-clicking does not play a card uncovered underneath. A pair in Pyramid and in the Monte
Carlo family is picked from either card.

### Board controller (`screens/board/`)

The cursor is a pile plus a depth (cards from the top; only a
column has more than one). Left/Right/Up/Down go to the nearest pile in that direction by
`BoardGeometry` (a row counts twice a column, off-axis piles are penalized). In Pyramid (Classic and
Relaxed) and TriPeaks, `Up` and `Down` instead step row by row through `RowWalk` (`step_row`), passing over
empty rows and returning to the starting column where possible; after a removal, undo or redo in
Pyramid (Classic and Relaxed only), focus moves to the nearest free (uncovered, non-empty) pyramid card, or to the waste or
stock when usable if the pyramid has no free card. Up deepens the focus
inside a column and leaves it upwards at the deepest card; Down lifts it and, from the top card, goes to the pile
below; with no pile below it jumps to the deepest card and so takes the whole run, the
quickest way to pick one up. This is wanted (T-115), not a fault. A *row* is the piles whose slots start at the same height (`screens/board/rows.rs`), so it follows
the drawn table also in Pyramid and TriPeaks; empty Pyramid positions belong to no row. `Left` on the first pile of a row goes to the
last one, and `Right` on the last one to the first. While a card or pair is carried, `Settings::carry_navigation` (`CarryNavigation`,
Gameplay tab, T-133) decides what `Left`, `Right`, `Tab` and `Shift+Tab` do, taking effect at once in a running game: `TargetsOnly` (the
default) steps from legal target to legal target (the destinations of `pick.choices`, excluding the source, ordered row by row from top to
bottom and left to right, wrapping round; from a pile that is not a target, forward moves to the next target after it and backward to the one
before it; when the possible moves panel is open, `Tab` and `Shift+Tab` continue through the panel after wrapping past the targets while
`Left` and `Right` stay on the targets; with no target available, the board reports `board.status.no_targets` with the illegal-move cue),
and `EveryPile` keeps the earlier movement over every pile for all four keys. `Up`, `Down`, row keys, `Home`, `End`, `Esc`, `Enter`, digits
and the mouse keep their behaviour while carrying. The board has four keys of its own in the key table, with their own words in the help:
`Shift+Up` or `PgUp` (`BoardCommand::RowUp`) and `Shift+Down` or `PgDn` (`RowDown`) go straight to the row above or below from any depth,
to the pile closest to the column where the walk began, so the way back ends on the same pile; at the outer row nothing moves and no run is
taken. `Home` (`RowStart`) and `End` (`RowEnd`) go to the ends of the row. All of them work with a card in hand and leave the possible moves panel for
the board. While a window has the keys, `PgUp`, `PgDn`, `Home` and `End` keep their meaning of lists there (`action_for_overlay_key`). The help writes the
arrows of the two Shift keys as signs (`Shift+↑`), because words would make the window wider than the smallest screen. `-` and `+` always wrap inside a pile with more than one card: `-` lifts
and jumps from the top card to the deepest one; `+` deepens and, at the deepest card, returns to the top one. Empty Pyramid positions are skipped. In Pyramid, pressing Enter, `a`, or clicking a free card that has no free partner shows `board.status.no_partner` (`No free card makes 13 with this one.`). In the FreeCell family, selecting cards that do not form a movable sequence returns `MoveError::InvalidSequence` rather than `CountOutOfRange`. Enter/Space on a
pile picks, on a target drops, on the stock draws (a click too; with a Pyramid card in hand whose partner lies on
the stock, the stock is a target); a drop on a pile that is not a target is tried
against the engine and shows its `MoveError` message. A drag released where the card cannot go follows `Settings::wrong_drop`: `Back` puts it back, while `StayInHand` leaves it carried exactly as a click pick (the same marks, a click places it, Esc or a right click puts it back), with the refusal message still shown when a pile refused it. A release beside every pile follows the same setting, a release on the pile the card came from keeps the pick as before, and moves by key do not change; pair games follow the same setting. A refused click keeps the card in hand, and a card put back by a drag or a right click starts no double click. A key press, a resize or a move of the pointer without the button ends a drag whose release never came (`App::settle_presses`): the card stays in hand, and a click drops it. Esc cancels a pick, otherwise leaves for the
menu. In a game with no stock and a redeal (La Belle Lucie), `s` also plays `Move::Redeal` alongside `Shift+D` (and refuses identically when no redeal is left). Undo on a won game is refused with `board.status.won_no_undo`, also by decision T-115. A failed replay during undo or redo logs one `warn` with the error chain and opens the damaged-save alert `common.error.resume` instead of saying `board.status.nothing_to_undo` or `nothing_to_redo` (T-120). A failed replay when the hint knowledge changes is logged once too, and the same text stands once in the status line, because the change is applied while the board is drawn. Every `MoveError` has a key `board.error.*`; other messages are `board.status.*`.
Restart and new game (only when moves would be lost, see Autosave) and quit ask through `Modal::Text(TextDialog::Confirm)`, whose Yes applies `Effect::Restart`, `Effect::GiveUp` (the boxed `Start`, `Replay` or `SameSeed`, dealt without asking again) or `Effect::Quit`.
The screen collects `SoundCue`s and `App` plays them after each input (`BoardScreen::take_cues`);
`persist()` raises a flag after every session change; `App` reads it (`BoardScreen::take_dirty`)
at the end of each `apply` and saves (see Autosave below). A win opens `Modal::win()` (help, pause, win and dialogs are drawn by `widgets/overlay/`); a
position without legal moves shows a status message. *Win dialog (P3-24 part 2):* `App::open_modal` fills `best`
(`app/records.rs`, `personal_best`): the time is a personal best when it beats the shortest earlier win of the same
variant and undo mode that `Storage::best_win` answers (the game itself and open, lost or deleted rows do not count),
the moves when they beat the fewest; a tie and a first win are no best. Three buttons, `New game`, `Same seed` (`Effect::SameSeed`, which deals the same
seed again through `start_game`) and `Menu`; Tab and the arrows move the focus, a click presses. `Modal::Text(TextDialog::Pause)` hides the cards and both side panels
(`BoardScreen::set_covered`; while covered the board is laid out without the guide and moves
panels, so the header row with the clock stays at the top, P8-66); the clock stops for every modal and after a win.

### Auto-finish (P3-19)

`board/finish.rs`. After every change `settle` asks `Session::forced_finish`
and keeps the moves (`forced`). While the setting `auto_finish` is on, `BoardScreen::advance(now, auto)`,
called by `App` after each event while the board shows with no modal, plays them one per `STEP` (400 ms)
through `play`, so the history and statistics see every move; the status line shows
`board.status.finishing`. Any key or mouse press calls `interrupt_finish`, which leaves the position to the
player until it changes; the `f` key (`BoardCommand::Finish`) restarts the paced finish. With the setting off, `f`
plays all moves at once; the action line offers `f: finish game` when a forced win is not played out by itself.

### Geometry

`layout::compute_for_scale(board, variant, &piles, room, limit, wider_fan, interface_size) -> BoardGeometry`
takes the `&dyn BoardLayout` of the family (`family_ui(variant.family()).board`), calls it and clamps every rectangle to
`body`. `room` is a `Room { area: body, margin }` (a `Rect` alone has no margin): `margin` is the thickness of the
aura the player wants (`Settings::aura_rings`: 1 thin, 2 thick, 0 for marks only), kept free on every side of the
cards. At each card size, largest first, the board keeps that margin, else one cell; a smaller card is taken only
when not even one cell fits, and no margin only when no card size leaves one. To keep it, columns take the rows out
of `FAN_BUDGET` and narrow the gaps to one cell, and Pyramid and TriPeaks take one row less per step (at least two)
and one row above the base row. `BoardGeometry::margin(body)` is the room that is left, and `aura::draw` draws no
more rings than that. The test support wraps it as `compute`, `compute_within` and `compute_with` at
`InterfaceSize::M` without a margin, and as `compute_on_screen` with the default one. It returns rectangles for piles
and cards (`BoardGeometry::hit(col, row)` for the mouse); `layout::chrome_panels_for` splits the screen into
an optional header row, the `field` (the playing area), its `body` (the area to pass to `compute`) and the two
rows of the controls strip; `chrome_with(area, guide, frame)` also reserves the full-height guide panel at the
right and drops the header row when the panel is there (see Board guidance), and insets `body` by `FRAME_INSET`
(one cell) when `frame` is set, which is `Theme::field_edge()` of the theme with the table color of the player (`Theme::with_table`). It is set when the
theme asks for the frame, and whenever the drawn colors of the felt and of the background around it are closer than 3:1, at any color depth and
with any table color. Then `widgets/edge.rs` draws the one-cell field frame (`┌─┐│└┘`, ASCII `+-|`) on the ring of `field` in
`Theme::field_frame()`: `Border`, or `Text` when the border of a player's own theme is itself below 3:1 on `Background`. Otherwise
`body == field` and no frame is drawn.
Beside a help window docked at the left, `text_row` keeps one free cell between its border and the text of the header
row and of the two rows of the controls strip; the text of those two rows also keeps its last cell free before a
panel at their right, while their background still fills the row.
`BoardScreen` places the screen in `draw`: it keeps the aids, the screen split and the piles it drew as one value
(`Drawn`), and the keys, the mouse and `commands.rs` read that value, so a click meets the screen the player saw
even when a setting changed after the last draw.
`Chrome { class, header: Option<Rect>, field, body, guide: Option<Rect>, moves: Option<Rect>, now, possible }`. The same result drives rendering and hit-testing. Five layouts behind `BoardLayout`: columns
(Klondike, Spider, FreeCell, Yukon, Scorpion, Golf, Canfield, Nestor), horizontal fans (La Belle Lucie), the pyramid, the peaks (TriPeaks) and the grid of 5 × 5 (Monte Carlo, Thirteens). Card size is the largest of 13×11, 11×9, 9×7, 7×5
that fits the window and is not above `min(Settings::card_size, scale.card_cap)`; a step in `layout::SCALES`
(`Settings::interface_size`: `S`, `M`, `L`, `XL`) jointly sets `card_cap`, gaps, fan steps,
screen class thresholds/panel widths and overlay modal widths, falling back to the largest step that fits the
viewport (`InterfaceSize::fit`); each board layout stores the step it resolved in `BoardGeometry.scale`. A column first tries a face-up step one larger than natural when it has spare rows (P3-15), then compresses
face-down steps, then face-up steps, then collapses its face-down cards into one row with a counter. When even that
would stack face-up cards of a tableau column, the next smaller card size is taken (O-107), so the last card of the
longest column always stays fully drawn above the status rows.
Highlights are passed as `widgets::pile::Marks` (focus, selected run, targets, hints).

## Themes and cards

### Themes

`ThemeId { Dark, Light, HighContrast, Monokai, Dracula, Nord, Gruvbox, SnowyHolidays, FireworksEve, TokyoNight, MiamiDay, RioByDay, VeniceByNight, RoseGarden, ChocolateBox, Custom }`; the fifteen built-in themes are embedded from `assets/themes/<id>.toml` (`include_str!`) and tested against `TEXT_PAIRS` (4.5, High Contrast 7.0), `GRAPHIC_PAIRS`, `MARK_PAIRS` and `field_edge_pair` (3.0); a broken built-in file fails tests without a runtime panic. A `Palette` has a `Swatch { rgb, ansi16 }` for every `Token` (named ANSI 16 colors only) and `field_edge`; `Theme::new(id, depth)` and `Theme::for_settings(id, custom, depth)` resolve it once: true color emits the RGB; normal 16 colors use the named ANSI color, and a chosen table color keeps its named felt while the card back and everything drawn on the felt move to the nearest named colors that keep their pairs (`theme/named_felt.rs`; the felt itself moves only where 7.0 is needed and neither black nor white text reaches it: Blue to Cyan, Red to LightMagenta); 256 colors resolve the whole palette to the nearest fixed ANSI-256 colors that keep every text (theme target, 7.0 in low vision), graphic, mark, field-edge (3.0), fixed card-face/four-colour tint (7.0) and `CardFaceTint::Theme` card-face/four-colour (theme text target, normally 4.5) pair limit, falling back to the nearest 256 color per swatch when no palette meets them; low-vision 16 colors use the same pair-aware resolver over the fixed named ANSI-16 candidate list (the four named grays in Monochrome), keeping an already passing named color and never making `CardRed` equal `CardBlack` (`theme/resolve.rs`, `theme/candidates.rs`, `theme/grounds.rs`); true-color and 256-color output is unchanged by that named fit. Two documented 16-color exceptions live in `crates/tui/src/theme/exceptions_tests.rs` (`ANSI16_EXCEPTIONS`, test-read): fixed White/Ivory/Light Grey card-face inks (`CardRed` and the non-spade four-color suits) at 7:1; and the theme white card face at 7:1 for `CardRed` and the same non-spade suits, where only named `Black` reaches 7:1 and is already `CardBlack`/spades. On the 16-color light card faces, non-Monochrome four-color `Clubs` uses named `Magenta` (Monochrome keeps `DarkGray`), and a test requires the four suits of every face tint to resolve to four distinct named colors in every non-Monochrome vision mode. `Theme::card_frame_style(tint, token)` resolves the frame and mark ink of a marked face-up card against the drawn card paper of `tint`, and `Theme::slot_frame_style(token)` resolves the frame and mark ink of a marked empty slot against the drawn table felt (each mixing the theme token toward black or white when needed to reach 3:1 across every theme, tint or table color, depth, color-vision mode and low vision), keeping the paper or felt behind the frame. `Theme::resolved_palette()` and `Theme::color()` expose the result. Components ask `Theme` for tokens and never use colors directly. An optional user `theme.toml` in `AppPaths::data_dir()` is loaded once at start in `src/` and passed through `Deps::user_theme`: if it parses and passes the Dark contrast rules (4.5 text, 3.0 graphic/mark/field-edge), Settings offers **Custom** (`custom`) at the end of the theme choices without replacing the active theme; if it fails to read/parse or fails contrast, no Custom entry appears, `App` logs the path and failure details once at `warn` and shows a static-key `Modal::alert` (`settings.theme.user_unreadable` / `settings.theme.user_low_contrast`), and saved `custom` settings fall back to `Dark` (with `settings.theme.user_missing` when the file is missing). `Theme::with_low_vision(bool)` (chained next to `with_color_vision` in `App::new` and `App::refresh_view`) adjusts every theme to reach 7.0 on every pair in `TEXT_PAIRS` and maps `TextMuted` to `Text`; in the 16-color depth it also fits named colors to the same pair targets through the shared palette resolver, so a passing named color stays and `CardRed`/`CardBlack` stay distinct.

### Low-vision mode (P3-34)

`Settings::low_vision` toggles the preset (`Settings::with_low_vision(on, classic_console)`, saving the prior `theme`, `card_size`, `aura_size` and `console_font_size` in `Settings::low_vision_saved` so turning it off restores every value): `ThemeId::HighContrast`, `CardSizeSetting::Auto`, `AuraSize::Thick`, and (when in an owned classic Windows console) `console_font_size >= 24`; every part stays adjustable afterwards. Other terminals show the font-enlargement hint in the `Low vision` row's description. In low-vision mode `Theme::with_low_vision(true)` enforces 7:1 contrast and sets `TextMuted = Text`, card drawing draws rank/suit/aura/borders in bold, doubles the focus marker where space permits, marks all four target corners and widens empty target slots (`+++`), and `layout::compute_with` widens tableau/waste/pyramid steps when room allows. On first start (`!Settings::low_vision_offered`, unless the theme is High Contrast already), `MainMenu` shows an inline one-time banner (`screens/main_menu/banner.rs`) with `y: Yes` / `n: Not now` buttons (keyboard `y`/`n`, `Left`/`Right` from the menu list, `Enter`/`Space`, and mouse); either choice sets `low_vision_offered = true` and saves.

### Readable card faces (P3-14, replaces the P3-13 pixel font)

`widgets/card/` is a module (`mod.rs` drawing,
labels and the entry points `draw`, `draw_back_row`, `draw_fanned`, `draw_collapsed` and `draw_covered` (a
card covered from below by the next one: its big centre pip is drawn only when the whole pip area is visible and
the card is not blocked, otherwise only its rank and suit, O-106); `frame.rs` borders;
`mark.rs` `Mark` and `Hint`; `rows.rs` corner labels, marker symbols and the stock badge; `slot.rs` placeholders;
`paint.rs` clipped painting; `face.rs` centre layout; `art.rs` suit pictograms, one table per deck in `art/`). The rank is text, never a
picture: a face-up card of 9x7 draws one bold row `K ♣` (the localized corner label, one space, the suit symbol)
in the suit color at the top of its interior, with the 5x3 suit pictogram below it; 11x9 and 13x11 draw no such
row (O-99, owner decision): the corner labels carry rank and suit and the 7x4 pictogram takes the interior,
centred at 13x11; a covered card of these sizes shows its corner label only; 7x5 keeps the single suit symbol. The corner labels stay in
the top-left and bottom-right corners. Unicode art uses only WGL4 characters, ASCII art only printable ASCII;
the ASCII suits are lowercase `c d h s`, so the Polish queen of diamonds is `Dd`, not `DD`. No two ranks render
the same at any size, in both locales and both glyph modes (tested).
*Face-down cards:* a covered face-down card whose visible part is one row draws the back pattern in that row
(`draw_back_row`, `┌▒▒▒▒▒┐`, ASCII `+#####+`); when the face-down step of the size is 1 (7x5, 9x7) and one or
more face-down cards lead a column, `layout::fan` always collapses them to the counted row (`draw_collapsed`).
The stock badge reads `x24`. *Placeholders (`Face::Slot(Placeholder)`):* `A` (`board.placeholder.foundation`) in
a foundation, `↑` (ASCII `^`, `Glyphs::recycle`) in an empty stock that can be turned over again, `x`
(`Glyphs::spent`) when no pass is left, nothing in cells and columns; `pile::draw` takes `recycle`, which
`screens/board/counters.rs::can_recycle` takes from the engine: an empty stock is recyclable when
`Game::legal_moves` lists `Move::Stock` (P3-21). A click or Enter on the empty stock sends `Move::Stock`
through `Session`, which turns the waste back; the sign is never a reshuffle.
*Marks:* `Mark { focus, selected, target, hint: Option<Hint> }`. On a face-up card the paper continues behind the frame, the top-row marks, the target corners and a fanned card's border and mark (`Theme::card_frame_style`); a face-down card keeps its `Surface`/`Table` frame ground, and a marked empty slot (including focus) keeps the `Table` ground behind its frame and inside it without a filled face (`Theme::slot_frame_style`). The hint marks the source `?→` and the target
`→?` (ASCII `?>`, `>?`; `Glyphs::hint_source/hint_target`) and has its own border (Unicode `╓─╖ ║ ╙─╜`, ASCII
`.` and `:`); `Marks::hints` lists the moved cards first and the destination last, which is how `pile::draw`
tells source from target. A target draws `+` (`Glyphs::target`, both sets) in both top corners, over any border,
and a centred `+` in an empty slot; focus and selection keep `►`/`●` and their border sets. *Waste fan:* a
covered waste card shows its left border and corner label only (label width plus one column, 3 or 4), the rows
under its top row and its bottom border stay blank in that strip (`draw_fanned`); only the playable card shows a
bottom index.

### Card rendering (P5-02)

Front style and back style are selected independently (`Settings::front_style`,
`back_style`). Each is drawn in one of three glyph modes — `Font` (Private
Use Area glyphs from the oXySol card font), `Unicode`, `Ascii` — described by the style's `style.toml`.
`crates/tui/build.rs` embeds every style folder and `codepoints.toml`, so a new folder needs no code change;
`card_style::CardStyles::embedded()` reads them once, resolves the font keys through the registry (a code point
outside U+E6BC–U+E6FF and U+E400–U+E5EF or an unknown key rejects the style), checks the symbols (Unicode: WGL4; ASCII: one
lowercase letter per suit) and the color tokens (a front: `card_red` or `card_black`; a back: any token), and
leaves a style that fails out with a log line. A front gives per suit a name key, an optional font glyph, the
Unicode symbol, the ASCII letter and a color token; `[ranks]` replaces the localized labels of ace and court
ranks; `pictograms` names the set of suit pictures in the centre of the larger cards: `french` (club, diamond,
heart, spade; also when the key is absent) or `latin` (baton, coin, cup, sword; Portuguese, Spanish, Italian), and
another name rejects the style; `[courts]` names the court emblem glyphs; a front without font keys is valid and
draws Unicode in `Font` mode. A back gives the `tile` that fills it, a 2 × 2 `mosaic` (kept in the style data for the graphics check only) and the tokens `fg` and `bg`. `Glyphs::styled(mode,
front, back)` puts the styles into the glyph set (`suits`, `face_down`, `front`, `back`, `font`); an unknown id
uses the default style and `App` rewrites a saved unknown id to the default. A face-down card draws the tile
only, at every size (O-88): the 2 × 2 mosaic is not drawn on a card, because a 2-cell block cannot be centred on the
odd card sizes. *Interaction with `card_back` (P3-31):* the back style
chooses the pattern, `card_back` (`Theme`, `Monokai`, `Dracula`) chooses the palette only: `Theme` resolves the
tokens of the back style in the current theme, the others in the theme of that name. `Font` is opt-in: it is
drawn only when `Settings::font_confirmed` is set (the graphics check), `Settings::drawn_glyph_mode()` gives
`Unicode` otherwise, so Private Use Area code points never show as squares. In `Font` mode a face-up card
of 9 × 7 or more shows one glyph in the centre: the court emblem of a court card, else the suit; a front without
font keys draws its pictograms there, as in `Unicode` mode.
*The oXySol font (P5-02):* the Symbols row offers `Font` as a third value. Choosing it without a confirmation
opens `Modal::Text(TextDialog::GraphicsCheck)` (`widgets/overlay/graphics_check.rs`): samples in the card font (the suits with
their names, the court emblems, the tile and the mosaic of the chosen styles) and a Yes/No question. Yes applies
`glyph_mode = Font` and `font_confirmed = true`; No (or Esc) keeps Unicode and opens a notice that points to the
wiki. The Console font row (`Settings::console_font`, `Field::ConsoleFont`) asks `ConsoleFont::use_card_font(bool)
-> CardFontState { Off, Active, NotRegistered, Refused, Unavailable }`; `src/console/card_font.rs` implements it
for the classic console: it keeps the current `FontInfo`, sets the face `oXySol Mono` with the same size, reads the
font back and compares the face (an unregistered face is accepted by the console and silently not used, so only
the read-back tells), puts the previous font back when it is not in use, and restores it when the option is turned
off and when `FontZoom` is dropped at exit. `Active` also switches the symbols to `Font` (the font is known to be
there). The drawn mode is `Settings::drawn_glyph_mode(console_shows_font)`: `Font` only with `font_confirmed` or an
active console font, else Unicode. `ViewCtx::font: FontFacts { terminal, card_font, cell_px }` carries the state
(the terminal kind gives `WT_SESSION` through `TerminalKind::WindowsTerminal`); the Windows Terminal hint on the
font face is in the graphics check and in the description of the oXySol font row, nowhere else. `cell_px` (the
console's cell size in pixels, from `ConsoleFont::cell_size`) is stored and read by no card drawing rule since O-88 removed the back mosaic.

## Terminal, accessibility, clock and autosave

### Terminal capabilities

`TerminalCaps { color, unicode, remote }` from detection, overridden by
settings and arguments. `remote` (an SSH session) switches audio off.

### Accessibility

Every `Action` has a key binding and a mouse path. The `Now:` row
of the controls strip is the one-line plain-text description of the focus ("Tableau 3: seven of hearts",
"Carrying: seven of hearts (from Tableau 3), 2 targets") and carries the last event at its right end;
`announce` supplies the localized names. The `Unicode` glyph set
uses only WGL4 symbols (no `▶ ◀`, rounded, heavy, dashed or dotted lines). In ASCII mode `App::draw` ends with
`glyphs::make_signs_plain`, which gives the dashes, dots, quotation marks and arrows inside texts a plain sign in the same cell;
letters stay as they are, and so does the whole frame while the graphics check shows its samples. Sound cues duplicate,
never replace, visible feedback.

### Clock

`GameClock` computes elapsed time from a passed-in `Instant`. A deal, a resumed game and a restart start it; from then on `App::sync_clock` alone decides whether it runs: the board is shown and has the keys, no quit question is open and the terminal is not too small. `Clock` abstracts the time source: `SystemClock` runs in every build (`terminal::run` passes it to `terminal::drive`); under feature `dev`, `VirtualClock` holds a fixed base `Instant` plus an offset that advances only when stepped, and `Headless` (`crates/tui/src/headless/`, single-threaded over `TestBackend`, `MemoryStorage`, `NullAudio`, a recording clipboard, a sequential seed counter and `SyncSolver`) shares `terminal::step` with `terminal::drive` (decision T-42). `App::new` and a new `BoardScreen` take the current `Instant` from their caller, as every input does; `terminal::run` gives `SystemClock`'s time and `Headless` gives its virtual clock's. `Instant` is named from `std::time` only in `clock.rs`; every other production module of `oxysol-tui` imports it from `clock`, and an architecture test forbids `std::time::Instant`, `Instant::now` and `SystemTime` in the production code of `oxysol-tui` outside `clock.rs`. Under the same `dev` feature, `trace::LayoutTrace` records draw observations (`footer`, `status`, `column`, `modal`, `tooltip`, `pane`, `text`, `aura`, with assigned `Rect`, wanted size, border, primary focus and hover flags, and the settings that fell back) and `headless::lint::check` evaluates the trace, `UiSnapshot`, `Buffer` and previous `UiSnapshot` against eight fixed-severity rules (`OVERLAY_TOOLTIP_LEAK`, `RECT_CLIP_OR_OVERFLOW`, `MODAL_GEOMETRY_JUMP` and `STATUS_FOOTER_COLLISION` as `error`; `DUAL_ACTIVE_FOCUS`, `STICKY_HOVER_AFTER_KEY`, `TEXT_TOUCHES_BORDER` and `HIDDEN_FALLBACK` as `warning`), returning `{code, severity, message, rect, frame_id}` warnings (decision T-44); default builds compile out all trace and lint code. `Theme::default_rgb` exposes a theme's resolved text and background colors as plain RGB triples without picture dependencies; `oxysol-snapshot` (`dev/snapshot/`, decision T-76) provides the pure, deterministic `Buffer`-to-SVG renderer (truecolor, 256-color and 16-color resolution, `bold`/`dim`/`italic`/`underline`/`reversed`, box-drawing and block shapes, XML-escaped text and optional title, defaulting to `"oXySol Mono"` with monospace fallbacks) and SVG-to-PNG rasterizer (`resvg` with the embedded `oXySol Mono` font); `xtask` feature `art` enables `oxysol-tui/dev` and `oxysol-snapshot` so `cargo xtask-art screenshots` drives `Headless` and renders stills and frame-by-frame animations, and `cargo xtask-art icon` uses the same rasterizer.

### Autosave (P4-03)

`app/persist.rs`. A new game calls `Storage::start_game` and logs the deal at
`info`. After every session change, when leaving the board and on quit, `App` writes
`SavedGame { id, record, elapsed_ms, undo_allowed }` and keeps a copy in memory (the Resume item reads it; its row names the variant, the time and the moves, `main_menu/resume.rs`, and shortens itself when the row is narrow). A resumed game is logged at `info` with its id, variant, seed and move count. A won
game calls `finish_game(Won)` and `clear_game`; dealing over a save calls `finish_game(Abandoned)`
first. Every way to a new game (the game list, the seed pages, the statistics, `n`, the command line) is `Effect::Start`, `Replay` or `SameSeed`
and meets one check, `App::deal_or_ask`: when the unfinished game has a move, it asks `menu.confirm.start_over_saved` (on the board `board.confirm.new_game`) and deals only
after Yes, through `Effect::GiveUp`; without a move, or after a win, it deals at once. Answering No or Esc to `menu.confirm.start_over_saved` returns to the same game list or seed page and focused row (`MainMenu::show_items` closes it only once the board opens). Restart on the board and in the pause dialog follows the same rule in `BoardScreen::restart_or_ask`; each finished game is logged at `info`; quitting keeps the save. A corrupt or incompatible save at startup, or one that
`Session::restore` rejects, logs the save metadata and full error cause chain at `warn`, gives one alert, `clear_game` (and `Abandoned` for a known id) and the
menu. A failed write is logged once and alerts once per operation until that write succeeds
again; the game goes on. `oxysol-tui`
re-exports `ratatui::crossterm` so that callers can build `Input` without their own dependency.
