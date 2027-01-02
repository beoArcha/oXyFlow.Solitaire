//! Mapping JSON protocol fields (game names, colors, locales, themes, keys) to TUI types.

use oxysol_core::Variant;
use oxysol_tui::Date;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::{ColorMode, Settings};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{AudioStatus, CelebrationId, HeadlessConfig};

use super::ProtocolError;
use super::offered::{MENU, game_names, locale_names, theme_names, win_ids};
use super::options::{menu_options, options_of};
use super::protocol::StartArgs;

/// What a `start` command opens: the main menu or a specific dealt variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartTarget {
    Menu,
    Game(Variant),
}

/// Builds a [`HeadlessConfig`] and [`StartTarget`] from `start` arguments. A missing `cols` or
/// `rows` takes the matching value of `default_size`.
pub fn build_start_config(
    args: &StartArgs,
    default_seed: Option<u64>,
    default_size: (u16, u16),
) -> Result<(HeadlessConfig, StartTarget), ProtocolError> {
    let cols = args.cols.unwrap_or(default_size.0);
    let rows = args.rows.unwrap_or(default_size.1);
    if cols == 0 || rows == 0 {
        return Err(ProtocolError::InvalidDimensions { cols, rows });
    }
    let start_date = args.date.as_deref().map(parse_date).transpose()?;
    let target = parse_game(args.game.as_deref())?;
    let (color_depth, color_mode) = parse_colors(&args.colors)?;
    let locale = parse_locale(&args.lang)?;
    let theme = parse_theme(&args.theme)?;
    let game_name = game_name(&target, args.game.as_deref());
    let rule_options = match target {
        StartTarget::Game(variant) => options_of(variant, &game_name, args.options.as_ref())?,
        StartTarget::Menu => menu_options(args.options.as_ref())?,
    };
    let caps = TerminalCaps {
        color: color_depth,
        unicode: true,
        remote: false,
    };
    let mut settings = Settings::for_caps(&caps);
    settings.locale = locale;
    settings.theme = theme;
    settings.color_mode = color_mode;
    settings.game_options = rule_options;
    settings.undo_allowed = args.undo;
    settings.reduced_motion = args.reduced_motion;
    let (audio_status, pieces) = if args.sound {
        (AudioStatus::Ready, crate::audio::embedded_pieces()?)
    } else {
        (AudioStatus::NoDevice, Vec::new())
    };
    let dealt_seed = args.seed.or(default_seed);
    let seed_start = match (target, dealt_seed) {
        (StartTarget::Game(_), Some(seed)) => seed.wrapping_add(1),
        (_, Some(seed)) => seed,
        (_, None) => 1,
    };
    let config = HeadlessConfig {
        cols,
        rows,
        caps,
        settings: Some(settings),
        audio_status,
        pieces,
        seed_start,
        start_ascii: args.ascii,
        start_date,
        ..HeadlessConfig::default()
    };
    Ok((config, target))
}

/// The game as the option errors name it: the name the request gave, else the stable key of the
/// variant.
fn game_name(target: &StartTarget, requested: Option<&str>) -> String {
    let given = requested.map(str::trim).filter(|name| !name.is_empty());
    match (*target, given) {
        (StartTarget::Game(_), Some(name)) => name.to_owned(),
        (StartTarget::Game(variant), None) => variant.rules().key().to_owned(),
        (StartTarget::Menu, _) => MENU.to_owned(),
    }
}

/// Looks up a variant by slug across all defined variants (including hidden unfinished families),
/// so developer bridge runs can open a hidden board before players see it in the menu or CLI.
fn defined_from_slug(slug: &str) -> Option<Variant> {
    Variant::DEFINED.into_iter().find(|variant| {
        let rules = variant.rules();
        rules.key().eq_ignore_ascii_case(slug)
            || rules
                .facts()
                .aliases
                .iter()
                .any(|alias| alias.eq_ignore_ascii_case(slug))
    })
}

/// Parses a celebration id against [`CelebrationId::ALL`].
pub fn parse_win(id: &str) -> Result<CelebrationId, ProtocolError> {
    let trimmed = id.trim();
    CelebrationId::from_id(trimmed).ok_or_else(|| ProtocolError::InvalidWin {
        name: id.to_owned(),
        valid: win_ids().join(", "),
    })
}

/// Parses a `game` name (`"menu"`, `None`, or any variant slug).
pub fn parse_game(game: Option<&str>) -> Result<StartTarget, ProtocolError> {
    let Some(raw) = game else {
        return Ok(StartTarget::Menu);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(MENU) {
        return Ok(StartTarget::Menu);
    }
    Variant::from_slug(trimmed)
        .or_else(|| defined_from_slug(trimmed))
        .map(StartTarget::Game)
        .ok_or_else(|| ProtocolError::InvalidGame {
            name: raw.to_owned(),
            valid: game_names().join(", "),
        })
}

fn parse_colors(colors: &str) -> Result<(ColorDepth, ColorMode), ProtocolError> {
    match colors.trim().to_ascii_lowercase().as_str() {
        "16" | "ansi16" => Ok((ColorDepth::Ansi16, ColorMode::Ansi16)),
        "256" | "ansi256" => Ok((ColorDepth::Ansi256, ColorMode::Ansi256)),
        "truecolor" | "true_color" => Ok((ColorDepth::TrueColor, ColorMode::TrueColor)),
        "auto" => Ok((ColorDepth::TrueColor, ColorMode::Auto)),
        _ => Err(ProtocolError::InvalidColors(colors.to_owned())),
    }
}

fn parse_date(text: &str) -> Result<Date, ProtocolError> {
    Date::parse(text).ok_or_else(|| ProtocolError::InvalidDate(text.to_owned()))
}

fn parse_locale(lang: &str) -> Result<Locale, ProtocolError> {
    crate::cli::parse_language(lang).ok_or_else(|| ProtocolError::InvalidLocale {
        name: lang.to_owned(),
        valid: locale_names().join(", "),
    })
}

fn parse_theme(theme: &str) -> Result<ThemeId, ProtocolError> {
    let normalized = theme.trim().to_ascii_lowercase();
    if normalized == "highcontrast" {
        return Ok(ThemeId::HighContrast);
    }
    let names = theme_names()?;
    if let Some((id, _)) = ThemeId::ALL
        .iter()
        .zip(&names)
        .find(|(_, name)| **name == normalized)
    {
        return Ok(*id);
    }
    Err(ProtocolError::InvalidTheme {
        name: theme.to_owned(),
        valid: names.join(", "),
    })
}

/// Parses modifier strings (`"shift"`, `"ctrl"`, `"alt"`).
pub fn parse_modifiers(names: &[String]) -> Result<KeyModifiers, ProtocolError> {
    let mut mods = KeyModifiers::NONE;
    for name in names {
        match name.trim().to_ascii_lowercase().as_str() {
            "shift" => mods |= KeyModifiers::SHIFT,
            "ctrl" | "control" => mods |= KeyModifiers::CONTROL,
            "alt" => mods |= KeyModifiers::ALT,
            _ => return Err(ProtocolError::InvalidModifier(name.clone())),
        }
    }
    Ok(mods)
}

/// Maps a key name and modifier list to a crossterm [`KeyEvent`]. An upper-case letter without
/// modifiers gets Shift, as a terminal reports it.
pub fn parse_key_event(key: &str, modifier_names: &[String]) -> Result<KeyEvent, ProtocolError> {
    let mut modifiers = parse_modifiers(modifier_names)?;
    let code = parse_key_code(key, modifiers)?;
    if modifiers.is_empty() && matches!(code, KeyCode::Char(c) if c.is_uppercase()) {
        modifiers = KeyModifiers::SHIFT;
    }
    Ok(KeyEvent::new(code, modifiers))
}

fn parse_key_code(key: &str, modifiers: KeyModifiers) -> Result<KeyCode, ProtocolError> {
    if let Some(ch) = single_char(key) {
        let adjusted = if modifiers.contains(KeyModifiers::SHIFT) && ch.is_ascii_lowercase() {
            ch.to_ascii_uppercase()
        } else {
            ch
        };
        return Ok(KeyCode::Char(adjusted));
    }
    match key.trim().to_ascii_lowercase().as_str() {
        "enter" | "return" => Ok(KeyCode::Enter),
        "esc" | "escape" => Ok(KeyCode::Esc),
        "tab" if modifiers.contains(KeyModifiers::SHIFT) => Ok(KeyCode::BackTab),
        "tab" => Ok(KeyCode::Tab),
        "backtab" => Ok(KeyCode::BackTab),
        "space" => Ok(KeyCode::Char(' ')),
        "backspace" => Ok(KeyCode::Backspace),
        "up" => Ok(KeyCode::Up),
        "down" => Ok(KeyCode::Down),
        "left" => Ok(KeyCode::Left),
        "right" => Ok(KeyCode::Right),
        "home" => Ok(KeyCode::Home),
        "end" => Ok(KeyCode::End),
        "pageup" | "page_up" | "pgup" => Ok(KeyCode::PageUp),
        "pagedown" | "page_down" | "pgdn" => Ok(KeyCode::PageDown),
        "delete" | "del" => Ok(KeyCode::Delete),
        "insert" | "ins" => Ok(KeyCode::Insert),
        other => parse_function_key(other).ok_or_else(|| ProtocolError::InvalidKey(key.to_owned())),
    }
}

fn single_char(key: &str) -> Option<char> {
    let mut chars = key.chars();
    let first = chars.next()?;
    chars.next().is_none().then_some(first)
}

/// Highest function key accepted by the `key` command (`F1`–`F12`).
const MAX_FUNCTION_KEY: u8 = 12;

fn parse_function_key(lower: &str) -> Option<KeyCode> {
    let num = lower.strip_prefix('f')?.parse::<u8>().ok()?;
    (1..=MAX_FUNCTION_KEY)
        .contains(&num)
        .then_some(KeyCode::F(num))
}
