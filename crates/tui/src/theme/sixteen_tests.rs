use oxysol_core::Suit;
use ratatui::style::Color;

use super::ansi::ansi16_rgb;
use super::contrast::contrast_ratio;
use super::exceptions_tests::{ANSI16_EXCEPTIONS, Ansi16Pair, FaceInk, matching_exception};
use super::{GRAPHIC_PAIRS, MARK_PAIRS, TEXT_PAIRS, Theme, ThemeId, Token};
use crate::caps::ColorDepth;
use crate::settings::{CardFaceTint, ColorVision, TableColour};

#[derive(Clone, Copy)]
struct Mode {
    id: ThemeId,
    vision: ColorVision,
    low: bool,
    text_target: f32,
}

impl Mode {
    fn new(id: ThemeId, vision: ColorVision, low: bool) -> Self {
        Self {
            id,
            vision,
            low,
            text_target: if low { 7.0 } else { id.contrast_target() },
        }
    }

    fn label(self) -> String {
        format!("{:?} {:?} low={}", self.id, self.vision, self.low)
    }
}

fn emitted_rgb(color: Color) -> [u8; 3] {
    ansi16_rgb(color).unwrap_or_else(|| panic!("expected a named ANSI-16 color, got {color:?}"))
}

fn theme_for(mode: Mode) -> Theme {
    Theme::new(mode.id, ColorDepth::Ansi16)
        .with_color_vision(mode.vision)
        .with_low_vision(mode.low)
}

struct Check {
    hits: [usize; ANSI16_EXCEPTIONS.len()],
    failures: Vec<String>,
}

impl Check {
    fn pair(&mut self, target: f32, pair: Ansi16Pair, ratio: f32, label: &str) {
        if ratio >= target {
            return;
        }
        match matching_exception(target, pair) {
            Some(index) => self.hits[index] += 1,
            None => self.failures.push(format!(
                "{label}: {ratio:.2} (< {target}) and no documented exception"
            )),
        }
    }

    fn finish(self) {
        assert!(
            self.failures.is_empty(),
            "16-color failures without an exception:\n{}",
            self.failures.join("\n")
        );
        for (index, entry) in ANSI16_EXCEPTIONS.iter().enumerate() {
            assert!(
                !entry.reason.trim().is_empty(),
                "exception {index} has no reason"
            );
            assert!(
                self.hits[index] > 0,
                "exception {index} matched no failing pair: {:?}",
                entry.pair
            );
        }
    }
}

/// Checks every pair of `theme` and the edge of its field against `around`, the theme of the screen
/// around the field, which also draws the frame.
fn check_theme_tokens(
    check: &mut Check,
    mode: Mode,
    (theme, around): (&Theme, &Theme),
    label: &str,
) {
    for (fg, bg) in TEXT_PAIRS {
        let ratio = contrast_ratio(emitted_rgb(theme.color(fg)), emitted_rgb(theme.color(bg)));
        check.pair(
            mode.text_target,
            Ansi16Pair::Tokens(fg, bg),
            ratio,
            &format!("{label}: {fg:?} on {bg:?}"),
        );
    }
    for (fg, bg) in GRAPHIC_PAIRS.into_iter().chain(MARK_PAIRS) {
        let ratio = contrast_ratio(emitted_rgb(theme.color(fg)), emitted_rgb(theme.color(bg)));
        check.pair(
            3.0,
            Ansi16Pair::Tokens(fg, bg),
            ratio,
            &format!("{label}: {fg:?} on {bg:?} (graphic/mark)"),
        );
    }
    let (fg, bg) = theme.resolved_palette().field_edge_pair();
    let edge = if theme.field_edge() { around } else { theme };
    let ratio = contrast_ratio(emitted_rgb(edge.color(fg)), emitted_rgb(around.color(bg)));
    check.pair(
        3.0,
        Ansi16Pair::FieldEdge,
        ratio,
        &format!("{label}: field edge {fg:?} on {bg:?}"),
    );
}

fn check_tint(check: &mut Check, mode: Mode, theme: &Theme, tint: CardFaceTint) {
    let target = if tint == CardFaceTint::Theme {
        mode.text_target
    } else {
        7.0
    };
    let label = mode.label();
    for (suit, ink) in [
        (Token::CardRed, FaceInk::TwoSuitRed),
        (Token::CardBlack, FaceInk::TwoSuitBlack),
    ] {
        let style = theme.card_face_style(tint, suit);
        let ratio = contrast_ratio(
            emitted_rgb(style.fg.unwrap_or(Color::Reset)),
            emitted_rgb(style.bg.unwrap_or(Color::Reset)),
        );
        let pair = if tint == CardFaceTint::Theme {
            Ansi16Pair::ThemeCardFace { ink }
        } else {
            Ansi16Pair::FixedCardFace { tint, ink }
        };
        check.pair(target, pair, ratio, &format!("{label}: {tint:?} {suit:?}"));
    }
    for suit in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
        let style = theme.card_suit_style(tint, suit, true);
        let ratio = contrast_ratio(
            emitted_rgb(style.fg.unwrap_or(Color::Reset)),
            emitted_rgb(style.bg.unwrap_or(Color::Reset)),
        );
        let ink = FaceInk::FourColor(suit);
        let pair = if tint == CardFaceTint::Theme {
            Ansi16Pair::ThemeCardFace { ink }
        } else {
            Ansi16Pair::FixedCardFace { tint, ink }
        };
        check.pair(
            target,
            pair,
            ratio,
            &format!("{label}: {tint:?} four-color {suit:?}"),
        );
    }
}

#[test]
fn every_ansi16_pair_reaches_target_or_is_a_documented_exception() {
    let mut check = Check {
        hits: [0; ANSI16_EXCEPTIONS.len()],
        failures: Vec::new(),
    };
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            for low in [false, true] {
                let mode = Mode::new(id, vision, low);
                let theme = theme_for(mode);
                for colour in TableColour::ALL {
                    let label = format!("{} {colour:?}", mode.label());
                    let table = theme.with_table(colour);
                    check_theme_tokens(&mut check, mode, (&table, &theme), &label);
                }
                for tint in CardFaceTint::ALL {
                    check_tint(&mut check, mode, &theme, tint);
                }
            }
        }
    }
    check.finish();
}

/// The hues that stand in for a table colour when black and white text both miss 7:1 on it.
fn allowed_felts(colour: TableColour, low_vision_target: bool) -> &'static [Color] {
    match (colour, low_vision_target) {
        (TableColour::Theme, _) => &[],
        (TableColour::Green, _) => &[Color::Green],
        (TableColour::Blue, false) => &[Color::Blue],
        (TableColour::Blue, true) => &[Color::Cyan],
        (TableColour::Red, false) => &[Color::Red],
        (TableColour::Red, true) => &[Color::LightMagenta],
        (TableColour::Grey, _) => &[Color::Gray],
        (TableColour::Brown, _) => &[Color::Yellow],
        (TableColour::Black, _) => &[Color::Black],
    }
}

#[test]
fn a_chosen_table_colour_keeps_its_hue_at_16_colors() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            for low in [false, true] {
                let mode = Mode::new(id, vision, low);
                let theme = theme_for(mode);
                for colour in TableColour::ALL {
                    let felt = theme.with_table(colour).color(Token::Table);
                    let allowed = allowed_felts(colour, mode.text_target >= 7.0);
                    assert!(
                        colour == TableColour::Theme || allowed.contains(&felt),
                        "{} {colour:?} is drawn in {felt:?}",
                        mode.label()
                    );
                }
            }
        }
    }
}

fn named_suit_color(theme: &Theme, tint: CardFaceTint, suit: Suit) -> [u8; 3] {
    let color = theme
        .card_suit_style(tint, suit, true)
        .fg
        .unwrap_or(Color::Reset);
    ansi16_rgb(color).unwrap_or_else(|| panic!("non-named four-color suit {suit:?}: {color:?}"))
}

#[test]
fn every_non_monochrome_four_color_tint_has_four_distinct_named_suits() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL
            .into_iter()
            .filter(|vision| *vision != ColorVision::Monochrome)
        {
            for low in [false, true] {
                let theme = theme_for(Mode::new(id, vision, low));
                for tint in CardFaceTint::ALL {
                    let colors = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs]
                        .map(|suit| named_suit_color(&theme, tint, suit));
                    let mut sorted = colors;
                    sorted.sort_unstable();
                    assert!(
                        sorted.windows(2).all(|pair| pair[0] != pair[1]),
                        "{id:?} {vision:?} low={low} {tint:?}: four-color suits are not four named colors: {colors:?}"
                    );
                }
            }
        }
    }
}
