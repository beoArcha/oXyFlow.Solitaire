//! Per-screen and per-overlay 100 × 30 acceptance tests in the synthetic wide-character locale.

use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::{
    assert_buffer_clean, draw_buffer, find_text_cell, find_text_cell_in_rows,
    storage_with_history_and_save, with_wide_locale,
};
use crate::Modal;
use crate::action::{Nav, Screen};
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::celebration;
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::i18n::t;
use crate::screens::main_menu::MenuItem;
use crate::screens::settings::Tab;
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::text;
use crate::theme::Theme;
use crate::view::ViewCtx;
use crate::widgets::controls::keys::keyed;
use crate::widgets::overlay::{self, BoardView, WinState, WinSummary};

#[test]
fn main_menu_banner_and_clicks_work_at_100_by_30_in_wide_locale() {
    with_wide_locale(|| {
        let mut h = Harness::with(storage_with_history_and_save(), TRUE_COLOR, 100, 30);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "main menu with banner", false);

        let not_now = t("menu.low_vision.not_now").into_owned();
        let (x, y) = find_text_cell(&buf, &not_now).expect("Not now button drawn");
        let mid = x + text::columns_of(&not_now) / 2;
        h.click(mid, y);
        assert!(h.app.settings().low_vision_offered);

        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "main menu after banner", false);
        let settings_label = t(MenuItem::Settings.label_key()).into_owned();
        let needle = format!("  {settings_label} ");
        let (sx, sy) = find_text_cell_in_rows(&buf, &needle, 11..28).expect("Settings item drawn");
        let click_x = sx + 2 + text::columns_of(&settings_label) - 1;
        h.click(click_x, sy);
        assert_eq!(h.app.screen(), Screen::Settings);
    });
}

#[test]
fn game_select_search_cursor_and_toggles_follow_cells_at_100_by_30() {
    with_wide_locale(|| {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::GameSelect);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "game select", false);

        let search_label = t("menu.search.label").into_owned();
        let (sx, sy) = find_text_cell(&buf, &search_label).expect("search button drawn");
        h.click(sx + text::columns_of(&search_label) - 1, sy);
        h.type_char('中');
        h.type_char('文');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "game select search with wide input", false);
        let (cx, cy) = find_text_cell(&buf, "中文_").expect("cursor follows wide chars");
        assert_eq!(buf[(cx + 4, cy)].symbol(), "_");

        h.press(KeyCode::Esc);
        let buf = draw_buffer(&mut h);
        let undo_before = h.app.settings().undo_allowed;
        let on_word = t("settings.value.on").into_owned();
        let off_word = t("settings.value.off").into_owned();
        let switch_row = format!("● {on_word}    {off_word}");
        let (ox, oy) = find_text_cell_in_rows(&buf, &switch_row, 15..29).expect("Undo toggle row");
        let off_x = ox + text::columns_of(&format!("● {on_word}    "));
        h.click(off_x + text::columns_of(&off_word) - 1, oy);
        assert_ne!(h.app.settings().undo_allowed, undo_before);
    });
}

#[test]
fn seed_screen_cursor_frame_and_buttons_follow_cells_at_100_by_30() {
    with_wide_locale(|| {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        h.press(KeyCode::Down);
        h.press(KeyCode::Enter);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "seed game select", false);
        h.press(KeyCode::Enter);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "seed options", false);
        h.press(KeyCode::Enter);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "seed typing empty", false);
        let (bracket_before, row) = find_text_cell(&buf, "]").expect("field closing bracket");

        h.type_char('中');
        h.type_char('文');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "seed typing rejects wide chars", false);
        let (bracket_after, row_after) = find_text_cell(&buf, "]").expect("closing bracket stays");
        assert_eq!((bracket_before, row), (bracket_after, row_after));
        assert!(find_text_cell(&buf, "中文").is_none());
        let error = t("menu.seed.error_not_numeric").into_owned();
        assert!(find_text_cell(&buf, &error).is_some());
        let (cx, cy) = find_text_cell(&buf, "[ _").expect("seed caret stays at start");
        assert_eq!(buf[(cx + 2, cy)].symbol(), "_");

        let back = t("menu.seed.back").into_owned();
        let (bx, by) = find_text_cell(&buf, &back).expect("Back button drawn");
        h.click(bx + text::columns_of(&back) - 1, by);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "seed screen after Back click", false);
    });
}

#[test]
fn settings_tabs_arrows_and_sound_controls_work_at_100_by_30_in_wide_locale() {
    with_wide_locale(|| {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        let buf = draw_buffer(&mut h);
        let settings_label = t(MenuItem::Settings.label_key()).into_owned();
        let needle = format!("  {settings_label} ");
        let (sx, sy) = find_text_cell_in_rows(&buf, &needle, 10..24).expect("Settings item");
        h.click(sx + 2 + text::columns_of(&settings_label) - 1, sy);
        assert_eq!(h.app.screen(), Screen::Settings);

        for tab in Tab::ALL {
            let buf = draw_buffer(&mut h);
            let label = t(tab.label_key()).into_owned();
            let (tx, ty) = find_text_cell_in_rows(&buf, &format!(" {label} "), 0..10)
                .or_else(|| find_text_cell_in_rows(&buf, &format!("[{label}]"), 0..10))
                .expect("tab label drawn");
            h.click(tx + 1 + text::columns_of(&label) - 1, ty);
            let after = draw_buffer(&mut h);
            assert_buffer_clean(&after, &format!("settings tab {:?}", tab), false);
            assert!(
                find_text_cell_in_rows(&after, &format!("[{label}]"), 0..10).is_some(),
                "clicking tab {tab:?} at ({tx},{ty}) did not activate it"
            );
        }

        let buf = draw_buffer(&mut h);
        let cards_label = t(Tab::Cards.label_key()).into_owned();
        let (cx, cy) =
            find_text_cell_in_rows(&buf, &format!(" {cards_label} "), 0..10).expect("Cards tab");
        h.click(cx + 1, cy);
        let buf = draw_buffer(&mut h);
        let (_, tab_row) =
            find_text_cell_in_rows(&buf, &format!("[{cards_label}]"), 0..10).expect("Cards active");
        let before_style = h.app.settings().front_style.clone();
        let (left_arrow, ry) =
            find_text_cell_in_rows(&buf, "◄ ", (tab_row + 1)..26).expect("left value arrow");
        let right_arrow = ((left_arrow + 1)..buf.area.width)
            .find(|&x| buf[(x, ry)].symbol() == "►")
            .expect("right value arrow on focused row");
        h.click(right_arrow, ry);
        assert_ne!(h.app.settings().front_style, before_style);
        h.click(left_arrow, ry);
        assert_eq!(h.app.settings().front_style, before_style);

        let buf = draw_buffer(&mut h);
        let sound_label = t(Tab::Sound.label_key()).into_owned();
        let (tx, ty) =
            find_text_cell_in_rows(&buf, &format!(" {sound_label} "), 0..10).expect("Sound tab");
        h.click(tx + 1, ty);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "settings sound tab", false);
        let sound_before = h.app.settings().audio.enabled;
        let on_word = t("settings.value.on").into_owned();
        let (ox, oy) = find_text_cell_in_rows(&buf, &on_word, (ty + 1)..26).expect("Sound On word");
        h.click(ox + text::columns_of(&on_word) - 1, oy);
        assert_ne!(h.app.settings().audio.enabled, sound_before);
    });
}

#[test]
fn board_header_controls_and_side_panels_work_in_wide_locale() {
    with_wide_locale(|| {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "board 100x30 compact", true);

        let (sx, sy) = find_text_cell(&buf, "42").expect("seed drawn in header");
        h.click(sx, sy);
        assert_eq!(
            h.clipboard.borrow().copies,
            vec!["klondike_one 42".to_owned()]
        );

        h.resize(130, 30);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "board 130x30 standard with panels", true);
        h.clipboard.borrow_mut().copies.clear();
        let (sx, sy) = find_text_cell(&buf, "42").expect("seed drawn in guide game box");
        h.click(sx, sy);
        assert_eq!(
            h.clipboard.borrow().copies,
            vec!["klondike_one 42".to_owned()]
        );
    });
}

#[test]
fn stats_and_achievements_screens_and_buttons_work_at_100_by_30_in_wide_locale() {
    with_wide_locale(|| {
        let mut h = Harness::with(storage_with_history_and_save(), TRUE_COLOR, 100, 30);
        let buf = draw_buffer(&mut h);
        let stats_item = t(MenuItem::Stats.label_key()).into_owned();
        let (x, y) = find_text_cell_in_rows(&buf, &stats_item, 10..25).expect("Stats item");
        h.click(x + text::columns_of(&stats_item) - 1, y);
        assert_eq!(h.app.screen(), Screen::Stats);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "stats 100x30", false);
        let back = format!("[ {} ]", keyed(Nav::Back, &t("stats.button.back")));
        let (bx, by) = find_text_cell_in_rows(&buf, &back, 0..29).expect("Stats Back button");
        h.click(bx + text::columns_of(&back) - 1, by);
        assert_eq!(h.app.screen(), Screen::MainMenu);

        let buf = draw_buffer(&mut h);
        let ach_item = t(MenuItem::Achievements.label_key()).into_owned();
        let (x, y) = find_text_cell_in_rows(&buf, &ach_item, 10..25).expect("Achievements item");
        h.click(x + text::columns_of(&ach_item) - 1, y);
        assert_eq!(h.app.screen(), Screen::Achievements);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "achievements 100x30", false);
        let back = format!("[ {} ]", keyed(Nav::Back, &t("achievements.button.back")));
        let (bx, by) =
            find_text_cell_in_rows(&buf, &back, 20..29).expect("Achievements Back button");
        h.click(bx + text::columns_of(&back) - 1, by);
        assert_eq!(h.app.screen(), Screen::MainMenu);
    });
}

#[test]
fn every_overlay_and_too_small_notice_render_cleanly_and_respond_to_clicks_in_wide_locale() {
    with_wide_locale(|| {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board);

        h.type_char('?');
        for name in ["help keys", "help rules", "help command line"] {
            let buf = draw_buffer(&mut h);
            assert_buffer_clean(&buf, name, true);
            h.press(KeyCode::Tab);
        }
        let buf = draw_buffer(&mut h);
        let rules_tab = t("help.tab.rules").into_owned();
        let (rx, ry) = find_text_cell(&buf, &rules_tab).expect("Rules tab");
        h.click(rx + text::columns_of(&rules_tab) - 1, ry);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "help rules after click", true);
        assert!(find_text_cell(&buf, &format!("[{rules_tab}]")).is_some());
        h.press(KeyCode::Esc);
        assert!(h.app.modal().is_none());

        h.type_char('g');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "guide window 100x30", true);
        h.press(KeyCode::Esc);

        h.type_char('v');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "moves window 100x30", true);
        h.press(KeyCode::Esc);

        h.type_char('o');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "quick options 100x30", true);
        let close = keyed(Nav::Back, &t("menu.footer.close"));
        let (cx, cy) = find_text_cell(&buf, &close).expect("Quick options Close");
        h.click(cx + text::columns_of(&close) - 1, cy);
        assert!(h.app.modal().is_none());

        h.type_char('p');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "pause dialog 100x30", true);
        assert!(matches!(h.app.modal(), Some(Modal::Text(_))));
        h.press(KeyCode::Esc);

        h.resize(140, 30);
        h.type_char('?');
        h.type_char('d');
        for name in ["docked keys", "docked rules", "docked cli"] {
            let buf = draw_buffer(&mut h);
            assert_buffer_clean(&buf, name, true);
            h.press(KeyCode::F(6));
            h.press(KeyCode::Tab);
            h.press(KeyCode::F(6));
        }
        h.press(KeyCode::Char('?'));

        h.resize(80, 24);
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "too small notice", false);
        h.type_char('q');
        let buf = draw_buffer(&mut h);
        assert_buffer_clean(&buf, "too small quit confirm", false);
        let no = t("common.dialog.no").into_owned();
        let (nx, ny) = find_text_cell(&buf, &no).expect("too small No button");
        h.click(nx + text::columns_of(&no) - 1, ny);
        assert!(!h.app.should_quit());
    });
}

#[test]
fn win_dialog_renders_straight_frame_and_clickable_buttons_at_100_by_30_in_wide_locale() {
    with_wide_locale(|| {
        let mut modal = Modal::win(WinSummary::default());
        let settings = Settings {
            reduced_motion: true,
            ..Settings::default()
        };
        let now = Instant::now();
        if let Modal::Win(ref mut dialog) = modal {
            dialog.win = WinState::open(
                celebration::spec(dialog.celebration).frames,
                now,
                &settings,
                AudioStatus::Ready,
            );
        }
        let theme = Theme::new(settings.theme, TRUE_COLOR.color);
        let glyphs = Glyphs::new(GlyphMode::Unicode);
        let ctx = ViewCtx {
            theme: &theme,
            glyphs: &glyphs,
            settings: &settings,
            caps: &TRUE_COLOR,
            audio_status: AudioStatus::Ready,
            sound_styles: &[],
            saved: None,
            waiting_games: &[],
            pointer: None,
            now,
            font: FontFacts::default(),
            notice: None,
            latest_achievement: None,
            playing_sample: None,
            keys_covered: false,
        };
        let area = Rect::new(0, 0, 100, 30);
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
        let mut buf = Buffer::empty(area);
        terminal
            .draw(|frame| {
                overlay::draw(frame, area, &modal, &BoardView::None, &ctx);
                buf = frame.buffer_mut().clone();
            })
            .expect("draw");
        assert_buffer_clean(&buf, "win dialog 100x30", false);
        let menu_btn = t("help.overlay.menu").into_owned();
        let (mx, my) = find_text_cell(&buf, &format!("[ {menu_btn} ]")).expect("Win Menu button");
        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: mx + 2 + text::columns_of(&menu_btn) - 1,
            row: my,
            modifiers: KeyModifiers::NONE,
        };
        let outcome = overlay::handle_mouse(&mut modal, area, &click);
        assert_eq!(outcome, Some(Effect::Goto(Screen::MainMenu)));
    });
}
