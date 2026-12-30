use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;

use super::super::{HelpTab, HelpWindow};
use super::dock_view;
use super::{self as dock, DockState};
use crate::Modal;
use crate::action::DockCommand;
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t, tf};
use crate::input::primary_key;
use crate::layout::{BOARD_MIN_WIDTH, InterfaceSize};
use crate::settings::{DockSide, Settings};
use crate::test_support::{PLAIN, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::keys::{keyed, labelled};
use crate::widgets::overlay::how_to_play::content::Kind;

const SCREEN_130: Rect = Rect::new(0, 0, 130, 40);
const SCREEN_200: Rect = Rect::new(0, 0, 200, 60);

fn screen_lines(terminal: &Terminal<TestBackend>) -> Vec<String> {
    crate::test_support::buffer_lines(terminal.backend().buffer())
}

fn draw_docked(screen: Rect, side: DockSide, locale: Locale) -> (Vec<String>, Rect) {
    i18n::set_locale(locale);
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
    let mut terminal = Terminal::new(TestBackend::new(screen.width, screen.height))
        .unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            dock_view::draw(
                frame,
                rect,
                &Modal::help(),
                &DockState::default(),
                side,
                &ctx,
            );
        })
        .unwrap_or_else(|never| match never {});
    (screen_lines(&terminal), rect)
}

fn row_of(lines: &[String], row: u16) -> &str {
    lines.get(usize::from(row)).map_or("", String::as_str)
}

fn draw_docked_modal(
    screen: Rect,
    side: DockSide,
    locale: Locale,
    caps: TerminalCaps,
    modal: &Modal,
    focused: bool,
) -> (Vec<String>, Rect) {
    draw_docked_modal_for(
        screen,
        side,
        locale,
        caps,
        modal,
        focused,
        InterfaceSize::default(),
    )
}

fn draw_docked_modal_for(
    screen: Rect,
    side: DockSide,
    locale: Locale,
    caps: TerminalCaps,
    modal: &Modal,
    focused: bool,
    size: InterfaceSize,
) -> (Vec<String>, Rect) {
    i18n::set_locale(locale);
    let mut settings = Settings::for_caps(&caps);
    settings.interface_size = size;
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
    let rect = dock::split_for(screen, side, size).map_or(Rect::default(), |(rect, _)| rect);
    let mut terminal = Terminal::new(TestBackend::new(screen.width, screen.height))
        .unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            dock_view::draw(
                frame,
                rect,
                modal,
                &DockState {
                    focused,
                    ..DockState::default()
                },
                side,
                &ctx,
            );
        })
        .unwrap_or_else(|never| match never {});
    (screen_lines(&terminal), rect)
}

fn help_on(tab: HelpTab) -> Modal {
    let mut help = HelpWindow::new();
    help.tab = tab;
    Modal::Help(help)
}

fn focus_hint() -> String {
    keyed(DockCommand::Focus, &t("help.dock.focus"))
}

fn framed(button: &Button) -> String {
    format!("[ {} ]", button.label())
}

#[test]
fn the_placement_button_names_the_dock_key_in_every_locale() {
    for locale in Locale::offered() {
        let (lines, rect) = draw_docked(SCREEN_200, DockSide::Right, locale);
        let word = tf("help.dock.button", &[("side", &t("help.dock.side_right"))]);
        let label = format!("[ {} ]", keyed(DockCommand::Toggle, &word));
        let top = row_of(&lines, rect.y);
        assert!(top.contains(&label), "{}: {top:?}", locale.id());
    }
}

#[test]
fn the_narrowest_dock_keeps_a_free_cell_at_each_footer_border_and_whole_hints() {
    let (lines, rect) = draw_docked(SCREEN_130, DockSide::Right, Locale::EnUs);
    let parts = dock::parts(rect);
    for row in [parts.key_line, parts.footer] {
        let drawn = row_of(&lines, row.y);
        let segment: Vec<char> =
            crate::test_support::slice_cells(drawn, usize::from(rect.x), usize::from(rect.right()))
                .chars()
                .collect();
        assert_eq!(segment[1], ' ', "{drawn:?}");
        assert_eq!(segment[segment.len() - 2], ' ', "{drawn:?}");
    }
    assert!(row_of(&lines, parts.key_line.y).contains(&focus_hint()));
    assert!(row_of(&lines, parts.footer.y).contains(&framed(&dock::close_button())));
}

#[test]
fn the_docked_window_names_the_focus_key_at_every_width_in_every_locale() {
    for screen in [SCREEN_130, SCREEN_200] {
        for locale in Locale::offered() {
            let (lines, rect) = draw_docked(screen, DockSide::Right, locale);
            let row = row_of(&lines, dock::parts(rect).key_line.y);
            assert!(row.contains(&focus_hint()), "{}: {row:?}", locale.id());
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn a_scrollable_docked_window_shows_its_position_above_the_footer() {
    let (lines, rect) = draw_docked(SCREEN_200, DockSide::Right, Locale::EnUs);
    let parts = dock::parts(rect);
    let position = row_of(&lines, parts.key_line.y);
    assert!(position.contains("1-"), "{position:?}");
    assert!(
        position.contains(&format!(
            "/ {}",
            dock_view::body(&HelpWindow::new(), dock::text_width(rect)).len()
        )),
        "{position:?}"
    );
}

#[test]
fn a_docked_page_never_ends_with_a_heading_without_a_row_under_it() {
    let rows = dock_view::body(&HelpWindow::new(), 28);
    let Some(heading_at) = rows
        .iter()
        .position(|row| row.kind == Kind::Heading && row.text == t("help.group.mouse").as_ref())
    else {
        panic!("mouse heading row");
    };
    let height = u16::try_from(heading_at + 1 + 6).unwrap_or(u16::MAX);
    let (lines, _) = draw_docked(Rect::new(0, 0, 132, height), DockSide::Right, Locale::EnUs);
    let shown: String = lines.to_vec().join("\n");
    assert!(
        !shown.contains("Mouse"),
        "heading at {heading_at} stayed visible:\n{shown}"
    );
}

#[test]
fn the_close_button_stays_whole_at_the_narrowest_dock() {
    for locale in Locale::offered() {
        let (lines, rect) = draw_docked(SCREEN_130, DockSide::Right, locale);
        let footer = row_of(&lines, dock::parts(rect).footer.y);
        let close = framed(&dock::close_button());
        assert!(footer.contains(&close), "{}: {footer:?}", locale.id());
    }
}

#[test]
fn a_centred_window_on_a_narrow_screen_names_centre_in_its_title_even_when_docking_is_chosen() {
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
    let modal = Modal::help();
    for (width, height) in [(100_u16, 30_u16), (120, 40)] {
        for side in [DockSide::Right, DockSide::Left] {
            let mut terminal = Terminal::new(TestBackend::new(width, height))
                .unwrap_or_else(|never| match never {});
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    crate::widgets::overlay::draw(
                        frame,
                        area,
                        &modal,
                        &crate::widgets::overlay::BoardView::None,
                        &ctx,
                    );
                    dock_view::draw_placement(
                        frame,
                        area,
                        &modal,
                        &DockState::default(),
                        side,
                        &ctx,
                    );
                })
                .unwrap_or_else(|never| match never {});
            let lines = screen_lines(&terminal);
            let frame = dock_view::centred_frame(&modal, Rect::new(0, 0, width, height))
                .expect("centred help frame");
            let top = row_of(&lines, frame.y);
            assert!(
                top.contains(&dock::placement_button(DockSide::Centre).unavailable()),
                "{width}x{height} {side:?}: {top:?}"
            );
            assert!(
                !top.contains(&framed(&dock::placement_button(DockSide::Centre))),
                "{width}x{height} {side:?}: {top:?}"
            );
            assert!(
                !top.contains(&dock::placement_button(side).label()),
                "{width}x{height} {side:?}: {top:?}"
            );
        }
    }
}

/// The top row of the docked window at `rect` as chars, the char index where the placement
/// label starts inside it, and the title text shown before the border cell next to the label.
fn docked_top(lines: &[String], rect: Rect, side: DockSide) -> (String, String, char) {
    let segment: Vec<char> = crate::test_support::slice_cells(
        row_of(lines, rect.y),
        usize::from(rect.x),
        usize::from(rect.right()),
    )
    .chars()
    .collect();
    let label: Vec<char> = framed(&dock::placement_button_in(rect, side))
        .chars()
        .collect();
    let at = segment
        .windows(label.len())
        .position(|window| window == label.as_slice())
        .unwrap_or_else(|| panic!("label missing in {segment:?}"));
    let raw: String = segment[1..at - 1].iter().collect();
    let shown = raw.trim_end_matches(['\u{2550}', '-']).trim().to_owned();
    (segment.iter().collect(), shown, segment[at - 1])
}

#[test]
fn the_docked_title_shortens_with_an_ellipsis_before_it_touches_the_placement_label() {
    let tabs = [HelpTab::Keys, HelpTab::Rules, HelpTab::CommandLine];
    for locale in Locale::offered() {
        for side in [DockSide::Right, DockSide::Left] {
            for focused in [false, true] {
                for tab in tabs {
                    let modal = help_on(tab);
                    let (lines, rect) =
                        draw_docked_modal(SCREEN_130, side, locale, TRUE_COLOR, &modal, focused);
                    let (segment, shown, gap) = docked_top(&lines, rect, side);
                    assert_eq!(
                        gap,
                        '═',
                        "{} {side:?} focused={focused} {tab:?}: {segment:?}",
                        locale.id()
                    );
                    let glyphs = Glyphs::new(Settings::for_caps(&TRUE_COLOR).glyph_mode);
                    let Modal::Help(help) = &modal else {
                        panic!("help modal");
                    };
                    let full = help.title(&glyphs);
                    let stem = shown.strip_suffix('\u{2026}').unwrap_or(&shown);
                    assert!(
                        full.starts_with(stem),
                        "{} {side:?} focused={focused} {tab:?}: shown={shown:?} full={full:?}",
                        locale.id()
                    );
                    if shown.chars().count() < full.chars().count() {
                        assert!(
                            shown.ends_with('\u{2026}'),
                            "{} {side:?} focused={focused} {tab:?}: shown={shown:?}",
                            locale.id()
                        );
                    }
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_docked_title_keeps_a_border_cell_before_the_label_in_ascii_mode() {
    for locale in Locale::offered() {
        for side in [DockSide::Right, DockSide::Left] {
            for tab in [HelpTab::Keys, HelpTab::Rules, HelpTab::CommandLine] {
                let modal = help_on(tab);
                let (lines, rect) =
                    draw_docked_modal(SCREEN_130, side, locale, PLAIN, &modal, true);
                let (segment, shown, gap) = docked_top(&lines, rect, side);
                assert_eq!(gap, '-', "{} {side:?} {tab:?}: {segment:?}", locale.id());
                let glyphs = Glyphs::new(Settings::for_caps(&PLAIN).glyph_mode);
                let Modal::Help(help) = &modal else {
                    panic!("help modal");
                };
                let full = help.title(&glyphs);
                let stem = shown.strip_suffix("...").unwrap_or(&shown);
                assert!(
                    full.starts_with(stem),
                    "{} {side:?} {tab:?}: shown={shown:?} full={full:?}",
                    locale.id()
                );
                if shown.chars().count() < full.chars().count() && shown.chars().count() > 3 {
                    assert!(
                        shown.ends_with("..."),
                        "{} {side:?} {tab:?}: shown={shown:?}",
                        locale.id()
                    );
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_docked_title_is_never_empty_at_the_minimum_width_in_any_locale_or_size() {
    for size in InterfaceSize::ALL {
        let width = BOARD_MIN_WIDTH + size.scale().dock.min_width;
        let screen = Rect::new(0, 0, width, 40);
        for locale in Locale::offered() {
            for side in [DockSide::Right, DockSide::Left] {
                for focused in [false, true] {
                    let (lines, rect) = draw_docked_modal_for(
                        screen,
                        side,
                        locale,
                        TRUE_COLOR,
                        &Modal::help(),
                        focused,
                        size,
                    );
                    let (segment, shown, _) = docked_top(&lines, rect, side);
                    assert!(
                        !shown.is_empty(),
                        "{} {size:?} {side:?} focused={focused}: {segment:?}",
                        locale.id()
                    );
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_docked_window_keeps_its_name_and_the_dock_key_in_every_locale() {
    let key = primary_key(DockCommand::Toggle).unwrap_or_default();
    let mut wrong = Vec::new();
    for locale in Locale::offered() {
        for side in [DockSide::Right, DockSide::Left] {
            for tab in HelpTab::ALL {
                let modal = help_on(tab);
                let (lines, rect) =
                    draw_docked_modal(SCREEN_130, side, locale, TRUE_COLOR, &modal, false);
                let (segment, shown, _) = docked_top(&lines, rect, side);
                let name = t("common.dialog.help_title");
                let whole = tab == HelpTab::Rules || shown == *name;
                let stem = shown.trim_end_matches('\u{2026}').trim();
                if !whole || stem.chars().count() < 2 || !segment.contains(&labelled(&key, "")) {
                    wrong.push(format!("{} {side:?} {tab:?}: {segment}", locale.id()));
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
    assert!(wrong.is_empty(), "{wrong:#?}");
}
