//! Animated SVGs built frame by frame using the shared `oxysol_snapshot` renderer.

use oxysol_snapshot::{Grid, Options, render_document, render_span};

const MERGE_GAP: usize = 6;

pub struct Frame {
    pub grid: Grid,
    pub millis: u32,
}

pub fn animation(frames: &[Frame], label: &str) -> Option<String> {
    let first = frames.first()?;
    let options = Options {
        title: Some(label.to_owned()),
        ..Options::default()
    };
    let total: u32 = frames.iter().map(|frame| frame.millis).sum();
    let mut body = String::new();
    for y in 0..first.grid.height {
        body.push_str(&render_span(
            &first.grid,
            y,
            0,
            usize::from(first.grid.width),
            false,
            &options,
        ));
    }
    let mut css = String::new();
    let mut elapsed = first.millis;
    for (index, pair) in frames.windows(2).enumerate() {
        let number = index + 1;
        let [before, after] = pair else { continue };
        let spans = changed_spans(&before.grid, &after.grid);
        if !spans.is_empty() {
            body.push_str(&format!(
                "<g class=\"d\" style=\"animation-name:k{number}\">"
            ));
            for (y, start, end) in spans {
                body.push_str(&render_span(&after.grid, y, start, end, true, &options));
            }
            body.push_str("</g>");
            css.push_str(&keyframes(number, elapsed, total));
        }
        elapsed += after.millis;
    }
    let style = format!(
        ".d{{visibility:hidden;animation-duration:{total}ms;animation-iteration-count:infinite;animation-timing-function:step-end}}@media (prefers-reduced-motion:reduce){{.d{{animation:none;visibility:visible}}}}{css}"
    );
    Some(render_document(&first.grid, &style, &body, &options))
}

fn keyframes(number: usize, start: u32, total: u32) -> String {
    let at = f64::from(start) * 100.0 / f64::from(total);
    format!(
        "@keyframes k{number}{{0%,{before:.3}%{{visibility:hidden}}{at:.3}%,100%{{visibility:visible}}}}",
        before = (at - 0.001).max(0.0),
    )
}

/// The cells to paint again, one more at the end of each span: a wide character covers two cells, and
/// the grid names only the first, so the second half of an old one would stay.
fn changed_spans(before: &Grid, after: &Grid) -> Vec<(u16, usize, usize)> {
    let mut spans = Vec::new();
    for y in 0..after.height {
        let (old, new) = (before.row(y), after.row(y));
        let mut current: Option<(usize, usize)> = None;
        for x in 0..new.len() {
            if old.get(x) == new.get(x) {
                continue;
            }
            current = match current {
                Some((start, end)) if x < end + MERGE_GAP => Some((start, x + 1)),
                Some(done) => {
                    spans.push((y, done.0, done.1 + 1));
                    Some((x, x + 1))
                }
                None => Some((x, x + 1)),
            };
        }
        if let Some((start, end)) = current {
            spans.push((y, start, (end + 1).min(new.len())));
        }
    }
    spans
}
