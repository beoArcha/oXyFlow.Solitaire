use ratatui::style::{Modifier, Style};

use super::*;
use crate::i18n::{Locale, load_catalog};

#[test]
fn ascii_set_is_pure_ascii() {
    let glyphs = Glyphs::new(GlyphMode::Ascii);
    let all = glyphs.suits.iter().chain([
        &glyphs.focus_left,
        &glyphs.focus_right,
        &glyphs.selected,
        &glyphs.target,
        &glyphs.hint_source,
        &glyphs.hint_target,
        &glyphs.recycle,
        &glyphs.spent,
        &glyphs.face_down,
        &glyphs.aura_focus,
        &glyphs.aura_carry,
        &glyphs.aura_target,
        &glyphs.edge,
        &glyphs.scroll_track,
        &glyphs.scroll_thumb,
        &glyphs.entry_on,
        &glyphs.entry_off,
        &glyphs.proof_winnable,
        &glyphs.proof_unwinnable,
        &glyphs.proof_unknown,
        &glyphs.proof_unchecked,
        &glyphs.title_separator,
        &glyphs.star,
        &glyphs.favourite,
        &glyphs.saved,
        &glyphs.achievement_unearned,
    ]);
    for text in all {
        assert!(text.is_ascii(), "{text}");
    }
}

#[test]
fn the_proof_marks_differ_in_both_sets() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        let marks = [
            glyphs.proof_winnable,
            glyphs.proof_unwinnable,
            glyphs.proof_unknown,
            glyphs.proof_unchecked,
        ];
        for (index, mark) in marks.iter().enumerate() {
            assert!(!mark.is_empty());
            assert!(marks[index + 1..].iter().all(|other| other != mark));
        }
    }
}

#[test]
fn the_winnable_sign_uses_the_card_fonts_check_mark_in_font_mode() {
    use crate::solver::Proof;

    let unicode = Glyphs::new(GlyphMode::Unicode);
    let font = Glyphs::styled(GlyphMode::Font, "international", "lattice");
    let ascii = Glyphs::new(GlyphMode::Ascii);
    assert!(font.font);
    assert_eq!(unicode.proof_mark(Some(Proof::Winnable)), "√");
    assert_eq!(font.proof_mark(Some(Proof::Winnable)), "✓");
    assert_eq!(ascii.proof_mark(Some(Proof::Winnable)), "+");
    assert!(!is_wgl4('✓'));
}

#[test]
fn suits_are_distinct_in_both_sets() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        let mut seen: Vec<_> = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades]
            .into_iter()
            .map(|suit| glyphs.suit(suit))
            .collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 4);
    }
}

#[test]
fn the_three_auras_differ_in_both_sets() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        let auras = [glyphs.aura_focus, glyphs.aura_carry, glyphs.aura_target];
        for (index, aura) in auras.iter().enumerate() {
            assert!(!aura.is_empty());
            assert!(auras[index + 1..].iter().all(|other| other != aura));
            assert_ne!(*aura, glyphs.face_down);
            assert_ne!(*aura, glyphs.selected);
        }
    }
}

#[test]
fn ascii_suits_are_lowercase_so_no_rank_letter_is_a_suit_letter() {
    let glyphs = Glyphs::new(GlyphMode::Ascii);
    assert_eq!(glyphs.suits, ["c", "d", "h", "s"]);
}

#[test]
fn the_card_marks_differ_in_both_sets() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        let marks = [
            glyphs.selected,
            glyphs.focus_left,
            glyphs.target,
            glyphs.hint_source,
            glyphs.hint_target,
        ];
        for (index, mark) in marks.iter().enumerate() {
            assert!(!mark.is_empty());
            assert!(marks[index + 1..].iter().all(|other| other != mark));
        }
        assert_eq!(glyphs.hint_source.chars().count(), 2);
        assert_eq!(glyphs.hint_target.chars().count(), 2);
    }
}

#[test]
fn the_entry_signs_differ_in_both_sets() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        assert_ne!(glyphs.entry_on, glyphs.entry_off);
        assert_eq!(glyphs.entry_on.chars().count(), 1);
        assert_eq!(glyphs.entry_off.chars().count(), 1);
    }
}

#[test]
fn the_listen_icons_differ_in_both_sets_and_are_allowed() {
    for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        assert_ne!(
            glyphs.listen_icon(false),
            glyphs.listen_icon(true),
            "{mode:?}"
        );
        assert_eq!(glyphs.listen_icon(false).chars().count(), 1, "{mode:?}");
        assert_eq!(glyphs.listen_icon(true).chars().count(), 1, "{mode:?}");
    }
    let unicode = Glyphs::new(GlyphMode::Unicode);
    assert_eq!(
        (unicode.listen_icon(false), unicode.listen_icon(true)),
        ("♪", "■")
    );
    for icon in [unicode.listen_play, unicode.listen_stop] {
        for ch in icon.chars() {
            assert!(is_wgl4(ch), "{icon:?} has non-WGL4 char {ch:?}");
        }
    }
    let ascii = Glyphs::new(GlyphMode::Ascii);
    assert_eq!(
        (ascii.listen_icon(false), ascii.listen_icon(true)),
        ("p", "#")
    );
    for icon in [ascii.listen_play, ascii.listen_stop] {
        assert!(icon.is_ascii(), "{icon:?}");
    }
    for mode in [GlyphMode::Font, GlyphMode::Unicode, GlyphMode::Ascii] {
        let glyphs = Glyphs::new(mode);
        assert_ne!(glyphs.now_playing, glyphs.listen_stop, "{mode:?}");
        assert_ne!(glyphs.now_playing, glyphs.focus_left, "{mode:?}");
        assert_eq!(glyphs.now_playing.chars().count(), 1, "{mode:?}");
    }
    assert_eq!(unicode.now_playing, "♫");
    for ch in unicode.now_playing.chars() {
        assert!(is_wgl4(ch), "non-WGL4 char {ch:?}");
    }
    assert_eq!(ascii.now_playing, "~");
    assert!(ascii.now_playing.is_ascii());
}

#[test]
fn the_saved_game_mark_is_distinct_single_cell_and_allowed() {
    let unicode = Glyphs::new(GlyphMode::Unicode);
    let ascii = Glyphs::new(GlyphMode::Ascii);
    for glyphs in [unicode, ascii] {
        assert_eq!(glyphs.saved.chars().count(), 1);
        assert_ne!(glyphs.saved, glyphs.star);
        assert_ne!(glyphs.saved, glyphs.favourite);
        assert_ne!(glyphs.saved, glyphs.focus_left);
    }
    assert!(unicode.saved.chars().all(is_wgl4));
    assert!(ascii.saved.is_ascii());
}

#[test]
fn font_mode_falls_back_to_unicode() {
    assert_eq!(
        Glyphs::new(GlyphMode::Font),
        Glyphs::new(GlyphMode::Unicode)
    );
}

#[test]
fn unicode_set_has_no_rounded_heavy_or_dashed_lines() {
    let glyphs = Glyphs::new(GlyphMode::Unicode);
    assert_eq!(glyphs.border, BorderType::Plain);
    assert_ne!(glyphs.focus_left, "▶");
    assert_ne!(glyphs.focus_right, "◀");
}

#[test]
fn achievement_icons_and_unearned_signs_are_valid_and_distinct() {
    use oxysol_core::achievements::REGISTRY;

    let unicode = Glyphs::new(GlyphMode::Unicode);
    let ascii = Glyphs::new(GlyphMode::Ascii);
    assert_eq!(unicode.achievement_unearned, "·");
    assert_eq!(ascii.achievement_unearned, "-");
    assert!(is_wgl4('·'));

    let mut seen_unicode = std::collections::HashSet::new();
    let mut seen_ascii = std::collections::HashSet::new();
    for entry in REGISTRY {
        let u = unicode.achievement_icon(entry.icon);
        let a = ascii.achievement_icon(entry.icon);
        assert!(
            seen_unicode.insert(u),
            "{} repeats unicode icon {u:?}",
            entry.id()
        );
        assert!(
            seen_ascii.insert(a),
            "{} repeats ascii icon {a:?}",
            entry.id()
        );
        assert_eq!(u.chars().count(), 1, "{}", entry.id());
        assert!(u.chars().all(is_wgl4), "{} -> {u:?}", entry.id());
        assert!(!a.is_empty() && a.bytes().all(|b| b.is_ascii_graphic()));
        assert_ne!(u, unicode.achievement_unearned, "{}", entry.id());
        assert_ne!(a, ascii.achievement_unearned, "{}", entry.id());
        assert_eq!(unicode.achievement_sign(entry.icon, true), u);
        assert_eq!(
            unicode.achievement_sign(entry.icon, false),
            unicode.achievement_unearned
        );
        assert_eq!(ascii.achievement_sign(entry.icon, true), a);
        assert_eq!(
            ascii.achievement_sign(entry.icon, false),
            ascii.achievement_unearned
        );
    }
}

const SPANISH_OPENING_MARKS: [char; 2] = ['¿', '¡'];

#[test]
fn every_sign_in_the_texts_of_a_latin_or_cyrillic_locale_has_a_plain_one() {
    let wide = [Locale::JaJp, Locale::ZhCn];
    for locale in Locale::ALL.into_iter().filter(|it| !wide.contains(it)) {
        let texts = load_catalog(locale).expect("the texts of the locale load");
        for (key, text) in texts {
            for ch in text.chars() {
                let belongs_to_the_language =
                    ch.is_alphabetic() || SPANISH_OPENING_MARKS.contains(&ch);
                assert!(
                    ch.is_ascii()
                        || belongs_to_the_language
                        || plain_sign(&ch.to_string()).is_some_and(str::is_ascii),
                    "{locale:?} {key}: {ch:?} has no plain sign"
                );
            }
        }
    }
}

#[test]
fn plain_signs_take_the_same_cells_and_leave_letters_and_styles_alone() {
    let mut buf = Buffer::with_lines(["0–100 — é · «q» ¿„a”"]);
    buf[(1, 0)].set_style(Style::new().add_modifier(Modifier::BOLD));
    let style = buf[(1, 0)].style();
    make_signs_plain(&mut buf);
    assert_eq!(buf[(1, 0)].style(), style);
    let text: String = buf.content.iter().map(|cell| cell.symbol()).collect();
    assert_eq!(text, "0-100 - é | \"q\" ¿\"a\"");
}
