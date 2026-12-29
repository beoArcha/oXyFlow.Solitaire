//! Every screen and overlay whose text could be cut at 100 x 30, in every offered locale: the
//! drawn frame is compared with the texts the state says should be there.

use oxysol_core::curated::Difficulty;
use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use crate::Modal;
use crate::action::{Nav, StatsCommand};
use crate::dialog::DialogRequest;
use crate::game_ui::{variant_label_key, variant_ui::variant_ui};
use crate::i18n::{Locale, set_locale, t, t_keys, tf};
use crate::input::primary_key;
use crate::screens::Effect;
use crate::screens::main_menu::MenuItem;
use crate::settings::{Aid, Settings};
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameCounters, Outcome};
use crate::test_support::{Harness, TRUE_COLOR, buffer_lines, contains_wrapped, slice_cells};
use crate::text;
use crate::widgets::controls::keys::keyed;
use crate::widgets::overlay::guide_window;

const WIDTH: u16 = 100;
const HEIGHT: u16 = 30;
const AREA: Rect = Rect::new(0, 0, WIDTH, HEIGHT);

type Check = fn(Locale, &mut Vec<String>);
type State = (&'static str, Check);

const STATES: &[State] = &[
    ("main menu", check_main_menu),
    ("seed typing and its refusal", check_seed_typing),
    ("seed levels", check_seed_levels),
    ("game menu search", check_game_menu_search),
    ("board now and do rows", check_board_status_rows),
    ("guide window", check_guide_window),
    ("moves window", check_moves_window),
    ("quick options descriptions", check_quick_options),
    ("confirmation and alert dialogs", check_dialogs),
    ("statistics", check_statistics),
    ("achievements", check_achievements),
];

fn harness(locale: Locale) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            low_vision_offered: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    Harness::with(storage, TRUE_COLOR, WIDTH, HEIGHT)
}

fn boxed_text(lines: &[String]) -> String {
    let mut best: Option<(u16, u16, u16, u16, u64)> = None;
    for (row, line) in lines.iter().enumerate() {
        let mut cells = Vec::new();
        let mut col = 0_u16;
        for ch in line.chars() {
            cells.push((ch, col));
            col = col.saturating_add(u16::try_from(text::char_width(ch).max(1)).unwrap_or(1));
        }
        for &(_, left) in cells.iter().filter(|(ch, _)| *ch == '╔') {
            for &(_, right) in cells.iter().filter(|(ch, _)| *ch == '╗') {
                if right <= left {
                    continue;
                }
                for (bottom, lower) in lines.iter().enumerate().skip(row + 1) {
                    let at = |x: u16| -> Option<char> {
                        slice_cells(lower, usize::from(x), usize::from(x) + 1)
                            .chars()
                            .next()
                    };
                    if at(left) == Some('╚') && at(right) == Some('╝') {
                        let area =
                            u64::from(right - left) * u64::try_from(bottom - row).unwrap_or(0);
                        if best.is_none_or(|(_, _, _, _, best_area)| area > best_area) {
                            best = Some((
                                u16::try_from(row).unwrap_or(0),
                                bottom as u16,
                                left,
                                right,
                                area,
                            ));
                        }
                        break;
                    }
                }
            }
        }
    }
    let Some((top, bottom, left, right, _)) = best else {
        return lines.join("\n");
    };
    let mut rows = vec![slice_cells(
        &lines[usize::from(top)],
        usize::from(left) + 1,
        usize::from(right),
    )];
    rows.extend(
        (usize::from(top) + 1..usize::from(bottom))
            .map(|row| slice_cells(&lines[row], usize::from(left) + 1, usize::from(right))),
    );
    rows.join("\n")
}

fn expect(failures: &mut Vec<String>, context: &str, drawn: &str, expected: &str) {
    if !contains_wrapped(drawn, expected) {
        failures.push(format!("{context}: missing {expected:?}"));
    }
}

fn check_shape(
    locale: Locale,
    name: &str,
    h: &mut Harness,
    failures: &mut Vec<String>,
    frames: bool,
) {
    let lines = h.lines();
    let context = format!("{locale:?} {name}");
    if lines.len() != usize::from(HEIGHT) {
        failures.push(format!("{context}: {} lines", lines.len()));
    }
    for (row, line) in lines.iter().enumerate() {
        if text::width(line) > usize::from(WIDTH) {
            failures.push(format!(
                "{context}: row {row} is {} cells: {line:?}",
                text::width(line)
            ));
        }
    }
    if frames {
        let buffer = h.terminal.backend().buffer().clone();
        crate::wide_locale_tests::assert_buffer_clean(&buffer, &context, true);
    }
}

fn check_main_menu(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    check_shape(locale, "main menu", &mut h, failures, true);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} main menu");
    for expected in [
        t("common.app.tagline").into_owned(),
        format!("v{}", crate::test_support::TEST_VERSION),
    ]
    .into_iter()
    .chain(
        MenuItem::ALL
            .into_iter()
            .filter(|item| !item.resumes())
            .map(|item| t(item.label_key()).into_owned()),
    ) {
        expect(failures, &context, &drawn, &expected);
    }
}

fn seed_title(variant: Variant) -> String {
    let key = variant_label_key(variant);
    let game = t(&key);
    tf("menu.seed.title_game", &[("game", game.as_ref())])
}

fn check_seed_typing(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    check_shape(locale, "seed typing", &mut h, failures, true);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} seed typing");
    for expected in [
        seed_title(Variant::ALL[0]),
        t("menu.seed.prompt").into_owned(),
        t_keys("menu.seed.keys"),
        t("menu.seed.continue").into_owned(),
        t("menu.seed.back").into_owned(),
    ] {
        expect(failures, &context, &drawn, &expected);
    }
    for digit in "18446744073709551616".chars() {
        h.type_char(digit);
    }
    h.press(KeyCode::Enter);
    check_shape(locale, "seed typing refusal", &mut h, failures, true);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} seed typing refusal");
    for expected in [
        t("menu.seed.error_out_of_range").into_owned(),
        t("menu.seed.continue").into_owned(),
        t("menu.seed.back").into_owned(),
    ] {
        expect(failures, &context, &drawn, &expected);
    }
}

fn check_seed_levels(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    for _ in 0..3 {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    check_shape(locale, "seed levels", &mut h, failures, true);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} seed levels");
    for level in Difficulty::ALL {
        let key = match level {
            Difficulty::VeryEasy => "menu.seed.level.very_easy",
            Difficulty::Easy => "menu.seed.level.easy",
            Difficulty::Medium => "menu.seed.level.medium",
            Difficulty::Hard => "menu.seed.level.hard",
            Difficulty::VeryHard => "menu.seed.level.very_hard",
        };
        expect(failures, &context, &drawn, &t(key));
    }
    for key in [
        "menu.seed.levels_prompt",
        "menu.footer.play",
        "help.action.back",
    ] {
        expect(failures, &context, &drawn, &t(key));
    }
}

fn check_game_menu_search(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.press(KeyCode::Enter);
    h.type_char('/');
    for c in "zzzz".chars() {
        h.type_char(c);
    }
    check_shape(locale, "game menu search", &mut h, failures, true);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} game menu search");
    let label = t("menu.search.label");
    let field = format!("[ / {label}: zzzz_ ]");
    let no_match = tf("menu.no_match", &[("text", "zzzz")]);
    for expected in [
        field,
        no_match,
        t("menu.search.clear").into_owned(),
        t("menu.footer.clear").into_owned(),
        t("help.action.help").into_owned(),
    ] {
        expect(failures, &context, &drawn, &expected);
    }
}

fn check_board_status_rows(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.start_first_game();
    h.type_char('e');
    check_shape(locale, "board refusal", &mut h, failures, false);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let now = &lines[usize::from(HEIGHT) - 2];
    let possible = &lines[usize::from(HEIGHT) - 1];
    let context = format!("{locale:?} board refusal");
    expect(
        failures,
        &format!("{context} Now"),
        now,
        &t("board.status.no_waste_card"),
    );
    for (key, action) in [
        ("board.action.options", crate::action::BoardCommand::Options),
        ("board.action.moves", crate::action::BoardCommand::Moves),
    ] {
        let key_name = primary_key(action).unwrap_or_default();
        let expected = tf(key, &[("key", &key_name)]);
        expect(failures, &format!("{context} Do"), possible, &expected);
    }
    let now_prefix = tf("board.action.now", &[("text", "")]);
    expect(
        failures,
        &format!("{context} Now prefix"),
        now,
        now_prefix.trim_end(),
    );
    let do_prefix = tf("board.action.possible", &[("text", "")]);
    expect(
        failures,
        &format!("{context} Do prefix"),
        possible,
        do_prefix.trim_end(),
    );
}

fn guide_text(h: &mut Harness) -> String {
    let geometry = guide_window::geometry(AREA);
    let text_rows = guide_window::text_rows_in(AREA, crate::layout::InterfaceSize::default());
    let text_rect = Rect::new(
        geometry.body.x + 1,
        geometry.body.y,
        geometry.body.width.saturating_sub(2),
        text_rows,
    );
    let total = match h.app.modal() {
        Some(Modal::Guide(state)) => usize::from(state.total),
        _ => return String::new(),
    };
    let mut lines: Vec<Option<String>> = vec![None; total];
    while let Some(Modal::Guide(state)) = h.app.modal() {
        let scroll = usize::from(state.scroll);
        let drawn = h.lines();
        for row in 0..usize::from(text_rows) {
            let line = drawn.get(usize::from(text_rect.y) + row);
            let Some(line) = line else {
                break;
            };
            let index = scroll + row;
            if index >= total {
                break;
            }
            let value = slice_cells(
                line,
                usize::from(text_rect.x),
                usize::from(text_rect.right()),
            );
            lines[index] = Some(value);
        }
        h.press(KeyCode::Down);
        let next = match h.app.modal() {
            Some(Modal::Guide(state)) => usize::from(state.scroll),
            _ => break,
        };
        if next == scroll {
            break;
        }
    }
    lines
        .into_iter()
        .map(|line| line.unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_guide_window(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.start_first_game();
    h.type_char('g');
    check_shape(locale, "guide window", &mut h, failures, false);
    let drawn = guide_text(&mut h);
    let context = format!("{locale:?} guide window");
    let guide = [
        "board.guide.window_title",
        "board.guide.game_title",
        "board.guide.goal_title",
        "board.guide.keys_title",
        "board.guide.mouse_title",
        "board.guide.legend_title",
        "board.guide.winnable_title",
        "board.guide.winnable_note",
        "board.guide.level_note",
        "board.guide.move",
        "board.guide.select",
        "board.guide.back",
        "board.guide.quick_waste",
        "board.guide.run",
        "board.guide.zoom",
        "board.guide.stock",
        "board.guide.undo_redo",
        "board.guide.hint_best",
        "board.guide.winnable",
        "board.guide.copy_seed",
        "board.guide.rules",
        "board.guide.help",
        "board.guide.new_game",
        "board.guide.mouse.click",
        "board.guide.mouse.double_click",
        "board.guide.mouse.stock",
        "board.guide.mouse.right_click",
        "board.guide.legend_focus",
        "board.guide.legend_available",
        "board.guide.legend_picked",
        "board.guide.legend_target",
        "board.guide.legend_hint",
    ];
    for key in guide {
        if key == "board.guide.level_note" {
            let internal = primary_key(crate::action::BoardCommand::Winnable).unwrap_or_default();
            let expected = tf(key, &[("key", &internal)]);
            expect(failures, &context, &drawn, &expected);
        } else if key == "board.guide.window_title" {
            continue;
        } else {
            expect(failures, &context, &drawn, &t(key));
        }
    }
    let goal = t(variant_ui(Variant::Klondike(DrawCount::One)).goal_key);
    expect(failures, &context, &drawn, &goal);
    let scroll = t_keys("board.guide.window_scroll");
    let close = tf(
        "board.guide.window_close",
        &[
            (
                "key",
                &primary_key(crate::action::BoardCommand::Guide).unwrap_or_default(),
            ),
            ("back", &primary_key(Nav::Back).unwrap_or_default()),
        ],
    );
    let lines = buffer_lines(h.terminal.backend().buffer());
    let full = lines.join("\n");
    expect(failures, &context, &full, &t("board.guide.window_title"));
    expect(failures, &context, &full, &scroll);
    expect(failures, &context, &full, &close);
}

fn check_moves_window(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.start_first_game();
    let entries = h.app.board().window_entries();
    h.type_char('v');
    check_shape(locale, "moves window", &mut h, failures, false);
    let lines = buffer_lines(h.terminal.backend().buffer());
    let drawn = boxed_text(&lines);
    let context = format!("{locale:?} moves window");
    expect(failures, &context, &drawn, &t("board.moves.window_title"));
    let footer = tf(
        "board.moves.window_footer",
        &[
            ("up", &primary_key(Nav::Up).unwrap_or_default()),
            ("down", &primary_key(Nav::Down).unwrap_or_default()),
            ("select", &primary_key(Nav::Select).unwrap_or_default()),
        ],
    );
    expect(failures, &context, &drawn, &footer);
    let close = tf(
        "board.moves.window_close",
        &[
            (
                "key",
                &primary_key(crate::action::BoardCommand::Moves).unwrap_or_default(),
            ),
            ("back", &primary_key(Nav::Back).unwrap_or_default()),
        ],
    );
    expect(failures, &context, &drawn, &close);
    let close_button = tf(
        "help.rules.close",
        &[("key", &primary_key(Nav::Back).unwrap_or_default())],
    );
    expect(failures, &context, &drawn, &close_button);
    for entry in entries {
        expect(failures, &context, &drawn, &entry.label);
        if let Some(reason) = entry.reason {
            expect(failures, &context, &drawn, &reason);
        }
    }
}

fn check_quick_options(locale: Locale, failures: &mut Vec<String>) {
    let mut h = harness(locale);
    h.start_first_game();
    h.type_char('o');
    let Some(Modal::Quick(first)) = h.app.modal().cloned() else {
        failures.push(format!("{locale:?} quick options did not open"));
        return;
    };
    let first_focus = first.focus;
    let mut state = first;
    loop {
        check_shape(locale, "quick options", &mut h, failures, false);
        let lines = buffer_lines(h.terminal.backend().buffer());
        let drawn = boxed_text(&lines);
        let context = format!("{locale:?} quick options focus {}", state.focus);
        expect(failures, &context, &drawn, &t("board.options.title"));
        expect(failures, &context, &drawn, &t("board.options.note"));
        if let Some(aid) = aid_at_quick_focus(state.focus) {
            expect(failures, &context, &drawn, &t(aid.label_key()));
            expect(failures, &context, &drawn, &t(aid.description_key()));
        }
        h.press(KeyCode::Down);
        let Some(Modal::Quick(next)) = h.app.modal().cloned() else {
            break;
        };
        if next.focus == first_focus {
            break;
        }
        state = next;
    }
    h.press(KeyCode::Esc);
}

fn aid_at_quick_focus(focus: usize) -> Option<Aid> {
    focus
        .checked_sub(3)
        .and_then(|index| Aid::ALL.get(index).copied())
}

fn check_dialogs(locale: Locale, failures: &mut Vec<String>) {
    let prompts = [
        "board.confirm.quit",
        "board.confirm.restart",
        "board.confirm.restart_no_undo",
        "board.confirm.new_game",
        "menu.confirm.start_over_saved",
        "settings.confirm.reset_all",
    ];
    let alerts = [
        "common.error.storage",
        "common.error.clear_history",
        "common.error.settings_load",
        "common.error.resume",
        "common.error.database_damaged",
        "settings.theme.user_unreadable",
        "settings.theme.user_low_contrast",
        "settings.theme.user_missing",
        "settings.graphics.declined",
    ];
    let mut h = harness(locale);
    h.start_first_game();
    for prompt in prompts {
        h.app
            .apply(Effect::Open(DialogRequest::confirm(prompt, Effect::None)));
        check_shape(locale, "confirm dialog", &mut h, failures, false);
        let lines = buffer_lines(h.terminal.backend().buffer());
        let drawn = boxed_text(&lines);
        let context = format!("{locale:?} confirm {prompt}");
        for expected in [
            t("common.dialog.confirm_title").into_owned(),
            t(prompt).into_owned(),
            t("common.dialog.yes").into_owned(),
            t("common.dialog.no").into_owned(),
        ] {
            expect(failures, &context, &drawn, &expected);
        }
        h.press(KeyCode::Esc);
    }
    for message in alerts {
        h.app.apply(Effect::Open(DialogRequest::alert(message)));
        check_shape(locale, "alert dialog", &mut h, failures, false);
        let lines = buffer_lines(h.terminal.backend().buffer());
        let drawn = boxed_text(&lines);
        let context = format!("{locale:?} alert {message}");
        for expected in [
            t("common.dialog.alert_title").into_owned(),
            t(message).into_owned(),
            t("common.dialog.ok").into_owned(),
        ] {
            expect(failures, &context, &drawn, &expected);
        }
        h.press(KeyCode::Enter);
    }
}

fn history_row(id: i64, variant: Variant, outcome: Outcome, ms: u64) -> HistoryRow {
    HistoryRow {
        moves: Some(40 + u32::try_from(id).unwrap_or(0)),
        ..HistoryRow::finished(
            id,
            variant,
            u64::try_from(id).unwrap_or(0) * 11,
            outcome,
            ms,
        )
    }
}

fn stats_storage(locale: Locale, filled: bool) -> MemoryStorage {
    let history = if filled {
        Variant::ALL
            .into_iter()
            .enumerate()
            .map(|(index, variant)| {
                let id = i64::try_from(index + 1).unwrap_or(1);
                let outcome = if index % 2 == 0 {
                    Outcome::Won
                } else {
                    Outcome::Abandoned
                };
                let ms = u64::try_from(30_000 + id * 5_000).unwrap_or(0);
                let mut row = history_row(id, variant, outcome, ms);
                row.undo_allowed = false;
                if id == 1 {
                    row.counters = GameCounters {
                        restarts: 3,
                        ..GameCounters::default()
                    };
                }
                row
            })
            .collect()
    } else {
        Vec::new()
    };
    MemoryStorage {
        history,
        settings: Some(Settings {
            locale,
            low_vision_offered: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    }
}

fn check_statistics(locale: Locale, failures: &mut Vec<String>) {
    let mut empty = Harness::with(stats_storage(locale, false), TRUE_COLOR, WIDTH, HEIGHT);
    empty.open_menu_entry("stats");
    check_shape(locale, "statistics empty", &mut empty, failures, true);
    let lines = buffer_lines(empty.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} statistics empty");
    for key in ["stats.title", "stats.empty", "stats.button.back"] {
        expect(failures, &context, &drawn, &t(key));
    }

    let mut filled = Harness::with(stats_storage(locale, true), TRUE_COLOR, WIDTH, HEIGHT);
    filled.open_menu_entry("stats");
    check_shape(locale, "statistics filled", &mut filled, failures, true);
    let lines = buffer_lines(filled.terminal.backend().buffer());
    let drawn = lines.join("\n");
    let context = format!("{locale:?} statistics filled");
    for key in [
        "stats.title",
        "stats.summary.game",
        "stats.summary.played",
        "stats.summary.won",
        "stats.summary.rate",
        "stats.summary.best_time",
        "stats.summary.fewest_moves",
        "stats.summary.streak",
        "stats.history.title_utc",
        "stats.history.date",
        "stats.history.variant",
        "stats.history.seed",
        "stats.history.winnable_short",
        "stats.history.outcome",
        "stats.history.time",
        "stats.history.moves",
        "stats.history.restarts",
        "stats.button.replay",
        "stats.button.copy",
        "stats.button.check",
        "stats.button.check_all",
        "stats.button.back",
        "stats.summary.clean",
        "stats.legend.winnable",
        "stats.legend.unwinnable",
        "stats.legend.unknown",
        "stats.legend.unchecked",
    ] {
        expect(failures, &context, &drawn, &t(key));
    }
    let replay = t("stats.button.replay").into_owned();
    let labels = [
        replay,
        keyed(StatsCommand::CopySeed, &t("stats.button.copy")),
        keyed(StatsCommand::CheckWinnable, &t("stats.button.check")),
        keyed(StatsCommand::CheckAllWinnable, &t("stats.button.check_all")),
        keyed(Nav::Back, &t("stats.button.back")),
    ];
    for label in labels {
        expect(failures, &context, &drawn, &format!("[ {label} ]"));
    }
    let total = Variant::ALL.len().to_string();
    let position = tf("stats.position", &[("current", "1"), ("total", &total)]);
    expect(failures, &context, &drawn, &position);
    for variant in [
        Variant::Klondike(DrawCount::One),
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        Variant::Spider(oxysol_core::SuitCount::Two),
    ] {
        expect(failures, &context, &drawn, &t(&variant_label_key(variant)));
    }
    for key in ["stats.outcome.won", "stats.outcome.abandoned"] {
        expect(failures, &context, &drawn, &t(key));
    }
}

fn check_achievements(locale: Locale, failures: &mut Vec<String>) {
    let all: Vec<crate::storage::EarnedAchievement> = oxysol_core::achievements::REGISTRY
        .iter()
        .map(|entry| crate::storage::EarnedAchievement {
            id: entry.id().to_owned(),
            earned_at_ms: 1_700_000_000_000,
        })
        .collect();
    for (filled, earned) in [(false, Vec::new()), (true, all)] {
        let storage = MemoryStorage {
            achievements: earned
                .iter()
                .map(|entry| (entry.id.clone(), entry.earned_at_ms))
                .collect(),
            settings: Some(Settings {
                locale,
                low_vision_offered: true,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, WIDTH, HEIGHT);
        h.open_menu_entry("achievements");
        let name = if filled {
            "achievements filled"
        } else {
            "achievements empty"
        };
        check_shape(locale, name, &mut h, failures, true);
        let lines = buffer_lines(h.terminal.backend().buffer());
        let drawn = lines.join("\n");
        let context = format!("{locale:?} {name}");
        let total = oxysol_core::achievements::REGISTRY.len().to_string();
        let earned_count = if filled {
            total.clone()
        } else {
            "0".to_owned()
        };
        let subtitle = tf(
            "achievements.earned_count",
            &[("earned", &earned_count), ("total", &total)],
        );
        for expected in [
            t("achievements.title").into_owned(),
            subtitle,
            t("achievements.header.achievement").into_owned(),
            t("achievements.header.condition").into_owned(),
            t("achievements.header.status_utc").into_owned(),
            t("achievements.button.back").into_owned(),
            t("achievements.footer.back").into_owned(),
            t("help.action.help").into_owned(),
        ] {
            expect(failures, &context, &drawn, &expected);
        }
        let status = if filled {
            crate::screens::stats::format_date_time(1_700_000_000_000, crate::app::Zone::Utc)
        } else {
            t("achievements.status.not_yet").into_owned()
        };
        expect(failures, &context, &drawn, &status);
    }
}

#[test]
fn every_offered_locale_shows_whole_text_at_100_by_30() {
    let mut failures = Vec::new();
    for locale in Locale::offered() {
        set_locale(locale);
        for (name, check) in STATES {
            let before = failures.len();
            check(locale, &mut failures);
            if failures.len() > before {
                failures[before] = format!("{name}: {}", failures[before]);
            }
        }
    }
    set_locale(Locale::EnUs);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
