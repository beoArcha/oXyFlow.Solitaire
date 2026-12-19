use oxysol_core::Suit;

use super::{Theme, ThemeId, Token};
use crate::caps::ColorDepth;
use crate::settings::{CardFaceTint, ColorVision, TableColour};

fn mix(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

fn hash_theme(hash: &mut u64, theme: &Theme) {
    let (fg, bg) = theme.default_rgb();
    mix(hash, &fg);
    mix(hash, &bg);
    mix(hash, &[u8::from(theme.field_edge())]);
    for token in Token::ALL {
        mix(hash, format!("{:?}", theme.color(token)).as_bytes());
        let style = theme.style(token, Token::Background);
        mix(hash, format!("{style:?}").as_bytes());
    }
    mix(hash, format!("{:?}", theme.base()).as_bytes());
    mix(hash, format!("{:?}", theme.surface()).as_bytes());
    mix(hash, format!("{:?}", theme.focus()).as_bytes());
    mix(hash, format!("{:?}", theme.active_tab()).as_bytes());
    mix(hash, format!("{:?}", theme.focused_button()).as_bytes());
    for tint in CardFaceTint::ALL {
        for suit in [Token::CardRed, Token::CardBlack] {
            mix(
                hash,
                format!("{:?}", theme.card_face_style(tint, suit)).as_bytes(),
            );
        }
        for suit in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
            mix(
                hash,
                format!("{:?}", theme.card_suit_style(tint, suit, true)).as_bytes(),
            );
        }
    }
    for colour in [TableColour::Green, TableColour::Blue] {
        let table = theme.with_table(colour);
        for token in Token::ALL {
            mix(hash, format!("{:?}", table.color(token)).as_bytes());
        }
    }
}

fn golden(depth: ColorDepth) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            for low in [false, true] {
                let theme = Theme::new(id, depth)
                    .with_color_vision(vision)
                    .with_low_vision(low);
                hash_theme(&mut hash, &theme);
            }
        }
    }
    hash
}

#[test]
fn true_color_and_256_color_output_keeps_its_known_hash() {
    assert_eq!(golden(ColorDepth::TrueColor), 0xb4f4_c5f7_73f3_967b);
    assert_eq!(golden(ColorDepth::Ansi256), 0x1d5d_c484_8d60_810f);
}
