# Valentine's Day: the preparation of the season (O-241, step a)

## Abstract

The season is about love in all its moods, told by old tunes in the styles of today. This document has its dates, its music with the origin of every old melody, its four wins,
the rule that keeps its heart apart from the suit, and the plan of steps b to h. It is a **draft**: ten samples wait for the owner, and the themes, the card back and
the names are not chosen yet. What is decided stands under [Decisions](#decisions), what is open under [Questions for the owner](#questions-for-the-owner).

## Contents

- [The custom and the dates](#the-custom-and-the-dates)
- [The days shared with Carnival](#the-days-shared-with-carnival)
- [The music](#the-music)
- [The origin of the melodies](#the-origin-of-the-melodies)
- [Melodies with an open origin](#melodies-with-an-open-origin)
- [What the synthesis can and cannot do](#what-the-synthesis-can-and-cannot-do)
- [The four wins](#the-four-wins)
- [The heart and the suit](#the-heart-and-the-suit)
- [The pictures that exist](#the-pictures-that-exist)
- [Steps b to h](#steps-b-to-h)
- [Questions for the owner](#questions-for-the-owner)
- [Decisions](#decisions)

## The custom and the dates

**The season lasts from 7 to 14 February.** In India these eight days are Valentine's Week, each with a name of its own, from Rose Day on the 7th to Valentine's Day on the 14th:
[IndiaCSR](https://indiacsr.in/valentines-week-full-list-of-dates-from-rose-day-to-valentines-day/), [Business Today](https://www.businesstoday.in/amp/latest/trends/story/valentines-week-2025-seven-days-of-love-promises-begin-soon-check-whole-valentines-calendar-here-463673-2025-02-06).

The link between the saint's day and love is usually credited to Chaucer, about 1380: [University of North Carolina](https://college.unc.edu/2020/02/chaucer-valentines/),
[Dartmouth](https://home.dartmouth.edu/news/2014/02/happy-valentines-day-thanks-chaucer). Written valentines are known from the 1500s, printed cards from the end of the 18th century:
[History](https://www.history.com/articles/history-of-valentines-day). The legends of the saint and the link to the Lupercalia are disputed, so no text of the game tells them as facts.

## The days shared with Carnival

Carnival is on until 10 February, so the two seasons share four days. This was tried in the game on 2027-01-02 with a stand-in for the season, from 28 January to 15 February:

| Day | What the player meets |
|---|---|
| 7 February | The menu asks about Valentine's Day. After Yes its theme, back and pictures are on top |
| 7 to 10 February | The season turned on last gives the theme, the back and the pictures. By the code, the music and the wins of both are drawn together |
| 11 February | The menu asks to turn Carnival off. The look of Valentine's Day stays |
| 15 February | The menu asks to turn Valentine's Day off. The player's own choices come back |
| First start on 8 February | The menu asks about Carnival, then about Valentine's Day, in the order of the list |

**Nothing is wrong, so no code changes.** One thing matters: the entry stands after Carnival in `SEASONS`. Then Valentine's Day is also on top for a player who starts on the 8th or has both on
Automatic. Step b adds a test for it.

## The music

Romantic classics and folk songs about love, each in a contemporary style (owner, 2027-01-02). None of the styles is one of Carnival's. The titles come last, when the pieces are accepted.
Samples exist of the rows marked S.

| # | Melody | Style | Setting of the sample |
|---|---|---|---|
| G1 S | Chopin, Étude op. 10 no. 3 | salsa romántica | G major, 176 (felt as 88), 26 s. The tune sings at half speed over clave, congas and a soft piano figure; no brass, so it stays clear of Carnival's mambo |
| G2 S | Ravel, *Pavane pour une infante défunte* | trip-hop | 82, 29 s. E minor chords under the G major tune, a late snare, a light crackle |
| G3 S | Bizet, Habanera from *Carmen* | reggaeton | 92, 26 s. Bizet's own bass carries the beat; the verse in D minor, the refrain in D major with the chorus against it |
| G4 | Tchaikovsky, *Romeo and Juliet* | synth-pop | — |
| G5 | *À la claire fontaine*, France and Canada | neo-soul | — |
| G6 S | *Czerwone jabłuszko*, Poland | soft deep house | 120, 26 s. The whole tune, twice as long as in the print |
| G7 | *Arirang*, Korea | lo-fi, in its own 3/4 | — |
| G8 | *Greensleeves*, England | slow R&B, 12/8 | — |
| M1 S | Satie, *Je te veux* (menu) | city pop | 104, 25 s. Two bars of 3/4 become one of 4/4. **Origin not cleared, see below** |
| M2 S | Liszt, *Liebestraum* no. 3 (menu) | smooth jazz | 86, 28 s. Straight sixteenths; the lead stands for the saxophone |
| W1 S | Mozart, *Voi che sapete* | bachata | 126, 13.3 s. The hit is the accent of beat four |
| W2 S | Tchaikovsky, *Waltz of the Flowers* | rumba flamenca | 130, 14.8 s. 3/4 becomes 3+3+2; the chords go down from B minor to F sharp |
| W3 S | Mozart, *Canzonetta sull'aria* | Irish jig, 6/8 | 168, 12.9 s. Two voices answer each other; the last beat is the postmark |
| W4 S | Mendelssohn, *Wedding March* | fast Caribbean zouk | 140, 13.7 s. Kick on every beat and brass, unlike the slow Brazilian zouk of Carnival |

Reserve: Fauré, *Après un rêve*; Chopin, Nocturne op. 9 no. 2; Debussy, *La fille aux cheveux de lin*; Schumann, *Träumerei*.

The samples stay below the limits of the preview tool: at most 21 voices, a peak of 0.94 and 1.7 dB between the two sound styles. The four win samples pass the sheet rules of
`cargo xtask mst check`. A program searched all ten for semitone rubs; those that are left are short passing notes of the old tunes.

## The origin of the melodies

The terms of protection are those of [Carnival's document](../carnival/preparation.md#copyright-terms-used-here): every author died before 1956, and only the melody is taken, never the words.
The harmony, bass, rhythm and form are ours.

| Piece | Author | Authors of the words | Opened and read |
|---|---|---|---|
| G1 | Frédéric Chopin, 1810–1849; printed in 1833 | none | [Breitkopf & Härtel, ed. Reinecke](https://archive.org/details/imslp-op10-chopin-frdric), bars 1–8 |
| G2 | Maurice Ravel, 1875–1937; Paris, Demets, plate E. 623 D., 1900 (IMSLP: 1899) | none | [the score for small orchestra of 1910, reprint by Eulenburg](https://archive.org/details/pavanepouruneinf0000maur), horn, bars 1–8 |
| G3 | Georges Bizet, 1838–1875, after Sebastián Yradier, 1809–1865, *El arreglito*, 1863; first played on 3 March 1875 | Meilhac, died 1897; Halévy, died 1908 | [vocal score, Paris, Choudens](https://archive.org/details/carmenopraen4act00bize), pages 45–47 |
| G6 | traditional, author unknown, PL; printed in 1873 | traditional | [Oskar Kolberg, *Lud*, VI, *Krakowskie* II, 1873](https://archive.org/details/dzieawszystkievo0000unse_j2i4), no. 724, from Zabierzów, all eight bars |
| M2 | Franz Liszt, 1811–1886; printed in 1850 | Freiligrath, died 1876 | [Kunkel, St. Louis, 1895](https://archive.org/details/b10335377), bars 1–6 and 10–12 |
| W1 | Wolfgang Amadeus Mozart, 1756–1791; 1786 | Da Ponte, died 1838 | [Schirmer, 1908](https://archive.org/details/voichesapetetell00moza), the voice from its first bar |
| W2 | Pyotr Ilyich Tchaikovsky, 1840–1893; 1892 | none | [Schirmer, 1922](https://archive.org/details/nutcrackersuiteo00tcha), page 34 |
| W3 | Wolfgang Amadeus Mozart; 1786 | Da Ponte | [Peters, about 1910](https://archive.org/details/diehochzeitdesfi00moza), no. 20, the voices from "Che soave zeffiretto" |
| W4 | Felix Mendelssohn, 1809–1847 | none | [edition by Kern, 1906](https://archive.org/details/b89774188), first theme |

- **Ravel in France.** France adds the years of both wars to the term of older works: 6 years and 152 days for a work printed before 1919, and 8 years and 120 days for the Second World War. Together with
  seventy years after 1937 this ends in 2022, as [France Musique](http://openscience.ens.fr/LEGAL_ISSUES/DROITS_D_AUTEUR/CAS_DE_MAURICE_RAVEL/2016_05_03_France-Musique_Les_droits_d_auteur_des_oeuvres_de_Ravel_un_cas_d_e%CC%81cole_juridique.pdf)
  explains for his works from before the First World War. The *Boléro* is not used. Fauré, Debussy and Satie died earlier, so their terms ended earlier.
- **The red apple.** Kolberg's song tells of a girl in an orchard and has the verse of the apple "cut crosswise". It is a *krakowiak* in 2/4. The tune most people sing today is a *kujawiak*; no old
  print of that one was found, the oldest songbook found is of about 1947. The set therefore uses Kolberg's tune, and the title must not promise the other one.
- **The Habanera** names two people: Bizet took a song of Yradier for a folk tune ([Wikipedia](https://en.wikipedia.org/wiki/Habanera_(aria))).

An entry of `assets/audio/credits.toml` then looks like this. `arrangement` is the field that [step e0](#steps-b-to-h) adds:

```toml
[[piece]]
id = "valentine_1"
origin = "composer"
arrangement = "salsa romántica"
work = "Étude op. 10 no. 3"
composer = { name = "Frédéric Chopin", born = 1810, died = 1849 }
first_print = { year = 1833 }
sources = [
  { use = "melody", title = "Breitkopf & Härtel, edited by Carl Reinecke, bars 1 to 8", url = "https://archive.org/details/imslp-op10-chopin-frdric" },
]

[[piece]]
id = "valentine_6"
origin = "folk-tune"
arrangement = "deep house"
work = "Od Krakowa jadę (Czerwone jabłuszko)"
country = "PL"
first_print = { year = 1873 }
note = "Author unknown. Not the kujawiak tune that is sung today."
sources = [
  { use = "melody", title = "Oskar Kolberg, Lud, VI, 1873, no. 724, from Zabierzów", url = "https://archive.org/details/dzieawszystkievo0000unse_j2i4" },
]
```

## Melodies with an open origin

| Piece | What is open | Proposal |
|---|---|---|
| M1, *Je te veux* | The words are by Henry Pacory, born in 1873. The [French national library](https://catalogue.bnf.fr/ark:/12148/cb39646111v) has no year of death. In the EU a song made by a composer and a poet together is free 70 years after the **later** death, so its freedom cannot be shown | Satie, *Gymnopédie* no. 1, 1888: no words, Satie died in 1925, and its chords are close to city pop. A print has still to be opened |
| G5, *À la claire fontaine* | [Ernest Gagnon, *Chansons populaires du Canada*, 1865](https://thecanadianencyclopedia.ca/en/article/a-la-claire-fontaine-emc) has the tune that is best known; the print was not opened yet | take the tune from Gagnon |
| G7, *Arirang* | The first notation is by [Homer Hulbert, 1896](https://oregondigital.org/sets/easia/oregondigital:df72dh98v). The version sung today comes from the film of 1926 and was arranged by Na Woon-gyu, one source says. Who else had a part in it is not settled | take the tune from Hulbert; if it is not recognized, look for another love song |
| G8, *Greensleeves* | The tune is in lute manuscripts of about 1580 to 1600, the author is unknown | open a printed collection of the 19th century |
| G4, *Romeo and Juliet* | Tchaikovsky died in 1893; no print was opened yet | open one before the sheet is written |

## What the synthesis can and cannot do

| Wanted for a close, warm sound | Today | Way |
|---|---|---|
| A voice that breathes | no vibrato, no slide, no breath | tune in the middle register, rests between phrases, a loudness for each note |
| A band that leans back | no swing, one tempo for the whole piece | notes that come an eighth or a sixteenth early or late, triplets |
| A room | no echo, no reverb, mono | soft repeats, long quiet chords |
| Saxophone, Spanish guitar, fiddle, flute, claps | fourteen roles and five drum hits | `lead`, `pluck`, `answer` and a soft snare; the ear accepts them through rhythm and register |
| Few instruments | at least four roles in every bar of a chorus or verse | quiet pads and a bass count as roles; a true solo is possible only in the intro and outro |

Nothing here needs new code. What it does well: soft electric chords, music-box bells, a plucked guitar, deep bass, silence.

## The four wins

Every win belongs to one picture of the season. The styles are decided; the drawings are not made yet. The rules of P9-82 hold: 41 × 9 cells, at most 4 seconds, the last frame stands at once with
reduced motion, Unicode and ASCII.

| Win | Style | Character | What the music does |
|---|---|---|---|
| Arrow | bachata | a flirt | a run flies past without an accent, turns back, and hits on beat four |
| Rose | rumba flamenca, Spain | passion | every bar adds a clap or a guitar, as every petal opens |
| Letter | Irish jig, 6/8 | light and joyful | flute and fiddle answer each other; the postmark is the last strong beat |
| Heart | fast Caribbean zouk | the big finale | the heart beats alone, then the drums take its beat over |

Rumba flamenca and the jig are living traditions: no caricature in the drawing, the title or the sound.

## The heart and the suit

The Unicode drawings made with O-232 use the sign `♥` itself: the heart is `♥♥`, the arrow `→♥`, the letter `□♥`. That is the sign of the suit. In ASCII the suit is the letter `h`, so nothing collides.

**The rule:** no drawing of the season contains the sign of the suit, in no way of drawing. A test can check it. It has four more sides:

- **Shape:** in the font the season's heart is a pair, a large heart and a small one over two cells; the suit is one heart in one cell.
- **Place:** the pictures stand beside the logo, in the question of the menu and in the settings, never on the table.
- **Color:** the accent of the theme, never the red of the cards.
- **Size in the wins:** hearts are built from blocks and at least three cells wide.

| Picture | oXySol font | Unicode today | Unicode proposed | ASCII |
|---|---|---|---|---|
| Heart | pair of hearts | `♥♥` | `<3` | `<3` |
| Arrow | arrow with a heart tip | `→♥` | `»►` | `->` |
| Rose | rose | `¤/` | `¤/` | `@/` |
| Letter | sealed envelope | `□♥` | `□•` | `[]` |

Both versions were drawn in the game beside the card preview of the settings: in the font, in Unicode and in ASCII, and in the font and in Unicode also in monochrome. The proposed ones cannot be taken for a
card in any of them, because they differ by shape and not by color.

**The card back is the weak place.** Its font tile is a dense pattern of single upright hearts, close to the shape of the suit. A whole back of them is not read as a card, but it breaks the rule above.
The proposal is to redraw this one tile.

## The pictures that exist

| What | State |
|---|---|
| heart, arrow, rose, letter | drawn and in both fonts (U+E420 to U+E427); three Unicode drawings change as above |
| card back, tile and motif | drawn and in both fonts (U+E42B to U+E42F); the tile should change; only a `style.toml` is missing |
| two themes, four wins | nothing exists; they wait for the decision about the samples |

A new Unicode drawing needs no new font. A new tile needs `cargo xtask fonts`; its code point stays.

## Steps b to h

| PR | Content | Who | After |
|---|---|---|---|
| 1 (e0) | the field `arrangement` in `credits.toml`, its rule in the test and in the README, filled for every old melody | helper: entries; lead: check | — |
| 2 (c) | two themes and their names in sixteen languages | lead: colors; helper: lists, tests, texts | the idea is agreed |
| 3 (d) | the card back, the Unicode drawings without the suit, the test of the rule | lead: tile; helper: the rest | the idea is agreed |
| 4 (e) | the genre, opened with one piece; the build refuses a genre without a piece | lead: sheet; helper: code, texts | 1 |
| 5, 6 (e) | seven more pieces | lead | 4 |
| 7 (f) | two menu pieces | lead | 4 |
| 8, 9 (g) | the family of wins, two wins in each | lead | 4 |
| 10 (b) | the entry in the list with its texts, and the test of its place after Carnival | helper: entry, texts; lead: check | 2, 3, 4, 8 |
| 11 (h) | site, pictures, documents, size | helper: site; lead: final check | all |

- **PR 1** changes only `assets/audio/credits.toml`, `assets/audio/README.md` and `xtask/src/mst/tests/credits.rs`. The field is required for every origin but `own` and refused for `own`.
- **The entry comes late**, as for Carnival: it names the themes, the back, the genre and the wins, and no player sees half a season.
- **The helper** is DeepSeek V4.1 Flash, one at a time, from step b on.
- **Size:** about 300 to 350 KiB more, by the 342 KiB of Carnival with the same number of parts.
- **Shared files:** `locales/*/{settings,common,audio}.toml`, `theme/mod.rs`, `audio/genres.rs`, `src/audio/sample.rs`, `celebration.rs`, `celebration/family.rs`, `settings/seasons.rs`, `ui-inventory.md`, `tui.md`.
- **Not in the card's list of files, but needed:** `src/audio/**`, `xtask/src/**` (pictures of the site, test of the credits), `assets/fonts/**` if the tile is redrawn, `README.md` and `tests/e2e/**`.

## Questions for the owner

1. **The samples:** which of the ten stay, which change? The full pieces follow after that.
2. ***Je te veux*:** replace it? Recommendation: yes, by *Gymnopédie* no. 1 in the same style, because its freedom cannot be shown.
3. **The red apple:** is Kolberg's tune welcome, although it is not the one most people sing? Recommendation: yes, it is the older one and its origin is proven.
4. **The heart:** the Unicode drawings without `♥`? Recommendation: yes.
5. **The card back:** redraw the tile of hearts? Recommendation: yes, as sealed letters.

## Decisions

The owner decided on 2027-01-02:

1. **Not a copy of Carnival:** romantic classics and folk songs in contemporary styles, a warm and close sound, themes and a card back of its own.
2. **The menu pieces** are city pop and smooth jazz.
3. **The wins** belong to the four pictures, in these styles: arrow, bachata; rose, rumba flamenca; letter, Irish jig; heart, fast Caribbean zouk. A melody may still change if its origin cannot be shown or
   it does not work in the style; the style does not.
4. **The origin is told:** every entry of `credits.toml` names the original author or the country, and says that the arrangement is ours.
