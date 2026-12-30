//! The clipboard contract and the shared format for a copied deal (`<variant_slug> <seed>`).
//! The application (`oxysol`) implements [`Clipboard`]; the TUI only asks to copy text and
//! announces the result.

use oxysol_core::Variant;
use thiserror::Error;

/// A decimal seed with an optional game variant parsed from a copied deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedDeal {
    pub variant: Option<Variant>,
    pub seed: u64,
}

/// Why text is not a valid seed or copied deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealError {
    Empty,
    NotNumeric,
    OutOfRange,
}

impl DealError {
    /// Localization key of the message shown under the seed field.
    pub const fn message_key(self) -> &'static str {
        match self {
            DealError::Empty => "menu.seed.error_empty",
            DealError::NotNumeric => "menu.seed.error_not_numeric",
            DealError::OutOfRange => "menu.seed.error_out_of_range",
        }
    }
}

/// Longest copied deal or seed text accepted from the field or the clipboard.
pub const MAX_DEAL_TEXT: usize = 64;

/// Formats `variant` and `seed` as one short, language-independent line players can share.
pub fn format_deal(variant: Variant, seed: u64) -> String {
    format!("{} {seed}", variant.spec().name)
}

/// Parses a plain decimal seed or a copied `<variant_slug> <seed>` line.
pub fn parse_deal(text: &str) -> Result<ParsedDeal, DealError> {
    if text.chars().count() > MAX_DEAL_TEXT {
        return Err(DealError::NotNumeric);
    }
    if text.chars().any(char::is_control) || text.chars().any(|c| c.is_whitespace() && c != ' ') {
        return Err(DealError::NotNumeric);
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(DealError::Empty);
    }
    let mut parts = trimmed.split_whitespace();
    let Some(first) = parts.next() else {
        return Err(DealError::Empty);
    };
    let Some(second) = parts.next() else {
        let seed = parse_digits(first)?;
        return Ok(ParsedDeal {
            variant: None,
            seed,
        });
    };
    if parts.next().is_some() {
        return Err(DealError::NotNumeric);
    }
    let Some(variant) = Variant::from_slug(first) else {
        return Err(DealError::NotNumeric);
    };
    let seed = parse_digits(second)?;
    Ok(ParsedDeal {
        variant: Some(variant),
        seed,
    })
}

/// Whether `text` is a valid prefix of a `<variant_slug> <seed>` deal (ASCII case-insensitive),
/// used to accept non-bracketed single-key pastes without flashing errors or losing digits.
pub fn is_deal_prefix(text: &str) -> bool {
    if text.is_empty() || text.starts_with(char::is_whitespace) {
        return false;
    }
    if let Some((slug, rest)) = text.split_once(' ') {
        return Variant::from_slug(slug).is_some()
            && rest.bytes().all(|byte| byte.is_ascii_digit());
    }
    let lower = text.to_ascii_lowercase();
    Variant::ALL.into_iter().any(|variant| {
        let rules = variant.rules();
        rules.key().to_ascii_lowercase().starts_with(&lower)
            || rules
                .facts()
                .aliases
                .iter()
                .any(|alias| alias.to_ascii_lowercase().starts_with(&lower))
    })
}

fn parse_digits(text: &str) -> Result<u64, DealError> {
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(DealError::NotNumeric);
    }
    text.parse::<u64>().map_err(|_| DealError::OutOfRange)
}

/// Why a copy failed. The text is never lost: the screen that asked also shows it.
#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("no clipboard is available")]
    Unavailable,
    #[error("the text could not be sent to the clipboard")]
    Io(#[from] std::io::Error),
}

/// Copies text to the system clipboard. Implementations must never block for long and never
/// fail the game.
pub trait Clipboard {
    /// Puts `text` on the clipboard.
    fn copy(&mut self, text: &str) -> Result<(), ClipboardError>;
}

/// A clipboard that is never there: every copy fails with [`ClipboardError::Unavailable`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NullClipboard;

impl Clipboard for NullClipboard {
    fn copy(&mut self, _text: &str) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_null_clipboard_always_fails() {
        assert!(matches!(
            NullClipboard.copy("42"),
            Err(ClipboardError::Unavailable)
        ));
    }

    #[test]
    fn every_variant_deal_round_trips_through_its_stable_slug_and_prefixes() {
        for variant in Variant::ALL {
            for seed in [0, 42, u64::MAX] {
                let line = format_deal(variant, seed);
                assert_eq!(line, format!("{} {seed}", variant.rules().key()));
                assert_eq!(
                    parse_deal(&line),
                    Ok(ParsedDeal {
                        variant: Some(variant),
                        seed,
                    }),
                    "{variant:?}"
                );
                for (end, _) in line.char_indices().skip(1).chain([(line.len(), ' ')]) {
                    assert!(
                        is_deal_prefix(&line[..end]),
                        "{variant:?}: prefix {:?}",
                        &line[..end]
                    );
                }
            }
        }
    }

    #[test]
    fn deal_parsing_accepts_aliases_and_case_and_refuses_broken_text() {
        assert_eq!(
            parse_deal("  Klondike_3  007 "),
            Ok(ParsedDeal {
                variant: Some(Variant::Klondike(oxysol_core::DrawCount::Three)),
                seed: 7,
            })
        );
        assert_eq!(
            parse_deal("42"),
            Ok(ParsedDeal {
                variant: None,
                seed: 42,
            })
        );
        assert_eq!(parse_deal(""), Err(DealError::Empty));
        assert_eq!(parse_deal("   "), Err(DealError::Empty));
        assert_eq!(parse_deal("-1"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf x"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf 1 2"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("not_a_game 1"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf\n42"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf 42\ngolf 1"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf\t42"), Err(DealError::NotNumeric));
        assert_eq!(parse_deal("golf\0 42"), Err(DealError::NotNumeric));
        assert_eq!(
            parse_deal(&format!("golf {}", "0".repeat(60))),
            Err(DealError::NotNumeric)
        );
        assert_eq!(
            parse_deal("golf 18446744073709551616"),
            Err(DealError::OutOfRange)
        );
        assert!(!is_deal_prefix(""));
        assert!(!is_deal_prefix(" golf 1"));
        assert!(!is_deal_prefix("not_a_game"));
        assert!(is_deal_prefix("spider_"));
    }
}
