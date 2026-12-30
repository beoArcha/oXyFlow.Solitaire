//! Tests of navigation error handling, logging and export cause chains.

use tracing::Level;

use crate::action::Screen;
use crate::export::{ExportError, ExportRequest, Exporter};
use crate::i18n;
use crate::test_support::{Harness, capture_logs};

#[derive(Debug, thiserror::Error)]
#[error("the export of `{game}` is not valid JSON")]
struct Invalid {
    game: String,
}

struct FailingExporter;

impl Exporter for FailingExporter {
    fn export(&mut self, _request: ExportRequest<'_>) -> Result<String, ExportError> {
        Err(ExportError::Io(std::io::Error::other(Invalid {
            game: "klondike_one".to_owned(),
        })))
    }
}

#[test]
fn export_failure_logs_the_step_and_its_source_chain() {
    let mut h = Harness::new();
    h.app.services.exporter = Box::new(FailingExporter);
    h.press(ratatui::crossterm::event::KeyCode::Enter);
    h.press(ratatui::crossterm::event::KeyCode::Enter);

    let events = capture_logs(|| h.app.export_game());

    let warn = events
        .iter()
        .find(|e| e.level == Level::WARN && e.message.contains("the game could not be exported"))
        .expect("export warning");
    assert!(
        warn.error_chain
            .iter()
            .any(|c| c.contains("the export could not be written")),
        "{warn:?}"
    );
    assert!(
        warn.error_chain.iter().any(|c| c.contains("klondike_one")),
        "{warn:?}"
    );
}

#[test]
fn stats_read_failure_logs_warning_and_shows_load_failed() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;

    let events = capture_logs(|| h.app.goto(Screen::Stats));

    assert_eq!(h.app.screen(), Screen::Stats);
    let warn = events
        .iter()
        .find(|e| {
            e.level == Level::WARN && e.message.contains("the game history could not be read")
        })
        .expect("stats warning");
    assert!(
        warn.error_chain
            .iter()
            .any(|c| c.contains("injected failure")),
        "{warn:?}"
    );
    assert!(h.text().contains(i18n::t("stats.load_failed").as_ref()));
}

#[test]
fn achievements_read_failure_logs_warning_and_shows_load_failed() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;

    let events = capture_logs(|| h.app.goto(Screen::Achievements));

    assert_eq!(h.app.screen(), Screen::Achievements);
    let warn = events
        .iter()
        .find(|e| {
            e.level == Level::WARN && e.message.contains("earned achievements could not be read")
        })
        .expect("achievements warning");
    assert!(
        warn.error_chain
            .iter()
            .any(|c| c.contains("injected failure")),
        "{warn:?}"
    );
    assert!(
        h.text()
            .contains(i18n::t("achievements.load_failed").as_ref())
    );
}

#[test]
fn menu_history_read_failure_logs_once_until_it_works_again() {
    let mut h = Harness::new();

    h.storage.borrow_mut().failing = true;
    let first = capture_logs(|| h.app.refresh_menu_history());
    let first_warns: Vec<_> = first
        .iter()
        .filter(|e| {
            e.level == Level::WARN && e.message.contains("the game history could not be read")
        })
        .collect();
    assert_eq!(first_warns.len(), 1, "{first:?}");
    assert!(
        first_warns[0]
            .error_chain
            .iter()
            .any(|c| c.contains("injected failure")),
        "{first_warns:?}"
    );

    let repeat = capture_logs(|| h.app.refresh_menu_history());
    assert_eq!(
        repeat
            .iter()
            .filter(|e| {
                e.level == Level::WARN && e.message.contains("the game history could not be read")
            })
            .count(),
        0,
        "{repeat:?}"
    );

    h.storage.borrow_mut().failing = false;
    let recovered = capture_logs(|| h.app.refresh_menu_history());
    assert_eq!(
        recovered
            .iter()
            .filter(|e| {
                e.level == Level::WARN && e.message.contains("the game history could not be read")
            })
            .count(),
        0,
        "{recovered:?}"
    );

    h.storage.borrow_mut().failing = true;
    let after_success = capture_logs(|| h.app.refresh_menu_history());
    assert_eq!(
        after_success
            .iter()
            .filter(|e| {
                e.level == Level::WARN && e.message.contains("the game history could not be read")
            })
            .count(),
        1,
        "{after_success:?}"
    );
}
