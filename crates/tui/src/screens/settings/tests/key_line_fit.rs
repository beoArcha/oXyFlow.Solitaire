//! The key line at the narrowest screen: on every row, in every state and language, the keys that act
//! and the key of the tabs stay whole.

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::super::key_line::{can_reset, enter_key};
use super::super::listen;
use super::super::options::{Field, Step};
use super::super::tabs::Tab;
use super::super::view::is_unavailable_field;
use super::changed;
use super::dependent_rows_fit::{make_ctx, tab_screen};
use crate::action::{Nav, SettingsCommand};
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::ViewCtx;
use crate::settings::Settings;
use crate::test_support::{TRUE_COLOR, buffer_lines, sound_styles};
use crate::theme::{Theme, ThemeId};
use crate::view::PlayingSample;
use crate::widgets::controls::Ground;
use crate::widgets::controls::keys::keyed;

const COLUMNS: u16 = 100;

/// The key line of the row of `field`, and what it has to hold.
fn check(tab: Tab, field: Field, ctx: &ViewCtx<'_>, context: &str) {
    let mut screen = tab_screen(tab, ctx);
    screen.focus_field(field);
    assert_eq!(screen.focused_field(), Some(field), "{context}");
    let mut terminal = Terminal::new(TestBackend::new(COLUMNS, 1)).expect("a test terminal");
    terminal
        .draw(|frame| {
            screen
                .key_line(ctx)
                .draw(frame, frame.area(), Ground::Screen, ctx);
        })
        .expect("the key line is drawn");
    let line = buffer_lines(terminal.backend().buffer()).join("");
    let mut wanted = vec![
        keyed(Nav::FocusNext, &t("help.tab.next")),
        keyed(Nav::Back, &t("help.action.back")),
        keyed(Nav::Help, &t("help.action.help")),
    ];
    if !is_unavailable_field(field, ctx) {
        wanted.push(keyed(Nav::Select, &t(enter_key(field))));
        if can_reset(field, ctx) {
            wanted.push(keyed(
                SettingsCommand::ResetRow,
                &t("settings.footer.reset_row"),
            ));
        }
    }
    if let Some(word) = listen::word(ctx, Some(field)).filter(|_| tab == Tab::Sound) {
        wanted.push(keyed(SettingsCommand::Listen, &t(word)));
    }
    for hint in wanted {
        assert!(line.contains(&hint), "{context}: {hint:?} in {line:?}");
    }
    assert!(!line.contains('…'), "{context}: {line:?}");
}

#[test]
fn every_row_in_every_state_names_its_keys_whole_at_100_columns_in_every_language() {
    let styles = sound_styles();
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let start = Settings::for_caps(&TRUE_COLOR);
    let glyphs = Glyphs::new(start.glyph_mode);
    let mut samples = 0;
    for locale in Locale::offered() {
        set_locale(locale);
        for tab in Tab::ALL {
            for field in tab.fields().iter().copied() {
                for settings in [start.clone(), changed(field, &start, Step::Next)] {
                    for status in [AudioStatus::Ready, AudioStatus::NoDevice] {
                        let silent = make_ctx(&theme, &glyphs, &settings, status, &styles);
                        let context = format!("{locale:?} {tab:?} {field:?} {status:?}");
                        check(tab, field, &silent, &context);
                        let Field::Sound(sound) = field else {
                            continue;
                        };
                        let Some(sample) = sound.sample(&settings) else {
                            continue;
                        };
                        let playing = ViewCtx {
                            playing_sample: Some(PlayingSample {
                                field: sound,
                                sample,
                                piece: None,
                            }),
                            ..silent
                        };
                        check(tab, field, &playing, &format!("{context} playing"));
                        samples += 1;
                    }
                }
            }
        }
    }
    set_locale(Locale::EnUs);
    assert!(samples > 0, "no row has a sample");
}
