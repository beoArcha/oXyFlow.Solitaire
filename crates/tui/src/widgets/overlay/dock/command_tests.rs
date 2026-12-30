use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;

use super::super::HelpWindow;
use super::dock_view;
use super::{self as dock, DockState};
use crate::Modal;
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::settings::{DockSide, Settings};
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;

const SCREEN_160: Rect = Rect::new(0, 0, 160, 50);

fn render_command_line(screen: Rect, side: DockSide, scroll: u16) -> (Vec<String>, Rect) {
    i18n::set_locale(Locale::EnUs);
    let caps = TRUE_COLOR;
    let settings = Settings::for_caps(&caps);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let rect = dock::split(screen, side).map_or(Rect::default(), |(rect, _)| rect);
    let state = DockState {
        focused: true,
        ..DockState::default()
    };
    let mut help = HelpWindow::for_command_line();
    help.command_line.scroll = scroll;
    let modal = Modal::Help(help);
    let mut terminal = Terminal::new(TestBackend::new(screen.width, screen.height))
        .unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            dock_view::draw(frame, rect, &modal, &state, side, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    let buffer = terminal.backend().buffer();
    let lines = (rect.y..rect.bottom())
        .map(|y| {
            (rect.x..rect.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect()
        })
        .collect();
    (lines, rect)
}

fn char_col(line: &str, needle: &str) -> Option<usize> {
    line.find(needle).map(|byte| line[..byte].chars().count())
}

#[test]
fn docked_command_line_keeps_option_columns_and_wraps_paragraphs_once_at_160x50() {
    let (lines, _) = render_command_line(SCREEN_160, DockSide::Right, 0);
    let version_line = lines
        .iter()
        .find(|line| line.contains("--version"))
        .expect("--version row");
    let help_line = lines
        .iter()
        .find(|line| line.contains("--help"))
        .expect("--help row");
    let priority_line = lines
        .iter()
        .find(|line| line.contains("--priority"))
        .expect("--priority row");
    let levels_line = lines
        .iter()
        .find(|line| line.contains("high, normal"))
        .expect("priority levels continuation");

    let version_col = char_col(version_line, "print the version").expect("version desc");
    let help_col = char_col(help_line, "print this help").expect("help desc");
    let priority_col = char_col(priority_line, "process priority").expect("priority desc");
    let levels_col = char_col(levels_line, "high, normal").expect("levels desc");
    assert_eq!(version_col, help_col);
    assert_eq!(version_col, priority_col);
    assert_eq!(priority_col, levels_col);

    let (scrolled, _) = render_command_line(SCREEN_160, DockSide::Right, 2);
    let second_para_line = scrolled
        .iter()
        .find(|line| line.contains("window, which closes"))
        .unwrap_or_else(|| {
            panic!(
                "double-click continuation missing in:\n{}",
                scrolled.join("\n")
            )
        });
    assert!(
        second_para_line.contains("when the game exits."),
        "already-wrapped line wrapped again prematurely: {second_para_line:?}"
    );
}

#[test]
fn docked_command_line_fits_every_width_in_all_locales() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for width in [26_u16, 28, 34, 56, 58] {
            for row in dock_view::body(&HelpWindow::for_command_line(), width) {
                let used = row.lead.chars().count() + row.text.chars().count();
                assert!(
                    used <= usize::from(width),
                    "{} width {width}: {used} > {width} in {row:?}",
                    locale.id()
                );
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}
