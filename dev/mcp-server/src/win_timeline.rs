//! Joins a win celebration's frame timing from the bridge with the piece timeline from `xtask`.

mod runner;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::offered::OfferedWin;

pub(crate) use runner::run_xtask_timeline;

#[derive(Debug, Deserialize)]
struct WireTimeline {
    length_ms: u64,
    tempo: u64,
    bar_count: u64,
    time: Value,
    sections: Vec<WireSection>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct WireSection {
    name: String,
    start_ms: u64,
    end_ms: u64,
    bars: Vec<WireBar>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct WireBar {
    bar: u64,
    section_bar: u64,
    start_ms: u64,
    end_ms: u64,
    beats: u64,
    #[serde(default)]
    parts: Vec<String>,
}

struct BarSpan<'a> {
    section: &'a str,
    bar: &'a WireBar,
}

#[derive(Serialize)]
struct Moment {
    section: Option<String>,
    bar: Option<u64>,
    section_bar: Option<u64>,
    beat: Option<u64>,
    parts: Vec<String>,
    music_done: bool,
}

/// Combines bridge frame metadata with the `xtask` piece timeline on one millisecond axis.
pub(crate) fn join_win_timeline(
    win: &OfferedWin,
    timeline: &Value,
    at_ms: Option<u64>,
) -> Result<Value, String> {
    let parsed: WireTimeline = serde_json::from_value(timeline.clone())
        .map_err(|err| format!("timeline JSON is invalid: {err}"))?;
    let bars: Vec<BarSpan<'_>> = parsed
        .sections
        .iter()
        .flat_map(|section| {
            section.bars.iter().map(|bar| BarSpan {
                section: &section.name,
                bar,
            })
        })
        .collect();
    let frames = build_frames(win, &bars, parsed.length_ms);
    let last_frame = frames.last().cloned().unwrap_or(Value::Null);
    let mut payload = json!({
        "id": win.id,
        "title": win.title,
        "family": win.family,
        "frame_count": win.frames,
        "animation_duration_ms": win.duration_ms,
        "music_length_ms": parsed.length_ms,
        "tempo": parsed.tempo,
        "time": parsed.time,
        "bar_count": parsed.bar_count,
        "last_frame": last_frame,
        "frames": frames,
        "sections": parsed.sections,
    });
    if let Some(ms) = at_ms
        && let Some(object) = payload.as_object_mut()
    {
        object.insert(
            "at".to_owned(),
            build_moment(win, &bars, parsed.length_ms, ms),
        );
    }
    Ok(payload)
}

fn build_frames(win: &OfferedWin, bars: &[BarSpan<'_>], length_ms: u64) -> Vec<Value> {
    let starts: Vec<u64> = (0..win.frames)
        .map(|index| frame_start_ms(index, win.frames, win.duration_ms))
        .collect();
    starts
        .iter()
        .enumerate()
        .map(|(index, &start_ms)| {
            let end_ms = starts
                .get(index + 1)
                .copied()
                .unwrap_or_else(|| length_ms.max(start_ms));
            let moment = locate_ms(bars, start_ms, length_ms);
            json!({
                "frame": index,
                "start_ms": start_ms,
                "end_ms": end_ms,
                "section": moment.section,
                "bar": moment.bar,
                "section_bar": moment.section_bar,
                "beat": moment.beat,
                "parts": moment.parts,
                "music_done": moment.music_done,
            })
        })
        .collect()
}

fn build_moment(win: &OfferedWin, bars: &[BarSpan<'_>], length_ms: u64, ms: u64) -> Value {
    let (frame, animation_done) = frame_at_ms(win.frames, win.duration_ms, ms);
    let moment = locate_ms(bars, ms, length_ms);
    json!({
        "ms": ms,
        "frame": frame,
        "animation_done": animation_done,
        "music_done": moment.music_done,
        "section": moment.section,
        "bar": moment.bar,
        "section_bar": moment.section_bar,
        "beat": moment.beat,
        "parts": moment.parts,
    })
}

fn frame_start_ms(index: usize, frame_count: usize, duration_ms: u64) -> u64 {
    if frame_count <= 1 || index == 0 {
        return 0;
    }
    let last = (frame_count - 1) as u128;
    let num = (index as u128) * u128::from(duration_ms);
    u64::try_from(num.div_ceil(last)).unwrap_or(u64::MAX)
}

fn frame_at_ms(frame_count: usize, duration_ms: u64, ms: u64) -> (usize, bool) {
    let last = frame_count.saturating_sub(1);
    if frame_count <= 1 || duration_ms == 0 || ms >= duration_ms {
        return (last, true);
    }
    let index = (u128::from(ms) * (last as u128)) / u128::from(duration_ms);
    let clamped = usize::try_from(index).unwrap_or(last).min(last);
    (clamped, false)
}

fn locate_ms(bars: &[BarSpan<'_>], ms: u64, length_ms: u64) -> Moment {
    let ended = Moment {
        section: None,
        bar: None,
        section_bar: None,
        beat: None,
        parts: Vec::new(),
        music_done: true,
    };
    if ms >= length_ms {
        return ended;
    }
    let Some(span) = bars
        .iter()
        .find(|span| span.bar.start_ms <= ms && ms < span.bar.end_ms)
    else {
        return ended;
    };
    Moment {
        section: Some(span.section.to_owned()),
        bar: Some(span.bar.bar),
        section_bar: Some(span.bar.section_bar),
        beat: Some(beat_in_bar(span.bar, ms)),
        parts: span.bar.parts.clone(),
        music_done: false,
    }
}

fn beat_in_bar(bar: &WireBar, ms: u64) -> u64 {
    let span = bar.end_ms.saturating_sub(bar.start_ms);
    if span == 0 || bar.beats == 0 {
        return 1;
    }
    let offset = u128::from(ms.saturating_sub(bar.start_ms));
    let idx = (offset * u128::from(bar.beats)) / u128::from(span);
    u64::try_from(idx)
        .unwrap_or(0)
        .saturating_add(1)
        .min(bar.beats)
}

#[cfg(test)]
mod tests;
