//! `cargo xtask-art site-pages`: writes the generated player-site pages for every offered
//! language and keeps their entries in `SUMMARY.md`.

mod controls;
mod markdown;
mod rules;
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
const RULES_PAGE: &str = "rules.md";
const RULES_LIST_TITLE_KEY: &str = "help.tab.rules";
const OPTIONS_TITLE_KEY: &str = "rules.section.options";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub target: String,
    pub content: String,
}

struct RenderedPage {
    target: String,
    title: String,
    body: String,
}

struct RenderedLocale {
    locale: Locale,
    folder: String,
    controls: RenderedPage,
    rules: RenderedPage,
    families: Vec<RenderedPage>,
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
    let folders = offered_folders(src);
    let controls_targets = targets(&folders, CONTROLS_PAGE);
    let rules_targets = targets(&folders, RULES_PAGE);
    let rendered: Vec<RenderedLocale> = folders
        .iter()
        .map(|(locale, folder)| {
            locale_pages(*locale, folder, &folders, &controls_targets, &rules_targets)
        })
        .collect();
    let languages = summary_languages(&rendered);
    let mut files = generated_files(rendered);
    files.push(GeneratedFile {
        target: SUMMARY_FILE.to_owned(),
        content: summary::update(&existing_summary, &languages),
    });
    Ok(files)
}

fn offered_folders(src: &Path) -> Vec<(Locale, String)> {
    Locale::offered()
        .into_iter()
        .map(|locale| (locale, site_folder(src, locale)))
        .collect()
}

fn locale_pages(
    locale: Locale,
    folder: &str,
    folders: &[(Locale, String)],
    controls_targets: &[(Locale, String)],
    rules_targets: &[(Locale, String)],
) -> RenderedLocale {
    i18n::set_locale(locale);
    let controls = controls_page(locale, folder, controls_targets);
    let (rules, families) = rules_pages(locale, folder, folders, rules_targets);
    RenderedLocale {
        locale,
        folder: folder.to_owned(),
        controls,
        rules,
        families,
    }
}

fn controls_page(locale: Locale, folder: &str, targets: &[(Locale, String)]) -> RenderedPage {
    let target = target_for(locale, folder, CONTROLS_PAGE);
    let title = i18n::t(CONTROLS_TITLE_KEY).into_owned();
    let rows = oxysol_tui::widgets::overlay::site_key_rows();
    let body = controls::body(&markdown::language_line(&target, targets), &title, &rows);
    RenderedPage {
        target,
        title,
        body,
    }
}

fn rules_pages(
    locale: Locale,
    folder: &str,
    folders: &[(Locale, String)],
    targets: &[(Locale, String)],
) -> (RenderedPage, Vec<RenderedPage>) {
    let target = target_for(locale, folder, RULES_PAGE);
    let title = i18n::t(RULES_LIST_TITLE_KEY).into_owned();
    let pages = oxysol_tui::widgets::overlay::site_rule_pages();
    let body = rules::list_body(&markdown::language_line(&target, targets), &title, &pages);
    let options_heading = i18n::t(OPTIONS_TITLE_KEY).into_owned();
    let families = pages
        .iter()
        .map(|page| family_page(locale, folder, page, folders, &options_heading))
        .collect();
    (
        RenderedPage {
            target,
            title,
            body,
        },
        families,
    )
}

fn family_page(
    locale: Locale,
    folder: &str,
    page: &oxysol_tui::widgets::overlay::SiteRulePage,
    folders: &[(Locale, String)],
    options_heading: &str,
) -> RenderedPage {
    let relative = format!("rules/{}.md", page.key);
    let target = target_for(locale, folder, &relative);
    let family_targets = targets(folders, &relative);
    let body = rules::family_body(
        &markdown::language_line(&target, &family_targets),
        page,
        options_heading,
    );
    RenderedPage {
        target,
        title: page.title.clone(),
        body,
    }
}

fn summary_languages(rendered: &[RenderedLocale]) -> Vec<summary::Language> {
    rendered.iter().map(summary_language).collect()
}

fn summary_language(item: &RenderedLocale) -> summary::Language {
    summary::Language {
        name: item.locale.own_name().to_owned(),
        features: features_target(item.locale, &item.folder),
        pages: vec![
            summary_page(&item.controls, Vec::new()),
            summary_page(
                &item.rules,
                item.families
                    .iter()
                    .map(|page| summary_page(page, Vec::new()))
                    .collect(),
            ),
        ],
    }
}

fn summary_page(page: &RenderedPage, children: Vec<summary::Page>) -> summary::Page {
    summary::Page {
        title: page.title.clone(),
        target: page.target.clone(),
        children,
    }
}

fn generated_files(rendered: Vec<RenderedLocale>) -> Vec<GeneratedFile> {
    let mut files = Vec::new();
    for item in rendered {
        files.push(generated_file(item.controls));
        files.push(generated_file(item.rules));
        files.extend(item.families.into_iter().map(generated_file));
    }
    files
}

fn generated_file(page: RenderedPage) -> GeneratedFile {
    GeneratedFile {
        target: page.target,
        content: page.body,
    }
}

fn targets(folders: &[(Locale, String)], relative: &str) -> Vec<(Locale, String)> {
    folders
        .iter()
        .map(|(locale, folder)| (*locale, target_for(*locale, folder, relative)))
        .collect()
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

fn target_for(locale: Locale, folder: &str, relative: &str) -> String {
    if locale == Locale::EnUs {
        relative.to_owned()
    } else {
        format!("{folder}/{relative}")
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
