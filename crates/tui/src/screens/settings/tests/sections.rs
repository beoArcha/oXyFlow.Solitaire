//! PgUp and PgDn walk the sections of the active Settings tab, including groups without a
//! heading, while Home and End still reach the ends of the list.

use ratatui::crossterm::event::KeyCode;

use super::scrollbar::{SCROLL_HEIGHT, ScrollScreen};
use super::{fitting_size, goto_settings, switch_to_tab};
use crate::action::{Nav, SettingsInput};
use crate::audio::{AudioChannel, MusicGenre};
use crate::i18n::t;
use crate::screens::settings::options::{Field, FontField, SoundField, SoundSlider};
use crate::screens::settings::tabs::Tab;
use crate::settings::{Aid, Settings};
use crate::test_support::{Harness, TRUE_COLOR};

fn focused_label(lines: &[String]) -> String {
    lines
        .iter()
        .find_map(|line| {
            let trimmed = line.trim_start();
            let without_mark = trimmed
                .strip_prefix("• ")
                .or_else(|| trimmed.strip_prefix("* "))
                .unwrap_or(trimmed);
            without_mark
                .strip_prefix('►')
                .or_else(|| without_mark.strip_prefix('>'))
                .map(|rest| rest.trim().to_owned())
        })
        .unwrap_or_default()
}

fn assert_focus(h: &mut Harness, tab: Tab, field: Field) {
    let row = tab
        .fields()
        .iter()
        .position(|candidate| *candidate == field)
        .unwrap_or_default();
    assert_eq!(
        h.app.settings_focus(),
        (tab.index(), row),
        "expected {field:?} focused"
    );
    let label = focused_label(&h.lines_without_pane());
    assert!(
        label.starts_with(t(field.label_key()).trim_start()),
        "expected {field:?} visible, got {label:?}"
    );
}

fn assert_short_focus(screen: &mut ScrollScreen, field: Field) {
    let label = focused_label(&screen.lines_without_pane());
    assert!(
        label.starts_with(t(field.label_key()).trim_start()),
        "expected {field:?} visible, got {label:?}"
    );
}

fn page(h: &mut Harness, forward: bool) {
    h.press(if forward {
        KeyCode::PageDown
    } else {
        KeyCode::PageUp
    });
}

fn act_page(screen: &mut ScrollScreen, forward: bool) {
    screen.act(SettingsInput::Nav(if forward {
        Nav::PageDown
    } else {
        Nav::PageUp
    }));
}

#[test]
fn sections_are_walked_on_a_tab_that_fits_and_pgdn_at_the_last_section_reaches_the_last_row() {
    let (width, height) = fitting_size();
    let mut h = Harness::with(Default::default(), TRUE_COLOR, width, height);
    goto_settings(&mut h);
    switch_to_tab(&mut h, Tab::Display);
    let display = Tab::Display.fields();
    let first = display[0];
    let second = display[4];
    let last_section = display[6];
    let last = display[display.len() - 1];
    assert_focus(&mut h, Tab::Display, first);

    page(&mut h, true);
    assert_focus(&mut h, Tab::Display, second);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Display, last_section);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Display, last);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Display, last);

    page(&mut h, false);
    assert_focus(&mut h, Tab::Display, last_section);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Display, second);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Display, first);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Display, first);

    h.press(KeyCode::End);
    assert_focus(&mut h, Tab::Display, last);
    h.press(KeyCode::Home);
    assert_focus(&mut h, Tab::Display, first);
}

#[test]
fn groups_without_a_heading_count_as_sections_on_sound_and_popular() {
    let (width, height) = fitting_size();
    let mut h = Harness::with(Default::default(), TRUE_COLOR, width, height);
    goto_settings(&mut h);
    let sound = Tab::Sound.fields();
    switch_to_tab(&mut h, Tab::Sound);
    assert_focus(&mut h, Tab::Sound, sound[0]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Sound, sound[2]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Sound, sound[11]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Sound, sound[13]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Sound, sound[14]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Sound, sound[13]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Sound, sound[11]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Sound, sound[2]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Sound, sound[0]);

    let popular = Tab::Popular.fields();
    switch_to_tab(&mut h, Tab::Popular);
    assert_focus(&mut h, Tab::Popular, popular[0]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Popular, popular[3]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Popular, popular[5]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Popular, popular[7]);
    page(&mut h, true);
    assert_focus(&mut h, Tab::Popular, popular[7]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Popular, popular[5]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Popular, popular[3]);
    page(&mut h, false);
    assert_focus(&mut h, Tab::Popular, popular[0]);
}

#[test]
fn sections_scroll_into_view_on_a_short_tab_and_keep_the_focus_visible() {
    let mut screen = ScrollScreen::new(
        Settings::default(),
        TRUE_COLOR,
        100,
        SCROLL_HEIGHT,
        Tab::Display,
    );
    let display = Tab::Display.fields();
    let total = display.len();
    assert_short_focus(&mut screen, display[0]);
    assert!(screen.text().contains(&format!("(row 1 of {total})")));

    act_page(&mut screen, true);
    assert_short_focus(&mut screen, display[4]);
    assert!(screen.text().contains(&format!("(row 5 of {total})")));

    act_page(&mut screen, true);
    assert_short_focus(&mut screen, display[6]);
    assert!(screen.text().contains(&format!("(row 7 of {total})")));

    act_page(&mut screen, true);
    assert_short_focus(&mut screen, display[total - 1]);
    assert!(screen.text().contains(&format!("(row {total} of {total})")));

    act_page(&mut screen, false);
    assert_short_focus(&mut screen, display[6]);
    assert!(screen.text().contains(&format!("(row 7 of {total})")));

    act_page(&mut screen, false);
    assert_short_focus(&mut screen, display[4]);
    act_page(&mut screen, false);
    assert_short_focus(&mut screen, display[0]);
    assert!(screen.text().contains(&format!("(row 1 of {total})")));
}

#[test]
fn page_keys_skip_blocked_rows_and_never_focus_one() {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    let mut screen = ScrollScreen::new(settings, TRUE_COLOR, 100, SCROLL_HEIGHT, Tab::Sound);
    let sound = Tab::Sound.fields();
    assert_eq!(sound[0], Field::Sound(SoundField::MASTER));
    assert_eq!(sound[13], Field::Sound(SoundField::Celebration));
    assert_eq!(sound[14], Field::Sound(SoundField::Player));
    assert_eq!(Tab::Sound.lines().section_starts(), [0, 2, 11, 13]);
    assert_short_focus(&mut screen, sound[0]);

    act_page(&mut screen, true);
    assert_short_focus(&mut screen, sound[13]);
    act_page(&mut screen, true);
    assert_short_focus(&mut screen, sound[14]);
    act_page(&mut screen, true);
    assert_short_focus(&mut screen, sound[14]);
    act_page(&mut screen, false);
    assert_short_focus(&mut screen, sound[13]);
    act_page(&mut screen, false);
    assert_short_focus(&mut screen, sound[0]);
    act_page(&mut screen, false);
    assert_short_focus(&mut screen, sound[0]);
}

#[test]
fn section_starts_come_from_the_drawn_tabs() {
    let starts = [
        (Tab::Display, vec![0, 4, 6]),
        (Tab::Cards, vec![0, 4, 6, 8]),
        (Tab::Sound, vec![0, 2, 11, 13]),
        (Tab::Popular, vec![0, 3, 5, 7]),
        (Tab::Gameplay, vec![0, 5, 9]),
        (Tab::Rules, vec![0, 1, 3, 4, 5, 7, 8, 10, 11]),
        (Tab::Seasons, vec![0, 2]),
        (Tab::System, vec![0, 2, 3]),
    ];
    for (tab, expected) in starts {
        assert_eq!(tab.lines().section_starts(), expected.as_slice(), "{tab:?}");
    }
    assert_eq!(Tab::Sound.fields()[0], Field::Sound(SoundField::MASTER));
    assert_eq!(
        Tab::Sound.fields()[2],
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::GameMusic
        )))
    );
    assert_eq!(
        Tab::Sound.fields()[4],
        Field::Sound(SoundField::Genre(MusicGenre::Jazz))
    );
    assert_eq!(Tab::Gameplay.fields()[2], Field::Aid(Aid::WasteKey));
    assert_eq!(Tab::Display.fields()[12], Field::Font(FontField::Size));
}
