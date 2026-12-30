//! The full screens draw their buttons and their key line from the shared parts: the line names
//! exactly the keys that work at the focused element, and a click on a key does what the key does.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::footer::{each_locale, observed, sized};
use super::one_form::{assert_one_form, version};
use crate::action::{Action, GameSelectCommand, Nav, Screen, SettingsCommand};
use crate::effect::Effect;
use crate::i18n::{Locale, t};
use crate::input::{Input, key_beside_text, key_event_beside_text, primary_key, primary_key_event};
use crate::settings::Settings;
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, NEXT_FIELD_KEY, keyed, labelled};

const SIZE: (u16, u16) = (100, 30);
const WIDE_COLUMNS: u16 = 160;
const ENTRY_GAP: &str = "   ";
/// A key and the localization key of its label.
type Entry<'a> = (Nav, &'a str);
/// Keys that share a label, and its localization key.
type Moves<'a> = (&'a [Nav], &'a str);

const HELP: Entry = (Nav::Help, "help.action.help");

/// One state of a screen with what it has to show.
struct Shown<'a> {
    name: &'a str,
    open: &'a dyn Fn(Locale) -> Harness,
    buttons: Vec<String>,
    /// The entries at the start of the line whose keys share one label.
    moves: &'a [Moves<'a>],
    /// The entries with one key each, and the localization keys of their labels.
    keys: Vec<(Action, &'a str)>,
    /// Whether a text field is open, so that a character is text.
    typing: bool,
}

impl Shown<'_> {
    fn named(&self, action: Action, label: &str) -> String {
        let key = if self.typing {
            key_beside_text(action)
        } else {
            primary_key(action)
        };
        labelled(&key.expect("the action has a key"), &t(label))
    }

    fn press(&self, action: Action) -> KeyEvent {
        let press = if self.typing {
            key_event_beside_text(action)
        } else {
            primary_key_event(action)
        };
        press.expect("the action has a key")
    }

    fn check(&self, locale: Locale) {
        let context = format!("{} {locale:?}", self.name);
        let mut h = (self.open)(locale);
        assert_one_form(&mut h, &self.buttons, usize::from(SIZE.1) - 1, &context);
        self.check_key_line(locale);
    }

    /// The whole key line, without the hints for moving where it is too wide for the screen. Moves that
    /// end with Enter hold the entry of Enter too.
    fn line(&self, columns: u16) -> String {
        let moves = self.moves.iter().map(|(actions, label)| {
            let names = actions.iter().filter_map(|nav| primary_key(*nav));
            labelled(&names.collect::<Vec<_>>().join("/"), &t(label))
        });
        let with_enter = |(actions, _): &Moves| actions.last() == Some(&Nav::Select);
        let shared = self.moves.iter().any(with_enter);
        let own = self.keys.iter();
        let own = own.filter(|(action, _)| !(shared && *action == Action::Nav(Nav::Select)));
        let own: Vec<String> = own
            .map(|(action, label)| self.named(*action, label))
            .collect();
        let whole = moves.chain(own.clone()).collect::<Vec<_>>().join(ENTRY_GAP);
        if crate::text::columns_of(&whole) > columns {
            own.join(ENTRY_GAP)
        } else {
            whole
        }
    }

    fn check_key_line(&self, locale: Locale) {
        let context = format!("{} {locale:?}", self.name);
        let last = usize::from(SIZE.1) - 1;
        let mut h = (self.open)(locale);
        let line = self.line(h.terminal.backend().buffer().area.width);
        let drawn = h.lines()[last].replace(&version(), "");
        assert_eq!(drawn.trim(), line, "{context}");
        for (action, label) in &self.keys {
            let text = self.named(*action, label);
            let mut by_key = (self.open)(locale);
            let mut by_click = (self.open)(locale);
            let row = u16::try_from(last).unwrap_or(u16::MAX);
            let column = by_click.find(&line).expect("the key line is drawn").0;
            let before = line.split(&text).next().unwrap_or_default();
            by_key.send(Input::Key(self.press(*action)));
            by_click.click(column + crate::text::columns_of(before), row);
            assert_eq!(
                observed(&mut by_click),
                observed(&mut by_key),
                "{context} {text}"
            );
            assert_ne!(
                observed(&mut by_click),
                observed(&mut h),
                "{context} {text}"
            );
        }
    }
}

const CHOOSE: &[Moves] = &[(&[Nav::Up, Nav::Down], CHOOSE_KEY)];

fn keys<'a>(entries: &[Entry<'a>]) -> Vec<(Action, &'a str)> {
    let entries = entries.iter();
    entries
        .map(|(nav, label)| (Action::Nav(*nav), *label))
        .collect()
}

const SIDEWAYS: [Nav; 2] = [Nav::Left, Nav::Right];

/// The main menu, with the low-vision offer or without it, after `presses`.
fn menu(offer: bool, presses: &'static [KeyCode]) -> impl Fn(Locale) -> Harness {
    move |locale| {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                low_vision_offered: !offer,
                ..Settings::for_caps(&TRUE_COLOR)
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, SIZE.0, SIZE.1);
        presses.iter().for_each(|key| h.press(*key));
        h
    }
}

#[test]
fn the_main_menu_has_one_form_at_every_focus_in_every_language() {
    use KeyCode::{BackTab, Enter, Tab};
    let open = (Nav::Select, "menu.footer.open");
    let quit = (Nav::Back, "help.action.quit");
    let language = (Nav::FocusNext, "menu.footer.language");
    let back = (Nav::Back, "help.action.back");
    let yes = (Nav::Select, "menu.low_vision.yes");
    let not_now = (Nav::Select, "menu.low_vision.not_now");
    let change: &[Moves] = &[(&SIDEWAYS, "menu.footer.change")];
    let choose: &[Moves] = &[(&SIDEWAYS, CHOOSE_KEY)];
    let to_items = (Nav::FocusNext, "menu.footer.menu");
    let select = (Nav::Select, "help.action.select");
    let close = (Nav::Back, "menu.footer.close");
    let states = [
        (
            "items",
            false,
            &[][..],
            CHOOSE,
            vec![language, open, quit, HELP],
        ),
        (
            "items beside the offer",
            true,
            &[],
            CHOOSE,
            vec![open, quit, HELP],
        ),
        ("yes", true, &[Tab], choose, vec![yes, back, HELP]),
        (
            "not now",
            true,
            &[Tab, Tab],
            choose,
            vec![language, not_now, back, HELP],
        ),
        (
            "selector",
            false,
            &[BackTab],
            change,
            vec![to_items, open, quit, HELP],
        ),
        (
            "languages",
            false,
            &[BackTab, Enter],
            CHOOSE,
            vec![select, close],
        ),
    ];
    each_locale(|locale| {
        let answers = [labelled("y", &t(yes.1)), labelled("n", &t(not_now.1))];
        for (name, offer, presses, moves, entries) in &states {
            Shown {
                name,
                open: &menu(*offer, presses),
                buttons: if *offer { answers.to_vec() } else { Vec::new() },
                moves,
                keys: keys(entries),
                typing: false,
            }
            .check(locale);
        }
    });
}

/// The settings after `presses`, on a screen that has room for every entry in every language.
fn settings(presses: &'static [KeyCode]) -> impl Fn(Locale) -> Harness {
    move |locale| {
        let mut h = sized(locale, Vec::new(), (WIDE_COLUMNS, SIZE.1));
        h.app.apply(Effect::Goto(Screen::Settings));
        presses.iter().for_each(|key| h.press(*key));
        h
    }
}

/// The arrows around the value of the focused row look like the frame of a button to
/// [`assert_one_form`], so only the key line is checked.
#[test]
fn the_settings_have_one_form_on_every_kind_of_row_in_every_language() {
    use KeyCode::{BackTab, Char, End, Right, Tab};
    let nav = |nav, label| (Action::Nav(nav), label);
    let tab = nav(Nav::FocusNext, "help.tab.next");
    let press = |label| nav(Nav::Select, label);
    let back = nav(Nav::Back, "help.action.back");
    let help = nav(HELP.0, HELP.1);
    let reset = Action::Settings(SettingsCommand::ResetRow);
    let change = press("settings.footer.change");
    let sound = press("settings.footer.toggle");
    let with_enter: &[Nav] = &[Nav::Left, Nav::Right, Nav::Select];
    let value: &[Moves] = &[CHOOSE[0], (with_enter, "settings.footer.change")];
    let level: &[Moves] = &[CHOOSE[0], (&SIDEWAYS, "settings.footer.change")];
    let apply = press("settings.footer.apply");
    let cancel = nav(Nav::Back, "settings.footer.cancel");
    let states = [
        ("value", &[][..], value, vec![tab, change, back, help]),
        (
            "changed value",
            &[Right],
            value,
            vec![
                tab,
                change,
                (reset, "settings.footer.reset_row"),
                back,
                help,
            ],
        ),
        ("sound", &[BackTab], level, vec![tab, sound, back, help]),
        (
            "typed level",
            &[BackTab, Char('4')],
            &[],
            vec![apply, cancel, help],
        ),
        (
            "action",
            &[Tab, Tab, Tab, Tab, End],
            CHOOSE,
            vec![tab, change, back, help],
        ),
    ];
    each_locale(|locale| {
        for (name, presses, moves, entries) in &states {
            Shown {
                name,
                open: &settings(presses),
                buttons: Vec::new(),
                moves,
                keys: entries.clone(),
                typing: *name == "typed level",
            }
            .check_key_line(locale);
        }
    });
}

/// The game list after `presses`, at its first game.
fn games(presses: &'static [KeyCode]) -> impl Fn(Locale) -> Harness {
    move |locale| {
        let mut h = sized(locale, Vec::new(), SIZE);
        h.app.apply(Effect::Goto(Screen::GameSelect));
        presses.iter().for_each(|key| h.press(*key));
        h
    }
}

#[test]
fn the_game_list_has_one_form_at_every_focus_in_every_language() {
    use KeyCode::{Char, Tab, Up};
    let press = |label| (Action::Nav(Nav::Select), label);
    let favourite = Action::GameSelect(GameSelectCommand::ToggleFavourite);
    let toggle = press("settings.footer.toggle");
    let play = press("menu.footer.play");
    let sideways: &[Moves] = &[(&SIDEWAYS, "settings.footer.change")];
    let states = [
        (
            "game",
            &[][..],
            CHOOSE,
            vec![play, (favourite, "menu.footer.favorite")],
        ),
        ("heading", &[Up], CHOOSE, vec![press("menu.footer.fold")]),
        ("undo", &[Tab], sideways, vec![toggle]),
        ("winnable", &[Tab, Tab], sideways, vec![toggle]),
        (
            "search",
            &[Char('/')],
            CHOOSE,
            vec![play, (favourite, "menu.footer.favorite")],
        ),
    ];
    each_locale(|locale| {
        for (name, presses, moves, mut entries) in states.clone() {
            entries.insert(0, (Action::Nav(Nav::FocusNext), NEXT_FIELD_KEY));
            let typing = name == "search";
            let back = if typing {
                "menu.footer.clear"
            } else {
                "help.action.back"
            };
            entries.extend(keys(&[(Nav::Back, back), HELP]));
            let word = t("menu.search.label");
            let search = if typing {
                labelled(&word, "_")
            } else {
                keyed(GameSelectCommand::Search, &word)
            };
            Shown {
                name,
                open: &games(presses),
                buttons: vec![search],
                moves,
                keys: entries,
                typing,
            }
            .check(locale);
        }
    });
}

fn achievements(locale: Locale) -> Harness {
    let mut h = sized(locale, Vec::new(), SIZE);
    h.app.apply(Effect::Goto(Screen::Achievements));
    h
}

#[test]
fn the_achievements_have_one_form_at_every_focus_in_every_language() {
    each_locale(|locale| {
        let back = vec![keyed(Nav::Back, &t("achievements.button.back"))];
        Shown {
            name: "achievements list",
            open: &achievements,
            buttons: back.clone(),
            moves: CHOOSE,
            keys: keys(&[(Nav::FocusNext, "achievements.footer.button"), HELP]),
            typing: false,
        }
        .check(locale);
        Shown {
            name: "achievements button",
            open: &|locale| {
                let mut h = achievements(locale);
                h.press(KeyCode::Tab);
                h
            },
            buttons: back,
            moves: CHOOSE,
            keys: keys(&[
                (Nav::FocusNext, "achievements.footer.list"),
                (Nav::Select, "achievements.button.back"),
                HELP,
            ]),
            typing: false,
        }
        .check(locale);
    });
}

/// The seed options of a game with two finished deals, after `presses` keys there.
fn seed_page(presses: &'static [KeyCode]) -> impl Fn(Locale) -> Harness {
    move |locale| {
        let klondike = Variant::Klondike(DrawCount::One);
        let games = [1, 2]
            .map(|id| HistoryRow::finished(id, klondike, id.unsigned_abs(), Outcome::Won, 60_000));
        let mut h = sized(locale, games.to_vec(), SIZE);
        h.open_menu_entry("new_game_from_seed");
        h.focus_game_variant(klondike);
        h.press(KeyCode::Enter);
        presses.iter().for_each(|key| h.press(*key));
        h
    }
}

#[test]
fn the_list_pages_of_a_seed_have_one_form_in_every_language() {
    use KeyCode::{Down, Enter};
    let pages: [(&str, &'static [KeyCode], &str); 4] = [
        ("options", &[], "menu.footer.open"),
        ("random replay", &[Down, Down], "menu.footer.play"),
        ("played", &[Down, Enter], "menu.footer.play"),
        ("levels", &[Down, Down, Down, Enter], "menu.footer.play"),
    ];
    each_locale(|locale| {
        for (name, presses, press) in pages {
            let page = Shown {
                name,
                open: &seed_page(presses),
                buttons: Vec::new(),
                moves: CHOOSE,
                keys: keys(&[(Nav::Select, press), (Nav::Back, "help.action.back"), HELP]),
                typing: false,
            };
            page.check(locale);
        }
    });
}

/// A stop of the typing page: its name, the keys that lead there and the key line.
type Stop<'a> = (
    &'a str,
    &'static [KeyCode],
    &'a [Moves<'a>],
    &'a [Entry<'a>],
);

/// The frame of the text field looks like a button to the test, with the caret while it has the focus.
#[test]
fn the_typing_page_of_a_seed_has_one_form_at_every_focus_in_every_language() {
    use KeyCode::{Enter, Tab};
    let tab = (Nav::FocusNext, BUTTONS_KEY);
    let press = |label| (Nav::Select, label);
    let onward = (Nav::FocusNext, NEXT_FIELD_KEY);
    let next = "menu.seed.continue";
    let back = "menu.seed.back";
    let sideways: &[Moves] = &[(&SIDEWAYS, CHOOSE_KEY)];
    let stops: [Stop; 3] = [
        ("field", &[Enter], &[], &[tab, press(next), HELP]),
        (
            "continue",
            &[Enter, Tab],
            sideways,
            &[onward, press(next), HELP],
        ),
        (
            "back",
            &[Enter, Tab, Tab],
            sideways,
            &[onward, press(back), HELP],
        ),
    ];
    each_locale(|locale| {
        for (name, presses, moves, entries) in stops {
            Shown {
                name,
                open: &seed_page(presses),
                buttons: vec![
                    t(next).into_owned(),
                    keyed(Nav::Back, &t(back)),
                    if name == "field" { "_" } else { "" }.to_owned(),
                ],
                moves,
                keys: keys(entries),
                typing: name == "field",
            }
            .check(locale);
        }
    });
}
