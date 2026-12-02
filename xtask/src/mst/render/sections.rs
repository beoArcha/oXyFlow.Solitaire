//! Where each section of a sheet starts and ends in samples.

use oxysol_mst::{Sheet, TICKS_PER_QUARTER};

use super::SAMPLE_RATE;

const MICROSECONDS_PER_MINUTE: u64 = 60_000_000;
const MICROS_PER_SECOND: u128 = 1_000_000;

#[derive(Debug, Clone)]
pub(super) struct SectionRange {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

pub(super) fn section_ranges(sheet: &Sheet) -> Vec<SectionRange> {
    if sheet.time.is_none() {
        return Vec::new();
    }
    let tempo_micros = MICROSECONDS_PER_MINUTE / u64::from(sheet.tempo);
    let ticks_per_beat = u64::from(TICKS_PER_QUARTER);
    let mut tick = 0u64;
    let mut ranges = Vec::with_capacity(sheet.order.len());
    for name in &sheet.order {
        let Some(section) = sheet.section(name) else {
            continue;
        };
        let start = tick_to_sample(tick, tempo_micros, ticks_per_beat);
        tick = tick.saturating_add(u64::from(section.length_ticks));
        let end = tick_to_sample(tick, tempo_micros, ticks_per_beat);
        ranges.push(SectionRange {
            name: section.name.clone(),
            start,
            end,
        });
    }
    ranges
}

fn tick_to_sample(tick: u64, tempo_micros: u64, ticks_per_beat: u64) -> usize {
    let divisor = u128::from(ticks_per_beat) * MICROS_PER_SECOND;
    let elapsed = u128::from(tick) * u128::from(tempo_micros);
    let samples = (elapsed * u128::from(SAMPLE_RATE) + divisor / 2) / divisor;
    usize::try_from(samples).unwrap_or(usize::MAX)
}
