//! Stepping a setting one option forward or back.

use super::options::{
    AURA_COLOURS, AURA_SIZES, AURA_STYLES, CARD_BACKS, COLOR_MODES, EXPORT_FORMATS, EXPORT_VIEWS,
    FULL_SCREEN_MODES, Field, GLYPH_MODES, MOUSE_POINTERS, Step, WINDOW_SIZES, back_styles,
    front_styles, theme_options,
};
use crate::audio::StyleInfo;
use crate::console::FontFacts;
use crate::game_ui::option_ui::stepped;
use crate::i18n::Locale;
use crate::settings::{
    CardFaceTint, CardSizeSetting, CarryNavigation, ColorVision, InterfaceSize, ProcessPriority,
    Settings, TableColour, TableFeel, TerminalKind, WrongDrop,
};

pub(super) fn cycle<T: Copy + PartialEq>(options: &[T], current: T, step: Step) -> T {
    let Some(position) = options.iter().position(|option| *option == current) else {
        return options.first().copied().unwrap_or(current);
    };
    let len = options.len();
    let index = match step {
        Step::Next => (position + 1) % len,
        Step::Previous => (position + len - 1) % len,
    };
    options.get(index).copied().unwrap_or(current)
}

pub(super) fn cycle_str(options: &[&str], current: &str, step: Step) -> String {
    cycle(options, current, step).to_owned()
}

/// The settings after one step on `field`. Everything else stays as it was.
#[cfg(test)]
pub fn changed(
    field: Field,
    settings: &Settings,
    step: Step,
    sound_styles: &[StyleInfo],
) -> Settings {
    changed_for_facts(
        field,
        settings,
        step,
        sound_styles,
        FontFacts::default(),
        false,
    )
}

/// The settings after one step on `field` with a loaded custom theme available.
#[cfg(test)]
pub fn changed_with_custom(
    field: Field,
    settings: &Settings,
    step: Step,
    sound_styles: &[StyleInfo],
) -> Settings {
    changed_for_facts(
        field,
        settings,
        step,
        sound_styles,
        FontFacts::default(),
        true,
    )
}

/// The settings after one step on `field`, taking terminal/console `facts` and whether a custom
/// theme is loaded into account.
pub fn changed_for_facts(
    field: Field,
    settings: &Settings,
    step: Step,
    sound_styles: &[StyleInfo],
    facts: FontFacts,
    has_custom_theme: bool,
) -> Settings {
    let mut next = settings.clone();
    match field {
        Field::Aid(aid) => {
            return settings.with_aids(aid.stepped(&settings.aids(), step == Step::Next));
        }
        Field::Sound(sound) => return sound.changed(settings, step, sound_styles),
        Field::GameOption(option) => {
            next.game_options = stepped(option, settings.game_options, step == Step::Next);
        }
        Field::Font(font) => font.changed(&mut next, step),
        Field::Season(season) => return season.changed(settings, step),
        Field::Language => next.locale = cycle(&Locale::offered(), settings.locale, step),
        Field::LowVision => {
            let classic = facts.terminal == TerminalKind::ClassicConsole && facts.owns_window;
            return settings.with_low_vision(!settings.low_vision, classic);
        }
        Field::Theme => next.theme = cycle(theme_options(has_custom_theme), settings.theme, step),
        Field::ColorVision => {
            next.color_vision = cycle(&ColorVision::ALL, settings.color_vision, step);
        }
        Field::CardBack => next.card_back = cycle(&CARD_BACKS, settings.card_back, step),
        Field::CardFace => next.card_face = cycle(&CardFaceTint::ALL, settings.card_face, step),
        Field::FourColorDeck => next.four_color_deck = !settings.four_color_deck,
        Field::TableColour => {
            next.table_colour = cycle(&TableColour::ALL, settings.table_colour, step);
        }
        Field::TableFeel => next.table_feel = cycle(&TableFeel::ALL, settings.table_feel, step),
        Field::FrontStyle => {
            next.front_style = cycle_str(&front_styles(), &settings.front_style, step);
        }
        Field::BackStyle => {
            next.back_style = cycle_str(&back_styles(), &settings.back_style, step);
        }
        Field::Glyphs => next.glyph_mode = cycle(&GLYPH_MODES, settings.glyph_mode, step),
        Field::ConsoleFont => next.console_font = !settings.console_font,
        Field::Colors => next.color_mode = cycle(&COLOR_MODES, settings.color_mode, step),
        Field::CardSize => {
            next.card_size = cycle(&CardSizeSetting::ALL, settings.card_size, step);
        }
        Field::InterfaceSize => {
            next.interface_size = cycle(&InterfaceSize::ALL, settings.interface_size, step);
        }
        Field::MousePointer => {
            next.mouse_pointer = cycle(&MOUSE_POINTERS, settings.mouse_pointer, step);
        }
        Field::ReducedMotion => next.reduced_motion = !settings.reduced_motion,
        Field::AuraColour => {
            next.aura_colour = cycle(&AURA_COLOURS, settings.aura_colour, step);
        }
        Field::AuraStyle => next.aura_style = cycle(&AURA_STYLES, settings.aura_style, step),
        Field::AuraSize => next.aura_size = cycle(&AURA_SIZES, settings.aura_size, step),
        Field::WinnableOnly => next.winnable_only = !settings.winnable_only,
        Field::WrongDrop => next.wrong_drop = cycle(&WrongDrop::ALL, settings.wrong_drop, step),
        Field::CarryNavigation => {
            next.carry_navigation = cycle(&CarryNavigation::ALL, settings.carry_navigation, step);
        }
        Field::ExportView => {
            next.export_view = cycle(&EXPORT_VIEWS, settings.export_view, step);
        }
        Field::ExportFormat => {
            next.export_format = cycle(&EXPORT_FORMATS, settings.export_format, step);
        }
        Field::Priority => {
            next.process_priority = cycle(&ProcessPriority::ALL, settings.process_priority, step);
        }
        Field::FullScreen => {
            next.full_screen = cycle(&FULL_SCREEN_MODES, settings.full_screen, step);
        }
        Field::WindowSize => {
            next.window_size = cycle(&WINDOW_SIZES, settings.window_size, step);
        }
        Field::ResetAll | Field::ClearHistory => {}
    }
    next
}
