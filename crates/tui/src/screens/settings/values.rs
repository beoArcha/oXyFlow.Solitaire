//! What a row of the settings screen shows and when it is unavailable.

pub use super::change::changed_for_facts;
#[cfg(test)]
pub use super::change::{changed, changed_with_custom};
use super::dependencies::blocking_switch;
use super::options::{Field, SeasonField, SoundField, Step};
use super::priority_row;
use super::season_columns::Columns;
use super::season_rows::{lead_picture_width, row_label};
use super::sound_rows::switch_text;
#[cfg(test)]
use super::tab_fields::CANONICAL_TABS;
#[cfg(test)]
use super::tabs::Tab;
use super::typed_value::{MAX_TYPED_CHARS, TypedValue};
use crate::audio::StyleInfo;
use crate::card_style::CardStyles;
use crate::console::{CardFontState, FontFacts};
use crate::export::{ExportFormat, ExportView};
use crate::game_ui::option_ui::value_text as option_value_text;
use crate::i18n::{t, tf};
use crate::settings::{
    ColorMode, FullScreen, GlyphMode, InterfaceSize, MousePointer, Settings, TerminalKind,
    VALUE_OFF_KEY, VALUE_ON_KEY,
};
use crate::text::{columns_of, width as text_width};
use crate::theme::ThemeId;
#[cfg(test)]
use crate::widgets::slider::TRACK_WIDTH;

/// The chosen interface size the running game's board was placed with, and the step its layout
/// resolved to at the current window size.
pub(crate) type BoardScale = (InterfaceSize, InterfaceSize);

pub(super) const fn theme_key(theme: ThemeId) -> &'static str {
    match theme {
        ThemeId::Dark => "settings.theme.dark",
        ThemeId::Light => "settings.theme.light",
        ThemeId::HighContrast => "settings.theme.high_contrast",
        ThemeId::Monokai => "settings.theme.monokai",
        ThemeId::Dracula => "settings.theme.dracula",
        ThemeId::Nord => "settings.theme.nord",
        ThemeId::Gruvbox => "settings.theme.gruvbox",
        ThemeId::SnowyHolidays => "settings.theme.snowy_holidays",
        ThemeId::FireworksEve => "settings.theme.fireworks_eve",
        ThemeId::TokyoNight => "settings.theme.tokyo_night",
        ThemeId::MiamiDay => "settings.theme.miami_day",
        ThemeId::RioByDay => "settings.theme.rio_by_day",
        ThemeId::VeniceByNight => "settings.theme.venice_by_night",
        ThemeId::RoseGarden => "settings.theme.rose_garden",
        ThemeId::ChocolateBox => "settings.theme.chocolate_box",
        ThemeId::Custom => "settings.theme.custom",
    }
}

const fn glyph_key(mode: GlyphMode) -> &'static str {
    match mode {
        GlyphMode::Font => "settings.glyph.font",
        GlyphMode::Unicode => "settings.glyph.unicode",
        GlyphMode::Ascii => "settings.glyph.ascii",
    }
}

const fn color_key(mode: ColorMode) -> &'static str {
    match mode {
        ColorMode::Auto => "settings.color.auto",
        ColorMode::Ansi16 => "settings.color.ansi16",
        ColorMode::Ansi256 => "settings.color.ansi256",
        ColorMode::TrueColor => "settings.color.true_color",
    }
}

const fn full_screen_key(mode: FullScreen) -> &'static str {
    match mode {
        FullScreen::Auto => "settings.full_screen.auto",
        FullScreen::On => VALUE_ON_KEY,
        FullScreen::Off => VALUE_OFF_KEY,
    }
}

const fn export_view_key(view: ExportView) -> &'static str {
    match view {
        ExportView::Player => "settings.export_view.player",
        ExportView::Full => "settings.export_view.full",
    }
}

const fn export_format_key(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Json => "settings.export_format.json",
        ExportFormat::Toml => "settings.export_format.toml",
    }
}

const fn mouse_pointer_key(pointer: MousePointer) -> &'static str {
    match pointer {
        MousePointer::System => "settings.mouse_pointer.system",
        MousePointer::Block => "settings.mouse_pointer.block",
    }
}

fn front_style_name(id: &str) -> String {
    CardStyles::embedded()
        .fronts()
        .iter()
        .find(|style| style.id == id)
        .map_or_else(|| id.to_owned(), |style| t(&style.name_key).into_owned())
}

pub(super) fn back_style_name(id: &str) -> String {
    CardStyles::embedded()
        .backs()
        .iter()
        .find(|style| style.id == id)
        .map_or_else(|| id.to_owned(), |style| t(&style.name_key).into_owned())
}

/// The widest label of `fields`, in terminal cells, counting the indent of the nested rows and any
/// season lead picture: the column the values of that tab start after.
pub(super) fn label_width(fields: &[Field]) -> usize {
    fields
        .iter()
        .map(|field| {
            text_width(&t(field.label_key())) + lead_picture_width(*field) + field.indent()
        })
        .max()
        .unwrap_or_default()
}

/// The value of a row as the player reads it.
#[cfg(test)]
pub fn value_text(field: Field, settings: &Settings, sound_styles: &[StyleInfo]) -> String {
    value_text_with(field, settings, sound_styles)
}

fn value_text_with(field: Field, settings: &Settings, sound_styles: &[StyleInfo]) -> String {
    match field {
        Field::Aid(aid) => aid.value_text(&settings.aids()),
        Field::Sound(sound) => sound.value_text(settings, sound_styles),
        Field::GameOption(option) => option_value_text(option, &settings.game_options),
        Field::Font(font) => font.value_text(settings),
        Field::Season(season) => season.value_text(settings),
        Field::Language => settings.locale.own_name().to_owned(),
        Field::LowVision => switch_text(settings.low_vision),
        Field::Theme => t(theme_key(settings.theme)).into_owned(),
        Field::ColorVision => t(settings.color_vision.label_key()).into_owned(),
        Field::CardBack => t(settings.card_back.label_key()).into_owned(),
        Field::CardFace => t(settings.card_face.label_key()).into_owned(),
        Field::FourColorDeck => switch_text(settings.four_color_deck),
        Field::TableColour => t(settings.table_colour.label_key()).into_owned(),
        Field::TableFeel => t(settings.table_feel.label_key()).into_owned(),
        Field::FrontStyle => front_style_name(&settings.front_style),
        Field::BackStyle => back_style_name(&settings.back_style),
        Field::Glyphs => t(glyph_key(settings.glyph_mode)).into_owned(),
        Field::ConsoleFont => switch_text(settings.console_font),
        Field::Colors => t(color_key(settings.color_mode)).into_owned(),
        Field::CardSize => t(settings.card_size.label_key()).into_owned(),
        Field::InterfaceSize => t(settings.interface_size.label_key()).into_owned(),
        Field::MousePointer => t(mouse_pointer_key(settings.mouse_pointer)).into_owned(),
        Field::ReducedMotion => switch_text(settings.reduced_motion),
        Field::AuraColour => t(settings.aura_colour.label_key()).into_owned(),
        Field::AuraStyle => t(settings.aura_style.label_key()).into_owned(),
        Field::AuraSize => t(settings.aura_size.label_key()).into_owned(),
        Field::WinnableOnly => switch_text(settings.winnable_only),
        Field::WrongDrop => t(settings.wrong_drop.label_key()).into_owned(),
        Field::CarryNavigation => t(settings.carry_navigation.label_key()).into_owned(),
        Field::ExportView => t(export_view_key(settings.export_view)).into_owned(),
        Field::ExportFormat => t(export_format_key(settings.export_format)).into_owned(),
        Field::Priority => t(settings.process_priority.label_key()).into_owned(),
        Field::FullScreen => t(full_screen_key(settings.full_screen)).into_owned(),
        Field::WindowSize => t(settings.window_size.label_key()).into_owned(),
        Field::ResetAll => t("settings.value.reset").into_owned(),
        Field::ClearHistory => t("settings.value.clear").into_owned(),
    }
}

/// The value of the interface size row: the chosen step, naming the smaller step the running
/// game's board uses instead when the chosen one does not fit its body.
fn interface_size_value(settings: &Settings, board_scale: Option<BoardScale>) -> String {
    let chosen = t(settings.interface_size.label_key());
    if let Some((at, used)) = board_scale
        && at == settings.interface_size
        && used < settings.interface_size
    {
        let used = t(used.label_key());
        return tf(
            "settings.value.using_step",
            &[("value", &chosen), ("used", &used)],
        );
    }
    chosen.into_owned()
}

/// The value of the console font row: the option, and why it does not work when it does not.
fn console_font_value(settings: &Settings, facts: FontFacts) -> String {
    if facts.card_font == CardFontState::Unavailable {
        return t("settings.value.unavailable").into_owned();
    }
    let option = switch_text(settings.console_font);
    match facts.card_font.note_key().filter(|_| settings.console_font) {
        Some(reason) => format!("{option} ({})", t(reason)),
        None => option,
    }
}

/// Whether a row cannot change now: a step on it does nothing. Such a row is drawn dimmed and
/// without arrows, and its value or description says why.
pub(super) fn is_unavailable(field: Field, audio_available: bool, facts: FontFacts) -> bool {
    match field {
        Field::Sound(sound) => sound.needs_output() && !audio_available,
        Field::ConsoleFont => facts.card_font == CardFontState::Unavailable,
        Field::WindowSize => facts.terminal != TerminalKind::ClassicConsole || !facts.owns_window,
        Field::Font(font) => font.is_unavailable(facts),
        Field::Aid(..)
        | Field::GameOption(..)
        | Field::Season(..)
        | Field::Language
        | Field::Colors
        | Field::FullScreen
        | Field::LowVision
        | Field::Theme
        | Field::ColorVision
        | Field::CardBack
        | Field::CardFace
        | Field::FourColorDeck
        | Field::TableColour
        | Field::TableFeel
        | Field::FrontStyle
        | Field::BackStyle
        | Field::Glyphs
        | Field::CardSize
        | Field::InterfaceSize
        | Field::MousePointer
        | Field::ReducedMotion
        | Field::AuraColour
        | Field::AuraStyle
        | Field::AuraSize
        | Field::Priority
        | Field::WinnableOnly
        | Field::WrongDrop
        | Field::CarryNavigation
        | Field::ExportView
        | Field::ExportFormat
        | Field::ResetAll
        | Field::ClearHistory => false,
    }
}

#[cfg(test)]
fn canonical_fields_of(field: Field) -> &'static [Field] {
    CANONICAL_TABS
        .iter()
        .find_map(|tab| tab.fields().contains(&field).then_some(tab.fields()))
        .unwrap_or(Tab::Gameplay.fields())
}

#[cfg(test)]
pub fn line(
    field: Field,
    settings: &Settings,
    audio_available: bool,
    sound_styles: &[StyleInfo],
    (columns, facts): (u16, FontFacts),
    arrows: Option<(&str, &str)>,
) -> String {
    line_for_draw(
        field,
        settings,
        audio_available,
        sound_styles,
        RowSpace {
            columns,
            facts,
            unicode: true,
            glyph_mode: GlyphMode::Unicode,
            track_width: TRACK_WIDTH,
        },
        canonical_fields_of(field),
        arrows,
        None,
        None,
    )
}

/// The fewest dots between the longest label of a tab and the value column.
pub(super) const MIN_LEADERS: usize = 2;
/// Columns a value gains between the focus arrows: `◄ value ►`.
pub(super) const ARROWS_FRAMING: u16 = 4;
/// Columns a blocked value gains: ` (value)`.
pub(super) const BLOCKED_FRAMING: u16 = 3;
/// Columns a plain value gains: two spaces before it.
pub(super) const PLAIN_FRAMING: u16 = 2;
/// Columns between a row's label and its dot leaders.
pub(super) const LABEL_LEADERS_GAP_COLUMNS: u16 = 1;
/// Columns between a row's label and its value.
pub(super) const LABEL_VALUE_GAP_COLUMNS: u16 = 1;

/// Dots between a label of `name_width` columns and the value column of a tab whose widest label
/// is `widest_label` columns, counting the row's `indent`.
pub(super) fn leaders_width(widest_label: usize, name_width: usize, indent: usize) -> usize {
    widest_label.saturating_sub(name_width + indent) + MIN_LEADERS
}

/// What a row is drawn in: the columns of the screen, the console, the glyphs and the length of a
/// slider track.
#[derive(Debug, Clone, Copy)]
pub(super) struct RowSpace {
    pub columns: u16,
    pub facts: FontFacts,
    pub unicode: bool,
    pub glyph_mode: GlyphMode,
    pub track_width: u16,
}

/// The text of a row: the label, leaders of dots up to the value column, then the value. Sound rows
/// say when sound is unavailable, and a side panel row says which columns it needs when the screen
/// of `columns` is too narrow. `arrows` are the glyphs (left, right) that frame the value of the
/// focused row; every other row keeps the two columns free, so the values line up, and an
/// unavailable row takes no arrows at all.
#[allow(
    clippy::too_many_arguments,
    reason = "renders one settings row with caller-owned glyph and typed-input context"
)]
pub(super) fn line_for_draw(
    field: Field,
    settings: &Settings,
    audio_available: bool,
    sound_styles: &[StyleInfo],
    space: RowSpace,
    fields: &[Field],
    arrows: Option<(&str, &str)>,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
) -> String {
    let facts = space.facts;
    let unavailable = is_unavailable(field, audio_available, facts);
    let value = value_for_draw(
        field,
        settings,
        audio_available,
        sound_styles,
        space,
        typed,
        board_scale,
    );
    let blocked = blocking_switch(field, settings, audio_available, facts).is_some();
    let framed = match arrows {
        _ if let Field::Season(SeasonField::One(season)) = field => {
            let value = Columns::of(fields).value(season, settings, arrows);
            format!("  {value}")
        }
        Some((left, right))
            if !blocked && !unavailable && !field.is_action() && !field.is_sound_row() =>
        {
            format!("{left} {value} {right}")
        }
        _ if blocked => format!(" ({value})"),
        _ => format!("  {value}"),
    };
    let name = row_label(field, space.glyph_mode);
    let indent = field.indent();
    let prefix = " ".repeat(indent);
    let leaders = ".".repeat(leaders_width(
        label_width(fields),
        text_width(&name),
        indent,
    ));
    let label = format!("{prefix}{name} {leaders}");
    tf(
        "settings.row.line",
        &[("label", label.as_str()), ("value", framed.as_str())],
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "renders one settings value with caller-owned glyph and typed-input context"
)]
fn value_for_draw(
    field: Field,
    settings: &Settings,
    audio_available: bool,
    sound_styles: &[StyleInfo],
    space: RowSpace,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
) -> String {
    let RowSpace {
        columns,
        facts,
        unicode,
        glyph_mode: _,
        track_width,
    } = space;
    let unavailable = is_unavailable(field, audio_available, facts);
    match field {
        Field::Sound(SoundField::Slider(slider)) => {
            let typed_text = typed
                .filter(|entry| entry.slider() == slider)
                .map(TypedValue::text);
            slider.row_value(settings, track_width, unicode, typed_text)
        }
        Field::Sound(sound) => sound.value_text(settings, sound_styles),
        Field::Aid(aid) => aid.value_for_size(&settings.aids(), columns, settings.interface_size),
        Field::Font(font) => font.value(settings, facts),
        Field::ConsoleFont => console_font_value(settings, facts),
        Field::Priority => priority_row::value(settings, facts),
        Field::InterfaceSize => interface_size_value(settings, board_scale),
        Field::WindowSize if unavailable => t("settings.value.unavailable").into_owned(),
        Field::Language
        | Field::LowVision
        | Field::Theme
        | Field::ColorVision
        | Field::CardBack
        | Field::CardFace
        | Field::FourColorDeck
        | Field::TableColour
        | Field::TableFeel
        | Field::FrontStyle
        | Field::BackStyle
        | Field::Glyphs
        | Field::Colors
        | Field::CardSize
        | Field::MousePointer
        | Field::ReducedMotion
        | Field::AuraColour
        | Field::AuraStyle
        | Field::AuraSize
        | Field::FullScreen
        | Field::WindowSize
        | Field::WinnableOnly
        | Field::WrongDrop
        | Field::CarryNavigation
        | Field::ExportView
        | Field::ExportFormat
        | Field::GameOption(..)
        | Field::Season(..)
        | Field::ResetAll
        | Field::ClearHistory => value_text_with(field, settings, sound_styles),
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "measures one settings value with caller-owned glyph and typed-input context"
)]
pub(super) fn widest_value_width(
    field: Field,
    settings: &Settings,
    audio_available: bool,
    sound_styles: &[StyleInfo],
    space: RowSpace,
    typed: Option<&TypedValue>,
    has_custom_theme: bool,
    board_scale: Option<BoardScale>,
) -> u16 {
    let full_typed = if let Field::Sound(SoundField::Slider(slider)) = field {
        Some(TypedValue::new(slider, "1".repeat(MAX_TYPED_CHARS)))
    } else {
        None
    };
    let mut widest = 0;
    let mut seen = vec![settings.clone()];
    let mut current = settings.clone();
    loop {
        for entry in [typed, full_typed.as_ref()] {
            let value = value_for_draw(
                field,
                &current,
                audio_available,
                sound_styles,
                space,
                entry,
                board_scale,
            );
            widest = widest.max(columns_of(&value));
        }
        let next = changed_for_facts(
            field,
            &current,
            Step::Next,
            sound_styles,
            space.facts,
            has_custom_theme,
        );
        if seen.contains(&next) {
            break;
        }
        seen.push(next.clone());
        current = next;
    }
    widest
}
