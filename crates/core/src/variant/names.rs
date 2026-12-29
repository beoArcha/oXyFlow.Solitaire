//! The one list of game families and variants. `game_list!` defines [`GameFamily`], [`Variant`],
//! both `ALL` lists, the marker structs of single-variant families, the save deserialization wire
//! enum, and a compile-time exhaustiveness check per rule-set enum so a rule-set value left out of
//! the list does not compile. What a variant answers about its rules is in `game::rules`.

use serde::{Deserialize, Serialize};

/// Cards turned over from the stock at once in Klondike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawCount {
    One,
    Three,
}

/// Number of suits in a Spider deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuitCount {
    One,
    Two,
    Four,
}

/// Pyramid rule set: `Relaxed` allows 3 passes through the stock and is won when the pyramid is
/// empty; `Classic` allows 1 pass and is won when all 52 cards are removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PyramidRules {
    Relaxed,
    Classic,
}

/// Rule set of the Yukon family. Every rule set shares the Yukon group moves; it chooses only how
/// columns are built (`parameters`) and how the cards are dealt (`games::yukon::family`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YukonRules {
    /// Classic Yukon: columns build down in alternating colours; 21 face-down, 31 face-up cards.
    Classic,
    /// Russian Solitaire: the classic deal; columns build downward in the same suit.
    Russian,
    /// Alaska: the classic deal; columns build up or down by one rank in the same suit.
    Alaska,
    /// Moosehide: the classic deal; columns build down by one rank in any suit but the card's own.
    Moosehide,
    /// Australian Patience: seven columns of four face-up cards, a stock turned once to a waste;
    /// columns build downward in the same suit.
    Australian,
}

/// Rule set of the FreeCell family: `Classic` builds columns down in alternating colors,
/// `BakersGame` in the same suit, `EightOff` and `SeahavenTowers` in the same suit with kings only
/// on empty columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeCellRules {
    Classic,
    BakersGame,
    EightOff,
    SeahavenTowers,
}

/// Rule set of the Scorpion family: the same moves; the deal (`games::scorpion`) and
/// the empty-column rule (`variant::parameters`) differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScorpionRules {
    /// Scorpion: an empty column accepts only a king, or a group with a king at the bottom.
    Classic,
    /// Wasp: an empty column accepts any face-up card or group.
    Wasp,
    /// Three Blind Mice: ten columns, two reserve cards instead of a stock; the empty-column rule
    /// of Scorpion.
    ThreeBlindMice,
}

/// Rule set of the Monte Carlo family: pair-removal matching games sharing the pair rule and grid
/// consolidation parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonteCarloRules {
    /// Classic Monte Carlo: 5x5 grid, adjacent same-rank pairs removed, gaps closed in reading
    /// order and refilled from the stock in one pass.
    Classic,
    /// Monte Carlo Thirteens: the same board and gap closing, but touching pairs whose values
    /// add up to 13 leave together and a king leaves on its own.
    Thirteens,
}

/// Entries take one of three forms:
/// - `[hidden] Family(RulesEnum) [Member, ...];` for a multi-variant family backed by a rule-set
///   enum (`hidden` keeps the family in `DEFINED` only while its interface is unfinished);
/// - `[hidden] Family = MarkerStruct;` for a single-variant family (unit variant on `Variant` plus
///   a zero-sized marker struct);
/// - `hidden_variant Name = MarkerStruct;` for a standalone unit variant that belongs to an
///   existing family (through its `GameRules::family`) and stays in `DEFINED` only until its
///   interface is ready.
///
/// The `@parse` arms walk the entries into separate accumulators so every `enum`, `ALL`/`DEFINED`
/// array and `match` body is emitted in one final expansion (Rust forbids macro calls in match-arm
/// position). The catch-all entry arm must stay last so internal `@parse` invocations match their
/// own rules instead of recursing into it.
macro_rules! game_list {
    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: []
    ) => {
        /// Top-level grouping of related solitaire games.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum GameFamily {
            $( $family, )*
        }

        impl GameFamily {
            /// Every family offered to the player, in menu order.
            pub const ALL: [GameFamily; [ $( GameFamily::$offered_family ),* ].len()] = [
                $( GameFamily::$offered_family, )*
            ];

            /// Every family defined in the engine, including families hidden while their interface
            /// is still unfinished.
            pub const DEFINED: [GameFamily; [ $( GameFamily::$family ),* ].len()] = [
                $( GameFamily::$family, )*
            ];
        }

        $(
            /// Zero-sized rule-set marker for this single-variant family.
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct $marker;
        )*

        /// A playable game with its rule set. Serialized with stable snake_case names.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Variant {
            $( $variant )*
        }

        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum VariantWire {
            $( $variant )*
        }

        impl From<VariantWire> for Variant {
            fn from(wire: VariantWire) -> Self {
                match wire {
                    $( $wire_arm )*
                }
            }
        }

        impl Variant {
            /// Every concrete variant the menu can offer, in menu order.
            pub const ALL: [Variant; [ $( $all_item ),* ].len()] = [
                $( $all_item, )*
            ];

            /// Every concrete variant defined in the engine and storable in saved data, including
            /// variants hidden while their interface is still unfinished.
            pub const DEFINED: [Variant; [ $( $defined_item ),* ].len()] = [
                $( $defined_item, )*
            ];
        }

        $( $check )*
    };

    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: [ hidden $name:ident ( $rules:ident ) [ $( $member:ident ),+ $(,)? ]; $( $rest:tt )* ]
    ) => {
        game_list!(@parse
            families: [ $( $family, )* $name, ]
            offered_families: [ $( $offered_family, )* ]
            variants: [ $( $variant )* $name($rules), ]
            markers: [ $( $marker, )* ]
            all: [ $( $all_item, )* ]
            defined: [ $( $defined_item, )* $( Variant::$name($rules::$member), )+ ]
            wire_arms: [ $( $wire_arm )* VariantWire::$name(rules) => Self::$name(rules), ]
            checks: [
                $( $check )*
                const _: fn($rules) = |rules| match rules {
                    $( $rules::$member => {}, )+
                };
            ]
            rest: [ $( $rest )* ]
        );
    };

    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: [ hidden_variant $name:ident = $unit_rules:ident; $( $rest:tt )* ]
    ) => {
        game_list!(@parse
            families: [ $( $family, )* ]
            offered_families: [ $( $offered_family, )* ]
            variants: [ $( $variant )* $name, ]
            markers: [ $( $marker, )* $unit_rules, ]
            all: [ $( $all_item, )* ]
            defined: [ $( $defined_item, )* Variant::$name, ]
            wire_arms: [ $( $wire_arm )* VariantWire::$name => Self::$name, ]
            checks: [ $( $check )* ]
            rest: [ $( $rest )* ]
        );
    };

    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: [ hidden $name:ident = $unit_rules:ident; $( $rest:tt )* ]
    ) => {
        game_list!(@parse
            families: [ $( $family, )* $name, ]
            offered_families: [ $( $offered_family, )* ]
            variants: [ $( $variant )* $name, ]
            markers: [ $( $marker, )* $unit_rules, ]
            all: [ $( $all_item, )* ]
            defined: [ $( $defined_item, )* Variant::$name, ]
            wire_arms: [ $( $wire_arm )* VariantWire::$name => Self::$name, ]
            checks: [ $( $check )* ]
            rest: [ $( $rest )* ]
        );
    };

    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: [ $name:ident ( $rules:ident ) [ $( $member:ident ),+ $(,)? ]; $( $rest:tt )* ]
    ) => {
        game_list!(@parse
            families: [ $( $family, )* $name, ]
            offered_families: [ $( $offered_family, )* $name, ]
            variants: [ $( $variant )* $name($rules), ]
            markers: [ $( $marker, )* ]
            all: [ $( $all_item, )* $( Variant::$name($rules::$member), )+ ]
            defined: [ $( $defined_item, )* $( Variant::$name($rules::$member), )+ ]
            wire_arms: [ $( $wire_arm )* VariantWire::$name(rules) => Self::$name(rules), ]
            checks: [
                $( $check )*
                const _: fn($rules) = |rules| match rules {
                    $( $rules::$member => {}, )+
                };
            ]
            rest: [ $( $rest )* ]
        );
    };

    (@parse
        families: [ $( $family:ident, )* ]
        offered_families: [ $( $offered_family:ident, )* ]
        variants: [ $( $variant:tt )* ]
        markers: [ $( $marker:ident, )* ]
        all: [ $( $all_item:expr, )* ]
        defined: [ $( $defined_item:expr, )* ]
        wire_arms: [ $( $wire_arm:tt )* ]
        checks: [ $( $check:item )* ]
        rest: [ $name:ident = $unit_rules:ident; $( $rest:tt )* ]
    ) => {
        game_list!(@parse
            families: [ $( $family, )* $name, ]
            offered_families: [ $( $offered_family, )* $name, ]
            variants: [ $( $variant )* $name, ]
            markers: [ $( $marker, )* $unit_rules, ]
            all: [ $( $all_item, )* Variant::$name, ]
            defined: [ $( $defined_item, )* Variant::$name, ]
            wire_arms: [ $( $wire_arm )* VariantWire::$name => Self::$name, ]
            checks: [ $( $check )* ]
            rest: [ $( $rest )* ]
        );
    };

    ( $( $entry:tt )* ) => {
        game_list!(@parse
            families: []
            offered_families: []
            variants: []
            markers: []
            all: []
            defined: []
            wire_arms: []
            checks: []
            rest: [ $( $entry )* ]
        );
    };
}

game_list! {
    Klondike(DrawCount) [One, Three];
    Spider(SuitCount) [One, Two, Four];
    FreeCell(FreeCellRules) [Classic, BakersGame, EightOff, SeahavenTowers];
    Pyramid(PyramidRules) [Relaxed, Classic];
    Yukon(YukonRules) [Classic, Russian, Alaska, Moosehide, Australian];
    Scorpion(ScorpionRules) [Classic, Wasp, ThreeBlindMice];
    Golf = GolfRules;
    TriPeaks = TriPeaksRules;
    Canfield = CanfieldRules;
    BelleLucie = BelleLucieRules;
    MonteCarlo(MonteCarloRules) [Classic, Thirteens];
    hidden_variant Nestor = NestorRules;
}

impl GameFamily {
    /// The stable key of the family: the text its saved name and the end of its text keys are built
    /// from. The settings of the game menu store a folded group by it, `menu.family.<key>` names the
    /// heading of the group and `rules.game.<key>` the tab of the rules window, so it may not move.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Klondike => "klondike",
            Self::Spider => "spider",
            Self::FreeCell => "free_cell",
            Self::Pyramid => "pyramid",
            Self::Yukon => "yukon",
            Self::Scorpion => "scorpion",
            Self::Golf => "golf",
            Self::TriPeaks => "tri_peaks",
            Self::Canfield => "canfield",
            Self::BelleLucie => "belle_lucie",
            Self::MonteCarlo => "monte_carlo",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyVariant {
    FreeCell,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VariantInput {
    Current(VariantWire),
    Legacy(LegacyVariant),
}

impl<'de> Deserialize<'de> for Variant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match VariantInput::deserialize(deserializer)? {
            VariantInput::Current(wire) => Ok(Self::from(wire)),
            VariantInput::Legacy(LegacyVariant::FreeCell) => {
                Ok(Self::FreeCell(FreeCellRules::Classic))
            }
        }
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;

    /// The saved settings and the text keys of the menu and the rules window are built from these
    /// texts, so they may not move.
    #[test]
    fn every_family_keeps_the_key_of_its_saved_name() {
        let keys: Vec<&str> = GameFamily::ALL.iter().map(|family| family.key()).collect();
        assert_eq!(
            keys.join(" "),
            "klondike spider free_cell pyramid yukon scorpion golf tri_peaks canfield belle_lucie monte_carlo"
        );
        let defined: Vec<&str> = GameFamily::DEFINED
            .iter()
            .map(|family| family.key())
            .collect();
        assert_eq!(
            defined.join(" "),
            "klondike spider free_cell pyramid yukon scorpion golf tri_peaks canfield belle_lucie monte_carlo"
        );
    }
}
