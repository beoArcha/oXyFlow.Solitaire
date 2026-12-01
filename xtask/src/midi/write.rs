//! MIDI SMF file generation using midly.

use std::fs;
use std::path::Path;

use midly::num::{u4, u7, u15, u24, u28};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

use super::MidiError;
use super::parse::{Part, Score, ScoreEvent, TICKS_PER_QUARTER};

const NOTE_OFF_VELOCITY: u8 = 0;
const CHANNEL_ZERO: u8 = 0;
const MICROSECONDS_PER_MINUTE: u32 = 60_000_000;

fn tempo_event(score: &Score) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::from(0u32),
        kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::from(
            MICROSECONDS_PER_MINUTE / score.tempo,
        ))),
    }
}

fn program_event(program: u8, channel: u8) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::from(0u32),
        kind: TrackEventKind::Midi {
            channel: u4::from(channel),
            message: MidiMessage::ProgramChange {
                program: u7::from(program),
            },
        },
    }
}

fn note_on(pitch: u8, velocity: u8, channel: u8, delta: u32) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::from(delta),
        kind: TrackEventKind::Midi {
            channel: u4::from(channel),
            message: MidiMessage::NoteOn {
                key: u7::from(pitch),
                vel: u7::from(velocity),
            },
        },
    }
}

fn note_off(pitch: u8, channel: u8, delta: u32) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::from(delta),
        kind: TrackEventKind::Midi {
            channel: u4::from(channel),
            message: MidiMessage::NoteOff {
                key: u7::from(pitch),
                vel: u7::from(NOTE_OFF_VELOCITY),
            },
        },
    }
}

fn push_score_event(
    track: &mut Vec<TrackEvent<'static>>,
    event: &ScoreEvent,
    channel: u8,
    pending_delta: &mut u32,
) {
    match event {
        ScoreEvent::Rest { duration_ticks } => *pending_delta += duration_ticks,
        ScoreEvent::Note {
            pitch,
            duration_ticks,
            velocity,
        } => {
            track.push(note_on(*pitch, *velocity, channel, *pending_delta));
            track.push(note_off(*pitch, channel, *duration_ticks));
            *pending_delta = 0;
        }
        ScoreEvent::Chord {
            pitches,
            duration_ticks,
            velocity,
        } => {
            for (index, pitch) in pitches.iter().enumerate() {
                let delta = if index == 0 { *pending_delta } else { 0 };
                track.push(note_on(*pitch, *velocity, channel, delta));
            }
            for (index, pitch) in pitches.iter().enumerate() {
                let delta = if index == 0 { *duration_ticks } else { 0 };
                track.push(note_off(*pitch, channel, delta));
            }
            *pending_delta = 0;
        }
    }
}

fn music_track(program: u8, channel: u8, events: &[ScoreEvent]) -> Vec<TrackEvent<'static>> {
    let mut track = vec![program_event(program, channel)];
    let mut pending_delta = 0;
    for event in events {
        push_score_event(&mut track, event, channel, &mut pending_delta);
    }
    track.push(TrackEvent {
        delta: u28::from(pending_delta),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    track
}

fn legacy_smf(score: &Score) -> Smf<'static> {
    let mut track = vec![tempo_event(score)];
    track.extend(music_track(score.program, CHANNEL_ZERO, &score.events));
    Smf {
        header: Header {
            format: Format::SingleTrack,
            timing: Timing::Metrical(u15::from(TICKS_PER_QUARTER as u16)),
        },
        tracks: vec![track],
    }
}

fn part_track(part: &Part) -> Vec<TrackEvent<'static>> {
    music_track(part.program, part.channel, &part.events)
}

fn parallel_smf(score: &Score) -> Smf<'static> {
    let tempo_track = vec![
        tempo_event(score),
        TrackEvent {
            delta: u28::from(0u32),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        },
    ];
    let mut tracks = vec![tempo_track];
    tracks.extend(score.parts.iter().map(part_track));
    Smf {
        header: Header {
            format: Format::Parallel,
            timing: Timing::Metrical(u15::from(TICKS_PER_QUARTER as u16)),
        },
        tracks,
    }
}

/// Compiles a parsed `Score` into an in-memory MIDI SMF.
pub fn compile_score_to_smf(score: &Score) -> Smf<'static> {
    if score.parts.is_empty() {
        legacy_smf(score)
    } else {
        parallel_smf(score)
    }
}

/// Compiles a parsed score and saves it to the given output path.
pub fn write_midi(score: &Score, out_path: &Path) -> Result<(), MidiError> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|source| MidiError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let smf = compile_score_to_smf(score);
    smf.save(out_path).map_err(|source| MidiError::Write {
        path: out_path.to_path_buf(),
        source,
    })?;
    Ok(())
}
