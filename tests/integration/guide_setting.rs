//! The `guide_panel` setting through a real `SqliteStorage`: it round-trips, and a settings row
//! written before the field existed loads with the default (the panel on).

use oxysol_tui::{Settings, Storage};

use super::support::home::TempHome;

#[test]
fn the_guide_setting_survives_a_save_and_a_load() {
    let home = TempHome::new();
    let mut storage = home.open();
    let settings = Settings {
        guide_panel: false,
        ..Settings::default()
    };
    assert!(storage.save_settings(&settings).is_ok());
    drop(storage);
    let storage = home.open();
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if !s.guide_panel && *s == settings));
}

#[test]
fn settings_saved_before_the_guide_existed_load_with_the_panel_on() {
    let home = TempHome::new();
    drop(home.open());
    {
        let conn = home.connect();
        let written = conn.execute(
            "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
            ["{\"theme\":\"light\",\"volume\":30}"],
        );
        assert!(written.is_ok());
    }
    let storage = home.open();
    assert!(matches!(
        storage.load_settings(),
        Ok(Some(ref s)) if s.guide_panel && s.audio.master == 30
    ));
}
