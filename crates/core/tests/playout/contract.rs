//! One playout per game: the contract checks, the forced finish and the move kinds a variant plays.

use std::collections::BTreeSet;

use oxysol_core::{
    DrawCount, FreeCellRules, GameFamily, GameOptions, Move, PileRef, PileSnapshot, PyramidRules,
    ScorpionRules, Session, SplitMix64, SuitCount, Variant, YukonRules,
};

use super::kinds::{MoveKind, pinned_kinds};
use super::options::option_sets;

/// Seeds `0..BASE_SEEDS` are played for every variant.
const BASE_SEEDS: u64 = 1;
/// The first step count that reaches every pinned kind: Klondike Draw 3 plays Foundation-Tableau
/// first at step 35 (zero-based) on seed 0.
const MAX_STEPS: usize = 36;
const PROBE_EVERY: usize = 5;
const PROBES_DRAWN: usize = 32;
const PROBES_KEPT: usize = 8;
const COUNTS: [u8; 6] = [0, 1, 2, 3, 13, 255];
const MISSING: [PileRef; 4] = [
    PileRef::Tableau(250),
    PileRef::Foundation(250),
    PileRef::Cell(250),
    PileRef::Pyramid {
        row: 200,
        index: 200,
    },
];

#[derive(Debug, Default)]
struct VariantStats {
    games: usize,
    steps: usize,
    finishes: usize,
}

struct Check<'a> {
    label: &'a str,
    track: bool,
    coverage: &'a mut BTreeSet<MoveKind>,
    stats: &'a mut VariantStats,
    counted: bool,
}

pub fn run_family(family: GameFamily) {
    let variants = variants_of(family);
    assert!(!variants.is_empty(), "{family:?} has no variant");
    for variant in variants {
        let stats = run_variant(variant);
        println!(
            "{variant:?}: games={} steps={} finishes={}",
            stats.games, stats.steps, stats.finishes
        );
    }
}

fn run_variant(variant: Variant) -> VariantStats {
    let mut stats = VariantStats::default();
    let mut coverage = BTreeSet::new();
    let sets = option_sets(variant);
    for seed in seeds_for(variant) {
        for &options in &sets {
            check_variant_and_seed(variant, options, seed, &mut coverage, &mut stats);
        }
    }
    let expected: BTreeSet<MoveKind> = pinned_kinds(variant).iter().copied().collect();
    assert_eq!(
        coverage, expected,
        "{variant:?}: the default playouts no longer play exactly the pinned kinds"
    );
    stats
}

fn family_of(variant: Variant) -> GameFamily {
    match variant {
        Variant::Klondike(DrawCount::One | DrawCount::Three) => GameFamily::Klondike,
        Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => GameFamily::Spider,
        Variant::FreeCell(
            FreeCellRules::Classic
            | FreeCellRules::BakersGame
            | FreeCellRules::EightOff
            | FreeCellRules::SeahavenTowers,
        ) => GameFamily::FreeCell,
        Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic) => GameFamily::Pyramid,
        Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        ) => GameFamily::Yukon,
        Variant::Yukon(YukonRules::Australian) => GameFamily::Yukon,
        Variant::Scorpion(
            ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
        ) => GameFamily::Scorpion,
        Variant::Golf => GameFamily::Golf,
        Variant::TriPeaks => GameFamily::TriPeaks,
    }
}

fn variants_of(family: GameFamily) -> Vec<Variant> {
    Variant::ALL
        .into_iter()
        .filter(|variant| family_of(*variant) == family)
        .collect()
}

fn seeds_for(variant: Variant) -> Vec<u64> {
    let mut seeds: Vec<u64> = (0..BASE_SEEDS).collect();
    seeds.extend_from_slice(extra_seeds(variant));
    seeds
}

fn extra_seeds(variant: Variant) -> &'static [u64] {
    match variant {
        Variant::Klondike(DrawCount::One | DrawCount::Three) => &[],
        Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => &[],
        Variant::FreeCell(FreeCellRules::Classic | FreeCellRules::BakersGame) => &[1],
        Variant::FreeCell(FreeCellRules::EightOff) => &[1, 2],
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => &[5],
        Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic) => &[2],
        Variant::Yukon(YukonRules::Classic | YukonRules::Alaska | YukonRules::Moosehide) => &[],
        Variant::Yukon(YukonRules::Russian) => &[2],
        Variant::Yukon(YukonRules::Australian) => &[3],
        Variant::Scorpion(
            ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
        ) => &[],
        Variant::Golf => &[],
        Variant::TriPeaks => &[],
    }
}

fn check_variant_and_seed(
    variant: Variant,
    options: GameOptions,
    seed: u64,
    coverage: &mut BTreeSet<MoveKind>,
    stats: &mut VariantStats,
) {
    let label = format!("{variant:?} {options:?} seed {seed}");
    let mut session = Session::with_options(variant, seed, options);
    assert_eq!(session.options(), options, "{label}: the options changed");
    let dealt = session.game().piles();
    let ids = card_ids(&dealt);
    let mut rng = SplitMix64::new(seed);
    let mut check = Check {
        label: &label,
        track: options.is_default(),
        coverage,
        stats,
        counted: false,
    };
    check.stats.games += 1;
    play_out(&mut session, &ids, &mut rng, &mut check);

    let finished = session.game().piles();
    let label = format!("{variant:?} {options:?} seed {seed}");
    let restored = Session::restore(session.record());
    assert!(
        restored.is_ok(),
        "{label}: the record does not restore: {:?}",
        restored.as_ref().err()
    );
    #[expect(
        clippy::expect_used,
        reason = "the assertion above fails first when the record does not restore"
    )]
    let restored = restored.expect("the record was checked above");
    assert_eq!(
        restored.options(),
        options,
        "{label}: restore lost the options"
    );
    assert_eq!(
        restored.game().piles(),
        finished,
        "{label}: restore differs"
    );

    while session.undo() {}
    assert_eq!(session.game().piles(), dealt, "{label}: undo differs");
    while session.redo() {}
    assert_eq!(session.game().piles(), finished, "{label}: redo differs");
}

fn play_out(session: &mut Session, ids: &[u16], rng: &mut SplitMix64, check: &mut Check<'_>) {
    for step in 0..MAX_STEPS {
        let legal = session.game().legal_moves();
        let Some(mv) = pick(rng, &legal) else {
            break;
        };
        if step % PROBE_EVERY == 0 {
            assert_probes_rejected(session, &legal, rng, check.label);
            check.check_forced_finish(session);
        }
        if let Some(hint) = session.game().hint() {
            assert!(
                legal.contains(&hint),
                "{}: hint {hint:?} is not legal",
                check.label
            );
        }
        if check.track {
            check.coverage.insert(MoveKind::of(mv));
        }
        assert_eq!(
            session.apply(mv),
            Ok(()),
            "{}: legal {mv:?} was rejected",
            check.label
        );
        check.stats.steps += 1;
        assert_eq!(
            card_ids(&session.game().piles()),
            ids,
            "{}: the card set changed",
            check.label
        );
    }
    check.check_forced_finish(session);
}

impl Check<'_> {
    fn check_forced_finish(&mut self, session: &Session) {
        let Some(moves) = session.game().forced_finish() else {
            return;
        };
        if !self.counted {
            self.stats.finishes += 1;
            self.counted = true;
        }
        let restored = Session::restore(session.record());
        assert!(
            restored.is_ok(),
            "{}: the forced finish does not restore: {:?}",
            self.label,
            restored.as_ref().err()
        );
        #[expect(
            clippy::expect_used,
            reason = "the assertion above fails first when the record does not restore"
        )]
        let mut replay = restored.expect("the record was checked above");
        for (index, mv) in moves.into_iter().enumerate() {
            assert_eq!(
                replay.apply(mv),
                Ok(()),
                "{}: forced move {index} {mv:?} was rejected",
                self.label
            );
        }
        assert!(
            replay.game().is_won(),
            "{}: the forced finish does not win",
            self.label
        );
    }
}

fn assert_probes_rejected(
    session: &mut Session,
    legal: &[Move],
    rng: &mut SplitMix64,
    label: &str,
) {
    let piles = session.game().piles();
    let record = session.record();
    for mv in illegal_probes(session, legal, rng) {
        assert!(
            session.apply(mv).is_err(),
            "{label}: accepted illegal {mv:?}"
        );
        assert_eq!(
            session.game().piles(),
            piles,
            "{label}: {mv:?} changed the piles"
        );
        assert_eq!(
            session.record(),
            record,
            "{label}: {mv:?} changed the history"
        );
    }
}

fn card_ids(piles: &[PileSnapshot]) -> Vec<u16> {
    let mut ids: Vec<u16> = piles
        .iter()
        .flat_map(|pile| pile.cards.iter().map(|c| c.card.id.0))
        .collect();
    ids.sort_unstable();
    ids
}

fn pick<T: Copy>(rng: &mut SplitMix64, items: &[T]) -> Option<T> {
    let bound = u64::try_from(items.len()).unwrap_or(0);
    let index = usize::try_from(rng.below(bound)).unwrap_or(0);
    items.get(index).copied()
}

fn probe(rng: &mut SplitMix64, pool: &[PileRef]) -> Option<Move> {
    let first = pick(rng, pool)?;
    let second = pick(rng, pool)?;
    match rng.below(4) {
        0 => Some(Move::Stock),
        1 => Some(Move::Remove {
            first,
            second: None,
        }),
        2 => Some(Move::Remove {
            first,
            second: Some(second),
        }),
        _ => Some(Move::Transfer {
            from: first,
            to: second,
            count: pick(rng, &COUNTS)?,
        }),
    }
}

fn swapped(mv: Move) -> Move {
    match mv {
        Move::Remove {
            first,
            second: Some(second),
        } => Move::Remove {
            first: second,
            second: Some(first),
        },
        other => other,
    }
}

fn is_listed(legal: &[Move], mv: Move) -> bool {
    legal.contains(&mv) || legal.contains(&swapped(mv))
}

fn illegal_probes(session: &Session, legal: &[Move], rng: &mut SplitMix64) -> Vec<Move> {
    let mut pool: Vec<PileRef> = session.game().piles().iter().map(|p| p.pile).collect();
    pool.extend(MISSING);
    (0..PROBES_DRAWN)
        .filter_map(|_| probe(rng, &pool))
        .filter(|&mv| !is_listed(legal, mv))
        .take(PROBES_KEPT)
        .collect()
}
