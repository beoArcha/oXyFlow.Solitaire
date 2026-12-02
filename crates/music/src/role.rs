//! Instrument roles and percussion hits with their names and General MIDI numbers.

use serde::{Deserialize, Serialize};

/// An instrument role in a score or sound style. Pitched roles carry a General MIDI program
/// number; [`Role::Drums`] and [`Role::Fireworks`] play hits on MIDI channel 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Lead,
    Answer,
    Brass,
    Keys,
    Pad,
    Bass,
    Pluck,
    Bell,
    Drums,
    Fireworks,
    Tick,
    Blip,
    Buzz,
    Ping,
}

impl Role {
    /// Every role in specification order.
    pub const ALL: [Self; 14] = [
        Self::Lead,
        Self::Answer,
        Self::Brass,
        Self::Keys,
        Self::Pad,
        Self::Bass,
        Self::Pluck,
        Self::Bell,
        Self::Drums,
        Self::Fireworks,
        Self::Tick,
        Self::Blip,
        Self::Buzz,
        Self::Ping,
    ];

    /// Every pitched role in specification order.
    pub const PITCHED: [Self; 12] = [
        Self::Lead,
        Self::Answer,
        Self::Brass,
        Self::Keys,
        Self::Pad,
        Self::Bass,
        Self::Pluck,
        Self::Bell,
        Self::Tick,
        Self::Blip,
        Self::Buzz,
        Self::Ping,
    ];

    /// The lowercase role name used in sheets and style tables.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::Answer => "answer",
            Self::Brass => "brass",
            Self::Keys => "keys",
            Self::Pad => "pad",
            Self::Bass => "bass",
            Self::Pluck => "pluck",
            Self::Bell => "bell",
            Self::Drums => "drums",
            Self::Fireworks => "fireworks",
            Self::Tick => "tick",
            Self::Blip => "blip",
            Self::Buzz => "buzz",
            Self::Ping => "ping",
        }
    }

    /// Parses a role from its lowercase name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.name() == name)
    }

    /// The General MIDI program number (`0..=127`) for a pitched role, or `None` for channel 10
    /// percussion/effects roles ([`Role::Drums`] and [`Role::Fireworks`]).
    pub const fn gm_program(self) -> Option<u8> {
        match self {
            Self::Lead => Some(73),
            Self::Answer => Some(71),
            Self::Brass => Some(56),
            Self::Keys => Some(4),
            Self::Pad => Some(89),
            Self::Bass => Some(33),
            Self::Pluck => Some(24),
            Self::Bell => Some(11),
            Self::Drums | Self::Fireworks => None,
            Self::Tick => Some(115),
            Self::Blip => Some(80),
            Self::Buzz => Some(38),
            Self::Ping => Some(9),
        }
    }

    /// True when the role is pitched and carries a General MIDI program number.
    pub const fn is_pitched(self) -> bool {
        self.gm_program().is_some()
    }

    /// Zero-based index into [`Self::PITCHED`] for pitched roles, or `None` for unpitched roles.
    pub const fn pitched_index(self) -> Option<usize> {
        match self {
            Self::Lead => Some(0),
            Self::Answer => Some(1),
            Self::Brass => Some(2),
            Self::Keys => Some(3),
            Self::Pad => Some(4),
            Self::Bass => Some(5),
            Self::Pluck => Some(6),
            Self::Bell => Some(7),
            Self::Tick => Some(8),
            Self::Blip => Some(9),
            Self::Buzz => Some(10),
            Self::Ping => Some(11),
            Self::Drums | Self::Fireworks => None,
        }
    }

    /// Finds the pitched role assigned to a General MIDI program number.
    pub fn from_gm_program(program: u8) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|role| role.gm_program() == Some(program))
    }
}

/// An unpitched percussion or firework hit played on MIDI channel 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hit {
    Kick,
    Snare,
    Tom,
    Hat,
    Cymbal,
    Rocket,
    Burst,
}

impl Hit {
    /// Every hit in specification order.
    pub const ALL: [Self; 7] = [
        Self::Kick,
        Self::Snare,
        Self::Tom,
        Self::Hat,
        Self::Cymbal,
        Self::Rocket,
        Self::Burst,
    ];

    /// The lowercase hit name used in style tables.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Kick => "kick",
            Self::Snare => "snare",
            Self::Tom => "tom",
            Self::Hat => "hat",
            Self::Cymbal => "cymbal",
            Self::Rocket => "rocket",
            Self::Burst => "burst",
        }
    }

    /// Parses a hit from its lowercase name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|hit| hit.name() == name)
    }

    /// The General MIDI channel 10 key number (`0..=127`) for this hit.
    pub const fn gm_key(self) -> u8 {
        match self {
            Self::Kick => 36,
            Self::Snare => 38,
            Self::Tom => 45,
            Self::Hat => 42,
            Self::Cymbal => 49,
            Self::Rocket => 72,
            Self::Burst => 55,
        }
    }

    /// The unpitched role that owns this hit ([`Role::Drums`] or [`Role::Fireworks`]).
    pub const fn role(self) -> Role {
        match self {
            Self::Kick | Self::Snare | Self::Tom | Self::Hat | Self::Cymbal => Role::Drums,
            Self::Rocket | Self::Burst => Role::Fireworks,
        }
    }

    /// Finds the hit assigned to a General MIDI channel 10 key number.
    pub fn from_gm_key(key: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|hit| hit.gm_key() == key)
    }

    /// Zero-based index into [`Self::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Self::Kick => 0,
            Self::Snare => 1,
            Self::Tom => 2,
            Self::Hat => 3,
            Self::Cymbal => 4,
            Self::Rocket => 5,
            Self::Burst => 6,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn role_names_are_unique_and_round_trip() {
        let mut names = HashSet::new();
        for role in Role::ALL {
            let name = role.name();
            assert!(names.insert(name), "duplicate role name `{name}`");
            assert_eq!(Role::from_name(name), Some(role));
        }
        assert_eq!(names.len(), 14);
        assert_eq!(Role::from_name("unknown"), None);
    }

    #[test]
    fn role_gm_programs_match_spec_and_are_unique() {
        let expected = [
            (Role::Lead, "lead", Some(73)),
            (Role::Answer, "answer", Some(71)),
            (Role::Brass, "brass", Some(56)),
            (Role::Keys, "keys", Some(4)),
            (Role::Pad, "pad", Some(89)),
            (Role::Bass, "bass", Some(33)),
            (Role::Pluck, "pluck", Some(24)),
            (Role::Bell, "bell", Some(11)),
            (Role::Drums, "drums", None),
            (Role::Fireworks, "fireworks", None),
            (Role::Tick, "tick", Some(115)),
            (Role::Blip, "blip", Some(80)),
            (Role::Buzz, "buzz", Some(38)),
            (Role::Ping, "ping", Some(9)),
        ];
        let mut programs = HashSet::new();
        for (role, name, program) in expected {
            assert_eq!(role.name(), name);
            assert_eq!(role.gm_program(), program);
            assert_eq!(role.is_pitched(), program.is_some());
            if let Some(number) = program {
                assert!(number <= 127);
                assert!(programs.insert(number), "duplicate GM program {number}");
                assert_eq!(Role::from_gm_program(number), Some(role));
            }
        }
        assert_eq!(programs.len(), 12);
        assert_eq!(Role::from_gm_program(0), None);
        for (idx, role) in Role::PITCHED.into_iter().enumerate() {
            assert_eq!(role.pitched_index(), Some(idx));
        }
        assert_eq!(Role::Drums.pitched_index(), None);
        assert_eq!(Role::Fireworks.pitched_index(), None);
    }

    #[test]
    fn hit_names_and_gm_keys_match_spec_and_are_unique() {
        let expected = [
            (Hit::Kick, "kick", 36, Role::Drums),
            (Hit::Snare, "snare", 38, Role::Drums),
            (Hit::Tom, "tom", 45, Role::Drums),
            (Hit::Hat, "hat", 42, Role::Drums),
            (Hit::Cymbal, "cymbal", 49, Role::Drums),
            (Hit::Rocket, "rocket", 72, Role::Fireworks),
            (Hit::Burst, "burst", 55, Role::Fireworks),
        ];
        let mut names = HashSet::new();
        let mut keys = HashSet::new();
        for (hit, name, key, owner) in expected {
            assert_eq!(hit.name(), name);
            assert_eq!(Hit::from_name(name), Some(hit));
            assert!(names.insert(name), "duplicate hit name `{name}`");
            assert_eq!(hit.gm_key(), key);
            assert!(key <= 127);
            assert!(keys.insert(key), "duplicate GM key {key}");
            assert_eq!(Hit::from_gm_key(key), Some(hit));
            assert_eq!(hit.role(), owner);
        }
        assert_eq!(names.len(), 7);
        assert_eq!(keys.len(), 7);
        assert_eq!(Hit::from_name("unknown"), None);
        assert_eq!(Hit::from_gm_key(0), None);
        for (idx, hit) in Hit::ALL.into_iter().enumerate() {
            assert_eq!(hit.index(), idx);
        }
    }
}
