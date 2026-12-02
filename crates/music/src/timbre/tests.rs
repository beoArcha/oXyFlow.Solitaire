use std::collections::BTreeMap;

use super::*;

fn full_maps() -> (BTreeMap<Role, Timbre>, BTreeMap<Hit, Timbre>) {
    let roles = Role::PITCHED
        .into_iter()
        .map(|role| (role, Timbre::default()))
        .collect();
    let hits = Hit::ALL
        .into_iter()
        .map(|hit| (hit, Timbre::default()))
        .collect();
    (roles, hits)
}

#[test]
fn default_timbre_is_valid() {
    assert_eq!(Timbre::default().validate(), Ok(()));
}

#[test]
fn timbre_validate_rejects_out_of_range_fields() {
    let cases = [
        (
            "attack",
            Timbre {
                attack: -0.1,
                ..Timbre::default()
            },
        ),
        (
            "decay",
            Timbre {
                decay: 10.1,
                ..Timbre::default()
            },
        ),
        (
            "release",
            Timbre {
                release: f32::NAN,
                ..Timbre::default()
            },
        ),
        (
            "sustain",
            Timbre {
                sustain: 1.5,
                ..Timbre::default()
            },
        ),
        (
            "gain",
            Timbre {
                gain: -0.01,
                ..Timbre::default()
            },
        ),
        (
            "cutoff",
            Timbre {
                cutoff: Some(0.0),
                ..Timbre::default()
            },
        ),
        (
            "cutoff",
            Timbre {
                cutoff: Some(20_000.5),
                ..Timbre::default()
            },
        ),
        (
            "sweep",
            Timbre {
                sweep: 96.5,
                ..Timbre::default()
            },
        ),
        (
            "sweep",
            Timbre {
                sweep: -96.5,
                ..Timbre::default()
            },
        ),
        (
            "sweep",
            Timbre {
                sweep: f32::NAN,
                ..Timbre::default()
            },
        ),
        (
            "sweep",
            Timbre {
                sweep: f32::INFINITY,
                ..Timbre::default()
            },
        ),
        (
            "sweep",
            Timbre {
                sweep: f32::NEG_INFINITY,
                ..Timbre::default()
            },
        ),
        (
            "sweep_time",
            Timbre {
                sweep_time: -0.01,
                ..Timbre::default()
            },
        ),
        (
            "sweep_time",
            Timbre {
                sweep_time: 10.1,
                ..Timbre::default()
            },
        ),
        (
            "sweep_time",
            Timbre {
                sweep_time: f32::NAN,
                ..Timbre::default()
            },
        ),
        (
            "sweep_time",
            Timbre {
                sweep_time: f32::INFINITY,
                ..Timbre::default()
            },
        ),
    ];
    for (field, timbre) in cases {
        assert_eq!(timbre.validate(), Err(TimbreError::OutOfRange { field }));
    }
}

#[test]
fn valid_sweep_values_pass_validation() {
    for sweep in [-MAX_SWEEP_SEMITONES, -24.0, 0.0, 24.0, MAX_SWEEP_SEMITONES] {
        for sweep_time in [0.0, 0.04, MAX_ENVELOPE_SECONDS] {
            let timbre = Timbre {
                sweep,
                sweep_time,
                ..Timbre::default()
            };
            assert_eq!(timbre.validate(), Ok(()));
        }
    }
}

#[test]
fn kit_builds_when_complete_and_resolves_roles_and_hits() {
    let (mut roles, mut hits) = full_maps();
    let custom_lead = Timbre {
        waveform: Waveform::Triangle,
        cutoff: Some(1_200.0),
        ..Timbre::default()
    };
    let custom_kick = Timbre {
        waveform: Waveform::Sine,
        gain: 0.7,
        ..Timbre::default()
    };
    roles.insert(Role::Lead, custom_lead);
    hits.insert(Hit::Kick, custom_kick);

    let kit = Kit::new(roles, hits).unwrap();
    assert_eq!(kit.role(Role::Lead), Some(custom_lead));
    assert_eq!(kit.role(Role::Drums), None);
    assert_eq!(kit.role(Role::Fireworks), None);
    assert_eq!(kit.hit(Hit::Kick), custom_kick);

    assert_eq!(kit.timbre_for(0, 60, 73), Some(custom_lead));
    assert_eq!(kit.timbre_for(0, 60, 0), None);
    assert_eq!(kit.timbre_for(DRUM_CHANNEL, 36, 0), Some(custom_kick));
    assert_eq!(kit.timbre_for(DRUM_CHANNEL, 60, 0), None);
}

#[test]
fn kit_rejects_missing_or_unpitched_or_invalid_entries() {
    let (mut roles, hits) = full_maps();
    roles.remove(&Role::Brass);
    assert_eq!(
        Kit::new(roles, hits),
        Err(KitError::MissingRole { role: "brass" })
    );

    let (mut roles, hits) = full_maps();
    roles.insert(Role::Drums, Timbre::default());
    assert_eq!(
        Kit::new(roles, hits),
        Err(KitError::UnpitchedRole { role: "drums" })
    );

    let (roles, mut hits) = full_maps();
    hits.remove(&Hit::Burst);
    assert_eq!(
        Kit::new(roles, hits),
        Err(KitError::MissingHit { hit: "burst" })
    );

    let (mut roles, hits) = full_maps();
    roles.insert(
        Role::Pad,
        Timbre {
            gain: 2.0,
            ..Timbre::default()
        },
    );
    assert_eq!(
        Kit::new(roles, hits),
        Err(KitError::InvalidRoleTimbre {
            role: "pad",
            source: TimbreError::OutOfRange { field: "gain" }
        })
    );

    let (roles, mut hits) = full_maps();
    hits.insert(
        Hit::Snare,
        Timbre {
            cutoff: Some(0.0),
            ..Timbre::default()
        },
    );
    assert_eq!(
        Kit::new(roles, hits),
        Err(KitError::InvalidHitTimbre {
            hit: "snare",
            source: TimbreError::OutOfRange { field: "cutoff" }
        })
    );
}
