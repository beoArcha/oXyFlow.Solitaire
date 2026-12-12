//! State of the "How to play" window: which game it explains and how far it is scrolled.

use oxysol_core::{GameFamily, GameOptions, Variant};

use super::super::scroll_anchor;
use super::content;
use crate::glyphs::Glyphs;
use crate::i18n::{t, tf};
use crate::settings::WasteKey;
use crate::widgets::scrollbar::Metrics;

/// A game's rules page paired with the rule options in force for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RulesContext {
    pub rules: Rules,
    pub options: GameOptions,
    pub waste_key: WasteKey,
}

impl RulesContext {
    /// Pairs `rules` with `options`.
    pub const fn new(rules: Rules, options: GameOptions) -> Self {
        Self {
            rules,
            options,
            waste_key: WasteKey::Automatic,
        }
    }

    /// Sets the effective waste-key mode shown in the controls list.
    pub const fn with_waste_key(mut self, waste_key: WasteKey) -> Self {
        self.waste_key = waste_key;
        self
    }

    /// The page and `options` of `variant`.
    pub const fn for_variant(variant: Variant, options: GameOptions) -> Self {
        Self::new(Rules::of(variant), options)
    }
}

impl From<Rules> for RulesContext {
    fn from(rules: Rules) -> Self {
        Self::new(rules, GameOptions::DEFAULT)
    }
}

/// The games the window explains. Variants of one game share a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    Klondike,
    Spider,
    FreeCell,
    Pyramid,
    Yukon,
    Scorpion,
    Golf,
    TriPeaks,
}

impl Rules {
    /// Every game, in tab order.
    pub const ALL: [Rules; 8] = [
        Rules::Klondike,
        Rules::Spider,
        Rules::FreeCell,
        Rules::Pyramid,
        Rules::Yukon,
        Rules::Scorpion,
        Rules::Golf,
        Rules::TriPeaks,
    ];

    /// The rules page for a game family.
    pub const fn from_family(family: GameFamily) -> Self {
        match family {
            GameFamily::Klondike => Rules::Klondike,
            GameFamily::Spider => Rules::Spider,
            GameFamily::FreeCell => Rules::FreeCell,
            GameFamily::Pyramid => Rules::Pyramid,
            GameFamily::Yukon => Rules::Yukon,
            GameFamily::Scorpion => Rules::Scorpion,
            GameFamily::Golf => Rules::Golf,
            GameFamily::TriPeaks => Rules::TriPeaks,
        }
    }

    /// The game a variant belongs to.
    pub const fn of(variant: Variant) -> Self {
        Self::from_family(variant.family())
    }

    /// Localization key of the name shown on the tab.
    pub const fn name_key(self) -> &'static str {
        match self {
            Rules::Klondike => "rules.game.klondike",
            Rules::Spider => "rules.game.spider",
            Rules::FreeCell => "rules.game.freecell",
            Rules::Pyramid => "rules.game.pyramid",
            Rules::Yukon => "rules.game.yukon",
            Rules::Scorpion => "rules.game.scorpion",
            Rules::Golf => "rules.game.golf",
            Rules::TriPeaks => "rules.game.tripeaks",
        }
    }

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|rules| *rules == self)
            .unwrap_or(0)
    }
}

/// The open window: the game on show and the first visible line of its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HowToPlay {
    pub rules: Rules,
    pub options: GameOptions,
    pub waste_key: WasteKey,
    pub scroll: u16,
    pub anchor: usize,
    pub from_help: bool,
    pub(super) drag: Option<u16>,
    view: u16,
    text_width: usize,
}

impl HowToPlay {
    /// The window opened on `rules`, at the top, with the default game options.
    pub const fn new(rules: Rules) -> Self {
        Self::with_options(rules, GameOptions::DEFAULT)
    }

    /// The window opened on `rules` under `options`, at the top.
    pub const fn with_options(rules: Rules, options: GameOptions) -> Self {
        Self {
            rules,
            options,
            waste_key: WasteKey::Automatic,
            scroll: 0,
            anchor: 0,
            from_help: false,
            drag: None,
            view: content::VIEW_ROWS as u16,
            text_width: content::TEXT_WIDTH,
        }
    }

    /// Sets the effective waste-key mode shown in the controls list.
    pub const fn with_waste_key(mut self, waste_key: WasteKey) -> Self {
        self.waste_key = waste_key;
        self
    }

    /// The window's active game and rule options.
    pub const fn context(self) -> RulesContext {
        RulesContext::new(self.rules, self.options).with_waste_key(self.waste_key)
    }

    /// The same window, reached from the Help window through its tabs.
    pub const fn reached_from_help(mut self) -> Self {
        self.from_help = true;
        self
    }

    /// The window's title key: "How to play" when it was opened as the rules, and the help
    /// title (with a `{sep}` fill) when the Rules tab was reached from the Help window.
    pub const fn title_key(self) -> &'static str {
        if self.from_help {
            "help.rules.title_from_help"
        } else {
            "help.rules.title"
        }
    }

    /// The window's title with `{sep}` filled from `glyphs`.
    pub fn title(&self, glyphs: &Glyphs) -> String {
        if self.from_help {
            tf(self.title_key(), &[("sep", glyphs.title_separator)])
        } else {
            t(self.title_key()).into_owned()
        }
    }

    /// Takes the number of text rows and columns the box shows at the current size and scale.
    pub fn set_layout(&mut self, rows: u16, text_width: usize) {
        self.view = rows;
        self.text_width = text_width;
    }

    /// Takes the number of text rows the box shows at the current size.
    #[cfg(test)]
    pub fn set_view(&mut self, rows: u16) {
        self.view = rows;
    }

    /// The window opened on the game of `variant` under `options`.
    pub const fn for_variant(variant: Variant, options: GameOptions) -> Self {
        Self::with_options(Rules::of(variant), options)
    }

    /// Shows the next game (`forward`) or the previous one, wrapping around, from the top.
    pub fn switch(&mut self, forward: bool) {
        let count = Rules::ALL.len();
        let index = self.rules.index();
        let next = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
        self.show(Rules::ALL[next]);
    }

    /// Shows `rules` from the top, keeping the active options and window layout.
    pub fn show(&mut self, rules: Rules) {
        let from_help = self.from_help;
        let view = self.view;
        let text_width = self.text_width;
        let options = self.options;
        let waste_key = self.waste_key;
        *self = Self::with_options(rules, options).with_waste_key(waste_key);
        self.from_help = from_help;
        self.view = view;
        self.text_width = text_width;
    }

    /// The largest value of `scroll` for the current game: the last line sits on the last row.
    pub fn max_scroll(&self) -> u16 {
        let lines =
            content::rows_for_mode(self.rules, self.options, self.waste_key, self.text_width).len();
        u16::try_from(lines.saturating_sub(usize::from(self.view))).unwrap_or(u16::MAX)
    }

    /// Scrolls by `lines` (negative goes up), staying inside the text.
    pub fn scroll_by(&mut self, lines: i32) {
        let target = i32::from(self.scroll).saturating_add(lines);
        let clamped = target.clamp(0, i32::from(self.max_scroll()));
        self.scroll = u16::try_from(clamped).unwrap_or(0);
        self.capture_anchor();
    }

    /// Scrolls to the first (`false`) or the last line.
    pub fn scroll_to(&mut self, end: bool) {
        self.scroll = if end { self.max_scroll() } else { 0 };
        self.capture_anchor();
    }

    /// Takes the anchor of the current scroll from the centred text at the stored width.
    pub fn capture_anchor(&mut self) {
        let rows =
            content::rows_for_mode(self.rules, self.options, self.waste_key, self.text_width);
        self.note_anchor(&scroll_anchor::counts_of_rows(&rows));
    }

    /// Takes the anchor of the current scroll from `counts`, one non-blank count per row.
    pub fn note_anchor(&mut self, counts: &[usize]) {
        self.anchor = scroll_anchor::anchor_of(counts, usize::from(self.scroll));
    }

    /// Puts the first visible row on the stored anchor in `counts`, clamped to `view` rows.
    pub fn apply_anchor(&mut self, counts: &[usize], view: u16) {
        let offset = scroll_anchor::offset_of(counts, self.anchor, usize::from(view));
        self.scroll = u16::try_from(offset).unwrap_or(0);
    }

    /// The scroll bar's view of the text: its lines, the `view` rows that show and the position.
    #[cfg(test)]
    pub fn metrics(&self, view: u16) -> Metrics {
        self.metrics_for(view, self.text_width)
    }

    /// The scroll bar's view of the text wrapped to `text_width` columns.
    pub fn metrics_for(&self, view: u16, text_width: usize) -> Metrics {
        Metrics {
            total: content::rows_for_mode(self.rules, self.options, self.waste_key, text_width)
                .len(),
            view: usize::from(view),
            offset: usize::from(self.scroll),
        }
    }

    /// Puts the first visible line on `line`, staying inside the text.
    pub fn scroll_to_line(&mut self, line: usize) {
        let clamped = line.min(usize::from(self.max_scroll()));
        self.scroll = u16::try_from(clamped).unwrap_or(0);
        self.capture_anchor();
    }
}
