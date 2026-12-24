//! The board aids: visual hints, side panels, auto-finish and quick move. Settings and the quick
//! options change the same values: a change works at once and is saved for all games.

use super::{
    AuraMode, AuraStyle, HintMode, Settings, VALUE_OFF_KEY, VALUE_ON_KEY, WasteKey,
    clamp_stock_memory, step_stock_memory,
};
use crate::i18n::{t, tf};
use crate::layout::InterfaceSize;

/// Columns an aid row is indented when it sits beneath its controlling switch in Settings.
const CHILD_INDENT: usize = 2;

/// What can block an [`Aid`] row in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AidBlocker {
    AuraStyle,
    Aid(Aid),
}

/// The aids as one value: what the player may switch on the board and set as default in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aids {
    pub aura: AuraMode,
    pub target_marks: bool,
    pub guide_panel: bool,
    pub moves_panel: bool,
    pub auto_finish: bool,
    pub quick_move: bool,
    pub waste_key: WasteKey,
    pub no_moves_dialog: bool,
    pub hint_mode: HintMode,
    pub stock_memory: u8,
    pub best_move: bool,
}

/// One aid, as a row in Settings and in the quick options dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Aid {
    Aura,
    TargetMarks,
    GuidePanel,
    MovesPanel,
    AutoFinish,
    QuickMove,
    WasteKey,
    NoMovesDialog,
    HintKnowledge,
    StockMemory,
    BestMove,
}

impl Aid {
    /// Every aid, top to bottom.
    pub const ALL: [Aid; 11] = [
        Aid::Aura,
        Aid::TargetMarks,
        Aid::GuidePanel,
        Aid::MovesPanel,
        Aid::AutoFinish,
        Aid::QuickMove,
        Aid::WasteKey,
        Aid::NoMovesDialog,
        Aid::HintKnowledge,
        Aid::StockMemory,
        Aid::BestMove,
    ];

    pub const fn label_key(self) -> &'static str {
        match self {
            Aid::Aura => "settings.row.aura",
            Aid::TargetMarks => "settings.row.target_marks",
            Aid::GuidePanel => "settings.row.guide_panel",
            Aid::MovesPanel => "settings.row.moves_panel",
            Aid::AutoFinish => "settings.row.auto_finish",
            Aid::QuickMove => "settings.row.quick_move",
            Aid::WasteKey => "settings.row.waste_key",
            Aid::NoMovesDialog => "settings.row.no_moves_dialog",
            Aid::HintKnowledge => "settings.row.hint_knowledge",
            Aid::StockMemory => "settings.row.stock_memory",
            Aid::BestMove => "settings.row.best_move",
        }
    }

    pub const fn description_key(self) -> &'static str {
        match self {
            Aid::Aura => "settings.desc.aura",
            Aid::TargetMarks => "settings.desc.target_marks",
            Aid::GuidePanel => "settings.desc.guide_panel",
            Aid::MovesPanel => "settings.desc.moves_panel",
            Aid::AutoFinish => "settings.desc.auto_finish",
            Aid::QuickMove => "settings.desc.quick_move",
            Aid::WasteKey => "settings.desc.waste_key",
            Aid::NoMovesDialog => "settings.desc.no_moves_dialog",
            Aid::HintKnowledge => "settings.desc.hint_knowledge",
            Aid::StockMemory => "settings.desc.stock_memory",
            Aid::BestMove => "settings.desc.best_move",
        }
    }

    /// Whether the aid is a side panel that needs a wide screen.
    pub const fn is_panel(self) -> bool {
        match self {
            Aid::GuidePanel | Aid::MovesPanel => true,
            Aid::Aura
            | Aid::TargetMarks
            | Aid::AutoFinish
            | Aid::QuickMove
            | Aid::WasteKey
            | Aid::NoMovesDialog
            | Aid::HintKnowledge
            | Aid::StockMemory
            | Aid::BestMove => false,
        }
    }

    /// Columns this aid's label is indented in Settings under its controlling switch.
    pub(crate) const fn indent(self) -> usize {
        match self {
            Aid::Aura | Aid::StockMemory => CHILD_INDENT,
            Aid::TargetMarks
            | Aid::GuidePanel
            | Aid::MovesPanel
            | Aid::AutoFinish
            | Aid::QuickMove
            | Aid::WasteKey
            | Aid::NoMovesDialog
            | Aid::HintKnowledge
            | Aid::BestMove => 0,
        }
    }

    /// The switch that blocks this aid under `aura_style`, `quick_move` and `hint_mode`, if any.
    pub(crate) const fn blocker(
        self,
        aura_style: AuraStyle,
        quick_move: bool,
        hint_mode: HintMode,
    ) -> Option<AidBlocker> {
        match self {
            Aid::Aura => match aura_style {
                AuraStyle::MarksOnly => Some(AidBlocker::AuraStyle),
                AuraStyle::Halo | AuraStyle::Frame => None,
            },
            Aid::WasteKey => {
                if quick_move {
                    None
                } else {
                    Some(AidBlocker::Aid(Aid::QuickMove))
                }
            }
            Aid::StockMemory => match hint_mode {
                HintMode::Full | HintMode::Rules => Some(AidBlocker::Aid(Aid::HintKnowledge)),
                HintMode::Player => None,
            },
            Aid::TargetMarks
            | Aid::GuidePanel
            | Aid::MovesPanel
            | Aid::AutoFinish
            | Aid::QuickMove
            | Aid::NoMovesDialog
            | Aid::HintKnowledge
            | Aid::BestMove => None,
        }
    }

    /// The aid that blocks this aid under `aids`; an aura style never counts, since it is no aid.
    pub(crate) const fn blocking_aid(self, aids: &Aids) -> Option<Aid> {
        match self.blocker(AuraStyle::Halo, aids.quick_move, aids.hint_mode) {
            Some(AidBlocker::Aid(switch)) => Some(switch),
            Some(AidBlocker::AuraStyle) | None => None,
        }
    }

    /// Whether the aid is on; the aura counts as on when it is full. The two choice rows are
    /// always on so they step rather than toggle the menu cue.
    pub const fn is_on(self, aids: &Aids) -> bool {
        match self {
            Aid::Aura => match aids.aura {
                AuraMode::Full => true,
                AuraMode::FocusOnly => false,
            },
            Aid::TargetMarks => aids.target_marks,
            Aid::GuidePanel => aids.guide_panel,
            Aid::MovesPanel => aids.moves_panel,
            Aid::AutoFinish => aids.auto_finish,
            Aid::QuickMove => aids.quick_move,
            Aid::NoMovesDialog => aids.no_moves_dialog,
            Aid::BestMove => aids.best_move,
            Aid::WasteKey => match aids.waste_key {
                WasteKey::Off => false,
                WasteKey::SemiAutomatic | WasteKey::Automatic => true,
            },
            Aid::HintKnowledge | Aid::StockMemory => true,
        }
    }

    /// The value as the player reads it.
    pub fn value_text(self, aids: &Aids) -> String {
        let key = match self {
            Aid::StockMemory => return clamp_stock_memory(aids.stock_memory).to_string(),
            Aid::HintKnowledge => aids.hint_mode.label_key(),
            Aid::Aura => {
                if self.is_on(aids) {
                    "settings.aura.full"
                } else {
                    "settings.aura.focus_only"
                }
            }
            Aid::WasteKey => aids.waste_key.label_key(),
            Aid::TargetMarks
            | Aid::GuidePanel
            | Aid::MovesPanel
            | Aid::AutoFinish
            | Aid::QuickMove
            | Aid::NoMovesDialog
            | Aid::BestMove => {
                if self.is_on(aids) {
                    VALUE_ON_KEY
                } else {
                    VALUE_OFF_KEY
                }
            }
        };
        t(key).into_owned()
    }

    /// The value for a screen of `columns` at the default interface scale: a side panel that is
    /// on says which width it needs when the screen is too narrow for it.
    pub fn value_for(self, aids: &Aids, columns: u16) -> String {
        self.value_for_size(aids, columns, InterfaceSize::default())
    }

    /// The value for a screen of `columns` at `interface_size`: a side panel that is on says which
    /// width it needs when the screen is too narrow for it.
    pub fn value_for_size(
        self,
        aids: &Aids,
        columns: u16,
        interface_size: InterfaceSize,
    ) -> String {
        let value = self.value_text(aids);
        let needed = interface_size.scale().chrome.standard_min_width;
        if self.is_panel() && self.is_on(aids) && columns < needed {
            return tf(
                "settings.value.needs_columns",
                &[
                    ("value", value.as_str()),
                    ("needed", &needed.to_string()),
                    ("now", &columns.to_string()),
                ],
            );
        }
        value
    }

    /// The aids after this one was stepped (`forward` or backward); the others stay as they were.
    pub fn stepped(self, aids: &Aids, forward: bool) -> Aids {
        let mut next = *aids;
        match self {
            Aid::Aura => {
                next.aura = match aids.aura {
                    AuraMode::Full => AuraMode::FocusOnly,
                    AuraMode::FocusOnly => AuraMode::Full,
                };
            }
            Aid::TargetMarks => next.target_marks = !aids.target_marks,
            Aid::GuidePanel => next.guide_panel = !aids.guide_panel,
            Aid::MovesPanel => next.moves_panel = !aids.moves_panel,
            Aid::AutoFinish => next.auto_finish = !aids.auto_finish,
            Aid::QuickMove => next.quick_move = !aids.quick_move,
            Aid::WasteKey => next.waste_key = aids.waste_key.stepped(forward),
            Aid::NoMovesDialog => next.no_moves_dialog = !aids.no_moves_dialog,
            Aid::HintKnowledge => next.hint_mode = aids.hint_mode.stepped(forward),
            Aid::StockMemory => next.stock_memory = step_stock_memory(aids.stock_memory, forward),
            Aid::BestMove => next.best_move = !aids.best_move,
        }
        next
    }

    pub fn toggled(self, aids: &Aids) -> Aids {
        self.stepped(aids, true)
    }
}

impl Settings {
    pub fn aids(&self) -> Aids {
        Aids {
            aura: self.aura,
            target_marks: self.target_marks,
            guide_panel: self.guide_panel,
            moves_panel: self.moves_panel,
            auto_finish: self.auto_finish,
            quick_move: self.quick_move,
            waste_key: self.waste_key,
            no_moves_dialog: self.no_moves_dialog,
            hint_mode: self.hint_mode,
            stock_memory: self.stock_memory,
            best_move: self.best_move,
        }
    }

    pub fn with_aids(&self, aids: Aids) -> Self {
        Self {
            aura: aids.aura,
            target_marks: aids.target_marks,
            guide_panel: aids.guide_panel,
            moves_panel: aids.moves_panel,
            auto_finish: aids.auto_finish,
            quick_move: aids.quick_move,
            waste_key: aids.waste_key,
            no_moves_dialog: aids.no_moves_dialog,
            hint_mode: aids.hint_mode,
            stock_memory: clamp_stock_memory(aids.stock_memory),
            best_move: aids.best_move,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aids_round_trip_through_the_settings() {
        let aids = Aids {
            aura: AuraMode::FocusOnly,
            target_marks: false,
            guide_panel: false,
            moves_panel: false,
            auto_finish: false,
            quick_move: false,
            waste_key: WasteKey::SemiAutomatic,
            no_moves_dialog: false,
            hint_mode: HintMode::Full,
            stock_memory: 7,
            best_move: false,
        };
        let settings = Settings::default().with_aids(aids);
        assert_eq!(settings.aids(), aids);
        assert_eq!(settings.audio.master, Settings::default().audio.master);
    }

    #[test]
    fn every_aid_switches_only_itself_and_back() {
        let base = Settings::default().aids();
        for aid in Aid::ALL {
            let once = aid.toggled(&base);
            assert_ne!(once, base, "{aid:?}");
            assert_eq!(aid.stepped(&once, false), base, "{aid:?}");
            if !matches!(aid, Aid::WasteKey | Aid::StockMemory | Aid::HintKnowledge) {
                assert_eq!(aid.is_on(&once), !aid.is_on(&base), "{aid:?}");
                assert_eq!(aid.toggled(&once), base, "{aid:?}");
            }
        }
    }
}
