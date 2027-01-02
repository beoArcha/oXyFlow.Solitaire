//! Alternative text of every image, in the site languages.

use oxysol_tui::i18n::Locale;

const LABELS: [(&str, &str, &str); 39] = [
    ("menu", "The oXySol main menu", "Menu główne oXySol"),
    (
        "klondike",
        "Klondike with the guide and the possible moves panels beside the board",
        "Klondike z panelem poradnika i panelem możliwych ruchów obok planszy",
    ),
    (
        "spider",
        "Spider with two suits",
        "Pająk z dwoma kolorami kart",
    ),
    ("freecell", "FreeCell", "FreeCell"),
    ("pyramid", "Pyramid", "Piramida"),
    ("yukon", "Yukon", "Yukon"),
    ("scorpion", "Scorpion", "Skorpion"),
    ("wasp", "Wasp", "Osa"),
    ("three-blind-mice", "Three Blind Mice", "Trzy ślepe myszki"),
    ("golf", "Golf", "Golf"),
    ("tripeaks", "TriPeaks", "TriPeaks"),
    ("canfield", "Canfield", "Canfield"),
    ("la-belle-lucie", "La Belle Lucie", "La Belle Lucie"),
    ("monte-carlo", "Monte Carlo", "Monte Carlo"),
    (
        "monte-carlo-thirteens",
        "Monte Carlo Thirteens",
        "Trzynastki Monte Carlo",
    ),
    ("nestor", "Nestor", "Nestor"),
    ("settings", "The settings screen", "Ekran ustawień"),
    (
        "settings-cards",
        "The tab Cards in Settings: a mark beside a changed row, and a preview of the cards",
        "Zakładka Karty w ustawieniach: znak przy zmienionym wierszu i podgląd kart",
    ),
    (
        "help",
        "The help window listing every key",
        "Okno pomocy z listą wszystkich klawiszy",
    ),
    (
        "guide",
        "A hint marked on the board, explained in the guide panel",
        "Podpowiedź zaznaczona na planszy i opisana w panelu poradnika",
    ),
    ("achievements", "The Achievements screen", "Ekran osiągnięć"),
    ("theme-dark", "The Dark theme", "Motyw Ciemny"),
    ("theme-light", "The Light theme", "Motyw Jasny"),
    (
        "theme-high-contrast",
        "The High contrast theme",
        "Motyw Wysoki kontrast",
    ),
    ("theme-monokai", "The Monokai theme", "Motyw Monokai"),
    ("theme-dracula", "The Dracula theme", "Motyw Dracula"),
    ("theme-nord", "The Nord theme", "Motyw Nord"),
    ("theme-gruvbox", "The Gruvbox theme", "Motyw Gruvbox"),
    (
        "theme-snowy-holidays",
        "The Snowy Holidays theme",
        "Motyw Śnieżne święta",
    ),
    (
        "theme-fireworks-eve",
        "The Fireworks Eve theme",
        "Motyw Noc fajerwerków",
    ),
    (
        "theme-tokyo-night",
        "The Tokyo Night theme",
        "Motyw Tokyo Night",
    ),
    (
        "theme-miami-day",
        "The Miami Day theme",
        "Motyw Dzień w Miami",
    ),
    (
        "theme-rio-by-day",
        "The Rio by Day theme",
        "Motyw Rio za dnia",
    ),
    (
        "theme-venice-by-night",
        "The Venice by Night theme",
        "Motyw Wenecja w nocy",
    ),
    (
        "theme-rose-garden",
        "The Rose Garden theme",
        "Motyw Ogród różany",
    ),
    (
        "theme-chocolate-box",
        "The Chocolate Box theme",
        "Motyw Bombonierka",
    ),
    (
        "anim-move",
        "Animation: the cursor picks up the ace of clubs and drops it on a foundation",
        "Animacja: kursor podnosi asa trefl i kładzie go na stosie końcowym",
    ),
    (
        "anim-auto-finish",
        "Animation: auto-finish plays out a won game move by move",
        "Animacja: automatyczne kończenie rozgrywa wygraną partię ruch po ruchu",
    ),
    (
        "anim-win",
        "Animation: the last moves of a won game and the win window",
        "Animacja: ostatnie ruchy wygranej partii i okno wygranej",
    ),
];

pub fn label(name: &str, locale: Locale) -> &'static str {
    LABELS
        .iter()
        .find(|(known, _, _)| *known == name)
        .map_or("", |(_, english, polish)| match locale {
            Locale::PlPl => polish,
            _ => english,
        })
}
