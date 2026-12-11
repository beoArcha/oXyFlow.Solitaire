//! Matching of the paths on a card's `Files` line. `*` and `?` match inside one path segment,
//! `**` matches any number of whole segments, zero included, and one `{a,b,…}` group in a
//! segment expands to its alternatives in turn.

pub fn matches(pattern: &str, path: &str) -> bool {
    expand(pattern).iter().any(|expanded| {
        let pattern: Vec<&str> = expanded.split('/').collect();
        let path: Vec<&str> = path.split('/').collect();
        segments_match(&pattern, &path)
    })
}

fn expand(pattern: &str) -> Vec<String> {
    let Some(open) = pattern.find('{') else {
        return vec![pattern.to_owned()];
    };
    let Some(close_offset) = pattern[open..].find('}') else {
        return vec![pattern.to_owned()];
    };
    let close = open + close_offset;
    pattern[open + 1..close]
        .split(',')
        .flat_map(|alternative| {
            let joined = format!(
                "{}{}{}",
                &pattern[..open],
                alternative,
                &pattern[close + 1..]
            );
            expand(&joined)
        })
        .collect()
}

fn segments_match(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| segments_match(rest, &path[skip..])),
        Some((segment, rest)) => path.split_first().is_some_and(|(first, tail)| {
            wildcard(segment.as_bytes(), first.as_bytes()) && segments_match(rest, tail)
        }),
    }
}

fn wildcard(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((&b'*', rest)) => (0..=text.len()).any(|skip| wildcard(rest, &text[skip..])),
        Some((&b'?', rest)) => text
            .split_first()
            .is_some_and(|(_, tail)| wildcard(rest, tail)),
        Some((literal, rest)) => text
            .split_first()
            .is_some_and(|(first, tail)| first == literal && wildcard(rest, tail)),
    }
}
