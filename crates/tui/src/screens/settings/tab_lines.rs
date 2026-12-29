//! The lines of a tab as they are drawn: its rows, the headings above them and the empty lines
//! between sections. The focus counts rows and the scrolling counts lines; this is the bridge.

use oxysol_core::GameFamily;

use super::options::Field;
use super::rules_rows;
use super::season_rows::heading_text;
use super::tab_fields::Section;
use crate::i18n::t;
use crate::settings::seasons::SeasonScope;

/// The heading above a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Heading {
    /// The text of a localization key.
    Text(&'static str),
    /// Whose the seasons below are. The names of their controls stand in the same line.
    Seasons(SeasonScope),
    /// A game family whose rule options stand below; `current` marks the running or saved game.
    Family { family: GameFamily, current: bool },
}

impl Heading {
    pub(super) fn text(self) -> String {
        match self {
            Self::Text(key) => t(key).into_owned(),
            Self::Seasons(scope) => heading_text(scope),
            Self::Family { family, current } => rules_rows::family_heading(family, current),
        }
    }
}

/// One line of a tab's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TabLine {
    Gap,
    Heading(Heading),
    /// The row with this index among the rows of the tab.
    Row(usize, Field),
}

/// The rows of a tab and the lines they are drawn on.
#[derive(Debug)]
pub(super) struct TabLines {
    fields: Vec<Field>,
    lines: Vec<TabLine>,
    starts: Vec<usize>,
}

impl TabLines {
    pub(super) fn new(sections: Vec<Section>) -> Self {
        Self::build(sections, true)
    }

    /// Builds lines with a blank gap only after the first section, keeping later headed sections
    /// together on one screen.
    pub(super) fn with_gap_after_first(sections: Vec<Section>) -> Self {
        Self::build(sections, false)
    }

    fn build(sections: Vec<Section>, gap_between_all: bool) -> Self {
        let mut fields = Vec::new();
        let mut lines = Vec::new();
        let mut starts = Vec::new();
        for (index, section) in sections.into_iter().enumerate() {
            if !lines.is_empty() && (gap_between_all || index == 1) {
                lines.push(TabLine::Gap);
            }
            lines.extend(section.heading.map(TabLine::Heading));
            let first = fields.len();
            for field in section.fields {
                if fields.len() == first {
                    starts.push(first);
                }
                lines.push(TabLine::Row(fields.len(), field));
                fields.push(field);
            }
        }
        Self {
            fields,
            lines,
            starts,
        }
    }

    /// The row index of the first row of each section, headed or not.
    pub(super) fn section_starts(&self) -> &[usize] {
        &self.starts
    }

    pub(super) fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub(super) fn lines(&self) -> &[TabLine] {
        &self.lines
    }

    /// The row drawn on `line`; `None` for a heading and an empty line.
    pub(super) fn row_at(&self, line: usize) -> Option<(usize, Field)> {
        match self.lines.get(line)? {
            TabLine::Row(index, field) => Some((*index, *field)),
            TabLine::Gap | TabLine::Heading(_) => None,
        }
    }

    /// The line of the row `index`.
    pub(super) fn line_of(&self, index: usize) -> usize {
        self.lines
            .iter()
            .position(|line| matches!(line, TabLine::Row(row, _) if *row == index))
            .unwrap_or_default()
    }

    /// The first line that must be seen together with the row on `line`: the heading right above
    /// it, or the row itself.
    pub(super) fn top_of(&self, line: usize) -> usize {
        match line.checked_sub(1).and_then(|above| self.lines.get(above)) {
            Some(TabLine::Heading(_)) => line - 1,
            Some(TabLine::Gap | TabLine::Row(..)) | None => line,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_sections() -> TabLines {
        TabLines::new(vec![
            Section {
                heading: None,
                fields: vec![Field::Theme],
            },
            Section {
                heading: Some(Heading::Text("settings.heading.terminal")),
                fields: vec![Field::Glyphs, Field::Colors],
            },
        ])
    }

    #[test]
    fn sections_are_apart_and_every_row_finds_its_line_and_back() {
        let tab = two_sections();
        assert_eq!(
            tab.lines(),
            [
                TabLine::Row(0, Field::Theme),
                TabLine::Gap,
                TabLine::Heading(Heading::Text("settings.heading.terminal")),
                TabLine::Row(1, Field::Glyphs),
                TabLine::Row(2, Field::Colors),
            ]
        );
        for (index, field) in tab.fields().iter().enumerate() {
            assert_eq!(tab.row_at(tab.line_of(index)), Some((index, *field)));
        }
        assert_eq!(tab.row_at(1), None);
        assert_eq!(tab.row_at(2), None);
    }

    #[test]
    fn the_first_row_of_a_section_is_seen_with_its_heading() {
        let tab = two_sections();
        assert_eq!(tab.top_of(3), 2);
        assert_eq!(tab.top_of(4), 4);
        assert_eq!(tab.top_of(0), 0);
    }

    #[test]
    fn section_starts_name_the_first_row_of_every_group_headed_or_not() {
        let tab = two_sections();
        assert_eq!(tab.section_starts(), [0, 1]);
        let headed = TabLines::new(vec![
            Section {
                heading: Some(Heading::Text("settings.heading.appearance")),
                fields: vec![Field::Theme, Field::Language],
            },
            Section {
                heading: None,
                fields: vec![Field::Glyphs],
            },
        ]);
        assert_eq!(headed.section_starts(), [0, 2]);
    }
}
