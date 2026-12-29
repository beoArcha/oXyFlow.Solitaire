//! Compiles a validated [`Sheet`] into Standard MIDI File (format 1, 480 TPQN) bytes.

use midly::num::{u4, u7, u15, u24, u28};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use oxysol_music::DRUM_CHANNEL;

use crate::Sheet;
use crate::bars::resolve::ResolvedEvent;
use crate::headers::{MAX_PITCHED_PARTS, PartDecl};
use crate::timing::TICKS_PER_QUARTER;

/// Microseconds per minute, divided by BPM to produce MIDI Set Tempo microseconds per quarter note.
const MICROSECONDS_PER_MINUTE: u32 = 60_000_000;
/// Zero-based MIDI channels assigned to pitched parts (all channels except [`DRUM_CHANNEL`] and 15).
const PITCHED_CHANNELS: [u8; MAX_PITCHED_PARTS] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14];
/// Standard MIDI clocks per metronome click (one quarter note = 24 clocks).
const MIDI_CLOCKS_PER_CLICK: u8 = 24;
/// Standard number of 32nd notes per MIDI quarter note.
const THIRTY_SECONDS_PER_QUARTER: u8 = 8;

/// Compiles a parsed [`Sheet`] to deterministic Standard MIDI File bytes.
pub fn compile(sheet: &Sheet) -> Vec<u8> {
    let mut tracks = Vec::with_capacity(1 + sheet.parts.len());
    tracks.push(conductor_track(sheet));

    let mut next_channel = 0usize;
    for part in &sheet.parts {
        let channel = if part.role.is_pitched() {
            let ch = PITCHED_CHANNELS.get(next_channel).copied().unwrap_or(0);
            next_channel += 1;
            ch
        } else {
            DRUM_CHANNEL
        };
        tracks.push(part_track(sheet, part, channel));
    }

    let smf = Smf {
        header: Header {
            format: Format::Parallel,
            timing: Timing::Metrical(u15::from(TICKS_PER_QUARTER as u16)),
        },
        tracks,
    };

    let mut bytes = Vec::new();
    match smf.write(&mut bytes) {
        Ok(()) => bytes,
        Err(_) => Vec::new(),
    }
}

fn delta_u28(ticks: u32) -> u28 {
    u28::try_from(ticks).unwrap_or_else(u28::max_value)
}

fn conductor_track(sheet: &Sheet) -> Vec<TrackEvent<'_>> {
    let mut track = vec![
        TrackEvent {
            delta: delta_u28(0),
            kind: TrackEventKind::Meta(MetaMessage::TrackName(sheet.title.as_bytes())),
        },
        TrackEvent {
            delta: delta_u28(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::from(
                MICROSECONDS_PER_MINUTE / u32::from(sheet.tempo),
            ))),
        },
    ];

    if let Some(ts) = sheet.time {
        track.push(TrackEvent {
            delta: delta_u28(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(
                ts.numerator,
                ts.denominator.trailing_zeros() as u8,
                MIDI_CLOCKS_PER_CLICK,
                THIRTY_SECONDS_PER_QUARTER,
            )),
        });
    }

    let mut pending_delta = 0u32;
    if sheet.time.is_some() {
        for name in &sheet.order {
            if let Some(section) = sheet.section(name) {
                track.push(TrackEvent {
                    delta: delta_u28(pending_delta),
                    kind: TrackEventKind::Meta(MetaMessage::Marker(section.name.as_bytes())),
                });
                pending_delta = section.length_ticks;
            }
        }
    } else {
        pending_delta = sheet.total_ticks();
    }

    track.push(TrackEvent {
        delta: delta_u28(pending_delta),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    track
}

fn part_track<'a>(sheet: &'a Sheet, part: &'a PartDecl, channel: u8) -> Vec<TrackEvent<'a>> {
    let mut track = vec![TrackEvent {
        delta: delta_u28(0),
        kind: TrackEventKind::Meta(MetaMessage::TrackName(part.name.as_bytes())),
    }];

    if let Some(program) = part.role.gm_program() {
        track.push(TrackEvent {
            delta: delta_u28(0),
            kind: TrackEventKind::Midi {
                channel: u4::from(channel),
                message: MidiMessage::ProgramChange {
                    program: u7::from(program),
                },
            },
        });
    }

    let mut last_tick = 0u32;
    if sheet.time.is_some() {
        let mut section_base = 0u32;
        for name in &sheet.order {
            let Some(section) = sheet.section(name) else {
                continue;
            };
            if let Some(events) = section.tracks.get(&part.name) {
                emit_events(events, section_base, channel, &mut last_tick, &mut track);
            }
            section_base = section_base.saturating_add(section.length_ticks);
        }
    } else if let Some(events) = sheet.free_tracks.get(&part.name) {
        emit_events(events, 0, channel, &mut last_tick, &mut track);
    }

    let end_delta = sheet.total_ticks().saturating_sub(last_tick);
    track.push(TrackEvent {
        delta: delta_u28(end_delta),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    track
}

fn emit_events(
    events: &[ResolvedEvent],
    base_tick: u32,
    channel: u8,
    last_tick: &mut u32,
    track: &mut Vec<TrackEvent<'_>>,
) {
    let ch = u4::from(channel);
    for event in events {
        let abs_start = base_tick.saturating_add(event.start_tick);
        let on_delta = abs_start.saturating_sub(*last_tick);
        for (idx, &pitch) in event.pitches.iter().enumerate() {
            let delta = if idx == 0 { on_delta } else { 0 };
            track.push(TrackEvent {
                delta: delta_u28(delta),
                kind: TrackEventKind::Midi {
                    channel: ch,
                    message: MidiMessage::NoteOn {
                        key: u7::from(pitch),
                        vel: u7::from(event.velocity),
                    },
                },
            });
        }
        for (idx, &pitch) in event.pitches.iter().enumerate() {
            let delta = if idx == 0 { event.duration_ticks } else { 0 };
            track.push(TrackEvent {
                delta: delta_u28(delta),
                kind: TrackEventKind::Midi {
                    channel: ch,
                    message: MidiMessage::NoteOff {
                        key: u7::from(pitch),
                        vel: u7::from(0),
                    },
                },
            });
        }
        *last_tick = abs_start.saturating_add(event.duration_ticks);
    }
}
