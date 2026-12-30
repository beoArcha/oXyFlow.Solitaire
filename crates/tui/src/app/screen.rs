//! Screen ownership and unified dispatch: `Screens` owns each screen once and maps the active
//! [`Screen`] tag to a borrowed view ([`Active`] / [`ActiveMut`]) in one place.

use oxysol_core::{Catalog, GameFamily, Variant};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

#[cfg(feature = "dev")]
use super::snapshot::ScreenKind;
use crate::action::{
    Action, BoardInput, GameSelectInput, MainMenuInput, Screen, SettingsInput, StatsInput,
};
use crate::audio::SoundCue;
use crate::clock::{Instant, Zone};
use crate::effect::Effect;
use crate::screens::achievements::AchievementsScreen;
use crate::screens::board::BoardScreen;
use crate::screens::game_select::GameSelect;
use crate::screens::main_menu::MainMenu;
use crate::screens::settings::SettingsScreen;
use crate::screens::stats::StatsScreen;
use crate::settings::GameGroup;
use crate::view::ViewCtx;

/// How a screen's internal view changes affect menu cues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SubviewCues {
    None,
    Tabs,
    Hierarchy,
}

/// The menu-cue rules belonging to a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ScreenCues {
    pub entry: SoundCue,
    pub subview: SubviewCues,
}

/// Every screen instance owned once by [`super::App`], preserving state across navigation.
pub(super) struct Screens {
    pub menu: MainMenu,
    pub select: GameSelect,
    pub board: BoardScreen,
    pub settings: SettingsScreen,
    pub stats: StatsScreen,
    pub achievements: AchievementsScreen,
}

impl Screens {
    pub(super) fn new(
        start_seed: Option<u64>,
        version: &'static str,
        zone: Zone,
        catalog: Catalog,
        now: Instant,
    ) -> Self {
        Self {
            menu: MainMenu::start(start_seed, version, catalog),
            select: GameSelect::new(catalog),
            board: BoardScreen::new(now),
            settings: SettingsScreen::new(),
            stats: StatsScreen::new(zone, catalog),
            achievements: AchievementsScreen::new(zone),
        }
    }

    pub(super) fn active(&self, screen: Screen) -> Active<'_> {
        match screen {
            Screen::MainMenu => Active::MainMenu(&self.menu),
            Screen::GameSelect => Active::GameSelect(&self.select),
            Screen::Board => Active::Board(&self.board),
            Screen::Settings => Active::Settings(&self.settings),
            Screen::Stats => Active::Stats(&self.stats),
            Screen::Achievements => Active::Achievements(&self.achievements),
        }
    }

    pub(super) fn active_mut(&mut self, screen: Screen) -> ActiveMut<'_> {
        match screen {
            Screen::MainMenu => ActiveMut::MainMenu(&mut self.menu),
            Screen::GameSelect => ActiveMut::GameSelect(&mut self.select),
            Screen::Board => ActiveMut::Board(&mut self.board),
            Screen::Settings => ActiveMut::Settings(&mut self.settings),
            Screen::Stats => ActiveMut::Stats(&mut self.stats),
            Screen::Achievements => ActiveMut::Achievements(&mut self.achievements),
        }
    }
}

/// Borrowed read-only view of the active screen.
pub(super) enum Active<'a> {
    MainMenu(&'a MainMenu),
    GameSelect(&'a GameSelect),
    Board(&'a BoardScreen),
    Settings(&'a SettingsScreen),
    Stats(&'a StatsScreen),
    Achievements(&'a AchievementsScreen),
}

/// Borrowed mutable view of the active screen.
pub(super) enum ActiveMut<'a> {
    MainMenu(&'a mut MainMenu),
    GameSelect(&'a mut GameSelect),
    Board(&'a mut BoardScreen),
    Settings(&'a mut SettingsScreen),
    Stats(&'a mut StatsScreen),
    Achievements(&'a mut AchievementsScreen),
}

impl Active<'_> {
    pub(super) fn scope(&self) -> Screen {
        match self {
            Active::MainMenu(menu) => menu.scope(),
            Active::GameSelect(_) => Screen::GameSelect,
            Active::Board(_) => Screen::Board,
            Active::Settings(_) => Screen::Settings,
            Active::Stats(_) => Screen::Stats,
            Active::Achievements(_) => Screen::Achievements,
        }
    }

    pub(super) fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        match self {
            Active::MainMenu(menu) => menu.footer_action_at(cell),
            Active::GameSelect(select) => select.footer_action_at(cell),
            Active::Board(board) => board.footer_action_at(cell),
            Active::Settings(settings) => settings.footer_action_at(cell),
            Active::Stats(stats) => stats.footer_action_at(cell),
            Active::Achievements(achievements) => achievements.footer_action_at(cell),
        }
    }

    pub(super) fn captures_text(&self) -> bool {
        match self {
            Active::MainMenu(menu) => menu.captures_text(),
            Active::GameSelect(select) => select.captures_text(),
            Active::Settings(settings) => settings.captures_text(),
            Active::Board(_) | Active::Stats(_) | Active::Achievements(_) => false,
        }
    }

    pub(super) fn field_open(&self) -> bool {
        match self {
            Active::MainMenu(menu) => menu.searching_games(),
            Active::GameSelect(select) => select.searching(),
            Active::Settings(settings) => settings.captures_text(),
            Active::Board(_) | Active::Stats(_) | Active::Achievements(_) => false,
        }
    }

    pub(super) fn focus_place(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> (usize, usize) {
        match self {
            Active::MainMenu(menu) => menu.focus_place(favourites, folded),
            Active::GameSelect(select) => (0, select.focus_row(favourites, folded)),
            Active::Settings(settings) => settings.focus_place(),
            Active::Stats(stats) => stats.focus_place(),
            Active::Achievements(achievements) => achievements.focus_place(),
            Active::Board(_) => (0, 0),
        }
    }

    /// The family of the game the list of games has in focus, or `None` on any other screen.
    pub(super) fn focused_family(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> Option<GameFamily> {
        match self {
            Active::MainMenu(menu) => menu.focused_family(favourites, folded),
            Active::GameSelect(select) => select.focused_family(favourites, folded),
            Active::Board(_) | Active::Settings(_) | Active::Stats(_) | Active::Achievements(_) => {
                None
            }
        }
    }

    pub(super) fn cues(&self) -> ScreenCues {
        match self {
            Active::MainMenu(_) => ScreenCues {
                entry: SoundCue::MenuBack,
                subview: SubviewCues::Hierarchy,
            },
            Active::Board(_) => ScreenCues {
                entry: SoundCue::MenuSelect,
                subview: SubviewCues::None,
            },
            Active::GameSelect(_) | Active::Stats(_) | Active::Achievements(_) => ScreenCues {
                entry: SoundCue::MenuOpen,
                subview: SubviewCues::None,
            },
            Active::Settings(_) => ScreenCues {
                entry: SoundCue::MenuOpen,
                subview: SubviewCues::Tabs,
            },
        }
    }

    #[cfg(feature = "dev")]
    pub(super) fn snapshot_kind(&self) -> ScreenKind {
        match self {
            Active::MainMenu(_) => ScreenKind::MainMenu,
            Active::GameSelect(_) => ScreenKind::GameSelect,
            Active::Board(_) => ScreenKind::Board,
            Active::Settings(_) => ScreenKind::Settings,
            Active::Stats(_) => ScreenKind::Stats,
            Active::Achievements(_) => ScreenKind::Achievements,
        }
    }
}

impl ActiveMut<'_> {
    pub(super) fn handle(
        &mut self,
        key: &KeyEvent,
        action: Option<Action>,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        match self {
            ActiveMut::MainMenu(menu) => {
                menu.handle(key, action.and_then(MainMenuInput::from_action), ctx)
            }
            ActiveMut::GameSelect(select) => {
                select.handle(key, action.and_then(GameSelectInput::from_action), ctx)
            }
            ActiveMut::Board(board) => {
                board.handle(key, action.and_then(BoardInput::from_action), ctx)
            }
            ActiveMut::Settings(settings) => {
                settings.handle(key, action.and_then(SettingsInput::from_action), ctx)
            }
            ActiveMut::Stats(stats) => stats.handle(key, action.and_then(StatsInput::from_action)),
            ActiveMut::Achievements(achievements) => {
                achievements.handle(key, action.and_then(Action::nav))
            }
        }
    }

    pub(super) fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        match self {
            ActiveMut::MainMenu(menu) => menu.handle_mouse(event, ctx),
            ActiveMut::GameSelect(select) => select.handle_mouse(event, ctx),
            ActiveMut::Board(board) => board.handle_mouse(event, ctx),
            ActiveMut::Settings(settings) => settings.handle_mouse(event, ctx),
            ActiveMut::Stats(stats) => stats.handle_mouse(event),
            ActiveMut::Achievements(achievements) => achievements.handle_mouse(event),
        }
    }

    pub(super) fn handle_paste(&mut self, text: &str) {
        if let ActiveMut::MainMenu(menu) = self {
            menu.handle_paste(text);
        }
    }

    pub(super) fn on_tick(&mut self, now: Instant) {
        if let ActiveMut::MainMenu(menu) = self {
            menu.on_tick(now);
        }
    }

    pub(super) fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        other_pane_focused: bool,
        ctx: &ViewCtx<'_>,
    ) {
        let covered = ctx.keys_covered;
        match self {
            ActiveMut::MainMenu(menu) => {
                menu.set_other_pane_focused(covered);
                menu.draw(frame, area, ctx);
            }
            ActiveMut::GameSelect(select) => {
                select.set_other_pane_focused(covered);
                select.draw(frame, area, ctx);
            }
            ActiveMut::Board(board) => {
                board.set_other_pane_focused(other_pane_focused);
                board.draw(frame, area, ctx);
            }
            ActiveMut::Settings(settings) => {
                settings.set_other_pane_focused(covered);
                settings.draw(frame, area, ctx);
            }
            ActiveMut::Stats(stats) => {
                stats.set_other_pane_focused(covered);
                stats.draw(frame, area, ctx);
            }
            ActiveMut::Achievements(achievements) => {
                achievements.set_other_pane_focused(covered);
                achievements.draw(frame, area, ctx);
            }
        }
    }

    pub(super) fn take_refused(&mut self) -> bool {
        match self {
            ActiveMut::MainMenu(menu) => menu.take_refused(),
            ActiveMut::Settings(settings) => settings.take_refused(),
            ActiveMut::Stats(stats) => stats.take_refused(),
            ActiveMut::Achievements(achievements) => achievements.take_refused(),
            ActiveMut::GameSelect(_) | ActiveMut::Board(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_screen() -> [Screen; 6] {
        let sample = Screen::MainMenu;
        match sample {
            Screen::MainMenu
            | Screen::GameSelect
            | Screen::Board
            | Screen::Settings
            | Screen::Stats
            | Screen::Achievements => [
                Screen::MainMenu,
                Screen::GameSelect,
                Screen::Board,
                Screen::Settings,
                Screen::Stats,
                Screen::Achievements,
            ],
        }
    }

    #[test]
    fn every_screen_dispatches_through_active_and_active_mut() {
        let mut screens = Screens::new(
            None,
            "0.7.0-test",
            Zone::Utc,
            Catalog::STANDARD,
            Instant::now(),
        );
        for screen in every_screen() {
            let active = screens.active(screen);
            assert_eq!(active.scope(), screen);
            let _ = active.captures_text();
            let _ = active.field_open();
            let _ = active.focus_place(&[], &[]);
            let _ = active.footer_action_at((0, 0));
            let _ = active.cues();
            #[cfg(feature = "dev")]
            let _ = active.snapshot_kind();
            assert!(!screens.active_mut(screen).take_refused());
        }
    }
}
