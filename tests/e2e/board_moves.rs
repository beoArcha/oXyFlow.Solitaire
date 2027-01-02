//! Moving cards on the board: the cursor, picking up and dropping, the stock, quick moves
//! and runs, by keys and by mouse.

use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEventKind};
use oxysol_tui::settings::{CarryNavigation, WasteKey};
use oxysol_tui::{Screen, SoundCue};
use tempfile::TempDir;

use crate::support::board::{
    assert_header, assert_now, cards_in, cell_of, click_move, click_pile, do_line, drag,
    focus_pile, focus_tableau, folder, klondike_with, moves, open_deal, play_seed_five_move,
    returning,
};
use crate::support::deals::positions::{
    BELLE_LUCIE_BEFORE_MERCI, BELLE_LUCIE_MERCI, FREECELL_RUN_OF_THREE,
};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::Harness;

/// The piles of Klondike in the order `Tab` walks them, from the first column.
const TAB_ORDER: [PileRef; 13] = [
    PileRef::Tableau(0),
    PileRef::Tableau(1),
    PileRef::Tableau(2),
    PileRef::Tableau(3),
    PileRef::Tableau(4),
    PileRef::Tableau(5),
    PileRef::Tableau(6),
    PileRef::Stock,
    PileRef::Waste,
    PileRef::Foundation(0),
    PileRef::Foundation(1),
    PileRef::Foundation(2),
    PileRef::Foundation(3),
];

const ILLEGAL: &str = "× Illegal move: the cards cannot go there.";

/// The stock of Klondike before the first draw, and after it.
const FULL_STOCK: &str = "x24";
const STOCK_AFTER_ONE_DRAW: &str = "x23";

/// Draws of seed 5 after which the waste shows an ace.
const DRAWS_TO_AN_ACE: usize = 3;

/// Draws of seed 5 until the waste shows a card that fits a column and no foundation.
const DRAWS_TO_A_TABLEAU_CARD: usize = 8;

/// Moves of `KLONDIKE_WIN` after which the last card of the first column fits its foundation and
/// every empty column.
const MOVES_TO_A_CHOICE: usize = 117;

fn right_click(h: &mut Harness, pile: PileRef) {
    let cell = cell_of(h, pile);
    h.mouse(MouseEventKind::Down(MouseButton::Right), cell);
    h.mouse(MouseEventKind::Up(MouseButton::Right), cell);
}

fn foundation_cards(h: &Harness) -> usize {
    (0..4).map(|n| cards_in(h, PileRef::Foundation(n))).sum()
}

fn klondike(folder: &TempDir) -> Harness {
    klondike_with(folder, |_| {})
}

#[test]
fn j_brd_01_tab_walks_every_pile_and_back() {
    let folder = folder();
    let mut h = klondike(&folder);
    let mut walked = Vec::new();
    for _ in TAB_ORDER {
        walked.extend(focus_pile(&mut h));
        h.press(KeyCode::Tab);
    }
    assert_eq!(walked, TAB_ORDER);
    assert_eq!(focus_pile(&mut h), Some(TAB_ORDER[0]));

    let mut back = Vec::new();
    for _ in TAB_ORDER {
        h.press_with(KeyCode::BackTab, KeyModifiers::SHIFT);
        back.extend(focus_pile(&mut h));
    }
    back.reverse();
    assert_eq!(back, TAB_ORDER);
}

#[test]
fn j_brd_01_the_arrows_move_between_the_piles_and_into_a_column() {
    let folder = folder();
    let mut h = klondike(&folder);
    for (key, now) in [
        (KeyCode::Right, "Now: Tableau 2: four of spades"),
        (KeyCode::Left, "Now: Tableau 1: eight of spades"),
        (KeyCode::Up, "Now: Stock: face-down card"),
        (KeyCode::Right, "Now: Waste: empty"),
        (KeyCode::Down, "Now: Tableau 2: four of spades"),
    ] {
        h.press(key);
        assert_now(&mut h, now);
        assert!(h.text().contains('►'));
    }
    play_seed_five_move(&mut h);
    for (key, now) in [
        (KeyCode::Up, "Now: Tableau 1: 2 cards from eight of spades"),
        (KeyCode::Down, "Now: Tableau 1: seven of hearts"),
    ] {
        h.press(key);
        assert_now(&mut h, now);
    }
}

#[test]
fn j_brd_01_a_click_moves_the_focus_and_picks_up_only_what_can_move() {
    let folder = folder();
    let mut h = klondike(&folder);
    for (pile, now, answer) in [
        (
            PileRef::Waste,
            "Now: Waste: empty",
            "× Illegal move: no cards to move here.",
        ),
        (
            PileRef::Foundation(2),
            "Now: Foundation 3: empty",
            "× Illegal move: no cards to move here.",
        ),
        (
            PileRef::Tableau(1),
            "Now: Tableau 2: four of spades",
            "× These cards have nowhere to go.",
        ),
    ] {
        click_pile(&mut h, pile);
        assert_eq!(focus_pile(&mut h), Some(pile));
        assert_now(&mut h, now);
        assert_now(&mut h, answer);
        assert!(!h.app.board().carrying());
    }
    click_pile(&mut h, PileRef::Tableau(3));
    assert_eq!(focus_pile(&mut h), Some(PileRef::Tableau(3)));
    assert!(h.app.board().carrying());
    assert_eq!(moves(&h), 0);
}

fn assert_carries_the_seven(h: &mut Harness) {
    assert_now(
        h,
        "Now: Carrying: seven of hearts (from: Tableau 4), 1 target",
    );
    let marks = h.app.board().marks();
    assert_eq!(marks.targets, [PileRef::Tableau(0)]);
    let target = h
        .app
        .board()
        .placed()
        .and_then(|board| board.pile(PileRef::Tableau(0)))
        .expect("the target is on the board")
        .slot;
    let lines = h.lines();
    let row: Vec<char> = lines[usize::from(target.y)].chars().collect();
    let (left, right) = (usize::from(target.left()), usize::from(target.right()));
    assert_eq!(row[left..right].iter().filter(|c| **c == '+').count(), 2);
    assert_eq!((row[left - 1], row[right]), ('·', '·'), "{}", h.text());
}

fn assert_the_seven_moved(h: &mut Harness) {
    assert_header(h, "Moves: 1");
    assert_now(h, "√ Moved: seven of hearts (Tableau 4 -> Tableau 1)");
    let marks = h.app.board().marks();
    assert!(marks.selected.is_none() && marks.targets.is_empty());
    assert_eq!(cards_in(h, PileRef::Tableau(0)), 2);
}

#[test]
fn j_brd_02_a_card_is_carried_to_a_marked_target_by_keys() {
    let folder = folder();
    let mut h = klondike(&folder);
    let mark = h.cue_count();
    focus_tableau(&mut h, 3);
    h.press(KeyCode::Enter);
    assert_carries_the_seven(&mut h);
    focus_tableau(&mut h, 0);
    h.press(KeyCode::Enter);
    assert_the_seven_moved(&mut h);
    assert_eq!(
        h.cues_since(mark),
        [SoundCue::CardPick, SoundCue::CardPlace, SoundCue::CardFlip]
    );
}

#[test]
fn j_brd_02_a_card_is_carried_to_a_marked_target_by_clicks() {
    let folder = folder();
    let mut h = klondike(&folder);
    click_pile(&mut h, PileRef::Tableau(3));
    assert_carries_the_seven(&mut h);
    click_pile(&mut h, PileRef::Tableau(0));
    assert_the_seven_moved(&mut h);
}

#[test]
fn j_brd_02_a_card_is_dragged_to_its_target() {
    let folder = folder();
    let mut h = klondike(&folder);
    drag(&mut h, PileRef::Tableau(3), PileRef::Tableau(0));
    assert_the_seven_moved(&mut h);
}

fn assert_refused_and_held(h: &mut Harness, mark: usize) {
    assert_now(h, ILLEGAL);
    assert_header(h, "Moves: 0");
    assert_eq!(h.cues_since(mark), [SoundCue::CardPick, SoundCue::Illegal]);
    let held = h.app.board().marks().selected.map(|pos| pos.pile);
    assert_eq!(held, Some(PileRef::Tableau(3)));
}

#[test]
fn j_brd_03_a_refused_drop_keeps_the_card_and_escape_puts_it_back() {
    let folder = folder();
    let mut h = klondike_with(&folder, |settings| {
        settings.carry_navigation = CarryNavigation::EveryPile;
    });
    let dealt = h.lines();
    let mark = h.cue_count();
    focus_tableau(&mut h, 3);
    h.press(KeyCode::Enter);
    focus_tableau(&mut h, 1);
    h.press(KeyCode::Enter);
    assert_refused_and_held(&mut h, mark);

    h.press(KeyCode::Esc);
    assert_eq!(h.screen(), Screen::Board);
    assert!(!h.app.board().carrying());
    focus_tableau(&mut h, 0);
    assert_eq!(h.lines(), dealt);
}

#[test]
fn j_brd_03_a_refused_click_keeps_the_card_and_a_right_click_puts_it_back() {
    let folder = folder();
    let mut h = klondike(&folder);
    let mark = h.cue_count();
    click_pile(&mut h, PileRef::Tableau(3));
    click_pile(&mut h, PileRef::Tableau(1));
    assert_refused_and_held(&mut h, mark);

    right_click(&mut h, PileRef::Tableau(1));
    assert_eq!(h.screen(), Screen::Board);
    assert!(!h.app.board().carrying());
    assert_eq!(cards_in(&h, PileRef::Tableau(3)), 4);
    assert_header(&mut h, "Moves: 0");
}

#[test]
fn j_brd_04_the_stock_deals_by_key_and_by_click() {
    let deals: [fn(&mut Harness); 2] = [|h| h.type_char('s'), |h| click_pile(h, PileRef::Stock)];
    for deal in deals {
        let folder = folder();
        let mut h = klondike(&folder);
        assert!(h.text().contains(FULL_STOCK));
        deal(&mut h);
        assert_now(&mut h, "√ Dealt from the stock.");
        assert_header(&mut h, "Moves: 1");
        assert!(h.text().contains(STOCK_AFTER_ONE_DRAW));
        assert_eq!(cards_in(&h, PileRef::Waste), 1);
    }
}

#[test]
fn j_brd_05_the_fans_are_redealt_until_no_redeal_is_left() {
    let redeals: [fn(&mut Harness); 2] = [
        |h| h.type_char('D'),
        |h| {
            h.draw();
            let slot = h
                .app
                .board()
                .placed()
                .and_then(|board| board.redeal)
                .expect("the redeal button is on the board");
            h.click(slot.x + slot.width / 2, slot.y + slot.height / 2);
        },
    ];
    for redeal in redeals {
        let before = folder();
        let mut h = open_deal(
            before.path(),
            &BELLE_LUCIE_BEFORE_MERCI,
            returning(|_| {}),
            0,
        );
        assert_header(&mut h, "Redeals: 2");
        redeal(&mut h);
        assert_now(&mut h, "√ Fans redealt.");
        assert_header(&mut h, "Redeals: 1");

        let after = folder();
        let mut h = open_deal(after.path(), &BELLE_LUCIE_MERCI, returning(|_| {}), 2);
        assert_header(&mut h, "Redeals: 0");
        redeal(&mut h);
        assert_now(&mut h, "× Illegal move: no redeals left.");
        assert_eq!(moves(&h), 2);
    }
}

#[test]
fn j_brd_06_the_quick_move_prefers_a_foundation() {
    let folder = folder();
    let mut h = open_deal(
        folder.path(),
        &KLONDIKE_WIN,
        returning(|_| {}),
        MOVES_TO_A_CHOICE,
    );
    let before = foundation_cards(&h);
    focus_tableau(&mut h, 0);
    h.press(KeyCode::Enter);
    let targets = h.app.board().marks().targets;
    assert!(targets.iter().any(|pile| pile.is_tableau()), "{targets:?}");
    h.press(KeyCode::Esc);
    h.type_char('a');
    assert_now(&mut h, "√ Moved: king of clubs (Tableau 1 -> Foundation 2)");
    assert_eq!(foundation_cards(&h), before + 1);
}

#[test]
fn j_brd_06_a_double_click_is_a_quick_move_and_two_slow_clicks_are_not() {
    let folder = folder();
    let mut h = klondike(&folder);
    click_pile(&mut h, PileRef::Tableau(3));
    h.advance_secs(1);
    click_pile(&mut h, PileRef::Tableau(3));
    assert_eq!(moves(&h), 0);
    assert!(!h.app.board().carrying());
    h.advance_secs(1);

    let (column, row) = cell_of(&mut h, PileRef::Tableau(3));
    h.click(column, row);
    h.click(column, row);
    assert_the_seven_moved(&mut h);
}

#[test]
fn j_brd_06_without_quick_moves_the_keys_are_refused_and_not_offered() {
    let folder = folder();
    let mut h = klondike_with(&folder, |settings| settings.quick_move = false);
    focus_tableau(&mut h, 3);
    h.type_char('a');
    assert_now(&mut h, "× Quick move is off.");
    let (column, row) = cell_of(&mut h, PileRef::Tableau(3));
    h.click(column, row);
    h.click(column, row);
    assert_now(&mut h, "× Quick move is off.");
    assert_eq!(moves(&h), 0);
    assert!(h.app.board().carrying());
    h.press(KeyCode::Esc);
    for _ in 0..DRAWS_TO_AN_ACE {
        h.type_char('s');
    }
    focus_tableau(&mut h, 3);
    let keys = do_line(&mut h);
    assert!(!keys.contains("quick move"), "{keys}");
    assert!(!keys.contains("e: "), "{keys}");
    h.resize(130, 40);
    let text = h.text();
    assert!(text.contains("+/-     run size"), "{text}");
    assert!(!text.contains("quick / waste"), "{text}");
}

#[test]
fn j_brd_07_the_waste_key_is_refused_while_it_is_off() {
    let folder = folder();
    let mut h = klondike_with(&folder, |settings| settings.waste_key = WasteKey::Off);
    h.type_char('s');
    h.type_char('e');
    assert_now(&mut h, "× Waste card (e) is off in Settings.");
    assert_eq!(moves(&h), 1);
}

#[test]
fn j_brd_07_the_semi_automatic_waste_key_plays_onto_the_focused_pile() {
    let plays: [fn(&mut Harness); 2] = [|h| h.type_char('e'), |h| click_move(h, "Waste to here")];
    for play in plays {
        let folder = folder();
        let mut h = klondike_with(&folder, |settings| {
            settings.waste_key = WasteKey::SemiAutomatic;
        });
        h.type_char('e');
        assert_now(&mut h, "× The waste is empty.");
        for _ in 0..DRAWS_TO_AN_ACE {
            h.type_char('s');
        }
        h.type_char('e');
        assert_now(&mut h, "× This pile does not accept the card.");
        assert_eq!(moves(&h), DRAWS_TO_AN_ACE);
        h.press_until(KeyCode::Tab, |h| {
            focus_pile(h) == Some(PileRef::Foundation(1))
        });
        play(&mut h);
        assert_now(&mut h, "√ Moved: ace of diamonds (Waste -> Foundation 2)");
        assert_eq!(cards_in(&h, PileRef::Foundation(1)), 1);
    }
}

#[test]
fn j_brd_07_the_automatic_waste_key_plays_from_anywhere() {
    for (draws, label, on_foundations, expected) in [
        (
            DRAWS_TO_AN_ACE,
            "Waste to foundation",
            1,
            "√ Moved: ace of diamonds (Waste -> Foundation 1)",
        ),
        (
            DRAWS_TO_A_TABLEAU_CARD,
            "Waste quick move",
            0,
            "√ Moved: three of diamonds (Waste -> Tableau 2)",
        ),
    ] {
        for by_click in [false, true] {
            let folder = folder();
            let mut h = klondike_with(&folder, |settings| {
                settings.waste_key = WasteKey::Automatic;
            });
            for _ in 0..draws {
                h.type_char('s');
            }
            assert_eq!(focus_pile(&mut h), Some(PileRef::Tableau(0)));
            if by_click {
                click_move(&mut h, label);
            } else {
                h.type_char('e');
            }
            assert_now(&mut h, expected);
            assert_eq!(foundation_cards(&h), on_foundations);
            assert_eq!(cards_in(&h, PileRef::Waste), draws - 1);
        }
    }
}

#[test]
fn j_brd_08_the_run_keys_step_through_the_column_and_wrap() {
    let folder = folder();
    let mut h = open_deal(folder.path(), &FREECELL_RUN_OF_THREE, returning(|_| {}), 0);
    focus_tableau(&mut h, 3);
    assert_now(&mut h, "Now: Tableau 4: nine of hearts");
    for (key, now) in [
        ('+', "Now: Tableau 4: 2 cards from ten of spades"),
        ('+', "Now: Tableau 4: 3 cards from jack of hearts"),
        ('-', "Now: Tableau 4: 2 cards from ten of spades"),
        ('-', "Now: Tableau 4: nine of hearts"),
        ('-', "Now: Tableau 4: 7 cards from five of clubs"),
        ('+', "Now: Tableau 4: nine of hearts"),
    ] {
        h.type_char(key);
        assert_now(&mut h, now);
    }
}

#[test]
fn j_brd_08_a_click_takes_the_run_from_the_card_it_hits() {
    let folder = folder();
    let mut h = klondike(&folder);
    play_seed_five_move(&mut h);
    h.draw();
    let deeper = h
        .app
        .board()
        .placed()
        .and_then(|board| board.pile(PileRef::Tableau(0)))
        .expect("the column is on the board")
        .cards[0];
    h.click(deeper.x + 1, deeper.y);
    let focus = h.app.board().marks().focus;
    assert_eq!(
        focus.map(|pos| (pos.pile, pos.index)),
        Some((PileRef::Tableau(0), 0))
    );
    assert_now(&mut h, "Now: Tableau 1: 2 cards from eight of spades");
    click_pile(&mut h, PileRef::Tableau(0));
    assert_now(&mut h, "Now: Tableau 1: seven of hearts");
}
