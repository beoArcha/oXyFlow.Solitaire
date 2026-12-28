//! Tests of the card font builder: registry, glyph files and Python discovery need no Python;
//! the end-to-end test builds a font from two fixture SVGs and is ignored by default.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{
    FontsError, Glyphs, Paths, Source, build, find_python, glyph_sources, probe_python,
    read_registry, run_builder, skipped_by_style, write_glyph_arguments,
};
use crate::test_support::TempDir;

const SVG_HEAD: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 2380\">";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("fonts")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn scratch(name: &str) -> TempDir {
    TempDir::new(&format!("fonts-{name}"))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn glyphs_of(entries: &[(&str, u32)]) -> Glyphs {
    entries
        .iter()
        .map(|(key, code)| ((*key).to_owned(), *code))
        .collect()
}

#[test]
fn test_find_python_takes_first_candidate_that_works() {
    let probed = RefCell::new(Vec::new());
    let found = find_python(|program| {
        probed.borrow_mut().push(program.to_owned());
        program == "python"
    });
    assert_eq!(found.unwrap(), "python");
    assert_eq!(*probed.borrow(), ["python3", "python"]);
}

#[test]
fn test_find_python_names_what_was_tried() {
    let error = find_python(|_| false).unwrap_err();
    assert!(matches!(error, FontsError::NoPython { .. }));
    assert_eq!(
        error.to_string(),
        "no Python 3.11 or newer with fontTools and skia-pathops found; tried `python3`, `python`; \
         install them with `python -m pip install -r xtask/fonts/requirements.txt`"
    );
}

#[test]
fn test_find_python_probe_reports_missing_program_as_not_found() {
    assert!(!probe_python("oxysol-no-such-python-3.11"));
}

#[test]
fn test_glyph_sources_pair_svg_with_registry_and_skip_entries_without_art() {
    let dir = scratch("pair");
    write(
        &dir.path().join("fronts/international/glyphs/spade.svg"),
        SVG_HEAD,
    );
    write(&dir.path().join("backs/lattice/glyphs/tile.svg"), SVG_HEAD);
    let glyphs = glyphs_of(&[
        ("fronts/international/spade", 0xE6BC),
        ("backs/lattice/tile", 0xE6D8),
        ("fronts/international/heart", 0xE6BD),
    ]);

    let sources = glyph_sources(dir.path(), &glyphs).unwrap();

    assert_eq!(sources.files.len(), 2);
    assert_eq!(
        sources.files[0],
        Source {
            key: "fronts/international/spade".to_owned(),
            code: 0xE6BC,
            svg: dir.path().join("fronts/international/glyphs/spade.svg"),
        }
    );
    assert_eq!(sources.skipped, ["fronts/international/heart"]);
}

#[test]
fn test_glyph_sources_name_the_svg_without_registry_entry() {
    let dir = scratch("unregistered");
    write(
        &dir.path().join("fronts/international/glyphs/spade.svg"),
        SVG_HEAD,
    );
    write(&dir.path().join("backs/lattice/glyphs/tile.svg"), SVG_HEAD);
    let glyphs = glyphs_of(&[("fronts/international/spade", 0xE6BC)]);

    let error = glyph_sources(dir.path(), &glyphs).unwrap_err();

    match error {
        FontsError::Glyph { path, reason } => {
            assert!(path.ends_with("tile.svg"), "{}", path.display());
            assert!(reason.contains("backs/lattice/tile"), "{reason}");
        }
        other => panic!("expected a glyph error, got {other:?}"),
    }
}

#[test]
fn test_glyph_sources_expand_mosaic_into_four_corners() {
    let dir = scratch("mosaic");
    write(
        &dir.path().join("backs/ornament/glyphs/mosaic.svg"),
        SVG_HEAD,
    );
    let glyphs = glyphs_of(&[
        ("backs/ornament/mosaic-tl", 0xE6DE),
        ("backs/ornament/mosaic-tr", 0xE6DF),
        ("backs/ornament/mosaic-bl", 0xE6E0),
        ("backs/ornament/mosaic-br", 0xE6E1),
    ]);
    let sources = glyph_sources(dir.path(), &glyphs).unwrap();
    let keys: Vec<&str> = sources
        .files
        .iter()
        .map(|source| source.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "backs/ornament/mosaic-tl",
            "backs/ornament/mosaic-tr",
            "backs/ornament/mosaic-bl",
            "backs/ornament/mosaic-br",
        ]
    );
    assert!(sources.skipped.is_empty());
}

#[test]
fn test_glyph_sources_expand_season_picture_into_two_cells() {
    let dir = scratch("season");
    write(
        &dir.path().join("seasons/easter/glyphs/bunny.svg"),
        SVG_HEAD,
    );
    let glyphs = glyphs_of(&[
        ("seasons/easter/bunny-l", 0xE450),
        ("seasons/easter/bunny-r", 0xE451),
        ("seasons/easter/chick-l", 0xE454),
        ("seasons/easter/chick-r", 0xE455),
        ("backs/easter/tile", 0xE45B),
    ]);

    let sources = glyph_sources(dir.path(), &glyphs).unwrap();

    let found: Vec<(&str, u32)> = sources
        .files
        .iter()
        .map(|source| (source.key.as_str(), source.code))
        .collect();
    assert_eq!(
        found,
        [
            ("seasons/easter/bunny-l", 0xE450),
            ("seasons/easter/bunny-r", 0xE451)
        ]
    );
    let skipped: Vec<(&str, usize)> = skipped_by_style(&sources.skipped).into_iter().collect();
    assert_eq!(skipped, [("backs/easter", 1), ("seasons/easter", 2)]);
}

#[test]
fn test_glyph_sources_reject_file_name_outside_style_guide() {
    let dir = scratch("names");
    write(
        &dir.path().join("fronts/international/glyphs/Spade.svg"),
        SVG_HEAD,
    );
    let error = glyph_sources(dir.path(), &Glyphs::new()).unwrap_err();
    match error {
        FontsError::Glyph { path, reason } => {
            assert!(path.ends_with("Spade.svg"), "{}", path.display());
            assert!(reason.contains("[a-z][a-z0-9-]*"), "{reason}");
        }
        other => panic!("expected a glyph error, got {other:?}"),
    }
}

#[test]
fn test_run_builder_reports_a_python_that_cannot_start() {
    let dir = scratch("spawn");
    let paths = Paths {
        cards: dir.path().join("cards"),
        registry: dir.path().join("codepoints.toml"),
        base: dir.path().join("base.ttf"),
        out: dir.path().join("out.ttf"),
        symbols: dir.path().join("symbols.ttf"),
        preview: dir.path().join("preview.html"),
        script: dir.path().join("build_font.py"),
    };

    let error = run_builder("oxysol-no-such-python-3.11", &paths, &[]).unwrap_err();

    match error {
        FontsError::Spawn { program, .. } => assert_eq!(program, "oxysol-no-such-python-3.11"),
        other => panic!("expected a spawn error, got {other:?}"),
    }
}

#[test]
fn test_glyph_arguments_go_to_a_file_with_one_argument_on_each_line() {
    let dir = scratch("arguments");
    let glyph = Source {
        key: "seasons/kites/kite-l".to_owned(),
        code: 0xE560,
        svg: PathBuf::from("my cards/kite.svg"),
    };

    let path = write_glyph_arguments(&dir.path().join("new/preview.html"), &[glyph]).unwrap();

    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "--glyph\nseasons/kites/kite-l\nE560\nmy cards/kite.svg\n"
    );
}

fn python_or_skip() -> Option<String> {
    find_python(probe_python).ok()
}

fn fixture_paths(out: &Path, symbols: &Path, preview: &Path) -> Paths {
    let root = workspace_root();
    Paths {
        cards: fixtures().join("cards"),
        registry: fixtures().join("codepoints.toml"),
        base: root
            .join("assets")
            .join("fonts")
            .join("base")
            .join("CascadiaMono.ttf"),
        out: out.to_path_buf(),
        symbols: symbols.to_path_buf(),
        preview: preview.to_path_buf(),
        script: root.join("xtask").join("fonts").join("build_font.py"),
    }
}

/// The code points of the character map of a font file, from its format 4 table, which holds
/// everything below U+10000.
fn mapped_codes(font: &[u8]) -> Vec<u32> {
    let word = |at: usize| u32::from(u16::from_be_bytes([font[at], font[at + 1]]));
    let long = |at: usize| ((word(at) << 16) | word(at + 2)) as usize;
    let tables = word(4) as usize;
    let cmap = (0..tables)
        .map(|index| 12 + 16 * index)
        .find(|&record| &font[record..record + 4] == b"cmap")
        .map(|record| long(record + 8))
        .expect("a cmap table");
    let map = (0..word(cmap + 2) as usize)
        .map(|index| cmap + long(cmap + 4 + 8 * index + 4))
        .find(|&map| word(map) == 4)
        .expect("a format 4 map");
    let segment_bytes = word(map + 6) as usize;
    let ends = map + 14;
    let starts = ends + segment_bytes + 2;
    (0..segment_bytes)
        .step_by(2)
        .flat_map(|at| word(starts + at)..=word(ends + at))
        .filter(|&code| code != 0xFFFF)
        .collect()
}

#[test]
fn test_committed_fonts_have_every_drawn_glyph_and_symbols_has_nothing_else() {
    let paths = Paths::workspace(&workspace_root());
    let glyphs = read_registry(&paths.registry).unwrap();
    let sources = glyph_sources(&paths.cards, &glyphs).unwrap();
    let mut drawn: Vec<u32> = sources.files.iter().map(|source| source.code).collect();
    drawn.sort_unstable();

    let symbols = mapped_codes(&fs::read(&paths.symbols).unwrap());
    let mono = mapped_codes(&fs::read(&paths.out).unwrap());

    assert_eq!(symbols, drawn, "run `cargo xtask fonts`");
    assert!(
        drawn.iter().all(|code| mono.contains(code)),
        "run `cargo xtask fonts`"
    );
    assert!(mono.contains(&u32::from('A')));
}

const READ_BACK: &str = "\
import sys
from fontTools.ttLib import TTFont
out = TTFont(sys.argv[1])
base = TTFont(sys.argv[2])
cmap = out.getBestCmap()
names = {r.nameID: r.toUnicode() for r in out['name'].names if r.platformID == 3}
print('glyphs=%d' % len(out.getGlyphOrder()))
print('base_glyphs=%d' % len(base.getGlyphOrder()))
print('e6bc=%s' % cmap.get(0xE6BC))
print('e6d8=%s' % cmap.get(0xE6D8))
print('advances=%d,%d' % (out['hmtx'][cmap[0xE6BC]][0], out['hmtx'][cmap[0xE6D8]][0]))
print('metrics=%d,%d,%d' % (out['head'].unitsPerEm, out['hhea'].ascent, -out['hhea'].descent))
print('family=%s' % names.get(1))
print('cascadia=%s' % any('Cascadia' in names.get(i, '') for i in (1, 2, 3, 4, 6, 16, 17)))
symbols = TTFont(sys.argv[3])
only = symbols.getBestCmap()
print('symbols=%s' % ','.join('%X' % c for c in sorted(only)))
print('symbols_family=%s' % symbols['name'].getDebugName(1))
print('symbols_license=%s' % symbols['name'].getDebugName(13).splitlines()[0])
print('symbols_metrics=%d,%d,%d' % (symbols['head'].unitsPerEm, symbols['hhea'].ascent, -symbols['hhea'].descent))
print('symbols_advances=%s' % ','.join(sorted({str(a) for a, _ in symbols['hmtx'].metrics.values()})))
print('license=%s' % ('SIL Open Font License' in names.get(13, '') or 'OFL' in names.get(14, '')))
print('base_codes_kept=%s' % all(cmap.get(c) == n for c, n in base.getBestCmap().items()))
";

fn read_back(python: &str, out: &Path, base: &Path, symbols: &Path) -> Vec<(String, String)> {
    let output = Command::new(python)
        .arg("-c")
        .arg(READ_BACK)
        .arg(out)
        .arg(base)
        .arg(symbols)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn fact<'a>(facts: &'a [(String, String)], key: &str) -> &'a str {
    facts
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
        .unwrap_or_else(|| panic!("no fact `{key}`"))
}

#[test]
#[ignore = "needs Python 3.11+ with fontTools and skia-pathops; run: cargo test -p xtask -- --ignored fonts"]
fn test_fonts_build_from_fixture_svgs_and_reads_back() {
    let python = python_or_skip().expect("Python 3.11 or newer is required for this test");
    let dir = scratch("e2e");
    let out = dir.path().join("oXySolMono-Regular.ttf");
    let preview = dir.path().join("preview.html");
    let symbols = dir.path().join("oXySolSymbols-Regular.ttf");
    build(&fixture_paths(&out, &symbols, &preview)).unwrap();

    let base = workspace_root().join("assets/fonts/base/CascadiaMono.ttf");
    let facts = read_back(&python, &out, &base, &symbols);
    let base_glyphs: usize = fact(&facts, "base_glyphs").parse().unwrap();
    assert_eq!(fact(&facts, "glyphs"), (base_glyphs + 4).to_string());
    assert_eq!(fact(&facts, "e6bc"), "uniE6BC");
    assert_eq!(fact(&facts, "e6d8"), "uniE6D8");
    assert_eq!(fact(&facts, "advances"), "1200,1200");
    assert_eq!(fact(&facts, "metrics"), "2048,1900,480");
    assert_eq!(fact(&facts, "family"), "oXySol Mono");
    assert_eq!(fact(&facts, "cascadia"), "False");
    assert_eq!(fact(&facts, "base_codes_kept"), "True");
    assert_eq!(fact(&facts, "license"), "True");
    assert_eq!(fact(&facts, "symbols"), "E40A,E40B,E6BC,E6D8");
    assert_eq!(fact(&facts, "symbols_family"), "oXySol Symbols");
    assert_eq!(fact(&facts, "symbols_license"), "MIT License");
    assert_eq!(fact(&facts, "symbols_metrics"), "2048,1900,480");
    assert_eq!(fact(&facts, "symbols_advances"), "1200");

    let page = fs::read_to_string(&preview).unwrap();
    assert!(page.contains("&#xE6BC;") && page.contains("oXySol Mono"));

    let again = dir.path().join("again.ttf");
    let symbols_again = dir.path().join("again-symbols.ttf");
    let preview_again = dir.path().join("again.html");
    build(&fixture_paths(&again, &symbols_again, &preview_again)).unwrap();
    assert_eq!(
        fs::read(&symbols).unwrap(),
        fs::read(&symbols_again).unwrap()
    );
    assert_eq!(fs::read(&out).unwrap(), fs::read(&again).unwrap());
}

#[test]
#[ignore = "needs Python 3.11+ with fontTools and skia-pathops; run: cargo test -p xtask -- --ignored fonts"]
fn test_fonts_invalid_svg_fails_and_names_file_and_rule() {
    let python = python_or_skip().expect("Python 3.11 or newer is required for this test");
    let dir = scratch("invalid");
    write(
        &dir.path().join("fronts/international/glyphs/spade.svg"),
        &format!("{SVG_HEAD}<rect x=\"0\" y=\"0\" width=\"10\" height=\"10\"/></svg>"),
    );
    let output = run_script(
        &python,
        dir.path(),
        &dir.path().join("fronts/international/glyphs/spade.svg"),
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("spade.svg"), "{stderr}");
    assert!(
        stderr.contains("only <path> elements are allowed, found <rect>"),
        "{stderr}"
    );
}

fn run_script(python: &str, dir: &Path, svg: &Path) -> std::process::Output {
    let root = workspace_root();
    Command::new(python)
        .arg(root.join("xtask/fonts/build_font.py"))
        .arg("--base")
        .arg(root.join("assets/fonts/base/CascadiaMono.ttf"))
        .arg("--out")
        .arg(dir.join("out.ttf"))
        .arg("--symbols")
        .arg(dir.join("symbols.ttf"))
        .arg("--preview")
        .arg(dir.join("preview.html"))
        .arg("--glyph")
        .arg("fronts/international/spade")
        .arg("E6BC")
        .arg(svg)
        .output()
        .unwrap()
}

#[test]
#[ignore = "needs Python 3.11+ with fontTools and skia-pathops; run: cargo test -p xtask -- --ignored fonts"]
fn test_fonts_doctype_or_entity_fails_and_names_file_and_rule() {
    let python = python_or_skip().expect("Python 3.11 or newer is required for this test");
    let documents = [
        (
            format!("<!DOCTYPE svg [<!ENTITY a \"M0 0\">]>\n{SVG_HEAD}</svg>"),
            "DOCTYPE",
        ),
        (format!("<!doctype svg>\n{SVG_HEAD}</svg>"), "DOCTYPE"),
        (format!("<!ENTITY a \"M0 0\">\n{SVG_HEAD}</svg>"), "ENTITY"),
    ];
    for (document, declaration) in documents {
        let dir = scratch("doctype");
        let svg = dir.path().join("fronts/international/glyphs/spade.svg");
        write(&svg, &document);
        let output = run_script(&python, dir.path(), &svg);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
        assert!(stderr.contains("spade.svg"), "{stderr}");
        assert!(stderr.contains(declaration), "{stderr}");
        assert!(!dir.path().join("out.ttf").exists());
    }
}
