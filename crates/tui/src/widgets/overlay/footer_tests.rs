//! Tests for the unified Help window footer across Keys, Rules, and Command line in all
//! offered locales: same entries in the same order, line counter on overflow only, and fit at
//! 100 x 30 and 100 x 60.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::help;
use super::tabs::HelpTab;
use crate::action::Nav;
use crate::i18n::{self, Locale, t};
use crate::input::primary_key;
use crate::screens::Effect;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::controls::keys::{SCROLL_KEY, keyed, labelled};

fn open(tab: HelpTab, locale: Locale, width: u16, height: u16) -> Harness {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
    i18n::set_locale(locale);
    h.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(42),
        undo_allowed: true,
    });
    match tab {
        HelpTab::Keys => h.type_char('?'),
        HelpTab::Rules => h.type_char('i'),
        HelpTab::CommandLine => {
            h.type_char('?');
            h.press(KeyCode::Left);
        }
    }
    h.lines();
    h
}

fn arrows(keys: [Nav; 2], label: &str) -> String {
    let names = keys.map(|nav| primary_key(nav).unwrap_or_default());
    labelled(&names.join("/"), &t(label))
}

fn tab_hint() -> String {
    keyed(Nav::FocusNext, &t("help.tab.next"))
}

fn close_hint() -> String {
    keyed(Nav::Select, &t(super::CLOSE_KEY))
}

fn footer_line(h: &mut Harness, width: u16, height: u16) -> String {
    let geometry = help::geometry(Rect::new(0, 0, width, height));
    let footer_row = usize::from(geometry.body.bottom().saturating_sub(1));
    h.lines()[footer_row].clone()
}

#[test]
fn every_tab_shows_the_same_footer_entries_in_the_same_order_when_overflowing() {
    for locale in Locale::offered() {
        for tab in HelpTab::ALL {
            let mut h = open(tab, locale, 100, 30);
            let row = footer_line(&mut h, 100, 30);
            let mut expected = vec![arrows([Nav::Up, Nav::Down], SCROLL_KEY)];
            if tab == HelpTab::Rules {
                expected.push(arrows([Nav::Left, Nav::Right], "help.rules.game"));
            }
            expected.push(tab_hint());
            expected.push(close_hint());

            let mut cursor = 0;
            for entry in &expected {
                let found = row[cursor..].find(entry.as_str()).unwrap_or_else(|| {
                    panic!("{locale:?} {tab:?}: missing {entry:?} after {cursor} in {row:?}")
                });
                cursor += found + entry.len();
            }
            assert!(
                row[cursor..].contains(" / "),
                "{locale:?} {tab:?}: missing line counter after {cursor} in {row:?}"
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_tab_fits_at_100_by_30_and_100_by_60_in_every_locale() {
    let mut failures = Vec::new();
    for locale in Locale::offered() {
        for (width, height) in [(100, 30), (100, 60)] {
            for tab in HelpTab::ALL {
                let mut h = open(tab, locale, width, height);
                let row = footer_line(&mut h, width, height);
                let close_hint = close_hint();
                if !row.contains(close_hint.as_str()) {
                    failures.push(format!(
                        "{locale:?} {tab:?} {width}x{height}: {close_hint:?} truncated in {row:?}"
                    ));
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn keys_tab_shows_line_counter_only_when_overflowing_and_updates_on_scroll() {
    let mut h = open(HelpTab::Keys, Locale::EnUs, 100, 30);
    let row = footer_line(&mut h, 100, 30);
    assert!(row.contains("1-21 / "), "{row:?}");
    h.press(KeyCode::Down);
    let row = footer_line(&mut h, 100, 30);
    assert!(row.contains("2-22 / "), "{row:?}");

    let mut tall = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 70);
    tall.type_char('?');
    let tall_row = footer_line(&mut tall, 100, 70);
    assert!(
        !tall_row.contains(" / "),
        "non-overflowing Keys tab should not show line counter: {tall_row:?}"
    );
    assert!(tall_row.contains(&tab_hint()));
    assert!(tall_row.contains(&close_hint()));
    assert!(
        !tall_row.contains(&*t(SCROLL_KEY)),
        "the arrows do nothing when the whole text is in view: {tall_row:?}"
    );
}
