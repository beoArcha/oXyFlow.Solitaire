//! Text helpers shared across the interface. Widths are measured in terminal cells through Ratatui's
//! own [`Span::width`], so every calculation matches what Ratatui draws, including two-cell wide
//! characters.

use ratatui::text::Span;

/// Display width of `text` in terminal cells, using the same measurement Ratatui draws with.
pub fn width(text: &str) -> usize {
    Span::raw(text).width()
}

/// Display width of a single character in terminal cells.
pub fn char_width(ch: char) -> usize {
    let mut buf = [0u8; 4];
    width(ch.encode_utf8(&mut buf))
}

/// Columns `text` takes in terminal cells, capped at `u16::MAX`.
pub fn columns_of(text: &str) -> u16 {
    u16::try_from(width(text)).unwrap_or(u16::MAX)
}

/// `text` padded on the right with spaces to at least `target` display cells.
pub fn pad_right(text: &str, target: usize) -> String {
    let used = width(text);
    if used >= target {
        return text.to_owned();
    }
    format!("{text}{}", " ".repeat(target - used))
}

/// `text` padded on the left with spaces to at least `target` display cells.
pub fn pad_left(text: &str, target: usize) -> String {
    let used = width(text);
    if used >= target {
        return text.to_owned();
    }
    format!("{}{text}", " ".repeat(target - used))
}

/// Longest prefix of `text` that fits inside `max_width` cells without splitting a wide character.
pub fn take_cells(text: &str, max_width: usize) -> &str {
    if max_width == 0 {
        return "";
    }
    let mut used = 0;
    for (byte, ch) in text.char_indices() {
        let w = char_width(ch);
        if w > 0 && used + w > max_width {
            return &text[..byte];
        }
        used += w;
    }
    text
}

/// Longest suffix of `text` that fits inside `max_width` cells without splitting a wide character.
pub fn take_cells_end(text: &str, max_width: usize) -> &str {
    if max_width == 0 {
        return "";
    }
    let total = width(text);
    if total <= max_width {
        return text;
    }
    let drop = total - max_width;
    let mut dropped = 0;
    for (byte, ch) in text.char_indices() {
        let w = char_width(ch);
        if dropped >= drop && w > 0 {
            return &text[byte..];
        }
        dropped += w;
    }
    ""
}

/// `text` cut to `target` cells without splitting a wide character, filling any leftover cell
/// with spaces so fixed-width columns and frames stay straight.
pub fn fit(text: &str, target: usize) -> String {
    pad_right(take_cells(text, target), target)
}

fn first_char_end(text: &str) -> usize {
    let mut chars = text.char_indices();
    let Some((_, first)) = chars.next() else {
        return 0;
    };
    let mut end = first.len_utf8();
    for (byte, ch) in chars {
        if char_width(ch) > 0 {
            return byte;
        }
        end = byte + ch.len_utf8();
    }
    end
}

fn push_split_token(lines: &mut Vec<String>, mut rest: &str, max_width: usize) {
    while !rest.is_empty() {
        let chunk = take_cells(rest, max_width);
        let split = if chunk.is_empty() {
            first_char_end(rest)
        } else {
            chunk.len()
        };
        lines.push(rest[..split].to_owned());
        rest = &rest[split..];
    }
}

/// Packs `tokens` into rows of at most `max_width` cells; a token wider than `max_width` (such as
/// text without spaces) wraps between characters without splitting a wide character.
pub fn wrap_tokens<'a>(tokens: impl IntoIterator<Item = &'a str>, max_width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if max_width == 0 {
        return lines;
    }
    for token in tokens {
        let token_width = width(token);
        if token_width <= max_width {
            match lines.last_mut() {
                Some(line) if width(line) + 1 + token_width <= max_width => {
                    line.push(' ');
                    line.push_str(token);
                }
                _ => lines.push(token.to_owned()),
            }
        } else {
            push_split_token(&mut lines, token, max_width);
        }
    }
    lines
}

/// Words of `text` packed into rows of at most `max_width` cells; text without spaces wraps
/// between characters without splitting a wide character.
pub fn wrap(text: &str, max_width: usize) -> Vec<String> {
    wrap_tokens(text.split_whitespace(), max_width)
}

const ELLIPSIS: &str = "...";

/// `text` cut to `max_width` cells; a cut text ends with an ASCII ellipsis.
pub fn clip(text: &str, max_width: usize) -> String {
    clip_end(text, max_width, false)
}

/// `text` cut to `max_width` cells, keeping its start: a cut text ends with an ellipsis, one cell
/// of `…` in Unicode mode and the three ASCII dots in ASCII mode. Never splits a wide character.
pub fn clip_end(text: &str, max_width: usize, unicode: bool) -> String {
    let mark = if unicode { "\u{2026}" } else { ELLIPSIS };
    let total = width(text);
    if total <= max_width {
        return text.to_owned();
    }
    let ellipsis = width(mark);
    if max_width == 1 && unicode {
        return mark.to_owned();
    }
    if max_width <= ellipsis {
        return take_cells(text, max_width).to_owned();
    }
    let head = take_cells(text, max_width - ellipsis);
    format!("{head}{mark}")
}

/// `text` cut to `max_width` cells, keeping its end: a cut text starts with an ellipsis, one cell
/// of `…` in Unicode mode and the three ASCII dots in ASCII mode. Never splits a wide character.
pub fn clip_start(text: &str, max_width: usize, unicode: bool) -> String {
    let mark = if unicode { "\u{2026}" } else { ELLIPSIS };
    let total = width(text);
    if total <= max_width {
        return text.to_owned();
    }
    let ellipsis = width(mark);
    if max_width <= ellipsis {
        return take_cells_end(text, max_width).to_owned();
    }
    let tail = take_cells_end(text, max_width - ellipsis);
    format!("{mark}{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_characters_measure_as_two_cells_matching_ratatui() {
        assert_eq!(width("abc"), 3);
        assert_eq!(width("中文"), 4);
        assert_eq!(width("A中B"), 4);
        assert_eq!(columns_of("日本語"), 6);
        assert_eq!(char_width('a'), 1);
        assert_eq!(char_width('中'), 2);
        assert_eq!(width("中文"), Span::raw("中文").width());
    }

    #[test]
    fn padding_uses_display_cells_not_characters() {
        assert_eq!(pad_right("中文", 6), "中文  ");
        assert_eq!(width(&pad_right("中文", 6)), 6);
        assert_eq!(pad_left("中文", 6), "  中文");
        assert_eq!(width(&pad_left("中文", 6)), 6);
        assert_eq!(pad_right("中文测试", 4), "中文测试");
    }

    #[test]
    fn fitting_never_splits_a_wide_character_and_fills_leftover_cell() {
        assert_eq!(fit("中文测试", 5), "中文 ");
        assert_eq!(width(&fit("中文测试", 5)), 5);
        assert_eq!(fit("中文测试", 4), "中文");
        assert_eq!(fit("中文测试", 1), " ");
        assert_eq!(fit("中文测试", 0), "");
    }

    #[test]
    fn words_are_packed_into_rows_and_long_tokens_wrap_between_characters() {
        assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
        assert_eq!(wrap("", 7), Vec::<String>::new());
        assert_eq!(
            wrap("a verylongword b", 4),
            vec!["a", "very", "long", "word", "b"]
        );
    }

    #[test]
    fn unspaced_wide_text_wraps_between_characters_without_splitting() {
        assert_eq!(wrap("中文测试文字", 6), vec!["中文测", "试文字"]);
        assert_eq!(wrap("中文测试文字", 5), vec!["中文", "测试", "文字"]);
        assert_eq!(wrap("中文", 1), vec!["中", "文"]);
    }

    #[test]
    fn a_long_text_ends_with_an_ellipsis() {
        assert_eq!(clip("short", 10), "short");
        assert_eq!(clip("abcdefgh", 6), "abc...");
        assert_eq!(clip("abcdefgh", 2), "ab");
        assert_eq!(clip("abc", 0), "");
    }

    #[test]
    fn a_long_text_keeps_its_start_with_the_ellipsis_of_the_glyph_set() {
        assert_eq!(clip_end("Help · Rules", 20, true), "Help · Rules");
        assert_eq!(clip_end("Help · Rules", 6, true), "Help …");
        assert_eq!(clip_end("Help · Rules", 6, false), "Hel...");
        assert_eq!(clip_end("abcdefgh", 2, false), "ab");
        assert_eq!(clip_end("abcdefgh", 1, true), "\u{2026}");
        assert_eq!(clip_end("abcdefgh", 0, true), "");
    }

    #[test]
    fn clipping_wide_text_never_splits_a_character() {
        assert_eq!(clip_end("中文测试文字", 6, true), "中文…");
        assert!(width(&clip_end("中文测试文字", 6, true)) <= 6);
        assert_eq!(clip_end("中文测试文字", 5, true), "中文…");
        assert_eq!(clip_end("中文测试文字", 6, false), "中...");
        assert_eq!(clip_end("中文测试文字", 3, false), "中");
        assert_eq!(clip_end("中文测试文字", 1, false), "");
        assert_eq!(clip_start("中文测试文字", 6, true), "…文字");
        assert_eq!(clip_start("中文测试文字", 5, true), "…文字");
        assert_eq!(clip_start("中文测试文字", 6, false), "...字");
        assert_eq!(clip_start("中文测试文字", 3, false), "字");
        assert_eq!(clip_start("中文测试文字", 1, false), "");
    }

    #[test]
    fn a_text_that_fits_is_kept_whole() {
        assert_eq!(clip_start("Saved a.json", 40, true), "Saved a.json");
        assert_eq!(clip_start("Saved a.json", 12, false), "Saved a.json");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_one_cell_of_ellipsis_in_unicode() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, true);
        assert_eq!(width(&cut), 40);
        assert!(cut.starts_with('\u{2026}'), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
        assert!(cut.contains("three_blind_mice"), "{cut}");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_three_dots_in_ascii() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, false);
        assert_eq!(width(&cut), 40);
        assert!(cut.starts_with("..."), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
    }

    #[test]
    fn a_width_smaller_than_the_ellipsis_keeps_the_last_cells_without_one() {
        assert_eq!(clip_start("abcdefgh", 2, false), "gh");
        assert_eq!(clip_start("abcdefgh", 1, true), "h");
    }
}
