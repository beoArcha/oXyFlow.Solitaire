//! Board tests for Monte Carlo: 5x5 grid layout, card sizes, neighbour marks without color,
//! arrow navigation over gaps, closing gaps by key and button, quick move, drag, hints, undo,
//! guide and possible moves panels, winnable check off, and win / no-moves endings.

use oxysol_core::{MonteCarloRules, Move, PileRef, Session, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::mouse::pile_cell;
use super::*;
use crate::Modal;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::{CardSize, InterfaceSize, Room, compute_for_scale};
use crate::screens::board::close_gaps_slot;
use crate::screens::board::cursor::focusable;
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR};
use crate::text::columns_of;
use crate::widgets::overlay::TextDialog;

const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);
const SEED: u64 = 1;

fn wide(seed: u64) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            guide_panel: true,
            moves_panel: true,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Start {
        variant: MONTE_CARLO,
        seed: Some(seed),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn compact(seed: u64, ascii: bool) -> Harness {
    let caps = if ascii { PLAIN } else { TRUE_COLOR };
    let storage = MemoryStorage {
        settings: Some(Settings::for_caps(&caps)),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, 100, 30);
    h.app.apply(Effect::Start {
        variant: MONTE_CARLO,
        seed: Some(seed),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn first_pair(h: &Harness) -> (PileRef, PileRef) {
    legal(h)
        .into_iter()
        .find_map(|mv| match mv {
            Move::Remove {
                first,
                second: Some(second),
            } => Some((first, second)),
            _ => None,
        })
        .expect("deal has at least one adjacent pair")
}

fn deal_with_pair() -> Harness {
    (0..50)
        .find_map(|seed| {
            let h = start(MONTE_CARLO, seed);
            legal(&h)
                .iter()
                .any(|mv| {
                    matches!(
                        mv,
                        Move::Remove {
                            second: Some(_),
                            ..
                        }
                    )
                })
                .then_some(h)
        })
        .expect("some seed deals an adjacent pair")
}

fn click_pile(h: &mut Harness, pile: PileRef) {
    let (column, row) = pile_cell(h, pile).expect("pile is drawn");
    h.click(column, row);
}

fn click_close_button(h: &mut Harness) {
    let rect = placed(h).redeal.expect("close-gaps button placed");
    h.click(rect.x + rect.width / 2, rect.y + rect.height / 2);
}

#[test]
fn grid_layout_places_five_by_five_cards_stock_removed_and_close_button_across_sizes() {
    let piles = oxysol_core::deal(MONTE_CARLO, SEED).piles();
    let board = crate::game_ui::family_ui(MONTE_CARLO.family()).board;
    for (size, expected_card) in [
        ((100, 30), CardSize::new(7, 5)),
        ((160, 50), CardSize::new(9, 7)),
        ((200, 60), CardSize::new(11, 9)),
        ((200, 66), CardSize::new(13, 11)),
    ] {
        let chrome = crate::layout::chrome_panels_for(
            Rect::new(0, 0, size.0, size.1),
            true,
            false,
            false,
            InterfaceSize::M,
        );
        let geom = compute_for_scale(
            board,
            MONTE_CARLO,
            &piles,
            Room {
                area: chrome.body,
                margin: 1,
            },
            None,
            false,
            InterfaceSize::M,
        );
        assert_eq!(geom.card, expected_card, "viewport {size:?}");
        assert!(geom.redeal.is_some(), "close button at {size:?}");
        let stock = geom.pile(PileRef::Stock).expect("stock").slot;
        let removed = geom.pile(PileRef::Foundation(0)).expect("removed").slot;
        let top_left = geom.pile(PileRef::Tableau(0)).expect("row 0 col 0").slot;
        let top_right = geom.pile(PileRef::Tableau(4)).expect("row 0 col 4").slot;
        let second_row = geom.pile(PileRef::Tableau(5)).expect("row 1 col 0").slot;
        assert_eq!(stock.y, top_left.y);
        assert_eq!(removed.y, top_left.y);
        assert!(stock.right() <= top_left.x);
        assert!(top_right.right() <= removed.x);
        assert!(second_row.y > top_left.y);
        assert_eq!(second_row.x, top_left.x);
    }
}

#[test]
fn close_gaps_button_label_fits_inside_button_in_every_offered_locale() {
    let inner = crate::layout::grid::MIN_CLOSE_WIDTH - 2;
    for locale in Locale::offered() {
        set_locale(locale);
        let label = t(close_gaps_slot::LABEL_KEY);
        assert!(
            columns_of(&label) <= inner,
            "{locale:?}: `{label}` ({} cols) exceeds button inner width {inner}",
            columns_of(&label)
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn fresh_deal_shows_stock_count_pairs_placeholder_and_row_card_name() {
    let mut h = compact(SEED, false);
    let text = h.text();
    assert!(text.contains("x27"), "stock badge x27:\n{text}");
    assert!(text.contains("=="), "empty removed placeholder ==:\n{text}");
    assert!(text.contains("(s)"), "inactive close button:\n{text}");
    assert!(
        text.contains("Row 1, card 1:"),
        "grid slot uses row/card naming:\n{text}"
    );
}

#[test]
fn picking_a_card_marks_matching_neighbours_without_color_and_removes_pair() {
    for ascii in [false, true] {
        let mut h = compact(SEED, ascii);
        let (first, second) = first_pair(&h);
        put_cursor(&mut h, first);
        h.press(KeyCode::Enter);
        assert!(board(&h).marks().targets.contains(&second));
        let frame = h.text();
        let selected_mark = if ascii { "*" } else { "●" };
        assert!(frame.contains(selected_mark), "ascii={ascii}:\n{frame}");
        let second_slot = placed(&h).pile(second).expect("second").slot;
        let buf = h.terminal.backend().buffer();
        assert_eq!(buf[(second_slot.x, second_slot.y)].symbol(), "+");
        assert_eq!(buf[(second_slot.right() - 1, second_slot.y)].symbol(), "+");

        put_cursor(&mut h, second);
        h.press(KeyCode::Enter);
        assert_eq!(pile_len(&h, first), 0);
        assert_eq!(pile_len(&h, second), 0);
        assert_eq!(pile_len(&h, PileRef::Foundation(0)), 2);
        assert_eq!(status(&h), Some("board.status.removed"));
        let current = cursor(&h).0;
        let piles = session(&h).game().piles();
        assert!(
            piles
                .iter()
                .find(|s| s.pile == current)
                .is_some_and(|s| focusable(MONTE_CARLO, s)),
            "cursor left the removed gap"
        );
    }
}

#[test]
fn refusals_use_same_rank_and_no_gaps_messages() {
    let mut h = deal_with_pair();
    h.type_char('s');
    assert_eq!(status(&h), Some("board.status.no_gaps"));
    assert_eq!(cues(&h), vec![SoundCue::Illegal]);

    click_close_button(&mut h);
    assert_eq!(status(&h), Some("board.status.no_gaps"));

    let (first, second) = first_pair(&h);
    let PileRef::Tableau(fi) = first else {
        panic!("grid pile expected");
    };
    let wrong_adj = (0u8..25)
        .map(PileRef::Tableau)
        .find(|&p| {
            let PileRef::Tableau(pi) = p else {
                return false;
            };
            let adj = (fi / 5).abs_diff(pi / 5) <= 1 && (fi % 5).abs_diff(pi % 5) <= 1;
            p != first
                && p != second
                && adj
                && !legal(&h).contains(&Move::Remove {
                    first,
                    second: Some(p),
                })
                && !legal(&h).contains(&Move::Remove {
                    first: p,
                    second: Some(first),
                })
        })
        .expect("adjacent non-matching card");
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, wrong_adj);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.not_same_rank"));
    assert!(board(&h).carrying());
    h.press(KeyCode::Esc);

    let lonely = (0u8..25)
        .map(PileRef::Tableau)
        .find(|&p| {
            !legal(&h).iter().any(|mv| {
                matches!(mv, Move::Remove { first, second } if *first == p || *second == Some(p))
            })
        })
        .expect("card without a matching neighbour");
    put_cursor(&mut h, lonely);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.status.no_same_rank_partner"));
}

#[test]
fn close_gaps_by_key_button_and_undo_works() {
    let mut h = deal_with_pair();
    let (first, second) = first_pair(&h);
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, second);
    h.press(KeyCode::Enter);
    assert!(h.text().contains("[s]"), "button becomes active with gaps");
    assert_eq!(pile_len(&h, PileRef::Stock), 27);

    click_close_button(&mut h);
    assert_eq!(status(&h), Some("board.status.gaps_closed"));
    assert_eq!(pile_len(&h, PileRef::Stock), 25);
    assert_eq!(pile_len(&h, first), 1);
    assert_eq!(pile_len(&h, second), 1);

    h.type_char('u');
    assert_eq!(pile_len(&h, PileRef::Stock), 27);
    assert_eq!(pile_len(&h, first), 0);
    assert_eq!(pile_len(&h, second), 0);

    click_pile(&mut h, PileRef::Stock);
    assert_eq!(pile_len(&h, PileRef::Stock), 25);

    h.type_char('u');
    h.type_char('s');
    assert_eq!(pile_len(&h, PileRef::Stock), 25);
}

#[test]
fn arrows_skip_over_gaps_and_follow_row_rules() {
    let mut h = deal_with_pair();
    let (first, second) = first_pair(&h);
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, second);
    h.press(KeyCode::Enter);
    h.lines();
    for dir_key in [KeyCode::Right, KeyCode::Left, KeyCode::Down, KeyCode::Up] {
        for _ in 0..8 {
            h.press(dir_key);
            assert_ne!(cursor(&h).0, first);
            assert_ne!(cursor(&h).0, second);
        }
    }
}

#[test]
fn quick_move_drag_and_hints_work_like_pyramid() {
    let mut h = deal_with_pair();
    let (first, second) = first_pair(&h);
    drag(&mut h, first, second);
    assert_eq!(pile_len(&h, first), 0);
    assert_eq!(pile_len(&h, second), 0);

    h.type_char('u');
    put_cursor(&mut h, first);
    h.type_char('a');
    assert_eq!(pile_len(&h, first), 0);

    h.type_char('h');
    assert!(board(&h).shown_hint().is_some());
    assert!(h.text().contains("Hint:"));
}

#[test]
fn guide_moves_panel_and_winnable_off_are_consistent() {
    let mut h = wide(SEED);
    let text = h.text();
    assert!(
        text.contains("close gaps"),
        "guide lists close gaps:\n{text}"
    );
    assert!(
        text.contains("Close gaps"),
        "moves panel lists Close gaps:\n{text}"
    );
    let entries = board(&h).move_entries();
    let close = entries
        .iter()
        .find(|entry| entry.label == "Close gaps")
        .expect("Close gaps entry");
    assert!(!close.active);
    assert_eq!(close.reason.as_deref(), Some("No gaps to close"));
    let winnable = entries
        .iter()
        .find(|entry| entry.label == "Winnable?")
        .expect("Winnable entry");
    assert!(!winnable.active);
    assert_eq!(winnable.reason.as_deref(), Some("No check for this game"));
    h.type_char('g');
    let moves_only = h.text();
    assert!(
        moves_only.contains("No gaps to close"),
        "full-height moves panel draws inactive reason:\n{moves_only}"
    );
    assert!(
        moves_only.contains("No check for this game"),
        "full-height moves panel draws winnable off:\n{moves_only}"
    );
    h.type_char('w');
    assert_eq!(status(&h), Some("board.status.winnable_off"));
    assert!(h.text().contains("No winnable check for this game."));
}

#[test]
fn empty_stock_stays_spent_while_close_button_remains_active_for_gaps() {
    let mut session = Session::new(MONTE_CARLO, SEED);
    let mut moves = Vec::new();
    for _ in 0..400 {
        let stock_len = session
            .game()
            .piles()
            .into_iter()
            .find(|p| p.pile == PileRef::Stock)
            .map_or(0, |p| p.cards.len());
        if stock_len == 0 && session.legal_moves().contains(&Move::Stock) {
            break;
        }
        let Some(&mv) = session.legal_moves().first() else {
            break;
        };
        if session.apply(mv).is_err() {
            break;
        }
        moves.push(mv);
    }
    let stock_empty = session
        .game()
        .piles()
        .into_iter()
        .find(|p| p.pile == PileRef::Stock)
        .is_some_and(|p| p.cards.is_empty());
    if stock_empty && session.legal_moves().contains(&Move::Stock) {
        let mut h = resumed(MONTE_CARLO, SEED, &moves);
        let text = h.text();
        assert!(text.contains("[s]"), "close button active:\n{text}");
        let stock_slot = placed(&h).pile(PileRef::Stock).expect("stock").slot;
        let mid_y = stock_slot.y + stock_slot.height / 2;
        let mid_x = stock_slot.x + stock_slot.width / 2;
        assert_ne!(
            h.terminal.backend().buffer()[(mid_x, mid_y)].symbol(),
            "↑",
            "one-pass stock never shows recycle arrow"
        );
    }
}

#[test]
fn no_moves_and_win_open_their_dialogs() {
    let mut stuck_seed = None;
    for seed in 0..100 {
        let mut s = Session::new(MONTE_CARLO, seed);
        let mut played = Vec::new();
        while let Some(&mv) = s.legal_moves().first() {
            if s.apply(mv).is_err() {
                break;
            }
            played.push(mv);
        }
        if !s.game().is_won() && s.legal_moves().is_empty() && !played.is_empty() {
            stuck_seed = Some((seed, played));
            break;
        }
    }
    let (seed, played) = stuck_seed.expect("some seed reaches a dead end");
    let last = *played.last().expect("at least one move");
    let mut h = resumed(MONTE_CARLO, seed, &played[..played.len() - 1]);
    let effect = h.app.board_mut().play(last);
    h.app.apply(effect);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::NoMoves { .. }))
    ));

    let winning_codes = [
        "T4-T5", "T6-T11", "T10-T15", "T14-T19", "T22-T23", "T24-T25", "S", "T2-T6", "T10-T14",
        "T23-T24", "S", "T2-T8", "T4-T10", "T12-T16", "T21-T22", "S", "T4-T8", "T6-T12", "T7-T13",
        "S", "T9-T15", "S", "T3-T9", "S", "T3-T9", "T6-T12", "T7-T13", "S", "T1-T7", "T3-T9",
        "T4-T8", "S", "T2-T3", "S", "T1-T2",
    ];
    let win_moves: Vec<Move> = winning_codes
        .iter()
        .map(|code| oxysol_core::notation::read_move(MONTE_CARLO, code).expect("valid move"))
        .collect();
    let last = *win_moves.last().expect("at least one winning move");
    let mut h = resumed(MONTE_CARLO, SEED, &win_moves[..win_moves.len() - 1]);
    let effect = h.app.board_mut().play(last);
    h.app.apply(effect);
    assert!(matches!(h.app.modal(), Some(Modal::Win(_))));
}

const KING_SLOT: PileRef = PileRef::Tableau(2);
const JACK_SLOT: PileRef = PileRef::Tableau(11);
const TWO_SLOT: PileRef = PileRef::Tableau(12);

fn thirteens_lone_king(h: &Harness) -> PileRef {
    legal(h)
        .into_iter()
        .find_map(|mv| match mv {
            Move::Remove {
                first,
                second: None,
            } => Some(first),
            _ => None,
        })
        .expect("seed 42 deals a king that leaves alone")
}

#[test]
fn thirteens_king_leaves_with_one_key_press_and_with_one_click() {
    let mut by_key = start(THIRTEENS, 42);
    assert_eq!(thirteens_lone_king(&by_key), KING_SLOT);
    put_cursor(&mut by_key, KING_SLOT);
    by_key.press(KeyCode::Enter);
    assert_eq!(pile_len(&by_key, KING_SLOT), 0);
    assert_eq!(pile_len(&by_key, PileRef::Foundation(0)), 1);
    assert_eq!(status(&by_key), Some("board.status.removed"));

    let mut by_click = start(THIRTEENS, 42);
    click_pile(&mut by_click, KING_SLOT);
    assert_eq!(pile_len(&by_click, KING_SLOT), 0);
    assert_eq!(pile_len(&by_click, PileRef::Foundation(0)), 1);
}

#[test]
fn thirteens_king_leaves_while_another_card_is_picked() {
    let mut by_key = start(THIRTEENS, 42);
    put_cursor(&mut by_key, JACK_SLOT);
    by_key.press(KeyCode::Enter);
    assert!(board(&by_key).carrying());
    put_cursor(&mut by_key, KING_SLOT);
    by_key.press(KeyCode::Enter);
    assert_eq!(pile_len(&by_key, KING_SLOT), 0);
    assert_eq!(pile_len(&by_key, JACK_SLOT), 1);
    assert_eq!(pile_len(&by_key, PileRef::Foundation(0)), 1);

    let mut by_click = start(THIRTEENS, 42);
    click_pile(&mut by_click, JACK_SLOT);
    assert!(board(&by_click).carrying());
    click_pile(&mut by_click, KING_SLOT);
    assert_eq!(pile_len(&by_click, KING_SLOT), 0);
    assert_eq!(pile_len(&by_click, JACK_SLOT), 1);
}

#[test]
fn thirteens_pair_marks_its_touching_partner_without_color_and_leaves_by_key_and_mouse() {
    for ascii in [false, true] {
        let mut h = compact_thirteens(ascii);
        put_cursor(&mut h, JACK_SLOT);
        h.press(KeyCode::Enter);
        assert!(board(&h).marks().targets.contains(&TWO_SLOT));
        let frame = h.text();
        let selected_mark = if ascii { "*" } else { "●" };
        assert!(frame.contains(selected_mark), "ascii={ascii}:\n{frame}");
        let second_slot = placed(&h).pile(TWO_SLOT).expect("second").slot;
        let buf = h.terminal.backend().buffer();
        assert_eq!(buf[(second_slot.x, second_slot.y)].symbol(), "+");
        assert_eq!(buf[(second_slot.right() - 1, second_slot.y)].symbol(), "+");
        put_cursor(&mut h, TWO_SLOT);
        h.press(KeyCode::Enter);
        assert_eq!(pile_len(&h, JACK_SLOT), 0);
        assert_eq!(pile_len(&h, TWO_SLOT), 0);
        assert_eq!(status(&h), Some("board.status.removed"));
    }

    let mut by_mouse = start(THIRTEENS, 42);
    click_pile(&mut by_mouse, JACK_SLOT);
    click_pile(&mut by_mouse, TWO_SLOT);
    assert_eq!(pile_len(&by_mouse, PileRef::Foundation(0)), 2);
}

fn compact_thirteens(ascii: bool) -> Harness {
    let caps = if ascii { PLAIN } else { TRUE_COLOR };
    let storage = MemoryStorage {
        settings: Some(Settings::for_caps(&caps)),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, 100, 30);
    h.app.apply(Effect::Start {
        variant: THIRTEENS,
        seed: Some(42),
        undo_allowed: true,
    });
    h.lines();
    h
}

#[test]
fn thirteens_refusals_say_the_cards_do_not_add_up_to_thirteen() {
    let mut h = start(THIRTEENS, 42);
    put_cursor(&mut h, JACK_SLOT);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, PileRef::Tableau(5));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.not_a_pair"));
    assert_eq!(
        t("board.error.not_a_pair").into_owned(),
        "Illegal move: they do not add up to 13."
    );
    assert_eq!(pile_len(&h, JACK_SLOT), 1);
    h.press(KeyCode::Esc);

    put_cursor(&mut h, PileRef::Tableau(0));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.status.no_thirteen_partner"));
    assert_eq!(
        t("board.status.no_thirteen_partner").into_owned(),
        "No touching card makes 13 with this one."
    );
}

#[test]
fn auto_close_closes_gaps_on_the_board_and_shows_header_badge() {
    let options = oxysol_core::GameOptions {
        monte_carlo_auto_close: true,
        ..oxysol_core::GameOptions::DEFAULT
    };
    let storage = MemoryStorage {
        settings: Some(Settings {
            game_options: options,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Start {
        variant: MONTE_CARLO,
        seed: Some(42),
        undo_allowed: true,
    });
    let opening_text = h.text();
    assert!(
        opening_text.contains(&*t("board.header.option.monte_carlo_auto_close")),
        "header badge:\n{opening_text}"
    );
    let (first, second) = first_pair(&h);
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, second);
    h.press(KeyCode::Enter);

    assert_eq!(pile_len(&h, PileRef::Stock), 25);
    assert_eq!(pile_len(&h, PileRef::Foundation(0)), 2);
    assert_eq!(pile_len(&h, first), 1);
    assert_eq!(pile_len(&h, second), 1);
    assert!(!legal(&h).contains(&Move::Stock));
    assert!(h.text().contains("(s)"), "close-gaps button stays inactive");

    let close_label = t(close_gaps_slot::LABEL_KEY).into_owned();
    let close_guide = t("board.guide.close_gaps").into_owned();
    let close_mouse = t("board.guide.mouse.close_gaps").into_owned();
    let close_do = t("board.action.close_gaps").into_owned();
    assert!(
        !board(&h)
            .move_entries()
            .iter()
            .any(|e| e.label == close_label)
    );
    assert!(
        !board(&h)
            .window_entries()
            .iter()
            .any(|e| e.label == close_label)
    );
    assert!(!h.text().contains(&close_guide));
    assert!(!h.text().contains(&close_mouse));
    assert!(!h.text().contains(&close_do));

    h.type_char('u');
    assert_eq!(pile_len(&h, PileRef::Stock), 27);
    assert_eq!(pile_len(&h, PileRef::Foundation(0)), 0);

    let manual = wide(42);
    assert!(
        board(&manual)
            .move_entries()
            .iter()
            .any(|e| e.label == close_label)
    );
    assert!(
        board(&manual)
            .window_entries()
            .iter()
            .any(|e| e.label == close_label)
    );
}
