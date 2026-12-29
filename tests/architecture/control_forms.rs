//! Key lines and buttons have one form each, so only the shared widgets may draw them.

use std::path::Path;

use crate::code_view::{
    code_view_without_test_items, compact_code_view_lines, is_test_file, string_literals,
};
use crate::relative_to_manifest;
use crate::source::{collect_rs_files, source_text};

const TUI_SOURCES: &str = "crates/tui/src";
const LOCALES: &str = "locales";
/// The pictures of the win celebration are drawn with the signs of the frames.
const PICTURES: &str = "crates/tui/src/celebration/";

/// Files that may build the parts of a key line, and why.
const KEY_LINE_FILES: [(&str, &str); 4] = [
    (
        "crates/tui/src/widgets/footer.rs",
        "draws the parts and finds the one under the mouse",
    ),
    ("crates/tui/src/widgets/controls/keys.rs", "is the key line"),
    (
        "crates/tui/src/screens/board/guidance_parts.rs",
        "builds the `Do:` row, a sentence and no key line",
    ),
    (
        "crates/tui/src/screens/board/controls.rs",
        "draws the `Do:` row",
    ),
];
/// The names of `widgets::footer` that every file may use.
const FOOTER_NAMES: [&str; 1] = ["FooterMap"];
const FOOTER_PATH: &str = "footer::";
const FOOTER_ALIAS: &str = "footer as ";
/// The parts of a key line, under any path or alias.
const KEY_LINE_PARTS: [&str; 2] = ["Segment", "FooterEntry"];

/// Functions that give the name of a key as text.
const KEY_NAMES: [&str; 4] = ["labelled", "keyed", "primary_key", "key_beside_text"];
/// Files that may write the name of a key outside a key line and a button, and why.
const KEY_NAME_FILES: [(&str, &str); 17] = [
    ("crates/tui/src/input.rs", "exports the key table"),
    ("crates/tui/src/input/table.rs", "is the key table"),
    ("crates/tui/src/widgets/controls/button.rs", "is the button"),
    (
        "crates/tui/src/screens/board/close_gaps_slot.rs",
        "names the key in the slot of the stock",
    ),
    (
        "crates/tui/src/screens/board/redeal_slot.rs",
        "names the key in the slot of the stock",
    ),
    (
        "crates/tui/src/screens/board/moves_panel.rs",
        "lists the possible moves with their keys",
    ),
    (
        "crates/tui/src/widgets/moves/moves_panel.rs",
        "names the key that hides the panel in its title",
    ),
    (
        "crates/tui/src/screens/board/status.rs",
        "says how to stop the search",
    ),
    (
        "crates/tui/src/screens/board/winnable.rs",
        "says how to stop the search",
    ),
    (
        "crates/tui/src/screens/stats/check.rs",
        "says how to stop the search",
    ),
    (
        "crates/tui/src/screens/game_select/search.rs",
        "writes the text field of the search",
    ),
    (
        "crates/tui/src/screens/game_select/toggles.rs",
        "draws the two switches",
    ),
    (
        "crates/tui/src/widgets/overlay/player_window/rows.rs",
        "draws the row of the sound style",
    ),
    (
        "crates/tui/src/widgets/guide/keys.rs",
        "explains the keys of the board",
    ),
    (
        "crates/tui/src/widgets/guide/mod.rs",
        "names the key that hides the panel in its title",
    ),
    (
        "crates/tui/src/widgets/overlay/how_to_play/content.rs",
        "writes the keys into the rules",
    ),
    (
        "crates/tui/src/widgets/overlay/help/win.rs",
        "lists the keys of the win window in the help",
    ),
];

/// The literals that may frame something, and why.
const FRAMES: [(&str, &str, &str); 4] = [
    (
        "crates/tui/src/widgets/controls/button.rs",
        "\"[ {label} ]\"",
        "is the button",
    ),
    (
        "crates/tui/src/widgets/controls/button.rs",
        "\"( {} )\"",
        "is the button that cannot be used",
    ),
    (
        "crates/tui/src/screens/game_select/search.rs",
        "\"[ {} ]\"",
        "is the open text field of the search",
    ),
    (
        "crates/tui/src/screens/main_menu/seed.rs",
        "\"{} [ {}]\"",
        "is the text field of a seed",
    ),
];
/// The two ends of the frame of a button that waits, has the focus or cannot be used.
const FRAME_ENDS: [(&str, &str); 4] = [("[ ", "]"), ("► ", " ◄"), ("> ", " <"), ("( ", " )")];

fn listed(files: &[(&str, &str)], path: &str) -> bool {
    files.iter().any(|(file, _)| *file == path)
}

fn in_test_folder(file: &Path) -> bool {
    file.components()
        .any(|part| part.as_os_str().to_string_lossy().ends_with("_tests"))
}

/// The code of the interface with its paths, without the files of its tests.
fn interface_files() -> Vec<(String, String)> {
    let mut files = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(TUI_SOURCES);
    collect_rs_files(&root, &mut files);
    files
        .iter()
        .filter(|file| !is_test_file(file) && !in_test_folder(file))
        .map(|file| (relative_to_manifest(file), source_text(file)))
        .collect()
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The names of a compact code view with the character where each starts.
fn names(compact: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut inside = false;
    for (at, c) in compact.chars().enumerate() {
        match (is_name(c), found.last_mut()) {
            (true, Some((_, name))) if inside => name.push(c),
            (true, _) => found.push((at, c.to_string())),
            (false, _) => {}
        }
        inside = is_name(c);
    }
    found
}

/// The first names after each `footer::`, those of a group in braces included.
fn footer_names(compact: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (byte, _) in compact.match_indices(FOOTER_PATH) {
        let at = compact[..byte].chars().count();
        let rest = &compact[byte + FOOTER_PATH.len()..];
        let group = rest
            .strip_prefix('{')
            .and_then(|rest| rest.split('}').next());
        let members = group.unwrap_or(rest).split(',');
        let taken = if group.is_some() { usize::MAX } else { 1 };
        for member in members.take(taken) {
            let name: String = member.trim().chars().take_while(|c| is_name(*c)).collect();
            if name != "self" {
                found.push((at, name));
            }
        }
    }
    found
}

/// What `text` uses of a key line that only the shared widget may use, each with its line.
fn key_line_parts(path: &str, text: &str) -> Vec<(usize, String)> {
    if listed(&KEY_LINE_FILES, path) {
        return Vec::new();
    }
    let (compact, lines) = compact_code_view_lines(&code_view_without_test_items(text));
    let parts = names(&compact).into_iter().filter(|(_, name)| {
        KEY_LINE_PARTS.contains(&name.as_str())
            || (KEY_NAMES.contains(&name.as_str()) && !listed(&KEY_NAME_FILES, path))
    });
    let others = footer_names(&compact)
        .into_iter()
        .filter(|(_, name)| !FOOTER_NAMES.contains(&name.as_str()));
    let aliases = compact
        .match_indices(FOOTER_ALIAS)
        .map(|(byte, alias)| (compact[..byte].chars().count(), alias.to_owned()));
    parts
        .chain(others)
        .chain(aliases)
        .map(|(at, name)| (lines[at], name))
        .collect()
}

/// Whether `written`, a text between quotes, has both ends of a frame, one after the other.
fn is_frame(written: &str) -> bool {
    FRAME_ENDS.iter().any(|(start, end)| {
        written
            .split_once(start)
            .is_some_and(|(_, rest)| rest.contains(end))
    })
}

/// The literals of `text` that frame something, each with its line.
fn frames(path: &str, text: &str) -> Vec<(usize, String)> {
    if path.starts_with(PICTURES) {
        return Vec::new();
    }
    string_literals(text)
        .into_iter()
        .filter(|(_, literal)| is_frame(literal))
        .filter(|(_, literal)| {
            !FRAMES
                .iter()
                .any(|(file, allowed, _)| *file == path && allowed == literal)
        })
        .collect()
}

/// The values of a locale file that frame something, each with its line.
fn framed_values(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with('#'))
        .filter_map(|(index, line)| {
            let (_, value) = line.split_once('"')?;
            let (value, _) = value.rsplit_once('"')?;
            is_frame(value).then(|| (index + 1, value.to_owned()))
        })
        .collect()
}

fn found_in(path: &str, found: Vec<(usize, String)>) -> Vec<String> {
    let found = found.into_iter();
    found
        .map(|(line, what)| format!("{path}:{line}: {what}"))
        .collect()
}

#[test]
fn only_the_shared_key_line_builds_key_lines() {
    let mut found = Vec::new();
    for (path, text) in interface_files() {
        found.extend(found_in(&path, key_line_parts(&path, &text)));
    }
    assert!(
        found.is_empty(),
        "use `controls::keys::KeyLine`: {found:#?}"
    );
}

#[test]
fn only_the_shared_button_writes_the_frame_of_a_button() {
    let mut found = Vec::new();
    for (path, text) in interface_files() {
        found.extend(found_in(&path, frames(&path, &text)));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(LOCALES);
    for folder in std::fs::read_dir(&root).expect("the locales").flatten() {
        for file in std::fs::read_dir(folder.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = file.path();
            let values = framed_values(&source_text(&path));
            found.extend(found_in(&path.display().to_string(), values));
        }
    }
    assert!(
        found.is_empty(),
        "use `controls::button::Button`: {found:#?}"
    );
}

#[test]
fn every_exception_is_still_needed() {
    let files = interface_files();
    let text_of = |file: &str| {
        let found = files.iter().find(|(path, _)| path == file);
        found.map(|(_, text)| text.as_str())
    };
    for (file, reason) in KEY_LINE_FILES.iter().chain(&KEY_NAME_FILES) {
        let text = text_of(file).unwrap_or_default();
        assert!(
            !key_line_parts("", text).is_empty(),
            "{file} ({reason}) needs no exception"
        );
    }
    for (file, literal, reason) in FRAMES {
        let text = text_of(file).unwrap_or_default();
        assert!(
            string_literals(text)
                .iter()
                .any(|(_, found)| found == literal),
            "{file} ({reason}) has no {literal}"
        );
    }
}

#[test]
fn a_key_line_of_its_own_is_found_under_every_name() {
    for code in [
        "let part = Segment::plain(text);",
        "use crate::widgets::footer::{FooterMap, Segment as Part};",
        "use crate::widgets::footer::draw;",
        "use crate::widgets::footer::{\r\n    self, draw as paint,\r\n};",
        "use crate::widgets::{footer::fit_row, focus};",
        "use crate::widgets::footer as row;",
        "footer::draw_to(buf, area, &parts, align, style, ctx)",
        "Paragraph::new(labelled(\"Enter\", &word))",
        "let key = primary_key(Nav::Select);",
        "use crate::input::primary_key as key;",
    ] {
        assert!(!key_line_parts("new.rs", code).is_empty(), "{code}");
    }
    for code in [
        "use crate::widgets::footer::FooterMap;",
        "use crate::widgets::footer::{self, FooterMap};",
        "// Segment::plain is not used here",
        "/// See [`footer::draw`].",
        "let text = \"Segment::plain\";",
        "#[cfg(test)]\r\nmod tests {\r\n    use crate::widgets::footer::Segment;\r\n}",
        "#[cfg(all(test, feature = \"dev\"))]\nmod checks { fn f() { primary_key(a); } }",
        "#[cfg(test)]\r\npub(super) fn wanted(a: [u8; 2]) -> String { keyed(a, b) }",
        "#[cfg(test)]\nuse crate::widgets::footer::{FooterMap, Segment};",
    ] {
        assert_eq!(key_line_parts("new.rs", code), [], "{code}");
    }
}

#[test]
fn a_frame_of_its_own_is_found_in_every_form() {
    for code in [
        r#"let yes = "  [ Yes ]";"#,
        r#"format!("[ {word} ]")"#,
        r#"format!("► {word} ◄")"#,
        r#"format!("> {word} <")"#,
        r#"format!("( {word} )")"#,
        "let a = 1;\r\nlet b = \"[ No ]\";",
    ] {
        assert_eq!(frames("new.rs", code).len(), 1, "{code}");
    }
    for code in [
        r#"format!("[{on}]")"#,
        r#"format!(" ({value})")"#,
        "// the button is \"[ Yes ]\"",
        "let list = [ \"a\", \"b\" ];",
        "#[cfg(test)]\r\nmod tests {\r\n    const A: &str = \"[ Yes ]\";\r\n}",
        "#[cfg(all(test, feature = \"dev\"))]\nmod checks { const A: &str = \"[ Yes ]\"; }",
        "#[cfg(test)]\nconst A: &str = \"[ Yes ]\";",
        "#[cfg(test)]\nfn a() -> &'static str { \"[ Yes ]\" }",
    ] {
        assert_eq!(frames("new.rs", code), [], "{code}");
    }
    assert_eq!(framed_values("# [ a ]\r\nyes = \"[ Yes ]\"\r\n").len(), 1);
    assert_eq!(framed_values("list = [ \"a\" ]\nyes = \"Yes\" # [ b ]"), []);
}
