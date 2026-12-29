//! The full screens draw their buttons and their key line from the shared parts: the line names
//! exactly the keys that work at the focused element, and a click on a key does what the key does.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::footer::{each_locale, observed, sized};
use super::one_form::assert_one_form;
use crate::action::{Action, Nav, Screen};
use crate::i18n::{Locale, t};
use crate::input::{Input, key_beside_text, key_event_beside_text, primary_key, primary_key_event};
use crate::screens::Effect;
use crate::storage::Outcome;
use crate::storage::memory::HistoryRow;
use crate::test_support::Harness;
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, NEXT_FIELD_KEY, keyed, labelled};

const SIZE: (u16, u16) = (100, 30);
const ENTRY_GAP: &str = "   ";
/// A key and the localization key of its label.
type Entry<'a> = (Nav, &'a str);

const HELP: Entry = (Nav::Help, "help.action.help");

/// One state of a screen with what it has to show.
struct Shown<'a> {
    name: &'a str,
    open: &'a dyn Fn(Locale) -> Harness,
    buttons: Vec<String>,
    /// Actions that share one label, which is the first entry of the line.
    moves: Option<(&'a [Nav], &'a str)>,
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
        let last = usize::from(SIZE.1) - 1;
        let mut h = (self.open)(locale);
        assert_one_form(&mut h, &self.buttons, last, &context);
        let shared = self.moves.iter().map(|(actions, label)| {
            let names = actions.iter().filter_map(|nav| primary_key(*nav));
            labelled(&names.collect::<Vec<_>>().join("/"), &t(label))
        });
        let own = self.keys.iter();
        let own = own.map(|(action, label)| self.named(*action, label));
        let line = shared.chain(own).collect::<Vec<_>>().join(ENTRY_GAP);
        assert_eq!(h.lines()[last].trim(), line, "{context}");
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

const CHOOSE: Option<(&[Nav], &str)> = Some((&[Nav::Up, Nav::Down], CHOOSE_KEY));

fn keys<'a>(entries: &[Entry<'a>]) -> Vec<(Action, &'a str)> {
    let entries = entries.iter();
    entries
        .map(|(nav, label)| (Action::Nav(*nav), *label))
        .collect()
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

/// Actions that share one label, if any, which is the first entry of the line.
type Moves = Option<(&'static [Nav], &'static str)>;
/// A stop of the typing page: its name, the keys that lead there and the key line.
type Stop<'a> = (&'a str, &'static [KeyCode], Moves, &'a [Entry<'a>]);

/// The frame of the text field looks like a button to the test, with the caret while it has the focus.
#[test]
fn the_typing_page_of_a_seed_has_one_form_at_every_focus_in_every_language() {
    use KeyCode::{Enter, Tab};
    let tab = (Nav::FocusNext, BUTTONS_KEY);
    let press = |label| (Nav::Select, label);
    let onward = (Nav::FocusNext, NEXT_FIELD_KEY);
    let next = "menu.seed.continue";
    let back = "menu.seed.back";
    let sideways: Moves = Some((&[Nav::Left, Nav::Right], CHOOSE_KEY));
    let stops: [Stop; 3] = [
        ("field", &[Enter], None, &[tab, press(next), HELP]),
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
