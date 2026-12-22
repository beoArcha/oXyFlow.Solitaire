//! Mapping JSON protocol fields (game names, colors, locales, themes, keys, mouse) to TUI types.

use oxysol_core::Variant;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::{ColorMode, GlyphMode, Settings};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{AudioStatus, HeadlessConfig, Input};

use super::ProtocolError;
use super::offered::{MENU, game_names, locale_names, theme_names};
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
        unicode: !args.ascii,
        remote: false,
    };
    let mut settings = Settings::for_caps(&caps);
    settings.locale = locale;
    settings.theme = theme;
    settings.color_mode = color_mode;
    settings.glyph_mode = if args.ascii {
        GlyphMode::Ascii
    } else {
        GlyphMode::Unicode
    };
    settings.game_options = rule_options;
    settings.undo_allowed = args.undo;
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

fn parse_locale(lang: &str) -> Result<Locale, ProtocolError> {
    if let Some(exact) = Locale::offered()
        .into_iter()
        .find(|locale| locale.id().eq_ignore_ascii_case(lang))
    {
        return Ok(exact);
    }
    Locale::from_language_tag(lang)
        .filter(|locale| locale.is_complete())
        .ok_or_else(|| ProtocolError::InvalidLocale {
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

fn parse_function_key(lower: &str) -> Option<KeyCode> {
    let num = lower.strip_prefix('f')?.parse::<u8>().ok()?;
    (1..=12).contains(&num).then_some(KeyCode::F(num))
}

/// Converts a mouse command into the sequence of [`Input`] events sent to `Headless`.
pub fn parse_mouse_inputs(
    action: &str,
    x: u16,
    y: u16,
    modifier_names: &[String],
) -> Result<Vec<Input>, ProtocolError> {
    let modifiers = parse_modifiers(modifier_names)?;
    let event = |kind| {
        Input::Mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers,
        })
    };
    let inputs = match action.trim().to_ascii_lowercase().as_str() {
        "move" => vec![event(MouseEventKind::Moved)],
        "down" => vec![event(MouseEventKind::Down(MouseButton::Left))],
        "up" => vec![event(MouseEventKind::Up(MouseButton::Left))],
        "click" => vec![
            event(MouseEventKind::Down(MouseButton::Left)),
            event(MouseEventKind::Up(MouseButton::Left)),
        ],
        "double_click" => vec![
            event(MouseEventKind::Down(MouseButton::Left)),
            event(MouseEventKind::Up(MouseButton::Left)),
            event(MouseEventKind::Down(MouseButton::Left)),
            event(MouseEventKind::Up(MouseButton::Left)),
        ],
        "right_click" => vec![
            event(MouseEventKind::Down(MouseButton::Right)),
            event(MouseEventKind::Up(MouseButton::Right)),
        ],
        _ => return Err(ProtocolError::InvalidMouseAction(action.to_owned())),
    };
    Ok(inputs)
}
