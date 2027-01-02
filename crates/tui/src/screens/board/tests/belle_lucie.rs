//! La Belle Lucie on the board: 18 horizontal fans with the redeal button slot fit at 100×30 in
//! every offered locale, redeal works by key and by mouse, and merci selects one buried card with
//! visible non-colour focus and selection marks in Unicode and ASCII.

use oxysol_core::{GameOptions, MerciState, Move, PileRef, Variant};

use super::*;
use crate::caps::ColorDepth;
use crate::i18n::{Locale, set_locale};
use crate::settings::Settings;
use crate::test_support::compute_on_screen;
use crate::theme::{Theme, ThemeId, Token};

const SIZES: [(u16, u16); 3] = [(100, 30), (130, 40), (200, 60)];

fn sized(seed: u64, (width, height): (u16, u16), options: GameOptions) -> Harness {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(MemoryStorage::default(), TRUE_COLOR, width, height);
    h.app.apply(Effect::Apply(Settings {
        game_options: options,
        ..Settings::default()
    }));
    h.app.apply(Effect::Start {
        variant: Variant::BelleLucie,
        seed: Some(seed),
        undo_allowed: true,
    });
    h
}

#[test]
fn eighteen_fans_and_redeal_slot_fit_without_overlap_at_every_size() {
    for size in SIZES {
        let mut h = sized(42, size, GameOptions::DEFAULT);
        let lines = h.lines();
        assert_eq!(lines.len(), usize::from(size.1), "{size:?}");
        assert!(
            lines
                .iter()
                .all(|line| line.chars().count() == usize::from(size.0)),
            "{size:?}"
        );
        let body = board(&h).chrome().body;
        let piles = session(&h).game().piles();
        let geometry = compute_on_screen(Variant::BelleLucie, &piles, body);
        let redeal = geometry.redeal.expect("redeal slot placed");
        assert!(
            body.contains(ratatui::layout::Position::new(redeal.x, redeal.y))
                && redeal.right() <= body.right()
                && redeal.bottom() <= body.bottom(),
            "{size:?}: redeal slot {redeal:?} outside body {body:?}"
        );
        let fans: Vec<_> = geometry
            .piles
            .iter()
            .filter(|p| p.pile.is_tableau())
            .collect();
        assert_eq!(fans.len(), 18, "{size:?}");
        for (i, a) in fans.iter().enumerate() {
            assert!(
                a.area.right() <= body.right() && a.area.bottom() <= body.bottom(),
                "{size:?}: fan {i} {:?} outside body {body:?}",
                a.area
            );
            for b in fans.iter().skip(i + 1) {
                assert!(
                    a.area.intersection(b.area).is_empty(),
                    "{size:?}: {:?} overlaps {:?}",
                    a.pile,
                    b.pile
                );
            }
            for card in &a.cards {
                assert!(
                    card.right() <= a.area.right() && card.bottom() <= a.area.bottom(),
                    "{size:?}: card {card:?} leaves fan {:?}",
                    a.area
                );
            }
        }
    }
}

#[test]
fn redeal_works_by_shift_d_and_by_clicking_redeal_slot() {
    let mut h = sized(42, (100, 30), GameOptions::DEFAULT);
    let initial = session(&h).game().piles();
    h.lines();
    h.type_char('D');
    let after_key = session(&h).game().piles();
    assert_ne!(initial, after_key);
    assert_eq!(session(&h).game().redeal_status().unwrap().redeals_left, 1);

    let body = board(&h).chrome().body;
    let geometry = compute_on_screen(Variant::BelleLucie, &after_key, body);
    let redeal = geometry.redeal.expect("redeal slot");
    h.click(redeal.x + redeal.width / 2, redeal.y + redeal.height / 2);
    let after_click = session(&h).game().piles();
    assert_ne!(after_key, after_click);
    assert_eq!(session(&h).game().redeal_status().unwrap().redeals_left, 0);

    h.type_char('D');
    assert_eq!(session(&h).game().piles(), after_click);
    assert!(h.text().contains("no redeals left"));
}

#[test]
fn merci_selects_one_buried_card_with_keyboard_and_shows_marks_in_ascii() {
    let options = GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    };
    let mut h = sized(42, (120, 36), options);
    h.app.apply(Effect::Apply(Settings {
        game_options: options,
        glyph_mode: crate::settings::GlyphMode::Ascii,
        ..Settings::default()
    }));
    h.lines();
    h.type_char('D');
    h.type_char('D');
    assert_eq!(
        session(&h).game().redeal_status().unwrap().merci,
        Some(MerciState::Available)
    );
    let extract = legal(&h)
        .into_iter()
        .find(|mv| matches!(mv, Move::Extract { .. }))
        .expect("at least one merci extract move on seed 42 after 2 redeals");
    let Move::Extract { from, index, to: _ } = extract else {
        unreachable!();
    };
    let piles = session(&h).game().piles();
    let body = board(&h).chrome().body;
    let geometry = compute_on_screen(Variant::BelleLucie, &piles, body);
    let rect = geometry.pile(from).unwrap().cards[usize::from(index)];
    h.click(rect.x + 1, rect.y);
    let marks = board(&h).marks();
    assert_eq!(marks.selected.map(|s| s.pile), Some(from));
    assert_eq!(marks.selected.map(|s| s.index), Some(usize::from(index)));
    assert!(marks.selected_single);
    assert!(!marks.targets.is_empty());
    let text = h.text();
    assert!(text.contains("Merci free") || text.contains("Merci"));
    assert!(text.contains('*'), "ASCII selection border must be visible");
    assert!(text.contains('!'), "ASCII target border must be visible");
}

#[test]
fn down_on_the_last_card_of_a_fan_goes_on_to_the_fan_below() {
    let options = GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    };
    let mut h = sized(42, (120, 36), options);
    h.type_char('D');
    h.type_char('D');
    h.lines();
    let fan = PileRef::Tableau(0);
    assert!(run_len(&h, fan) > 1);
    put_cursor(&mut h, fan);
    h.press(KeyCode::Up);
    assert_eq!(cursor(&h), (fan, 2));
    h.press(KeyCode::Down);
    assert_eq!(cursor(&h), (fan, 1));
    h.press(KeyCode::Down);
    let (below, depth) = cursor(&h);
    assert_ne!(below, fan);
    assert_eq!(depth, 1);
}

#[test]
fn every_offered_locale_draws_belle_lucie_cleanly_at_100_by_30() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = Harness::with(MemoryStorage::default(), TRUE_COLOR, 100, 30);
        h.app.apply(Effect::Apply(Settings {
            locale,
            ..Settings::default()
        }));
        h.app.apply(Effect::Start {
            variant: Variant::BelleLucie,
            seed: Some(42),
            undo_allowed: true,
        });
        let lines = h.lines();
        assert_eq!(lines.len(), 30, "{locale:?}");
        assert!(
            lines.iter().all(|line| crate::text::width(line) == 100),
            "{locale:?}"
        );
        assert!(
            h.text().contains("2"),
            "{locale:?}: expected redeal count 2 on board"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_spent_redeal_field_keeps_its_letters_in_the_colour_of_table_text() {
    let mut h = sized(42, (100, 30), GameOptions::DEFAULT);
    h.type_char('D');
    h.type_char('D');
    assert_eq!(session(&h).game().redeal_status().unwrap().redeals_left, 0);
    h.lines();
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let slot = board(&h).placed().unwrap().redeal.expect("redeal slot");
    let buffer = h.terminal.backend().buffer();
    let colour_of = |wanted: &str| {
        slot.positions()
            .find(|at| buffer[*at].symbol() == wanted)
            .map(|at| buffer[at].fg)
    };
    for letter in ["D", "0"] {
        assert_eq!(colour_of(letter), Some(theme.color(Token::TableText)));
    }
    assert_eq!(buffer[slot.as_position()].fg, theme.color(Token::Slot));
}

#[test]
fn picking_a_buried_card_reports_the_engines_merci_refusal() {
    use crate::screens::board::cursor::Cursor;

    let mut off = sized(42, (120, 36), GameOptions::DEFAULT);
    off.app.board_mut().cursor = Cursor {
        pile: PileRef::Tableau(0),
        depth: 2,
    };
    off.press(KeyCode::Enter);
    assert_eq!(status(&off), Some("board.error.unsupported"));

    let options = GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    };
    let mut locked = sized(42, (120, 36), options);
    assert_eq!(
        session(&locked).game().redeal_status().unwrap().merci,
        Some(MerciState::Locked)
    );
    locked.app.board_mut().cursor = Cursor {
        pile: PileRef::Tableau(0),
        depth: 2,
    };
    locked.press(KeyCode::Enter);
    assert_eq!(status(&locked), Some("board.error.merci_unavailable"));
}

#[test]
fn s_and_shift_d_redeal_identically_undo_identically_and_refuse_when_spent() {
    let mut by_s = sized(42, (120, 36), GameOptions::DEFAULT);
    let mut by_d = sized(42, (120, 36), GameOptions::DEFAULT);
    let initial = session(&by_s).game().piles();
    by_s.audio.borrow_mut().cues.clear();
    by_d.audio.borrow_mut().cues.clear();

    by_s.type_char('s');
    by_d.type_char('D');

    assert_eq!(session(&by_s).game().piles(), session(&by_d).game().piles());
    assert_ne!(session(&by_s).game().piles(), initial);
    assert_eq!(moves_made(&by_s), moves_made(&by_d));
    assert_eq!(moves_made(&by_s), 1);
    assert_eq!(cues(&by_s), cues(&by_d));
    assert_eq!(status(&by_s), status(&by_d));

    by_s.type_char('u');
    by_d.type_char('u');
    assert_eq!(session(&by_s).game().piles(), initial);
    assert_eq!(session(&by_d).game().piles(), initial);
    assert_eq!(moves_made(&by_s), 0);
    assert_eq!(moves_made(&by_d), 0);

    by_s.type_char('s');
    by_s.type_char('s');
    by_d.type_char('D');
    by_d.type_char('D');
    let spent = session(&by_s).game().piles();
    assert_eq!(spent, session(&by_d).game().piles());
    assert_eq!(
        session(&by_s).game().redeal_status().unwrap().redeals_left,
        0
    );
    by_s.audio.borrow_mut().cues.clear();
    by_d.audio.borrow_mut().cues.clear();

    by_s.type_char('s');
    by_d.type_char('D');
    assert_eq!(session(&by_s).game().piles(), spent);
    assert_eq!(session(&by_d).game().piles(), spent);
    assert_eq!(status(&by_s), Some("board.error.no_redeals_left"));
    assert_eq!(status(&by_s), status(&by_d));
    assert_eq!(cues(&by_s), vec![SoundCue::Illegal]);
    assert_eq!(cues(&by_s), cues(&by_d));
}

#[test]
fn s_only_maps_to_redeal_in_games_without_a_stock_that_redeal() {
    let matches: Vec<Variant> = Variant::DEFINED
        .into_iter()
        .filter(|variant| {
            let spec = variant.spec();
            !spec.stock.is_present() && spec.has_redeal
        })
        .collect();
    assert_eq!(matches, vec![Variant::BelleLucie]);

    let mut klondike = start(Variant::Klondike(oxysol_core::DrawCount::One), 5);
    let waste_before = pile_len(&klondike, PileRef::Waste);
    klondike.type_char('s');
    assert_eq!(pile_len(&klondike, PileRef::Waste), waste_before + 1);

    let mut freecell = start(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 5);
    freecell.type_char('s');
    assert_eq!(status(&freecell), Some("board.error.unsupported"));
}
