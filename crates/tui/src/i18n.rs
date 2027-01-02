//! Localization: TOML area files embedded at build time, flat string keys, fallback per key to
//! `en-US` and then to the key itself.
//!
//! A key is `<area>.<path>`: the area is the file name (`common.toml`), the path follows the TOML
//! tables, so `[menu] new_game = "…"` in `common.toml` is `common.menu.new_game`.

use std::borrow::Cow;
use std::cell::Cell;
use std::sync::OnceLock;

#[cfg(any(test, feature = "dev"))]
pub mod diff;
pub(crate) mod flags;
mod locale;
pub(crate) mod plural;

pub use locale::Locale;

use plural::PluralCategory;

mod catalog {
    use std::collections::HashMap;
    use thiserror::Error;

    /// A locale file that cannot be turned into a catalog. Embedded files are checked by tests, so
    /// this only occurs through a broken build.
    #[derive(Debug, Error)]
    pub enum I18nError {
        #[error("locale file {area}.toml is not valid TOML")]
        Parse {
            area: String,
            #[source]
            source: toml::de::Error,
        },
        #[error("locale key {key} is not a string")]
        NotAString { key: String },
    }

    /// The flat key to text map of one locale.
    pub type Catalog = HashMap<String, String>;

    fn flatten(prefix: &str, table: &toml::Table, out: &mut Catalog) -> Result<(), I18nError> {
        for (name, value) in table {
            let key = format!("{prefix}.{name}");
            match value {
                toml::Value::String(text) => {
                    out.insert(key, text.clone());
                }
                toml::Value::Table(inner) => flatten(&key, inner, out)?,
                _ => return Err(I18nError::NotAString { key }),
            }
        }
        Ok(())
    }

    /// Builds a catalog from `(area, TOML text)` pairs.
    pub fn parse_catalog<'a>(
        areas: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Catalog, I18nError> {
        let mut catalog = Catalog::new();
        for (area, text) in areas {
            let table = toml::from_str::<toml::Table>(text).map_err(|source| I18nError::Parse {
                area: area.to_owned(),
                source,
            })?;
            flatten(area, &table, &mut catalog)?;
        }
        Ok(catalog)
    }
}

#[cfg(not(feature = "dev"))]
pub(crate) use catalog::{Catalog, I18nError, parse_catalog};
#[cfg(feature = "dev")]
pub use catalog::{Catalog, I18nError, parse_catalog};

/// The placeholders that name a key, each read from the matching `help.key.<name>` text.
const KEY_PLACEHOLDERS: [&str; 15] = [
    "up",
    "down",
    "left",
    "right",
    "space",
    "enter",
    "esc",
    "tab",
    "shift",
    "ctrl",
    "page_up",
    "page_down",
    "home",
    "end",
    "backspace",
];

pub(crate) fn load_catalog(locale: Locale) -> Result<Catalog, I18nError> {
    parse_catalog(locale.sources().areas.iter().copied())
}

fn catalog(locale: Locale) -> &'static Catalog {
    static CATALOGS: [OnceLock<Catalog>; Locale::ALL.len()] =
        [const { OnceLock::new() }; Locale::ALL.len()];
    CATALOGS[locale.index()].get_or_init(|| match load_catalog(locale) {
        Ok(catalog) => catalog,
        Err(error) => {
            tracing::error!(
                locale = locale.id(),
                error = &error as &dyn std::error::Error,
                "embedded locale is broken"
            );
            Catalog::new()
        }
    })
}

thread_local! {
    static CURRENT: Cell<Locale> = const { Cell::new(Locale::EnUs) };
    #[cfg(test)]
    static TEST_CATALOG: Cell<Option<&'static Catalog>> = const { Cell::new(None) };
}

#[cfg(test)]
fn active_catalog() -> &'static Catalog {
    TEST_CATALOG
        .with(Cell::get)
        .unwrap_or_else(|| catalog(locale()))
}

#[cfg(not(test))]
fn active_catalog() -> &'static Catalog {
    catalog(locale())
}

/// Installs `override_catalog` as the active catalog on this thread until the guard drops.
#[cfg(test)]
pub(crate) struct TestCatalogGuard {
    previous: Option<&'static Catalog>,
}

#[cfg(test)]
impl TestCatalogGuard {
    pub(crate) fn install(override_catalog: &'static Catalog) -> Self {
        let previous = TEST_CATALOG.with(|cell| cell.replace(Some(override_catalog)));
        Self { previous }
    }
}

#[cfg(test)]
impl Drop for TestCatalogGuard {
    fn drop(&mut self) {
        TEST_CATALOG.with(|cell| cell.set(self.previous));
    }
}

/// Selects the language used by [`t`], [`tf`] and the internal plural and key helpers on this
/// thread. The TUI is single-threaded.
pub fn set_locale(locale: Locale) {
    CURRENT.with(|current| current.set(locale));
}

/// The language selected on this thread.
pub fn locale() -> Locale {
    CURRENT.with(Cell::get)
}

fn lookup<'a>(own: &'a Catalog, source: &'a Catalog, key: &str) -> Option<&'a str> {
    own.get(key).or_else(|| source.get(key)).map(String::as_str)
}

fn plural_lookup<'a>(
    own: &'a Catalog,
    source: &'a Catalog,
    key: &str,
    form: PluralCategory,
) -> Option<&'a str> {
    lookup(own, source, &format!("{key}_{}", form.suffix())).or_else(|| {
        lookup(
            own,
            source,
            &format!("{key}_{}", PluralCategory::Other.suffix()),
        )
    })
}

fn substitute(mut text: String, params: &[(&str, &str)]) -> String {
    for (name, value) in params {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

fn counted(
    own: &Catalog,
    source: &Catalog,
    key: &str,
    form: PluralCategory,
    params: &[(&str, &str)],
) -> String {
    let text = plural_lookup(own, source, key, form)
        .map_or_else(|| format!("{key}_{}", form.suffix()), str::to_owned);
    substitute(text, params)
}

/// The text for `key` in the current locale, else in `en-US`, else the key itself.
pub fn t(key: &str) -> Cow<'_, str> {
    match lookup(active_catalog(), catalog(Locale::EnUs), key) {
        Some(text) => Cow::Borrowed(text),
        None => Cow::Borrowed(key),
    }
}

/// The text for `key` in `locale`, else in `en-US`, else the key itself.
#[cfg(feature = "dev")]
pub fn t_in(locale: Locale, key: &str) -> Cow<'_, str> {
    match lookup(catalog(locale), catalog(Locale::EnUs), key) {
        Some(text) => Cow::Borrowed(text),
        None => Cow::Borrowed(key),
    }
}

/// Like [`t`], replacing every `{name}` with the matching value of `params`.
pub fn tf(key: &str, params: &[(&str, &str)]) -> String {
    substitute(t(key).into_owned(), params)
}

/// The text for `key` with its key-name placeholders (`{up}`, `{page_up}`, `{backspace}`, …)
/// replaced by the localized names of `help.key.*`. Other placeholders stay for the caller.
pub(crate) fn t_keys(key: &str) -> String {
    let mut text = t(key).into_owned();
    for name in KEY_PLACEHOLDERS {
        let placeholder = format!("{{{name}}}");
        if text.contains(&placeholder) {
            let value = t(&format!("help.key.{name}")).into_owned();
            text = text.replace(&placeholder, &value);
        }
    }
    text
}

/// The text counted by `count`: the plural form `<key>_<form>` the current locale's rule picks
/// (`board.announce.targets` gives `targets_one` or `targets_other` in English), with `{count}` and
/// every other `{name}` of `params` replaced. A form the locale lacks falls back to the `en-US`
/// text of the same form, then to the `_other` text of the locale, then of `en-US`.
pub(crate) fn tn(key: &str, count: usize, params: &[(&str, &str)]) -> String {
    let form = locale().plural_rule().category(count);
    let number = count.to_string();
    let mut all = vec![("count", number.as_str())];
    all.extend_from_slice(params);
    counted(active_catalog(), catalog(Locale::EnUs), key, form, &all)
}

/// The text folded for a case-insensitive search in `locale`. Turkish keeps its two dotted
/// and dotless letters apart: `I` folds to `ı` and `İ` to `i`, where the default Unicode
/// folding sends `I` to `i` and `İ` to `i` with a combining dot above.
pub(crate) fn fold_search(text: &str, locale: Locale) -> String {
    if locale != Locale::TrTr {
        return text.to_lowercase();
    }
    let mut folded = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            'I' => folded.push('ı'),
            'İ' => folded.push('i'),
            other => folded.extend(other.to_lowercase()),
        }
    }
    folded
}

#[cfg(test)]
mod fallback_tests;
#[cfg(test)]
mod tests;
