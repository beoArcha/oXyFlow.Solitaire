//! The headings of the help window stand out by weight, not only by color, centred and docked.

use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use crate::i18n::t;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::Token;

/// Wide enough to dock the window, which then takes the right side.
const SCREEN: (u16, u16) = (160, 50);

#[test]
fn the_headings_of_every_help_tab_are_bold_and_in_the_accent_color_centred_and_docked() {
    let headings = [
        t("help.group.navigation").into_owned(),
        t("rules.section.goal").into_owned(),
        "Options:".to_owned(),
    ];
    for docked in [false, true] {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, SCREEN.0, SCREEN.1);
        h.type_char('?');
        if docked {
            h.type_char('d');
            h.text();
            h.press(KeyCode::F(6));
        }
        for heading in &headings {
            let (column, row) = h.find(heading).expect("the heading is drawn");
            assert_eq!(column > SCREEN.0 / 2, docked, "{heading} at {column}");
            let accent = h.app.theme().color(Token::Accent);
            let cell = &h.terminal.backend().buffer()[(column, row)];
            let place = format!("{heading} docked {docked}");
            assert!(cell.modifier.contains(Modifier::BOLD), "{place}");
            assert_eq!(cell.fg, accent, "{place}");
            h.press(KeyCode::Tab);
        }
    }
}
