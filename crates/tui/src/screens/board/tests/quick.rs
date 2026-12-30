//! The quick options dialog (`o`): Sound, Music and the board aids, applied at once and saved
//! for all games through the same settings path as the Settings screen.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::aura::painted;
use super::finish::{KLONDIKE_SEED, at_forced_win, is_won};
use super::*;
use crate::Modal;
use crate::action::Screen;
use crate::app::{App, Deps, DisplayDeps, Zone};
use crate::export::NullExporter;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{Aid, Aids, AuraMode, Settings};
use crate::test_doubles::{ClipboardLog, RecordingClipboard, SharedStorage, sound_styles};
use crate::test_support::{
    AudioLog, PLAIN, RecordingAudio, StubSolver, StubState, TEST_VERSION, both_panels,
};
use crate::theme::{Token, UserTheme};
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const WIDE: (u16, u16) = (140, 40);
const SOUND: usize = 0;
const GAME_MUSIC: usize = 1;
const EFFECTS: usize = 2;
const AID_START: usize = 3;
const CLOSE: usize = AID_START + Aid::ALL.len() + 4;

fn game_with(settings: Settings, caps: crate::caps::TerminalCaps, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn game() -> Harness {
    game_with(both_panels(), TRUE_COLOR, WIDE)
}

fn defaults() -> Aids {
    both_panels().aids()
}

fn dialog_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn is_open(h: &Harness) -> bool {
    matches!(h.app.modal(), Some(Modal::Quick(_)))
}

fn open(h: &mut Harness) {
    h.type_char('o');
    assert!(is_open(h), "{}", h.text());
}

fn focus(h: &mut Harness, index: usize) {
    for _ in 0..index {
        h.press(KeyCode::Down);
    }
    assert_eq!(dialog_focus(h), Some(index));
}

fn click_text(h: &mut Harness, text: &str) {
    let Some((column, row)) = h.find(text) else {
        panic!("{text:?} is not drawn:\n{}", h.text());
    };
    h.click(column + 1, row);
}

fn click_row(h: &mut Harness, label_key: &str) {
    let label = t(label_key).into_owned();
    click_text(h, &format!("{label} ."));
}

#[test]
fn o_opens_the_dialog_on_sound_and_esc_closes() {
    let mut h = game();
    open(&mut h);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    let text = h.text();
    assert!(text.contains("Quick options"), "{text}");
    assert!(text.contains(&*t("board.options.note")), "{text}");
    assert!(text.contains(&*t("settings.row.master")), "{text}");
    assert!(text.contains(&*t("settings.row.game_music")), "{text}");
    assert!(text.contains(&*t("settings.row.effects")), "{text}");
    for aid in Aid::ALL {
        assert!(text.contains(&t(aid.label_key()).into_owned()), "{aid:?}");
    }
    assert!(!text.contains("Save as default"));
    assert!(text.contains("Esc: Close"));
    focus(&mut h, AID_START);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Esc);
    assert!(!is_open(&h));
    assert_eq!(h.app.settings().aura, AuraMode::FocusOnly);
}

#[test]
fn a_failed_settings_save_inside_quick_options_keeps_them_open_and_alerts_after() {
    let mut h = game();
    open(&mut h);
    h.storage.borrow_mut().failing = true;
    focus(&mut h, AID_START);
    h.press(KeyCode::Enter);
    assert!(is_open(&h), "{}", h.text());
    h.press(KeyCode::Esc);
    assert!(
        matches!(
            h.app.modal(),
            Some(Modal::Text(TextDialog::Alert {
                message: "common.error.storage"
            }))
        ),
        "{}",
        h.text()
    );
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none(), "{}", h.text());
}

#[test]
fn o_again_closes_the_dialog_like_the_guide_and_moves_keys() {
    let mut h = game();
    open(&mut h);
    h.type_char('o');
    assert!(!is_open(&h));
}

#[test]
fn the_footer_button_opens_the_dialog() {
    let mut h = game_with(Settings::default(), TRUE_COLOR, (100, 30));
    assert!(h.text().contains("o: options"));
    click_text(&mut h, "o: options");
    assert!(is_open(&h));
}

#[test]
fn every_row_switches_by_keyboard_and_saves_to_settings_and_storage() {
    let mut h = game();
    open(&mut h);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.audio.enabled)
    );
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.enabled);

    focus(&mut h, GAME_MUSIC);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.game_music.enabled);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.audio.game_music.enabled)
    );
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.game_music.enabled);

    h.press(KeyCode::Down);
    assert_eq!(dialog_focus(&h), Some(EFFECTS));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.effects.enabled);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.audio.effects.enabled)
    );
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.effects.enabled);
    h.press(KeyCode::Esc);

    for (offset, aid) in Aid::ALL.into_iter().enumerate() {
        let mut h = game();
        open(&mut h);
        focus(&mut h, AID_START + offset);
        h.press(KeyCode::Enter);
        assert!(is_open(&h), "{aid:?}");
        assert_eq!(h.app.settings().aids(), aid.toggled(&defaults()), "{aid:?}");
        assert_eq!(
            h.storage.borrow().settings.as_ref().map(Settings::aids),
            Some(aid.toggled(&defaults())),
            "{aid:?} saved"
        );
        h.press(KeyCode::Left);
        assert_eq!(h.app.settings().aids(), defaults(), "{aid:?} switches back");
    }
}

#[test]
fn every_row_switches_by_mouse_and_saves_to_settings_and_storage() {
    let mut h = game();
    open(&mut h);
    click_row(&mut h, "settings.row.master");
    assert!(!h.app.settings().audio.enabled);
    click_row(&mut h, "settings.row.master");
    assert!(h.app.settings().audio.enabled);
    click_row(&mut h, "settings.row.game_music");
    assert!(!h.app.settings().audio.game_music.enabled);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.audio.game_music.enabled)
    );
    click_row(&mut h, "settings.row.effects");
    assert!(!h.app.settings().audio.effects.enabled);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.audio.effects.enabled)
    );
    h.press(KeyCode::Esc);

    for aid in Aid::ALL {
        let mut h = game();
        open(&mut h);
        click_row(&mut h, aid.label_key());
        assert_eq!(h.app.settings().aids(), aid.toggled(&defaults()), "{aid:?}");
        assert_eq!(
            h.storage.borrow().settings.as_ref().map(Settings::aids),
            Some(aid.toggled(&defaults())),
            "{aid:?} saved"
        );
        assert!(is_open(&h));
    }
}

#[test]
fn tab_walks_the_rows_then_the_buttons_and_wraps_both_ways() {
    let mut h = game();
    open(&mut h);
    for expected in 1..=CLOSE {
        h.press(KeyCode::Tab);
        assert_eq!(dialog_focus(&h), Some(expected));
    }
    h.press(KeyCode::Tab);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    h.press(KeyCode::BackTab);
    assert_eq!(dialog_focus(&h), Some(CLOSE));
    h.press(KeyCode::BackTab);
    assert_eq!(dialog_focus(&h), Some(CLOSE - 1));
}

#[test]
fn left_and_right_on_the_last_button_stop_at_the_end_and_step_back() {
    let mut h = game();
    open(&mut h);
    h.press(KeyCode::Up);
    assert_eq!(dialog_focus(&h), Some(CLOSE));
    h.press(KeyCode::Right);
    assert_eq!(dialog_focus(&h), Some(CLOSE));
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(CLOSE - 1));
    assert_eq!(h.app.settings().aids(), defaults());
}

#[test]
fn the_close_button_and_the_back_key_close_the_dialog() {
    let mut h = game();
    open(&mut h);
    h.press(KeyCode::Up);
    assert_eq!(dialog_focus(&h), Some(CLOSE));
    h.press(KeyCode::Enter);
    assert!(!is_open(&h));
    open(&mut h);
    click_text(&mut h, "Esc: Close");
    assert!(!is_open(&h));
}

#[test]
fn the_focused_row_is_marked_without_color_and_explained() {
    let mut h = game();
    open(&mut h);
    let lines = h.lines();
    let sound = lines.iter().find(|line| line.contains("Maximum volume ."));
    assert!(sound.is_some_and(|line| line.contains('►')), "{lines:?}");
    assert!(h.text().contains(&t("board.options.sound_desc")[..20]));

    h.press(KeyCode::Down);
    assert!(h.text().contains(&t("board.options.music_desc")[..20]));

    h.press(KeyCode::Down);
    assert!(h.text().contains(&t("board.options.effects_desc")[..20]));

    h.press(KeyCode::Down);
    let lines = h.lines();
    let marked: Vec<&String> = lines.iter().filter(|line| line.contains("► ")).collect();
    assert!(
        marked.iter().any(|line| line.contains("Glow around")),
        "{marked:?}"
    );
    assert!(h.text().contains(&t(Aid::Aura.description_key())[..20]));
}

#[test]
fn the_guide_and_the_moves_panel_follow_the_dialog_at_once() {
    let mut h = game();
    assert!(h.text().contains("Guide (g: hide)"));
    assert!(h.text().contains("Possible moves (v: hide)"));
    open(&mut h);
    focus(&mut h, AID_START + 2);
    h.press(KeyCode::Enter);
    assert!(!h.text().contains("Guide (g: hide)"), "{}", h.text());
    assert!(h.text().contains("Possible moves (v: hide)"));
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(!h.text().contains("Possible moves (v: hide)"));
    h.press(KeyCode::Esc);
    assert!(!h.app.settings().guide_panel && !h.app.settings().moves_panel);
}

#[test]
fn target_marks_off_leave_a_carried_run_without_target_marks_at_once() {
    let mut h = game();
    let Some((from, _, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer")
    };
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    assert!(!board(&h).marks().targets.is_empty());
    assert!(!painted(&mut h, "·", Token::Target).is_empty());
    open(&mut h);
    focus(&mut h, AID_START + 1);
    h.press(KeyCode::Enter);
    h.lines();
    assert!(board(&h).marks().targets.is_empty());
    assert!(painted(&mut h, "·", Token::Target).is_empty());
    assert!(board(&h).marks().selected.is_some());
    h.press(KeyCode::Enter);
    h.lines();
    assert!(!board(&h).marks().targets.is_empty());
}

#[test]
fn the_focus_only_aura_drops_the_carry_halo_at_once() {
    let mut h = game();
    let Some((from, _, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer")
    };
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    assert!(!painted(&mut h, "▓", Token::AuraCarry).is_empty());
    open(&mut h);
    focus(&mut h, AID_START);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().aura, AuraMode::FocusOnly);
    h.press(KeyCode::Esc);
    assert!(painted(&mut h, "▓", Token::AuraCarry).is_empty());
    assert!(!painted(&mut h, "░", Token::AuraFocus).is_empty());
}

#[test]
fn auto_finish_off_in_the_dialog_leaves_the_forced_win_to_the_player() {
    let (mut h, base, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, true);
    open(&mut h);
    focus(&mut h, AID_START + 4);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().auto_finish);
    h.press(KeyCode::Esc);
    h.advance(10);
    assert_eq!(moves_made(&h), base);
    assert!(!is_won(&h));
}

#[test]
fn auto_finish_on_in_the_dialog_plays_the_win_out() {
    let (mut h, base, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    assert!(!h.app.settings().auto_finish);
    open(&mut h);
    focus(&mut h, AID_START + 4);
    h.press(KeyCode::Enter);
    assert!(h.app.settings().auto_finish);
    h.press(KeyCode::Esc);
    for _ in 0..40 {
        h.advance(1);
    }
    assert!(moves_made(&h) > base || is_won(&h));
}

#[test]
fn g_and_v_save_immediately_and_survive_a_restart() {
    let mut h = game();
    h.type_char('g');
    h.type_char('v');
    assert!(!h.app.settings().guide_panel);
    assert!(!h.app.settings().moves_panel);
    let stored = h.storage.borrow().settings.clone().expect("saved settings");
    assert!(!stored.guide_panel && !stored.moves_panel);

    let storage = std::rc::Rc::new(std::cell::RefCell::new(MemoryStorage {
        settings: Some(stored),
        saved: crate::storage::memory::SavedDeals::with_games(
            h.storage.borrow().saved.latest().cloned(),
        ),
        ..MemoryStorage::default()
    }));
    let clipboard = std::rc::Rc::new(std::cell::RefCell::new(ClipboardLog::default()));
    let audio = std::rc::Rc::new(std::cell::RefCell::new(AudioLog::default()));
    let mut restarted = App::new(
        Deps {
            storage: Box::new(SharedStorage(std::rc::Rc::clone(&storage))),
            audio: Box::new(RecordingAudio(audio)),
            clipboard: Box::new(RecordingClipboard(clipboard)),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
            seeds: Box::new(|| 5),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed: 0,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: sound_styles(),
            user_theme: UserTheme::Missing,
            solver: Box::new(StubSolver(std::rc::Rc::new(std::cell::RefCell::new(
                StubState::default(),
            )))),
            display: DisplayDeps::none(),
            version: TEST_VERSION,
            zone: Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        crate::clock::Instant::now(),
    );
    restarted.apply(Effect::Resume);
    assert!(!restarted.settings().guide_panel);
    assert!(!restarted.settings().moves_panel);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(WIDE.0, WIDE.1))
        .unwrap_or_else(|never| match never {});
    term.draw(|frame| restarted.draw(frame))
        .unwrap_or_else(|never| match never {});
    let buf = term.backend().buffer();
    let text: String = (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!text.contains("Guide (g: hide)"), "{text}");
    assert!(!text.contains("Possible moves (v: hide)"), "{text}");
}

#[test]
fn changing_an_aid_in_settings_reaches_the_same_game_when_resumed() {
    let mut h = game();
    assert!(h.text().contains("Guide (g: hide)"));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);

    let (col, row) = h.find(&t("common.menu.settings")).expect("settings item");
    h.click(col, row);
    assert_eq!(h.app.screen(), Screen::Settings);
    h.open_settings_tab("gameplay");
    h.press(KeyCode::Up);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().guide_panel);

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    click_text(&mut h, &t("menu.resume"));
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(!h.text().contains("Guide (g: hide)"), "{}", h.text());
}

#[test]
fn changing_a_setting_on_the_board_preserves_selection_focus_hint_and_timer() {
    let mut h = game();
    let Some((from, _, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer")
    };
    h.type_char('h');
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    h.advance(15);
    assert!(board(&h).carrying());
    let before_cursor = cursor(&h);
    let before_marks = board(&h).marks();
    assert!(!before_marks.hints.is_empty());

    h.type_char('g');
    h.type_char('v');
    open(&mut h);
    focus(&mut h, AID_START);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Esc);

    assert!(board(&h).carrying());
    assert_eq!(cursor(&h), before_cursor);
    assert_eq!(board(&h).marks().hints, before_marks.hints);
    assert_eq!(board(&h).elapsed(h.now).as_secs(), 15);
    assert!(h.text().contains("Time 0:15"), "{}", h.text());
}

#[test]
fn the_dialog_renders_in_both_locales_and_glyph_sets_at_100_by_30() {
    for (locale, title) in [
        (Locale::EnUs, "Quick options"),
        (Locale::PlPl, "Szybkie opcje"),
    ] {
        for caps in [TRUE_COLOR, PLAIN] {
            let settings = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            let mut h = game_with(settings, caps, (100, 30));
            open(&mut h);
            let text = h.text();
            assert!(text.contains(title), "{locale:?}: {text}");
            for aid in Aid::ALL {
                assert!(text.contains(&t(aid.label_key()).into_owned()), "{aid:?}");
            }
            if !caps.unicode && locale == Locale::EnUs {
                assert!(text.is_ascii(), "{locale:?} ASCII");
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_panel_row_names_the_columns_it_needs_on_a_narrow_screen() {
    let mut h = game_with(Settings::default(), TRUE_COLOR, (100, 30));
    open(&mut h);
    let text = h.text();
    assert!(text.contains("On (needs 130 columns, now 100)"), "{text}");
}
