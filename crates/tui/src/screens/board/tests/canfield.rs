//! Canfield on the board: empty foundations display the deal's base rank, the reserve displays
//! its remaining card count, and both rule options appear in the game facts when enabled.

use oxysol_core::{GameOptions, PileRef, Variant};

use super::*;
use crate::i18n::{Locale, set_locale};
use crate::settings::Settings;
use crate::test_support::compute_on_screen;

const SIZES: [(u16, u16); 3] = [(100, 30), (130, 40), (200, 60)];

fn sized(seed: u64, (width, height): (u16, u16), options: GameOptions) -> Harness {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(MemoryStorage::default(), TRUE_COLOR, width, height);
    h.app.apply(Effect::Apply(Settings {
        game_options: options,
        ..Settings::default()
    }));
    h.app.apply(Effect::Start {
        variant: Variant::Canfield,
        seed: Some(seed),
        undo_allowed: true,
    });
    h
}

#[test]
fn the_board_shows_the_base_rank_and_reserve_count_at_every_size() {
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
        let text = h.text();
        assert!(
            text.contains("x13"),
            "{size:?}: missing reserve count:\n{text}"
        );
        assert!(
            text.contains("x34"),
            "{size:?}: missing stock count:\n{text}"
        );

        let body = board(&h).chrome().body;
        let piles = session(&h).game().piles();
        let geometry = compute_on_screen(Variant::Canfield, &piles, body);
        for index in 1..4u8 {
            let slot = geometry
                .pile(PileRef::Foundation(index))
                .expect("foundation geometry")
                .slot;
            let middle: String = lines[usize::from(slot.y + slot.height / 2)]
                .chars()
                .skip(usize::from(slot.x))
                .take(usize::from(slot.width))
                .collect();
            assert!(
                middle.contains('4'),
                "{size:?} F{}: expected base rank 4 in `{middle}`",
                index + 1
            );
        }
    }
}

#[test]
fn non_default_canfield_options_show_in_the_header_and_game_box() {
    let options = GameOptions {
        canfield_draw_one: true,
        canfield_partial_move: true,
        ..GameOptions::DEFAULT
    };
    for size in [(100, 30), (130, 40)] {
        let mut h = sized(42, size, options);
        let text = h.text();
        assert!(text.contains("Draw 1"), "{size:?}: {text}");
        assert!(text.contains("Part of a column"), "{size:?}: {text}");
    }
}

#[test]
fn every_offered_locale_draws_canfield_cleanly_at_100_by_30() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = Harness::with(MemoryStorage::default(), TRUE_COLOR, 100, 30);
        h.app.apply(Effect::Apply(Settings {
            locale,
            ..Settings::default()
        }));
        h.app.apply(Effect::Start {
            variant: Variant::Canfield,
            seed: Some(42),
            undo_allowed: true,
        });
        let lines = h.lines();
        assert_eq!(lines.len(), 30, "{locale:?}");
        assert!(
            lines
                .iter()
                .all(|line| crate::widgets::text::width(line) == 100),
            "{locale:?}"
        );
        let text = h.text();
        assert!(text.contains("x13"), "{locale:?}: missing reserve count");
        assert!(text.contains("x34"), "{locale:?}: missing stock count");
    }
    set_locale(Locale::EnUs);
}
