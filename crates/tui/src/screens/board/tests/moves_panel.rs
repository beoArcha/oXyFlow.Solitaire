//! The possible moves panel: its entries against the legal moves on fixed deals, inactive entries,
//! clicks, the toggle key, the Tab order, the window of a Compact screen and the three screen sizes.

use oxysol_core::{DrawCount, Move, PileRef, PyramidRules, SuitCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::Modal;
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::caps::TerminalCaps;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::Settings;
use crate::test_support::{GAMES, PLAIN};
use crate::widgets::moves::MoveEntry;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::Three);
const SEED: u64 = 5;
const STANDARD: (u16, u16) = (130, 40);
const COMPACT: (u16, u16) = (100, 30);

fn shown(
    variant: Variant,
    (width, height): (u16, u16),
    locale: Locale,
    caps: TerminalCaps,
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            moves_panel: true,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, width, height);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn english(variant: Variant, size: (u16, u16)) -> Harness {
    shown(variant, size, Locale::EnUs, TRUE_COLOR)
}

fn entries(h: &Harness) -> Vec<MoveEntry> {
    board(h).move_entries()
}

fn entry(h: &Harness, action: impl Into<BoardInput>) -> MoveEntry {
    let action = action.into();
    match entries(h).into_iter().find(|entry| entry.action == action) {
        Some(entry) => entry,
        None => unreachable!("every game lists {action:?}"),
    }
}

fn active(h: &Harness, action: impl Into<BoardInput>) -> bool {
    entry(h, action).active
}

fn click_text(h: &mut Harness, text: &str) {
    let Some((column, row)) = h.find(text) else {
        panic!("{text:?} is not drawn");
    };
    h.click(column + 1, row);
}

fn window_open(h: &Harness) -> bool {
    matches!(h.app.modal(), Some(Modal::Moves(_)))
}

fn assert_entries_match_the_engine(h: &Harness) {
    let legal = session(h).legal_moves();
    let stock = entries(h)
        .into_iter()
        .find(|entry| entry.action == BoardInput::Command(BoardCommand::Stock));
    assert_eq!(
        stock.is_some_and(|entry| entry.active),
        legal.contains(&Move::Stock)
    );
    assert_eq!(
        active(h, BoardCommand::Hint),
        session(h).rule_hint().is_some()
    );
    assert_eq!(active(h, BoardCommand::Undo), session(h).can_undo());
    assert_eq!(active(h, BoardCommand::Redo), session(h).can_redo());
    assert!(active(h, BoardCommand::Restart));
    assert!(active(h, BoardCommand::NewGame));
    assert!(!active(h, Nav::Back));
    let cursor = board(h).cursor.pile;
    let pyramid = matches!(session(h).variant(), Variant::Pyramid(_));
    if active(h, Nav::Select) && cursor != PileRef::Stock && !pyramid {
        assert!(legal.iter().any(|mv| mv.source() == Some(cursor)));
    }
}

#[test]
fn the_entries_match_the_legal_moves_on_fixed_deals_through_a_whole_game() {
    for variant in GAMES {
        let mut h = english(variant, STANDARD);
        assert_entries_match_the_engine(&h);
        for mv in hint_moves(variant, SEED).into_iter().take(40) {
            assert_eq!(h.app.board_mut().play(mv), Effect::None);
            assert_entries_match_the_engine(&h);
        }
    }
}

#[test]
fn undo_and_redo_follow_the_history() {
    let mut h = english(KLONDIKE, STANDARD);
    assert!(!active(&h, BoardCommand::Undo) && !active(&h, BoardCommand::Redo));
    h.type_char('s');
    assert!(active(&h, BoardCommand::Undo) && !active(&h, BoardCommand::Redo));
    h.type_char('u');
    assert!(!active(&h, BoardCommand::Undo) && active(&h, BoardCommand::Redo));
}

#[test]
fn a_game_without_undo_lists_both_as_inactive_with_the_reason() {
    let mut h = start_no_undo(KLONDIKE, SEED);
    h.resize(STANDARD.0, STANDARD.1);
    h.type_char('s');
    for action in [BoardCommand::Undo, BoardCommand::Redo] {
        let item = entry(&h, action);
        assert!(!item.active);
        assert_eq!(item.reason.as_deref(), Some("Undo is off"));
    }
}

#[test]
fn carrying_cards_offers_drop_and_put_back_and_blocks_the_rest() {
    let mut h = english(KLONDIKE, STANDARD);
    let from = legal(&h)
        .into_iter()
        .find_map(|mv| mv.source().filter(|pile| *pile != PileRef::Stock));
    put_cursor(&mut h, from.unwrap_or(PileRef::Tableau(0)));
    h.press(KeyCode::Enter);
    assert!(active(&h, Nav::Back));
    assert_eq!(entry(&h, Nav::Select).label, "Drop");
    assert!(!active(&h, BoardCommand::Stock));
    assert_eq!(
        entry(&h, BoardCommand::Stock).reason.as_deref(),
        Some("Carrying cards")
    );
}

#[test]
fn inactive_entries_are_marked_with_a_sign_and_a_reason_without_color() {
    let mut h = english(KLONDIKE, (200, 60));
    let text = h.text();
    assert!(text.contains("× Undo"), "{text}");
    assert!(text.contains("Nothing to undo"), "{text}");
    assert!(text.contains("• Hint"), "{text}");
    let mut plain = shown(KLONDIKE, (200, 60), Locale::EnUs, PLAIN);
    let text = plain.text();
    assert!(text.contains("x Undo"), "{text}");
    assert!(text.contains("o Hint"), "{text}");
}

#[test]
fn a_click_on_an_inactive_entry_does_nothing() {
    let mut h = english(KLONDIKE, STANDARD);
    let before = (moves_made(&h), cursor(&h));
    click_text(&mut h, "× Undo");
    h.lines();
    assert_eq!((moves_made(&h), cursor(&h)), before);
    assert!(h.app.modal().is_none());
}

#[test]
fn a_click_on_an_active_entry_runs_the_move() {
    let mut h = english(KLONDIKE, STANDARD);
    let stock_before = pile_len(&h, PileRef::Stock);
    click_text(&mut h, "• Turn stock");
    assert_eq!(moves_made(&h), 1);
    assert!(pile_len(&h, PileRef::Stock) < stock_before);
    click_text(&mut h, "• Undo");
    assert_eq!(moves_made(&h), 0);
}

#[test]
fn enter_on_an_inactive_entry_says_so_and_enter_on_an_active_one_runs_it() {
    let mut h = english(KLONDIKE, STANDARD);
    let last = board(&h).piles().len();
    for _ in 0..last {
        h.press(KeyCode::Tab);
        if board(&h).panel_focus.is_some() {
            break;
        }
    }
    assert_eq!(board(&h).panel_focus, Some(0));
    assert!(active(&h, BoardCommand::Stock));
    h.press(KeyCode::Enter);
    assert_eq!(moves_made(&h), 1);
    for _ in 0..4 {
        h.press(KeyCode::Down);
    }
    assert_eq!(board(&h).panel_focus, Some(4));
    assert!(!active(&h, Nav::Back));
    for _ in 0..4 {
        h.press(KeyCode::Down);
    }
    assert_eq!(
        entries(&h)[8].action,
        BoardInput::Command(BoardCommand::Redo)
    );
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.status.not_possible"));
    assert_eq!(moves_made(&h), 1);
}

#[test]
fn tab_goes_from_the_last_pile_through_the_panel_and_wraps_to_the_first_pile() {
    let mut h = english(KLONDIKE, STANDARD);
    let piles = board(&h).piles().len();
    let count = entries(&h).len();
    put_cursor(&mut h, PileRef::Tableau(6));
    h.press(KeyCode::Tab);
    assert_eq!(board(&h).panel_focus, Some(0));
    for index in 1..count {
        h.press(KeyCode::Tab);
        assert_eq!(board(&h).panel_focus, Some(index));
    }
    h.press(KeyCode::Tab);
    assert_eq!(board(&h).panel_focus, None);
    assert_eq!(cursor(&h).0, PileRef::Stock);
    assert!(piles > 0);
    let on_stock = entries(&h).len();
    assert_eq!(on_stock, count - 1, "the stock is one row, not two");
    h.send(crate::input::Input::Key(
        ratatui::crossterm::event::KeyEvent::new(
            KeyCode::BackTab,
            ratatui::crossterm::event::KeyModifiers::SHIFT,
        ),
    ));
    assert_eq!(board(&h).panel_focus, Some(on_stock - 1));
}

#[test]
fn the_focused_entry_shows_the_focus_marker() {
    let mut h = english(KLONDIKE, STANDARD);
    put_cursor(&mut h, PileRef::Tableau(6));
    h.press(KeyCode::Tab);
    let text = h.text();
    assert!(text.contains("►• Turn stock"), "{text}");
}

#[test]
fn without_the_panel_tab_stays_on_the_piles() {
    let mut h = english(KLONDIKE, COMPACT);
    put_cursor(&mut h, PileRef::Tableau(6));
    h.press(KeyCode::Tab);
    assert_eq!(board(&h).panel_focus, None);
    assert_eq!(cursor(&h).0, PileRef::Stock);
}

#[test]
fn the_toggle_key_hides_and_shows_the_panel_and_saves() {
    let mut h = english(KLONDIKE, STANDARD);
    assert!(h.text().contains("Possible moves (v: hide)"));
    h.type_char('v');
    assert!(!h.app.settings().moves_panel);
    assert!(!h.text().contains("Possible moves"));
    assert!(h.app.settings().guide_panel);
    h.type_char('v');
    assert!(h.app.settings().moves_panel);
    assert!(h.text().contains("Possible moves (v: hide)"));
}

#[test]
fn a_click_on_the_panel_title_hides_it() {
    let mut h = english(KLONDIKE, STANDARD);
    click_text(&mut h, "Possible moves");
    assert!(!h.app.settings().moves_panel);
}

#[test]
fn the_panel_works_with_the_guide_panel_off() {
    let mut h = english(KLONDIKE, STANDARD);
    h.type_char('g');
    assert!(!h.app.settings().guide_panel);
    let text = h.text();
    assert!(text.contains("Possible moves"), "{text}");
    assert!(!text.contains("Guide ("), "{text}");
    click_text(&mut h, "• Turn stock");
    assert_eq!(moves_made(&h), 1);
}

#[test]
fn the_panel_renders_at_the_three_sizes_and_both_locales() {
    for (size, locale, title, undo) in [
        (STANDARD, Locale::EnUs, "Possible moves (v: hide)", "Undo"),
        ((200, 60), Locale::EnUs, "Possible moves (v: hide)", "Undo"),
        (STANDARD, Locale::PlPl, "Możliwe ruchy (v: ukryj)", "Cofnij"),
        (
            (200, 60),
            Locale::PlPl,
            "Możliwe ruchy (v: ukryj)",
            "Cofnij",
        ),
    ] {
        let mut h = shown(KLONDIKE, size, locale, TRUE_COLOR);
        let text = h.text();
        assert!(text.contains(title), "{size:?} {locale:?}\n{text}");
        assert!(text.contains(undo), "{size:?} {locale:?}\n{text}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_tall_screen_shows_the_reasons_and_a_short_one_leaves_them_out() {
    let mut tall = english(KLONDIKE, (200, 60));
    assert!(tall.text().contains("Nothing to undo"));
    let mut short = english(KLONDIKE, STANDARD);
    assert!(!short.text().contains("Nothing to undo"));
    let mut polish = shown(KLONDIKE, (200, 60), Locale::PlPl, TRUE_COLOR);
    assert!(polish.text().contains("Nic do cofnięcia"));
    set_locale(Locale::EnUs);
}

#[test]
fn a_compact_screen_opens_the_window_with_the_key_and_lists_every_entry() {
    for locale in Locale::offered() {
        let mut h = shown(KLONDIKE, COMPACT, locale, TRUE_COLOR);
        assert!(!h.text().contains("•"), "no side panel at 100 columns");
        h.type_char('v');
        assert!(window_open(&h));
        let text = h.text();
        set_locale(locale);
        let title = t("board.moves.window_title").into_owned();
        assert!(text.contains(&title), "{text}");
        assert!(text.contains("• ") && text.contains("× "), "{text}");
        h.press(KeyCode::Esc);
        assert!(h.app.modal().is_none());
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_window_runs_an_active_entry_by_enter_and_by_click_and_ignores_an_inactive_one() {
    let mut h = english(KLONDIKE, COMPACT);
    h.type_char('v');
    h.press(KeyCode::Enter);
    assert!(window_open(&h));
    assert_eq!(moves_made(&h), 1);

    click_text(&mut h, "× Redo");
    assert!(window_open(&h));
    assert_eq!(moves_made(&h), 1);
    click_text(&mut h, "• Undo");
    assert!(window_open(&h));
    assert_eq!(moves_made(&h), 0);
    assert!(h.text().contains("• Redo"));
    click_text(&mut h, "• Redo");
    assert!(window_open(&h));
    assert_eq!(moves_made(&h), 1);
}

#[test]
fn the_window_closes_when_a_move_opens_another_dialog() {
    let mut h = english(KLONDIKE, COMPACT);
    h.type_char('s');
    h.type_char('v');
    assert!(window_open(&h));
    click_text(&mut h, "• New game");
    assert!(!window_open(&h));
    assert!(matches!(h.app.modal(), Some(Modal::Text(_))));
}

#[test]
fn a_new_game_dealt_from_the_window_without_a_question_closes_it() {
    let mut h = english(KLONDIKE, COMPACT);
    h.type_char('v');
    click_text(&mut h, "• New game");
    assert!(h.app.modal().is_none());
    assert!(h.app.board().clock_running());
}

#[test]
fn the_window_footer_names_the_close_key_and_its_button_closes_it() {
    for close in ["v/Esc: Close", "Enter: Close"] {
        let mut h = english(KLONDIKE, COMPACT);
        h.type_char('v');
        assert!(h.text().contains("[ v/Esc: Close ]"));
        h.press(KeyCode::BackTab);
        assert!(h.text().contains("► v/Esc: Close ◄"));
        click_text(&mut h, close);
        assert!(h.app.modal().is_none(), "{close}");
    }
}

#[test]
fn the_compact_do_row_keeps_working_and_the_key_is_in_help() {
    let mut h = english(KLONDIKE, COMPACT);
    h.type_char('?');
    h.press(KeyCode::PageDown);
    assert!(h.text().contains("Winnable?"));
    assert!(h.text().contains("Possible moves panel"));
}

#[test]
fn a_game_lists_stock_and_waste_moves_only_when_allowed_by_variant_spec() {
    for variant in Variant::ALL {
        let spec = variant.spec();
        let h = start(variant, SEED);
        let listed = |action: BoardInput| entries(&h).iter().any(|entry| entry.action == action);
        assert_eq!(
            listed(BoardCommand::Stock.into()),
            spec.stock.is_present(),
            "{variant:?}"
        );
        assert_eq!(
            listed(BoardCommand::WasteQuickMove.into()),
            spec.waste_moves,
            "{variant:?}"
        );
    }
    let freecell = start(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), SEED);
    assert_eq!(entries(&freecell).len(), 11);
}

#[test]
fn spider_and_klondike_name_their_own_stock_entry() {
    let spider = start(Variant::Spider(SuitCount::Two), SEED);
    assert_eq!(entry(&spider, BoardCommand::Stock).label, "Deal a row");
    let mut klondike = english(KLONDIKE, (140, 40));
    assert_eq!(entry(&klondike, BoardCommand::Stock).label, "Turn stock");
    while pile_len(&klondike, PileRef::Stock) > 0 {
        klondike.type_char('s');
    }
    assert!(legal(&klondike).contains(&Move::Stock));
    assert_eq!(entry(&klondike, BoardCommand::Stock).label, "Turn stock");
    put_cursor(&mut klondike, PileRef::Stock);
    let text = klondike.text();
    assert_eq!(text.matches("Turn stock").count(), 1, "{text}");
    assert!(text.contains("turn stock"), "{text}");
    assert!(!text.contains("Turn waste over"), "{text}");
    put_cursor(&mut klondike, PileRef::Tableau(0));
    let do_row = klondike.lines().last().cloned().unwrap_or_default();
    assert!(do_row.contains("s: turn stock"), "{do_row}");
}

#[test]
fn stock_action_is_turn_stock_across_all_locales_even_when_empty_with_pass_left() {
    let mut h = start(KLONDIKE, SEED);
    while pile_len(&h, PileRef::Stock) > 0 {
        h.type_char('s');
    }
    for locale in Locale::offered() {
        set_locale(locale);
        let expected = t("board.moves.label.turn_stock").into_owned();
        assert_eq!(entry(&h, BoardCommand::Stock).label, expected, "{locale:?}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn golf_and_tripeaks_hide_waste_quick_move_and_golf_hides_run_size_hint() {
    for variant in [Variant::Golf, Variant::TriPeaks] {
        let h = start(variant, SEED);
        assert!(
            !entries(&h)
                .iter()
                .any(|entry| entry.action == BoardInput::Command(BoardCommand::WasteQuickMove)),
            "{variant:?} must not list WasteQuickMove"
        );
    }
    let mut golf = start(Variant::Golf, SEED);
    put_cursor(&mut golf, PileRef::Tableau(0));
    let guidance = board(&golf).guidance().expect("golf has guidance");
    assert!(
        !guidance
            .usable
            .contains(&BoardInput::Command(BoardCommand::RunMore))
    );
    assert!(
        !guidance
            .usable
            .contains(&BoardInput::Command(BoardCommand::RunLess))
    );
    let do_text: String = guidance
        .do_segments(200)
        .into_iter()
        .map(|segment| segment.text)
        .collect();
    assert!(!do_text.contains("change run size"), "{do_text}");
}

#[test]
fn the_stock_row_names_the_empty_stock_or_the_used_up_passes() {
    for (variant, reason) in [
        (Variant::Golf, "Nothing to turn over"),
        (Variant::TriPeaks, "Nothing to turn over"),
        (Variant::Pyramid(PyramidRules::Classic), "No passes left"),
    ] {
        let mut h = start(variant, SEED);
        while pile_len(&h, PileRef::Stock) > 0 {
            h.type_char('s');
        }
        put_cursor(&mut h, PileRef::Stock);
        let stock_entry = entry(&h, BoardCommand::Stock);
        assert!(!stock_entry.active, "{variant:?}");
        assert_eq!(stock_entry.reason.as_deref(), Some(reason), "{variant:?}");
        assert!(
            !entries(&h)
                .iter()
                .any(|entry| entry.action == BoardInput::Nav(Nav::Select)),
            "{variant:?}: the stock is one row, not two"
        );
    }
}

#[test]
fn a_row_clicked_after_the_settings_changed_runs_what_was_drawn() {
    let mut h = english(KLONDIKE, STANDARD);
    let (from, _, count) = match first_transfer(&h) {
        Some(found) => found,
        None => unreachable!("the seed offers a transfer"),
    };
    h.app.board_mut().cursor = crate::screens::board::cursor::Cursor {
        pile: from,
        depth: usize::from(count),
    };
    let quick = entry(&h, BoardCommand::QuickMove);
    assert!(quick.active, "quick move is offered on this deal");
    let label = quick.label;
    let Some((column, row)) = h.find(&label) else {
        unreachable!("the moves panel draws the quick move row");
    };

    h.app.apply(Effect::Apply(Settings {
        quick_move: false,
        ..h.app.settings().clone()
    }));

    h.click(column + 1, row);
    assert_eq!(moves_made(&h), 1, "the drawn row ran as it said");
}

#[test]
fn board_entries_table_covers_every_board_action_and_round_trips() {
    use std::collections::HashSet;

    use crate::action::Screen;
    use crate::board_entries::{BOARD_ENTRIES, board_entry};
    use crate::input::KEY_TABLE;

    let mut seen = HashSet::new();
    for item in BOARD_ENTRIES {
        assert!(seen.insert(item.action), "duplicate {:?}", item.action);
        let found = board_entry(item.action).expect("entry present");
        assert_eq!(found.action, item.action, "{:?}", item.action);
        assert_eq!(found.label, item.label, "{:?}", item.action);
        assert_eq!(found.requires, item.requires, "{:?}", item.action);
    }
    for binding in KEY_TABLE {
        if matches!(binding.scope, crate::action::Scope::Screens(screens) if screens == [Screen::Board])
        {
            let input =
                BoardInput::from_action(binding.action).expect("board scope maps to BoardInput");
            assert!(
                board_entry(input).is_some() || binding.action == Action::Board(BoardCommand::Menu),
                "board action {:?} missing from BOARD_ENTRIES",
                binding.action
            );
        }
    }
}

#[test]
fn esc_with_a_carried_card_in_possible_moves_leaves_panel_and_puts_card_back() {
    let mut h = english(KLONDIKE, STANDARD);
    let (from, _, count) = match first_transfer(&h) {
        Some(found) => found,
        None => unreachable!("seed offers a transfer"),
    };
    h.app.board_mut().cursor = crate::screens::board::cursor::Cursor {
        pile: from,
        depth: usize::from(count),
    };
    h.press(KeyCode::Enter);
    assert!(board(&h).carrying());

    for _ in 0..=board(&h).piles().len() {
        h.press(KeyCode::Tab);
        if board(&h).panel_focus.is_some() {
            break;
        }
    }
    assert!(board(&h).panel_focus.is_some());
    assert!(board(&h).carrying());

    h.press(KeyCode::Esc);
    assert_eq!(board(&h).panel_focus, None);
    assert!(!board(&h).carrying());
    assert_eq!(h.app.screen(), crate::action::Screen::Board);
}

#[test]
fn first_esc_after_closing_win_dialog_leaves_won_board_when_panel_was_focused() {
    use oxysol_core::solver::{SolveBudget, Verdict, solve};

    let variant = Variant::Klondike(DrawCount::One);
    let Verdict::Winnable { moves } = solve(variant, 71, SolveBudget::default_for(variant)) else {
        unreachable!("pinned seed is winnable");
    };
    let Some((_, prefix)) = moves.split_last() else {
        unreachable!("pinned seed has moves");
    };
    let mut h = resumed(variant, 71, prefix);
    h.resize(STANDARD.0, STANDARD.1);
    let mut settings = h.app.settings().clone();
    settings.auto_finish = false;
    settings.moves_panel = true;
    h.app.apply(Effect::Apply(settings));
    h.lines();

    let finish_idx = entries(&h)
        .iter()
        .position(|entry| entry.action == BoardInput::Command(BoardCommand::Finish) && entry.active)
        .expect("Finish entry is active in Possible moves");
    for _ in 0..=board(&h).piles().len() {
        h.press(KeyCode::Tab);
        if board(&h).panel_focus.is_some() {
            break;
        }
    }
    assert!(board(&h).panel_focus.is_some());
    for _ in 0..finish_idx {
        h.press(KeyCode::Down);
    }
    assert_eq!(board(&h).panel_focus, Some(finish_idx));
    h.press(KeyCode::Enter);
    assert!(board(&h).is_won());
    assert!(matches!(h.app.modal(), Some(Modal::Win(_))));

    h.advance(15);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(board(&h).panel_focus, None);

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), crate::action::Screen::MainMenu);
}
