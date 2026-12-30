//! Step-code round-trip, extreme-value and invalid-code checks for every solver family.

use crate::solver_models::search::Model;
use crate::solver_models::{
    canfield, freecell, golf, klondike, monte_carlo, pyramid, scorpion, spider, tripeaks, yukon,
};
use std::fmt::Debug;

fn assert_round_trip<M: Model>(valid: &[M::Step], invalid: &[M::Step])
where
    M::Step: Debug + Eq,
{
    for &step in valid {
        let raw = M::pack_step(step).unwrap_or_else(|| panic!("valid step did not pack: {step:?}"));
        assert_eq!(M::unpack_step(raw), Some(step), "round-trip {step:?}");
    }
    for &step in invalid {
        assert_eq!(
            M::pack_step(step),
            None,
            "out-of-range step must not pack: {step:?}"
        );
    }
    let mut accepted = 0usize;
    let mut rejected = 0usize;
    for raw in 0..=u16::MAX {
        if let Some(step) = M::unpack_step(raw) {
            assert_eq!(
                M::pack_step(step),
                Some(raw),
                "non-canonical raw code {raw:#x} decoded to {step:?}"
            );
            accepted += 1;
        } else {
            rejected += 1;
        }
    }
    assert!(accepted >= valid.len());
    assert!(rejected > 0, "unused codes must decode to None");
}

#[test]
fn klondike_step_codes_round_trip_extremes_and_reject_invalid() {
    use klondike::{Dest, Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Run {
                from: 0,
                to: 1,
                count: 1,
            },
            Step::Run {
                from: 6,
                to: 5,
                count: 20,
            },
            Step::Up { from: 0 },
            Step::Up { from: 6 },
            Step::Talon {
                draws: 0,
                to: Dest::Foundation,
            },
            Step::Talon {
                draws: 64,
                to: Dest::Column(6),
            },
            Step::Down { suit: 0, to: 0 },
            Step::Down { suit: 3, to: 6 },
        ],
        &[
            Step::Run {
                from: 7,
                to: 0,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 7,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 0,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 21,
            },
            Step::Up { from: 7 },
            Step::Talon {
                draws: 65,
                to: Dest::Foundation,
            },
            Step::Talon {
                draws: 0,
                to: Dest::Column(7),
            },
            Step::Down { suit: 4, to: 0 },
            Step::Down { suit: 0, to: 7 },
        ],
    );
}

#[test]
fn freecell_step_codes_round_trip_extremes_and_reject_invalid() {
    use freecell::{Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Run {
                from: 0,
                to: 1,
                count: 1,
            },
            Step::Run {
                from: 9,
                to: 8,
                count: 24,
            },
            Step::ToCell { from: 0 },
            Step::ToCell { from: 9 },
            Step::FromCell { cell: 0, to: 0 },
            Step::FromCell { cell: 7, to: 9 },
            Step::Up { from: 9 },
            Step::UpCell { cell: 7 },
        ],
        &[
            Step::Run {
                from: 10,
                to: 0,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 10,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 0,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 25,
            },
            Step::ToCell { from: 10 },
            Step::FromCell { cell: 8, to: 0 },
            Step::FromCell { cell: 0, to: 10 },
            Step::Up { from: 10 },
            Step::UpCell { cell: 8 },
        ],
    );
}

#[test]
fn spider_step_codes_round_trip_extremes_and_reject_invalid() {
    use spider::{Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Deal,
            Step::Run {
                from: 0,
                to: 1,
                count: 1,
            },
            Step::Run {
                from: 9,
                to: 8,
                count: 104,
            },
        ],
        &[
            Step::Run {
                from: 10,
                to: 0,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 10,
                count: 1,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 0,
            },
            Step::Run {
                from: 0,
                to: 1,
                count: 105,
            },
        ],
    );
}

#[test]
fn pyramid_step_codes_round_trip_extremes_and_reject_invalid() {
    use pyramid::{Position, Slot, Step};
    assert_round_trip::<Position>(
        &[
            Step::Draw,
            Step::Remove {
                first: Slot::Stock,
                second: None,
            },
            Step::Remove {
                first: Slot::Waste,
                second: Some(Slot::Pyramid(0)),
            },
            Step::Remove {
                first: Slot::Pyramid(27),
                second: Some(Slot::Pyramid(26)),
            },
            Step::Remove {
                first: Slot::Pyramid(0),
                second: Some(Slot::Stock),
            },
        ],
        &[
            Step::Remove {
                first: Slot::Pyramid(28),
                second: None,
            },
            Step::Remove {
                first: Slot::Stock,
                second: Some(Slot::Pyramid(28)),
            },
        ],
    );
}

#[test]
fn yukon_step_codes_round_trip_extremes_and_reject_invalid() {
    use yukon::{Dest, Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Group {
                from: 0,
                to: 1,
                count: 1,
            },
            Step::Group {
                from: 6,
                to: 5,
                count: 52,
            },
            Step::Up { from: 6 },
            Step::Talon {
                draws: 0,
                to: Dest::Foundation,
            },
            Step::Talon {
                draws: 24,
                to: Dest::Column(6),
            },
            Step::Down { suit: 3, to: 6 },
        ],
        &[
            Step::Group {
                from: 7,
                to: 0,
                count: 1,
            },
            Step::Group {
                from: 0,
                to: 7,
                count: 1,
            },
            Step::Group {
                from: 0,
                to: 1,
                count: 0,
            },
            Step::Group {
                from: 0,
                to: 1,
                count: 53,
            },
            Step::Up { from: 7 },
            Step::Talon {
                draws: 25,
                to: Dest::Foundation,
            },
            Step::Talon {
                draws: 0,
                to: Dest::Column(7),
            },
            Step::Down { suit: 4, to: 0 },
            Step::Down { suit: 0, to: 7 },
        ],
    );
}

#[test]
fn golf_and_tripeaks_step_codes_round_trip_extremes_and_reject_invalid() {
    assert_round_trip::<golf::Position>(
        &[golf::Step::Draw, golf::Step::Play(0), golf::Step::Play(6)],
        &[golf::Step::Play(7), golf::Step::Play(u8::MAX)],
    );
    assert_round_trip::<tripeaks::Position>(
        &[
            tripeaks::Step::Draw,
            tripeaks::Step::Play(0),
            tripeaks::Step::Play(27),
        ],
        &[tripeaks::Step::Play(28), tripeaks::Step::Play(u8::MAX)],
    );
}

#[test]
fn scorpion_step_codes_round_trip_extremes_and_reject_invalid() {
    use scorpion::{Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Deal,
            Step::Reserve { cell: 0, to: 0 },
            Step::Reserve { cell: 1, to: 9 },
            Step::Group {
                from: 0,
                to: 1,
                count: 1,
            },
            Step::Group {
                from: 9,
                to: 8,
                count: 52,
            },
        ],
        &[
            Step::Reserve { cell: 2, to: 0 },
            Step::Reserve { cell: 0, to: 10 },
            Step::Group {
                from: 10,
                to: 0,
                count: 1,
            },
            Step::Group {
                from: 0,
                to: 10,
                count: 1,
            },
            Step::Group {
                from: 0,
                to: 1,
                count: 0,
            },
            Step::Group {
                from: 0,
                to: 1,
                count: 53,
            },
        ],
    );
}

#[test]
fn canfield_step_codes_round_trip_extremes_and_reject_invalid() {
    use crate::solver_models::board::Dest;
    use canfield::{Position, Step};
    let run = |from, to, count| Step::Run { from, to, count };
    let talon = |draws, to| Step::Talon { draws, to };
    let home = Dest::Foundation;
    assert_round_trip::<Position>(
        &[
            run(0, 1, 1),
            run(3, 2, 52),
            Step::Up { from: 0 },
            Step::Up { from: 3 },
            Step::Reserve { to: home },
            Step::Reserve {
                to: Dest::Column(3),
            },
            talon(0, home),
            talon(72, Dest::Column(3)),
        ],
        &[
            run(4, 0, 1),
            run(0, 4, 1),
            run(0, 1, 0),
            run(0, 1, 53),
            Step::Up { from: 4 },
            Step::Reserve {
                to: Dest::Column(4),
            },
            talon(73, home),
            talon(0, Dest::Column(4)),
        ],
    );
}

#[test]
fn monte_carlo_and_nestor_step_codes_round_trip_extremes_and_reject_invalid() {
    use monte_carlo::{Position, Step};
    assert_round_trip::<Position>(
        &[
            Step::Close,
            Step::Remove {
                first: 0,
                second: 1,
            },
            Step::Remove {
                first: 23,
                second: 24,
            },
            Step::RemoveLone { slot: 0 },
            Step::RemoveLone { slot: 24 },
        ],
        &[
            Step::Remove {
                first: 0,
                second: 0,
            },
            Step::Remove {
                first: 1,
                second: 0,
            },
            Step::Remove {
                first: 4,
                second: 5,
            },
            Step::Remove {
                first: 0,
                second: 24,
            },
            Step::Remove {
                first: 25,
                second: 26,
            },
            Step::RemoveLone { slot: 25 },
            Step::RemoveLone { slot: u8::MAX },
        ],
    );
    use monte_carlo::nestor::{Position as NestorPosition, Step as NestorStep};
    assert_round_trip::<NestorPosition>(
        &[
            NestorStep {
                first: 0,
                second: 1,
            },
            NestorStep {
                first: 10,
                second: 11,
            },
        ],
        &[
            NestorStep {
                first: 0,
                second: 0,
            },
            NestorStep {
                first: 2,
                second: 1,
            },
            NestorStep {
                first: 0,
                second: 12,
            },
            NestorStep {
                first: 12,
                second: 13,
            },
        ],
    );
}
