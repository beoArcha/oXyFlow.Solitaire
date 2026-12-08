//! Piles: how games and the TUI name places on the table and view their contents.

use crate::card::Card;
use serde::{Deserialize, Serialize};

/// A place on the table. Not every game uses every kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PileRef {
    Stock,
    Waste,
    Foundation(u8),
    Tableau(u8),
    Cell(u8),
    Pyramid { row: u8, index: u8 },
}

impl PileRef {
    /// Whether this is a tableau column.
    pub const fn is_tableau(self) -> bool {
        match self {
            PileRef::Tableau(_) => true,
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Foundation(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. } => false,
        }
    }

    /// Whether this is a foundation.
    pub const fn is_foundation(self) -> bool {
        match self {
            PileRef::Foundation(_) => true,
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Tableau(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. } => false,
        }
    }

    /// Whether this is a position of the pyramid rows.
    pub const fn is_pyramid(self) -> bool {
        match self {
            PileRef::Pyramid { .. } => true,
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Foundation(_)
            | PileRef::Tableau(_)
            | PileRef::Cell(_) => false,
        }
    }

    /// Whether the focus can reach below the top card: a pile that holds a run.
    pub const fn has_depth(self) -> bool {
        self.is_tableau()
    }
}

/// A card on the table together with its orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCard {
    pub card: Card,
    pub face_up: bool,
}

/// Read-only view of one pile, cards listed from bottom to top.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PileSnapshot {
    pub pile: PileRef,
    pub cards: Vec<TableCard>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{CardId, Rank, Suit};

    /// Every kind, with its answers to `is_tableau`, `is_foundation`, `is_pyramid` and `has_depth`.
    const KINDS: [(PileRef, bool, bool, bool, bool); 6] = [
        (PileRef::Stock, false, false, false, false),
        (PileRef::Waste, false, false, false, false),
        (PileRef::Foundation(2), false, true, false, false),
        (PileRef::Tableau(3), true, false, false, true),
        (PileRef::Cell(1), false, false, false, false),
        (
            PileRef::Pyramid { row: 4, index: 2 },
            false,
            false,
            true,
            false,
        ),
    ];

    #[test]
    fn is_tableau_holds_for_a_tableau_column_only() {
        for (pile, tableau, _, _, _) in KINDS {
            assert_eq!(pile.is_tableau(), tableau, "{pile:?}");
        }
    }

    #[test]
    fn is_foundation_holds_for_a_foundation_only() {
        for (pile, _, foundation, _, _) in KINDS {
            assert_eq!(pile.is_foundation(), foundation, "{pile:?}");
        }
    }

    #[test]
    fn is_pyramid_holds_for_a_pyramid_position_only() {
        for (pile, _, _, pyramid, _) in KINDS {
            assert_eq!(pile.is_pyramid(), pyramid, "{pile:?}");
        }
    }

    #[test]
    fn has_depth_holds_for_a_pile_that_holds_a_run_only() {
        for (pile, _, _, _, depth) in KINDS {
            assert_eq!(pile.has_depth(), depth, "{pile:?}");
        }
    }

    #[test]
    fn pile_ref_json_is_stable() {
        let cases = [
            (PileRef::Stock, r#""stock""#),
            (PileRef::Waste, r#""waste""#),
            (PileRef::Foundation(2), r#"{"foundation":2}"#),
            (PileRef::Tableau(6), r#"{"tableau":6}"#),
            (PileRef::Cell(1), r#"{"cell":1}"#),
            (
                PileRef::Pyramid { row: 3, index: 1 },
                r#"{"pyramid":{"row":3,"index":1}}"#,
            ),
        ];
        for (pile, json) in cases {
            assert_eq!(serde_json::to_string(&pile).unwrap(), json);
            assert_eq!(serde_json::from_str::<PileRef>(json).unwrap(), pile);
        }
    }

    #[test]
    fn snapshot_json_is_stable() {
        let card = Card {
            id: CardId(5),
            suit: Suit::Hearts,
            rank: Rank::Queen,
        };
        let snapshot = PileSnapshot {
            pile: PileRef::Tableau(0),
            cards: vec![TableCard {
                card,
                face_up: true,
            }],
        };
        let json = serde_json::to_string(&snapshot).unwrap();
        assert_eq!(
            json,
            r#"{"pile":{"tableau":0},"cards":[{"card":{"id":5,"suit":"hearts","rank":"queen"},"face_up":true}]}"#
        );
        assert_eq!(
            serde_json::from_str::<PileSnapshot>(&json).unwrap(),
            snapshot
        );
    }
}
