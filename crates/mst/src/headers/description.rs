//! The `description` header: one sentence about what a piece conveys.

use crate::headers::fields::HeaderState;
use crate::headers::{HDR_DESCRIPTION, SheetKind, take_single_arg};
use crate::problems::{Problem, ProblemKind};
use crate::tokens::{Statement, TokenKind};

/// Minimum length of a `description` header in Unicode scalar values.
const MIN_DESCRIPTION_CHARS: usize = 20;
/// Maximum length of a `description` header in Unicode scalar values.
const MAX_DESCRIPTION_CHARS: usize = 160;

/// A header whose single argument is a double-quoted text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextHeader {
    Title,
    Description,
}

impl TextHeader {
    pub(crate) const fn syntax_error(self) -> ProblemKind {
        match self {
            Self::Title => ProblemKind::InvalidTitleSyntax,
            Self::Description => ProblemKind::InvalidDescriptionSyntax,
        }
    }
}

impl HeaderState {
    pub fn parse_description(&mut self, stmt: &Statement, problems: &mut Vec<Problem>) {
        let Some(val) = take_single_arg(
            &mut self.seen.description,
            HDR_DESCRIPTION,
            stmt,
            problems,
            Some(TextHeader::Description),
        ) else {
            return;
        };
        let TokenKind::Quoted(text) = &val.kind else {
            problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::InvalidDescriptionSyntax,
            ));
            return;
        };
        let found = text.chars().count();
        if (MIN_DESCRIPTION_CHARS..=MAX_DESCRIPTION_CHARS).contains(&found) {
            self.description = Some(text.clone());
        } else {
            problems.push(Problem::new(
                val.line,
                val.column,
                ProblemKind::DescriptionLength {
                    found,
                    min: MIN_DESCRIPTION_CHARS,
                    max: MAX_DESCRIPTION_CHARS,
                },
            ));
        }
    }
}

pub(crate) fn check_description_kind(
    kind: Option<SheetKind>,
    seen: bool,
    problems: &mut Vec<Problem>,
) {
    let Some(kind) = kind else {
        return;
    };
    match (kind, seen) {
        (SheetKind::Music | SheetKind::Win, false) => problems.push(Problem::new(
            1,
            1,
            ProblemKind::DescriptionRequiredForKind {
                kind: kind.as_str(),
            },
        )),
        (SheetKind::Effect, true) => problems.push(Problem::new(
            1,
            1,
            ProblemKind::DescriptionNotAllowedForKind {
                kind: kind.as_str(),
            },
        )),
        _ => {}
    }
}
