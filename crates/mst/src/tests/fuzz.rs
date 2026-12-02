use oxysol_music::Sequence;

use super::EXAMPLE_SHEET;
use crate::{compile, parse};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn range(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        (self.next() as usize) % upper
    }
}

#[test]
fn random_text_never_panics_and_parsed_sheets_compile() {
    let mut rng = Rng(0x5EED_1234_ABCD_EF01);
    let alphabet: Vec<char> = "mst1 title\"kindmusiceffectwin tags tempo138 4/4 parts lead drums fireworks order intro |<>~*@.:R%#ABCDEFG#b0123456789ksthc r \n\r\t_|"
        .chars()
        .collect();

    for _ in 0..400 {
        let len = rng.range(300);
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let idx = rng.range(alphabet.len());
            s.push(alphabet[idx]);
        }
        if let Ok(sheet) = parse(&s) {
            let bytes = compile(&sheet);
            assert!(Sequence::from_midi(&bytes, 44_100).is_ok());
        }
    }
}

#[test]
fn mutations_of_example_never_panic_and_parsed_sheets_compile() {
    let mut rng = Rng(0xDEAD_BEEF_CAFE_BABE);
    let base: Vec<char> = EXAMPLE_SHEET.chars().collect();
    let inserts: Vec<char> = "|~*@#123490<>pfRCGkshb.\n\"".chars().collect();

    for _ in 0..500 {
        let mut chars = base.clone();
        let edits = 1 + rng.range(5);
        for _ in 0..edits {
            if chars.is_empty() {
                break;
            }
            match rng.range(3) {
                0 => {
                    let pos = rng.range(chars.len());
                    chars.remove(pos);
                }
                1 => {
                    let pos = rng.range(chars.len());
                    let ch = inserts[rng.range(inserts.len())];
                    chars.insert(pos, ch);
                }
                _ => {
                    let pos = rng.range(chars.len());
                    chars[pos] = inserts[rng.range(inserts.len())];
                }
            }
        }
        let mutated: String = chars.into_iter().collect();
        if let Ok(sheet) = parse(&mutated) {
            let bytes = compile(&sheet);
            assert!(Sequence::from_midi(&bytes, 44_100).is_ok());
        }
    }
}
