//! The `time` signature grammar and the rules that tie `time` and `order` to the sheet kind.

use crate::headers::{HDR_ORDER, SheetKind, TimeSignature, is_plain_digits};
use crate::problems::{Problem, ProblemKind};

pub(super) fn check_time_and_order(
    kind: Option<SheetKind>,
    seen_time: bool,
    seen_order: bool,
    problems: &mut Vec<Problem>,
) {
    match (kind, seen_time, seen_order) {
        (Some(SheetKind::Effect) | None, false, true) => {
            problems.push(Problem::new(1, 1, ProblemKind::OrderWithoutTime));
        }
        (Some(SheetKind::Effect), true, false) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::MissingHeader { name: HDR_ORDER },
            ));
        }
        (Some(k @ (SheetKind::Music | SheetKind::Win)), false, has_order) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::TimeRequiredForKind { kind: k.as_str() },
            ));
            if !has_order {
                problems.push(Problem::new(
                    1,
                    1,
                    ProblemKind::MissingHeader { name: HDR_ORDER },
                ));
            }
        }
        (Some(SheetKind::Music | SheetKind::Win) | None, true, false) => {
            problems.push(Problem::new(
                1,
                1,
                ProblemKind::MissingHeader { name: HDR_ORDER },
            ));
        }
        _ => {}
    }
}

pub(super) fn parse_time_sig(s: &str) -> Option<TimeSignature> {
    let (num_str, den_str) = s.split_once('/')?;
    if !is_plain_digits(num_str) || !is_plain_digits(den_str) {
        return None;
    }
    let numerator = num_str.parse::<u8>().ok().filter(|&n| n >= 1)?;
    let denominator = den_str
        .parse::<u8>()
        .ok()
        .filter(|&d| matches!(d, 1 | 2 | 4 | 8 | 16 | 32))?;
    Some(TimeSignature {
        numerator,
        denominator,
    })
}
