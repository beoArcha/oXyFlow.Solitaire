//! `cargo xtask-art site-pages`: writes the generated player-site pages for every offered
//! language and keeps their entries in `SUMMARY.md`.

mod controls;
mod markdown;
mod summary;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use oxysol_tui::i18n::{self, Locale};

use crate::error::XtaskError;

pub const SITE_SRC: &str = "docs/site/src";
const SUMMARY_FILE: &str = "SUMMARY.md";
const CONTROLS_PAGE: &str = "controls.md";
const CONTROLS_TITLE_KEY: &str = "rules.section.controls";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub target: String,
    pub content: String,
}

struct RenderedLocale {
    locale: Locale,
    folder: String,
    target: String,
    title: String,
    body: String,
}

struct LocaleGuard(Locale);

impl Drop for LocaleGuard {
    fn drop(&mut self) {
        i18n::set_locale(self.0);
    }
}

pub fn run(root: &Path) -> Result<(), XtaskError> {
    let src = root.join(SITE_SRC);
    for file in render(&src)? {
        write_file(&src.join(&file.target), &file.content)?;
    }
    Ok(())
}

fn write_file(path: &Path, content: &str) -> Result<(), XtaskError> {
    if let Ok(existing) = fs::read(path)
        && existing == content.as_bytes()
    {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| io_error(parent, source))?;
    }
    fs::write(path, content).map_err(|source| io_error(path, source))?;
    println!("wrote {}", path.display());
    Ok(())
}

fn render(src: &Path) -> Result<Vec<GeneratedFile>, XtaskError> {
    let summary_path = src.join(SUMMARY_FILE);
    let existing_summary =
        fs::read_to_string(&summary_path).map_err(|source| io_error(&summary_path, source))?;
    let _guard = LocaleGuard(i18n::locale());
    let offered = Locale::offered();
    let folders: Vec<(Locale, String)> = offered
        .iter()
        .map(|locale| (*locale, site_folder(src, *locale)))
        .collect();
    let targets: Vec<(Locale, String)> = folders
        .iter()
        .map(|(locale, folder)| (*locale, page_target(*locale, folder)))
        .collect();
    let mut pages = Vec::with_capacity(folders.len());
    for (locale, folder) in &folders {
        i18n::set_locale(*locale);
        let target = page_target(*locale, folder);
        let switcher = markdown::language_line(&target, &targets);
        let title = i18n::t(CONTROLS_TITLE_KEY).into_owned();
        let rows = oxysol_tui::widgets::overlay::site_key_rows();
        let body = controls::body(&switcher, &title, &rows);
        pages.push(RenderedLocale {
            locale: *locale,
            folder: folder.clone(),
            target,
            title,
            body,
        });
    }
    let languages: Vec<summary::Language> = pages
        .iter()
        .map(|page| summary::Language {
            name: page.locale.own_name().to_owned(),
            features: features_target(page.locale, &page.folder),
            pages: vec![summary::Page {
                title: page.title.clone(),
                target: page.target.clone(),
            }],
        })
        .collect();
    let mut files: Vec<GeneratedFile> = pages
        .into_iter()
        .map(|page| GeneratedFile {
            target: page.target,
            content: page.body,
        })
        .collect();
    files.push(GeneratedFile {
        target: SUMMARY_FILE.to_owned(),
        content: summary::update(&existing_summary, &languages),
    });
    Ok(files)
}

fn site_folder(src: &Path, locale: Locale) -> String {
    let full = locale.id().to_ascii_lowercase();
    if src.join(&full).is_dir() {
        return full;
    }
    locale
        .id()
        .split('-')
        .next()
        .unwrap_or(locale.id())
        .to_ascii_lowercase()
}

fn page_target(locale: Locale, folder: &str) -> String {
    if locale == Locale::EnUs {
        CONTROLS_PAGE.to_owned()
    } else {
        format!("{folder}/{CONTROLS_PAGE}")
    }
}

fn features_target(locale: Locale, folder: &str) -> String {
    if locale == Locale::EnUs {
        "features.md".to_owned()
    } else {
        format!("{folder}/features.md")
    }
}

fn io_error(path: &Path, source: std::io::Error) -> XtaskError {
    XtaskError::Io {
        path: PathBuf::from(path),
        source,
    }
}
