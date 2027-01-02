//! The short text beside the structured result of a tool.
//!
//! Some clients give their model only `content`, others read `structuredContent`. The structured
//! result therefore stays complete, and the text keeps what a `content`-only reader needs to go on
//! (errors, warnings, game counters, screen state, and the ids `step` can name) while pointing to
//! `get_screen` and `get_state` for the rest.

use serde_json::Value;

/// Single values shown at the top of the text, in order, by label and JSON pointer.
const VALUES: [(&str, &str); 10] = [
    ("error", "/error"),
    ("failed action index", "/failed_action_index"),
    ("frame", "/frame_id"),
    ("build", "/build"),
    ("screen", "/state/screen"),
    ("mode", "/state/mode"),
    ("overlay", "/state/active_overlay"),
    ("status", "/state/status_line"),
    ("last error", "/state/last_error"),
    ("game", "/state/game_stats"),
];

/// Where to read a text frame that only the structured result carries.
const TEXT_FRAME_NOTE: &str =
    "text frame: in the structured result; get_screen returns it as text content";

/// The short text of `answer`, one labelled line per present field.
pub(crate) fn answer_text(answer: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (label, pointer) in VALUES {
        if label == "status"
            && let Some(focus) = focus_text(answer)
        {
            lines.push(format!("focus: {focus}"));
        }
        if let Some(text) = answer.pointer(pointer).and_then(shown) {
            lines.push(format!("{label}: {text}"));
        }
        if label == "overlay"
            && let Some(win) = win_text(answer)
        {
            lines.push(format!("win: {win}"));
        }
    }
    push_lists(
        &mut lines,
        [
            ("images", image_files(answer)),
            ("events", named(answer.get("events"), "kind")),
            ("warnings", warnings(answer)),
        ],
    );
    push_offered_names(&mut lines, answer);
    push_piece_lines(&mut lines, answer);
    push_win_timeline(&mut lines, answer);
    if !is_quit(answer) {
        push_active_hints(&mut lines, answer);
    }
    if answer.get("logs").is_some() {
        let entries = items(answer.get("logs"));
        lines.push(format!("logs: {}", entries.len()));
        lines.extend(entries.iter().map(log_line));
    }
    if lines.is_empty() {
        lines.push("ok".to_owned());
    }
    lines.join("\n")
}

fn push_lists<const N: usize>(lines: &mut Vec<String>, lists: [(&str, Vec<String>); N]) {
    for (label, entries) in lists {
        if !entries.is_empty() {
            lines.push(format!("{label}: {}", entries.join(", ")));
        }
    }
}

fn push_active_hints(lines: &mut Vec<String>, answer: &Value) {
    push_lists(
        lines,
        [
            ("actions", available_actions(answer)),
            ("targets", named(answer.pointer("/state/targets"), "id")),
        ],
    );
    let has_text_frame = answer.get("text_frame").is_some_and(Value::is_string);
    if has_text_frame {
        lines.push(TEXT_FRAME_NOTE.to_owned());
    }
    if let Some(hint) = follow_up_hint(answer, has_text_frame) {
        lines.push(hint.to_owned());
    }
}

fn follow_up_hint(answer: &Value, has_text_frame: bool) -> Option<&'static str> {
    let has_state = answer.get("state").is_some_and(Value::is_object);
    let has_game = answer
        .pointer("/state/game_stats")
        .is_some_and(|stats| !stats.is_null());
    match (has_text_frame, has_state, has_game) {
        (true, _, true) => Some("more: call get_state for piles, legal_moves and counters"),
        (false, true, true) => {
            Some("more: call get_screen for the text frame, get_state for piles and legal_moves")
        }
        (false, true, false) => Some("more: call get_screen for the text frame"),
        _ => None,
    }
}

fn win_text(answer: &Value) -> Option<String> {
    let win = answer.pointer("/state/win")?;
    let id = win.get("id").and_then(shown)?;
    let frame = win.get("frame").and_then(shown)?;
    let frames = win.get("frames").and_then(shown)?;
    let mut parts = vec![format!("frame {frame}/{frames}")];
    if win.get("done").and_then(Value::as_bool) == Some(true) {
        parts.push("done".to_owned());
    }
    if win.get("sound").and_then(Value::as_bool) == Some(false) {
        parts.push("no sound".to_owned());
    } else if let Some(piece) = win.get("piece").filter(|value| value.is_object()) {
        let piece_id = named_text(piece, "id").unwrap_or_default();
        let pos = piece.get("position_ms").and_then(shown).unwrap_or_default();
        let len = piece.get("length_ms").and_then(shown).unwrap_or_default();
        let state = if piece.get("playing").and_then(Value::as_bool) == Some(true) {
            ""
        } else {
            ", stopped"
        };
        parts.push(format!("piece {piece_id} {pos}/{len} ms{state}"));
    }
    Some(format!("{id} ({})", parts.join(", ")))
}

fn push_win_timeline(lines: &mut Vec<String>, answer: &Value) {
    let Some(tl) = answer.get("win_timeline").filter(|value| value.is_object()) else {
        return;
    };
    let id = named_text(tl, "id").unwrap_or_default();
    let title = named_text(tl, "title").unwrap_or_default();
    let frames = tl.get("frame_count").and_then(shown).unwrap_or_default();
    let anim_ms = tl
        .get("animation_duration_ms")
        .and_then(shown)
        .unwrap_or_default();
    let music_ms = tl
        .get("music_length_ms")
        .and_then(shown)
        .unwrap_or_default();
    let tempo = tl.get("tempo").and_then(shown).unwrap_or_default();
    let num = tl
        .pointer("/time/numerator")
        .and_then(shown)
        .unwrap_or_default();
    let den = tl
        .pointer("/time/denominator")
        .and_then(shown)
        .unwrap_or_default();
    lines.push(format!(
        "win timeline: {id} ({title}) - {frames} frames / {anim_ms} ms, music {music_ms} ms ({tempo} BPM, {num}/{den})"
    ));
    if let Some(last) = tl.get("last_frame").filter(|value| value.is_object()) {
        lines.push(format!("last frame: {}", moment_line(last)));
    }
    if let Some(at) = tl.get("at").filter(|value| value.is_object()) {
        let ms = at.get("ms").and_then(shown).unwrap_or_default();
        lines.push(format!("at {ms} ms: {}", moment_line(at)));
    }
}

fn moment_line(moment: &Value) -> String {
    let frame = moment.get("frame").and_then(shown).unwrap_or_default();
    if moment.get("music_done").and_then(Value::as_bool) == Some(true) {
        return format!("frame {frame}, music ended");
    }
    let section = named_text(moment, "section").unwrap_or_default();
    let bar = moment.get("bar").and_then(shown).unwrap_or_default();
    let beat = moment.get("beat").and_then(shown).unwrap_or_default();
    let parts: Vec<String> = items(moment.get("parts"))
        .iter()
        .filter_map(shown)
        .collect();
    format!(
        "frame {frame}, section {section}, bar {bar}, beat {beat}, parts: {}",
        parts.join(", ")
    )
}

fn push_offered_names(lines: &mut Vec<String>, answer: &Value) {
    if let Some(wins) = answer.get("wins").and_then(Value::as_array) {
        lines.push(format!("wins: {}", wins.len()));
        lines.extend(wins.iter().filter_map(win_entry_line));
    }
    for key in ["games", "themes", "langs"] {
        if let Some(list) = answer.get(key).and_then(Value::as_array) {
            let names: Vec<String> = list.iter().filter_map(shown).collect();
            lines.push(format!("{key}: {}", names.join(", ")));
        }
    }
    if let Some(options) = answer.get("options").and_then(Value::as_array) {
        let names: Vec<String> = options.iter().filter_map(option_summary).collect();
        lines.push(format!("options: {}", names.join(", ")));
    }
}

fn push_piece_lines(lines: &mut Vec<String>, answer: &Value) {
    let Some(pieces) = answer.get("pieces").and_then(Value::as_array) else {
        return;
    };
    lines.push(format!("pieces: {}", pieces.len()));
    lines.extend(pieces.iter().filter_map(piece_line));
}

fn piece_line(piece: &Value) -> Option<String> {
    let id = named_text(piece, "id")?;
    let kind = named_text(piece, "kind").unwrap_or_default();
    let title = named_text(piece, "title").unwrap_or_default();
    let style = named_text(piece, "style")
        .map(|style| format!(", style: {style}"))
        .unwrap_or_default();
    let tags: Vec<String> = items(piece.get("tags")).iter().filter_map(shown).collect();
    Some(format!(
        "  {id} ({kind}{style}, tags: {}): {title}",
        tags.join(", ")
    ))
}

fn win_entry_line(entry: &Value) -> Option<String> {
    let id = named_text(entry, "id")?;
    let family = named_text(entry, "family").unwrap_or_default();
    let title = named_text(entry, "title").unwrap_or_default();
    let frames = entry.get("frames").and_then(shown).unwrap_or_default();
    let duration = entry.get("duration_ms").and_then(shown).unwrap_or_default();
    Some(format!(
        "  {id} ({family}, {frames} frames, {duration} ms): {title}"
    ))
}

fn option_summary(option: &Value) -> Option<String> {
    let name = named_text(option, "name")?;
    let kind = named_text(option, "type")?;
    match option.get("choices").and_then(Value::as_array) {
        Some(choices) => {
            let list: Vec<String> = choices.iter().filter_map(shown).collect();
            Some(format!("{name} ({kind}: {})", list.join(", ")))
        }
        None => Some(format!("{name} ({kind})")),
    }
}

fn focus_text(answer: &Value) -> Option<String> {
    [
        "/state/focus/label",
        "/state/focus/target",
        "/state/focus/area",
    ]
    .into_iter()
    .find_map(|pointer| answer.pointer(pointer).and_then(shown))
}

fn is_quit(answer: &Value) -> bool {
    items(answer.get("events"))
        .iter()
        .any(|event| event.get("kind").and_then(Value::as_str) == Some("quit"))
}

fn log_line(entry: &Value) -> String {
    let frame = entry
        .get("frame_id")
        .and_then(shown)
        .unwrap_or_else(|| "none".to_owned());
    let mut parts: Vec<String> = entry
        .get("error")
        .and_then(shown)
        .map(|message| format!("error: {message}"))
        .into_iter()
        .collect();
    parts.extend(named(entry.get("events"), "kind"));
    parts.extend(
        warnings(entry)
            .into_iter()
            .map(|warning| format!("warning: {warning}")),
    );
    if parts.is_empty() {
        parts.push("ok".to_owned());
    }
    format!("frame {frame}: {}", parts.join(", "))
}

/// A string as it is, anything else as compact JSON; `None` for null and empty strings.
fn shown(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => (!text.is_empty()).then(|| text.clone()),
        other => Some(other.to_string()),
    }
}

fn items(list: Option<&Value>) -> &[Value] {
    list.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn named(list: Option<&Value>, field: &str) -> Vec<String> {
    items(list)
        .iter()
        .filter_map(|item| shown(item.get(field)?))
        .collect()
}

fn available_actions(answer: &Value) -> Vec<String> {
    items(answer.pointer("/state/actions"))
        .iter()
        .filter(|action| action.get("available").and_then(Value::as_bool) != Some(false))
        .filter_map(|action| shown(action.get("id")?))
        .collect()
}

fn image_files(answer: &Value) -> Vec<String> {
    items(answer.get("images"))
        .iter()
        .filter_map(|image| {
            let path = shown(image.get("path")?)?;
            Some(format!(
                "{path} ({} x {})",
                image.get("width")?,
                image.get("height")?
            ))
        })
        .collect()
}

/// Linter findings as `code: message`, and plain-string warnings from the server itself.
fn warnings(answer: &Value) -> Vec<String> {
    items(answer.get("warnings"))
        .iter()
        .filter_map(|warning| {
            let parts = [named_text(warning, "code"), named_text(warning, "message")];
            let text = parts.into_iter().flatten().collect::<Vec<_>>().join(": ");
            shown(&Value::String(text)).or_else(|| shown(warning))
        })
        .collect()
}

fn named_text(value: &Value, field: &str) -> Option<String> {
    value.get(field).and_then(shown)
}
