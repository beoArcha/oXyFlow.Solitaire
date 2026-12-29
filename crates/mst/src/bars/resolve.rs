//! Resolution of dynamics, hairpins and ties for one part within a section.

use crate::bars::item::{
    BarItem, BarItemKind, Dynamic, HairpinDir, MAX_MIDI_VELOCITY, MIN_MIDI_VELOCITY,
};
use crate::problems::{Problem, ProblemKind};

/// Maximum duration of a single section in MIDI ticks, guarding against overflow.
pub const MAX_SECTION_TICKS: u32 = 1_000_000;

/// A resolved sounding note or chord in a part timeline, relative to the section start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEvent {
    pub start_tick: u32,
    pub duration_ticks: u32,
    pub pitches: Vec<u8>,
    pub velocity: u8,
}

struct OpenHairpin {
    dir: HairpinDir,
    start: Dynamic,
    start_tick: u32,
    line: usize,
    column: usize,
    indices: Vec<(usize, bool)>,
}

struct OpenTie {
    event_idx: usize,
    sorted_pitches: Vec<u8>,
    target_text: String,
    line: usize,
    column: usize,
}

pub(crate) fn resolve_part_events(
    bars: &[Vec<BarItem>],
    problems: &mut Vec<Problem>,
) -> (Vec<ResolvedEvent>, u32) {
    let mut resolver = Resolver::new();
    for bar in bars {
        for item in bar {
            resolver.apply(item, problems);
        }
    }
    resolver.finish(problems)
}

struct Resolver {
    events: Vec<ResolvedEvent>,
    tick: u32,
    dynamic: Dynamic,
    hairpin: Option<OpenHairpin>,
    tie: Option<OpenTie>,
    overflowed: bool,
}

impl Resolver {
    fn new() -> Self {
        Self {
            events: Vec::new(),
            tick: 0,
            dynamic: Dynamic::F,
            hairpin: None,
            tie: None,
            overflowed: false,
        }
    }

    fn apply(&mut self, item: &BarItem, problems: &mut Vec<Problem>) {
        if self.overflowed {
            return;
        }
        match &item.kind {
            BarItemKind::Mark(next_dyn) => {
                self.close_hairpin(*next_dyn, item.line, item.column, problems);
                self.dynamic = *next_dyn;
            }
            BarItemKind::HairpinStart(dir) => {
                if self.hairpin.is_some() {
                    problems.push(Problem::new(
                        item.line,
                        item.column,
                        ProblemKind::HairpinAlreadyOpen,
                    ));
                } else {
                    self.hairpin = Some(OpenHairpin {
                        dir: *dir,
                        start: self.dynamic,
                        start_tick: self.tick,
                        line: item.line,
                        column: item.column,
                        indices: Vec::new(),
                    });
                }
            }
            BarItemKind::Rest { duration_ticks } => {
                if let Some(tie) = self.tie.take() {
                    problems.push(Problem::new(
                        item.line,
                        item.column,
                        ProblemKind::TieHitsRest {
                            target: tie.target_text,
                        },
                    ));
                }
                self.advance_tick(*duration_ticks, item.line, item.column, problems);
            }
            BarItemKind::Sound {
                pitches,
                target_text,
                duration_ticks,
                tied,
                count,
                explicit_velocity,
            } => {
                for _ in 0..*count {
                    self.push_sound(
                        SoundStep {
                            pitches,
                            target_text,
                            duration_ticks: *duration_ticks,
                            tied: *tied,
                            explicit_velocity: *explicit_velocity,
                            line: item.line,
                            column: item.column,
                        },
                        problems,
                    );
                }
            }
        }
    }

    fn push_sound(&mut self, step: SoundStep<'_>, problems: &mut Vec<Problem>) {
        let sorted = canonical_pitches(step.pitches);
        if let Some(tie) = self.tie.take() {
            if tie.sorted_pitches == sorted {
                if let Some(event) = self.events.get_mut(tie.event_idx) {
                    match event.duration_ticks.checked_add(step.duration_ticks) {
                        Some(sum) => event.duration_ticks = sum,
                        None => self.flag_overflow(step.line, step.column, problems),
                    }
                }
                if step.tied {
                    self.tie = Some(OpenTie {
                        line: step.line,
                        column: step.column,
                        ..tie
                    });
                }
                self.advance_tick(step.duration_ticks, step.line, step.column, problems);
                return;
            }
            problems.push(Problem::new(
                step.line,
                step.column,
                ProblemKind::TiePitchMismatch {
                    expected: tie.target_text,
                    found: step.target_text.to_owned(),
                },
            ));
        }

        let start_tick = self.tick;
        self.advance_tick(step.duration_ticks, step.line, step.column, problems);
        let velocity = step
            .explicit_velocity
            .unwrap_or_else(|| self.dynamic.velocity());
        let event_idx = self.events.len();
        self.events.push(ResolvedEvent {
            start_tick,
            duration_ticks: step.duration_ticks,
            pitches: step.pitches.to_vec(),
            velocity,
        });
        if let Some(hp) = self.hairpin.as_mut() {
            hp.indices
                .push((event_idx, step.explicit_velocity.is_some()));
        }
        if step.tied {
            self.tie = Some(OpenTie {
                event_idx,
                sorted_pitches: sorted,
                target_text: step.target_text.to_owned(),
                line: step.line,
                column: step.column,
            });
        }
    }

    fn close_hairpin(
        &mut self,
        target: Dynamic,
        line: usize,
        column: usize,
        problems: &mut Vec<Problem>,
    ) {
        let Some(hp) = self.hairpin.take() else {
            return;
        };
        let valid_dir = match hp.dir {
            HairpinDir::Crescendo => target.velocity() > hp.start.velocity(),
            HairpinDir::Diminuendo => target.velocity() < hp.start.velocity(),
        };
        if !valid_dir {
            problems.push(Problem::new(
                line,
                column,
                ProblemKind::HairpinWrongDirection {
                    direction: hp.dir.symbol(),
                    from: hp.start.name(),
                    to: target.name(),
                },
            ));
            return;
        }
        if hp.indices.is_empty() {
            problems.push(Problem::new(hp.line, hp.column, ProblemKind::EmptyHairpin));
            return;
        }
        let start = i64::from(hp.start.velocity());
        let end = i64::from(target.velocity());
        let span = self.tick.saturating_sub(hp.start_tick);
        for &(event_idx, has_explicit) in &hp.indices {
            if has_explicit {
                continue;
            }
            if let Some(event) = self.events.get_mut(event_idx) {
                let elapsed = event.start_tick.saturating_sub(hp.start_tick);
                event.velocity = interpolate_velocity(start, end, elapsed, span);
            }
        }
    }

    fn advance_tick(
        &mut self,
        delta: u32,
        line: usize,
        column: usize,
        problems: &mut Vec<Problem>,
    ) {
        match self.tick.checked_add(delta) {
            Some(next) if next <= MAX_SECTION_TICKS => self.tick = next,
            _ => self.flag_overflow(line, column, problems),
        }
    }

    fn flag_overflow(&mut self, line: usize, column: usize, problems: &mut Vec<Problem>) {
        if !self.overflowed {
            self.overflowed = true;
            problems.push(Problem::new(line, column, ProblemKind::DurationOverflow));
        }
    }

    fn finish(self, problems: &mut Vec<Problem>) -> (Vec<ResolvedEvent>, u32) {
        if let Some(hp) = self.hairpin {
            problems.push(Problem::new(
                hp.line,
                hp.column,
                ProblemKind::UnclosedHairpin,
            ));
        }
        if let Some(tie) = self.tie {
            problems.push(Problem::new(
                tie.line,
                tie.column,
                ProblemKind::UnclosedTie {
                    target: tie.target_text,
                },
            ));
        }
        (self.events, self.tick)
    }
}

struct SoundStep<'a> {
    pitches: &'a [u8],
    target_text: &'a str,
    duration_ticks: u32,
    tied: bool,
    explicit_velocity: Option<u8>,
    line: usize,
    column: usize,
}

/// Velocity `elapsed` ticks into a hairpin that reaches `target` after `span` ticks.
fn interpolate_velocity(start: i64, target: i64, elapsed: u32, span: u32) -> u8 {
    let vel = start + (target - start) * i64::from(elapsed) / i64::from(span.max(1));
    vel.clamp(i64::from(MIN_MIDI_VELOCITY), i64::from(MAX_MIDI_VELOCITY)) as u8
}

fn canonical_pitches(pitches: &[u8]) -> Vec<u8> {
    let mut sorted = pitches.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
}
