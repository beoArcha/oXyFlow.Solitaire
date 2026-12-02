use oxysol_music::Sequence;

use super::EXAMPLE_SHEET;
use crate::{compile, format, parse};

const FREE_CUE: &str = "\
# Free cue comment
mst 1
title \"Blip\"
kind effect
tags interface notice
tempo 120
parts blip
blip E5:16 G5:8
";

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

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.range(i + 1);
            items.swap(i, j);
        }
    }
}

fn collect_comments(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn scramble_whitespace_and_headers(source: &str, rng: &mut Rng) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let mut header_groups: Vec<Vec<&str>> = Vec::new();
    let mut pending_comments: Vec<&str> = Vec::new();
    let mut body_start = lines.len();

    for (idx, &line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('#') {
            pending_comments.push(trimmed);
            continue;
        }
        let first_word = trimmed.split_whitespace().next().unwrap_or("");
        if matches!(
            first_word,
            "mst" | "title" | "kind" | "tags" | "tempo" | "time" | "parts" | "order"
        ) {
            let mut group = std::mem::take(&mut pending_comments);
            group.push(trimmed);
            header_groups.push(group);
        } else {
            body_start = idx;
            break;
        }
    }

    if header_groups.len() > 1 {
        rng.shuffle(&mut header_groups[1..]);
    }

    let mut scrambled_lines: Vec<String> = Vec::new();
    for group in header_groups {
        for line in group {
            scrambled_lines.push(perturb_line_whitespace(line, rng));
        }
    }
    for comment in pending_comments {
        scrambled_lines.push(perturb_line_whitespace(comment, rng));
    }
    for &line in &lines[body_start..] {
        if line.trim().is_empty() {
            continue;
        }
        scrambled_lines.push(perturb_line_whitespace(line, rng));
    }

    let mut out = String::new();
    for line in scrambled_lines {
        if rng.range(3) == 0 {
            out.push_str(if rng.range(2) == 0 { "\n" } else { "\r\n" });
        }
        out.push_str(&line);
        out.push_str(if rng.range(2) == 0 { "\n" } else { "\r\n" });
    }
    out
}

fn perturb_line_whitespace(line: &str, rng: &mut Rng) -> String {
    let trimmed = line.trim();
    if trimmed.starts_with('#') {
        let lead = " ".repeat(rng.range(4));
        let trail = " ".repeat(rng.range(4));
        return format!("{lead}{trimmed}{trail}");
    }
    if trimmed.starts_with("title ") {
        let rest = trimmed.strip_prefix("title ").unwrap_or("");
        let gap = " ".repeat(1 + rng.range(4));
        return format!("title{gap}{rest}");
    }
    let mut result = String::new();
    let lead = if rng.range(3) == 0 {
        " ".repeat(rng.range(3))
    } else {
        String::new()
    };
    result.push_str(&lead);
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    for (idx, tok) in tokens.iter().enumerate() {
        if idx > 0 {
            let spaces = if rng.range(2) == 0 {
                " ".repeat(1 + rng.range(4))
            } else {
                "\t".to_owned()
            };
            result.push_str(&spaces);
        }
        result.push_str(tok);
    }
    result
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
            let formatted = format(&s).expect("parsed sheet must format");
            assert_eq!(format(&formatted).unwrap(), formatted);
            assert_eq!(compile(&parse(&formatted).unwrap()), bytes);
        } else {
            assert!(format(&s).is_err());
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
            let formatted = format(&mutated).expect("parsed mutation must format");
            assert_eq!(format(&formatted).unwrap(), formatted);
            assert_eq!(compile(&parse(&formatted).unwrap()), bytes);
        } else {
            assert!(format(&mutated).is_err());
        }
    }
}

#[test]
fn random_whitespace_and_header_order_preserve_comments_idempotence_and_bytes() {
    let mut rng = Rng(0xCAFE_F00D_1234_5678);
    for source in [EXAMPLE_SHEET, FREE_CUE] {
        let expected_comments = collect_comments(source);
        let expected_bytes = compile(&parse(source).unwrap());

        for _ in 0..50 {
            let scrambled = scramble_whitespace_and_headers(source, &mut rng);
            let before_bytes = compile(&parse(&scrambled).unwrap());
            assert_eq!(before_bytes, expected_bytes);

            let once = format(&scrambled).unwrap();
            let twice = format(&once).unwrap();
            assert_eq!(once, twice);
            assert_eq!(collect_comments(&once), expected_comments);
            assert_eq!(compile(&parse(&once).unwrap()), expected_bytes);
        }
    }
}
