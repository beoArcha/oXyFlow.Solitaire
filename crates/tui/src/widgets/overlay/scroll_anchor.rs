//! A place in a wrapped text as a count of its non-blank characters, so the same place survives a
//! new wrap at another width. The count is taken when the player scrolls and is kept over resizes;
//! recomputing it from the rounded row of every resize would let the text creep.

use super::how_to_play::content::Row;

/// Non-blank characters of `text`: every character that is not whitespace.
pub(super) fn non_blank_chars(text: &str) -> usize {
    text.chars().filter(|ch| !ch.is_whitespace()).count()
}

/// Non-blank characters of each row, its lead and its text together.
pub(super) fn counts_of_rows(rows: &[Row]) -> Vec<usize> {
    rows.iter()
        .map(|row| non_blank_chars(&row.lead) + non_blank_chars(&row.text))
        .collect()
}

/// Non-blank characters of each line.
pub(super) fn counts_of_lines(lines: &[String]) -> Vec<usize> {
    lines.iter().map(|line| non_blank_chars(line)).collect()
}

/// The anchor of `offset`: non-blank characters in the rows above it.
pub(super) fn anchor_of(counts: &[usize], offset: usize) -> usize {
    counts[..offset.min(counts.len())].iter().sum()
}

/// The first visible row for `anchor`: the last row that starts at or before it, clamped so the
/// last showing ends inside the text. An anchor of 0 stays at the first row.
pub(super) fn offset_of(counts: &[usize], anchor: usize, view: usize) -> usize {
    if anchor == 0 || counts.is_empty() {
        return 0;
    }
    let mut start = 0_usize;
    let mut row = counts.len() - 1;
    for (index, count) in counts.iter().enumerate() {
        if start > anchor {
            break;
        }
        row = index;
        start += count;
    }
    row.min(counts.len().saturating_sub(view))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::text::wrap;

    fn counts_of(texts: &[&str]) -> Vec<usize> {
        texts.iter().map(|text| non_blank_chars(text)).collect()
    }

    #[test]
    fn offset_zero_has_anchor_zero_and_stays_zero() {
        let counts = counts_of(&["one two", "three"]);
        assert_eq!(anchor_of(&counts, 0), 0);
        assert_eq!(offset_of(&counts, 0, 1), 0);
    }

    #[test]
    fn the_middle_of_a_wrapped_paragraph_keeps_its_place_at_another_width() {
        let text = "one two three four five six seven eight nine";
        let wide: Vec<String> = wrap(text, 12);
        let narrow: Vec<String> = wrap(text, 7);
        let wide_counts = counts_of_lines(&wide);
        let anchor = anchor_of(&wide_counts, 2);
        let at_narrow = offset_of(&counts_of_lines(&narrow), anchor, 2);
        assert!(
            narrow[at_narrow].contains("five") || narrow[at_narrow].contains("four"),
            "{at_narrow}: {:?}",
            narrow[at_narrow]
        );
        assert_eq!(offset_of(&wide_counts, anchor, 2), 2);
    }

    #[test]
    fn blank_rows_do_not_move_the_anchor() {
        let counts = counts_of(&["ab cd", "", "ef", "gh"]);
        assert_eq!(anchor_of(&counts, 3), 6);
        assert_eq!(offset_of(&counts, 6, 1), 3);
        assert_eq!(offset_of(&counts, 4, 1), 2);
    }

    #[test]
    fn the_end_clamps_to_the_last_showing() {
        let counts = counts_of(&["one", "two", "three", "four"]);
        let anchor = anchor_of(&counts, 4);
        assert_eq!(offset_of(&counts, anchor, 2), 2);
        assert_eq!(offset_of(&counts, anchor, 10), 0);
    }

    #[test]
    fn an_empty_text_stays_at_zero() {
        assert_eq!(anchor_of(&[], 3), 0);
        assert_eq!(offset_of(&[], 5, 2), 0);
        let blank = counts_of(&["", "  "]);
        assert_eq!(anchor_of(&blank, 1), 0);
        assert_eq!(offset_of(&blank, 0, 1), 0);
    }

    #[test]
    fn a_row_itself_counts_its_lead_and_its_text_without_blanks() {
        let rows = [
            Row {
                lead: "- ".to_owned(),
                text: "one two".to_owned(),
                kind: super::super::how_to_play::content::Kind::Body,
            },
            Row {
                lead: "    ".to_owned(),
                text: "three".to_owned(),
                kind: super::super::how_to_play::content::Kind::Body,
            },
        ];
        assert_eq!(counts_of_rows(&rows), vec![7, 5]);
    }
}
