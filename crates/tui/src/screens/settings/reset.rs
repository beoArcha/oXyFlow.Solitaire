//! Checking whether a settings row differs from its first-start default and resetting a single
//! row back to that default. All default values come from [`Settings::for_caps`].

use super::options::{Field, SoundField};
use crate::caps::TerminalCaps;
use crate::settings::Settings;

/// Whether `field` differs from its first-start default in `caps`. Action rows never carry a
/// changed mark because they hold no setting value.
pub(super) fn is_changed(field: Field, settings: &Settings, caps: &TerminalCaps) -> bool {
    if field.is_action() {
        return false;
    }
    if let Field::Sound(SoundField::Genre(genre)) = field {
        let defaults = Settings::for_caps(caps);
        return settings.audio.genres.contains(genre) != defaults.audio.genres.contains(genre);
    }
    reset_field(field, settings, caps) != *settings
}

/// Returns a copy of `settings` with only `field` restored to its first-start default in `caps`.
/// Respects the last-genre rule and restores unchanged low-vision values when turning low vision
/// off.
pub(super) fn reset_field(field: Field, settings: &Settings, caps: &TerminalCaps) -> Settings {
    let defaults = Settings::for_caps(caps);
    let mut next = settings.clone();
    match field {
        Field::ResetAll | Field::ClearHistory | Field::Sound(SoundField::Player) => return next,
        Field::LowVision => return settings.with_low_vision(defaults.low_vision, false),
        Field::Sound(SoundField::Slider(slider)) => {
            return slider.with_channel_settings(settings, slider.channel_settings(&defaults));
        }
        Field::Sound(SoundField::Genre(genre)) => {
            let on = defaults.audio.genres.contains(genre);
            next.audio.genres.set(genre, on);
            if next.audio.genres.is_empty() {
                return settings.clone();
            }
            return next;
        }
        Field::Sound(SoundField::Style) => next.sound_style = defaults.sound_style,
        Field::Sound(SoundField::FadesOnWin) => {
            next.audio.fades_on_win = defaults.audio.fades_on_win;
        }
        Field::Sound(SoundField::Celebration) if settings.has_win_season() => {
            next.season_win = defaults.season_win;
        }
        Field::Sound(SoundField::Celebration) => next.celebrations = defaults.celebrations,
        Field::GameOption(option) => {
            next.game_options = reset_option(next.game_options, option, defaults.game_options);
        }
        Field::Season(season) => return season.reset(settings, &defaults),
        Field::Aid(aid) => return settings.with_aids(reset_aid(aid, settings, &defaults)),
        Field::Font(font) => match font {
            super::options::FontField::Face => next.console_face = defaults.console_face,
            super::options::FontField::Size => next.console_font_size = defaults.console_font_size,
        },
        Field::Language => next.locale = defaults.locale,
        Field::Colors => next.color_mode = defaults.color_mode,
        Field::FullScreen => next.full_screen = defaults.full_screen,
        Field::WindowSize => next.window_size = defaults.window_size,
        Field::Theme => next.theme = defaults.theme,
        Field::ColorVision => next.color_vision = defaults.color_vision,
        Field::CardBack => next.card_back = defaults.card_back,
        Field::CardFace => next.card_face = defaults.card_face,
        Field::FourColorDeck => next.four_color_deck = defaults.four_color_deck,
        Field::TableColour => next.table_colour = defaults.table_colour,
        Field::TableFeel => next.table_feel = defaults.table_feel,
        Field::FrontStyle => next.front_style = defaults.front_style,
        Field::BackStyle => next.back_style = defaults.back_style,
        Field::Glyphs => next.glyph_mode = defaults.glyph_mode,
        Field::ConsoleFont => next.console_font = defaults.console_font,
        Field::CardSize => next.card_size = defaults.card_size,
        Field::InterfaceSize => next.interface_size = defaults.interface_size,
        Field::MousePointer => next.mouse_pointer = defaults.mouse_pointer,
        Field::ReducedMotion => next.reduced_motion = defaults.reduced_motion,
        Field::AuraColour => next.aura_colour = defaults.aura_colour,
        Field::AuraStyle => next.aura_style = defaults.aura_style,
        Field::AuraSize => next.aura_size = defaults.aura_size,
        Field::Priority => next.process_priority = defaults.process_priority,
        Field::WinnableOnly => next.winnable_only = defaults.winnable_only,
        Field::WrongDrop => next.wrong_drop = defaults.wrong_drop,
        Field::CarryNavigation => next.carry_navigation = defaults.carry_navigation,
        Field::ExportView => next.export_view = defaults.export_view,
        Field::ExportFormat => next.export_format = defaults.export_format,
    }
    next
}

fn reset_aid(
    aid: crate::settings::Aid,
    settings: &Settings,
    defaults: &Settings,
) -> crate::settings::Aids {
    use crate::settings::Aid;
    let mut aids = settings.aids();
    let d = defaults.aids();
    match aid {
        Aid::Aura => aids.aura = d.aura,
        Aid::TargetMarks => aids.target_marks = d.target_marks,
        Aid::GuidePanel => aids.guide_panel = d.guide_panel,
        Aid::MovesPanel => aids.moves_panel = d.moves_panel,
        Aid::AutoFinish => aids.auto_finish = d.auto_finish,
        Aid::QuickMove => aids.quick_move = d.quick_move,
        Aid::WasteKey => aids.waste_key = d.waste_key,
        Aid::NoMovesDialog => aids.no_moves_dialog = d.no_moves_dialog,
        Aid::HintKnowledge => aids.hint_mode = d.hint_mode,
        Aid::StockMemory => aids.stock_memory = d.stock_memory,
        Aid::BestMove => aids.best_move = d.best_move,
    }
    aids
}

fn reset_option(
    mut options: oxysol_core::GameOptions,
    id: oxysol_core::OptionId,
    defaults: oxysol_core::GameOptions,
) -> oxysol_core::GameOptions {
    use oxysol_core::OptionId;
    match id {
        OptionId::KlondikePasses => options.klondike_passes = defaults.klondike_passes,
        OptionId::KlondikeAnyEmpty => options.klondike_any_empty = defaults.klondike_any_empty,
        OptionId::SpiderDealEmpty => options.spider_deal_empty = defaults.spider_deal_empty,
        OptionId::GolfWrap => options.golf_wrap = defaults.golf_wrap,
        OptionId::GolfKingStops => options.golf_king_stops = defaults.golf_king_stops,
        OptionId::TriPeaksNoWrap => options.tripeaks_no_wrap = defaults.tripeaks_no_wrap,
        OptionId::FreeCellCells => options.freecell_cells = defaults.freecell_cells,
        OptionId::CanfieldDrawOne => options.canfield_draw_one = defaults.canfield_draw_one,
        OptionId::CanfieldPartialMove => {
            options.canfield_partial_move = defaults.canfield_partial_move;
        }
        OptionId::BelleLucieMerci => options.belle_lucie_merci = defaults.belle_lucie_merci,
        OptionId::MonteCarloAutoClose => {
            options.monte_carlo_auto_close = defaults.monte_carlo_auto_close;
        }
        OptionId::NestorReserveRow => options.nestor_reserve_row = defaults.nestor_reserve_row,
    }
    options
}
