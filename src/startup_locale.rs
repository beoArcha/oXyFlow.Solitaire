//! The language of the first messages: the saved language of the game, else the language of the
//! system, else `LC_ALL`, `LC_MESSAGES` and `LANG` in that order, else English.

use std::path::Path;

use oxysol::paths::AppPaths;
use oxysol_tui::i18n::Locale;

/// The language for the help, the version and the startup errors of this run.
pub fn startup_locale() -> Locale {
    let system = system_language_tag();
    let env = environment_tags();
    let env_refs = [env[0].as_deref(), env[1].as_deref(), env[2].as_deref()];
    pick_startup_locale(saved_locale(), system.as_deref(), &env_refs)
}

/// A source naming no known language is skipped; a saved language the game cannot fully offer
/// falls back to the source locale, as the game itself does.
fn pick_startup_locale(
    saved: Option<Locale>,
    system: Option<&str>,
    env: &[Option<&str>; 3],
) -> Locale {
    if let Some(saved) = saved {
        return saved.or_source();
    }
    for tag in std::iter::once(system).chain(env.iter().copied()).flatten() {
        if let Some(locale) = Locale::from_language_tag(tag) {
            return locale.or_source();
        }
    }
    Locale::EnUs
}

fn environment_tags() -> [Option<String>; 3] {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
}

fn saved_locale() -> Option<Locale> {
    AppPaths::detect()
        .ok()
        .and_then(|paths| saved_locale_at(&paths.database_file()))
}

fn saved_locale_at(file: &Path) -> Option<Locale> {
    oxysol::storage::saved_locale_id(file).and_then(|id| Locale::from_id(&id))
}

/// The Windows limit for a locale name, including the null terminator.
#[cfg(windows)]
const LOCALE_NAME_MAX_LENGTH: usize = 85;

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "the locale calls have no safe wrapper in std and the crate avoids windows-sys"
)]
fn system_language_tag() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(locale: u32, name: *mut u16, count: i32, flags: u32) -> i32;
    }
    // SAFETY: `buffer` holds LOCALE_NAME_MAX_LENGTH wchars, the API writes at most that many including the null, and `written` counts them.
    unsafe {
        let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
        let written = LCIDToLocaleName(
            u32::from(GetUserDefaultUILanguage()),
            buffer.as_mut_ptr(),
            i32::try_from(LOCALE_NAME_MAX_LENGTH).unwrap_or(0),
            0,
        );
        if written <= 1 {
            return None;
        }
        let name = String::from_utf16_lossy(&buffer[..usize::try_from(written - 1).ok()?]);
        (!name.is_empty()).then_some(name)
    }
}

#[cfg(not(windows))]
fn system_language_tag() -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
