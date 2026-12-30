//! Tests of the export: goldens per family, the JSON/TOML round trip, the player
//! view's masking of hidden cards, and the replay of a full export. One behaviour per test.

use std::collections::HashSet;
use std::path::PathBuf;

use oxysol_core::notation::{card_code, read_move};
use oxysol_core::{
    Card, CardId, Catalog, DrawCount, FreeCellRules, GameOptions, MonteCarloRules, Move, PileRef,
    PileSnapshot, PyramidRules, Rank, Session, StockPasses, StockStatus, Suit, TableCard, Variant,
};

use super::build::{Input, build_from};
use super::rules::rules_for;
use super::{Export, FileExporter, Format, View, export};

const SEED: u64 = 42;

/// One variant per family of the standard catalog: the first of each family, named by the
/// family's key without the underscore (the base name of its golden files).
fn families() -> Vec<(String, Variant)> {
    Catalog::STANDARD
        .families()
        .map(|family| {
            let variant = Catalog::STANDARD
                .variants_of(family)
                .next()
                .expect("every family has a variant");
            (family.key().replace('_', ""), variant)
        })
        .collect()
}

fn fresh(variant: Variant) -> Session {
    Session::new(variant, SEED)
}

#[test]
fn the_exporter_writes_the_bytes_of_the_pure_export_into_its_folder() {
    use oxysol_tui::{ExportFormat, ExportRequest, ExportView, Exporter, Zone};

    let session = fresh(Variant::Klondike(DrawCount::One));
    let dir = tempfile::tempdir().expect("temporary folder");
    let mut exporter = FileExporter::new(dir.path(), Zone::Utc);
    let shown = exporter
        .export(ExportRequest {
            session: &session,
            view: ExportView::Player,
            format: ExportFormat::Json,
            elapsed_seconds: 0,
        })
        .expect("the export is written");
    let name = shown.rsplit('/').next().unwrap_or_default();
    assert!(
        name.starts_with("klondike_one-") && name.ends_with(".json"),
        "{shown}"
    );
    assert!(shown.contains("snapshots/"), "{shown}");
    let written = std::fs::read_to_string(dir.path().join("snapshots").join(name))
        .expect("the file is readable");
    let expected = export(&session, View::Player, Format::Json, 0).expect("the export is made");
    assert_eq!(written, expected);
    assert!(written.contains("XX"), "the player view masks hidden cards");
    assert!(!written.contains("\"seed\""), "the player view has no seed");
}

fn played(variant: Variant, moves: usize) -> Session {
    let mut session = fresh(variant);
    for _ in 0..moves {
        let Some(mv) = session.game().legal_moves().first().copied() else {
            break;
        };
        if session.apply(mv).is_err() {
            break;
        }
    }
    session
}

fn parse_json(text: &str) -> Export {
    serde_json::from_str(text).unwrap()
}

fn parse_toml(text: &str) -> Export {
    toml::from_str(text).unwrap()
}

fn golden_path(family: &str, extension: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/snapshot/tests/golden")
        .join(format!("{family}.{extension}"))
}

#[test]
fn golden_files_match_the_player_export_of_each_family() {
    let update = std::env::var("OXYSOL_UPDATE_GOLDEN").is_ok_and(|value| value == "1");
    for (family, variant) in families() {
        let session = fresh(variant);
        for (format, extension) in [(Format::Json, "json"), (Format::Toml, "toml")] {
            let generated = export(&session, View::Player, format, 0).unwrap();
            let path = golden_path(&family, extension);
            if update {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(&path, &generated).unwrap();
            }
            let golden = std::fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n");
            assert_eq!(generated, golden, "{family}.{extension}");
        }
    }
}

#[test]
fn json_and_toml_read_back_to_the_same_export() {
    for (_, variant) in families() {
        let session = played(variant, 2);
        let json = export(&session, View::Player, Format::Json, 0).unwrap();
        let toml = export(&session, View::Player, Format::Toml, 0).unwrap();
        assert_eq!(parse_json(&json), parse_toml(&toml), "{variant:?}");
    }
}

#[test]
fn same_game_gives_the_same_bytes() {
    for (_, variant) in families() {
        let session = played(variant, 2);
        for format in [Format::Json, Format::Toml] {
            assert_eq!(
                export(&session, View::Full, format, 0).unwrap(),
                export(&session, View::Full, format, 0).unwrap(),
                "{variant:?}"
            );
        }
    }
}

fn table_card(rank: Rank, suit: Suit, face_up: bool) -> TableCard {
    TableCard {
        card: Card {
            id: CardId(0),
            suit,
            rank,
        },
        face_up,
    }
}

fn pipe(pile: PileRef, cards: Vec<TableCard>) -> PileSnapshot {
    PileSnapshot { pile, cards }
}

fn fabricated_input(piles: &[PileSnapshot], seed: u64) -> Input<'_> {
    Input {
        variant: Variant::Klondike(DrawCount::One),
        options: GameOptions::DEFAULT,
        elapsed_seconds: 0,
        piles,
        legal_moves: &[Move::Stock],
        stock_status: Some(StockStatus {
            recycles: 0,
            recycles_left: None,
            deals_left: None,
        }),
        seed,
        played: &[],
    }
}

#[test]
fn two_tables_differing_only_in_hidden_cards_give_the_same_player_export() {
    let piles_a = vec![
        pipe(
            PileRef::Stock,
            vec![
                table_card(Rank::Ace, Suit::Spades, false),
                table_card(Rank::Two, Suit::Spades, false),
            ],
        ),
        pipe(
            PileRef::Tableau(0),
            vec![
                table_card(Rank::Three, Suit::Hearts, false),
                table_card(Rank::Four, Suit::Clubs, true),
            ],
        ),
    ];
    let piles_b = vec![
        pipe(
            PileRef::Stock,
            vec![
                table_card(Rank::King, Suit::Spades, false),
                table_card(Rank::Queen, Suit::Spades, false),
            ],
        ),
        pipe(
            PileRef::Tableau(0),
            vec![
                table_card(Rank::Five, Suit::Diamonds, false),
                table_card(Rank::Four, Suit::Clubs, true),
            ],
        ),
    ];
    let export_a = build_from(&fabricated_input(&piles_a, 1), View::Player);
    let export_b = build_from(&fabricated_input(&piles_b, 2), View::Player);
    assert_eq!(export_a, export_b);
    assert_eq!(
        serde_json::to_string(&export_a).unwrap(),
        serde_json::to_string(&export_b).unwrap()
    );
}

#[test]
fn player_export_of_a_real_klondike_deal_contains_no_hidden_card_code() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    let hidden: HashSet<String> = session
        .game()
        .piles()
        .iter()
        .flat_map(|pile| {
            pile.cards.iter().filter_map(move |card| {
                if pile.pile == PileRef::Stock || !card.face_up {
                    Some(card_code(card.card))
                } else {
                    None
                }
            })
        })
        .collect();
    for format in [Format::Json, Format::Toml] {
        let text = export(&session, View::Player, format, 0).unwrap();
        for token in text.split(|character: char| !character.is_ascii_alphanumeric()) {
            assert!(
                !(is_card_code(token) && hidden.contains(token)),
                "hidden card {token} in the player export"
            );
        }
    }
}

fn is_card_code(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 2
        && matches!(bytes[0], b'A' | b'2'..=b'9' | b'T' | b'J' | b'Q' | b'K')
        && matches!(bytes[1], b'S' | b'H' | b'D' | b'C')
}

#[test]
fn player_stock_gives_only_its_count() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    let text = export(&session, View::Player, Format::Json, 0).unwrap();
    let stock = parse_json(&text)
        .piles
        .into_iter()
        .find(|pile| pile.code == "S")
        .unwrap();
    assert_eq!(stock.count, Some(24));
    assert!(stock.cards.is_empty());
}

#[test]
fn pyramid_stock_top_is_visible_in_the_player_view() {
    let session = fresh(Variant::Pyramid(PyramidRules::Relaxed));

    let player = parse_json(&export(&session, View::Player, Format::Json, 0).unwrap());

    let stock = player.piles.iter().find(|pile| pile.code == "S").unwrap();
    assert_eq!(stock.cards, vec!["TC".to_owned()]);
    assert_eq!(stock.count, Some(24));
}

#[test]
fn full_view_counts_the_face_down_cards_of_a_pile() {
    let session = fresh(Variant::Klondike(DrawCount::One));

    let full = parse_json(&export(&session, View::Full, Format::Json, 0).unwrap());

    let face_down: Vec<Option<usize>> = full
        .piles
        .iter()
        .filter(|pile| pile.code.starts_with('T'))
        .map(|pile| pile.face_down)
        .collect();
    assert_eq!(
        face_down,
        vec![None, Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]
    );
}

#[test]
fn face_down_cards_always_lie_below_the_face_up_ones() {
    let sessions = Variant::ALL
        .iter()
        .flat_map(|&variant| [fresh(variant), played(variant, 40)]);

    let misplaced: Vec<String> = sessions
        .flat_map(|session| {
            let variant = session.variant();
            session
                .game()
                .piles()
                .into_iter()
                .filter(|pile| {
                    pile.cards
                        .iter()
                        .skip_while(|card| !card.face_up)
                        .any(|card| !card.face_up)
                })
                .map(move |pile| format!("{variant:?} {:?}", pile.pile))
                .collect::<Vec<_>>()
        })
        .collect();

    assert!(misplaced.is_empty(), "{misplaced:?}");
}

#[test]
fn player_view_has_no_seed_and_no_moves() {
    let session = played(Variant::Klondike(DrawCount::One), 2);
    for format in [Format::Json, Format::Toml] {
        let text = export(&session, View::Player, format, 0).unwrap();
        let parsed = if format == Format::Json {
            parse_json(&text)
        } else {
            parse_toml(&text)
        };
        assert_eq!(parsed.seed, None, "{format:?}");
        assert_eq!(parsed.moves, None, "{format:?}");
    }
}

#[test]
fn full_moves_replay_from_the_seed_to_the_same_state() {
    for variant in [
        Variant::Klondike(DrawCount::One),
        Variant::FreeCell(FreeCellRules::Classic),
        Variant::Pyramid(PyramidRules::Relaxed),
        Variant::Golf,
    ] {
        let session = played(variant, 3);
        let text = export(&session, View::Full, Format::Json, 0).unwrap();
        let exported = parse_json(&text);
        let seed: u64 = exported.seed.as_deref().unwrap().parse().unwrap();
        let codes = exported.moves.clone().unwrap();
        assert!(!codes.is_empty(), "{variant:?} played no moves");
        let mut restored = Session::with_options(variant, seed, exported.options);
        for code in &codes {
            let mv = read_move(variant, code).unwrap();
            restored.apply(mv).unwrap();
        }
        assert_eq!(
            restored.game().piles(),
            session.game().piles(),
            "{variant:?}"
        );
    }
}

#[test]
fn every_variant_has_a_rules_text() {
    for variant in Variant::DEFINED {
        assert!(
            !rules_for(variant).trim().is_empty(),
            "{variant:?} has no rules text"
        );
    }
}

#[test]
fn monte_carlo_json_snapshot_masks_stock_and_replays_over_closing_gaps() {
    let variant = Variant::MonteCarlo(MonteCarloRules::Classic);
    let mut session = fresh(variant);
    let player_json = export(&session, View::Player, Format::Json, 0).expect("player JSON exports");
    let player_toml = export(&session, View::Player, Format::Toml, 0).expect("player TOML exports");
    let player = parse_json(&player_json);
    assert_eq!(player, parse_toml(&player_toml));
    assert_eq!(player.game, "monte_carlo");
    assert_eq!(player.seed, None);
    assert_eq!(player.moves, None);
    assert_eq!(player.piles.len(), 27);
    assert_eq!(player.piles[0].code, "S");
    assert_eq!(player.piles[0].count, Some(27));
    assert!(player.piles[0].cards.is_empty());
    assert_eq!(player.piles[1].code, "F1");
    assert!(player.piles[1].cards.is_empty());
    assert_eq!(player.piles[2].code, "T1");
    assert_eq!(player.piles[2].cards, vec!["7C"]);
    assert!(player.legal_moves.contains(&"T3-T8".to_owned()));

    assert_eq!(
        session.apply(Move::Remove {
            first: PileRef::Tableau(2),
            second: Some(PileRef::Tableau(7)),
        }),
        Ok(())
    );
    assert_eq!(session.apply(Move::Stock), Ok(()));

    let full_json = export(&session, View::Full, Format::Json, 15).expect("full JSON exports");
    let full = parse_json(&full_json);
    assert_eq!(full.seed.as_deref(), Some("42"));
    assert_eq!(
        full.moves.as_deref(),
        Some(&["T3-T8".to_owned(), "S".to_owned()][..])
    );
    assert_eq!(full.counters.moves, 2);
    assert_eq!(full.counters.elapsed_seconds, 15);
    assert_eq!(full.counters.recycles, Some(0));
    assert_eq!(full.counters.recycles_left, Some(0));
    assert_eq!(full.counters.deals_left, None);

    let mut replayed = Session::with_options(variant, SEED, full.options);
    for code in full.moves.as_deref().unwrap_or_default() {
        let mv = read_move(variant, code).expect("move code parses");
        assert_eq!(replayed.apply(mv), Ok(()));
    }
    assert_eq!(replayed.game().piles(), session.game().piles());
}

#[test]
fn nestor_json_snapshot_exports_all_piles_and_replays() {
    let variant = Variant::Nestor;
    let mut session = fresh(variant);
    let player_json = export(&session, View::Player, Format::Json, 0).expect("player JSON exports");
    let player_toml = export(&session, View::Player, Format::Toml, 0).expect("player TOML exports");
    let player = parse_json(&player_json);
    assert_eq!(player, parse_toml(&player_toml));
    assert_eq!(player.game, "nestor");
    assert_eq!(player.seed, None);
    assert_eq!(player.moves, None);
    assert_eq!(player.piles.len(), 13);
    assert_eq!(player.piles[0].code, "F1");
    assert!(player.piles[0].cards.is_empty());
    assert_eq!(player.piles[1].code, "T1");
    assert_eq!(player.piles[1].cards.len(), 6);
    assert_eq!(player.piles[9].code, "R1");
    assert_eq!(player.piles[9].cards, vec!["9H"]);
    assert!(player.legal_moves.contains(&"T3-T8".to_owned()));
    assert!(player.legal_moves.contains(&"R1-R3".to_owned()));

    assert_eq!(
        session.apply(Move::Remove {
            first: PileRef::Tableau(2),
            second: Some(PileRef::Tableau(7)),
        }),
        Ok(())
    );
    assert_eq!(
        session.apply(Move::Remove {
            first: PileRef::Cell(0),
            second: Some(PileRef::Cell(2)),
        }),
        Ok(())
    );

    let full_json = export(&session, View::Full, Format::Json, 9).expect("full JSON exports");
    let full = parse_json(&full_json);
    assert_eq!(full.seed.as_deref(), Some("42"));
    assert_eq!(
        full.moves.as_deref(),
        Some(&["T3-T8".to_owned(), "R1-R3".to_owned()][..])
    );
    assert_eq!(full.counters.moves, 2);
    assert_eq!(full.counters.elapsed_seconds, 9);
    assert_eq!(full.counters.recycles, None);
    assert_eq!(full.counters.recycles_left, None);
    assert_eq!(full.counters.deals_left, None);

    let mut replayed = Session::with_options(variant, SEED, full.options);
    for code in full.moves.as_deref().unwrap_or_default() {
        let mv = read_move(variant, code).expect("move code parses");
        assert_eq!(replayed.apply(mv), Ok(()));
    }
    assert_eq!(replayed.game().piles(), session.game().piles());
}

#[test]
fn the_guide_is_embedded_in_every_export() {
    let session = fresh(Variant::Golf);
    let text = export(&session, View::Player, Format::Json, 0).unwrap();
    assert!(!parse_json(&text).guide.trim().is_empty());
}

#[test]
fn json_fields_follow_the_order_of_p8_34() {
    let session = Session::with_options(
        Variant::Klondike(DrawCount::One),
        SEED,
        GameOptions {
            klondike_passes: StockPasses::Three,
            ..GameOptions::DEFAULT
        },
    );
    let text = export(&session, View::Full, Format::Json, 0).unwrap();
    let keys = [
        "\"format\"",
        "\"game\"",
        "\"options\"",
        "\"view\"",
        "\"counters\"",
        "\"piles\"",
        "\"legal_moves\"",
        "\"rules\"",
        "\"guide\"",
        "\"seed\"",
        "\"moves\"",
    ];
    let mut at = 0;
    for key in keys {
        let found = text[at..].find(key).map(|offset| at + offset);
        assert!(found.is_some(), "{key} missing or out of order");
        at = found.unwrap() + key.len();
    }
}

#[test]
fn toml_leaves_absent_values_out() {
    let session = played(Variant::Klondike(DrawCount::One), 1);
    let text = export(&session, View::Player, Format::Toml, 0).unwrap();
    for line in text.lines() {
        assert!(!line.starts_with("seed ="), "{line}");
        assert!(!line.starts_with("moves = ["), "{line}");
        assert!(!line.starts_with("recycles_left"), "{line}");
    }
}

#[test]
fn options_are_always_present() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    let json = export(&session, View::Player, Format::Json, 0).unwrap();
    assert!(json.contains("\"options\""));
    assert_eq!(parse_json(&json).options, GameOptions::DEFAULT);
    let toml = export(&session, View::Player, Format::Toml, 0).unwrap();
    assert!(toml.contains("[options]"));
}

#[test]
fn seed_is_a_decimal_string_in_the_full_view() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    let json = export(&session, View::Full, Format::Json, 0).unwrap();
    assert!(json.contains("\"seed\": \"42\""));
    let toml = export(&session, View::Full, Format::Toml, 0).unwrap();
    assert!(toml.contains("seed = \"42\""));
}

#[test]
fn export_uses_lf_line_endings_only() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    for format in [Format::Json, Format::Toml] {
        let text = export(&session, View::Full, format, 0).unwrap();
        assert!(!text.contains('\r'), "{format:?}");
    }
}

#[test]
fn elapsed_seconds_is_always_in_the_counters() {
    let session = fresh(Variant::Klondike(DrawCount::One));
    for format in [Format::Json, Format::Toml] {
        let text = export(&session, View::Player, format, 7).unwrap();
        let parsed = if format == Format::Json {
            parse_json(&text)
        } else {
            parse_toml(&text)
        };
        assert_eq!(parsed.counters.elapsed_seconds, 7, "{format:?}");
    }
}
