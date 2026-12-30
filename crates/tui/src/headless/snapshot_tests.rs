use std::time::Instant;

use oxysol_core::{DrawCount, GameFamily, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;

use crate::Modal;
use crate::app::{App, Deps, DisplayDeps, Zone};
use crate::audio::{AudioStatus, NullAudio};
use crate::clipboard::NullClipboard;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::export::NullExporter;
use crate::glyphs::Glyphs;
use crate::settings::{DockSide, Settings};
use crate::solver::NullSolver;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{TEST_VERSION, TRUE_COLOR, sound_styles};
use crate::theme::{Theme, UserTheme};
use crate::view::ViewCtx;
use crate::widgets::overlay::{
    self, BoardView, GraphicsCheck, GuideWindow, HelpWindow, HowToPlay, MovesWindow, QuickOptions,
    SearchProgress, TextDialog, WinSummary,
};

#[test]
fn overlay_rect_matches_drawn_border_for_every_modal() {
    let area = Rect::new(0, 0, 140, 40);
    let now = Instant::now();
    let mut settings = Settings::for_caps(&TRUE_COLOR);
    let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR));
    let glyphs = Glyphs::styled(
        settings.drawn_glyph_mode(false),
        &settings.front_style,
        &settings.back_style,
    );
    let styles = sound_styles();

    let modals = [
        Modal::help(),
        Modal::Help(HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike))),
        Modal::Help(HelpWindow::for_command_line()),
        Modal::Guide(GuideWindow::new(20)),
        Modal::Moves(MovesWindow::new(Vec::new())),
        Modal::Quick(QuickOptions::new(&settings, true)),
        Modal::pause(),
        Modal::confirm("board.confirm.quit", Effect::Quit),
        Modal::Text(TextDialog::GraphicsCheck(GraphicsCheck::new(
            &settings,
            false,
            Effect::None,
        ))),
        Modal::alert("common.error.storage"),
        Modal::Text(TextDialog::Search(SearchProgress {
            variant: Variant::Klondike(DrawCount::One),
            tried: 3,
            cap: 40,
            capped: false,
            can_play_unproven: false,
            focus: 0,
            frame: 0,
            seconds: None,
        })),
        Modal::win(WinSummary::default()),
        Modal::no_moves(true),
        Modal::no_moves(false),
        Modal::no_win(true),
        Modal::no_win(false),
    ];

    for modal in &modals {
        let mut terminal = Terminal::new(TestBackend::new(area.width, area.height)).unwrap();
        let ctx = ViewCtx {
            theme: &theme,
            glyphs: &glyphs,
            settings: &settings,
            caps: &TRUE_COLOR,
            audio_status: AudioStatus::NotBuilt,
            sound_styles: &styles,
            saved: None,
            waiting_games: &[],
            pointer: None,
            now,
            font: Default::default(),
            notice: None,
            latest_achievement: None,
            playing_sample: None,
            keys_covered: false,
        };
        terminal
            .draw(|frame| {
                overlay::draw(frame, area, modal, &BoardView::None, &ctx);
            })
            .unwrap();
        let rect = overlay::rect_for(area, modal, DockSide::Centre, settings.interface_size)
            .expect("centered modal should have a rect");
        let buf = terminal.backend().buffer();
        assert_eq!(
            buf[(rect.x, rect.y)].symbol(),
            "╔",
            "top-left for {modal:?}"
        );
        assert_eq!(
            buf[(rect.right() - 1, rect.y)].symbol(),
            "╗",
            "top-right for {modal:?}"
        );
        assert_eq!(
            buf[(rect.x, rect.bottom() - 1)].symbol(),
            "╚",
            "bottom-left for {modal:?}"
        );
        assert_eq!(
            buf[(rect.right() - 1, rect.bottom() - 1)].symbol(),
            "╝",
            "bottom-right for {modal:?}"
        );
    }

    settings.help_dock = DockSide::Right;
    let mut app = App::new(
        Deps {
            storage: Box::new(MemoryStorage::new()),
            audio: Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            clipboard: Box::new(NullClipboard),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
            seeds: Box::new(|| 1),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed: 0,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: styles,
            user_theme: UserTheme::Missing,
            solver: Box::new(NullSolver::default()),
            display: DisplayDeps::none(),
            version: TEST_VERSION,
            zone: Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        Instant::now(),
    );
    app.apply(Effect::Apply(settings));
    app.apply(Effect::Open(DialogRequest::Help));
    let mut terminal = Terminal::new(TestBackend::new(area.width, area.height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let snap = app.snapshot();
    assert!(snap.dock_mode.is_some_and(|d| d.docked));
    let rect = snap.overlay_rect.expect("docked modal should have a rect");
    let buf = terminal.backend().buffer();
    assert_eq!(buf[(rect.x, rect.y)].symbol(), "╔");
    assert_eq!(buf[(rect.x + rect.width - 1, rect.y)].symbol(), "╗");
    assert_eq!(buf[(rect.x, rect.y + rect.height - 1)].symbol(), "╚");
    assert_eq!(
        buf[(rect.x + rect.width - 1, rect.y + rect.height - 1)].symbol(),
        "╝"
    );
}
