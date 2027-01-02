//! Rule for the ids of music pieces in numbered series.

use oxysol_mst::SheetKind;

const SERIES_SEPARATOR: char = '_';
const ID_DIGITS: usize = 3;
const FIRST_NUMBER: u32 = 1;
const LAST_THREE_DIGIT_NUMBER: u32 = 999;

/// Returns the problem of a game or menu piece whose id breaks the numbered-series rule.
pub(super) fn piece_id_problem(id: &str, kind: SheetKind) -> Option<String> {
    if kind != SheetKind::Music {
        return None;
    }
    let (series, digits) = numbered_parts(id)?;
    let number = digits.parse::<u32>().ok();
    let well_formed = number.is_some_and(|number| {
        series_is_lowercase(series)
            && (FIRST_NUMBER..=LAST_THREE_DIGIT_NUMBER).contains(&number)
            && digits.len() == ID_DIGITS
    });
    (!well_formed).then(|| problem_message(id, series, number))
}

fn numbered_parts(id: &str) -> Option<(&str, &str)> {
    let (series, digits) = id.rsplit_once(SERIES_SEPARATOR)?;
    let all_digits = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    all_digits.then_some((series, digits))
}

fn series_is_lowercase(series: &str) -> bool {
    !series.is_empty() && series == series.to_ascii_lowercase()
}

fn problem_message(id: &str, series: &str, number: Option<u32>) -> String {
    match number {
        Some(number)
            if (FIRST_NUMBER..=LAST_THREE_DIGIT_NUMBER).contains(&number) && !series.is_empty() =>
        {
            let right = format!(
                "{}_{number:0width$}",
                series.to_ascii_lowercase(),
                width = ID_DIGITS
            );
            format!("music id `{id}` in a numbered series must be `{right}`")
        }
        _ => format!(
            "music id `{id}` in a numbered series must be `<series>_<number>` in lower case with a three-digit number from `001`"
        ),
    }
}
