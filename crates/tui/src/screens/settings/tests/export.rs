use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::export::{ExportFormat, ExportView};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::Settings;

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_export_rows_step_by_key_and_click() {
    let mut h = open_settings();
    h.resize(130, 40);
    switch_to_tab(&mut h, Tab::System);
    let view_label = t("settings.row.export_view").into_owned();
    let format_label = t("settings.row.export_format").into_owned();
    assert!(bare(&line_of(&mut h, &view_label)).ends_with(&*t("settings.export_view.player")));
    assert!(bare(&line_of(&mut h, &format_label)).ends_with(&*t("settings.export_format.json")));

    focus_in_tab(&mut h, Tab::System, Field::ExportView);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().export_view, ExportView::Full);
    assert!(bare(&line_of(&mut h, &view_label)).ends_with(&*t("settings.export_view.full")));
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.export_view),
        Some(ExportView::Full),
        "saved at once, without a preview"
    );
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().export_view, ExportView::Player);

    focus_in_tab(&mut h, Tab::System, Field::ExportFormat);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().export_format, ExportFormat::Toml);
    assert!(bare(&line_of(&mut h, &format_label)).ends_with(&*t("settings.export_format.toml")));
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.export_format),
        Some(ExportFormat::Toml)
    );

    let (column, row) = h.find(&format_label).expect("the format row is drawn");
    h.click(column + 1, row);
    assert_eq!(
        h.app.settings().export_format,
        ExportFormat::Toml,
        "a click on the name only focuses"
    );
    let line = h.lines_without_pane()[usize::from(row)].clone();
    let value_col = u16::try_from(
        line[..line
            .rfind(&*t("settings.export_format.toml"))
            .expect("value")]
            .chars()
            .count(),
    )
    .expect("col fits u16");
    h.click(value_col, row);
    assert_eq!(
        h.app.settings().export_format,
        ExportFormat::Json,
        "a click on the value steps it forward"
    );
}

#[test]
fn the_export_rows_are_explained_in_every_locale_at_100_by_30() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::offered() {
        let settings = Settings {
            locale,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        for (field, key) in [
            (Field::ExportView, "settings.desc.export_view"),
            (Field::ExportFormat, "settings.desc.export_format"),
        ] {
            focus_in_tab(&mut h, Tab::System, field);
            let description = normalized(&t(key));
            assert!(
                normalized(&h.text()).contains(&description),
                "{locale:?} {field:?} at 100x30: {}",
                h.text()
            );
        }
    }
    set_locale(Locale::EnUs);
}
