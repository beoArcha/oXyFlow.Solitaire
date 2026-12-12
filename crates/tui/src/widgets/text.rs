//! Text helpers shared by the widgets.

/// Words of `text` packed into rows of at most `width` columns; a longer word gets a row of its own.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

const ELLIPSIS: &str = "...";

/// `text` cut to `width` columns; a cut text ends with an ASCII ellipsis.
pub fn clip(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let kept = width.saturating_sub(ELLIPSIS.len());
    let head: String = text.chars().take(kept).collect();
    if kept == 0 {
        return text.chars().take(width).collect();
    }
    format!("{head}{ELLIPSIS}")
}

/// `text` cut to `width` columns, keeping its start: a cut text ends with an ellipsis, one cell of
/// `…` in Unicode mode and the three ASCII dots in ASCII mode.
pub fn clip_end(text: &str, width: usize, unicode: bool) -> String {
    let mark = if unicode { "\u{2026}" } else { ELLIPSIS };
    let total = text.chars().count();
    if total <= width {
        return text.to_owned();
    }
    let ellipsis = mark.chars().count();
    if width == 1 && unicode {
        return mark.to_owned();
    }
    if width <= ellipsis {
        return text.chars().take(width).collect();
    }
    let head: String = text.chars().take(width - ellipsis).collect();
    format!("{head}{mark}")
}

/// `text` cut to `width` columns, keeping its end: a cut text starts with an ellipsis, one cell of
/// `…` in Unicode mode and the three ASCII dots in ASCII mode.
pub fn clip_start(text: &str, width: usize, unicode: bool) -> String {
    let mark = if unicode { "\u{2026}" } else { ELLIPSIS };
    let total = text.chars().count();
    if total <= width {
        return text.to_owned();
    }
    let ellipsis = mark.chars().count();
    if width <= ellipsis {
        return text.chars().skip(total - width).collect();
    }
    let tail: String = text.chars().skip(total - (width - ellipsis)).collect();
    format!("{mark}{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_packed_into_rows() {
        assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
        assert_eq!(wrap("", 7), Vec::<String>::new());
        assert_eq!(wrap("a verylongword b", 4), vec!["a", "verylongword", "b"]);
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
    fn a_text_that_fits_is_kept_whole() {
        assert_eq!(clip_start("Saved a.json", 40, true), "Saved a.json");
        assert_eq!(clip_start("Saved a.json", 12, false), "Saved a.json");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_one_cell_of_ellipsis_in_unicode() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, true);
        assert_eq!(cut.chars().count(), 40);
        assert!(cut.starts_with('\u{2026}'), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
        assert!(cut.contains("three_blind_mice"), "{cut}");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_three_dots_in_ascii() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, false);
        assert_eq!(cut.chars().count(), 40);
        assert!(cut.starts_with("..."), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
    }

    #[test]
    fn a_width_smaller_than_the_ellipsis_keeps_the_last_cells_without_one() {
        assert_eq!(clip_start("abcdefgh", 2, false), "gh");
        assert_eq!(clip_start("abcdefgh", 1, true), "h");
    }
}
