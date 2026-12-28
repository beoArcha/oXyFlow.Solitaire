//! Tests of the suit pictures of the decks: which style draws which set, and that the shapes of a
//! set read without color.

use std::collections::HashSet;

use oxysol_core::{Rank, Suit};

use super::*;
use crate::card_style::{CardStyles, Pictograms};
use crate::glyphs::is_wgl4;
use crate::widgets::card::art::{Rows, Scale, suit_art};

const SCALES: [Scale; 3] = [Scale::Large, Scale::Medium, Scale::Small];
const LATIN_FRONTS: [&str; 3] = ["italian", "portuguese", "spanish"];
const DRAWN_SCALES: [((u16, u16), Scale); 3] = [
    ((13, 11), Scale::Large),
    ((11, 9), Scale::Large),
    ((9, 7), Scale::Medium),
];
const PORTUGUESE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/cards/fronts/portuguese/style.toml"
));

fn styled_card(mode: GlyphMode, front: &str, size: (u16, u16), face: Card) -> Vec<String> {
    let fixture = Fixture::styled(mode, front, "lattice");
    let area = Rect::new(0, 0, size.0, size.1);
    let mut buf = Buffer::empty(area);
    let up = Face::Up(face);
    draw(&mut buf, area, up, Mark::default(), None, &fixture.ctx());
    rows(&buf, area)
}

fn shows(lines: &[String], art: Rows) -> bool {
    lines.windows(art.len()).any(|window| {
        window
            .iter()
            .zip(art)
            .all(|(line, row)| line.contains(*row))
    })
}

#[test]
fn only_the_three_latin_styles_name_the_latin_set() {
    let latin: Vec<&str> = CardStyles::embedded()
        .fronts()
        .iter()
        .filter(|front| front.pictograms == Pictograms::Latin)
        .map(|front| front.id.as_str())
        .collect();
    assert_eq!(latin, LATIN_FRONTS);
}

#[test]
fn a_style_without_the_key_is_french_and_an_unknown_set_rejects_the_style() {
    let load = |set: &str| {
        let text = PORTUGUESE.replace("pictograms = \"latin\"", set);
        CardStyles::load(&[("test", &text)], &[], "[glyphs]")
    };
    let sets = |set: &str| -> Vec<Pictograms> {
        let loaded = load(set);
        loaded
            .styles
            .fronts()
            .iter()
            .map(|front| front.pictograms)
            .collect()
    };
    assert_eq!(sets("pictograms = \"latin\""), [Pictograms::Latin]);
    assert_eq!(sets("pictograms = \"french\""), [Pictograms::French]);
    assert_eq!(sets(""), [Pictograms::French]);
    assert!(sets("pictograms = \"greek\"").is_empty());
    assert_eq!(load("pictograms = \"greek\"").problems.len(), 1);
}

#[test]
fn the_latin_shapes_fit_their_scale_and_use_only_the_allowed_characters() {
    for scale in SCALES {
        for suit in Suit::ALL {
            for unicode in [true, false] {
                let art = suit_art(Pictograms::Latin, scale, suit, unicode);
                let case = format!("{scale:?} {suit:?} {unicode}: {art:?}");
                assert_eq!(art.len(), usize::from(scale.suit_height()), "{case}");
                for row in art {
                    let width = row.chars().count();
                    assert_eq!(width, usize::from(scale.suit_width()), "{case}");
                    assert!(
                        row.chars().all(|c| if unicode {
                            is_wgl4(c)
                        } else {
                            c == ' ' || c.is_ascii_graphic()
                        }),
                        "{case}"
                    );
                }
            }
        }
    }
}

#[test]
fn no_latin_shape_equals_another_one_or_a_french_one() {
    for scale in SCALES {
        for unicode in [true, false] {
            let shapes: HashSet<Rows> = [Pictograms::Latin, Pictograms::French]
                .into_iter()
                .flat_map(|set| Suit::ALL.map(|suit| suit_art(set, scale, suit, unicode)))
                .collect();
            assert_eq!(shapes.len(), 8, "{scale:?} {unicode}");
        }
    }
}

#[test]
fn a_latin_style_draws_the_latin_shapes_in_unicode_and_ascii() {
    for front in LATIN_FRONTS {
        for mode in MODES {
            for (size, scale) in DRAWN_SCALES {
                for face in every_card() {
                    let lines = styled_card(mode, front, size, face);
                    let unicode = mode == GlyphMode::Unicode;
                    let art = suit_art(Pictograms::Latin, scale, face.suit, unicode);
                    assert!(shows(&lines, art), "{front} {mode:?} {size:?}: {lines:?}");
                }
            }
        }
    }
}

#[test]
fn in_font_mode_only_a_latin_style_without_font_glyphs_draws_the_shapes() {
    for front in LATIN_FRONTS {
        for (size, scale) in DRAWN_SCALES {
            for suit in Suit::ALL {
                let lines = styled_card(GlyphMode::Font, front, size, card(Rank::Five, suit));
                let art = suit_art(Pictograms::Latin, scale, suit, true);
                let expected = front != "italian";
                assert_eq!(
                    shows(&lines, art),
                    expected,
                    "{front} {size:?} {suit:?}: {lines:?}"
                );
            }
        }
    }
}

#[test]
fn a_style_without_the_latin_set_draws_the_french_shapes() {
    for front in CardStyles::embedded().fronts() {
        if LATIN_FRONTS.contains(&front.id.as_str()) {
            continue;
        }
        for mode in MODES {
            for (size, scale) in DRAWN_SCALES {
                for suit in Suit::ALL {
                    let lines = styled_card(mode, &front.id, size, card(Rank::Five, suit));
                    let unicode = mode == GlyphMode::Unicode;
                    let art = suit_art(Pictograms::French, scale, suit, unicode);
                    assert!(shows(&lines, art), "{} {mode:?} {size:?}", front.id);
                }
            }
        }
    }
}
