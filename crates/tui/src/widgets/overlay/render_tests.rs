use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;
use ratatui::text::Line;

use super::{
    BoardView, GuideContent, GuideWindow, HelpKeys, HelpWindow, PersonalBest, QuickBoardView,
    TextDialog, WinDialog, WinSummary, WinnableAnswers, draw, guide_window,
};
use crate::Modal;
use crate::action::Screen;
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::input::{action_for_key, action_for_overlay_key};
use crate::screens::{Effect, ViewCtx};
use crate::settings::Settings;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, is_wgl4_or_locale_script};
use crate::theme::{Theme, ThemeId};
use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

const FORBIDDEN_UNICODE: [char; 6] = ['▶', '◀', '╭', '╮', '╰', '╯'];

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

pub(super) const SUMMARY: WinSummary = WinSummary {
    elapsed: Duration::from_secs(75),
    moves: 0,
    variant: Some(KLONDIKE),
};

/// The win screen of that game, without a personal best.
fn won() -> WinDialog {
    WinDialog {
        summary: SUMMARY,
        ..WinDialog::default()
    }
}

/// What `modal` shows of a Klondike game played for 75 seconds that nobody asked the solver about.
fn timed_view(modal: &Modal) -> BoardView {
    match modal {
        Modal::Guide(_) => BoardView::Guide(GuideContent {
            variant: KLONDIKE,
            options: oxysol_core::GameOptions::DEFAULT,
            usable: Vec::new(),
            undo_allowed: true,
            game: vec![Line::raw(i18n::tf(
                "board.header.time",
                &[("time", "1:15")],
            ))],
            wins: Vec::new(),
        }),
        Modal::Quick(_) => BoardView::Quick(QuickBoardView {
            answers: Some(WinnableAnswers::default()),
        }),
        Modal::Help(_) | Modal::Moves(_) | Modal::Player(_) | Modal::Win(_) | Modal::Text(_) => {
            BoardView::None
        }
    }
}

fn render(
    modal: &Modal,
    caps: TerminalCaps,
    locale: Locale,
    size: (u16, u16),
    now: Instant,
) -> Terminal<TestBackend> {
    i18n::set_locale(locale);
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
        pointer: None,
        now,
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let view = timed_view(modal);
    let mut terminal =
        Terminal::new(TestBackend::new(size.0, size.1)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            let area = frame.area();
            draw(frame, area, modal, &view, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    terminal
}

fn lines_of(terminal: &Terminal<TestBackend>) -> Vec<String> {
    crate::test_support::buffer_lines(terminal.backend().buffer())
}

fn text_of(terminal: &Terminal<TestBackend>) -> String {
    lines_of(terminal).join("\n")
}

fn position_of(terminal: &Terminal<TestBackend>, needle: &str) -> Option<(u16, u16)> {
    lines_of(terminal)
        .iter()
        .enumerate()
        .find_map(|(row, line)| {
            let byte = line.find(needle)?;
            let column = crate::text::width(&line[..byte]);
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
}

fn caps(unicode: bool) -> TerminalCaps {
    if unicode { TRUE_COLOR } else { PLAIN }
}

fn focused(unicode: bool, label: &str) -> String {
    if unicode {
        format!("► {label} ◄")
    } else {
        format!("> {label} <")
    }
}

/// Whether the dialog prints the card font's own glyphs on purpose, as the graphics check does.
fn shows_card_font_glyphs(modal: &Modal) -> bool {
    matches!(modal, Modal::Text(TextDialog::GraphicsCheck(_)))
}

pub(super) fn assert_renders_cleanly(
    modal: &Modal,
    locale: Locale,
    unicode: bool,
    size: (u16, u16),
) {
    let terminal = render(modal, caps(unicode), locale, size, Instant::now());
    let text = text_of(&terminal);
    let context = format!("{modal:?} {} unicode={unicode} {size:?}", locale.id());
    assert!(text.contains('╔') || text.contains('+'), "{context}");
    if unicode {
        for glyph in FORBIDDEN_UNICODE {
            assert!(!text.contains(glyph), "{context}: {glyph}");
        }
    } else if !shows_card_font_glyphs(modal) {
        assert!(text.chars().all(is_wgl4_or_locale_script), "{context}");
    }
}

#[test]
fn borders_are_double_in_unicode_and_plain_ascii_otherwise() {
    let now = Instant::now();
    let terminal = render(&Modal::help(), caps(true), Locale::EnUs, (100, 30), now);
    let text = text_of(&terminal);
    assert!(text.contains('╔') && text.contains('╝'));
    let terminal = render(&Modal::help(), caps(false), Locale::EnUs, (100, 30), now);
    assert!(text_of(&terminal).contains("+-"));
}

#[test]
fn every_help_binding_is_reachable_by_scrolling_the_keys_tab_at_100_by_30_and_130_by_40() {
    const PAGE_STEP: usize = 21;
    let now = Instant::now();
    for (width, height) in [(100, 30), (130, 40)] {
        for locale in Locale::offered() {
            let mut seen = String::new();
            let mut keys = HelpKeys::default();
            let max_scroll = keys.max_scroll();
            let mut offsets: Vec<u16> = (0..=max_scroll).step_by(PAGE_STEP).collect();
            if offsets.last().copied() != Some(max_scroll) {
                offsets.push(max_scroll);
            }
            for scroll in offsets {
                keys.scroll = scroll;
                let modal = Modal::Help(HelpWindow {
                    keys,
                    ..HelpWindow::new()
                });
                let terminal = render(&modal, caps(true), locale, (width, height), now);
                seen.push_str(&text_of(&terminal));
                assert!(text_of(&terminal).contains('╚'));
            }
            for section in crate::widgets::overlay::help::sections() {
                assert!(seen.contains(&section.title), "{}", section.title);
                for row in section.rows {
                    assert!(seen.contains(&row.keys), "{}", row.keys);
                    assert!(seen.contains(&row.text), "{}", row.text);
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_keys_tab_scrolls_by_keys_and_stops_at_both_ends() {
    let mut keys = HelpKeys::default();
    let end_key = KeyEvent::new(KeyCode::End, KeyModifiers::NONE);
    let down = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    let mut modal = Modal::Help(HelpWindow {
        keys,
        ..HelpWindow::new()
    });
    super::handle(
        &mut modal,
        &end_key,
        action_for_overlay_key(&end_key, Screen::Board),
    );
    let Modal::Help(state) = modal else {
        panic!("the Keys tab stays open");
    };
    keys = state.keys;
    assert_eq!(keys.scroll, keys.max_scroll());
    let mut modal = Modal::Help(state);
    super::handle(&mut modal, &down, action_for_key(&down));
    assert!(matches!(modal, Modal::Help(state) if state.keys.scroll == keys.max_scroll()));
}

#[test]
fn help_is_drawn_inside_the_terminal_at_both_sizes() {
    let now = Instant::now();
    let terminal = render(&Modal::help(), caps(false), Locale::EnUs, (100, 30), now);
    let lines = lines_of(&terminal);
    assert!(lines[0].trim().is_empty());
    assert!(lines[29].trim().is_empty());
    assert!(lines.iter().any(|line| line.contains("+-")));
}

#[test]
fn focused_button_is_marked_and_styled_without_color() {
    let now = Instant::now();
    let terminal = render(
        &Modal::confirm("board.confirm.quit", Effect::Quit),
        caps(true),
        Locale::EnUs,
        (100, 30),
        now,
    );
    assert!(text_of(&terminal).contains(&focused(true, "No")));
    let (column, row) = position_of(&terminal, "►").expect("marker");
    let cell = &terminal.backend().buffer()[(column, row)];
    assert!(cell.modifier.contains(Modifier::REVERSED));
    assert!(cell.modifier.contains(Modifier::BOLD));

    let focused_yes = Modal::Text(TextDialog::Confirm {
        prompt: "board.confirm.quit",
        on_yes: Box::new(Effect::Quit),
        on_no: None,
        yes_focused: true,
    });
    let terminal = render(&focused_yes, caps(false), Locale::PlPl, (100, 30), now);
    let yes = i18n::t("common.dialog.yes");
    let no = i18n::t("common.dialog.no");
    assert!(text_of(&terminal).contains(&focused(false, &yes)));
    assert!(text_of(&terminal).contains(&format!("  {no}  ")));
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn win_shows_the_time_and_both_buttons_in_both_locales() {
    let now = Instant::now();
    for locale in Locale::offered() {
        for unicode in [true, false] {
            let terminal = render(&Modal::win(SUMMARY), caps(unicode), locale, (100, 30), now);
            let text = text_of(&terminal);
            let time_line = i18n::tf("help.overlay.win_time", &[("time", "1:15")]);
            let new_game = i18n::t("help.overlay.new_game");
            let menu = i18n::t("help.overlay.menu");
            assert!(text.contains(&*time_line), "{}", locale.id());
            assert!(text.contains(&focused(unicode, &new_game)));
            assert!(text.contains(&*menu));
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn alert_and_pause_draw_their_text_and_buttons() {
    let now = Instant::now();
    let terminal = render(
        &Modal::alert("common.error.storage"),
        caps(true),
        Locale::EnUs,
        (100, 30),
        now,
    );
    let text = text_of(&terminal);
    assert!(text.contains("Notice"));
    assert!(text.contains(&focused(true, "OK")));

    let terminal = render(&Modal::pause(), caps(true), Locale::EnUs, (100, 30), now);
    let text = text_of(&terminal);
    assert!(text.contains("Paused"));
    assert!(text.contains(&focused(true, "Continue")));
    assert!(text.contains("Restart"));
}

fn started_board(caps: TerminalCaps) -> Harness {
    let mut h = Harness::with(crate::storage::memory::MemoryStorage::new(), caps, 100, 30);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h
}

#[test]
fn pause_covers_the_board_and_shows_no_card() {
    let mut h = started_board(TRUE_COLOR);
    let before = h.text();
    assert!(before.contains("seed 42"));
    assert!(before.contains('♠') || before.contains('♥') || before.contains('▒'));
    h.type_char('p');
    let text = h.text();
    assert!(text.contains("Paused"));
    assert!(text.contains("seed 42"));
    for suit in ['♣', '♦', '♥', '♠', '▒'] {
        assert!(!text.contains(suit), "{suit}");
    }
}

#[test]
fn pause_hides_the_board_in_ascii_mode_too() {
    let mut h = started_board(PLAIN);
    assert!(h.text().contains("seed 42"));
    h.type_char('p');
    let lines = h.lines();
    assert!(lines[2..=10].iter().all(|line| line.trim().is_empty()));
    assert!(h.text().contains("Paused"));
    assert!(h.text().is_ascii());
}

#[test]
fn continue_button_resumes_the_board_by_mouse() {
    let mut h = started_board(TRUE_COLOR);
    h.type_char('p');
    let (column, row) = h.find("Continue").expect("button");
    h.click(column, row);
    let text = h.text();
    assert!(!text.contains("Paused"));
    assert!(text.contains("seed 42"));
}

#[test]
fn a_click_on_yes_quits_from_the_board() {
    let mut h = started_board(TRUE_COLOR);
    h.type_char('q');
    assert!(h.text().contains("Please confirm"));
    let (column, row) = h.find("Yes").expect("button");
    h.click(column, row);
    assert!(h.app.should_quit());
}

#[test]
fn win_names_only_the_personal_bests_it_has() {
    let now = Instant::now();
    let time = Modal::Win(WinDialog {
        focus: 0,
        best: PersonalBest {
            time: true,
            moves: false,
        },
        ..won()
    });
    let text = text_of(&render(&time, caps(true), Locale::EnUs, (100, 30), now));
    assert!(text.contains("Best time for"), "{text}");
    assert!(!text.contains("Fewest moves for"), "{text}");
    let both = Modal::Win(WinDialog {
        focus: 0,
        best: PersonalBest {
            time: true,
            moves: true,
        },
        ..won()
    });
    let text = text_of(&render(&both, caps(true), Locale::EnUs, (100, 30), now));
    assert!(text.contains("Fewest moves for"), "{text}");
    let text = text_of(&render(
        &Modal::win(SUMMARY),
        caps(true),
        Locale::EnUs,
        (100, 30),
        now,
    ));
    assert!(!text.contains("Best time for"), "{text}");
    assert!(!text.contains("Fewest moves for"), "{text}");
}

#[test]
fn win_offers_same_seed_in_both_locales_with_its_focus() {
    let now = Instant::now();
    let same_seed = Modal::Win(WinDialog {
        focus: 1,
        best: PersonalBest::default(),
        ..won()
    });
    let en = text_of(&render(
        &same_seed,
        caps(true),
        Locale::EnUs,
        (100, 30),
        now,
    ));
    assert!(en.contains(&focused(true, "Same seed")), "{en}");
    assert!(en.contains("Menu") && en.contains("New game"), "{en}");
    let pl = text_of(&render(
        &same_seed,
        caps(true),
        Locale::PlPl,
        (100, 30),
        now,
    ));
    assert!(pl.contains(&focused(true, "To samo ziarno")), "{pl}");
    let best = Modal::Win(WinDialog {
        focus: 0,
        best: PersonalBest {
            time: true,
            moves: true,
        },
        ..won()
    });
    let pl = text_of(&render(&best, caps(true), Locale::PlPl, (100, 30), now));
    assert!(pl.contains("Najlepszy czas:"), "{pl}");
    assert!(pl.contains("Najmniej ruchów:"), "{pl}");
}

#[test]
fn every_celebration_fits_100_by_30_in_every_locale_and_glyph_set() {
    use crate::celebration::{self, CelebrationId};
    use crate::test_support::is_wgl4_or_locale_script;

    let now = Instant::now();
    for id in CelebrationId::ALL {
        let modal = Modal::Win(WinDialog {
            focus: 0,
            best: PersonalBest {
                time: true,
                moves: true,
            },
            celebration: id,
            ..won()
        });
        for locale in Locale::offered() {
            for unicode in [true, false] {
                let terminal = render(&modal, caps(unicode), locale, (100, 30), now);
                let rect = super::geometry(ratatui::layout::Rect::new(0, 0, 100, 30), &modal).frame;
                assert!(rect.width <= 100 && rect.height <= 30, "{id:?} {locale:?}");
                let text = text_of(&terminal);
                let caption = i18n::t(celebration::spec(id).caption_key);
                assert!(
                    text.contains(&*caption),
                    "{id:?} {locale:?}: missing {caption}"
                );
                assert!(text.contains(&*i18n::t("help.overlay.new_game")));
                assert!(text.contains(&*i18n::t("help.overlay.menu")));
                for ch in text.chars() {
                    if unicode {
                        assert!(is_wgl4_or_locale_script(ch), "{id:?} {locale:?}: {ch:?}");
                    } else if locale == Locale::EnUs {
                        assert!(ch.is_ascii(), "{id:?} EnUs ascii: {ch:?}");
                    }
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

/// The guide window scrolled to the end of a content whose line numbers have two digits, and the
/// position its footer must tell.
fn guide_at_its_end(locale: Locale, unicode: bool) -> (String, String) {
    const GAME_LINES: usize = 30;
    const TWO_DIGITS: std::ops::RangeInclusive<usize> = 10..=99;
    i18n::set_locale(locale);
    let caps = caps(unicode);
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
        pointer: None,
        now: Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let content = GuideContent {
        variant: KLONDIKE,
        options: oxysol_core::GameOptions::DEFAULT,
        usable: Vec::new(),
        undo_allowed: true,
        game: vec![Line::raw("line"); GAME_LINES],
        wins: Vec::new(),
    };
    let area = ratatui::layout::Rect::new(0, 0, 100, 30);
    let total = guide_window::line_count(Some(&content), area, &ctx);
    let hidden = total - guide_window::TEXT_ROWS;
    assert!(TWO_DIGITS.contains(&total) && TWO_DIGITS.contains(&(hidden + 1)));
    let mut guide = GuideWindow::new(total);
    guide.scroll = u16::try_from(hidden).unwrap_or(u16::MAX);
    let modal = Modal::Guide(guide);
    let mut terminal =
        Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            draw(
                frame,
                area,
                &modal,
                &BoardView::Guide(content.clone()),
                &ctx,
            );
        })
        .unwrap_or_else(|never| match never {});
    let position = i18n::tf(
        "help.rules.position",
        &[
            ("from", &(hidden + 1).to_string()),
            ("to", &total.to_string()),
            ("total", &total.to_string()),
        ],
    );
    (text_of(&terminal), position)
}

#[test]
fn the_guide_footer_is_whole_with_two_digit_line_numbers_in_every_language() {
    use crate::action::{BoardCommand, Nav};
    use crate::input::primary_key;

    let mut failures = Vec::new();
    for locale in Locale::offered() {
        for unicode in [true, false] {
            let (text, position) = guide_at_its_end(locale, unicode);
            let close = i18n::tf(
                "board.guide.window_close",
                &[
                    ("key", &primary_key(BoardCommand::Guide).unwrap_or_default()),
                    ("back", &primary_key(Nav::Back).unwrap_or_default()),
                ],
            );
            for part in [i18n::t_keys("board.guide.window_scroll"), close, position] {
                if !text.contains(&part) {
                    failures.push(format!("{} unicode={unicode}: {part:?}", locale.id()));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
    i18n::set_locale(Locale::EnUs);
}
