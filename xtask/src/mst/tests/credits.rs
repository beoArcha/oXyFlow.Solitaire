use std::collections::BTreeSet;
use std::fs;

use serde::Deserialize;

use super::super::manifest::MANIFEST_REL_PATH;
use crate::check::workspace_root;

const CREDITS_REL_PATH: &str = "assets/audio/credits.toml";
const CREDITS_VERSION: u32 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Credits {
    version: u32,
    piece: Vec<Piece>,
}

#[derive(Deserialize)]
#[serde(tag = "origin", rename_all = "kebab-case", deny_unknown_fields)]
enum Piece {
    Own {
        id: String,
    },
    FolkTune(Tune),
    Traditional(Tune),
    Composer {
        id: String,
        work: String,
        arrangement: Option<String>,
        theme: Option<String>,
        composer: Person,
        composed: Option<Date>,
        first_print: Option<Date>,
        note: Option<String>,
        sources: Vec<Source>,
    },
    Attributed {
        id: String,
        work: String,
        arrangement: Option<String>,
        theme: Option<String>,
        composer: Person,
        composed: Option<Date>,
        first_print: Option<Date>,
        note: String,
        sources: Vec<Source>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tune {
    id: String,
    work: String,
    arrangement: Option<String>,
    theme: Option<String>,
    country: String,
    first_print: Option<Date>,
    first_recording: Option<Date>,
    note: Option<String>,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Person {
    name: String,
    born: Option<u16>,
    died: Option<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Date {
    year: u16,
    #[serde(default, rename = "precision")]
    _precision: Precision,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Precision {
    #[default]
    Exact,
    About,
    By,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    #[serde(rename = "use")]
    usage: SourceUse,
    title: String,
    url: Option<String>,
}

#[derive(PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SourceUse {
    Melody,
    Facts,
}

#[derive(Deserialize)]
struct Manifest {
    sound: Vec<Sound>,
}

#[derive(Deserialize)]
struct Sound {
    id: String,
    kind: String,
}

impl Piece {
    fn id(&self) -> &str {
        match self {
            Self::Own { id } | Self::Composer { id, .. } | Self::Attributed { id, .. } => id,
            Self::FolkTune(tune) | Self::Traditional(tune) => &tune.id,
        }
    }

    fn problems(&self) -> Vec<&'static str> {
        match self {
            Self::Own { .. } => Vec::new(),
            Self::FolkTune(tune) | Self::Traditional(tune) => tune.problems(),
            Self::Composer {
                work,
                arrangement,
                theme,
                composer,
                composed,
                first_print,
                note,
                sources,
                ..
            } => {
                let mut found = borrowed_problems(
                    work,
                    arrangement.as_deref(),
                    theme.as_deref(),
                    [composed, first_print],
                    note.as_deref(),
                    sources,
                );
                found.extend(person_problem(composer));
                found
            }
            Self::Attributed {
                work,
                arrangement,
                theme,
                composer,
                composed,
                first_print,
                note,
                sources,
                ..
            } => {
                let mut found = borrowed_problems(
                    work,
                    arrangement.as_deref(),
                    theme.as_deref(),
                    [composed, first_print],
                    Some(note),
                    sources,
                );
                found.extend(person_problem(composer));
                found
            }
        }
    }
}

impl Tune {
    fn problems(&self) -> Vec<&'static str> {
        let mut found = borrowed_problems(
            &self.work,
            self.arrangement.as_deref(),
            self.theme.as_deref(),
            [&self.first_print, &self.first_recording],
            self.note.as_deref(),
            &self.sources,
        );
        if !has_country_shape(&self.country) {
            found.push("the country is not an ISO 3166 code");
        }
        found
    }
}

/// Two letters of ISO 3166-1, or these with a part of one to three letters or digits of ISO 3166-2.
fn has_country_shape(code: &str) -> bool {
    let (country, part) = code
        .split_once('-')
        .map_or((code, None), |(country, part)| (country, Some(part)));
    let is_part = |part: &str| {
        (1..=3).contains(&part.len())
            && part
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    };
    country.len() == 2
        && country.bytes().all(|byte| byte.is_ascii_uppercase())
        && part.is_none_or(is_part)
}

fn borrowed_problems(
    work: &str,
    arrangement: Option<&str>,
    theme: Option<&str>,
    dates: [&Option<Date>; 2],
    note: Option<&str>,
    sources: &[Source],
) -> Vec<&'static str> {
    let has_link = |url: &String| url.starts_with("https://");
    let rules = [
        (work.trim().is_empty(), "the work is empty"),
        (
            arrangement.is_some_and(|text| text.trim().is_empty()),
            "the arrangement is empty",
        ),
        (
            theme.is_some_and(|text| text.trim().is_empty()),
            "the theme is empty",
        ),
        (
            note.is_some_and(|text| text.trim().is_empty()),
            "the note is empty",
        ),
        (
            dates.iter().all(|date| date.is_none()) && note.is_none(),
            "a piece without a year needs a note",
        ),
        (
            dates.into_iter().flatten().any(|date| date.year == 0),
            "a year is 0",
        ),
        (
            !sources
                .iter()
                .any(|source| source.usage == SourceUse::Melody),
            "no source of the melody",
        ),
        (
            sources.iter().any(|source| source.title.trim().is_empty()),
            "a source has no title",
        ),
        (
            !sources.iter().any(|source| source.url.is_some()),
            "no source has a link",
        ),
        (
            !sources
                .iter()
                .filter_map(|source| source.url.as_ref())
                .all(has_link),
            "a link is not https",
        ),
    ];
    rules
        .into_iter()
        .filter_map(|(broken, message)| broken.then_some(message))
        .collect()
}

fn person_problem(person: &Person) -> Option<&'static str> {
    let reversed = matches!((person.born, person.died), (Some(born), Some(died)) if born >= died);
    let has_year_zero = person.born == Some(0) || person.died == Some(0);
    (person.name.trim().is_empty() || reversed || has_year_zero)
        .then_some("the composer has no name or wrong years of life")
}

fn parse_piece(fields: &str) -> Result<Piece, toml::de::Error> {
    let mut credits: Credits = toml::from_str(&format!("version = 1\n[[piece]]\n{fields}"))?;
    Ok(credits.piece.remove(0))
}

#[test]
fn every_music_and_win_piece_has_exactly_one_credit() {
    let repo = workspace_root().unwrap();
    let manifest_text = fs::read_to_string(repo.join(MANIFEST_REL_PATH)).unwrap();
    let manifest: Manifest = toml::from_str(&manifest_text).unwrap();
    let credits_text = fs::read_to_string(repo.join(CREDITS_REL_PATH)).unwrap();

    let credits: Credits = toml::from_str(&credits_text).unwrap();

    let expected: BTreeSet<&str> = manifest
        .sound
        .iter()
        .filter(|sound| matches!(sound.kind.as_str(), "music" | "win"))
        .map(|sound| sound.id.as_str())
        .collect();
    let credited: BTreeSet<&str> = credits.piece.iter().map(Piece::id).collect();
    assert_eq!(credits.version, CREDITS_VERSION);
    assert_eq!(
        credited, expected,
        "credits.toml and manifest.toml name different pieces"
    );
    assert_eq!(
        credits.piece.len(),
        credited.len(),
        "a piece has two credits"
    );
}

#[test]
fn every_credit_has_the_fields_of_its_origin() {
    let repo = workspace_root().unwrap();
    let text = fs::read_to_string(repo.join(CREDITS_REL_PATH)).unwrap();

    let credits: Credits = toml::from_str(&text).unwrap();

    let problems: Vec<String> = credits
        .piece
        .iter()
        .flat_map(|piece| {
            let id = piece.id();
            piece
                .problems()
                .into_iter()
                .map(move |text| format!("{id}: {text}"))
        })
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_missing_or_foreign_field_does_not_parse() {
    let cases = [
        (
            "own piece with a work",
            "id = 'a'\norigin = 'own'\nwork = 'x'",
        ),
        (
            "own piece with an arrangement",
            "id = 'a'\norigin = 'own'\narrangement = 'waltz'",
        ),
        (
            "own piece with a theme",
            "id = 'a'\norigin = 'own'\ntheme = 'sample_tune'",
        ),
        (
            "folk tune without a country",
            "id = 'a'\norigin = 'folk-tune'\nwork = 'x'\nsources = []",
        ),
        (
            "composer without a person",
            "id = 'a'\norigin = 'composer'\nwork = 'x'\nsources = []",
        ),
        (
            "attribution without a note",
            "id = 'a'\norigin = 'attributed'\nwork = 'x'\ncomposer = { name = 'N' }\nsources = []",
        ),
        (
            "folk tune with a composer",
            "id = 'a'\norigin = 'folk-tune'\nwork = 'x'\ncountry = 'PL'\ncomposer = { name = 'N' }\nsources = []",
        ),
        (
            "composer with a country",
            "id = 'a'\norigin = 'composer'\nwork = 'x'\ncomposer = { name = 'N' }\ncountry = 'PL'\nsources = []",
        ),
        (
            "attribution with a first recording",
            "id = 'a'\norigin = 'attributed'\nwork = 'x'\ncomposer = { name = 'N' }\nnote = 'n'\nfirst_recording = { year = 1900 }\nsources = []",
        ),
        ("unknown origin", "id = 'a'\norigin = 'guess'"),
    ];

    for (name, fields) in cases {
        assert!(parse_piece(fields).is_err(), "{name}");
    }
}

#[test]
fn an_empty_arrangement_is_reported_and_a_named_one_is_accepted() {
    let source = "sources = [{ use = 'melody', title = 't', url = 'https://example.org' }]";
    let base_cases = [
        format!(
            "id = 'a'\norigin = 'folk-tune'\nwork = 'x'\ncountry = 'PL'\nfirst_print = {{ year = 1900 }}\n{source}"
        ),
        format!(
            "id = 'a'\norigin = 'traditional'\nwork = 'x'\ncountry = 'PL'\nfirst_print = {{ year = 1900 }}\n{source}"
        ),
        format!(
            "id = 'a'\norigin = 'composer'\nwork = 'x'\ncomposer = {{ name = 'N' }}\nfirst_print = {{ year = 1900 }}\n{source}"
        ),
        format!(
            "id = 'a'\norigin = 'attributed'\nwork = 'x'\ncomposer = {{ name = 'N' }}\nnote = 'n'\n{source}"
        ),
    ];

    for base in &base_cases {
        for empty in ["''", "'   '"] {
            let problems = parse_piece(&format!("{base}\narrangement = {empty}"))
                .unwrap()
                .problems();
            assert_eq!(problems, ["the arrangement is empty"], "{base}");
        }
        let problems = parse_piece(&format!("{base}\narrangement = 'waltz'"))
            .unwrap()
            .problems();
        assert!(problems.is_empty(), "{problems:?}");
    }
}

#[test]
fn a_borrowed_piece_without_evidence_is_reported() {
    let fields = "id = 'a'\norigin = 'traditional'\nwork = 'x'\ncountry = 'ES'\nsources = []";

    let problems = parse_piece(fields).unwrap().problems();

    assert_eq!(
        problems,
        [
            "a piece without a year needs a note",
            "no source of the melody",
            "no source has a link",
        ]
    );
}

#[test]
fn an_attribution_with_a_note_and_a_source_has_no_problems() {
    let fields = "id = 'a'\norigin = 'attributed'\nwork = 'x'\ncomposer = { name = 'N' }\nnote = 'n'\nsources = [{ use = 'melody', title = 't', url = 'https://example.org' }]";

    let problems = parse_piece(fields).unwrap().problems();

    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_year_of_life_that_is_0_is_reported() {
    for years in ["born = 0", "died = 0", "born = 0, died = 1900"] {
        let person: Person =
            toml::from_str(&format!("name = 'N'\n{}", years.replace(", ", "\n"))).unwrap();

        assert!(person_problem(&person).is_some(), "{years}");
    }
}

#[test]
fn only_the_shape_of_an_iso_code_is_a_country() {
    for code in ["PL", "GB-SCT", "GB-WLS", "AT-5"] {
        assert!(has_country_shape(code), "{code}");
    }
    for code in [
        "", "P", "pl", "POL", "Poland", "GB-", "GB-sct", "GB-SCOT", "GB-A-B",
    ] {
        assert!(!has_country_shape(code), "{code}");
    }
}
