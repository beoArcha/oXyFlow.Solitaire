//! Finds card and decision IDs (`T-`, `R-`, `D-`, `O-`, `M-`, `U-`, `BF-`, or `P<phase>-`
//! followed by digits) inside comment text without flagging move codes, key names, MIDI notes, fonts or
//! standards.

/// Returns each card or decision ID found in `comment` in source order.
pub(super) fn find_ids(comment: &str) -> Vec<&str> {
    let bytes = comment.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if let Some(end) = match_id_at(bytes, index) {
            found.push(&comment[index..end]);
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

fn match_id_at(bytes: &[u8], start: usize) -> Option<usize> {
    if start > 0 && is_word(bytes[start - 1]) {
        return None;
    }
    let after_prefix = prefix_end(bytes, start)?;
    if bytes.get(after_prefix) != Some(&b'-') {
        return None;
    }
    let digit_start = after_prefix + 1;
    let digits = bytes[digit_start..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    let end = digit_start + digits;
    (!bytes.get(end).is_some_and(|byte| is_word(*byte))).then_some(end)
}

fn prefix_end(bytes: &[u8], start: usize) -> Option<usize> {
    match bytes[start] {
        b'R' | b'T' | b'D' | b'O' | b'M' | b'U' => Some(start + 1),
        b'B' if bytes.get(start + 1) == Some(&b'F') => Some(start + 2),
        b'P' => {
            let phase_digits = bytes[start + 1..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            (1..=2)
                .contains(&phase_digits)
                .then_some(start + 1 + phase_digits)
        }
        _ => None,
    }
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
